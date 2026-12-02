import assert from 'node:assert/strict';
import { randomBytes } from 'node:crypto';
import { spawn, execFileSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { mkdtemp, mkdir, readFile, readdir, rm, writeFile } from 'node:fs/promises';
import { createServer } from 'node:net';
import { resolve, join, relative, sep } from 'node:path';
import { once } from 'node:events';
import { gzipSync } from 'node:zlib';
import { performance } from 'node:perf_hooks';
import { chromium } from 'playwright';

const argumentsList = process.argv.slice(2);
const captures = argumentsList.includes('--capture');
const root = process.cwd();
const directory = await mkdtemp(join(root, 'target', 'nuvora-e2e-'));
const port = await unusedPort();
const base = `http://127.0.0.1:${port}`;
const setupKey = randomBytes(24).toString('hex');
const password = randomBytes(18).toString('hex');
const email = 'writer@example.test';
const stageCounts = [];
let stageDigests;
const pageErrors = [];
const measurements = {};
let browser;
let worker;
let output = '';

async function unusedPort() {
  const server = createServer();
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  const {port} = server.address();
  await new Promise(resolve => server.close(resolve));
  return port;
}

async function ready() {
  for (let tries = 0; tries < 80; tries += 1) {
    assert.equal(worker.exitCode, null, output);
    try {
      if ((await fetch(`${base}/api/status`)).ok) return;
    } catch { /* The local Worker is starting. */ }
    await new Promise(resolve => setTimeout(resolve, 250));
  }
  throw new Error(`The local Worker did not start.\n${output}`);
}

async function measureNavigation(page) {
  await page.waitForFunction(
    () => performance.getEntriesByName('first-contentful-paint').length > 0, undefined, {timeout: 3000}
  ).catch(() => {});
  return page.evaluate(() => {
    const navigation = performance.getEntriesByType('navigation')[0];
    const fcp = performance.getEntriesByName('first-contentful-paint')[0];
    const resources = performance.getEntriesByType('resource');
    return {
      ttfbMs: Math.round(navigation.responseStart),
      domContentLoadedMs: Math.round(navigation.domContentLoadedEventEnd),
      fcpMs: fcp ? Math.round(fcp.startTime) : null,
      resources: resources.map(resource => ({
        path: new URL(resource.name).pathname,
        encodedBytes: resource.encodedBodySize,
        decodedBytes: resource.decodedBodySize,
      })),
    };
  });
}

async function runPublication(page, name) {
  const start = performance.now();
  const stage = {sent: 0, reused: 0};
  stageCounts.push(stage);
  stageDigests = new Map();
  const started = page.waitForResponse(response => {
    return new URL(response.url()).pathname === '/api/publish'
      && response.request().method() === 'POST' && response.status() === 200;
  });
  await page.getByRole('button', {name, exact: true}).click();
  await page.getByText('Published. Your site is live.', {exact: true}).waitFor({timeout: 90000});
  const elapsed = Math.round(performance.now() - start);
  const pending = await (await started).json();
  const path = join(directory, 'snapshot.json');
  await writeFile(path, JSON.stringify(pending.source));
  const nameSuffix = process.platform === 'win32' ? '.exe' : '';
  const native = JSON.parse(execFileSync(resolve(`target/debug/xtask${nameSuffix}`), ['manifest', path], {encoding: 'utf8'}));
  assert.equal(native.template, pending.job.template);
  assert.deepEqual(Object.fromEntries(stageDigests), native.digests);
  return elapsed;
}

async function studioDrafts(page) {
  const response = await page.request.get(`${base}/api/drafts`);
  assert.equal(response.status(), 200);
  return {state: await response.json(), etag: response.headers().etag};
}

try {
  const config = JSON.parse(await readFile('wrangler.jsonc', 'utf8'));
  delete config.$schema;
  config.name = 'nuvora-local-test';
  const workerEntry = relative(directory, resolve(config.main)).split(sep).join('/');
  config.main = join(directory, 'worker.mjs');
  // Local workerd permits more PBKDF2 iterations than hosted Cloudflare Workers.
  await writeFile(config.main, `
    const subtle = Object.getPrototypeOf(crypto.subtle);
    const deriveBits = subtle.deriveBits;
    subtle.deriveBits = function (algorithm, ...args) {
      if (algorithm.name === 'PBKDF2' && algorithm.iterations > 100_000) {
        return Promise.reject(new DOMException('PBKDF2 iteration limit exceeded', 'NotSupportedError'));
      }
      return deriveBits.call(this, algorithm, ...args);
    };
    export { default } from ${JSON.stringify(workerEntry)};
  `);
  config.assets.directory = resolve(config.assets.directory);
  config.r2_buckets[0].bucket_name = 'nuvora-local-test-storage';
  const configPath = join(directory, 'wrangler.jsonc');
  await writeFile(configPath, JSON.stringify(config));
  await writeFile(join(directory, '.dev.vars'), `SETUP_TOKEN=${setupKey}\n`, {mode: 0o600});
  worker = spawn(process.execPath, [
    'node_modules/wrangler/bin/wrangler.js', 'dev', '--config', configPath, '--local',
    '--ip', '127.0.0.1', '--port', String(port), '--persist-to', join(directory, 'r2'),
    '--show-interactive-dev-session', 'false',
  ], {stdio: ['ignore', 'pipe', 'pipe'], env: {...process.env, WRANGLER_SEND_METRICS: 'false'}});
  for (const stream of [worker.stdout, worker.stderr]) {
    stream.on('data', data => { output = (output + data.toString()).slice(-8000); });
  }
  await ready();
  assert.equal((await fetch(`${base}/api/drafts`)).status, 401);
  assert.equal((await fetch(`${base}/private/account.json`)).status, 404);
  const uninitializedLogin = await fetch(`${base}/api/auth/login`, {
    method: 'POST',
    headers: {'Content-Type': 'application/json', Origin: base},
    body: JSON.stringify({email, password}),
  });
  assert.equal(uninitializedLogin.status, 401);
  for (const [path, contentType] of [
    ['/', 'text/html; charset=utf-8'],
    ['/feed.xml', 'application/rss+xml; charset=utf-8'],
    ['/sitemap.xml', 'application/xml; charset=utf-8'],
  ]) {
    const response = await fetch(`${base}${path}`);
    assert.equal(response.status, 200, path);
    assert.equal(response.headers.get('content-type'), contentType, path);
  }

  const executable = process.env.NUVORA_CHROMIUM ?? (existsSync('/usr/bin/chromium') ? '/usr/bin/chromium' : undefined);
  browser = await chromium.launch({executablePath: executable, args: ['--no-sandbox']});
  const context = await browser.newContext({viewport: {width: 1440, height: 980}, colorScheme: 'light'});
  const studio = await context.newPage();
  studio.on('pageerror', error => pageErrors.push(error.message));
  studio.on('request', request => {
    if (request.method() !== 'PUT' || !new URL(request.url()).pathname.endsWith('/files')) return;
    const stage = stageCounts.at(-1);
    if (!stage || !stageDigests) return;
    const body = request.postDataJSON();
    if (body.content === null) stage.reused += 1;
    else stage.sent += 1;
    stageDigests?.set(body.route, body.digest);
  });
  await studio.goto(`${base}/studio/`);
  await studio.getByRole('heading', {name: 'Set up Studio'}).waitFor();
  measurements.studioLogin = await measureNavigation(studio);
  await studio.getByLabel('Site name', {exact: true}).fill('Nuvora · 云境');
  await studio.getByLabel('Setup key', {exact: true}).fill(setupKey);
  await studio.getByLabel('Email', {exact: true}).fill(email);
  await studio.getByLabel('Password', {exact: true}).fill(password);
  await studio.getByRole('button', {name: 'Create account'}).click();
  await studio.getByRole('heading', {name: 'Overview', exact: true}).waitFor();
  const cookie = (await context.cookies()).find(cookie => cookie.name === '__Host-nuvora_session');
  assert.ok(cookie?.httpOnly && cookie?.secure && cookie?.sameSite === 'Strict');
  await studio.getByRole('button', {name: 'Sign out'}).click();
  await studio.getByRole('heading', {name: 'Welcome back'}).waitFor();
  await studio.getByLabel('Email', {exact: true}).fill(email);
  await studio.getByLabel('Password', {exact: true}).fill(password);
  await studio.getByRole('button', {name: 'Sign in', exact: true}).click();
  await studio.getByRole('heading', {name: 'Overview', exact: true}).waitFor();

  await studio.evaluate(() => {
    document.querySelector('.studio-route').addEventListener('animationstart', event => {
      if (event.animationName === 'nv-content-in' && event.target.querySelector('h1')?.textContent === 'Images') {
        window.studioRouteAnimated = true;
      }
    });
  });
  const imagesLink = studio.getByRole('link', {name: 'Images', exact: true});
  await imagesLink.click();
  await studio.waitForFunction(() => window.studioRouteAnimated);
  assert.equal(await imagesLink.getAttribute('aria-current'), 'page');
  const coverPath = resolve('tests/fixtures/tetons.jpg');
  const scenic = existsSync(coverPath);
  const fixture = scenic ? coverPath : {
    name: 'Clouds.gif', mimeType: 'image/gif',
    buffer: Buffer.from('R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7', 'base64'),
  };
  await studio.getByLabel('Upload an image').setInputFiles(fixture);
  await studio.getByText('Image added to the library.').waitFor();
  const image = Object.values((await studioDrafts(studio)).state.images)[0];
  assert.equal((await fetch(`${base}/media/${image.id}`)).status, 404);
  assert.equal((await fetch(`${base}/api/media/${image.id}`)).status, 401);

  await studio.getByRole('link', {name: 'Articles', exact: true}).click();
  await studio.getByRole('link', {name: 'New article', exact: true}).click();
  await studio.getByRole('heading', {name: 'New article', exact: true}).waitFor();
  assert.equal(await studio.getByRole('navigation', {name: 'Studio navigation'})
    .getByRole('link', {name: 'Articles', exact: true}).getAttribute('aria-current'), 'location');
  await studio.getByLabel('Title', {exact: true}).fill('The weather of an afternoon');
  await studio.getByLabel('Summary', {exact: true}).fill('A walk beneath the Tetons, with a notebook, summer rain, and room to notice.');
  const chapter = [
    'The river carried the afternoon without any hurry. Above the bend, the mountain held a blue-grey shadow that took an hour to move.',
    '## At the water',
    'I followed the bank until the pines gave way to stones. I stopped there and wrote down three sounds: water moving, a raven, and the small click of my pen.',
    '> Pay attention, the landscape seemed to say. There is enough time.',
    'A small equation for the notes: $x^2 + y^2 = r^2$. 云境。',
    '## From the notebook',
    '```rust\nlet weather = "rain";\nlet minutes = 30;\n```',
    `![Weather from the mountains](/media/${image.id})`,
  ].join('\n\n');
  const editing = performance.now();
  await studio.getByLabel('Markdown', {exact: true}).fill(chapter);
  await studio.locator('.studio-preview').getByText('The river carried the afternoon', {exact: false}).waitFor();
  measurements.editorPreviewMs = Math.round(performance.now() - editing);
  await studio.getByText('Article details', {exact: true}).click();
  await studio.getByLabel('Tags', {exact: true}).fill('Field journal, Landscape');
  await studio.getByLabel('Authors', {exact: true}).fill('Nuvora');
  await studio.getByLabel('Category', {exact: true}).fill('Essays');
  if (scenic) await studio.getByLabel('Cover image', {exact: true}).selectOption(image.id);
  await studio.getByRole('button', {name: 'Save draft', exact: true}).click();
  await studio.getByRole('heading', {name: 'Edit article', exact: true}).waitFor();
  assert.equal((await fetch(`${base}/post/the-weather-of-an-afternoon/`)).status, 404);
  measurements.firstPublishMs = await runPublication(studio, 'Publish article');

  await studio.getByRole('link', {name: 'Field notes', exact: true}).click();
  await studio.getByRole('button', {name: 'New field note', exact: true}).click();
  await studio.getByLabel('Address', {exact: true}).fill('evening-light');
  await studio.getByLabel('Note Markdown', {exact: true}).fill('Evening light stayed on the ridge long after the path was in shade. This is why I always take the long way home.');
  await studio.getByRole('button', {name: 'Save note', exact: true}).click();
  await studio.getByRole('heading', {name: 'Edit field note'}).waitFor();
  assert.equal(await studio.getByRole('button', {name: 'Publish note'}).isEnabled(), true);
  measurements.notePublishMs = await runPublication(studio, 'Publish note');

  const articleUrl = `${base}/post/the-weather-of-an-afternoon/`;
  const raw = await fetch(articleUrl);
  assert.equal(raw.status, 200);
  const initialHtml = await raw.text();
  assert.match(initialHtml, /<!doctype html>/i);
  assert.match(initialHtml, /<math/);
  assert.match(initialHtml, /code-keyword/);
  assert.match(initialHtml, /rel="canonical"/);
  assert.doesNotMatch(initialHtml, /\.wasm/);
  const etag = raw.headers.get('etag');
  assert.ok(etag);
  assert.equal((await fetch(articleUrl, {headers: {'If-None-Match': etag}})).status, 304);
  assert.equal((await fetch(articleUrl, {method: 'HEAD'})).status, 200);
  assert.equal((await fetch(`${base}/media/${image.id}`)).status, 200);
  assert.match(await (await fetch(`${base}/feed.xml`)).text(), /The weather of an afternoon/);
  assert.match(await (await fetch(`${base}/sitemap.xml`)).text(), /the-weather-of-an-afternoon/);
  assert.match(await (await fetch(`${base}/shorts/`)).text(), /Evening light stayed/);

  const noScript = await browser.newContext({javaScriptEnabled: false});
  const staticPage = await noScript.newPage();
  await staticPage.goto(articleUrl);
  await staticPage.getByRole('heading', {name: 'The weather of an afternoon'}).waitFor();
  await staticPage.getByText('At the water', {exact: true}).first().waitFor();
  await noScript.close();

  const reader = await context.newPage();
  reader.on('pageerror', error => pageErrors.push(error.message));
  await reader.addInitScript(() => {
    window.addEventListener('pagereveal', ({viewTransition}) => {
      window.readerPageAnimation = viewTransition ? 'pending' : 'none';
      viewTransition?.ready.then(() => {
        window.readerPageAnimation = document.getAnimations()
          .find(animation => animation.animationName === 'reader-page-in')?.animationName;
      }).catch(() => {});
    });
  });
  await reader.goto(base);
  const nativeTransitions = await reader.evaluate(() => 'PageRevealEvent' in window && 'CSSViewTransitionRule' in window);
  await reader.getByRole('heading', {name: 'A quiet space for your thoughts.'}).waitFor();
  await reader.waitForLoadState('load');
  measurements.reader = await measureNavigation(reader);
  await reader.getByRole('link', {name: 'Search', exact: true}).click();
  await reader.getByRole('searchbox').fill('summer rain');
  await reader.getByRole('button', {name: 'Search', exact: true}).click();
  await reader.getByRole('link', {name: 'The weather of an afternoon', exact: true}).waitFor();
  await reader.getByRole('link', {name: 'The weather of an afternoon', exact: true}).click();
  if (nativeTransitions) {
    await reader.waitForFunction(() => window.readerPageAnimation === 'reader-page-in');
  }
  await reader.getByLabel('Reading settings', {exact: true}).click();
  await reader.getByLabel('Appearance', {exact: true}).selectOption('dark');
  await reader.reload();
  assert.equal(await reader.locator('html').getAttribute('data-theme'), 'dark');
  await reader.getByLabel('Reading settings', {exact: true}).click();
  await reader.getByLabel('Appearance', {exact: true}).selectOption('light');
  await reader.getByLabel('Reading settings', {exact: true}).press('Escape');
  if (nativeTransitions) {
    await reader.emulateMedia({reducedMotion: 'reduce'});
    await reader.getByRole('link', {name: 'Archive', exact: true}).click();
    await reader.getByRole('heading', {name: 'Archive', exact: true}).waitFor();
    await reader.waitForFunction(() => window.readerPageAnimation === 'none');
    await reader.emulateMedia({reducedMotion: 'no-preference'});
  }

  await studio.getByRole('link', {name: 'Articles', exact: true}).click();
  await studio.getByRole('link', {name: 'The weather of an afternoon', exact: true}).click();
  await studio.getByLabel('Markdown', {exact: true}).fill(`${chapter}\n\nI walked back just before dusk.`);
  await studio.getByText('All changes saved', {exact: true}).waitFor({timeout: 8000});
  assert.doesNotMatch(await (await fetch(articleUrl)).text(), /I walked back just before dusk/);
  measurements.incrementalPublishMs = await runPublication(studio, 'Publish article');
  assert.ok(stageCounts.at(-1).reused > 0);
  assert.match(await (await fetch(articleUrl)).text(), /I walked back just before dusk/);

  await studio.getByText('Article details', {exact: true}).click();
  await studio.getByLabel('Address', {exact: true}).fill('weather-of-an-afternoon');
  await studio.getByRole('button', {name: 'Save draft', exact: true}).click();
  await studio.waitForURL('**/studio/write/weather-of-an-afternoon/');
  await runPublication(studio, 'Publish article');
  const alias = await fetch(`${articleUrl}?from=archive`, {redirect: 'manual'});
  assert.equal(alias.status, 301);
  assert.equal(alias.headers.get('location'), '/post/weather-of-an-afternoon/?from=archive');

  if (captures) {
    await mkdir('docs/screenshots', {recursive: true});
    await studio.screenshot({path: 'docs/screenshots/studio.png', animations: 'disabled'});
    await reader.goto(base);
    await reader.locator('.reader-brand svg').waitFor();
    await reader.screenshot({path: 'docs/screenshots/reader.png', animations: 'disabled', fullPage: true});
    await reader.goto(`${base}/post/weather-of-an-afternoon/`);
    await reader.screenshot({path: 'docs/screenshots/article.png', animations: 'disabled'});
    const mobile = await browser.newContext({viewport: {width: 390, height: 844}, deviceScaleFactor: 1, isMobile: true, hasTouch: true, colorScheme: 'light'});
    const phone = await mobile.newPage();
    await phone.goto(base);
    await phone.getByRole('navigation', {name: 'Quick navigation'}).waitFor();
    measurements.mobile = await measureNavigation(phone);
    await phone.screenshot({path: 'docs/screenshots/reader-mobile.png', animations: 'disabled'});
    await mobile.close();
  }

  const initialCss = initialHtml.match(/href="(\/_nuvora\/[^"]+\.css)"/)?.[1];
  assert.ok(initialCss);
  await studio.getByRole('link', {name: 'Settings', exact: true}).click();
  await studio.getByRole('button', {name: 'Fog', exact: true}).click();
  await studio.getByRole('button', {name: 'Save settings', exact: true}).click();
  await studio.getByText('Site settings saved as a draft.', {exact: true}).waitFor();
  assert.match(await (await fetch(base)).text(), new RegExp(initialCss));
  await runPublication(studio, 'Publish site settings');
  assert.doesNotMatch(await (await fetch(base)).text(), new RegExp(initialCss));
  assert.equal((await fetch(base + initialCss)).status, 200);

  await studio.getByRole('link', {name: 'Publishing', exact: true}).click();
  await studio.getByRole('button', {name: 'Inspect', exact: true}).first().click();
  await studio.getByRole('button', {name: 'Close history', exact: true}).waitFor();
  await studio.getByRole('link', {name: 'Settings', exact: true}).click();
  const downloadPromise = studio.waitForEvent('download');
  await studio.getByRole('button', {name: 'Download backup', exact: true}).click();
  const download = await downloadPromise;
  const backup = join(directory, 'nuvora-backup.json');
  await download.saveAs(backup);
  const exported = JSON.parse(await readFile(backup, 'utf8'));
  assert.equal(exported.version, 1);
  assert.equal(Object.keys(exported.content.images).length, 1);
  assert.ok(!JSON.stringify(exported).includes(password));

  await studio.getByRole('link', {name: 'Articles', exact: true}).click();
  await studio.getByRole('link', {name: 'The weather of an afternoon', exact: true}).click();
  await runPublication(studio, 'Withdraw article');
  const withdrawn = `${base}/post/weather-of-an-afternoon/`;
  assert.equal((await fetch(withdrawn)).status, 404);
  assert.equal((await fetch(`${base}/media/${image.id}`)).status, 404);
  await studio.getByRole('link', {name: 'Articles', exact: true}).last().click();
  await studio.getByRole('button', {name: 'Delete', exact: true}).click();
  await studio.getByRole('button', {name: 'Confirm deletion', exact: true}).click();
  await studio.getByText('Draft deleted.').waitFor();
  await studio.getByRole('link', {name: 'Settings', exact: true}).click();
  await studio.getByLabel('Backup file', {exact: true}).setInputFiles(backup);
  await studio.getByRole('button', {name: 'Restore drafts', exact: true}).click();
  await studio.getByText('Backup restored to drafts.').waitFor();
  assert.equal((await fetch(withdrawn)).status, 404);
  assert.ok((await studioDrafts(studio)).state.posts['weather-of-an-afternoon']);

  const {csrf} = await (await studio.request.get(`${base}/api/session`)).json();
  const {etag: revision} = await studioDrafts(studio);
  const mutations = {Origin: base, 'X-CSRF-Token': csrf, 'If-Match': revision};
  const note = slug => ({action: 'save_note', existing: false, note: {slug, date: '2026-12-02 06:00', markdown: 'A concurrent draft.', author: ''}});
  const denied = await studio.request.post(`${base}/api/drafts`, {headers: {Origin: base, 'If-Match': revision}, data: note('no-csrf')});
  assert.equal(denied.status(), 403);
  const wrongOrigin = await studio.request.post(`${base}/api/drafts`, {headers: {...mutations, Origin: 'https://example.test'}, data: note('wrong-origin')});
  assert.equal(wrongOrigin.status(), 403);
  const concurrent = await Promise.all(['concurrent-a', 'concurrent-b'].map(slug =>
    studio.request.post(`${base}/api/drafts`, {headers: mutations, data: note(slug)}),
  ));
  assert.deepEqual(concurrent.map(response => response.status()).sort(), [200, 409]);
  const status = await (await studio.request.get(`${base}/api/publish`)).json();
  const recent = await studioDrafts(studio);
  const start = await studio.request.post(`${base}/api/publish`, {
    headers: {...mutations, 'If-Match': recent.etag},
    data: {template: status.renderer, action: {action: 'rebuild'}},
  });
  assert.equal(start.status(), 200);
  const pendingRelease = await start.json();
  const prefix = `${base}/api/publish/${pendingRelease.job.id}`;
  assert.equal((await studio.request.put(`${prefix}/files`, {
    headers: mutations, data: {route: '/', digest: '0'.repeat(64), content: null},
  })).status(), 422);
  assert.equal((await studio.request.post(`${prefix}/commit`, {headers: mutations})).status(), 409);
  assert.equal((await studio.request.put(`${prefix}/files`, {
    headers: mutations, data: {route: '/', digest: pendingRelease.prior_files['/'], content: null},
  })).status(), 204);
  const beforeResume = await (await studio.request.get(`${base}/api/publish`)).json();
  assert.equal(beforeResume.current.id, status.current.id);
  stageDigests = undefined;
  await studio.goto(`${base}/studio/publishing/`);
  await studio.getByRole('button', {name: 'Resume', exact: true}).click();
  await studio.getByText('Published. Your site is live.', {exact: true}).waitFor({timeout: 90000});
  const resumed = await (await studio.request.get(`${base}/api/publish`)).json();
  assert.equal(resumed.current.id, pendingRelease.job.id);
  const reattempt = await studio.request.post(`${base}/api/publish`, {
    headers: {...mutations, 'If-Match': recent.etag},
    data: {template: status.renderer, action: {action: 'rebuild'}},
  });
  assert.equal(reattempt.status(), 200);
  const cancelled = await reattempt.json();
  const cancelledPath = `${base}/api/publish/${cancelled.job.id}`;
  assert.equal((await studio.request.delete(cancelledPath, {headers: mutations})).status(), 204);
  assert.equal((await studio.request.post(`${cancelledPath}/commit`, {headers: mutations})).status(), 409);
  const after = await (await studio.request.get(`${base}/api/publish`)).json();
  assert.equal(after.current.id, resumed.current.id);
  assert.notEqual(after.history.length, 0);
  assert.deepEqual(pageErrors, []);

  measurements.readerHtml = {bytes: Buffer.byteLength(initialHtml), gzipBytes: gzipSync(initialHtml).length};
  measurements.stages = stageCounts;
  for (const [label, path] of Object.entries({worker: 'dist/edge/index_bg.wasm', studioCss: 'dist/web/studio.css', readerJs: 'crates/render/assets/reader.js'})) {
    const bytes = await readFile(path);
    measurements[label] = {bytes: bytes.length, gzipBytes: gzipSync(bytes).length};
  }
  const bundles = await readdir('dist/web/assets');
  for (const [label, suffix] of [['studioWasm', '.wasm'], ['studioJs', '.js']]) {
    const name = bundles.find(file => file.endsWith(suffix));
    const bytes = await readFile(join('dist/web/assets', name));
    measurements[label] = {bytes: bytes.length, gzipBytes: gzipSync(bytes).length};
  }
  measurements.nativeDigestParity = true;
  measurements.resumedPublication = true;
  measurements.chromium = browser.version();
  if (captures) {
    await writeFile('docs/test-metrics.json', JSON.stringify(measurements, null, 2) + '\n');
  }
  console.log('Passed Chromium end-to-end tests on local Wrangler/R2.');
  console.log(JSON.stringify(measurements, null, 2));
} catch (error) {
  console.error(output);
  throw error;
} finally {
  await browser?.close();
  if (worker && worker.exitCode === null) {
    const exited = once(worker, 'exit');
    worker.kill();
    await exited;
  }
  await rm(directory, {recursive: true, force: true});
}
