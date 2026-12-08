//! Tamper-evident audit log: SHA-256 hash-chained entries with redacted details.

use crate::redaction::redact_secrets;
use chrono::{DateTime, Utc};
use crayon_core::{CrayonError, CrayonResult};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// A single audit record linked to its predecessor via `prev_hash_hex`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditChainEntry {
    pub seq: u64,
    pub actor_id: String,
    pub action: String,
    pub universe: String,
    pub detail_redacted: String,
    pub prev_hash_hex: String,
    pub entry_hash_hex: String,
    pub timestamp: DateTime<Utc>,
}

/// Append-only audit log; any mutation of a recorded entry breaks verification.
#[derive(Debug, Default)]
pub struct TamperEvidentAuditLog {
    entries: Vec<AuditChainEntry>,
}

impl TamperEvidentAuditLog {
    pub fn append(
        &mut self,
        actor_id: &str,
        action: &str,
        universe: &str,
        raw_detail: &str,
    ) -> AuditChainEntry {
        let seq = (self.entries.len() as u64) + 1;
        let prev_hash_hex = self
            .entries
            .last()
            .map(|e| e.entry_hash_hex.clone())
            .unwrap_or_else(|| "0".repeat(64));
        let detail_redacted = redact_secrets(raw_detail);
        let timestamp = Utc::now();
        let entry_hash_hex = compute_entry_hash(
            seq,
            actor_id,
            action,
            universe,
            &detail_redacted,
            &prev_hash_hex,
            &timestamp,
        );
        let entry = AuditChainEntry {
            seq,
            actor_id: actor_id.to_string(),
            action: action.to_string(),
            universe: universe.to_string(),
            detail_redacted,
            prev_hash_hex,
            entry_hash_hex,
            timestamp,
        };
        self.entries.push(entry.clone());
        entry
    }

    pub fn entries(&self) -> &[AuditChainEntry] {
        &self.entries
    }

    pub fn entries_mut(&mut self) -> &mut Vec<AuditChainEntry> {
        &mut self.entries
    }

    pub fn verify_chain(&self) -> CrayonResult<()> {
        verify_chain(&self.entries)
    }
}

/// Verifies `prev_hash` linkage and recomputes every entry digest.
pub fn verify_chain(entries: &[AuditChainEntry]) -> CrayonResult<()> {
    let mut expected_prev = "0".repeat(64);
    for entry in entries {
        if entry.prev_hash_hex != expected_prev {
            return Err(CrayonError::DataIntegrity {
                message: format!("audit chain broken at seq {}", entry.seq),
            });
        }
        let recomputed = compute_entry_hash(
            entry.seq,
            &entry.actor_id,
            &entry.action,
            &entry.universe,
            &entry.detail_redacted,
            &entry.prev_hash_hex,
            &entry.timestamp,
        );
        if recomputed != entry.entry_hash_hex {
            return Err(CrayonError::DataIntegrity {
                message: format!("audit entry digest tampered at seq {}", entry.seq),
            });
        }
        expected_prev = entry.entry_hash_hex.clone();
    }
    Ok(())
}

fn compute_entry_hash(
    seq: u64,
    actor_id: &str,
    action: &str,
    universe: &str,
    detail: &str,
    prev_hash: &str,
    ts: &DateTime<Utc>,
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(seq.to_le_bytes());
    hasher.update(actor_id.as_bytes());
    hasher.update(b"|");
    hasher.update(action.as_bytes());
    hasher.update(b"|");
    hasher.update(universe.as_bytes());
    hasher.update(b"|");
    hasher.update(detail.as_bytes());
    hasher.update(b"|");
    hasher.update(prev_hash.as_bytes());
    hasher.update(b"|");
    hasher.update(ts.to_rfc3339().as_bytes());
    hex::encode(hasher.finalize())
}
