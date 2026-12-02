use std::collections::{BTreeMap, BTreeSet};

use nuvora_client::StartPublish;
use nuvora_core::{
    HistoricalRelease, MAX_WORKSPACE_BYTES, Pending, PendingSummary, Publication, ReleaseSummary,
    Snapshot, StagedFile, digest, is_digest,
};
use nuvora_render::{MAX_FILE_BYTES, MAX_FILES, SitePlan, TEMPLATE};
use serde::{Deserialize, Serialize};
use worker::{Bucket, Request, Response};

use super::{
    auth, drafts,
    http::{self, Failure, Result},
    storage::{self, Stored},
};

const CONTROL: &str = "private/publication.json";
const CONTROL_LIMIT: usize = 4 * 1024 * 1024;
const MANIFEST_LIMIT: usize = 1024 * 1024;
const JOB_MS: u64 = 30 * 60 * 1000;

#[derive(Default, Serialize, Deserialize)]
struct Control {
    serial: u64,
    current: Option<ReleaseSummary>,
    history: Vec<ReleaseSummary>,
    pending: Option<PendingSummary>,
}

#[derive(Serialize, Deserialize)]
pub struct Release {
    pub summary: ReleaseSummary,
    pub files: BTreeMap<String, String>,
    pub aliases: BTreeMap<String, String>,
    pub images: BTreeSet<String>,
}

fn source_key(id: &str) -> String {
    format!("private/releases/{id}/source.json")
}

fn release_key(id: &str) -> String {
    format!("private/releases/{id}/manifest.json")
}

fn receipts(id: &str) -> String {
    format!("private/releases/{id}/verified/")
}

pub fn blob_key(route: &str, digest: &str) -> String {
    if let Some(asset) = route.strip_prefix("/_nuvora/") {
        format!("published/assets/{asset}")
    } else {
        format!("published/blobs/{digest}")
    }
}

async fn control(bucket: &Bucket) -> Result<Stored<Control>> {
    if let Some(stored) = storage::read(bucket, CONTROL, CONTROL_LIMIT).await? {
        return Ok(stored);
    }
    storage::insert(bucket, CONTROL, &Control::default()).await?;
    storage::read(bucket, CONTROL, CONTROL_LIMIT)
        .await?
        .ok_or_else(Failure::server)
}

async fn update(bucket: &Bucket, mut stored: Stored<Control>) -> Result<()> {
    stored.value.serial = stored
        .value
        .serial
        .checked_add(1)
        .ok_or_else(Failure::server)?;
    storage::replace(bucket, CONTROL, &stored, CONTROL_LIMIT).await?;
    Ok(())
}

async fn release(bucket: &Bucket, id: &str) -> Result<Release> {
    Ok(
        storage::read::<Release>(bucket, &release_key(id), MANIFEST_LIMIT)
            .await?
            .ok_or_else(Failure::server)?
            .value,
    )
}

async fn source(bucket: &Bucket, id: &str) -> Result<Snapshot> {
    Ok(
        storage::read::<Snapshot>(bucket, &source_key(id), MAX_WORKSPACE_BYTES)
            .await?
            .ok_or_else(Failure::server)?
            .value,
    )
}

pub async fn current(bucket: &Bucket) -> Result<Option<Release>> {
    let state = storage::read::<Control>(bucket, CONTROL, CONTROL_LIMIT).await?;
    if let Some(current) = state.and_then(|state| state.value.current) {
        return Ok(Some(release(bucket, &current.id).await?));
    }
    Ok(None)
}

pub async fn protects_image(bucket: &Bucket, id: &str) -> Result<bool> {
    let Some(control) = storage::read::<Control>(bucket, CONTROL, CONTROL_LIMIT).await? else {
        return Ok(false);
    };
    if let Some(summary) = control.value.current
        && release(bucket, &summary.id).await?.images.contains(id)
    {
        return Ok(true);
    }
    if let Some(pending) = control.value.pending
        && pending.expires_ms > auth::now()
        && source(bucket, &pending.id).await?.images.contains_key(id)
    {
        return Ok(true);
    }
    Ok(false)
}

pub async fn status(bucket: &Bucket) -> Result<Response> {
    let control = control(bucket).await?.value;
    http::json(&Publication {
        current: control.current,
        history: control.history,
        pending: control.pending,
        renderer: TEMPLATE.into(),
    })
}

pub async fn history(bucket: &Bucket, id: &str) -> Result<Response> {
    let previous = control(bucket)
        .await?
        .value
        .history
        .into_iter()
        .find(|summary| summary.id == id)
        .ok_or_else(Failure::missing)?;
    http::json(&HistoricalRelease {
        summary: previous,
        source: source(bucket, id).await?,
    })
}

fn validate_job(job: &PendingSummary) -> Result<()> {
    if job.expires_ms <= auth::now() {
        return Err(Failure::new(
            409,
            "The publication expired. Start a new publication.",
        ));
    }
    if job.template != TEMPLATE {
        return Err(Failure::new(
            409,
            "The site renderer changed. Cancel the pending publication and reload Studio.",
        ));
    }
    Ok(())
}

async fn pending_info(
    bucket: &Bucket,
    state: &Control,
    job: PendingSummary,
    source: Snapshot,
) -> Result<Response> {
    let prior_files = if let Some(current) = &state.current {
        release(bucket, &current.id).await?.files
    } else {
        BTreeMap::new()
    };
    http::json(&Pending {
        job,
        source,
        prior_files,
    })
}

pub async fn pending(bucket: &Bucket) -> Result<Response> {
    let state = control(bucket).await?.value;
    let job = state.pending.clone().ok_or_else(Failure::missing)?;
    validate_job(&job)?;
    let source = source(bucket, &job.id).await?;
    pending_info(bucket, &state, job, source).await
}

pub async fn start(bucket: &Bucket, request: &mut Request) -> Result<Response> {
    let input: StartPublish = http::input(request, 4096).await?;
    if input.template != TEMPLATE {
        return Err(Failure::new(
            409,
            "Reload Studio to use the current renderer.",
        ));
    }
    let mut state = control(bucket).await?;
    if state
        .value
        .pending
        .as_ref()
        .is_some_and(|pending| pending.expires_ms > auth::now())
    {
        return Err(Failure::new(
            409,
            "Resume or cancel the pending publication first.",
        ));
    }
    let drafts = drafts::at_revision(bucket, request).await?;
    let previous = if let Some(current) = &state.value.current {
        source(bucket, &current.id).await?
    } else {
        let account = auth::account(bucket).await?.ok_or_else(Failure::server)?;
        Snapshot {
            site: account.value.initial_site,
            ..Snapshot::default()
        }
    };
    let source = Snapshot::prepare(Some(previous), &drafts.value, &input.action)?;
    SitePlan::new(&source)?;
    let serialized = serde_json::to_vec(&source)?;
    if serialized.len() > MAX_WORKSPACE_BYTES {
        return Err(Failure::new(413, "The publication source is too large."));
    }
    let job = PendingSummary {
        id: auth::token()?,
        template: TEMPLATE.into(),
        expires_ms: auth::now() + JOB_MS,
        action: input.action,
    };
    storage::put(bucket, &source_key(&job.id), serialized, storage::absent())
        .await?
        .ok_or_else(Failure::server)?;
    state.value.pending = Some(job.clone());
    let response = pending_info(bucket, &state.value, job, source).await?;
    update(bucket, state).await?;
    Ok(response)
}

pub async fn stage(bucket: &Bucket, request: &mut Request, id: &str) -> Result<Response> {
    let state = control(bucket).await?.value;
    let job = state
        .pending
        .filter(|job| job.id == id)
        .ok_or_else(Failure::conflict)?;
    validate_job(&job)?;
    let file: StagedFile = http::input(request, 2 * MAX_FILE_BYTES + 4096).await?;
    if !is_digest(&file.digest) {
        return Err(Failure::new(422, "Invalid publication digest."));
    }
    let source = source(bucket, id).await?;
    let plan = SitePlan::new(&source)?;
    let index = plan
        .routes()
        .position(|route| route == file.route)
        .ok_or_else(Failure::missing)?;
    let expected = plan.render(&file.route).ok_or_else(Failure::missing)?;
    if expected.len() > MAX_FILE_BYTES {
        return Err(Failure::new(
            413,
            "A generated page exceeds the publication size limit.",
        ));
    }
    if digest(&expected) != file.digest
        || file.content.as_ref().is_some_and(|body| *body != expected)
    {
        return Err(Failure::new(
            422,
            "The file differs from the server's rendering.",
        ));
    }
    let key = blob_key(&file.route, &file.digest);
    if let Some(content) = file.content {
        storage::put(bucket, &key, content.into_bytes(), storage::absent()).await?;
    } else if bucket.head(key).await?.is_none() {
        return Err(Failure::new(
            412,
            "The cached file is unavailable. Upload its content.",
        ));
    }
    let verified = format!("{}{index:04}/{}", receipts(id), file.digest);
    storage::put(bucket, &verified, Vec::new(), storage::absent()).await?;
    http::no_content()
}

pub async fn commit(bucket: &Bucket, id: &str) -> Result<Response> {
    let mut state = control(bucket).await?;
    if let Some(current) = &state.value.current
        && current.id == id
    {
        return http::json(current);
    }
    let job = state
        .value
        .pending
        .as_ref()
        .filter(|job| job.id == id)
        .ok_or_else(Failure::conflict)?;
    validate_job(job)?;
    let source = source(bucket, id).await?;
    let plan = SitePlan::new(&source)?;
    let prefix = receipts(id);
    let listing = bucket
        .list()
        .prefix(&prefix)
        .limit((MAX_FILES + 1) as u32)
        .execute()
        .await?;
    let objects = listing.objects();
    let routes: Vec<_> = plan.routes().collect();
    if listing.truncated() || routes.len() != objects.len() {
        return Err(Failure::new(
            409,
            "Verify every file before committing the publication.",
        ));
    }
    let mut files = BTreeMap::new();
    for object in objects {
        let key = object.key();
        let (position, hash) = key
            .strip_prefix(&prefix)
            .and_then(|tail| tail.split_once('/'))
            .ok_or_else(Failure::server)?;
        let index = position.parse::<usize>().map_err(|_| Failure::server())?;
        let route = routes.get(index).ok_or_else(Failure::server)?;
        if !is_digest(hash) || files.insert((*route).to_owned(), hash.to_owned()).is_some() {
            return Err(Failure::server());
        }
    }
    let summary = ReleaseSummary {
        id: id.into(),
        template: TEMPLATE.into(),
        created_ms: job.expires_ms - JOB_MS,
        action: job.action.clone(),
        articles: source.posts.keys().cloned().collect(),
        notes: source.notes.keys().cloned().collect(),
        file_count: files.len(),
    };
    let manifest = Release {
        summary: summary.clone(),
        aliases: source.aliases(),
        images: source.images.keys().cloned().collect(),
        files,
    };
    storage::insert(bucket, &release_key(id), &manifest).await?;
    if let Some(previous) = state.value.current.replace(summary.clone()) {
        state.value.history.insert(0, previous);
        state.value.history.truncate(24);
    }
    state.value.pending = None;
    if let Err(failure) = update(bucket, state).await {
        if failure.status == 409
            && current(bucket)
                .await?
                .is_some_and(|live| live.summary.id == id)
        {
            return http::json(&summary);
        }
        return Err(failure);
    }
    http::json(&summary)
}

pub async fn cancel(bucket: &Bucket, id: &str) -> Result<Response> {
    let mut state = control(bucket).await?;
    if state.value.pending.as_ref().is_none_or(|job| job.id != id) {
        return Err(Failure::conflict());
    }
    state.value.pending = None;
    update(bucket, state).await?;
    http::no_content()
}
