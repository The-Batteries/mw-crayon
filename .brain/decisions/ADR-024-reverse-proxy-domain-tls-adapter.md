# ADR-024 — Reverse proxy, domain binding, and TLS adapter contract

- Status: proposed
- Date: 2026-12-08
- Owners: Crayon architecture owner; CLOUD domain owner
- Related requirements: EC-M13-0001; GATE-M13; ADR-024
- Related domains: CLOUD (U08-CLOUD; M13)
- Supersedes: none

## Context
Contract question: which verified architecture and boundaries govern reverse proxy, domain binding, and TLS adapter contract?

M13 operates authorized servers and deployment workflows and must expose services safely through domains and TLS. In `.brain/audit/reference_ledger.json`, `ref-17-coolify` is verified Apache-2.0 and an approved deployment platform/reference, with Traefik dynamic reverse proxy and automated SSL as adopted concepts. The same ledger notes Coolify trademark/logo restrictions and that its control plane holds Docker socket/SSH credentials, so CRAYON must define a narrow adapter boundary rather than embedding or reimplementing the full PaaS.

## Decision drivers
- Functional requirements: bind services to domains, route paths/hosts, provision/renew certificates, rollback route changes.
- Security: no wildcard exposure by accident, certificate/key protection, strict ownership checks, fail-closed proxy config.
- Reliability: route changes are reversible; TLS renewal failures are detected and surfaced.
- Performance: dynamic route updates without service downtime.
- Maintainability: adapter interface hides provider-specific proxy/TLS implementation.
- Compatibility: supports Coolify/Traefik-style dynamic routing as the designated deployment plane.
- Cost/resource limits: reuse existing TLS/proxy infrastructure; do not build a new CA or proxy dataplane.

## Options considered
### Option A
Rust-native modular design for reverse proxy, domain binding, and TLS adapter contract. Pros: CRAYON-owned domain ownership and safety policy, provider-neutral adapter, clear audit trail. Cons: must reconcile desired vs observed proxy state. Risks: drift if external proxy config is edited manually.

### Option B
Deferred external runtime dependency for reverse proxy, domain binding, and TLS adapter contract. Pros: direct use of existing PaaS routing UI. Cons: control-plane credential blast radius and trademark/PaaS coupling. Risks: accidental domain takeover or unreviewed TLS changes.

## Decision
This ADR proposes Option A.

- Domain bindings are typed resources with owner, service target, path/host rules, TLS mode, and revision ID; changes are proposed as diffs and applied through the adapter.
- The adapter is provider-neutral at the contract layer; the approved implementation target is Coolify/Traefik-style dynamic routing with automated SSL.
- Certificate material is never copied into CRAYON logs, UI, or agent context; the adapter handles providers/secrets through their own stores.
- Wildcard or catch-all routes require explicit elevated confirmation; default bindings are host-specific.
- Desired route state is reconciled with observed proxy state, and drift is reported rather than silently overwritten.
- Rollback restores the prior binding revision and verifies route/TLS status after apply.
- Coolify source/architecture may be referenced under Apache-2.0, but Coolify trademark/logo are not reused for commercial hosted derivatives.

## Consequences
Positive: safer domain/TLS operations, reversible route changes, reduced PaaS coupling, clearer drift detection.
Negative: reconciliation logic is additional work; provider adapter must be maintained.
Neutral: other proxies can be added later behind the same contract.

## Security and operations impact
Threats: domain takeover, certificate/key leakage, misrouted traffic to unauthorized service, accidental wildcard exposure, stale route after rollback. Permissions: domain ownership and service ownership are both checked; TLS/wildcard changes require stronger approval. Migration: existing bindings are imported as baseline revisions before CRAYON manages them. Backup/recovery: persist desired binding state and revision history; proxy/TLS state remains provider-owned. Observability: log binding revision, domain, target service, apply result, TLS status, and drift reason; never log private keys or raw credentials.

## Validation plan
POC: one domain binding, one TLS provisioning/renewal simulation, one wildcard denial, one drift case, and one rollback. Tests: ownership authorization, route diff preview, wildcard confirmation, TLS status handling, drift reporting, rollback verification, and provider failure handling. Measurements: route apply time and reconciliation interval. Evidence: EC-M13-0001 integration/security checks and GATE-M13 review.

## Follow-up requirements/tasks
- CLOUD-DOMAIN-01: typed domain binding resource and ownership checks.
- CLOUD-TLSADAPTER-01: provider-neutral proxy/TLS adapter contract.
- CLOUD-DRIFT-01: desired/observed route reconciliation.
- CLOUD-WILDCARD-01: elevated confirmation for wildcard/catch-all routes.
- CLOUD-ROLLBACK-01: binding revision rollback and verification.
