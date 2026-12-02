mod auth;
mod backup;
mod drafts;
mod http;
mod media;
mod public;
mod publish;
mod storage;

use nuvora_core::is_digest;
use url::Url;
use worker::{
    Bucket, Context, Env, Method, Request, Response, ScheduleContext, ScheduledEvent, event,
};

use http::{Failure, Result};

#[event(fetch)]
async fn fetch(mut request: Request, env: Env, _context: Context) -> worker::Result<Response> {
    let response = match route(&mut request, &env).await {
        Ok(response) => response,
        Err(error) => error.response()?,
    };
    Ok(response)
}

async fn route(request: &mut Request, env: &Env) -> Result<Response> {
    let url = request.url()?;
    let storage = env.bucket("STORAGE")?;
    if url.path().starts_with("/api/") {
        api(request, &url, env, &storage).await
    } else {
        public::route(&storage, request, &url, env).await
    }
}

async fn api(request: &mut Request, url: &Url, env: &Env, storage: &Bucket) -> Result<Response> {
    let method = request.method();
    let path = url.path();
    match (method.clone(), path) {
        (Method::Get, "/api/status") => return auth::status(storage).await,
        (Method::Post, "/api/auth/setup" | "/api/auth/login") => {
            return auth::authenticate(request, url, env, storage, path.ends_with("/setup")).await;
        }
        _ => {}
    }
    let session = auth::require(request, url, storage).await?;
    match (method, path) {
        (Method::Get, "/api/session") => http::json(&session),
        (Method::Post, "/api/auth/logout") => auth::logout(request, storage).await,
        (Method::Put, "/api/auth/account") => auth::update(request, storage).await,
        (Method::Get, "/api/drafts") => drafts::list(storage).await,
        (Method::Post, "/api/drafts") => drafts::change(storage, request).await,
        (Method::Post, "/api/media") => media::upload(storage, request, url).await,
        (Method::Get, "/api/backup") => backup::export(storage).await,
        (Method::Post, "/api/backup") => backup::restore(storage, request).await,
        (Method::Get, "/api/publish") => publish::status(storage).await,
        (Method::Get, "/api/publish/pending") => publish::pending(storage).await,
        (Method::Post, "/api/publish") => publish::start(storage, request).await,
        (method, path) => {
            if let Some(id) = path.strip_prefix("/api/media/") {
                return match method {
                    Method::Get | Method::Head => media::private_file(storage, request, id).await,
                    Method::Delete => media::delete(storage, request, id).await,
                    _ => Err(Failure::missing()),
                };
            }
            if let Some(id) = path.strip_prefix("/api/publish/history/")
                && method == Method::Get
                && is_digest(id)
            {
                return publish::history(storage, id).await;
            }
            if let Some(tail) = path.strip_prefix("/api/publish/") {
                let (id, step) = tail.split_once('/').unwrap_or((tail, ""));
                if is_digest(id) {
                    return match (method, step) {
                        (Method::Put, "files") => publish::stage(storage, request, id).await,
                        (Method::Post, "commit") => publish::commit(storage, id).await,
                        (Method::Delete, "") => publish::cancel(storage, id).await,
                        _ => Err(Failure::missing()),
                    };
                }
            }
            Err(Failure::missing())
        }
    }
}

#[event(scheduled)]
async fn scheduled(_event: ScheduledEvent, env: Env, _context: ScheduleContext) {
    if let Err(error) = expire_sessions(&env).await {
        worker::console_error!("Nuvora session maintenance failed: {error:?}");
    }
}

async fn expire_sessions(env: &Env) -> Result<()> {
    const CURSOR: &str = "private/session-cleanup.json";
    let bucket = env.bucket("STORAGE")?;
    let previous = storage::read::<Option<String>>(&bucket, CURSOR, 8192).await?;
    let mut listing = bucket.list().prefix("private/sessions/").limit(1000);
    if let Some(cursor) = previous.as_ref().and_then(|item| item.value.as_ref()) {
        listing = listing.cursor(cursor);
    }
    let listing = listing.execute().await?;
    let stale = auth::now().saturating_sub(8 * 24 * 60 * 60 * 1000);
    let expired: Vec<_> = listing
        .objects()
        .into_iter()
        .filter(|object| object.uploaded().as_millis() < stale)
        .map(|object| object.key())
        .collect();
    if !expired.is_empty() {
        bucket.delete_multiple(expired).await?;
    }
    let next = if listing.truncated() {
        listing.cursor()
    } else {
        None
    };
    if let Some(mut previous) = previous {
        previous.value = next;
        storage::replace(&bucket, CURSOR, &previous, 8192).await?;
    } else {
        storage::insert(&bucket, CURSOR, &next).await?;
    }
    Ok(())
}
