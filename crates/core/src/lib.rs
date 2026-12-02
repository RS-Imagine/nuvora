mod content;
mod markdown;
mod publishing;

pub use chrono::NaiveDate;
pub use content::*;
pub use markdown::{Heading, Markup, managed_images, markdown, plain_text};
pub use publishing::*;

pub fn digest(bytes: impl AsRef<[u8]>) -> String {
    blake3::hash(bytes.as_ref()).to_hex().to_string()
}

pub fn is_digest(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// Stable, URL-safe identifier for a display name.
pub fn author_id(author: &str) -> String {
    digest(author)[..32].to_owned()
}
