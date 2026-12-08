# ADR-021 — Knowledge FTS retrieval evaluation and optional vector search gate

- Status: proposed
- Date: 2026-12-08
- Owners: Crayon architecture owner; KNOW domain owner
- Related requirements: EC-M10-0001; GATE-M10; ADR-021
- Related domains: KNOW (U07-KNOWLEDGE; M10)
- Supersedes: none

## Context
Contract question: which verified architecture and boundaries govern knowledge FTS retrieval evaluation and optional vector search gate?

M10 requires retrievable knowledge with FTS and context assembly while avoiding secret leakage into agent context. `.brain/audit/reference_ledger.json` verifies `ref-14-obsidian` as a local-first Markdown storage pattern; it does not provide a verified vector-store or hosted embedding reference for CRAYON. Therefore semantic/vector search must be gated rather than assumed. ADR-020 owns vault identity and redaction; this ADR owns retrieval ranking only.

## Decision drivers
- Functional requirements: full-text search, filtered retrieval by workspace/doc metadata, snippet context assembly.
- Security: no unredacted content sent to external embedding providers; no cross-workspace leakage.
- Reliability: index rebuildable from Markdown source of truth.
- Performance: low-latency local queries for small-to-medium vaults.
- Maintainability: retrieval interface stable enough to add backends behind a feature gate.
- Compatibility: works with stable doc IDs and aliases from ADR-020.
- Cost/resource limits: avoid embedding generation/storage cost until measured benefit exceeds FTS baseline.

## Options considered
### Option A
Rust-native modular design for knowledge FTS retrieval evaluation and optional vector search gate. Pros: local-first, auditable, cheap, compatible with ADR-020 redaction. Cons: weaker fuzzy/semantic recall than embeddings. Risks: ranking quality may be insufficient for large heterogeneous vaults.

### Option B
Deferred external runtime dependency for knowledge FTS retrieval evaluation and optional vector search gate. Pros: potentially better semantic recall. Cons: no verified ledger reference, added privacy/license/cost risk, possible cloud exfiltration. Risks: prompt/secret leakage and operational dependency before evidence exists.

## Decision
This ADR proposes Option A.

- Default retrieval is local full-text search over a derived index; exact-token and phrase queries are evaluated first.
- The retrieval interface returns doc ID, path, score, and redacted snippets; it never returns raw secret-bearing content by default.
- Vector/embedding search is optional and behind a build/runtime gate. It may be enabled only after a recorded evaluation shows measurable retrieval-quality gain over FTS, with local or explicitly authorized self-hosted embedding only.
- No external embedding API receives vault content under the default configuration.
- All index backends are rebuildable from raw Markdown; index metadata must carry vault hash/mtime and redaction version.
- Cross-workspace retrieval is denied unless both workspace scope and user authorization match.

## Consequences
Positive: low-cost baseline, strong privacy posture, clear evidence gate before new dependencies, deterministic rebuilds.
Negative: semantic queries may underperform until the gate is satisfied.
Neutral: FTS and future vector backends share one retrieval contract.

## Security and operations impact
Threats: secret leakage via snippets or embeddings, cross-tenant recall, stale index exposing deleted content. Permissions: retrieval is workspace-scoped and uses existing KNOW/CORE authorization. Migration: existing vaults are indexed on first open. Backup/recovery: raw Markdown is authoritative; derived FTS/vector indexes are disposable. Observability: log query latency, index version, result counts, and gate decisions; do not log raw query or snippet content by default.

## Validation plan
POC: representative vault corpus with keyword, phrase, alias, and typo-style queries. Tests: FTS correctness, workspace isolation, redaction enforcement, index rebuild equality, deleted-doc exclusion, and feature-gate off/on behavior. Measurements: recall@k, p50/p95 latency, index size, and embedding cost only if gate is enabled. Evidence: EC-M10-0001 integration/security checks and GATE-M10 review.

## Follow-up requirements/tasks
- KNOW-RETRIEVE-01: backend-neutral retrieval interface.
- KNOW-FTS-01: local FTS index and ranking baseline.
- KNOW-VECTOR-GATE-01: measurable evaluation gate for optional embeddings.
- KNOW-SNIPPET-01: redacted snippet assembly.
- KNOW-SCOPE-01: workspace/authorization filtering.
