use nuvora_core::{Image, MAX_IMAGE_BYTES, MAX_IMAGES, digest, media_id};
use url::Url;
use worker::{Bucket, Request, Response};

use super::{
    drafts,
    http::{self, Failure, Result},
    storage,
};

pub fn key(id: &str) -> String {
    format!("private/media/{id}")
}

pub fn inspect(name: String, bytes: &[u8]) -> Result<Image> {
    let ext = match bytes {
        bytes if bytes.starts_with(b"\x89PNG\r\n\x1a\n") => "png",
        [0xff, 0xd8, 0xff, ..] => "jpg",
        bytes if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") => "gif",
        bytes if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") => "webp",
        _ => return Err(Failure::new(415, "Upload a PNG, JPEG, GIF, or WebP image.")),
    };
    let size = imagesize::blob_size(bytes)
        .map_err(|_| Failure::new(422, "The image header is invalid."))?;
    let image = Image {
        id: format!("{}.{ext}", digest(bytes)),
        name,
        bytes: bytes.len(),
        width: size.width,
        height: size.height,
    };
    image.validate()?;
    Ok(image)
}

pub async fn upload(bucket: &Bucket, request: &mut Request, url: &Url) -> Result<Response> {
    let mut stored = drafts::at_revision(bucket, request).await?;
    let name = url
        .query_pairs()
        .find(|(name, _)| name == "name")
        .map(|(_, value)| value.into_owned())
        .unwrap_or_else(|| "Image".into());
    let bytes = http::limited_body(request, MAX_IMAGE_BYTES).await?;
    let image = inspect(name, &bytes)?;
    if let Some(existing) = stored.value.images.get(&image.id) {
        return http::revision(existing, &stored.etag);
    }
    if stored.value.images.len() == MAX_IMAGES {
        return Err(Failure::new(422, "The image library is full."));
    }
    storage::put(bucket, &key(&image.id), bytes, storage::absent()).await?;
    stored.value.images.insert(image.id.clone(), image.clone());
    let etag = drafts::save(bucket, &mut stored).await?;
    http::revision(&image, &etag)
}

pub async fn delete(bucket: &Bucket, request: &Request, id: &str) -> Result<Response> {
    media_id(id).map_err(|_| Failure::missing())?;
    let mut stored = drafts::at_revision(bucket, request).await?;
    if !stored.value.images.contains_key(id) {
        return Err(Failure::missing());
    }
    if stored.value.references(id) || super::publish::protects_image(bucket, id).await? {
        return Err(Failure::new(
            409,
            "Remove this image from drafts and published content before removing it from the library.",
        ));
    }
    stored.value.images.remove(id);
    // Bytes remain available to historical releases and partially completed restores.
    let etag = drafts::save(bucket, &mut stored).await?;
    http::revision(&stored.value, &etag)
}

pub async fn private_file(bucket: &Bucket, request: &Request, id: &str) -> Result<Response> {
    media_id(id).map_err(|_| Failure::missing())?;
    if !drafts::read(bucket).await?.value.images.contains_key(id) {
        return Err(Failure::missing());
    }
    file(bucket, request, id, false).await
}

pub async fn file(bucket: &Bucket, request: &Request, id: &str, public: bool) -> Result<Response> {
    let mime = media_id(id).map_err(|_| Failure::missing())?;
    let verbatim = id.split_once('.').ok_or_else(Failure::missing)?.0;
    let cache = if public {
        "public, max-age=0, must-revalidate"
    } else {
        "no-store"
    };
    super::public::serve_blob(bucket, request, &key(id), mime, cache, verbatim, 200).await
}
