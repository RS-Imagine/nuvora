use nuvora_core::{Site, Snapshot, digest, is_digest, media_id};
use nuvora_render::{SitePlan, content_type};
use url::Url;
use worker::{Bucket, Env, Headers, Method, Request, RequestInit, Response};

use super::{
    http::{self, Failure, Result},
    media, publish,
};

const REVALIDATE: &str = "public, max-age=0, must-revalidate";
const IMMUTABLE: &str = "public, max-age=31536000, immutable";
const READER_CSP: &str = "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' https:; connect-src 'self'; manifest-src 'self'; base-uri 'none'; object-src 'none'; form-action 'self'; frame-ancestors 'none'";
const STUDIO_CSP: &str = "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' https: blob:; connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'";

pub async fn route(bucket: &Bucket, request: &Request, url: &Url, env: &Env) -> Result<Response> {
    if !matches!(request.method(), Method::Get | Method::Head) {
        return Err(Failure::new(405, "This page supports GET and HEAD."));
    }
    let path = url.path();
    if path == "/studio" {
        return redirect("/studio/", url);
    }
    if path.starts_with("/studio/")
        || path.starts_with("/assets/")
        || matches!(path, "/studio.css" | "/studio-init.js")
    {
        return studio(request, url, env).await;
    }
    if let Some(name) = path.strip_prefix("/_nuvora/") {
        let (hash, extension) = name
            .split_once('.')
            .filter(|(hash, ext)| is_digest(hash) && matches!(*ext, "css" | "js"))
            .ok_or_else(Failure::missing)?;
        let key = publish::blob_key(path, hash);
        if bucket.head(&key).await?.is_some() {
            return serve_blob(
                bucket,
                request,
                &key,
                content_type(path),
                IMMUTABLE,
                hash,
                200,
            )
            .await;
        }
        // The built-in empty site also has deterministic theme and script assets.
        let _ = extension;
        return fallback(request, url).await;
    }
    let current = publish::current(bucket).await?;
    if let Some(id) = path.strip_prefix("/media/") {
        if media_id(id).is_err()
            || current
                .as_ref()
                .is_none_or(|release| !release.images.contains(id))
        {
            return Err(Failure::missing());
        }
        return media::file(bucket, request, id, true).await;
    }
    let Some(current) = current else {
        return fallback(request, url).await;
    };
    let normalized = normalize(path);
    if let Some(target) = current.aliases.get(&normalized) {
        return redirect(target, url);
    }
    if path != normalized && current.files.contains_key(&normalized) {
        return redirect(&normalized, url);
    }
    let (route, status) = if path != "/404.html" && current.files.contains_key(path) {
        (path, 200)
    } else {
        ("/404.html", 404)
    };
    let hash = current.files.get(route).ok_or_else(Failure::server)?;
    serve_blob(
        bucket,
        request,
        &publish::blob_key(route, hash),
        content_type(route),
        REVALIDATE,
        hash,
        status,
    )
    .await
}

fn normalize(path: &str) -> String {
    if let Some(route) = path.strip_suffix("index.html")
        && route.ends_with('/')
    {
        route.to_owned()
    } else if !path.ends_with('/')
        && !path
            .rsplit('/')
            .next()
            .is_some_and(|part| part.contains('.'))
    {
        format!("{path}/")
    } else {
        path.to_owned()
    }
}

fn redirect(target: &str, url: &Url) -> Result<Response> {
    let location = match url.query() {
        Some(query) => format!("{target}?{query}"),
        None => target.to_owned(),
    };
    let mut response = Response::builder().with_status(301).empty();
    response.headers_mut().set("Location", &location)?;
    response.headers_mut().set("Cache-Control", REVALIDATE)?;
    http::secure(&mut response)?;
    Ok(response)
}

async fn studio(request: &Request, url: &Url, env: &Env) -> Result<Response> {
    let page = url.path().starts_with("/studio/");
    let mut target = url.clone();
    if page {
        target.set_path("/");
        target.set_query(None);
    }
    let mut init = RequestInit::new();
    init.with_method(request.method());
    let outbound = Request::new_with_init(target.as_str(), &init)?;
    let asset = env.assets("ASSETS")?.fetch_request(outbound).await?;
    let headers = Headers::new();
    for (name, value) in asset.headers().entries() {
        headers.set(&name, &value)?;
    }
    let mut response = asset.with_headers(headers);
    if page {
        response.headers_mut().set("Cache-Control", "no-store")?;
        response.headers_mut().set("X-Robots-Tag", "noindex")?;
        response
            .headers_mut()
            .set("Content-Security-Policy", STUDIO_CSP)?;
    }
    http::secure(&mut response)?;
    Ok(response)
}

async fn fallback(request: &Request, url: &Url) -> Result<Response> {
    let data = Snapshot {
        site: Site {
            origin: url.origin().ascii_serialization(),
            ..Site::default()
        },
        ..Snapshot::default()
    };
    let plan = SitePlan::new(&data)?;
    let path = url.path();
    let normalized = normalize(path);
    if normalized != path && plan.routes().any(|route| route == normalized) {
        return redirect(&normalized, url);
    }
    let (route, status) = if path != "/404.html" && plan.routes().any(|route| route == path) {
        (path, 200)
    } else if path.starts_with("/_nuvora/") {
        return Err(Failure::missing());
    } else {
        ("/404.html", 404)
    };
    let rendered = plan.render(route).ok_or_else(Failure::server)?;
    let hash = digest(&rendered);
    let mime = content_type(route);
    let cache = if route.starts_with("/_nuvora/") {
        IMMUTABLE
    } else {
        REVALIDATE
    };
    let mut response = if status == 200 && http::not_modified(request, &hash)? {
        Response::builder()
            .with_status(304)
            .with_headers(http::content_headers(mime, cache, &hash)?)
            .empty()
    } else {
        let builder = Response::builder()
            .with_status(status)
            .with_headers(http::content_headers(mime, cache, &hash)?);
        if request.method() == Method::Head {
            builder.empty()
        } else {
            builder.from_bytes(rendered.into_bytes())?
        }
    };
    secure_reader(&mut response, mime)?;
    Ok(response)
}

pub async fn serve_blob(
    bucket: &Bucket,
    request: &Request,
    key: &str,
    mime: &str,
    cache: &str,
    etag: &str,
    status: u16,
) -> Result<Response> {
    let headers = http::content_headers(mime, cache, etag)?;
    let mut response = if status == 200 && http::not_modified(request, etag)? {
        Response::builder()
            .with_status(304)
            .with_headers(headers)
            .empty()
    } else if request.method() == Method::Head {
        Response::builder()
            .with_status(status)
            .with_headers(headers)
            .empty()
    } else {
        let object = bucket
            .get(key)
            .execute()
            .await?
            .ok_or_else(Failure::missing)?;
        let body = object.body().ok_or_else(Failure::server)?;
        Response::builder()
            .with_status(status)
            .with_headers(headers)
            .from_stream(body.stream()?)?
    };
    secure_reader(&mut response, mime)?;
    Ok(response)
}

fn secure_reader(response: &mut Response, mime: &str) -> Result<()> {
    http::secure(response)?;
    if mime.starts_with("text/html") || mime == "image/svg+xml" {
        response
            .headers_mut()
            .set("Content-Security-Policy", READER_CSP)?;
    }
    Ok(())
}
