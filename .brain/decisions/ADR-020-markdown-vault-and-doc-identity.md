# ADR-020 — Markdown vault ownership, frontmatter preservation, and stable doc IDs

- Status: proposed
- Date: 2026-12-08
- Owners: Crayon architecture owner; KNOW domain owner
- Related requirements: EC-M10-0001; GATE-M10; ADR-020
- Related domains: KNOW (U07-KNOWLEDGE; M10)
- Supersedes: none

## Context
Contract question: which verified architecture and boundaries govern markdown vault ownership, frontmatter preservation, and stable doc IDs?

M10 must provide portable Markdown vaults, frontmatter preservation, backlinks, FTS, and AI draft gates. Contract risk for M10 is medium: path traversal via symlinks or secret leakage into agent context. In `.brain/audit/reference_ledger.json`, `ref-14-obsidian` is verified and classified `ux_and_storage_pattern_reference`; its local-first plain-text Markdown storage and explicit plugin manifest metadata are adopted as patterns. Its proprietary closed-source core and unrestricted plugin execution are rejected. `ref-10a-agentreach-remote-coding` is verified for keeping agent binaries/API keys local, reinforcing local ownership boundaries.

## Decision drivers
- Functional requirements: local Markdown files as source of truth, stable identity, backlinks, aliases, frontmatter-preserving edits, AI drafts behind review.
- Security: vault-root confinement, symlink hardening, secret redaction before agent context, no arbitrary plugin execution.
- Reliability: recoverable conflict handling for external edits; deterministic reindex after restarts.
- Performance: incremental indexing keyed by file mtime/hash.
- Maintainability: no proprietary runtime dependency; clear CRAYON-owned file contract.
- Compatibility: user can move/rename files without breaking links; common Markdown editors remain usable.
- Cost/resource limits: no cloud sync or hosted knowledge service in M10.

## Options considered
### Option A
Rust-native modular design for markdown vault ownership, frontmatter preservation, and stable doc IDs. Pros: CRAYON-owned identity and safety rules, byte-aware frontmatter preservation, local-first portability. Cons: must implement parser/index reconciliation. Risks: subtle YAML/frontmatter edge cases and external-editor races.

### Option B
Deferred external runtime dependency for markdown vault ownership, frontmatter preservation, and stable doc IDs. Pros: familiar wiki-style UX and plugin ecosystem. Cons: closed-source core, full-local-privilege plugins, weak control of doc IDs and agent redaction. Risks: data exfiltration through untrusted plugins and identity lock-in.

## Decision
This ADR proposes Option A.

- The vault root is configured explicitly; all reads/writes resolve within it and reject symlinks or paths that escape it.
- Markdown files remain the source of truth. CRAYON may create, rename, and update files but must not rewrite unrelated bytes or normalize frontmatter unless the user requests that change.
- Every document carries a stable doc ID in frontmatter; links may use doc ID, alias, or relative path, and the index resolves ID first.
- A derived index stores backlinks, aliases, headings, mtime/hash, and redaction markers; the index is rebuildable and never authoritative over file content.
- External edits are detected by hash/mtime; dirty-buffer conflicts are surfaced rather than silently overwritten.
- AI draft output is written only into a draft area and must be reviewed before entering the vault.
- No proprietary wiki core or unrestricted plugin runtime is embedded.

## Consequences
Positive: portable user-owned data, durable links across renames, safer agent context, clear recovery path from external edits.
Negative: CRAYON owns more parser/index code; compatibility matrix for frontmatter styles needs tests.
Neutral: alternate UIs can operate on the same files if they respect doc IDs and redaction rules.

## Security and operations impact
Threats: path traversal, symlink escape, credential/secret ingestion into prompts, stale index poisoning after external edits. Permissions: vault access is scoped to the workspace; agent context requires redaction policy and explicit user grant. Migration: legacy notes receive generated doc IDs and retain original path aliases. Backup/recovery: back up raw Markdown plus derived index; index can be rebuilt from files. Observability: log rejected paths, symlink denials, conflict events, and redaction counts; log no note contents by default.

## Validation plan
POC: vault with frontmatter-heavy notes, aliases, backlinks, one external edit, and one agent-draft workflow. Tests: path/symlink escape denial, byte-preserving edits, ID-first link resolution after rename, duplicate/missing ID handling, conflict detection, FTS/backlink rebuild, secret-redaction assertions. Measurements: full vs incremental index time. Evidence: EC-M10-0001 integration/security checks and GATE-M10 review.

## Follow-up requirements/tasks
- KNOW-VAULT-01: vault-root and symlink-safe file gateway.
- KNOW-FM-01: frontmatter-preserving update contract.
- KNOW-ID-01: stable doc ID, alias, and backlink index.
- KNOW-DRAFT-01: AI draft staging and review gate.
- KNOW-REDACT-01: secret detection before agent context.
