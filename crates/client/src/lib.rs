mod transport;
mod wire;

pub use transport::*;
pub use wire::*;

use nuvora_core::{
    DraftChange, Drafts, HistoricalRelease, Image, Pending, Publication, PublishAction,
    ReleaseSummary, StagedFile,
};
use serde::{Serialize, de::DeserializeOwned};

#[derive(Clone)]
pub struct Client<T> {
    transport: T,
}

impl<T: Transport> Client<T> {
    pub fn new(transport: T) -> Self {
        Self { transport }
    }

    async fn send(&self, request: Request) -> Result<Response, Error> {
        let response = self.transport.send(request).await?;
        if (200..300).contains(&response.status) {
            return Ok(response);
        }
        let message = serde_json::from_slice::<Problem>(&response.body)
            .map(|body| body.message)
            .unwrap_or_else(|_| "The server could not complete the request.".into());
        Err(Error::Api {
            status: response.status,
            message,
        })
    }

    async fn json<V: DeserializeOwned>(&self, request: Request) -> Result<V, Error> {
        let response = self.send(request).await?;
        Ok(serde_json::from_slice(&response.body)?)
    }

    async fn versioned<V: DeserializeOwned>(
        &self,
        request: Request,
    ) -> Result<Versioned<V>, Error> {
        let response = self.send(request).await?;
        let etag = response.etag.ok_or(Error::MissingRevision)?;
        let value = serde_json::from_slice(&response.body)?;
        Ok(Versioned { value, etag })
    }

    pub async fn status(&self) -> Result<SetupStatus, Error> {
        self.json(Request::get("/api/status")).await
    }

    pub async fn session(&self) -> Result<Session, Error> {
        self.json(Request::get("/api/session")).await
    }

    pub async fn setup(&self, token: &str, input: &Setup) -> Result<Session, Error> {
        let request = Request::json(Method::Post, "/api/auth/setup", input)?
            .header("Authorization", format!("Bearer {token}"));
        self.json(request).await
    }

    pub async fn login(&self, input: &Login) -> Result<Session, Error> {
        self.json(Request::json(Method::Post, "/api/auth/login", input)?)
            .await
    }

    pub async fn logout(&self, session: &Session) -> Result<(), Error> {
        self.send(Request::new(Method::Post, "/api/auth/logout").csrf(session))
            .await?;
        Ok(())
    }

    pub async fn update_account(
        &self,
        session: &Session,
        input: &AccountChange,
    ) -> Result<Session, Error> {
        self.json(Request::json(Method::Put, "/api/auth/account", input)?.csrf(session))
            .await
    }

    pub async fn drafts(&self) -> Result<Versioned<Drafts>, Error> {
        self.versioned(Request::get("/api/drafts")).await
    }

    pub async fn change_drafts(
        &self,
        session: &Session,
        revision: &str,
        change: &DraftChange,
    ) -> Result<Versioned<Drafts>, Error> {
        self.versioned(
            Request::json(Method::Post, "/api/drafts", change)?
                .csrf(session)
                .revision(revision),
        )
        .await
    }

    pub async fn upload_image(
        &self,
        session: &Session,
        revision: &str,
        name: &str,
        bytes: Vec<u8>,
    ) -> Result<Versioned<Image>, Error> {
        let name: String = url::form_urlencoded::byte_serialize(name.as_bytes()).collect();
        let request = Request::new(Method::Post, format!("/api/media?name={name}"))
            .csrf(session)
            .revision(revision)
            .body("application/octet-stream", bytes);
        self.versioned(request).await
    }

    pub async fn delete_image(
        &self,
        session: &Session,
        revision: &str,
        id: &str,
    ) -> Result<Versioned<Drafts>, Error> {
        self.versioned(
            Request::new(Method::Delete, format!("/api/media/{id}"))
                .csrf(session)
                .revision(revision),
        )
        .await
    }

    pub async fn publication(&self) -> Result<Publication, Error> {
        self.json(Request::get("/api/publish")).await
    }

    pub async fn historical_release(&self, id: &str) -> Result<HistoricalRelease, Error> {
        self.json(Request::get(format!("/api/publish/history/{id}")))
            .await
    }

    pub async fn pending(&self) -> Result<Pending, Error> {
        self.json(Request::get("/api/publish/pending")).await
    }

    pub async fn start(
        &self,
        session: &Session,
        revision: &str,
        template: &str,
        action: &PublishAction,
    ) -> Result<Pending, Error> {
        let input = StartPublish {
            template: template.into(),
            action: action.clone(),
        };
        self.json(
            Request::json(Method::Post, "/api/publish", &input)?
                .csrf(session)
                .revision(revision),
        )
        .await
    }

    pub async fn stage(
        &self,
        session: &Session,
        job: &str,
        file: &StagedFile,
    ) -> Result<(), Error> {
        let request =
            Request::json(Method::Put, format!("/api/publish/{job}/files"), file)?.csrf(session);
        self.send(request).await?;
        Ok(())
    }

    pub async fn commit(&self, session: &Session, job: &str) -> Result<ReleaseSummary, Error> {
        self.json(Request::new(Method::Post, format!("/api/publish/{job}/commit")).csrf(session))
            .await
    }

    pub async fn cancel(&self, session: &Session, job: &str) -> Result<(), Error> {
        self.send(Request::new(Method::Delete, format!("/api/publish/{job}")).csrf(session))
            .await?;
        Ok(())
    }

    pub async fn backup(&self) -> Result<Vec<u8>, Error> {
        Ok(self.send(Request::get("/api/backup")).await?.body)
    }

    pub async fn restore(
        &self,
        session: &Session,
        revision: &str,
        backup: Vec<u8>,
    ) -> Result<Versioned<Drafts>, Error> {
        self.versioned(
            Request::new(Method::Post, "/api/backup")
                .csrf(session)
                .revision(revision)
                .body("application/json", backup),
        )
        .await
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Versioned<T> {
    pub value: T,
    pub etag: String,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{message}")]
    Api { status: u16, message: String },
    #[error("Cannot connect to Nuvora.")]
    Transport,
    #[error("The server returned invalid data.")]
    Format(#[from] serde_json::Error),
    #[error("The server response is missing its revision.")]
    MissingRevision,
}

impl Error {
    pub fn status(&self) -> Option<u16> {
        match self {
            Self::Api { status, .. } => Some(*status),
            _ => None,
        }
    }
}

impl Request {
    fn json(
        method: Method,
        path: impl Into<String>,
        input: &impl Serialize,
    ) -> Result<Self, Error> {
        Ok(Self::new(method, path).body("application/json", serde_json::to_vec(input)?))
    }

    fn csrf(self, session: &Session) -> Self {
        self.header("X-CSRF-Token", &session.csrf)
    }

    fn revision(self, etag: &str) -> Self {
        self.header("If-Match", etag)
    }
}
