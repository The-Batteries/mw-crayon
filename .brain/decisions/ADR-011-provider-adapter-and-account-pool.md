# ADR-011 — Provider adapter trait and authorized account pooling

- Status: proposed
- Date: 2026-12-08
- Owners: AIROUTER domain owner (unassigned); AIGW domain owner (unassigned)
- Related requirements: no `CRY-REQ-AIROUTER-*` IDs are allocated in `.brain/batches/contract.json` yet; see BLUEPRINT §9.3 (Provider, ProviderConnection, ProviderAccount), §9.8, §9.9, §9.13 and design pack §41.3
- Related domains: AIGW (U02-AI, M05); AIROUTER (U02-AI, M06); CORE (credential consumption, M02)
- Supersedes: none

## Context

The AI Universe needs two seams: a trait that every upstream provider implementation satisfies, and a pool of authorized accounts that routing can select from.

BLUEPRINT §9.8 sets hard rules for the pool: only authorized credentials may enter; eligibility is scoped by provider, model, organization/workspace, policy and terms; account status follows `pending_validation → active → degraded → cooldown → reauth_required → disabled → revoked`; token refresh must be serialized or race-safe with no refresh storms; cooldown must record reason, source, expiry and retry-after evidence; raw credentials are never shared across tenants; and rotation must not be used to evade provider enforcement.

§9.3 defines `Provider`, `ProviderConnection` and `ProviderAccount` as separate entities, each holding a credential *reference* rather than a secret. §4.2 requires workers to receive scoped credentials rather than all platform secrets.

The external alternative in the reference ledger (Bifrost, OmniRoute, 9router) is to adopt a third-party pool/router. All are `optional_external_provider`; none may become a runtime dependency without a separate decision.

## Decision drivers

- Functional requirements: support the account types in §9.3 — API key, authorized OAuth, enterprise account, local runtime, custom.
- Security: tenant isolation of credentials (§6.7, §9.8); no raw secret in routing decisions or logs (§9.3, §9.8); SSRF validation of connection base URLs (§22.5).
- Reliability: race-safe refresh; deterministic cooldown; health state that does not flap.
- Performance: account selection must not add a database roundtrip on the hot path (§9.6 note, §23.1).
- Maintainability: adding a provider must mean one trait implementation plus catalog entries.
- Compatibility: the trait must accommodate local runtimes (no credentials) and enterprise gateways (custom headers) without special-casing in the router.
- Cost/resource limits: bounded concurrency per account (§9.3, §23.1).

## Options considered

### Option A — One trait per provider, thin pool keyed by provider

Each provider crate exposes a `ProviderAdapter`; the pool is a list of `ProviderAccount` per provider with round-robin selection. Refresh and cooldown are handled inside each adapter.

Pros / cons / risks.
- Pros: simple; each provider owns its quirks.
- Cons: refresh serialisation, cooldown and eligibility rules get re-implemented per provider and drift; cross-cutting rules from §9.8 have no single enforcement point.
- Risks: a provider that forgets to serialise refresh triggers token storms; tenant scoping depends on each adapter being correct.

### Option B — Shared adapter trait plus a central pool service owning lifecycle and leases (recommended)

A `ProviderAdapter` trait covers only protocol/upstream behaviour. A separate `AccountPool` service owns eligibility, status transitions, refresh serialisation, cooldown and per-account concurrency leases, independent of which provider an account belongs to.

Pros / cons / risks.
- Pros: §9.8 rules are enforced once and tested once; adapters stay small; routing (ADR-013) sees a uniform candidate set.
- Cons: two components to coordinate; the pool needs a snapshot/invalidation mechanism to stay off the database hot path.
- Risks: the pool becomes a bottleneck if every request takes a lock; mitigated by per-account atomics and sharded maps rather than a global mutex.

### Option C — External pool/router service

Adopt Bifrost or OmniRoute for provider abstraction and account pooling.

Pros / cons / risks.
- Pros: mature provider coverage.
- Cons: second runtime; credential custody moves outside the CRAYON vault (ADR-012); CRAYON cannot enforce its own tenant or terms rules on pool eligibility.
- Risks: unverified lineage for OmniRoute/FreeLLMAPI; ToS exposure from pooling strategies CRAYON does not control (§9.8 last bullet).

## Decision

Adopt Option B, subject to owner approval.

1. **`ProviderAdapter` trait** (Rust, object-safe, `Send + Sync`), minimum surface:
   - `fn id(&self) -> AdapterId` and `fn adapter_version(&self) -> SemVer`;
   - `fn capabilities(&self) -> CapabilitySet` (feeds ADR-010 and ADR-013);
   - `fn supported_auth(&self) -> &[AuthMethod]`;
   - `async fn validate(&self, conn, credential: CredentialHandle) -> ValidationResult` — used at connection creation and by health checks;
   - `async fn execute(&self, ctx: ExecutionContext, req: CanonicalRequest) -> Result<CanonicalResponse, UpstreamError>`;
   - `async fn execute_stream(&self, ctx, req) -> Result<CanonicalEventStream, UpstreamError>` (semantics per ADR-014);
   - `async fn refresh(&self, credential: CredentialHandle) -> Result<RefreshedCredential, RefreshError>` — optional, default returns `Unsupported`;
   - `fn classify_error(&self, raw: &RawUpstreamError) -> ErrorClass` — provider-specific mapping into the shared taxonomy.
   Adapters receive a `CredentialHandle` (an opaque reference resolved by the vault at call time), never a plaintext secret (ADR-012).
2. **`ExecutionContext`** carries tenant, workspace, attribution, request/attempt IDs, deadline, cancellation token, and the resolved network/proxy profile. It carries no secret material.
3. **Error taxonomy** (`ErrorClass`): `validation`, `unsupported`, `auth`, `permission`, `rate_limited`, `quota_exhausted`, `context_too_long`, `transient_network`, `upstream_5xx`, `timeout_first_byte`, `timeout_idle`, `cancelled`, `internal`. Retry policy per class is in §9.9 and ADR-014; the adapter only classifies.
4. **`AccountPool` service:**
   - Eligibility: an account is a routing candidate only if its status is `active`, it is scoped to the requesting tenant/workspace, its allowed model set contains the resolved model, its connection protocol matches the inbound protocol, and its terms-acknowledgement metadata is present where the provider requires it (§9.8 bullets 1–2).
   - Status lifecycle exactly as §9.8: `pending_validation`, `active`, `degraded`, `cooldown`, `reauth_required`, `disabled`, `revoked`. Transitions are recorded with actor, reason, timestamp and evidence; `revoked` is terminal.
   - Refresh: single-flight per credential. Concurrent requests observing an expired token await the in-flight refresh rather than starting another (§9.8 bullets 3–4). A failed refresh moves the account to `reauth_required`.
   - Cooldown: a record of `reason`, `source` (`provider_response | operator | policy`), `started_at`, `expires_at`, `retry_after_evidence`. Provider `Retry-After` is honoured when present (§9.9). Cooldown ends only at expiry or explicit operator action.
   - Concurrency lease: each account has a bounded in-flight counter; `try_acquire` is non-blocking and returns `None` when saturated so routing moves to the next candidate.
5. **Tenant isolation:** pool lookups are keyed by tenant/workspace first. An account registered under one tenant is never visible to, or selectable for, another (§9.8 bullet 6, §6.7).
6. **No enforcement evasion:** the pool MUST NOT rotate accounts to circumvent a provider rate limit, ban or usage restriction. Cooldown on a `rate_limited` or `quota_exhausted` signal applies to the account and is not "solved" by picking a sibling account for the same request unless the routing policy explicitly permits failover and the signal is transient (§9.8 bullet 7, §9.9).
7. **Health:** `degraded` is entered after N consecutive `transient_network`/`upstream_5xx` failures within a window (N and window are policy inputs, defaults set in the M06 design pack) and exited after M consecutive successes. Health is not a routing weight by itself; ADR-013 decides how it is used.
8. **Out of scope:** credential storage and encryption (ADR-012), routing strategy (ADR-013), quota observation (ADR-015).

## Consequences

Positive
- §9.8 rules have one enforcement point and one test suite.
- Adapters are small and provider-focused; a new provider does not touch pool logic.
- Routing operates on a uniform, pre-filtered candidate set.

Negative
- Two components to build and keep consistent (adapter capabilities vs. account allowed models).
- The pool needs an in-memory snapshot plus invalidation on account changes, which is extra machinery in local single-user mode.

Neutral
- `degraded` adds a status that operators must understand; it is advisory and does not block selection by itself.

## Security and operations impact

- Threats: cross-tenant account use; refresh storms exhausting OAuth grants; a malicious or misconfigured base URL used for SSRF; an adapter logging a bearer token in an error; pool rotation used to bypass provider enforcement.
- Permissions: registering, validating, disabling or revoking an account requires workspace admin scope (§6.4); adapters cannot change account status directly — they return evidence and the pool service applies transitions.
- SSRF: connection `base_url_override` is validated per §22.5 (scheme, loopback/private/link-local/metadata ranges, redirect and port rules) before first use and on every change; a blocked URL prevents `active` status.
- Logging: `ExecutionContext`, `UpstreamError` and `RoutingDecision` are secret-free by construction; the redaction test suite (§9.13, §22.8) covers adapter error paths. Headers are allowlisted for logging.
- Migration: existing single-credential connections become one `ProviderConnection` plus one `ProviderAccount` in `pending_validation`; they are not auto-activated.
- Recovery: pool state is derived from durable account records plus cooldown records; a process restart rebuilds the snapshot from the database and resumes in-flight cooldowns with their original expiry.
- Observability: gauges for accounts by status and tenant; counters for refresh single-flight joins, cooldown entries by reason, lease saturation; events `ai.account.cooldown_started.v1` and `ai.account.reauth_required.v1` (§9.11).

## Validation plan

- POC: two adapters (OpenAI Chat Completions, Anthropic Messages) against fake upstream servers; a pool with three accounts across two tenants.
- Tests (from §9.13 and §22.8):
  - Credential refresh race test: 100 concurrent requests on an expired token produce exactly one upstream refresh call.
  - Tenant isolation test: a request for tenant A never acquires or lists an account owned by tenant B.
  - Cooldown test: a fake 429 with `Retry-After` places the account in `cooldown` with matching `expires_at`; the account is not selectable until expiry.
  - Revocation test: a `revoked` account is never reactivated by a health check or operator "enable".
  - Lease saturation test: an account at its concurrency limit is skipped; the next eligible candidate is used and the exclusion reason is recorded.
  - SSRF test: a base URL resolving to a link-local address is rejected.
  - Secret-redaction test: force each adapter error path and assert no token or key material in logs or decision records.
  - Enforcement-evasion test: a policy without explicit failover does not select a sibling account after a `rate_limited` signal on the same request.
- Measurements: `try_acquire` p99 under 50 µs with 1,000 accounts in the snapshot (target to be confirmed against §23.2).
- Acceptance evidence: all tests above passing in CI plus the fake-provider conformance suite before M06 exit.

## Follow-up requirements/tasks

Stable `CRY-REQ-AIROUTER-PROVIDER-*` and `CRY-REQ-AIROUTER-POOL-*` IDs are not yet allocated in `contract.json`; allocate them when the M06 requirements are authored. This record depends on:

- ADR-010 (canonical schema) — adapter inputs and outputs.
- ADR-012 (credential vault) — supplies `CredentialHandle` and refresh material.
- ADR-013 (routing policy) — consumes the eligible candidate set.
- ADR-015 (quota truth) — supplies the quota signals that drive `cooldown` and `quota_exhausted`.

Open questions for the owner:
- Whether "enterprise account" (header-based auth through a corporate gateway) needs its own `AuthMethod` or is `custom` with a header template.
- Whether `degraded` thresholds are global defaults, per-provider, or per-policy.
