# ADR-013 — Routing policy versioning and snapshot cache invalidation

- Status: proposed
- Date: 2026-12-08
- Owners: AIROUTER domain owner (unassigned)
- Related requirements: no `CRY-REQ-AIROUTER-ROUTE-*` IDs are allocated in `.brain/batches/contract.json` yet; see BLUEPRINT §9.3 (RoutingPolicy, RoutingDecision), §9.6, §9.7 and design pack §41.3
- Related domains: AIROUTER (U02-AI, M06); AIGW (hot-path consumer, M05)
- Supersedes: none

## Context

BLUEPRINT §9.6 defines a twelve-step routing pipeline and adds: "Do not make a database roundtrip for every decision if a correct versioned in-memory policy snapshot can be used. Policy changes must invalidate/update cached snapshots safely."

§9.3 gives `RoutingPolicy` a policy ID/name/version, a scope (`global/org/workspace/project/agent/API key`), a requested-model selector, ordered candidates, a strategy, capability constraints, cost/latency/budget thresholds, retry/fallback policy, a stickiness rule, and a version plus active date. `RoutingDecision` must record the resolved model, candidate set, excluded candidates with reasons, selected account, **policy version**, and timestamp.

§9.7 lists the strategies (explicit, fixed priority, weighted, round robin, least recent usage, least in-flight, quota/health/latency/cost/capability-aware, sticky, budget-aware, composite) and defers adaptive/bandit algorithms. §9.13 requires routing determinism tests.

What is undecided: how a policy is resolved when several scopes match, how the snapshot is swapped without a window where requests see a half-updated policy, and how a decision is made reproducible after the fact.

## Decision drivers

- Functional requirements: scoped policy resolution; all §9.7 initial strategies; explainable decisions.
- Security: a policy change is an authorized, audited mutation; a stale snapshot must not keep applying a revoked or tightened policy indefinitely; policy cannot widen what the account pool (ADR-011) denies.
- Reliability: atomic snapshot swap; no torn reads; bounded staleness; deterministic given the same inputs.
- Performance: no database roundtrip per decision (§9.6); snapshot lookup and candidate filtering in microseconds.
- Maintainability: strategies are pluggable; adding one does not touch the pipeline.
- Compatibility: multi-process deployments (server plus workers, §4.2, §4.4) need cross-process invalidation, not just in-process.
- Cost/resource limits: snapshot memory bounded by policy count; no unbounded decision history in memory.

## Options considered

### Option A — Read policy from the database on every request

Pros / cons / risks.
- Pros: always current; no invalidation problem.
- Cons: one or more queries on the hot path, against §9.6; database latency and availability become gateway latency and availability.
- Risks: under load the routing read competes with usage writes for the same database.

### Option B — Immutable versioned snapshot with atomic swap (recommended)

Policies are loaded into an immutable `PolicySnapshot` with a monotonically increasing `snapshot_version`. Requests hold an `Arc` to the current snapshot for the duration of one decision. A change builds a new snapshot and swaps it in with a single atomic pointer store. Cross-process propagation uses a change notification (PostgreSQL `LISTEN/NOTIFY` in server modes; direct in-process call in local mode) plus a periodic version check as a safety net.

Pros / cons / risks.
- Pros: lock-free reads; no torn reads; `snapshot_version` is exactly what `RoutingDecision` records; stale duration is bounded and measurable.
- Cons: change notification is at-most-once, so a missed notification means staleness until the periodic check; snapshot rebuild cost is proportional to policy count.
- Risks: in a multi-process deployment, a worker without a database listener (or behind a partitioned connection) serves a stale policy; mitigated by the periodic version check and a maximum-staleness alarm.

### Option C — External policy engine or config service

Evaluate routing policy in a sidecar (OPA-style) or a distributed config store.

Pros / cons / risks.
- Pros: rich policy language; central distribution.
- Cons: network hop per decision (worse than Option A for latency) or a local cache that reintroduces the same invalidation problem with more parts; second runtime.
- Risks: policy language drift from the Rust candidate/strategy types; harder to test deterministically.

## Decision

Adopt Option B, subject to owner approval.

1. **Policy resolution order.** Scopes are evaluated most-specific first: `api_key → agent → project → workspace → organization → global`. The first scope with a policy whose selector matches the resolved model and whose capability constraints are satisfiable is used. Policies do not merge across scopes by default; an explicit `inherit: true` on a policy pulls in the next broader scope's candidate list as a fallback tail.
2. **`PolicySnapshot`.** An immutable structure containing all active policies, the model catalog and alias table, and the candidate view of the account pool at build time, stamped with `snapshot_version`, `built_at`, and `source_revision` (the highest policy row revision included).
3. **Atomic swap.** The current snapshot is held in an `ArcSwap` (or equivalent). A request loads the pointer once and uses that snapshot for the entire decision. Writers build a complete new snapshot before swapping; a partially built snapshot is never visible.
4. **Invalidation.**
   - **Local mode (§4.4):** the policy service calls `rebuild_and_swap()` directly after a committed mutation.
   - **Server/distributed modes:** a committed policy mutation writes the row and emits `NOTIFY routing_policy_changed, <revision>` in the same transaction. Every process listening on that channel rebuilds. Because `NOTIFY` is at-most-once and not delivered to disconnected listeners, each process also polls `max(revision)` every `poll_interval` (default 5 s) and rebuilds if it differs from its `source_revision`.
   - **Bounded staleness:** a snapshot older than `max_staleness` (default 30 s) in a server mode emits a `routing.snapshot.stale` metric and log; if older than `hard_staleness` (default 300 s) the gateway refuses new routing decisions with a `routing_snapshot_stale` error rather than serve an arbitrarily old policy. Thresholds are configuration, not constants.
   - **Disabling:** disabling or deleting a policy is a mutation like any other and invalidates immediately; there is no "grace" for tightened or revoked policies.
5. **Pipeline** (§9.6, made concrete). Given a snapshot:
   1. Authenticate and resolve virtual key (outside this record; input is a `CallerContext`).
   2. Resolve policy by the scope order above.
   3. Resolve model alias → `ModelDefinition`; derive `CapabilityRequirements` from the canonical request (ADR-010).
   4. Build candidates from the policy's ordered list joined to the pool's eligible accounts (ADR-011).
   5. Exclude with a recorded reason: `disabled`, `unauthorized`, `cooling_down`, `reauth_required`, `unsupported_capability`, `budget_blocked`, `saturated`, `terms_not_acknowledged`.
   6. Apply the strategy to the remaining candidates.
   7. Reserve concurrency (ADR-011 lease) and, when the quota model supports it, reserve estimated usage (ADR-015).
   8. Execute; on failure classify (ADR-011 `ErrorClass`) and evaluate retry safety per §9.9 and ADR-014.
   9. Fall back to the next candidate only if no visible output has been produced (ADR-014 boundary).
   10. Finalize usage, write the `RoutingDecision`, emit `ai.routing.decision_made.v1` (and `ai.routing.fallback_selected.v1` when applicable).
6. **`RoutingDecision` record.** Fields: `request_id`, `attempt_id`, `tenant_scope`, `requested_model`, `resolved_model`, `snapshot_version`, `policy_id`, `policy_version`, `strategy`, `candidates_considered[]` with per-candidate `excluded_reason?` or `selected`, `failover_chain[]`, `started_at`, `finished_at`, `final_result`. Never includes raw secrets (§9.3).
7. **Determinism.** For `fixed priority`, `explicit`, `round robin`, `weighted` and `capability-aware`, the same snapshot plus the same request plus the same pool state yields the same selection. `weighted random` is deterministic under a seeded RNG; the seed is derived from `request_id` so a decision can be replayed. Round-robin and least-recent-usage counters live in the pool (ADR-011), not the snapshot, and are the only non-snapshot inputs besides health and quota.
8. **Explainability.** `GET /api/v1/admin/routing-policies/{id}/explain` takes a canonical request and a snapshot version and returns the candidate list with exclusion reasons and the selection, without executing upstream (§9.12 "explanation preview").
9. **Adaptive strategies** are out of scope. When added they require an offline evaluation set, minimum observation counts, exploration limits, a deterministic fallback and operator override (§9.7).

## Consequences

Positive
- Hot path does zero database reads for routing.
- Every decision names the exact snapshot and policy version, so "why did this go to account X" is answerable after the fact.
- Disabling a policy or account takes effect within one rebuild, with a hard upper bound.

Negative
- Cross-process invalidation depends on `LISTEN/NOTIFY` and a poll; staleness is bounded, not zero.
- Snapshot rebuild cost grows with policy and catalog size; very large deployments may need incremental snapshots later.

Neutral
- Local mode and server mode use different notification mechanisms behind one `PolicyChangeSource` trait.

## Security and operations impact

- Threats: a low-privilege caller crafting a request to steer routing to a cheaper/less-restricted account (mitigated: capability requirements derive from the canonical request, not client headers; policy and pool scope are authoritative); stale policy continuing to allow a revoked account (mitigated by bounded staleness plus hard refusal); notification channel spoofing (the listener uses the same authenticated database connection; payloads carry only a revision number and trigger a re-read, never a direct apply).
- Permissions: creating, editing, activating, disabling or deleting a routing policy requires organization or workspace admin scope (§6.4). Virtual keys may only select among policies their scope permits.
- Precedence with the pool: policy can only narrow the pool's eligible set; it cannot admit an account the pool excludes (ADR-011 rule 5–6).
- Migration: existing single-route configurations become one `global`-scope policy with the `explicit` strategy, version 1.
- Backup/recovery: policies are ordinary database rows and are covered by database backup; snapshots are derived and are rebuilt on start.
- Observability: `snapshot_version` gauge, rebuild duration histogram, staleness seconds, decision counts by strategy and outcome, exclusion counts by reason; events per §9.11. Request bodies are not logged.
- Resource limits: decision records are written asynchronously through a bounded queue (§23.1); a full queue drops to sampled recording with a counter, it never blocks the response.

## Validation plan

- POC: snapshot with 500 policies and a 50-model catalog; a fake pool with 20 accounts; policy mutation under 1,000 req/s load.
- Tests (from §9.13 and §22.8):
  - Determinism: fixed priority, explicit, weighted (seeded), round robin and capability-aware each produce identical selections for identical inputs across 10,000 iterations.
  - Atomicity: a reader thread looping during 10,000 swaps never observes a snapshot whose `source_revision` and policy contents disagree.
  - Invalidation (server mode): after a committed change, every connected process reflects it within `poll_interval + rebuild_time`; a process with `LISTEN` disabled still converges via polling.
  - Staleness refusal: a process prevented from rebuilding past `hard_staleness` returns `routing_snapshot_stale` and does not route.
  - Scope precedence: a `project` policy shadows a `workspace` policy; with `inherit: true` the workspace list appears as fallback tail only.
  - Pool precedence: a policy naming an account the pool excludes results in `unauthorized` exclusion, never a selection.
  - Explain endpoint: output matches the actual decision for the same inputs and snapshot version.
  - Tenant isolation: policies and decisions for tenant A are not visible in tenant B's explain or decision queries.
- Measurements: policy resolution plus candidate filtering p99 under 200 µs for a 20-candidate policy (target to be confirmed against §23.2).
- Acceptance evidence: tests above in CI; explain endpoint demonstrated; a decision record successfully replayed from `snapshot_version` in a staging run before M06 exit.

## Follow-up requirements/tasks

Stable `CRY-REQ-AIROUTER-ROUTE-*` IDs are not yet allocated in `contract.json`; allocate them when the M06 requirements are authored. This record depends on:

- ADR-010 — `CapabilityRequirements` derivation and canonical request.
- ADR-011 — eligible accounts, leases, health and `ErrorClass`.
- ADR-014 — retry-safety boundary that gates step 9.
- ADR-015 — quota signals used by `quota-aware` and reservation in step 7.

Open questions for the owner:
- Default `poll_interval`, `max_staleness` and `hard_staleness` values and whether they are global or per deployment mode.
- Whether `inherit: true` is needed in v1 or can be deferred to keep resolution strictly "first match wins".
