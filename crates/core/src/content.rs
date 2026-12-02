use std::collections::{BTreeMap, BTreeSet};

use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};
use url::Url;

use crate::{is_digest, managed_images};

pub const MAX_MARKDOWN: usize = 128 * 1024;
pub const MAX_WORKSPACE_BYTES: usize = 6 * 1024 * 1024;
pub const MAX_ENTRIES: usize = 500;
pub const MAX_IMAGES: usize = 500;
pub const MAX_IMAGE_BYTES: usize = 5 * 1024 * 1024;
pub const DEFAULT_SEED: &str = "#386a55";

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct Invalid(pub &'static str);

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PaletteStyle {
    Vivid,
    Tinted,
    #[default]
    Soft,
    Monochrome,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    Light,
    Dark,
    #[default]
    System,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct Site {
    pub title: String,
    pub tagline: String,
    pub author: String,
    pub about: String,
    pub origin: String,
    pub language: String,
    pub seed: String,
    pub palette: PaletteStyle,
    pub mode: ThemeMode,
}

impl Default for Site {
    fn default() -> Self {
        Self {
            title: "Nuvora".into(),
            tagline: "A quiet space for your thoughts.".into(),
            author: "Nuvora".into(),
            about: String::new(),
            origin: String::new(),
            language: "en".into(),
            seed: DEFAULT_SEED.into(),
            palette: PaletteStyle::Soft,
            mode: ThemeMode::System,
        }
    }
}

impl Site {
    pub fn validate(&self) -> Result<(), Invalid> {
        line(&self.title, 100, true)?;
        line(&self.tagline, 200, false)?;
        line(&self.author, 80, true)?;
        body(&self.about)?;
        if self.seed.len() != 7
            || !self.seed.starts_with('#')
            || !self.seed[1..].bytes().all(|byte| byte.is_ascii_hexdigit())
        {
            return Err(Invalid("Choose a six-digit hex seed colour."));
        }
        if self.language.len() > 24
            || self.language.is_empty()
            || !self.language.split('-').all(|part| {
                !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_alphanumeric())
            })
        {
            return Err(Invalid("Use a language tag such as en or zh-CN."));
        }
        let origin =
            Url::parse(&self.origin).map_err(|_| Invalid("Enter the site's absolute URL."))?;
        let secure = origin.scheme() == "https"
            || (origin.scheme() == "http"
                && matches!(origin.host_str(), Some("localhost" | "127.0.0.1" | "[::1]")));
        if !secure || origin.origin().ascii_serialization() != self.origin {
            return Err(Invalid(
                "Use a canonical HTTPS origin without a path or trailing slash.",
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct Post {
    pub slug: String,
    pub title: String,
    pub summary: String,
    pub markdown: String,
    pub date: String,
    pub authors: Vec<String>,
    pub tags: Vec<String>,
    pub category: String,
    pub aliases: Vec<String>,
    pub cover: Option<String>,
}

impl Post {
    pub fn validate(&self) -> Result<(), Invalid> {
        slug(&self.slug)?;
        line(&self.title, 160, true)?;
        line(&self.summary, 300, false)?;
        line(&self.category, 32, false)?;
        date(&self.date)?;
        body(&self.markdown)?;
        labels(&self.authors, 8, 80)?;
        labels(&self.tags, 12, 32)?;
        if self.aliases.len() > 20 {
            return Err(Invalid("An article can retain up to 20 former addresses."));
        }
        let mut taken = BTreeSet::from([self.slug.as_str()]);
        for alias in &self.aliases {
            slug(alias)?;
            if !taken.insert(alias) {
                return Err(Invalid("An article address is repeated."));
            }
        }
        if let Some(cover) = &self.cover {
            media_id(cover)?;
        }
        Ok(())
    }

    pub fn media(&self) -> BTreeSet<String> {
        let mut images = managed_images(&self.markdown);
        images.extend(self.cover.iter().cloned());
        images
    }

    pub fn byline<'a>(&'a self, site: &'a Site) -> Vec<&'a str> {
        if self.authors.is_empty() {
            vec![&site.author]
        } else {
            self.authors.iter().map(String::as_str).collect()
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct Note {
    pub slug: String,
    pub date: String,
    pub markdown: String,
    pub author: String,
}

impl Note {
    pub fn validate(&self) -> Result<(), Invalid> {
        slug(&self.slug)?;
        if self.date.len() != 16
            || NaiveDateTime::parse_from_str(&self.date, "%Y-%m-%d %H:%M").is_err()
        {
            return Err(Invalid("Use YYYY-MM-DD HH:MM for a field note."));
        }
        body(&self.markdown)?;
        line(&self.author, 80, false)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Image {
    pub id: String,
    pub name: String,
    pub bytes: usize,
    pub width: usize,
    pub height: usize,
}

impl Image {
    pub fn validate(&self) -> Result<(), Invalid> {
        media_id(&self.id)?;
        line(&self.name, 160, true)?;
        if self.bytes == 0
            || self.bytes > MAX_IMAGE_BYTES
            || self.width == 0
            || self.height == 0
            || self.width.saturating_mul(self.height) > 32_000_000
        {
            return Err(Invalid("Image exceeds byte or pixel limits."));
        }
        Ok(())
    }
}

pub fn media_id(id: &str) -> Result<&'static str, Invalid> {
    let (hash, ext) = id
        .split_once('.')
        .filter(|(hash, _)| is_digest(hash))
        .ok_or(Invalid("Invalid managed image address."))?;
    let _ = hash;
    match ext {
        "png" => Ok("image/png"),
        "jpg" => Ok("image/jpeg"),
        "webp" => Ok("image/webp"),
        "gif" => Ok("image/gif"),
        _ => Err(Invalid("Unsupported image type.")),
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Drafts {
    pub site: Site,
    pub posts: BTreeMap<String, Post>,
    pub notes: BTreeMap<String, Note>,
    pub images: BTreeMap<String, Image>,
    #[serde(default)]
    pub revision: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum DraftChange {
    SavePost {
        original: Option<String>,
        post: Post,
    },
    DeletePost {
        slug: String,
    },
    SaveNote {
        note: Note,
        existing: bool,
    },
    DeleteNote {
        slug: String,
    },
    SaveSite {
        site: Site,
    },
}

impl Drafts {
    pub fn validate(&self) -> Result<(), Invalid> {
        self.site.validate()?;
        self.check_size()?;
        for (key, post) in &self.posts {
            if key != &post.slug {
                return Err(Invalid("Article keys must match their addresses."));
            }
            post.validate()?;
            self.require_media(post.media())?;
        }
        for (key, note) in &self.notes {
            if key != &note.slug {
                return Err(Invalid("Field note keys must match their addresses."));
            }
            note.validate()?;
            self.require_media(managed_images(&note.markdown))?;
        }
        for (key, image) in &self.images {
            if key != &image.id {
                return Err(Invalid("The image identifier does not match its record."));
            }
            image.validate()?;
        }
        self.require_media(managed_images(&self.site.about))?;
        validate_addresses(&self.posts)
    }

    pub fn check_size(&self) -> Result<(), Invalid> {
        if self.posts.len() + self.notes.len() > MAX_ENTRIES || self.images.len() > MAX_IMAGES {
            return Err(Invalid("The library has reached its entry limit."));
        }
        Ok(())
    }

    pub fn require_media(&self, images: BTreeSet<String>) -> Result<(), Invalid> {
        if images.iter().any(|id| !self.images.contains_key(id)) {
            return Err(Invalid(
                "A managed image is missing from the image library.",
            ));
        }
        Ok(())
    }

    pub fn references(&self, id: &str) -> bool {
        self.posts.values().any(|post| post.media().contains(id))
            || self
                .notes
                .values()
                .any(|note| managed_images(&note.markdown).contains(id))
            || managed_images(&self.site.about).contains(id)
    }

    pub fn apply(&mut self, change: DraftChange) -> Result<(), Invalid> {
        match change {
            DraftChange::SavePost { original, mut post } => {
                post.validate()?;
                self.require_media(post.media())?;
                if let Some(original) = original.as_deref() {
                    let prior = self
                        .posts
                        .get(original)
                        .ok_or(Invalid("The article no longer exists."))?;
                    post.aliases = prior.aliases.clone();
                    post.aliases.retain(|alias| alias != &post.slug);
                    if original != post.slug {
                        post.aliases.push(original.to_owned());
                    }
                } else {
                    post.aliases.clear();
                }
                post.validate()?;
                let addresses: BTreeSet<&str> = std::iter::once(post.slug.as_str())
                    .chain(post.aliases.iter().map(String::as_str))
                    .collect();
                if self.posts.values().any(|entry| {
                    Some(entry.slug.as_str()) != original.as_deref()
                        && (addresses.contains(entry.slug.as_str())
                            || entry
                                .aliases
                                .iter()
                                .any(|alias| addresses.contains(alias.as_str())))
                }) {
                    return Err(Invalid("That article address is already in use."));
                }
                if let Some(previous) = original {
                    self.posts.remove(&previous);
                } else if self.posts.len() + self.notes.len() == MAX_ENTRIES {
                    return Err(Invalid("The library has reached its entry limit."));
                }
                self.posts.insert(post.slug.clone(), post);
            }
            DraftChange::DeletePost { slug } => {
                if self.posts.remove(&slug).is_none() {
                    return Err(Invalid("The article no longer exists."));
                }
            }
            DraftChange::SaveNote { note, existing } => {
                note.validate()?;
                self.require_media(managed_images(&note.markdown))?;
                if self.notes.contains_key(&note.slug) != existing {
                    return Err(Invalid(
                        "The field note address has changed or is already in use.",
                    ));
                }
                if !existing && self.posts.len() + self.notes.len() == MAX_ENTRIES {
                    return Err(Invalid("The library has reached its entry limit."));
                }
                self.notes.insert(note.slug.clone(), note);
            }
            DraftChange::DeleteNote { slug } => {
                if self.notes.remove(&slug).is_none() {
                    return Err(Invalid("The field note no longer exists."));
                }
            }
            DraftChange::SaveSite { site } => {
                site.validate()?;
                self.require_media(managed_images(&site.about))?;
                self.site = site;
            }
        }
        Ok(())
    }
}

pub(crate) fn validate_addresses(posts: &BTreeMap<String, Post>) -> Result<(), Invalid> {
    let mut used = BTreeSet::new();
    for post in posts.values() {
        for path in std::iter::once(&post.slug).chain(&post.aliases) {
            if !used.insert(path) {
                return Err(Invalid("Two articles share an address."));
            }
        }
    }
    Ok(())
}

pub fn slug(value: &str) -> Result<(), Invalid> {
    let valid = (1..=100).contains(&value.len())
        && value.as_bytes()[0].is_ascii_alphanumeric()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'));
    valid.then_some(()).ok_or(Invalid(
        "Use letters, numbers, hyphens or underscores for the address.",
    ))
}

pub fn slug_from_title(title: &str) -> String {
    let lowered = title.to_ascii_lowercase();
    lowered
        .split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
        .chars()
        .take(70)
        .collect()
}

fn date(value: &str) -> Result<(), Invalid> {
    if value.len() != 10 || NaiveDate::parse_from_str(value, "%Y-%m-%d").is_err() {
        return Err(Invalid("Use YYYY-MM-DD for the article date."));
    }
    Ok(())
}

fn line(value: &str, limit: usize, required: bool) -> Result<(), Invalid> {
    if required && value.trim().is_empty() {
        return Err(Invalid("Fill in the required title, name and date fields."));
    }
    if value.chars().count() > limit || value.chars().any(char::is_control) {
        return Err(Invalid(
            "A single-line field is too long or contains control characters.",
        ));
    }
    Ok(())
}

fn labels(values: &[String], count: usize, limit: usize) -> Result<(), Invalid> {
    let unique: BTreeSet<&str> = values.iter().map(String::as_str).collect();
    if unique.len() != values.len() || values.len() > count {
        return Err(Invalid("Remove duplicate or excess labels."));
    }
    for value in values {
        line(value, limit, true)?;
        if value.trim() != value {
            return Err(Invalid("Remove leading or trailing spaces from labels."));
        }
    }
    Ok(())
}

fn body(value: &str) -> Result<(), Invalid> {
    if value.len() > MAX_MARKDOWN || value.contains('\0') {
        return Err(Invalid(
            "Markdown must be valid text and fit within 128 KiB.",
        ));
    }
    Ok(())
}
