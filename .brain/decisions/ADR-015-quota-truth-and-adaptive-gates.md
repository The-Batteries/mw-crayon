# ADR-015 — Quota truth model separating reported, observed, and estimated

- Status: proposed
- Date: 2026-12-08
- Owners: AIROUTER domain owner (unassigned)
- Related requirements: no `CRY-REQ-AIROUTER-QUOTA-*` IDs are allocated in `.brain/batches/contract.json` yet; see BLUEPRINT §9.3 (QuotaObservation), §9.10, §9.12, §9.13 and design pack §41.3
- Related domains: AIROUTER (U02-AI, M06); AIGW (usage source, M05); OBS (cost attribution, M19)
- Supersedes: none

## Context

BLUEPRINT §9.3 requires `QuotaObservation` to distinguish quota dimension, reported limit, observed usage, remaining estimate, reset time, **data source** (`provider_reported`, `observed`, `estimated`, `operator_configured`, `unknown`), observation time, confidence/quality and expiry/staleness — and states: "Do not merge provider-reported quota and CRAYON-estimated capacity into one unexplained number."

§9.9 ties quota to behaviour: on 429, honour `Retry-After` and cool down the account or model. §9.10 requires usage and cost records to state "whether value is reported or estimated" and forbids presenting estimates as invoices. §9.12 requires the quota dashboard to show "data-source/confidence labels". §9.13 lists quota concurrency race tests.

What is undecided: how observations from different sources coexist for the same account and dimension, how `quota-aware` routing (§9.7) consumes them, when an observation is too stale to act on, and how concurrent reservations avoid over-committing an account.

## Decision drivers

- Functional requirements: all five data sources representable; every dimension in §9.3; per-account and per-model observations.
- Security: tenant-scoped observations; a forged or misparsed provider header must not be able to disable an account fleet-wide; quota state must not leak across tenants.
- Reliability: conservative under uncertainty (unknown is not zero and not infinite); stale data is labelled and decays; concurrent reservations cannot double-spend.
- Performance: routing reads quota from the in-memory snapshot path (ADR-013), not the database.
- Maintainability: one `QuotaObservation` schema for all providers; provider-specific header parsing isolated in adapters.
- Compatibility: works for providers that report nothing (local runtimes, some enterprise gateways) without pretending to know.
- Cost/resource limits: bounded observation history; no per-request database writes on the hot path.

## Options considered

### Option A — Single merged "remaining" number per account/dimension

Keep one row per (account, dimension) with a `remaining` value updated from whichever source spoke last.

Pros / cons / risks.
- Pros: trivial to store, query and display.
- Cons: directly violates §9.3; a CRAYON estimate can overwrite a provider-reported limit and vice versa; no way to express confidence.
- Risks: routing decisions made on a number whose meaning changed silently between requests; dashboards that look authoritative but are not.

### Option B — Source-tagged observation log with a derived, labelled view (recommended)

Every observation is an immutable record carrying its source, dimension, value(s), observed_at, confidence and expires_at. A derived `QuotaView` per (account, dimension) exposes each source separately plus a single `effective_remaining` that names which source produced it and why. Routing consumes the view; the dashboard renders the sources.

Pros / cons / risks.
- Pros: satisfies §9.3 and §9.12 exactly; audit trail of what was believed and when; confidence and staleness are first-class.
- Cons: more storage; the derivation rules need to be specified and tested.
- Risks: "effective_remaining" becomes the one number people read and the labels get ignored; mitigated by making the source part of the value type, not a side field.

### Option C — Trust provider-reported values only; no local estimation

Pros / cons / risks.
- Pros: never wrong about the source.
- Cons: useless for providers that report nothing, for pre-emptive budget enforcement and for capacity planning; cannot support reservations.
- Risks: local runtimes and many gateways become unrouteable under `quota-aware` strategies.

## Decision

Adopt Option B, subject to owner approval.

1. **`QuotaObservation` record** (append-only):
   `observation_id`, `tenant_scope`, `account_id`, `model_id?`, `dimension` (`rpm | rpd | tpm | tpd | monthly_credits | concurrent_requests | custom(name)`), `source` (`provider_reported | observed | estimated | operator_configured | unknown`), `limit?`, `used?`, `remaining?`, `reset_at?`, `window?`, `observed_at`, `expires_at`, `confidence` (`high | medium | low`), `evidence` (`response_headers | response_body | local_counter | operator_entry | heuristic`), `attempt_id?`.
   At least one of `limit`, `used`, `remaining` is present; `unknown` source carries none and only records that no information is available.
2. **Sources.**
   - `provider_reported` — parsed by the adapter from response headers or body (e.g. `x-ratelimit-*`, `retry-after`, Anthropic `ratelimit-*`-style fields where present). `evidence` names which. Confidence `high` when both limit and remaining are present, `medium` otherwise.
   - `observed` — CRAYON's own counters of requests and tokens actually sent through this gateway for the account in the window. Confidence `high` for request counts, `medium` for token counts (tokenisation is estimated until usage is reported).
   - `estimated` — derived projections (e.g. remaining extrapolated from `used` and window, or a token estimate before a call). Always `low` or `medium`; never `high`.
   - `operator_configured` — a limit entered by an operator (plan tier, contract). Confidence `medium`; `used` under this source is always drawn from `observed`.
   - `unknown` — no data; carries only `observed_at` and a short `expires_at`.
3. **Derivation (`QuotaView`).** For each (account, dimension), computed on read and cached in the routing snapshot:
   - `reported`: latest non-expired `provider_reported`, with its confidence.
   - `observed`: latest `observed` window.
   - `estimated`: latest `estimated`.
   - `configured_limit`: latest `operator_configured`.
   - `effective_remaining`: chosen by precedence **`provider_reported` > `observed` against `operator_configured` > `estimated`**, and only from a source that is not expired. The value is a `SourcedValue { value, source, confidence, as_of, expires_at }` so the label cannot be lost in transit.
   - `status`: `ok | near_limit | exhausted | unknown | stale`. `exhausted` only when `effective_remaining` from a `high`/`medium` source is ≤ 0 or the account is in provider-signalled cooldown. `near_limit` when remaining/limit < `near_limit_ratio` (default 0.1). `unknown` when only `unknown` observations exist. `stale` when the newest observation is past `expires_at`.
4. **Staleness.** Every observation has `expires_at`. Provider-reported values expire after `reported_ttl` (default 60 s) unless the provider gave a reset time, in which case they expire at `reset_at`. `observed` windows roll with their dimension. `estimated` expires quickly (default 15 s). An expired observation is never used for `effective_remaining`; it remains in the log for audit.
5. **Routing consumption (ADR-013 step 5 and 7).**
   - `quota-aware` and `budget-aware` strategies exclude candidates with `status = exhausted`, penalise `near_limit` and `stale`, and treat `unknown` per policy (`allow | deprioritise | deny`; default `deprioritise`). The exclusion reason is recorded as `budget_blocked` or `quota_exhausted`.
   - **Reservation:** before dispatch, the gateway reserves `1` request and `estimated_input_tokens` against the `observed` window for the selected account using an atomic counter in the pool (ADR-011). On completion the reservation is reconciled to reported usage (or to the estimate if none was reported). A reservation that would push `effective_remaining` below zero is refused *before* the upstream call; the candidate is excluded and the next is tried. Reservation is optimistic and bounded; it is not a distributed lock.
   - A 429 response is authoritative regardless of the view: the account enters `cooldown` with `Retry-After` evidence (§9.9, ADR-011), and a `provider_reported` observation is recorded from the response.
6. **Tenant scope.** Observations and views are keyed by tenant first. Operator-configured limits are per tenant/account. Nothing in the quota model is shared across tenants.
7. **Usage and cost linkage (§9.10).** `UsageUpdate`/final usage records carry the same `source` vocabulary (`reported | estimated`). Cost records additionally carry `price_source`, `effective_date`, `currency` and `cost_calculation_version`. Quota views are inputs to routing; cost records are outputs for attribution. Neither is presented as an invoice; where a provider billing export is available, reconciliation is a separate job and its results are stored as a distinct `reconciled` record.
8. **No enforcement evasion.** Quota awareness exists to avoid wasted calls and to explain decisions. It MUST NOT be used to pick accounts specifically to circumvent a provider's limit that has been signalled for that account; a signalled cooldown applies to the account (ADR-011 rule 6).
9. **Adaptive gates.** Adaptive/bandit strategies that learn from quota observations are deferred (§9.7). When introduced they require an offline evaluation set, minimum observation counts, exploration limits, a deterministic fallback and operator override. "Gate" in this record means the conservative admit/exclude decision above, not a learned model.

## Consequences

Positive
- §9.3 and §9.12 are satisfied structurally: there is no unlabelled number anywhere in the quota path.
- Routing can be conservative without being blind: `unknown` is a state with a policy, not a silent zero.
- Concurrency races are handled by reservation against an atomic counter, and a 429 is always believed.

Negative
- More storage and a derivation step; the precedence rules must be documented for operators.
- Providers that report limits in unusual ways need per-adapter header parsing and fixtures.

Neutral
- Dashboards will show several numbers per dimension instead of one; that is the requirement.

## Security and operations impact

- Threats: header spoofing by a malicious "provider" endpoint (mitigated by SSRF validation of base URLs in ADR-011 and by capping the influence of any single observation: a `provider_reported` value cannot mark an account `exhausted` across other accounts or tenants); cross-tenant leakage through shared counters (prevented by tenant-keyed storage); an operator-configured limit being used to hide a provider signal (precedence puts `provider_reported` first).
- Permissions: writing `operator_configured` limits requires workspace admin scope; observations from adapters are written by the gateway service identity only.
- Migration: no prior quota state; accounts start with `unknown` and an optional operator-configured limit.
- Backup/recovery: observation log is ordinary database data; views are derived and rebuilt. Losing recent observations degrades to `unknown`, which is safe by default.
- Observability: gauges of accounts by quota `status` per tenant; counters of reservations refused, reconciliations, expirations by source; event `ai.quota.observed.v1` per provider-reported observation (§9.11). No prompt or response content in any quota record.
- Resource limits: observation log retention is bounded by age (default 7 days for `provider_reported`/`estimated`, 90 days for `observed` windows as rolled aggregates).

## Validation plan

- POC: fake upstream that returns rate-limit headers, 429 with `Retry-After`, and a variant that returns nothing; two tenants with overlapping account names.
- Tests (from §9.13 and §22.8):
  - Source precedence: with all four sources present and unexpired, `effective_remaining` comes from `provider_reported`; removing it falls to `observed`/`operator_configured`; removing that falls to `estimated`; the `SourcedValue` label matches in each case.
  - No merging: after a provider-reported update, the `observed` and `estimated` rows are unchanged and still readable.
  - Staleness: advancing the clock past `expires_at` changes `status` to `stale` and excludes the value from `effective_remaining`.
  - Reservation race: 200 concurrent requests against an account with `remaining = 100` produce at most 100 dispatches; the rest are excluded with `quota_exhausted` before any upstream call.
  - Reconciliation: a reservation of estimated tokens is replaced by reported usage on completion; when none is reported the estimate stays with `source = estimated`.
  - 429 authority: a 429 arrives while the view says `ok`; the account enters cooldown and a `provider_reported` observation is recorded.
  - Unknown handling: each of `allow | deprioritise | deny` produces the specified candidate treatment.
  - Tenant isolation: an operator limit and observations for tenant A do not affect tenant B's views.
  - Cost linkage: a usage record with `estimated` source never renders as an invoice line; reconciliation output is stored separately.
- Measurements: view computation p99 under 50 µs from cache; reservation check p99 under 20 µs (targets to be confirmed against §23.2).
- Acceptance evidence: tests above in CI; quota dashboard screenshot showing source and confidence labels; a race-test report before M06 exit.

## Follow-up requirements/tasks

Stable `CRY-REQ-AIROUTER-QUOTA-*` IDs are not yet allocated in `contract.json`; allocate them when the M06 requirements are authored. This record depends on:

- ADR-011 — account pool, cooldown, atomic per-account counters.
- ADR-013 — snapshot hosting of views and the exclusion reasons.
- ADR-014 — the final `UsageUpdate` that drives reconciliation.

Open questions for the owner:
- Default TTLs (`reported_ttl`, estimated TTL) and `near_limit_ratio`.
- Whether `monthly_credits` should support a `currency` field in v1 or be deferred to the OBS cost model (M19).
