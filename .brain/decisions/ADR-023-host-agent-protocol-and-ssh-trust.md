# ADR-023 — Typed host-agent operation protocol and SSH host-key trust

- Status: proposed
- Date: 2026-12-08
- Owners: Crayon architecture owner; CLOUD domain owner
- Related requirements: EC-M13-0001; GATE-M13; ADR-023
- Related domains: CLOUD (U08-CLOUD; M13)
- Supersedes: none

## Context
Contract question: which verified architecture and boundaries govern typed host-agent operation protocol and ssh host-key trust?

M13 must operate authorized servers, Docker/Compose deployments, typed host operations, and rollbacks. Contract risk for M13 is critical: host command injection or unverified remote state after disconnect. In `.brain/audit/reference_ledger.json`, `ref-10a-agentreach-remote-coding` is verified MIT and informs the pattern of keeping API keys and agent binaries local while executing over SSH; it also requires strict host-key verification and least-privilege remote accounts. `ref-10b-agentreach-outreach` is unresolved and must not be used. `ref-17-coolify` is verified Apache-2.0 and an approved deployment platform/reference; its control plane holds Docker socket/SSH credentials, so its credential boundary is security-relevant.

## Decision drivers
- Functional requirements: typed host operations, deployment/rollback commands, status probes, transfer of bounded artifacts.
- Security: no shell-string injection, verified SSH host keys, least privilege, no secret forwarding, least-exposure audit.
- Reliability: remote state is explicitly refreshed or invalidated after disconnect.
- Performance: parallel probes with bounded concurrency and timeouts.
- Maintainability: versioned operation schema independent of UI and transport.
- Compatibility: works with Coolify-managed hosts and plain SSH hosts where policies allow.
- Cost/resource limits: reuse CORE secret store and existing host credentials; no new trust root.

## Options considered
### Option A
Rust-native modular design for typed host-agent operation protocol and SSH host-key trust. Pros: explicit schemas, auditable authorization, safe transport policy, CRAYON-owned state model. Cons: requires defining and versioning ops. Risks: incomplete op schema coverage and host-key rotation operational burden.

### Option B
Deferred external runtime dependency for typed host-agent operation protocol and SSH host-key trust. Pros: quicker remote execution using off-the-shell tooling. Cons: opaque trust handling, injected command strings, unverifiable remote state, unresolved reference risk. Risks: critical host compromise and stale destructive actions.

## Decision
This ADR proposes Option A.

- Host operations are versioned typed messages with operation ID, target ID, parameters, idempotency key, timeout, and expected result schema; free-form shell strings are rejected from UI or AI paths.
- SSH transport requires host-key pinning via a managed known-hosts trust store; host-key mismatch fails closed and requires explicit re-trust workflow.
- Agent binaries/API keys remain local where possible; remote accounts are least-privilege and scoped to intended hosts. No agent forwarding or blanket secret forwarding.
- Every operation is authorized against CORE identity/authz and target ownership before transport.
- Remote state observed during a session is timestamped; after disconnect or timeout it is marked stale until refreshed.
- Destructive operations require dry-run/preview where possible and explicit user confirmation; rollback operations are first-class typed ops.
- Unresolved `ref-10b-agentreach-outreach` and any social/outreach Agent-Reach candidate are out of scope.

## Consequences
Positive: reduced injection surface, verifiable host identity, clean audit trail, safer Coolify/host integrations.
Negative: op catalog must be maintained; host-key rotation needs operational runbooks.
Neutral: transport can later add non-SSH adapters behind the same typed contract.

## Security and operations impact
Threats: command injection, MITM via unverified host key, credential forwarding abuse, stale remote state causing wrong rollback, privilege escalation on host. Permissions: target ownership and operation type are both checked; elevated ops require stronger approval. Migration: existing ad-hoc SSH commands must be mapped to typed ops. Backup/recovery: persist trust store, op audit log, and last-known-good state separately from remote host. Observability: log target ID, op ID, host-key fingerprint, authorization result, duration, and state freshness; redact command outputs containing secrets.

## Validation plan
POC: typed deploy/status/rollback ops against one authorized host plus one host-key mismatch case. Tests: schema validation, injection payload rejection, host-key pin mismatch failure, no secret forwarding, authorization denial, stale-state invalidation, timeout/cancel, and rollback idempotency. Measurements: op latency and concurrent probe limits. Evidence: EC-M13-0001 integration/security checks and GATE-M13 review.

## Follow-up requirements/tasks
- CLOUD-OPPROTO-01: versioned typed operation schema and registry.
- CLOUD-SSHTRUST-01: managed known-hosts pinning and rotation workflow.
- CLOUD-OPAUTH-01: target ownership and op authorization checks.
- CLOUD-STATE-01: remote-state freshness and invalidation.
- CLOUD-ROLLBACK-01: first-class rollback op and dry-run policy.
