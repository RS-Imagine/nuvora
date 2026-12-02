use futures_util::StreamExt;
use nuvora_client::Problem;
use serde::{Serialize, de::DeserializeOwned};
use worker::{Headers, Request, Response, wasm_bindgen::JsValue};

pub type Result<T> = std::result::Result<T, Failure>;

#[derive(Debug)]
pub struct Failure {
    pub status: u16,
    message: &'static str,
}

impl Failure {
    pub const fn new(status: u16, message: &'static str) -> Self {
        Self { status, message }
    }

    pub const fn conflict() -> Self {
        Self::new(409, "The state changed. Refresh and try again.")
    }

    pub const fn missing() -> Self {
        Self::new(404, "The requested item does not exist.")
    }

    pub const fn server() -> Self {
        Self::new(500, "Nuvora could not complete the operation.")
    }

    pub fn response(self) -> worker::Result<Response> {
        let problem = Problem {
            message: self.message.to_owned(),
        };
        let mut response = Response::from_json(&problem)?.with_status(self.status);
        secure(&mut response)?;
        response.headers_mut().set("Cache-Control", "no-store")?;
        Ok(response)
    }
}

impl From<worker::Error> for Failure {
    fn from(error: worker::Error) -> Self {
        // Worker errors from the R2, crypto, and streaming adapters contain infrastructure
        // diagnostics. Request fields are never passed to this logger.
        worker::console_error!("Nuvora platform operation failed: {error}");
        Self::server()
    }
}

impl From<JsValue> for Failure {
    fn from(error: JsValue) -> Self {
        Self::from(worker::Error::from(error))
    }
}

impl From<serde_json::Error> for Failure {
    fn from(_: serde_json::Error) -> Self {
        Self::server()
    }
}

impl From<nuvora_core::Invalid> for Failure {
    fn from(error: nuvora_core::Invalid) -> Self {
        Self::new(422, error.0)
    }
}

pub fn json(value: &impl Serialize) -> Result<Response> {
    let mut response = Response::from_json(value)?;
    response.headers_mut().set("Cache-Control", "no-store")?;
    secure(&mut response)?;
    Ok(response)
}

pub fn revision(value: &impl Serialize, etag: &str) -> Result<Response> {
    let mut response = json(value)?;
    response.headers_mut().set("ETag", &format!("\"{etag}\""))?;
    Ok(response)
}

pub fn no_content() -> Result<Response> {
    let mut response = Response::builder().with_status(204).empty();
    response.headers_mut().set("Cache-Control", "no-store")?;
    secure(&mut response)?;
    Ok(response)
}

pub fn secure(response: &mut Response) -> worker::Result<()> {
    let headers = response.headers_mut();
    headers.set("X-Content-Type-Options", "nosniff")?;
    headers.set("X-Frame-Options", "DENY")?;
    headers.set("Referrer-Policy", "no-referrer")?;
    headers.set(
        "Permissions-Policy",
        "camera=(), microphone=(), geolocation=()",
    )?;
    Ok(())
}

pub fn content_headers(mime: &str, cache: &str, etag: &str) -> Result<Headers> {
    let headers = Headers::new();
    headers.set("Content-Type", mime)?;
    headers.set("Cache-Control", cache)?;
    headers.set("ETag", &format!("\"{etag}\""))?;
    Ok(headers)
}

pub fn not_modified(request: &Request, etag: &str) -> Result<bool> {
    let header = request.headers().get("If-None-Match")?.unwrap_or_default();
    let quoted = format!("\"{etag}\"");
    Ok(header
        .split(',')
        .map(str::trim)
        .any(|part| part == "*" || part.trim_start_matches("W/") == quoted))
}

pub fn must_match(request: &Request, etag: &str) -> Result<()> {
    let expected = format!("\"{etag}\"");
    match request.headers().get("If-Match")? {
        None => Err(Failure::new(428, "Reload to obtain the current revision.")),
        Some(provided) if provided == expected => Ok(()),
        _ => Err(Failure::conflict()),
    }
}

pub async fn input<T: DeserializeOwned>(request: &mut Request, max: usize) -> Result<T> {
    let mime = request.headers().get("Content-Type")?.unwrap_or_default();
    if !mime
        .split(';')
        .next()
        .is_some_and(|value| value.trim().eq_ignore_ascii_case("application/json"))
    {
        return Err(Failure::new(415, "Send JSON data for this request."));
    }
    let bytes = limited_body(request, max).await?;
    serde_json::from_slice(&bytes).map_err(|_| Failure::new(400, "The request body is invalid."))
}

pub async fn limited_body(request: &mut Request, max: usize) -> Result<Vec<u8>> {
    let length = request
        .headers()
        .get("Content-Length")?
        .and_then(|value| value.parse::<usize>().ok());
    if length.is_some_and(|size| size > max) {
        return Err(Failure::new(413, "The request is too large."));
    }
    let mut stream = request
        .stream()
        .map_err(|_| Failure::new(400, "The request body is missing."))?;
    let mut bytes = Vec::with_capacity(length.unwrap_or_default().min(8192));
    while let Some(chunk) = stream.next().await {
        let chunk = chunk?;
        if chunk.len() > max.saturating_sub(bytes.len()) {
            return Err(Failure::new(413, "The request is too large."));
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}
