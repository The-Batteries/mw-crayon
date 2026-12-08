//! Managed host enrollment with pinned SSH host-key verification.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HostTrust {
    Trusted,
    Revoked,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManagedHost {
    pub host_id: String,
    pub address: String,
    pub ssh_fingerprint_sha256: String,
    pub trust: HostTrust,
    pub enrolled_at: DateTime<Utc>,
}

pub fn is_valid_ssh_fingerprint(fingerprint: &str) -> bool {
    fingerprint.starts_with("SHA256:")
}
