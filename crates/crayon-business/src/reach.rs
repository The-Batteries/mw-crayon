//! CRAYON Agent-Reach Multi-Channel Bridge (ref-10b, M18):
//! Local multi-channel internet/inbox access modeled on `Panniantong/agent-reach`:
//! unified JSON envelope, tiered channel registry (`Default`/`Optional`/`Experimental`),
//! `doctor` diagnostic probing, read-only security boundary, and inbox reply attribution.

use crate::outreach::OutreachComplianceGate;
use chrono::{DateTime, Utc};
use crayon_core::{CrayonError, CrayonResult};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Channel configuration tier matching the Agent-Reach model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChannelTier {
    Default,
    Optional,
    Experimental,
}

/// Runtime availability status reported by `ReachRegistry::doctor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChannelStatus {
    Ready,
    MissingBinary,
    NeedsConfig,
}

/// Static specification of an internet or inbox retrieval channel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelSpec {
    pub id: String,
    pub tier: ChannelTier,
    pub backend: String,
    pub required_binaries: Vec<String>,
    pub read_only_enforced: bool,
}

/// Standardized JSON response envelope emitted across CLI and HTTP routes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReachEnvelope<T> {
    pub schema_version: String,
    pub ok: bool,
    pub channel: String,
    pub action: String,
    pub backend: String,
    pub items: Vec<T>,
    pub meta: BTreeMap<String, serde_json::Value>,
    pub error: Option<String>,
}

impl<T> ReachEnvelope<T> {
    /// Builds a successful `1.0.0` envelope for the given channel/action/items.
    pub fn ok(
        channel: impl Into<String>,
        action: impl Into<String>,
        backend: impl Into<String>,
        items: Vec<T>,
    ) -> Self {
        Self {
            schema_version: "1.0.0".to_string(),
            ok: true,
            channel: channel.into(),
            action: action.into(),
            backend: backend.into(),
            items,
            meta: BTreeMap::new(),
            error: None,
        }
    }

    /// Builds a structured error `1.0.0` envelope without failing JSON parsing.
    pub fn err(
        channel: impl Into<String>,
        action: impl Into<String>,
        backend: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            schema_version: "1.0.0".to_string(),
            ok: false,
            channel: channel.into(),
            action: action.into(),
            backend: backend.into(),
            items: Vec::new(),
            meta: BTreeMap::new(),
            error: Some(message.into()),
        }
    }
}

/// Diagnostic result for a single channel checked by `doctor`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelDiagnostic {
    pub id: String,
    pub tier: ChannelTier,
    pub backend: String,
    pub status: ChannelStatus,
    pub missing_binaries: Vec<String>,
    pub read_only_enforced: bool,
}

/// Aggregated health report produced by `ReachRegistry::doctor`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReachDoctorReport {
    pub schema_version: String,
    pub total_channels: usize,
    pub ready_count: usize,
    pub missing_binary_count: usize,
    pub channels: Vec<ChannelDiagnostic>,
}

/// Registry of supported CRAYON Reach channels and `doctor` diagnostics.
#[derive(Debug, Clone)]
pub struct ReachRegistry {
    channels: BTreeMap<String, ChannelSpec>,
}

impl Default for ReachRegistry {
    fn default() -> Self {
        Self::with_defaults()
    }
}

impl ReachRegistry {
    /// Registers the 10 standard Agent-Reach channels (Default + Optional + Experimental).
    pub fn with_defaults() -> Self {
        let specs = [
            ("web", ChannelTier::Default, "jina-reader/http", &[][..]),
            ("github", ChannelTier::Default, "gh-cli", &["gh"][..]),
            ("rss", ChannelTier::Default, "http-feed", &[][..]),
            ("youtube", ChannelTier::Optional, "yt-dlp", &["yt-dlp"][..]),
            ("reddit", ChannelTier::Optional, "json-http", &[][..]),
            ("twitter", ChannelTier::Optional, "xreach-cdp", &["xreach"][..]),
            ("linkedin", ChannelTier::Optional, "cdp-session", &[][..]),
            ("bilibili", ChannelTier::Optional, "yt-dlp", &["yt-dlp"][..]),
            ("xiaohongshu", ChannelTier::Experimental, "cdp-session", &[][..]),
            ("email_inbox", ChannelTier::Optional, "imap-jmap", &[][..]),
        ];

        let mut channels = BTreeMap::new();
        for (id, tier, backend, bins) in specs {
            channels.insert(
                id.to_string(),
                ChannelSpec {
                    id: id.to_string(),
                    tier,
                    backend: backend.to_string(),
                    required_binaries: bins.iter().map(|b| (*b).to_string()).collect(),
                    read_only_enforced: true,
                },
            );
        }
        Self { channels }
    }

    /// Lists all registered channel specs ordered by ID.
    pub fn channels(&self) -> Vec<ChannelSpec> {
        self.channels.values().cloned().collect()
    }

    /// Looks up a single channel specification by ID.
    pub fn get(&self, id: &str) -> Option<&ChannelSpec> {
        self.channels.get(id)
    }

    /// Enforces read-only retrieval boundary by rejecting write/engagement verbs.
    pub fn validate_action_read_only(action: &str) -> CrayonResult<()> {
        let norm = action.trim().to_ascii_lowercase();
        let blocked = matches!(
            norm.as_str(),
            "post" | "comment" | "reply" | "like" | "follow" | "dm" | "send" | "publish"
        );
        if blocked {
            return Err(CrayonError::authorization(format!(
                "write action `{norm}` blocked by Agent-Reach read-only runtime boundary"
            )));
        }
        Ok(())
    }

    /// Checks whether all required upstream binaries for channels exist in `PATH`.
    pub fn doctor(&self) -> ReachDoctorReport {
        self.doctor_with_lookup(binary_exists_on_path)
    }

    /// Deterministic diagnostic runner allowing custom binary lookup in tests.
    pub fn doctor_with_lookup<F>(&self, lookup: F) -> ReachDoctorReport
    where
        F: Fn(&str) -> bool,
    {
        let mut diag_channels = Vec::with_capacity(self.channels.len());
        let mut ready_count = 0usize;
        let mut missing_binary_count = 0usize;

        for spec in self.channels.values() {
            let missing: Vec<String> = spec
                .required_binaries
                .iter()
                .filter(|bin| !lookup(bin))
                .cloned()
                .collect();
            let status = if !missing.is_empty() {
                missing_binary_count += 1;
                ChannelStatus::MissingBinary
            } else {
                ready_count += 1;
                ChannelStatus::Ready
            };
            diag_channels.push(ChannelDiagnostic {
                id: spec.id.clone(),
                tier: spec.tier,
                backend: spec.backend.clone(),
                status,
                missing_binaries: missing,
                read_only_enforced: spec.read_only_enforced,
            });
        }

        ReachDoctorReport {
            schema_version: "1.0.0".to_string(),
            total_channels: diag_channels.len(),
            ready_count,
            missing_binary_count,
            channels: diag_channels,
        }
    }

    /// Wraps `doctor()` in a standardized `ReachEnvelope` for CLI/API consumers.
    pub fn doctor_envelope(&self) -> ReachEnvelope<ChannelDiagnostic> {
        let report = self.doctor();
        let mut env = ReachEnvelope::ok("all", "doctor", "local-probe", report.channels);
        env.meta
            .insert("total_channels".to_string(), serde_json::json!(report.total_channels));
        env.meta
            .insert("ready_count".to_string(), serde_json::json!(report.ready_count));
        env.meta.insert(
            "missing_binary_count".to_string(),
            serde_json::json!(report.missing_binary_count),
        );
        env
    }

    /// Wraps `channels()` in a standardized `ReachEnvelope`.
    pub fn channels_envelope(&self) -> ReachEnvelope<ChannelSpec> {
        ReachEnvelope::ok("all", "channels", "registry", self.channels())
    }
}

/// Normalized inbound item captured by a read-only channel into the unified inbox.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReachInboxItem {
    pub item_id: String,
    pub channel: String,
    pub sender: String,
    pub subject: String,
    pub body: String,
    pub campaign_id: Option<String>,
    pub received_at: DateTime<Utc>,
}

/// In-memory inbox storing normalized channel items and attributing campaign replies.
#[derive(Debug, Default)]
pub struct ReachInbox {
    items: Vec<ReachInboxItem>,
}

impl ReachInbox {
    /// Validates and ingests an inbound item, attributing any `campaign_id` reply.
    pub fn ingest(
        &mut self,
        registry: &ReachRegistry,
        gate: &mut OutreachComplianceGate,
        item: ReachInboxItem,
    ) -> CrayonResult<ReachEnvelope<ReachInboxItem>> {
        let Some(spec) = registry.get(&item.channel) else {
            return Err(CrayonError::not_found("reach_channel", &item.channel));
        };
        if item.sender.trim().is_empty() {
            return Err(CrayonError::validation_field("sender", "sender must not be empty"));
        }
        if let Some(ref camp) = item.campaign_id {
            if !camp.trim().is_empty() {
                gate.record_reply(camp.trim());
            }
        }
        self.items.push(item.clone());
        let mut env = ReachEnvelope::ok(spec.id.clone(), "inbox.ingest", spec.backend.clone(), vec![item]);
        env.meta
            .insert("inbox_total".to_string(), serde_json::json!(self.items.len()));
        Ok(env)
    }

    /// Lists all ingested inbox items.
    pub fn items(&self) -> &[ReachInboxItem] {
        &self.items
    }
}

fn binary_exists_on_path(bin: &str) -> bool {
    let Some(path_var) = std::env::var_os("PATH") else {
        return false;
    };
    let candidates: Vec<String> = if cfg!(windows) {
        vec![bin.to_string(), format!("{bin}.exe"), format!("{bin}.cmd"), format!("{bin}.bat")]
    } else {
        vec![bin.to_string()]
    };
    for dir in std::env::split_paths(&path_var) {
        for cand in &candidates {
            let full: PathBuf = dir.join(cand);
            if full.is_file() {
                return true;
            }
        }
    }
    false
}
