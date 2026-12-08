//! CRAYON Observability, Secret Redaction & Tamper-Evident Audit Chain (M19):
//! Scrubs secrets before emission and links audit records via SHA-256 hash chaining.
//!
//! Modules:
//! - [`redaction`]: token/key-value secret scrubbing (`redact_secrets`).
//! - [`audit_chain`]: SHA-256 hash-chained tamper-evident audit log.
//! - [`metrics`]: in-process counters, gauges, and histograms.
//! - [`cost`]: micro-USD (i64) cost accounting per universe.

pub mod audit_chain;
pub mod cost;
pub mod metrics;
pub mod redaction;

// Canonical re-exports required by workspace consumers.
pub use audit_chain::{AuditChainEntry, TamperEvidentAuditLog};
pub use redaction::redact_secrets;

/// Returns this crate's canonical name.
pub fn crate_name() -> &'static str {
    "crayon-observability"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crate_name_is_canonical() {
        assert_eq!(crate_name(), "crayon-observability");
    }

    #[test]
    fn secret_redaction_and_tamper_evident_chain() {
        let scrubbed = redact_secrets("call with sk-secret12345 and password=abc done");
        assert!(!scrubbed.contains("sk-secret12345"));
        assert!(!scrubbed.contains("abc"));
        assert!(scrubbed.contains("[REDACTED]"));

        let mut log = TamperEvidentAuditLog::default();
        log.append("usr_1", "deploy", "U08-CLOUD", "deploy token=topsecret");
        log.append("usr_1", "rotate", "U09-NETWORK", "rotated key");
        assert!(log.verify_chain().is_ok());
    }
}
