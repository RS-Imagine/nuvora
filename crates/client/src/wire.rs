use std::collections::BTreeMap;

use nuvora_core::{Drafts, PublishAction};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Session {
    pub email: String,
    pub csrf: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Login {
    pub email: String,
    pub password: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Setup {
    pub email: String,
    pub password: String,
    pub title: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccountChange {
    pub email: String,
    pub current_password: String,
    pub new_password: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SetupStatus {
    pub initialized: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Problem {
    pub message: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StartPublish {
    pub template: String,
    pub action: PublishAction,
}

pub const BACKUP_VERSION: u32 = 1;
pub const MAX_BACKUP_BYTES: usize = 24 * 1024 * 1024;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Backup {
    pub version: u32,
    pub checksum: String,
    pub content: BackupContent,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackupContent {
    pub drafts: Drafts,
    pub images: BTreeMap<String, String>,
}
