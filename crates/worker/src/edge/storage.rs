use serde::{Serialize, de::DeserializeOwned};
use worker::{Bucket, Conditional};

use super::http::{Failure, Result};

pub struct Stored<T> {
    pub value: T,
    pub etag: String,
}

impl<T> Stored<T> {
    pub fn condition(&self) -> Conditional {
        Conditional {
            etag_matches: Some(self.etag.clone()),
            ..Conditional::default()
        }
    }
}

pub async fn read<T: DeserializeOwned>(
    bucket: &Bucket,
    key: &str,
    max: usize,
) -> Result<Option<Stored<T>>> {
    let Some(object) = bucket.get(key).execute().await? else {
        return Ok(None);
    };
    if object.size() > max as u64 {
        return Err(Failure::server());
    }
    let body = object.body().ok_or_else(Failure::server)?;
    let value = serde_json::from_slice(&body.bytes().await?)?;
    Ok(Some(Stored {
        value,
        etag: object.etag(),
    }))
}

pub async fn bytes(bucket: &Bucket, key: &str, max: usize) -> Result<Option<Vec<u8>>> {
    let Some(object) = bucket.get(key).execute().await? else {
        return Ok(None);
    };
    if object.size() > max as u64 {
        return Err(Failure::server());
    }
    Ok(Some(
        object.body().ok_or_else(Failure::server)?.bytes().await?,
    ))
}

pub fn absent() -> Conditional {
    Conditional {
        etag_does_not_match: Some("*".into()),
        ..Conditional::default()
    }
}

pub async fn put(
    bucket: &Bucket,
    key: &str,
    data: Vec<u8>,
    condition: Conditional,
) -> Result<Option<String>> {
    Ok(bucket
        .put(key, data)
        .only_if(condition)
        .execute()
        .await?
        .map(|object| object.etag()))
}

pub async fn insert(bucket: &Bucket, key: &str, data: &impl Serialize) -> Result<Option<String>> {
    put(bucket, key, serde_json::to_vec(data)?, absent()).await
}

pub async fn replace<T: Serialize>(
    bucket: &Bucket,
    key: &str,
    value: &Stored<T>,
    max: usize,
) -> Result<String> {
    let data = serde_json::to_vec(&value.value)?;
    if data.len() > max {
        return Err(Failure::new(413, "The library exceeds its storage budget."));
    }
    put(bucket, key, data, value.condition())
        .await?
        .ok_or_else(Failure::conflict)
}
