# ADR-019 — Workflow immutable revisions, durable waits, and SSRF guard

- Status: proposed
- Date: 2026-12-08
- Owners: Crayon architecture owner; FLOW domain owner
- Related requirements: EC-M11-0001; GATE-M11; ADR-019
- Related domains: FLOW (U05-AUTOMATION; M11)
- Supersedes: none

## Context
Contract question: which verified architecture and boundaries govern workflow immutable revisions, durable waits, and SSRF guard?

M11 must execute versioned visual workflows with durable waits, human approvals, and SSRF guards. Contract risk for M11 is high: SSRF via HTTP nodes or duplicate side effects during crash recovery. In `.brain/audit/reference_ledger.json`, `ref-11-n8n` is verified but classified `reference_architecture_only (do_not_vendor_due_to_SUL)` under Sustainable Use License v1.0; its declarative node/trigger DAG, typed credential/connection abstraction, and visual replay patterns are useful references, while embedding/white-labeling n8n or `.ee` modules is out of scope. `ref-01-loco-rs` is verified Apache-2.0 and supplies worker/migration conventions, not a workflow runtime dependency.

## Decision drivers
- Functional requirements: visual DAG definitions, immutable revisions, typed node inputs/outputs, durable timers, human approval steps, replay/inspection.
- Security: SSRF prevention, credential isolation, least-privilege connectors, no arbitrary script execution.
- Reliability: crash-safe resume, step idempotency, at-most-once side effects for external calls, explicit cancellation.
- Performance: asynchronous worker execution; request handlers only enqueue/observe.
- Maintainability: Rust-native modules with stable contracts and no SUL/.ee code coupling.
- Compatibility: consumes CORE identity/authz, ORM persistence, AIGW canonical calls, AGENT tool permissions, and WORK assignment context.
- Cost/resource limits: reuse SQLite/ORM durable storage; no new external runtime service.

## Options considered
### Option A
Rust-native modular design for workflow immutable revisions, durable waits, and SSRF guard. Pros: matches CRAYON stack, explicit trust boundaries, auditable durability and egress policy. Cons: requires building node contracts and replay UI plumbing. Risks: incomplete state-machine coverage or connector-elevation mistakes during early implementation.

### Option B
Deferred external runtime dependency for workflow immutable revisions, durable waits, and SSRF guard. Pros: faster visual-editor parity by mirroring an existing engine. Cons: SUL v1.0 and `.ee` restrictions, non-Rust runtime coupling, weaker control over SSRF and secret isolation. Risks: license boundary violations and opaque crash-recovery semantics.

## Decision
This ADR proposes Option A.

- Workflow definitions are immutable once published: each publish creates a content-addressed revision ID; runs pin one revision and cannot mutate it.
- Node schemas are versioned and typed; credentials are referenced by opaque IDs from CORE secret storage and are never embedded in workflow JSON.
- Runtime state is persisted through CORE/ORM with an append-only transition log, step-level idempotency keys, durable timers, approval gates, cancellation, and retry classification.
- HTTP nodes pass through a centralized SSRF guard: scheme allowlist, DNS/IP resolution checks against loopback/private/link-local/metadata ranges, redirect revalidation, response-size/time limits, and no implicit credential forwarding.
- Arbitrary user scripts and vendored n8n/`.ee` code are excluded; external capabilities enter only through typed connector contracts.
- Replay is inspection-oriented and bounded; it never silently reissues side effects without a new explicit run/idempotency scope.

## Consequences
Positive: deterministic audits of which workflow revision ran; safe resume after crashes; uniform SSRF policy; no license contamination from SUL or `.ee` code.
Negative: connector ecosystem grows more slowly; node authors must conform to typed schemas and idempotency rules.
Neutral: visual editor and runtime can evolve independently behind revision contracts.

## Security and operations impact
Threats: SSRF to cloud metadata, replay-triggered duplicate side effects, credential exfiltration through crafted URLs, approval bypass. Permissions: only authorized users may publish revisions, start runs, approve gates, or rotate connector credentials. Migration: existing ad-hoc workflows must be imported as new immutable revisions. Backup/recovery: transition log, timer state, and idempotency keys must be backed up atomically. Observability: emit revision ID, run ID, step ID, decision reason, guard deny reason, and redacted connector identity; never log secrets or full URLs with credentials.

## Validation plan
POC: one DAG with timer, human approval, HTTP connector, and crash injection. Tests: revision immutability, run pinning, idempotency under restart, SSRF denial matrix (DNS rebinding, redirects, IPv6/local ranges), approval authorization, cancellation, and replay safety. Measurements: recovery time after forced restart and guard overhead per HTTP node. Evidence: EC-M11-0001 integration/security checks and GATE-M11 review.

## Follow-up requirements/tasks
- FLOW-REVISION-01: revision/hash contract and publish API.
- FLOW-DURABLE-01: transition log, timer, approval, and idempotency store.
- FLOW-SSRF-01: centralized egress guard and denial telemetry.
- FLOW-CONNECTOR-01: typed credential/connector abstraction.
- FLOW-REPLAY-01: bounded inspection/replay semantics.
