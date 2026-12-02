import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { readFile, mkdir } from 'node:fs/promises';
import { createServer } from 'node:http';
import { once } from 'node:events';
import { join, resolve } from 'node:path';
import { chromium } from 'playwright';

const root = resolve('target/dx/nuvora-gallery/release/web/public');
const server = createServer(async (request, response) => {
  const path = new URL(request.url, 'http://localhost').pathname;
  const file = resolve(join(root, path === '/' ? 'index.html' : path));
  if (!file.startsWith(root + '/')) {
    response.writeHead(404).end();
    return;
  }
  try {
    const content = await readFile(file);
    const type = file.split('.').at(-1);
    response.setHeader('Content-Type', {js: 'text/javascript', wasm: 'application/wasm', html: 'text/html'}[type] ?? 'text/plain');
    response.end(content);
  } catch {
    response.writeHead(404).end();
  }
});
server.listen(0, '127.0.0.1');
await once(server, 'listening');
const executablePath = process.env.NUVORA_CHROMIUM ?? (existsSync('/usr/bin/chromium') ? '/usr/bin/chromium' : undefined);
let browser;
try {
  browser = await chromium.launch({executablePath, args: ['--no-sandbox']});
  const page = await browser.newPage({viewport: {width: 1280, height: 980}, colorScheme: 'light'});
  await page.goto(`http://127.0.0.1:${server.address().port}`);
  await page.getByRole('heading', {name: 'Nuvora UI'}).waitFor();
  assert.equal(await page.getByRole('button', {name: 'Disabled', exact: true}).isDisabled(), true);
  assert.equal(await page.getByRole('button', {name: 'Loading', exact: true}).getAttribute('aria-busy'), 'true');
  const action = page.getByRole('button', {name: 'Dialog', exact: true});
  await action.focus();
  await action.press('Enter');
  const dialog = page.getByRole('dialog', {name: 'Keyboard and focus'});
  await dialog.waitFor();
  for (let i = 0; i < 3; i += 1) {
    await page.keyboard.press('Tab');
    assert.equal(await page.evaluate(() => document.activeElement.closest('dialog')?.open), true);
  }
  await page.keyboard.press('Escape');
  await dialog.waitFor({state: 'hidden'});
  assert.equal(await action.evaluate(element => element === document.activeElement), true);

  await page.getByRole('button', {name: 'Snap sheet', exact: true}).click();
  const handle = page.getByRole('button', {name: 'Change sheet height'});
  await handle.press('Space');
  assert.equal(await handle.getAttribute('aria-expanded'), 'true');
  const sheet = page.locator('#demo-snap');
  const expandedHeight = await sheet.evaluate(async element => {
    await Promise.all(element.getAnimations().map(animation => animation.finished));
    return element.offsetHeight;
  });
  const grip = await handle.boundingBox();
  const center = {x: grip.x + grip.width / 2, y: grip.y + grip.height / 2};
  await page.mouse.move(center.x, center.y);
  await page.mouse.down();
  await page.mouse.move(center.x, center.y + 100, {steps: 6});
  const draggedHeight = await sheet.evaluate(element => element.offsetHeight);
  assert.ok(draggedHeight < expandedHeight - 50);
  assert.equal(await handle.getAttribute('aria-expanded'), 'true');
  await page.mouse.up();
  assert.equal(await handle.getAttribute('aria-expanded'), 'false');
  await page.keyboard.press('Escape');

  const color = await page.locator('.gallery').evaluate(element => getComputedStyle(element).backgroundColor);
  await page.getByLabel('Appearance', {exact: true}).selectOption('dark');
  assert.notEqual(await page.locator('.gallery').evaluate(element => getComputedStyle(element).backgroundColor), color);
  const solid = page.getByRole('switch', {name: 'Solid panels'});
  await solid.press('Space');
  assert.equal(await solid.isChecked(), true);
  assert.equal(await page.locator('.nv-dock').evaluate(element => getComputedStyle(element).backdropFilter), 'none');
  await page.emulateMedia({reducedMotion: 'reduce'});
  assert.ok(parseFloat(await page.locator('.nv-spinner').first().evaluate(element => getComputedStyle(element).animationDuration)) < 0.1);
  await page.setViewportSize({width: 390, height: 844});
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 390);
  await page.getByRole('navigation', {name: 'Quick navigation'}).waitFor();
  if (process.argv.includes('--capture')) {
    await mkdir('docs/screenshots', {recursive: true});
    await page.setViewportSize({width: 1280, height: 980});
    await page.evaluate(() => window.scrollTo(0, 0));
    await page.screenshot({path: 'docs/screenshots/gallery.png', animations: 'disabled'});
  }
  console.log('Passed Gallery keyboard focus, controls, themes, reduced motion, and responsive layout.');
} finally {
  await browser?.close();
  server.close();
}
