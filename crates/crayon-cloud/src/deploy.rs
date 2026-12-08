//! Deployment lifecycle records and status.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use url::Url;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeploymentStatus {
    Pending,
    Healthy,
    Failed,
    RolledBack,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeploymentRecord {
    pub deployment_id: Uuid,
    pub service_id: String,
    pub image_digest: String,
    pub previous_digest: Option<String>,
    pub domain_url: String,
    pub tls_enabled: bool,
    pub status: DeploymentStatus,
    pub created_at: DateTime<Utc>,
}

pub fn tls_enabled_for(domain_url: &str) -> bool {
    Url::parse(domain_url)
        .map(|parsed| parsed.scheme() == "https")
        .unwrap_or(false)
}
