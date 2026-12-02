use nuvora_core::{DraftChange, Drafts, MAX_MARKDOWN, MAX_WORKSPACE_BYTES, Site};
use worker::{Bucket, Request, Response};

use super::{
    http::{self, Failure, Result},
    storage::{self, Stored},
};

const DRAFTS: &str = "private/drafts.json";

pub async fn initialize(bucket: &Bucket, site: &Site) -> Result<()> {
    if bucket.head(DRAFTS).await?.is_none() {
        storage::insert(
            bucket,
            DRAFTS,
            &Drafts {
                site: site.clone(),
                ..Drafts::default()
            },
        )
        .await?;
    }
    Ok(())
}

pub async fn read(bucket: &Bucket) -> Result<Stored<Drafts>> {
    storage::read(bucket, DRAFTS, MAX_WORKSPACE_BYTES)
        .await?
        .ok_or_else(Failure::server)
}

pub async fn at_revision(bucket: &Bucket, request: &Request) -> Result<Stored<Drafts>> {
    let stored = read(bucket).await?;
    http::must_match(request, &stored.etag)?;
    Ok(stored)
}

pub async fn save(bucket: &Bucket, stored: &mut Stored<Drafts>) -> Result<String> {
    stored.value.revision = stored
        .value
        .revision
        .checked_add(1)
        .ok_or_else(Failure::server)?;
    storage::replace(bucket, DRAFTS, stored, MAX_WORKSPACE_BYTES).await
}

pub async fn list(bucket: &Bucket) -> Result<Response> {
    let stored = read(bucket).await?;
    http::revision(&stored.value, &stored.etag)
}

pub async fn change(bucket: &Bucket, request: &mut Request) -> Result<Response> {
    let mut stored = at_revision(bucket, request).await?;
    let change = http::input::<DraftChange>(request, 6 * MAX_MARKDOWN + 8192).await?;
    if let DraftChange::DeletePost { slug } = &change {
        let draft = stored.value.posts.get(slug).ok_or_else(Failure::missing)?;
        if let Some(live) = super::publish::current(bucket).await?
            && std::iter::once(slug)
                .chain(&draft.aliases)
                .any(|id| live.summary.articles.contains(id))
        {
            return Err(Failure::new(
                409,
                "Withdraw the published article before deleting its draft.",
            ));
        }
    }
    if let DraftChange::DeleteNote { slug } = &change
        && let Some(live) = super::publish::current(bucket).await?
        && live.summary.notes.contains(slug)
    {
        return Err(Failure::new(
            409,
            "Withdraw the published field note before deleting its draft.",
        ));
    }
    stored.value.apply(change)?;
    let etag = save(bucket, &mut stored).await?;
    http::revision(&stored.value, &etag)
}
