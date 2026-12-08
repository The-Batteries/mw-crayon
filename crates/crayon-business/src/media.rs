//! Media factory job stages (M18).

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaStage {
    Scripted,
    VoiceRendered,
    Subtitled,
    Published,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaJob {
    pub job_id: Uuid,
    pub title: String,
    pub license_spdx: String,
    pub stage: MediaStage,
}
