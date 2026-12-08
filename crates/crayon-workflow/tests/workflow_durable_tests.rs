//! Durable workflow execution tests: frozen revisions, SSRF guards,
//! idempotent checkpoint resume, retry budgets, and approval resume tokens.

use crayon_workflow::{
    freeze_revision, is_private_or_reserved_ip, issue_resume_token, redeem_resume_token,
    crate_name, validate_outbound_url, ApprovalDecision, DurableRun, NodeKind, StepStatus,
    WorkflowEdge, WorkflowNode,
};
use serde_json::json;
use std::collections::BTreeSet;
use std::net::IpAddr;
use uuid::Uuid;

fn sample_nodes() -> Vec<WorkflowNode> {
    vec![
        WorkflowNode { id: "a".into(), kind: NodeKind::Trigger },
        WorkflowNode { id: "gate".into(), kind: NodeKind::ApprovalGate },
        WorkflowNode { id: "b".into(), kind: NodeKind::Transform },
        WorkflowNode {
            id: "http".into(),
            kind: NodeKind::HttpRequest { url: "https://api.example.com/webhook".into() },
        },
    ]
}

fn sample_edges() -> Vec<WorkflowEdge> {
    vec![
        WorkflowEdge { from: "a".into(), to: "gate".into() },
        WorkflowEdge { from: "gate".into(), to: "b".into() },
        WorkflowEdge { from: "b".into(), to: "http".into() },
    ]
}

#[test]
fn crate_name_stable_for_worker() {
    assert_eq!(crate_name(), "crayon-workflow");
}

#[test]
fn freeze_revision_rejects_cycles_and_duplicate_ids() {
    let cyclic = vec![
        WorkflowEdge { from: "a".into(), to: "b".into() },
        WorkflowEdge { from: "b".into(), to: "a".into() },
    ];
    assert!(freeze_revision("wf_1", 1, sample_nodes(), cyclic).is_err());

    let mut dupes = sample_nodes();
    dupes.push(WorkflowNode { id: "a".into(), kind: NodeKind::Transform });
    assert!(freeze_revision("wf_1", 1, dupes, sample_edges()).is_err());

    let rev = freeze_revision("wf_1", 1, sample_nodes(), sample_edges()).unwrap();
    assert_eq!(rev.revision, 1);
    assert_eq!(rev.published_sha256.len(), 64);
    // Freeze is content-addressed: same inputs → same hash.
    let rev2 = freeze_revision("wf_1", 2, sample_nodes(), sample_edges()).unwrap();
    assert_eq!(rev.published_sha256, rev2.published_sha256);
}

#[test]
fn freeze_revision_blocks_ssrf_in_http_nodes() {
    let nodes = vec![WorkflowNode {
        id: "h".into(),
        kind: NodeKind::HttpRequest { url: "http://169.254.169.254/latest/meta-data".into() },
    }];
    assert!(freeze_revision("wf_ssrf", 1, nodes, vec![]).is_err());
}

#[test]
fn ssrf_blocks_internal_hostnames_and_reserved_ranges() {
    for url in [
        "http://127.0.0.1:4550/api",
        "http://localhost/admin",
        "https://db.internal/query",
        "http://metadata.google.internal/computeMetadata/v1/",
        "http://100.64.0.1/",   // CGNAT
        "http://10.1.2.3/",     // RFC1918
        "http://172.16.0.1/",   // RFC1918
        "http://192.168.1.1/",   // RFC1918
        "http://169.254.169.254/", // cloud metadata
        "http://[::1]/",        // IPv6 loopback
        "http://[fd00::1]/",    // IPv6 ULA
        "http://[fe80::1]/",    // IPv6 link-local
        "ftp://api.example.com/file",
        "file:///etc/passwd",
    ] {
        assert!(validate_outbound_url(url).is_err(), "expected block: {url}");
    }

    for url in [
        "https://api.example.com/webhook",
        "https://example.com:8443/hook",
        "http://93.184.216.34/", // public v4
    ] {
        assert!(validate_outbound_url(url).is_ok(), "expected allow: {url}");
    }

    for ip in [
        "0.0.0.0",
        "100.64.12.3",
        "198.18.0.1",
        "240.0.0.1",
        "192.0.2.55",
        "fd00::dead:beef",
        "::1",
        "fe80::1",
        "fec0::1",
        "2001:db8::1",
        "::ffff:10.0.0.1",
    ] {
        let addr: IpAddr = ip.parse().unwrap();
        assert!(is_private_or_reserved_ip(addr), "expected reserved: {ip}");
    }
    let public: IpAddr = "8.8.8.8".parse().unwrap();
    assert!(!is_private_or_reserved_ip(public));
    let public6: IpAddr = "2606:4700:4700::1111".parse().unwrap();
    assert!(!is_private_or_reserved_ip(public6));
}

#[test]
fn durable_run_is_idempotent_on_checkpoint_resume() {
    let rev = freeze_revision("wf_2", 1, sample_nodes(), sample_edges()).unwrap();
    let mut run = DurableRun::start(&rev);
    assert_eq!(run.pending_nodes().len(), 4);

    // First checkpoint records the output.
    assert_eq!(run.checkpoint_node("a", json!({"ok": true})).unwrap(), true);
    // Re-checkpointing the same node is a no-op (idempotent crash-replay).
    assert_eq!(run.checkpoint_node("a", json!({"ok": false})).unwrap(), false);
    assert_eq!(run.completed_outputs.get("a").unwrap(), &json!({"ok": true}));
    assert_eq!(
        run.step_statuses.get("a").copied(),
        Some(StepStatus::Completed)
    );

    // Unknown node ids are rejected.
    assert!(run.checkpoint_node("nope", json!({})).is_err());

    // Serialize → resume from disk: the restored run keeps its completed work and
    // does not re-execute finished steps.
    run.checkpoint_node("gate", json!({"approved": true})).unwrap();
    let bytes = serde_json::to_vec(&run).unwrap();
    let mut resumed = DurableRun::resume_from_slice(&bytes).unwrap();
    assert_eq!(resumed.run_id, run.run_id);
    assert_eq!(resumed.completed_outputs.len(), 2);
    assert_eq!(resumed.pending_nodes(), vec!["b", "http"]);
    // Idempotent resume: checkpointing an already-completed node stays a no-op.
    assert_eq!(
        resumed.checkpoint_node("gate", json!({"approved": false})).unwrap(),
        false
    );
    assert_eq!(resumed.completed_outputs.get("gate").unwrap(), &json!({"approved": true}));

    resumed.checkpoint_node("b", json!({"rows": 3})).unwrap();
    resumed.checkpoint_node("http", json!({"status": 200})).unwrap();
    assert!(resumed.is_complete());
    assert!(!resumed.is_failed());
    assert!(resumed.pending_nodes().is_empty());
}

#[test]
fn step_retry_budget_bounds_failures() {
    let rev = freeze_revision("wf_3", 1, sample_nodes(), sample_edges()).unwrap();
    let mut run = DurableRun::start(&rev);
    assert_eq!(run.remaining_retries("b"), 3);

    // Two failures leave budget for one more attempt.
    assert_eq!(run.record_failure("b").unwrap(), StepStatus::Pending);
    assert_eq!(run.record_failure("b").unwrap(), StepStatus::Pending);
    assert_eq!(run.remaining_retries("b"), 1);
    // Budget exhausted → permanently failed.
    assert_eq!(run.record_failure("b").unwrap(), StepStatus::Failed);
    assert!(run.is_failed());
    assert_eq!(run.remaining_retries("b"), 0);

    // A later success still checkpointable? Completed-after-failure is refused by idempotency
    // only if already completed; failed steps may be retried externally but budget is 0.
    assert!(!run.is_complete());

    // Unknown nodes rejected.
    assert!(run.record_failure("missing").is_err());
    assert!(run.remaining_retries("missing") == 0);
}

#[test]
fn approval_gate_issues_and_spend_single_use_resume_token() {
    let secret = b"integration-secret";
    let run_id = Uuid::new_v4();
    let tok = issue_resume_token(run_id, "gate", secret, 600).unwrap();
    assert_eq!(tok.node_id, "gate");

    let mut consumed: BTreeSet<Uuid> = BTreeSet::new();
    let rec = redeem_resume_token(&tok, run_id, "gate", secret, &consumed).unwrap();
    assert_eq!(rec.decision, ApprovalDecision::Approved);
    assert_eq!(rec.run_id, run_id);

    // Redeeming consumes the token (single use).
    consumed.insert(rec.token_id);
    assert!(redeem_resume_token(&tok, run_id, "gate", secret, &consumed).is_err());
    // Wrong binding or wrong secret rejected.
    assert!(redeem_resume_token(&tok, Uuid::new_v4(), "gate", secret, &consumed).is_err());
    assert!(redeem_resume_token(&tok, run_id, "other", secret, &consumed).is_err());
    assert!(redeem_resume_token(&tok, run_id, "gate", b"bad", &consumed).is_err());
    // Expired token rejected.
    let expired = issue_resume_token(run_id, "gate", secret, -1).unwrap();
    assert!(redeem_resume_token(&expired, run_id, "gate", secret, &consumed).is_err());
}
