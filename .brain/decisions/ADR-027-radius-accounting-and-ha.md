# ADR-027 — RADIUS accounting deduplication, reconciliation, and HA prerequisites

- Status: proposed
- Date: 2026-12-08
- Owners: Crayon architecture owner; ISP domain owner
- Related requirements: EC-M14-0001; GATE-M14; ADR-027
- Related domains: ISP (U09-NETWORK; M14)
- Supersedes: none

## Context
Contract question: which verified architecture and boundaries govern radius accounting deduplication, reconciliation, and ha prerequisites?

M14 requires idempotent accounting and reliable AAA operations. Contract risk for M14 is critical: double-counted accounting packets or logged RADIUS secrets. In `.brain/audit/reference_ledger.json`, RFC 2866 is the active Informational accounting base spec updated by RFC 9765; RFC 5080 explicitly addresses implementation issues, retransmission, duplicate detection, and state handling. RFC 5176 defines CoA/Disconnect (updated by RFC 9765) and RFC 8559 covers dynamic authorization proxying. `ref-18-toughradius` is verified for standard auth/accounting and RadSec support and warns against unencrypted UDP on untrusted WAN links.

## Decision drivers
- Functional requirements: Start/Interim/Stop accounting ingestion, session correlation, deduplication, reconciliation reports, CoA/Disconnect linkage.
- Security: no RADIUS secret/authenticator logging, authorization-scoped operations, RadSec/WireGuard transport policy from ADR-025.
- Reliability: duplicate/retry safety, crash recovery, consistent session state across nodes.
- Performance: bounded write amplification for high-volume accounting.
- Maintainability: accounting state machine separated from packet parsing and VSA profiles.
- Compatibility: RFC 2866/RFC 5080 semantics plus CoA/Disconnect from RFC 5176/RFC 8559.
- Cost/resource limits: reuse CORE/ORM persistence and observability; no new database tier by default.

## Options considered
### Option A
Rust-native modular design for radius accounting deduplication, reconciliation, and ha prerequisites. Pros: CRAYON-owned idempotency keys, explicit state machine, auditable reconciliation, no secret leakage. Cons: must implement session correlation and HA rules. Risks: misclassified retransmissions or failover races if tests are incomplete.

### Option B
Deferred external runtime dependency for radius accounting deduplication, reconciliation, and ha prerequisites. Pros: mature accounting engine reuse. Cons: opaque duplicate semantics, Go/runtime coupling, less control of telemetry redaction. Risks: double-counting billing data and secret exposure.

## Decision
This ADR proposes Option A.

- Every accounting packet is normalized into an event with a deterministic dedup key derived from non-secret fields (session ID, identifier, event type, timestamp/sequence, and peer/realm scope as applicable).
- Session state follows an explicit Start → Interim* → Stop lifecycle with RFC 5080 duplicate/retransmission handling; late/out-of-order events are classified and retained for reconciliation.
- Accounting writes are transactional and idempotent; projections can be rebuilt from normalized events.
- CoA/Disconnect operations reference the same session identity and record correlation IDs without embedding secrets.
- HA prerequisites are explicit before multi-node operation: a shared/consistent durability boundary or leader-owned session partition, bounded clock skew, stable dedup storage, and tested failover behavior. A single-node deployment is the default supported HA boundary until these prerequisites are met.
- Reconciliation produces discrepancy reports for missing Stop, duplicate counts, duration mismatches, and VSA-derived usage anomalies.
- RADIUS secrets, packet authenticators, and subscriber credentials are never written to logs or telemetry.

## Consequences
Positive: billing-safe idempotency, auditable reconciliation, clear HA readiness criteria, reduced secret-leak risk.
Negative: dedup storage and reconciliation reports add write/query cost.
Neutral: HA can be enabled progressively after prerequisites pass.

## Security and operations impact
Threats: replayed accounting packets, double counting, stale failover state, clock-skew-induced dedup failure, secret leakage in logs. Permissions: accounting query/reconciliation access is authorization-scoped; CoA/Disconnect requires stronger approval. Migration: historical accounting records are imported with provenance flags and no assumed dedup. Backup/recovery: normalized events, session state, and dedup keys are backed up together; projections are disposable. Observability: log peer/realm, session ID, event type, dedup decision, correlation ID, and reconciliation status; redact all secret-class fields.

## Validation plan
POC: Start/Interim/Stop sequence with duplicate retransmission, late Stop, simulated crash, and forced failover once HA prerequisites are available. Tests: dedup key stability, RFC 5080 retransmission cases, transactional write rollback, projection rebuild, CoA/Disconnect correlation, reconciliation discrepancy detection, failover safety, and secret-redaction assertions. Measurements: ingest throughput, p95 write latency, and reconstruction time. Evidence: EC-M14-0001 integration/security checks and GATE-M14 review.

## Follow-up requirements/tasks
- ISP-ACCT-01: normalized accounting event and session state machine.
- ISP-DEDUP-01: deterministic dedup key and idempotent writes.
- ISP-RECON-01: discrepancy report and projection rebuild.
- ISP-COA-01: session correlation for CoA/Disconnect.
- ISP-HA-01: documented HA prerequisites and failover qualification gate.
- ISP-REDACT-01: accounting telemetry redaction suite.
