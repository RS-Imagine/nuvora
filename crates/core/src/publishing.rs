use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::{
    Drafts, Image, Invalid, Note, Post, Site, content::validate_addresses, managed_images,
};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum PublishAction {
    Article { slug: String },
    WithdrawArticle { slug: String },
    Note { slug: String },
    WithdrawNote { slug: String },
    Site,
    Rebuild,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    pub site: Site,
    pub posts: BTreeMap<String, Post>,
    pub notes: BTreeMap<String, Note>,
    pub images: BTreeMap<String, Image>,
}

impl Snapshot {
    pub fn prepare(
        previous: Option<Self>,
        drafts: &Drafts,
        action: &PublishAction,
    ) -> Result<Self, Invalid> {
        let mut next = previous.unwrap_or_else(|| Self {
            site: drafts.site.clone(),
            ..Self::default()
        });
        match action {
            PublishAction::Article { slug } => {
                let post = drafts
                    .posts
                    .get(slug)
                    .ok_or(Invalid("Save the article before publishing."))?;
                next.posts.retain(|prior, _| !post.aliases.contains(prior));
                next.posts.insert(slug.clone(), post.clone());
            }
            PublishAction::WithdrawArticle { slug } => {
                if next.posts.remove(slug).is_none() {
                    return Err(Invalid("This article is already offline."));
                }
            }
            PublishAction::Note { slug } => {
                let note = drafts
                    .notes
                    .get(slug)
                    .ok_or(Invalid("Save the field note before publishing."))?;
                next.notes.insert(slug.clone(), note.clone());
            }
            PublishAction::WithdrawNote { slug } => {
                if next.notes.remove(slug).is_none() {
                    return Err(Invalid("This field note is already offline."));
                }
            }
            PublishAction::Site => next.site = drafts.site.clone(),
            PublishAction::Rebuild => {}
        }
        validate_addresses(&next.posts)?;
        next.site.validate()?;
        let mut images = managed_images(&next.site.about);
        for post in next.posts.values() {
            images.extend(post.media());
        }
        for note in next.notes.values() {
            images.extend(managed_images(&note.markdown));
        }
        next.images = images
            .into_iter()
            .map(|id| {
                let image = drafts
                    .images
                    .get(&id)
                    .or_else(|| next.images.get(&id))
                    .ok_or(Invalid("A published entry refers to an unavailable image."))?;
                Ok((id, image.clone()))
            })
            .collect::<Result<_, Invalid>>()?;
        Ok(next)
    }

    pub fn aliases(&self) -> BTreeMap<String, String> {
        self.posts
            .values()
            .flat_map(|post| {
                post.aliases
                    .iter()
                    .map(|alias| (post_path(alias), post_path(&post.slug)))
            })
            .collect()
    }
}

pub fn post_path(slug: &str) -> String {
    format!("/post/{slug}/")
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReleaseSummary {
    pub id: String,
    pub template: String,
    pub created_ms: u64,
    pub action: PublishAction,
    pub articles: BTreeSet<String>,
    pub notes: BTreeSet<String>,
    pub file_count: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Publication {
    pub current: Option<ReleaseSummary>,
    pub history: Vec<ReleaseSummary>,
    pub pending: Option<PendingSummary>,
    pub renderer: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PendingSummary {
    pub id: String,
    pub template: String,
    pub expires_ms: u64,
    pub action: PublishAction,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Pending {
    pub job: PendingSummary,
    pub source: Snapshot,
    pub prior_files: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StagedFile {
    pub route: String,
    pub digest: String,
    pub content: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct HistoricalRelease {
    pub summary: ReleaseSummary,
    pub source: Snapshot,
}
