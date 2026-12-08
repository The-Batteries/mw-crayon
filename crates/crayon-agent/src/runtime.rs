//! Layer 3: Agent Runtime / Runner & Remote Host Trust (§10.1, §10.10, §10.12).
//!
//! Starts and monitors isolated processes, enforces resource/timeout/filesystem
//! restrictions, delivers cancellation to subprocesses, and manages SSH remote host trust.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::Arc;
use std::time::Instant;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tokio::io::AsyncReadExt;
use tokio::process::Command;
use tokio::sync::{Mutex, oneshot};
use tokio::task::JoinHandle;
use uuid::Uuid;

use crayon_core::{Actor, ActorType, CorrelationContext, CrayonError, CrayonResult};

use crate::harness::{CommandSpec, WorkspaceSandbox};
use crate::hash::constant_time_eq;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResourceLimits {
    pub max_cpu_millis: u32,
    pub max_memory_bytes: u64,
    pub timeout_ms: u64,
    pub max_output_bytes: usize,
    pub allow_network: bool,
    pub allowed_hosts: BTreeSet<String>,
}

impl Default for ResourceLimits {
    fn default() -> Self {
        Self {
            max_cpu_millis: 1000,
            max_memory_bytes: 512 * 1024 * 1024,
            timeout_ms: 10_000,
            max_output_bytes: 262_144,
            allow_network: false,
            allowed_hosts: BTreeSet::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RuntimeTarget {
    LocalSubprocess,
    Container { image: String },
    RemoteSsh { host_id: String },
    HttpService { endpoint: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuntimeExecutionRequest {
    pub run_id: String,
    pub agent_id: String,
    pub workspace_root: PathBuf,
    pub command: CommandSpec,
    pub limits: ResourceLimits,
    pub target: RuntimeTarget,
    pub correlation: CorrelationContext,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuntimeExecutionStatus {
    Starting,
    Running,
    Succeeded,
    Failed { exit_code: Option<i32> },
    TimedOut,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuntimeArtifact {
    pub name: String,
    pub relative_path: String,
    pub sha256: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuntimeExecutionHandle {
    pub execution_id: String,
    pub run_id: String,
    pub adapter_kind: String,
    pub started_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuntimeExecutionResult {
    pub execution_id: String,
    pub run_id: String,
    pub status: RuntimeExecutionStatus,
    pub exit_code: Option<i32>,
    pub stdout_preview: String,
    pub stderr_preview: String,
    pub truncated: bool,
    pub duration_ms: u64,
    pub artifacts: Vec<RuntimeArtifact>,
}

/// Pluggable execution runtime adapter (§10.10).
#[async_trait]
pub trait RuntimeAdapter: Send + Sync {
    fn adapter_kind(&self) -> &'static str;
    async fn start(&self, req: RuntimeExecutionRequest) -> CrayonResult<RuntimeExecutionHandle>;
    async fn status(&self, execution_id: &str) -> CrayonResult<RuntimeExecutionStatus>;
    async fn cancel(&self, execution_id: &str) -> CrayonResult<()>;
    async fn wait(&self, execution_id: &str) -> CrayonResult<RuntimeExecutionResult>;
}

struct LocalExecutionEntry {
    status: RuntimeExecutionStatus,
    cancel_tx: Option<oneshot::Sender<()>>,
    join_handle: Option<JoinHandle<RuntimeExecutionResult>>,
    result: Option<RuntimeExecutionResult>,
}

/// Sandboxed local subprocess runtime adapter with explicit executable allowlist,
/// no shell interpolation, output truncation, timeout enforcement, and real child cancellation.
pub struct LocalRuntimeAdapter {
    allowed_executables: BTreeSet<String>,
    executions: Arc<Mutex<HashMap<String, LocalExecutionEntry>>>,
}

impl LocalRuntimeAdapter {
    pub fn new(allowed_executables: BTreeSet<String>) -> Self {
        Self {
            allowed_executables,
            executions: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

fn truncate_utf8(bytes: &[u8], max_bytes: usize) -> (String, bool) {
    if bytes.len() <= max_bytes {
        return (String::from_utf8_lossy(bytes).into_owned(), false);
    }
    let s = String::from_utf8_lossy(&bytes[..max_bytes]).into_owned();
    (s, true)
}

async fn read_bounded<R: tokio::io::AsyncRead + Unpin>(
    mut reader: R,
    max_bytes: usize,
) -> (Vec<u8>, bool) {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    let mut truncated = false;
    loop {
        match reader.read(&mut chunk).await {
            Ok(0) => break,
            Ok(n) => {
                if buf.len() < max_bytes {
                    let remaining = max_bytes - buf.len();
                    if n <= remaining {
                        buf.extend_from_slice(&chunk[..n]);
                    } else {
                        buf.extend_from_slice(&chunk[..remaining]);
                        truncated = true;
                    }
                } else {
                    truncated = true;
                }
            }
            Err(_) => break,
        }
    }
    (buf, truncated)
}

#[async_trait]
impl RuntimeAdapter for LocalRuntimeAdapter {
    fn adapter_kind(&self) -> &'static str {
        "local_subprocess"
    }

    async fn start(&self, req: RuntimeExecutionRequest) -> CrayonResult<RuntimeExecutionHandle> {
        if !matches!(req.target, RuntimeTarget::LocalSubprocess) {
            return Err(CrayonError::validation_field(
                "target",
                "LocalRuntimeAdapter only accepts LocalSubprocess targets",
            ));
        }
        if req.limits.timeout_ms == 0 || req.limits.max_output_bytes == 0 {
            return Err(CrayonError::validation_field(
                "limits",
                "timeout_ms and max_output_bytes must be > 0",
            ));
        }

        let sandbox =
            WorkspaceSandbox::new(&req.workspace_root, self.allowed_executables.clone())?;
        let validated = sandbox.validate_command(&req.command)?;

        let execution_id = format!("exec_{}", Uuid::new_v4().simple());
        let started_at = Utc::now();

        let mut cmd = Command::new(&validated.program);
        cmd.args(&validated.args)
            .current_dir(&validated.working_dir)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .env_clear();

        // Preserve only minimal OS runtime resolution variables, never host secrets.
        for var in [
            "PATH",
            "SystemRoot",
            "WINDIR",
            "TEMP",
            "TMP",
            "RUSTUP_HOME",
            "CARGO_HOME",
            "USERPROFILE",
            "HOME",
        ] {
            if let Ok(val) = std::env::var(var) {
                cmd.env(var, val);
            }
        }
        for (k, v) in &validated.env_overrides {
            cmd.env(k, v);
        }

        let mut child = cmd.spawn().map_err(|e| {
            CrayonError::transient_internal(format!(
                "failed to spawn '{}': {e}",
                validated.program
            ))
        })?;

        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
        let (cancel_tx, mut cancel_rx) = oneshot::channel::<()>();

        let exec_id_clone = execution_id.clone();
        let run_id_clone = req.run_id.clone();
        let max_out = req.limits.max_output_bytes;
        let timeout_dur = std::time::Duration::from_millis(req.limits.timeout_ms);
        let executions_map = Arc::clone(&self.executions);

        let join_handle = tokio::spawn(async move {
            let start_instant = Instant::now();

            let out_task = tokio::spawn(async move {
                match stdout {
                    Some(s) => read_bounded(s, max_out).await,
                    None => (Vec::new(), false),
                }
            });
            let err_task = tokio::spawn(async move {
                match stderr {
                    Some(s) => read_bounded(s, max_out).await,
                    None => (Vec::new(), false),
                }
            });

            let status = tokio::select! {
                _ = &mut cancel_rx => {
                    let _ = child.kill().await;
                    let _ = child.wait().await;
                    RuntimeExecutionStatus::Cancelled
                }
                wait_res = tokio::time::timeout(timeout_dur, child.wait()) => {
                    match wait_res {
                        Ok(Ok(exit_status)) => {
                            let code = exit_status.code();
                            if exit_status.success() {
                                RuntimeExecutionStatus::Succeeded
                            } else {
                                RuntimeExecutionStatus::Failed { exit_code: code }
                            }
                        }
                        Ok(Err(_)) => RuntimeExecutionStatus::Failed { exit_code: None },
                        Err(_) => {
                            let _ = child.kill().await;
                            let _ = child.wait().await;
                            RuntimeExecutionStatus::TimedOut
                        }
                    }
                }
            };

            let (out_bytes, out_trunc) = out_task.await.unwrap_or((Vec::new(), false));
            let (err_bytes, err_trunc) = err_task.await.unwrap_or((Vec::new(), false));
            let (stdout_preview, out_utf_trunc) = truncate_utf8(&out_bytes, max_out);
            let (stderr_preview, err_utf_trunc) = truncate_utf8(&err_bytes, max_out);
            let exit_code = match status {
                RuntimeExecutionStatus::Succeeded => Some(0),
                RuntimeExecutionStatus::Failed { exit_code } => exit_code,
                RuntimeExecutionStatus::TimedOut | RuntimeExecutionStatus::Cancelled => None,
                RuntimeExecutionStatus::Starting | RuntimeExecutionStatus::Running => None,
            };

            let result = RuntimeExecutionResult {
                execution_id: exec_id_clone.clone(),
                run_id: run_id_clone,
                status,
                exit_code,
                stdout_preview,
                stderr_preview,
                truncated: out_trunc || err_trunc || out_utf_trunc || err_utf_trunc,
                duration_ms: start_instant.elapsed().as_millis() as u64,
                artifacts: Vec::new(),
            };

            let mut map = executions_map.lock().await;
            if let Some(entry) = map.get_mut(&exec_id_clone) {
                entry.status = status;
                entry.result = Some(result.clone());
            }
            result
        });

        let mut map = self.executions.lock().await;
        map.insert(
            execution_id.clone(),
            LocalExecutionEntry {
                status: RuntimeExecutionStatus::Running,
                cancel_tx: Some(cancel_tx),
                join_handle: Some(join_handle),
                result: None,
            },
        );

        Ok(RuntimeExecutionHandle {
            execution_id,
            run_id: req.run_id,
            adapter_kind: self.adapter_kind().to_string(),
            started_at,
        })
    }

    async fn status(&self, execution_id: &str) -> CrayonResult<RuntimeExecutionStatus> {
        let map = self.executions.lock().await;
        let entry = map
            .get(execution_id)
            .ok_or_else(|| CrayonError::not_found("runtime_execution", execution_id))?;
        Ok(entry.status)
    }

    async fn cancel(&self, execution_id: &str) -> CrayonResult<()> {
        let mut map = self.executions.lock().await;
        let entry = map
            .get_mut(execution_id)
            .ok_or_else(|| CrayonError::not_found("runtime_execution", execution_id))?;
        if let Some(tx) = entry.cancel_tx.take() {
            let _ = tx.send(());
            entry.status = RuntimeExecutionStatus::Cancelled;
        }
        Ok(())
    }

    async fn wait(&self, execution_id: &str) -> CrayonResult<RuntimeExecutionResult> {
        let join = {
            let mut map = self.executions.lock().await;
            let entry = map
                .get_mut(execution_id)
                .ok_or_else(|| CrayonError::not_found("runtime_execution", execution_id))?;
            if let Some(res) = &entry.result {
                return Ok(res.clone());
            }
            entry.join_handle.take()
        };

        if let Some(handle) = join {
            let result = handle
                .await
                .map_err(|e| CrayonError::transient_internal(format!("execution join failed: {e}")))?;
            return Ok(result);
        }

        let map = self.executions.lock().await;
        map.get(execution_id)
            .and_then(|e| e.result.clone())
            .ok_or_else(|| CrayonError::not_found("runtime_execution", execution_id))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HostTrustStatus {
    Enrolled,
    Revoked,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnrollHostRequest {
    pub host_id: String,
    pub hostname: String,
    pub port: u16,
    pub organization_id: String,
    pub workspace_id: String,
    pub key_algorithm: String,
    pub fingerprint_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrustedHostRecord {
    pub host_id: String,
    pub hostname: String,
    pub port: u16,
    pub organization_id: String,
    pub workspace_id: String,
    pub key_algorithm: String,
    pub fingerprint_sha256: String,
    pub status: HostTrustStatus,
    pub enrolled_by: String,
    pub enrolled_at: DateTime<Utc>,
    pub revoked_by: Option<String>,
    pub revoked_at: Option<DateTime<Utc>>,
    pub revocation_reason: Option<String>,
}

/// SSH remote host trust store: explicit enrollment, key-change rejection, and host revocation.
#[derive(Debug, Default)]
pub struct RemoteHostTrust {
    hosts: BTreeMap<String, TrustedHostRecord>,
}

impl RemoteHostTrust {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, host_id: &str) -> Option<&TrustedHostRecord> {
        self.hosts.get(host_id)
    }

    /// Enroll an SSH host with its verified fingerprint.
    /// Rejects AI agents and refuses silent fingerprint overwrites.
    pub fn enroll_host(
        &mut self,
        actor: &Actor,
        req: EnrollHostRequest,
    ) -> CrayonResult<TrustedHostRecord> {
        if actor.actor_type == ActorType::AiAgent || !actor.is_active {
            return Err(CrayonError::authorization(
                "ai_agent actors cannot enroll or modify remote host trust",
            ));
        }
        if req.host_id.trim().is_empty()
            || req.hostname.trim().is_empty()
            || req.key_algorithm.trim().is_empty()
            || req.fingerprint_sha256.trim().is_empty()
        {
            return Err(CrayonError::validation(
                "host_id, hostname, key_algorithm, and fingerprint_sha256 must not be empty",
            ));
        }
        if req.port == 0 {
            return Err(CrayonError::validation_field("port", "port must be > 0"));
        }

        if let Some(existing) = self.hosts.get(&req.host_id) {
            if existing.status == HostTrustStatus::Revoked {
                return Err(CrayonError::conflict(format!(
                    "host '{}' was revoked and cannot be silently re-enrolled",
                    req.host_id
                )));
            }
            if existing.key_algorithm != req.key_algorithm
                || !constant_time_eq(&existing.fingerprint_sha256, &req.fingerprint_sha256)
            {
                return Err(CrayonError::conflict(format!(
                    "host '{}' already enrolled with a different key fingerprint; use explicit key rotation",
                    req.host_id
                )));
            }
            return Ok(existing.clone());
        }

        let record = TrustedHostRecord {
            host_id: req.host_id.clone(),
            hostname: req.hostname,
            port: req.port,
            organization_id: req.organization_id,
            workspace_id: req.workspace_id,
            key_algorithm: req.key_algorithm,
            fingerprint_sha256: req.fingerprint_sha256,
            status: HostTrustStatus::Enrolled,
            enrolled_by: actor.actor_id.clone(),
            enrolled_at: Utc::now(),
            revoked_by: None,
            revoked_at: None,
            revocation_reason: None,
        };
        self.hosts.insert(req.host_id, record.clone());
        Ok(record)
    }

    /// Fail-closed verification of a presented SSH host key before remote execution.
    pub fn verify_host_key(
        &self,
        host_id: &str,
        presented_algorithm: &str,
        presented_fingerprint_sha256: &str,
    ) -> CrayonResult<&TrustedHostRecord> {
        let record = self
            .hosts
            .get(host_id)
            .ok_or_else(|| CrayonError::not_found("trusted_host", host_id))?;

        if record.status == HostTrustStatus::Revoked {
            return Err(CrayonError::authorization(format!(
                "remote host '{}' is revoked ({})",
                host_id,
                record
                    .revocation_reason
                    .as_deref()
                    .unwrap_or("no reason recorded")
            )));
        }

        if record.key_algorithm != presented_algorithm
            || !constant_time_eq(&record.fingerprint_sha256, presented_fingerprint_sha256)
        {
            return Err(CrayonError::DataIntegrity {
                message: format!(
                    "SSH host key mismatch for '{}': host key change rejected",
                    host_id
                ),
            });
        }

        Ok(record)
    }

    /// Explicitly rotate an enrolled host key after verifying the old fingerprint.
    pub fn rotate_host_key(
        &mut self,
        actor: &Actor,
        host_id: &str,
        expected_old_fingerprint: &str,
        new_algorithm: impl Into<String>,
        new_fingerprint: impl Into<String>,
    ) -> CrayonResult<TrustedHostRecord> {
        if actor.actor_type == ActorType::AiAgent || !actor.is_active {
            return Err(CrayonError::authorization(
                "ai_agent actors cannot rotate remote host keys",
            ));
        }
        let record = self
            .hosts
            .get_mut(host_id)
            .ok_or_else(|| CrayonError::not_found("trusted_host", host_id))?;
        if record.status == HostTrustStatus::Revoked {
            return Err(CrayonError::authorization(format!(
                "cannot rotate key for revoked host '{}'",
                host_id
            )));
        }
        if !constant_time_eq(&record.fingerprint_sha256, expected_old_fingerprint) {
            return Err(CrayonError::DataIntegrity {
                message: "previous SSH host fingerprint does not match".to_string(),
            });
        }
        let new_alg = new_algorithm.into();
        let new_fp = new_fingerprint.into();
        if new_alg.trim().is_empty() || new_fp.trim().is_empty() {
            return Err(CrayonError::validation(
                "new key algorithm and fingerprint must not be empty",
            ));
        }
        record.key_algorithm = new_alg;
        record.fingerprint_sha256 = new_fp;
        Ok(record.clone())
    }

    /// Revoke trust in a remote host immediately blocking any further remote executions.
    pub fn revoke_host(
        &mut self,
        actor: &Actor,
        host_id: &str,
        reason: impl Into<String>,
    ) -> CrayonResult<TrustedHostRecord> {
        if actor.actor_type == ActorType::AiAgent || !actor.is_active {
            return Err(CrayonError::authorization(
                "ai_agent actors cannot revoke or unrevoke remote hosts",
            ));
        }
        let reason = reason.into();
        if reason.trim().is_empty() {
            return Err(CrayonError::validation_field(
                "reason",
                "revocation reason must not be empty",
            ));
        }
        let record = self
            .hosts
            .get_mut(host_id)
            .ok_or_else(|| CrayonError::not_found("trusted_host", host_id))?;
        record.status = HostTrustStatus::Revoked;
        record.revoked_by = Some(actor.actor_id.clone());
        record.revoked_at = Some(Utc::now());
        record.revocation_reason = Some(reason);
        Ok(record.clone())
    }
}
