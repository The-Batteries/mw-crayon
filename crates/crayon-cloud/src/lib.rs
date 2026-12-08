//! CRAYON Cloud & PaaS Management (M13):
//! Managed host enrollment with pinned SSH host-key verification,
//! deployment lifecycle with health gating, deterministic rollback,
//! backup records, reverse proxy domain/TLS route registry,
//! and snapshot manifest + SHA256 verification.

pub use backup::BackupSnapshot;
pub use backup::BackupManifest;
pub use deploy::DeploymentRecord;
pub use deploy::DeploymentStatus;
pub use host::HostTrust;
pub use host::ManagedHost;
pub use proxy::ProxyRoute;
pub use proxy::RouteRegistry;
pub use proxy::TlsMode;

pub mod backup;
pub mod deploy;
pub mod host;
pub mod proxy;

use crate::backup::BackupManifest as _BackupManifest;
use crate::deploy::DeploymentRecord as _DeploymentRecord;
use crate::host::ManagedHost as _ManagedHost;
use crate::proxy::RouteRegistry as _RouteRegistry;
use chrono::Utc;
use crayon_core::{CrayonError, CrayonResult};
use std::collections::BTreeMap;
use url::Url;
use uuid::Uuid;

#[derive(Debug, Default)]
pub struct CloudControlPlane {
    hosts: BTreeMap<String, _ManagedHost>,
    deployments: BTreeMap<Uuid, _DeploymentRecord>,
    active_digest_by_service: BTreeMap<String, String>,
    backups: Vec<BackupSnapshot>,
    manifest: _BackupManifest,
    routes: _RouteRegistry,
}

impl CloudControlPlane {
    pub fn enroll_host(
        &mut self,
        host_id: &str,
        address: &str,
        ssh_fingerprint_sha256: &str,
    ) -> CrayonResult<()> {
        if !ssh_fingerprint_sha256.starts_with("SHA256:") {
            return Err(CrayonError::validation_field(
                "ssh_fingerprint_sha256",
                "SSH host fingerprint must start with `SHA256:`",
            ));
        }
        if let Some(existing) = self.hosts.get(host_id) {
            if existing.ssh_fingerprint_sha256 != ssh_fingerprint_sha256 {
                return Err(CrayonError::Authorization {
                    message: format!("SSH key mismatch for enrolled host `{host_id}`"),
                    policy_id: Some("cloud.host.key_pinning".into()),
                });
            }
        }
        self.hosts.insert(
            host_id.to_string(),
            _ManagedHost {
                host_id: host_id.to_string(),
                address: address.to_string(),
                ssh_fingerprint_sha256: ssh_fingerprint_sha256.to_string(),
                trust: HostTrust::Trusted,
                enrolled_at: Utc::now(),
            },
        );
        Ok(())
    }

    pub fn verify_host(&self, host_id: &str, presented_fp: &str) -> CrayonResult<()> {
        let host = self
            .hosts
            .get(host_id)
            .ok_or_else(|| CrayonError::not_found("managed_host", host_id))?;
        if host.trust != HostTrust::Trusted || host.ssh_fingerprint_sha256 != presented_fp {
            return Err(CrayonError::authorization(format!(
                "untrusted or mismatched host key for `{host_id}`"
            )));
        }
        Ok(())
    }

    pub fn deploy(
        &mut self,
        host_id: &str,
        service_id: &str,
        image_digest: &str,
        domain_url: &str,
        health_check_passed: bool,
    ) -> CrayonResult<DeploymentRecord> {
        let host = self
            .hosts
            .get(host_id)
            .ok_or_else(|| CrayonError::not_found("managed_host", host_id))?;
        if host.trust != HostTrust::Trusted {
            return Err(CrayonError::authorization("cannot deploy to revoked host"));
        }
        let parsed = Url::parse(domain_url)
            .map_err(|e| CrayonError::validation_field("domain_url", e.to_string()))?;
        let tls_enabled = parsed.scheme() == "https";
        let prev = self.active_digest_by_service.get(service_id).cloned();

        let status = if health_check_passed {
            self.active_digest_by_service
                .insert(service_id.to_string(), image_digest.to_string());
            DeploymentStatus::Healthy
        } else {
            if prev.is_some() {
                DeploymentStatus::RolledBack
            } else {
                DeploymentStatus::Failed
            }
        };

        let rec = DeploymentRecord {
            deployment_id: Uuid::new_v4(),
            service_id: service_id.to_string(),
            image_digest: image_digest.to_string(),
            previous_digest: prev,
            domain_url: domain_url.to_string(),
            tls_enabled,
            status,
            created_at: Utc::now(),
        };
        self.deployments.insert(rec.deployment_id, rec.clone());
        Ok(rec)
    }

    pub fn record_backup(&mut self, service_id: &str, checksum_sha256: &str, size_bytes: u64) -> BackupSnapshot {
        let snap = BackupSnapshot {
            snapshot_id: Uuid::new_v4(),
            service_id: service_id.to_string(),
            checksum_sha256: checksum_sha256.to_string(),
            size_bytes,
            created_at: Utc::now(),
        };
        self.backups.push(snap.clone());
        self.manifest.insert(snap.clone());
        snap
    }

    pub fn active_digest(&self, service_id: &str) -> Option<&str> {
        self.active_digest_by_service.get(service_id).map(String::as_str)
    }

    pub fn register_route(&mut self, route: ProxyRoute) -> Option<ProxyRoute> {
        self.routes.register(route)
    }

    pub fn lookup_route(&self, domain: &str) -> Option<&ProxyRoute> {
        self.routes.lookup(domain)
    }
}

pub fn crate_name() -> &'static str {
    "crayon-cloud"
}
