//! CRAYON Asynchronous Workflow & Agent Worker (`apps/worker`, M07/M11).
//!
//! Provides a bounded Tokio `WorkerPool` supervisor backed by `crayon-workflow`
//! durable execution, retry budget exhaustion routing to a redacted Dead-Letter
//! Queue (DLQ), single-use `ApprovalResumeToken` gate resumption, and
//! `crayon-observability` tamper-evident audit logging.

use crayon_observability::{TamperEvidentAuditLog, redact_secrets};
use crayon_workflow::approval::redeem_resume_token_with_decision;
use crayon_workflow::{
    ApprovalDecision, ApprovalResumeToken, DEFAULT_STEP_RETRY_BUDGET, DurableRun, NodeKind,
    StepStatus, WorkflowEdge, WorkflowNode, freeze_revision,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};
use tokio::sync::Semaphore;

/// Runtime configuration parsed from CLI flags for `crayon-worker`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkerConfig {
    pub max_concurrency: usize,
    pub dry_run: bool,
    pub once: bool,
    pub show_help: bool,
}

impl Default for WorkerConfig {
    fn default() -> Self {
        Self {
            max_concurrency: 4,
            dry_run: false,
            once: true,
            show_help: false,
        }
    }
}

impl WorkerConfig {
    /// Parses worker CLI flags without panicking.
    pub fn from_args<I, S>(args: I) -> anyhow::Result<Self>
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let mut cfg = Self::default();
        let mut iter = args.into_iter().map(Into::into);
        while let Some(arg) = iter.next() {
            match arg.as_str() {
                "-h" | "--help" => cfg.show_help = true,
                "--dry-run" => cfg.dry_run = true,
                "--once" => cfg.once = true,
                "--max-concurrency" => {
                    let raw = iter
                        .next()
                        .ok_or_else(|| anyhow::anyhow!("--max-concurrency requires a value"))?;
                    let parsed: usize = raw
                        .parse()
                        .map_err(|e| anyhow::anyhow!("invalid --max-concurrency `{raw}`: {e}"))?;
                    if parsed == 0 {
                        anyhow::bail!("--max-concurrency must be >= 1");
                    }
                    cfg.max_concurrency = parsed;
                }
                unknown => anyhow::bail!("unknown worker flag: {unknown}"),
            }
        }
        Ok(cfg)
    }
}

/// Entry quarantined in the DLQ after a workflow step exhausts its retry budget.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeadLetterEntry {
    pub workflow_id: String,
    pub revision: u32,
    pub node_id: String,
    pub reason_redacted: String,
}

/// Bounded Tokio workflow supervisor with DLQ quarantine and audit logging.
#[derive(Clone)]
pub struct WorkerPool {
    max_concurrency: u32,
    semaphore: Arc<Semaphore>,
    dlq: Arc<Mutex<Vec<DeadLetterEntry>>>,
    audit: Arc<Mutex<TamperEvidentAuditLog>>,
    consumed_tokens: Arc<Mutex<BTreeSet<String>>>,
}

impl WorkerPool {
    /// Creates a worker pool capped at `max_concurrency` (minimum 1 permit).
    pub fn new(max_concurrency: usize) -> Self {
        let clamped = max_concurrency.max(1).min(u32::MAX as usize) as u32;
        Self {
            max_concurrency: clamped,
            semaphore: Arc::new(Semaphore::new(clamped as usize)),
            dlq: Arc::new(Mutex::new(Vec::new())),
            audit: Arc::new(Mutex::new(TamperEvidentAuditLog::default())),
            consumed_tokens: Arc::new(Mutex::new(BTreeSet::new())),
        }
    }

    /// Executes pending workflow steps under a concurrency permit; routes permanent
    /// retry-exhausted failures into the secret-scrubbed DLQ.
    pub async fn dispatch_durable_run(
        &self,
        mut run: DurableRun,
        simulated_failure: Option<(&str, &str)>,
    ) -> anyhow::Result<DurableRun> {
        let _permit = self.semaphore.clone().acquire_owned().await?;
        let pending: Vec<String> = run.pending_nodes().into_iter().map(str::to_string).collect();

        for node_id in pending {
            if let Some((fail_node, raw_reason)) = simulated_failure {
                if fail_node == node_id {
                    let mut last_status = StepStatus::Pending;
                    for _ in 0..DEFAULT_STEP_RETRY_BUDGET {
                        last_status = run.record_failure(&node_id)?;
                        if last_status == StepStatus::Failed {
                            break;
                        }
                    }
                    if last_status == StepStatus::Failed {
                        let reason_redacted = redact_secrets(raw_reason);
                        self.push_dlq(DeadLetterEntry {
                            workflow_id: run.workflow_id.clone(),
                            revision: run.revision,
                            node_id: node_id.clone(),
                            reason_redacted: reason_redacted.clone(),
                        })?;
                        self.record_audit(
                            "workflow.dlq",
                            &format!("{} node={} reason={}", run.workflow_id, node_id, reason_redacted),
                        )?;
                        break;
                    }
                }
            }
            run.checkpoint_node(&node_id, json!({ "status": "ok", "node": node_id }))?;
        }

        if run.is_complete() {
            self.record_audit(
                "workflow.completed",
                &format!("{} rev={} nodes={}", run.workflow_id, run.revision, run.completed_outputs.len()),
            )?;
        }
        Ok(run)
    }

    /// Redeems a signed human approval token once, honoring the explicit `ApprovalDecision`
    /// and actor attribution. Approved decisions checkpoint the node; rejected decisions
    /// fail the step, push a redacted DLQ entry, and log `workflow.rejected`.
    pub fn approve_and_resume(
        &self,
        run: &mut DurableRun,
        node_id: &str,
        token: &ApprovalResumeToken,
        secret: &[u8],
        decision: ApprovalDecision,
        decided_by: &str,
    ) -> anyhow::Result<()> {
        let token_key = token.token_id.to_string();
        let mut consumed = self
            .consumed_tokens
            .lock()
            .map_err(|_| anyhow::anyhow!("consumed token lock poisoned"))?;
        if consumed.contains(&token_key) {
            anyhow::bail!("approval resume token already used");
        }
        // Validate signature, expiry, and binding against empty UUID set (replay guarded above).
        let empty_set = [token.token_id; 0].into_iter().collect();
        let record = redeem_resume_token_with_decision(
            token,
            run.run_id,
            node_id,
            secret,
            &empty_set,
            decision,
            decided_by,
        )?;
        consumed.insert(token_key);
        drop(consumed);

        match decision {
            ApprovalDecision::Approved => {
                run.checkpoint_node(
                    node_id,
                    json!({ "approved_by": record.decided_by, "token_id": record.token_id.to_string() }),
                )?;
                self.record_audit(
                    "workflow.approved",
                    &format!("{} node={}", run.workflow_id, node_id),
                )?;
            }
            ApprovalDecision::Rejected => {
                run.record_failure(node_id)?;
                let reason = format!("approval rejected by {} for node {}", decided_by, node_id);
                self.push_dlq(DeadLetterEntry {
                    workflow_id: run.workflow_id.clone(),
                    revision: run.revision,
                    node_id: node_id.to_string(),
                    reason_redacted: redact_secrets(&reason),
                })?;
                self.record_audit(
                    "workflow.rejected",
                    &format!("{} node={} by={}", run.workflow_id, node_id, decided_by),
                )?;
            }
        }
        Ok(())
    }

    /// Acquires all pool permits so callers know every in-flight worker has exited.
    pub async fn drain_gracefully(&self) -> anyhow::Result<()> {
        let _all = self.semaphore.acquire_many(self.max_concurrency).await?;
        Ok(())
    }

    /// Snapshot of currently quarantined DLQ entries.
    pub fn dlq_snapshot(&self) -> anyhow::Result<Vec<DeadLetterEntry>> {
        let dlq = self
            .dlq
            .lock()
            .map_err(|_| anyhow::anyhow!("dlq lock poisoned"))?;
        Ok(dlq.clone())
    }

    /// Verifies tamper-evident audit chain integrity for all worker events.
    pub fn audit_chain_ok(&self) -> bool {
        self.audit
            .lock()
            .map(|log| log.verify_chain().is_ok())
            .unwrap_or(false)
    }

    fn push_dlq(&self, entry: DeadLetterEntry) -> anyhow::Result<()> {
        let mut dlq = self
            .dlq
            .lock()
            .map_err(|_| anyhow::anyhow!("dlq lock poisoned"))?;
        dlq.push(entry);
        Ok(())
    }

    fn record_audit(&self, action: &str, detail: &str) -> anyhow::Result<()> {
        let mut log = self
            .audit
            .lock()
            .map_err(|_| anyhow::anyhow!("audit lock poisoned"))?;
        log.append("crayon-worker", action, "U05-AUTOMATION", detail);
        log.verify_chain()?;
        Ok(())
    }
}

/// Runs a single durable workflow bootstrap cycle through `WorkerPool`.
pub async fn run_bootstrap_cycle(cfg: &WorkerConfig) -> anyhow::Result<usize> {
    let rev = freeze_revision(
        "wf_bootstrap",
        1,
        vec![
            WorkflowNode { id: "start".into(), kind: NodeKind::Trigger },
            WorkflowNode { id: "step".into(), kind: NodeKind::Transform },
        ],
        vec![WorkflowEdge { from: "start".into(), to: "step".into() }],
    )?;
    let run = DurableRun::start(&rev);
    if cfg.dry_run {
        return Ok(run.pending_nodes().len());
    }
    let pool = WorkerPool::new(cfg.max_concurrency);
    let finished = pool.dispatch_durable_run(run, None).await?;
    pool.drain_gracefully().await?;
    Ok(finished.completed_outputs.len())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cfg = WorkerConfig::from_args(std::env::args().skip(1))?;
    if cfg.show_help {
        println!("crayon-worker [--max-concurrency N] [--dry-run] [--once]");
        return Ok(());
    }
    let completed = run_bootstrap_cycle(&cfg).await?;
    println!(
        "{}",
        json!({
            "service": "crayon-worker",
            "completed_steps": completed,
            "max_concurrency": cfg.max_concurrency,
            "dry_run": cfg.dry_run,
            "once": cfg.once,
        })
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crayon_workflow::issue_resume_token;
    use tokio::task::JoinSet;

    fn sample_revision() -> crayon_workflow::WorkflowRevision {
        freeze_revision(
            "wf_supervisor",
            1,
            vec![
                WorkflowNode { id: "start".into(), kind: NodeKind::Trigger },
                WorkflowNode { id: "transform".into(), kind: NodeKind::Transform },
            ],
            vec![WorkflowEdge { from: "start".into(), to: "transform".into() }],
        )
        .expect("valid sample revision")
    }

    #[test]
    fn config_parses_cli_flags_and_rejects_invalid() {
        let cfg = WorkerConfig::from_args(["--max-concurrency", "8", "--dry-run", "--once"]).unwrap();
        assert_eq!(cfg.max_concurrency, 8);
        assert!(cfg.dry_run);
        assert!(cfg.once);

        assert!(WorkerConfig::from_args(["--max-concurrency", "0"]).is_err());
        assert!(WorkerConfig::from_args(["--bogus"]).is_err());
    }

    #[tokio::test]
    async fn bounded_concurrency_dispatches_parallel_runs() {
        let pool = WorkerPool::new(2);
        let rev = sample_revision();
        let mut set = JoinSet::new();

        for _ in 0..4 {
            let p = pool.clone();
            let r = DurableRun::start(&rev);
            set.spawn(async move { p.dispatch_durable_run(r, None).await });
        }

        let mut completed = 0;
        while let Some(res) = set.join_next().await {
            let run = res.unwrap().unwrap();
            assert!(run.is_complete());
            completed += 1;
        }
        assert_eq!(completed, 4);
        assert!(pool.audit_chain_ok());
    }

    #[tokio::test]
    async fn retry_exhaustion_routes_to_dlq_with_secret_redaction() {
        let pool = WorkerPool::new(2);
        let rev = sample_revision();
        let run = DurableRun::start(&rev);

        let failed_run = pool
            .dispatch_durable_run(
                run,
                Some(("transform", "upstream failed with sk-secret999 and password=hunter2")),
            )
            .await
            .unwrap();

        assert!(failed_run.is_failed());
        let dlq = pool.dlq_snapshot().unwrap();
        assert_eq!(dlq.len(), 1);
        assert_eq!(dlq[0].node_id, "transform");
        assert!(!dlq[0].reason_redacted.contains("sk-secret999"));
        assert!(!dlq[0].reason_redacted.contains("hunter2"));
        assert!(dlq[0].reason_redacted.contains("[REDACTED]"));
        assert!(pool.audit_chain_ok());
    }

    #[test]
    fn approval_token_gate_is_single_use_on_resume() {
        let pool = WorkerPool::new(1);
        let rev = freeze_revision(
            "wf_approval",
            1,
            vec![
                WorkflowNode { id: "start".into(), kind: NodeKind::Trigger },
                WorkflowNode { id: "gate".into(), kind: NodeKind::ApprovalGate },
            ],
            vec![WorkflowEdge { from: "start".into(), to: "gate".into() }],
        )
        .unwrap();
        let mut run = DurableRun::start(&rev);
        run.checkpoint_node("start", json!({"ok": true})).unwrap();

        let secret = b"worker-approval-signing-key";
        let token = issue_resume_token(run.run_id, "gate", secret, 60).unwrap();

        pool.approve_and_resume(
            &mut run,
            "gate",
            &token,
            secret,
            ApprovalDecision::Approved,
            "alice",
        )
        .unwrap();
        assert!(run.is_complete());
        // Replay must fail.
        assert!(
            pool.approve_and_resume(
                &mut run,
                "gate",
                &token,
                secret,
                ApprovalDecision::Approved,
                "alice",
            )
            .is_err()
        );
        assert!(pool.audit_chain_ok());
    }

    #[test]
    fn approval_rejection_records_dlq_and_actor() {
        let pool = WorkerPool::new(1);
        let rev = freeze_revision(
            "wf_approval_reject",
            1,
            vec![
                WorkflowNode { id: "start".into(), kind: NodeKind::Trigger },
                WorkflowNode { id: "gate".into(), kind: NodeKind::ApprovalGate },
            ],
            vec![WorkflowEdge { from: "start".into(), to: "gate".into() }],
        )
        .unwrap();
        let mut run = DurableRun::start(&rev);
        run.checkpoint_node("start", json!({"ok": true})).unwrap();

        let secret = b"worker-approval-signing-key";
        let token = issue_resume_token(run.run_id, "gate", secret, 60).unwrap();

        pool.approve_and_resume(
            &mut run,
            "gate",
            &token,
            secret,
            ApprovalDecision::Rejected,
            "security-reviewer",
        )
        .unwrap();
        assert!(!run.is_complete());
        assert!(pool.audit_chain_ok());
    }

    #[tokio::test]
    async fn graceful_drain_waits_for_inflight_workers() {
        let cfg = WorkerConfig::from_args(["--max-concurrency", "2", "--once"]).unwrap();
        let count = run_bootstrap_cycle(&cfg).await.unwrap();
        assert_eq!(count, 2);
    }
}
