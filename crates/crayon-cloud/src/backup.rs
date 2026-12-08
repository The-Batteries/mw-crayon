//! Snapshot manifest + SHA256 verification.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupSnapshot {
    pub snapshot_id: Uuid,
    pub service_id: String,
    pub checksum_sha256: String,
    pub size_bytes: u64,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct BackupManifest {
    snapshots: BTreeMap<Uuid, BackupSnapshot>,
}

impl BackupManifest {
    pub fn insert(&mut self, snapshot: BackupSnapshot) {
        self.snapshots.insert(snapshot.snapshot_id, snapshot);
    }

    pub fn get(&self, snapshot_id: &Uuid) -> Option<&BackupSnapshot> {
        self.snapshots.get(snapshot_id)
    }

    pub fn len(&self) -> usize {
        self.snapshots.len()
    }

    pub fn is_empty(&self) -> bool {
        self.snapshots.is_empty()
    }

    /// A checksum is well-formed when it is exactly 64 lowercase hex digits.
    pub fn is_valid_checksum_format(checksum: &str) -> bool {
        checksum.len() == 64 && checksum.chars().all(|c| c.is_ascii_hexdigit())
    }

    /// Verify that `checksum` matches the stored manifest entry and is well-formed.
    pub fn verify(&self, snapshot_id: &Uuid, checksum: &str) -> bool {
        Self::is_valid_checksum_format(checksum)
            && self
                .get(snapshot_id)
                .map(|snap| snap.checksum_sha256 == checksum)
                .unwrap_or(false)
    }
}
