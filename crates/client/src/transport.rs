use std::{collections::BTreeMap, future::Future};

use crate::Error;

pub trait Transport {
    fn send(&self, request: Request) -> impl Future<Output = Result<Response, Error>>;
}

#[derive(Clone, Copy, Debug)]
pub enum Method {
    Get,
    Post,
    Put,
    Delete,
}

impl Method {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Delete => "DELETE",
        }
    }
}

pub struct Request {
    pub method: Method,
    pub path: String,
    pub headers: BTreeMap<String, String>,
    pub body: Option<Vec<u8>>,
}

impl Request {
    pub fn new(method: Method, path: impl Into<String>) -> Self {
        Self {
            method,
            path: path.into(),
            headers: BTreeMap::new(),
            body: None,
        }
    }

    pub fn get(path: impl Into<String>) -> Self {
        Self::new(Method::Get, path)
    }

    pub(crate) fn header(mut self, key: &str, value: impl Into<String>) -> Self {
        self.headers.insert(key.into(), value.into());
        self
    }

    pub(crate) fn body(mut self, mime: &str, bytes: Vec<u8>) -> Self {
        self.body = Some(bytes);
        self.header("Content-Type", mime)
    }
}

pub struct Response {
    pub status: u16,
    pub etag: Option<String>,
    pub body: Vec<u8>,
}

#[cfg(all(feature = "web", target_arch = "wasm32"))]
pub use browser::Browser;

#[cfg(all(feature = "web", target_arch = "wasm32"))]
mod browser {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;
    use web_sys::{RequestCredentials, RequestInit, js_sys::Uint8Array};

    use super::*;

    #[derive(Clone, Copy, Default)]
    pub struct Browser;

    impl Transport for Browser {
        async fn send(&self, request: Request) -> Result<Response, Error> {
            let options = RequestInit::new();
            options.set_method(request.method.as_str());
            options.set_credentials(RequestCredentials::SameOrigin);
            if let Some(body) = &request.body {
                options.set_body_opt_u8_array(Some(&Uint8Array::from(body.as_slice())));
            }
            let outbound = web_sys::Request::new_with_str_and_init(&request.path, &options)
                .map_err(|_| Error::Transport)?;
            for (name, value) in request.headers {
                outbound
                    .headers()
                    .set(&name, &value)
                    .map_err(|_| Error::Transport)?;
            }
            let window = web_sys::window().ok_or(Error::Transport)?;
            let result = JsFuture::from(window.fetch_with_request(&outbound))
                .await
                .map_err(|_| Error::Transport)?
                .dyn_into::<web_sys::Response>()
                .map_err(|_| Error::Transport)?;
            let etag = result.headers().get("ETag").map_err(|_| Error::Transport)?;
            let buffer = JsFuture::from(result.array_buffer().map_err(|_| Error::Transport)?)
                .await
                .map_err(|_| Error::Transport)?;
            Ok(Response {
                status: result.status(),
                etag,
                body: Uint8Array::new(&buffer).to_vec(),
            })
        }
    }
}
