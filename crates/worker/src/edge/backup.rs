use std::collections::BTreeMap;

use base64::{Engine, engine::general_purpose::STANDARD};
use nuvora_client::{BACKUP_VERSION, Backup, BackupContent, MAX_BACKUP_BYTES};
use nuvora_core::{MAX_IMAGE_BYTES, digest};
use worker::{Bucket, Request, Response};

use super::{
    drafts,
    http::{self, Failure, Result},
    media, storage,
};

pub async fn export(bucket: &Bucket) -> Result<Response> {
    let mut stored = drafts::read(bucket).await?.value;
    stored.revision = 0;
    let mut accumulated = serde_json::to_vec(&stored)?.len();
    let mut images = BTreeMap::new();
    for image in stored.images.values() {
        accumulated = accumulated.saturating_add(image.bytes.div_ceil(3) * 4 + 100);
        if accumulated > MAX_BACKUP_BYTES {
            return Err(Failure::new(
                413,
                "This library is too large for a single-file backup.",
            ));
        }
        let bytes = storage::bytes(bucket, &media::key(&image.id), MAX_IMAGE_BYTES)
            .await?
            .ok_or_else(Failure::server)?;
        images.insert(image.id.clone(), STANDARD.encode(bytes));
    }
    let content = BackupContent {
        drafts: stored,
        images,
    };
    let backup = Backup {
        version: BACKUP_VERSION,
        checksum: digest(serde_json::to_vec(&content)?),
        content,
    };
    let mut response = http::json(&backup)?;
    response.headers_mut().set(
        "Content-Disposition",
        "attachment; filename=nuvora-backup.json",
    )?;
    Ok(response)
}

pub async fn restore(bucket: &Bucket, request: &mut Request) -> Result<Response> {
    let mut destination = drafts::at_revision(bucket, request).await?;
    let backup: Backup = http::input(request, MAX_BACKUP_BYTES).await?;
    if backup.version != BACKUP_VERSION
        || backup.checksum != digest(serde_json::to_vec(&backup.content)?)
    {
        return Err(Failure::new(
            422,
            "The backup version or checksum is invalid.",
        ));
    }
    let BackupContent {
        drafts: source,
        images,
    } = backup.content;
    source.validate()?;
    if source.images.len() != images.len() {
        return Err(Failure::new(
            422,
            "The backup image manifest is incomplete.",
        ));
    }
    merge(&mut destination.value.posts, source.posts)?;
    merge(&mut destination.value.notes, source.notes)?;
    merge(&mut destination.value.images, source.images.clone())?;
    destination.value.site = source.site;
    destination.value.validate()?;
    for (id, encoded) in images {
        let expected = source
            .images
            .get(&id)
            .ok_or(Failure::new(422, "Unlisted image in the backup."))?;
        let bytes = STANDARD
            .decode(encoded)
            .map_err(|_| Failure::new(422, "Invalid image encoding in the backup."))?;
        if media::inspect(expected.name.clone(), &bytes)? != *expected {
            return Err(Failure::new(
                422,
                "An image does not match its backup record.",
            ));
        }
        storage::put(bucket, &media::key(&id), bytes, storage::absent()).await?;
    }
    let etag = drafts::save(bucket, &mut destination).await?;
    http::revision(&destination.value, &etag)
}

fn merge<T: PartialEq>(
    destination: &mut BTreeMap<String, T>,
    source: BTreeMap<String, T>,
) -> Result<()> {
    for (id, value) in source {
        if let Some(existing) = destination.get(&id) {
            if *existing != value {
                return Err(Failure::new(
                    409,
                    "The backup contains a different version of an existing draft or image.",
                ));
            }
        } else {
            destination.insert(id, value);
        }
    }
    Ok(())
}
