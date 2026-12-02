use nuvora_client::{AccountChange, Login, Session, Setup, SetupStatus};
use nuvora_core::{Site, digest, is_digest};
use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;
use url::Url;
use worker::{
    Bucket, Env, Method, Request, Response,
    js_sys::{Array, Date, Object, Reflect, Uint8Array},
    wasm_bindgen::{JsCast, JsValue},
    wasm_bindgen_futures::JsFuture,
    web_sys::{Crypto, CryptoKey, WorkerGlobalScope},
};

use super::{
    drafts,
    http::{self, Failure, Result},
    storage::{self, Stored},
};

const ACCOUNT: &str = "private/account.json";
const COOKIE: &str = "__Host-nuvora_session";
const SESSION_SECONDS: u32 = 7 * 24 * 60 * 60;
// Hosted Cloudflare Workers cap PBKDF2 at 100,000 iterations.
const PBKDF2_ITERATIONS: u32 = 100_000;
const AUTH_BYTES: usize = 16 * 1024;

#[derive(Serialize, Deserialize)]
pub struct Account {
    email: String,
    salt: String,
    hash: String,
    iterations: u32,
    version: String,
    pub initial_site: Site,
}

#[derive(Serialize, Deserialize)]
struct StoredSession {
    csrf: String,
    version: String,
    expires_ms: u64,
}

pub async fn account(bucket: &Bucket) -> Result<Option<Stored<Account>>> {
    storage::read(bucket, ACCOUNT, AUTH_BYTES).await
}

pub async fn status(bucket: &Bucket) -> Result<Response> {
    http::json(&SetupStatus {
        initialized: bucket.head(ACCOUNT).await?.is_some(),
    })
}

pub async fn authenticate(
    request: &mut Request,
    url: &Url,
    env: &Env,
    bucket: &Bucket,
    setup: bool,
) -> Result<Response> {
    same_origin(request, url)?;
    let ip = request
        .headers()
        .get("CF-Connecting-IP")?
        .unwrap_or_else(|| "local".into());
    if !env.rate_limiter("LOGIN_LIMITER")?.limit(ip).await?.success {
        return Err(Failure::new(
            429,
            "Too many attempts. Try again in a minute.",
        ));
    }
    if setup {
        let expected = env
            .secret("SETUP_TOKEN")
            .map_err(|_| Failure::new(503, "Set the setup secret to initialize Studio."))?
            .to_string();
        if !(16..=128).contains(&expected.len()) {
            return Err(Failure::new(
                503,
                "The setup secret must be 16 to 128 bytes.",
            ));
        }
        let supplied = request.headers().get("Authorization")?.unwrap_or_default();
        if !supplied
            .strip_prefix("Bearer ")
            .is_some_and(|value| same_secret(value, &expected))
        {
            return Err(Failure::new(403, "The setup key is incorrect."));
        }
        let input: Setup = http::input(request, 4096).await?;
        let email = normalize_email(&input.email)?;
        validate_password(&input.password)?;
        let initial_site = Site {
            title: input.title.trim().to_owned(),
            origin: url.origin().ascii_serialization(),
            ..Site::default()
        };
        initial_site.validate()?;
        let salt = token()?;
        let hash = password_hash(&input.password, &salt, PBKDF2_ITERATIONS).await?;
        let account = Account {
            email,
            salt,
            hash,
            iterations: PBKDF2_ITERATIONS,
            version: token()?,
            initial_site,
        };
        storage::insert(bucket, ACCOUNT, &account)
            .await?
            .ok_or_else(Failure::conflict)?;
        drafts::initialize(bucket, &account.initial_site).await?;
        return establish(bucket, &account).await;
    }

    let input: Login = http::input(request, 4096).await?;
    let email = input.email.trim().to_ascii_lowercase();
    let failure = || Failure::new(401, "Email or password is incorrect.");
    if input.password.is_empty() || input.password.len() > 128 {
        return Err(failure());
    }
    let saved = account(bucket).await?;
    let (salt, iterations) = saved
        .as_ref()
        .map(|saved| (saved.value.salt.as_str(), saved.value.iterations))
        .unwrap_or(("nuvora-uninitialized-account", PBKDF2_ITERATIONS));
    let hash = password_hash(&input.password, salt, iterations).await?;
    let saved = saved.ok_or_else(failure)?;
    if !same_secret(&hash, &saved.value.hash) || !same_secret(&email, &saved.value.email) {
        return Err(failure());
    }
    drafts::initialize(bucket, &saved.value.initial_site).await?;
    establish(bucket, &saved.value).await
}

pub async fn require(request: &Request, url: &Url, bucket: &Bucket) -> Result<Session> {
    let denied = || Failure::new(401, "Sign in to continue.");
    let token = cookie_token(request)?.ok_or_else(denied)?;
    let saved: Stored<StoredSession> = storage::read(bucket, &session_key(&token), AUTH_BYTES)
        .await?
        .ok_or_else(denied)?;
    let account = account(bucket).await?.ok_or_else(denied)?.value;
    if saved.value.expires_ms <= now() || !same_secret(&saved.value.version, &account.version) {
        return Err(denied());
    }
    if !matches!(request.method(), Method::Get | Method::Head) {
        same_origin(request, url)?;
        let provided = request.headers().get("X-CSRF-Token")?.unwrap_or_default();
        if !same_secret(&provided, &saved.value.csrf) {
            return Err(Failure::new(403, "Refresh Studio and try again."));
        }
    }
    Ok(Session {
        email: account.email,
        csrf: saved.value.csrf,
    })
}

pub async fn logout(request: &Request, bucket: &Bucket) -> Result<Response> {
    if let Some(token) = cookie_token(request)? {
        bucket.delete(session_key(&token)).await?;
    }
    let mut response = http::no_content()?;
    response.headers_mut().set("Set-Cookie", &cookie("", 0))?;
    Ok(response)
}

pub async fn update(request: &mut Request, bucket: &Bucket) -> Result<Response> {
    let input: AccountChange = http::input(request, 4096).await?;
    let mut saved = account(bucket).await?.ok_or_else(Failure::server)?;
    let account = &mut saved.value;
    if input.current_password.len() > 128
        || input.current_password.is_empty()
        || !same_secret(
            &password_hash(&input.current_password, &account.salt, account.iterations).await?,
            &account.hash,
        )
    {
        return Err(Failure::new(403, "The current password is incorrect."));
    }
    account.email = normalize_email(&input.email)?;
    if !input.new_password.is_empty() {
        validate_password(&input.new_password)?;
        account.salt = token()?;
        account.iterations = PBKDF2_ITERATIONS;
        account.hash =
            password_hash(&input.new_password, &account.salt, account.iterations).await?;
    }
    account.version = token()?;
    storage::replace(bucket, ACCOUNT, &saved, AUTH_BYTES).await?;
    establish(bucket, &saved.value).await
}

async fn establish(bucket: &Bucket, account: &Account) -> Result<Response> {
    let token = token()?;
    let session = StoredSession {
        csrf: super::auth::token()?,
        version: account.version.clone(),
        expires_ms: now() + u64::from(SESSION_SECONDS) * 1000,
    };
    storage::insert(bucket, &session_key(&token), &session)
        .await?
        .ok_or_else(Failure::server)?;
    let mut response = http::json(&Session {
        email: account.email.clone(),
        csrf: session.csrf,
    })?;
    response
        .headers_mut()
        .set("Set-Cookie", &cookie(&token, SESSION_SECONDS))?;
    Ok(response)
}

fn same_origin(request: &Request, url: &Url) -> Result<()> {
    if request.headers().get("Origin")?.as_deref()
        == Some(url.origin().ascii_serialization().as_str())
    {
        Ok(())
    } else {
        Err(Failure::new(
            403,
            "This request must come from Studio on this site.",
        ))
    }
}

fn normalize_email(email: &str) -> Result<String> {
    let email = email.trim().to_ascii_lowercase();
    let valid = email.is_ascii()
        && email.len() <= 254
        && !email
            .bytes()
            .any(|byte| byte.is_ascii_control() || byte.is_ascii_whitespace())
        && email.split_once('@').is_some_and(|(local, domain)| {
            !local.is_empty()
                && !domain.contains('@')
                && domain
                    .split_once('.')
                    .is_some_and(|(first, last)| !first.is_empty() && !last.is_empty())
        });
    if valid {
        Ok(email)
    } else {
        Err(Failure::new(422, "Enter a valid email address."))
    }
}

fn validate_password(password: &str) -> Result<()> {
    if password.chars().count() >= 12 && password.len() <= 128 {
        Ok(())
    } else {
        Err(Failure::new(
            422,
            "Use at least 12 characters and at most 128 bytes for your password.",
        ))
    }
}

fn cookie(token: &str, age: u32) -> String {
    format!("{COOKIE}={token}; Path=/; HttpOnly; Secure; SameSite=Strict; Max-Age={age}")
}

fn cookie_token(request: &Request) -> Result<Option<String>> {
    let header = request.headers().get("Cookie")?.unwrap_or_default();
    Ok(header
        .split(';')
        .filter_map(|pair| pair.trim().split_once('='))
        .find_map(|(name, value)| (name == COOKIE && is_digest(value)).then(|| value.to_owned())))
}

fn session_key(token: &str) -> String {
    format!("private/sessions/{}", digest(token))
}

pub fn now() -> u64 {
    Date::now() as u64
}

fn crypto() -> Result<Crypto> {
    Ok(worker::js_sys::global()
        .unchecked_into::<WorkerGlobalScope>()
        .crypto()?)
}

pub fn token() -> Result<String> {
    let mut bytes = [0; 32];
    crypto()?.get_random_values_with_u8_array(&mut bytes)?;
    Ok(hex(&bytes))
}

fn same_secret(first: &str, second: &str) -> bool {
    let first = blake3::hash(first.as_bytes());
    let second = blake3::hash(second.as_bytes());
    bool::from(first.as_bytes().ct_eq(second.as_bytes()))
}

// Adapted from CloudInk's Web Crypto PBKDF2 integration under the MIT license.
async fn password_hash(password: &str, salt: &str, iterations: u32) -> Result<String> {
    let crypto = crypto()?.subtle();
    let password = Uint8Array::from(password.as_bytes());
    let usage = Array::of1(&"deriveBits".into());
    let key: CryptoKey = JsFuture::from(crypto.import_key_with_str(
        "raw",
        password.unchecked_ref(),
        "PBKDF2",
        false,
        &usage,
    )?)
    .await?
    .dyn_into()?;
    let options = Object::new();
    Reflect::set(&options, &"name".into(), &"PBKDF2".into())?;
    Reflect::set(&options, &"hash".into(), &"SHA-256".into())?;
    Reflect::set(&options, &"salt".into(), &Uint8Array::from(salt.as_bytes()))?;
    Reflect::set(&options, &"iterations".into(), &JsValue::from(iterations))?;
    let bits = JsFuture::from(crypto.derive_bits_with_object(&options, &key, 256)?).await?;
    Ok(hex(&Uint8Array::new(&bits).to_vec()))
}

fn hex(bytes: &[u8]) -> String {
    let digits = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        output.push(char::from(digits[usize::from(byte >> 4)]));
        output.push(char::from(digits[usize::from(byte & 0x0f)]));
    }
    output
}
