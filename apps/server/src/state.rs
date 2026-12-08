//! Shared application state for crayon-server (T47/T70).
//! Holds Arc<Mutex<...>> for all universe services.

use crayon_business::{BillingLedger, OutreachComplianceGate, ReachInbox, ReachRegistry};
use crayon_cloud::CloudControlPlane;
use crayon_knowledge::KnowledgeVault;
use crayon_observability::{redact_secrets, TamperEvidentAuditLog};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// Shared secret used to sign/verify HMAC-SHA256 bearer tokens.
pub const BEARER_SECRET: &[u8] = b"crayon-server-bearer-secret-v1";

/// Snapshot structure for durable persistence.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateSnapshot {
    pub audit_entries: Vec<crayon_observability::AuditChainEntry>,
    pub ledger_entries: Vec<crayon_business::LedgerEntry>,
    pub reach_inbox_items: Vec<crayon_business::ReachInboxItem>,
}

#[derive(Clone)]
pub struct AppState {
    /// Tamper-evident audit log with secret redaction
    pub audit: Arc<Mutex<TamperEvidentAuditLog>>,
    /// Knowledge vault for document storage and search
    pub knowledge: Arc<Mutex<KnowledgeVault>>,
    /// Cloud control plane for host enrollment and deployments
    pub cloud: Arc<Mutex<CloudControlPlane>>,
    /// Billing ledger for decimal-only accounting
    pub billing: Arc<Mutex<BillingLedger>>,
    /// Outreach compliance gate for opt-in/suppression enforcement
    pub outreach: Arc<Mutex<OutreachComplianceGate>>,
    /// Secret key for HMAC-SHA256 bearer token signing/verification
    pub bearer_secret: Vec<u8>,
    /// Agent-Reach channel registry (T67 / ref-10b)
    pub reach_registry: Arc<ReachRegistry>,
    /// Agent-Reach inbound attribution inbox
    pub reach_inbox: Arc<Mutex<ReachInbox>>,
    /// Data directory for durable persistence
    pub data_dir: PathBuf,
    /// Web distribution directory for static file serving
    pub web_dist_dir: PathBuf,
    /// CORS origin for cross-origin requests
    pub cors_origin: String,
    /// Whether to persist snapshots to disk (disabled in Default for unit tests)
    pub persist_enabled: bool,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            audit: Arc::new(Mutex::new(TamperEvidentAuditLog::default())),
            knowledge: Arc::new(Mutex::new(KnowledgeVault::new(PathBuf::from("./data/knowledge")))),
            cloud: Arc::new(Mutex::new(CloudControlPlane::default())),
            billing: Arc::new(Mutex::new(BillingLedger::default())),
            outreach: Arc::new(Mutex::new(OutreachComplianceGate::default())),
            bearer_secret: BEARER_SECRET.to_vec(),
            reach_registry: Arc::new(ReachRegistry::with_defaults()),
            reach_inbox: Arc::new(Mutex::new(ReachInbox::default())),
            data_dir: PathBuf::from("./data_mem_test"),
            web_dist_dir: PathBuf::from("./apps/web/dist"),
            cors_origin: "*".to_string(),
            persist_enabled: false,
        }
    }
}

impl AppState {
    /// Create AppState from environment variables with production-grade validation.
    /// Fail-closed: in production mode, requires CRAYON_BEARER_SECRET >= 16 bytes.
    pub fn from_env() -> anyhow::Result<Self> {
        let env = std::env::var("CRAYON_ENV").unwrap_or_else(|_| "development".to_string());
        let is_production = env == "production";

        // Bearer secret: fail-closed in production
        let bearer_secret = if is_production {
            let secret = std::env::var("CRAYON_BEARER_SECRET")
                .map_err(|_| anyhow::anyhow!("CRAYON_BEARER_SECRET required in production"))?;
            if secret.len() < 16 {
                return Err(anyhow::anyhow!("CRAYON_BEARER_SECRET must be >= 16 bytes in production"));
            }
            secret.into_bytes()
        } else {
            std::env::var("CRAYON_BEARER_SECRET")
                .map(|s| s.into_bytes())
                .unwrap_or_else(|_| BEARER_SECRET.to_vec())
        };

        let data_dir = std::env::var("CRAYON_DATA_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("./data"));
        let web_dist_dir = std::env::var("CRAYON_WEB_DIST_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("./apps/web/dist"));
        let cors_origin = std::env::var("CRAYON_CORS_ORIGIN").unwrap_or_else(|_| "*".to_string());

        // Create knowledge vault with data_dir
        let knowledge_path = data_dir.join("knowledge");

        Ok(Self {
            audit: Arc::new(Mutex::new(TamperEvidentAuditLog::default())),
            knowledge: Arc::new(Mutex::new(KnowledgeVault::new(knowledge_path))),
            cloud: Arc::new(Mutex::new(CloudControlPlane::default())),
            billing: Arc::new(Mutex::new(BillingLedger::default())),
            outreach: Arc::new(Mutex::new(OutreachComplianceGate::default())),
            bearer_secret,
            reach_registry: Arc::new(ReachRegistry::with_defaults()),
            reach_inbox: Arc::new(Mutex::new(ReachInbox::default())),
            data_dir,
            web_dist_dir,
            cors_origin,
            persist_enabled: true,
        })
    }

    /// Create AppState with a custom data directory and persistence enabled (for integration tests).
    pub fn with_persistence(data_dir: PathBuf) -> anyhow::Result<Self> {
        std::fs::create_dir_all(&data_dir)?;
        let knowledge_path = data_dir.join("knowledge");
        Ok(Self {
            audit: Arc::new(Mutex::new(TamperEvidentAuditLog::default())),
            knowledge: Arc::new(Mutex::new(KnowledgeVault::new(knowledge_path))),
            cloud: Arc::new(Mutex::new(CloudControlPlane::default())),
            billing: Arc::new(Mutex::new(BillingLedger::default())),
            outreach: Arc::new(Mutex::new(OutreachComplianceGate::default())),
            bearer_secret: BEARER_SECRET.to_vec(),
            reach_registry: Arc::new(ReachRegistry::with_defaults()),
            reach_inbox: Arc::new(Mutex::new(ReachInbox::default())),
            data_dir: data_dir.clone(),
            web_dist_dir: PathBuf::from("./apps/web/dist"),
            cors_origin: "*".to_string(),
            persist_enabled: true,
        })
    }

    /// Append an audit event with automatic secret redaction.
    pub fn audit_log(&self, actor: &str, action: &str, universe: &str, detail: &str) {
        if let Ok(mut audit) = self.audit.lock() {
            let redacted = redact_secrets(detail);
            audit.append(actor, action, universe, &redacted);
        }
    }

    /// Verify the audit chain integrity.
    pub fn verify_audit_chain(&self) -> bool {
        self.audit.lock().map(|log| log.verify_chain().is_ok()).unwrap_or(false)
    }

    /// Load state snapshot from disk, verifying audit chain integrity.
    pub fn load_snapshot(&self) -> anyhow::Result<()> {
        if !self.persist_enabled {
            return Ok(());
        }
        let snapshot_path = self.data_dir.join("state_snapshot.json");
        if !snapshot_path.exists() {
            return Ok(());
        }

        let data = std::fs::read_to_string(&snapshot_path)?;
        let snapshot: StateSnapshot = serde_json::from_str(&data)?;

        // Restore audit log entries - rebuild chain to verify integrity
        {
            let mut audit = self.audit.lock().map_err(|_| anyhow::anyhow!("audit lock poisoned"))?;
            for entry in &snapshot.audit_entries {
                audit.append(&entry.actor_id, &entry.action, &entry.universe, &entry.detail_redacted);
            }
            // Verify chain after loading
            if !audit.verify_chain().is_ok() {
                return Err(anyhow::anyhow!("audit chain verification failed after snapshot load"));
            }
        }

        // Restore billing ledger entries
        {
            let mut ledger = self.billing.lock().map_err(|_| anyhow::anyhow!("billing lock poisoned"))?;
            for entry in snapshot.ledger_entries {
                let _ = ledger.post_entry(
                    &entry.account_id,
                    &entry.currency,
                    entry.amount,
                    entry.direction,
                    &entry.reference,
                );
            }
        }

        // Restore reach inbox items and reply attributions
        {
            let mut inbox = self.reach_inbox.lock().map_err(|_| anyhow::anyhow!("reach_inbox lock poisoned"))?;
            let mut outreach = self.outreach.lock().map_err(|_| anyhow::anyhow!("outreach lock poisoned"))?;
            for item in snapshot.reach_inbox_items {
                let _ = inbox.ingest(&self.reach_registry, &mut outreach, item);
            }
        }

        tracing::info!("State snapshot loaded from {}", snapshot_path.display());
        Ok(())
    }

    /// Persist state snapshot to disk.
    pub fn persist_snapshot(&self) -> anyhow::Result<()> {
        if !self.persist_enabled {
            return Ok(());
        }

        std::fs::create_dir_all(&self.data_dir)?;

        let snapshot = {
            let audit = self.audit.lock().map_err(|_| anyhow::anyhow!("audit lock poisoned"))?;
            let ledger = self.billing.lock().map_err(|_| anyhow::anyhow!("billing lock poisoned"))?;
            let inbox = self.reach_inbox.lock().map_err(|_| anyhow::anyhow!("reach_inbox lock poisoned"))?;

            StateSnapshot {
                audit_entries: audit.entries().to_vec(),
                ledger_entries: ledger.entries().to_vec(),
                reach_inbox_items: inbox.items().to_vec(),
            }
        };

        let snapshot_path = self.data_dir.join("state_snapshot.json");
        let data = serde_json::to_string_pretty(&snapshot)?;
        std::fs::write(&snapshot_path, data)?;
        tracing::debug!("State snapshot persisted to {}", snapshot_path.display());
        Ok(())
    }

    /// Helper to lock a mutex and return SERVICE_UNAVAILABLE on poison.
    pub fn lock_err<'a, T>(&self, mutex: &'a Arc<Mutex<T>>) -> Result<std::sync::MutexGuard<'a, T>, axum::http::StatusCode> {
        mutex.lock().map_err(|_| axum::http::StatusCode::SERVICE_UNAVAILABLE)
    }
}