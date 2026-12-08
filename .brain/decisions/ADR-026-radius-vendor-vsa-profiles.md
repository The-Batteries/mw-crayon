# ADR-026 — Vendor VSA profile versioning and packet fixture suite

- Status: proposed
- Date: 2026-12-08
- Owners: Crayon architecture owner; ISP domain owner
- Related requirements: EC-M14-0001; GATE-M14; ADR-026
- Related domains: ISP (U09-NETWORK; M14)
- Supersedes: none

## Context
Contract question: which verified architecture and boundaries govern vendor vsa profile versioning and packet fixture suite?

M14 must support vendor-specific attributes (VSAs) while keeping the core RADIUS protocol layer stable. In `.brain/audit/reference_ledger.json`, RFC 2865/2866 base specs are updated by later RFCs including RFC 9765, RFC 8044 formalizes data types, and RFC 6929 extends attribute space and long attributes. `ref-18-toughradius` is verified for EAP/802.1X and standard auth/accounting capability, but no verified CRAYON VSA catalog is present in the ledger. Therefore VSA support must be profile-driven and fixture-tested rather than hard-coded per vendor.

## Decision drivers
- Functional requirements: named vendor profiles, versioned VSA dictionaries, selective enablement per peer/realm.
- Security: reject malformed/unknown VSAs safely; no secret values in decoded output logs.
- Reliability: deterministic decoding across versions; fixture-based regression suite.
- Performance: compiled profile lookup and bounded attribute parsing.
- Maintainability: profiles are data/config artifacts with version and provenance, not code forks.
- Compatibility: coexist with RFC 8044 datatype registries and RFC 6929 extended attributes.
- Cost/resource limits: no vendor lock-in or unverified proprietary code.

## Decision
This ADR proposes Option A.

- Vendor VSA profiles are versioned declarative dictionaries with vendor ID, attribute definitions, value types, enum maps, provenance, and effective date.
- Profiles are compiled into the ISP module at startup or update time; unknown vendor IDs/attributes are handled by policy (drop, pass-through for approved contexts, or reject) and never silently coerced.
- Core packet parsing depends only on the versioned protocol contract from ADR-025; vendor semantics live in profiles.
- A packet fixture suite stores canonical hex/JSON encodings for auth, accounting, CoA/Disconnect, malformed VSAs, and long/extended attributes per RFC 6929.
- Profile changes require review plus fixture regeneration/approval; profiles never contain RADIUS secrets or subscriber credentials.
- ToughRADIUS v9+ MIT Go is a capability reference only; legacy Python/GPL-3.0 patterns and unverified vendor dictionaries are excluded.

## Consequences
Positive: controlled vendor interoperability, reproducible decoding, no core-code churn for new vendors, better regression safety.
Negative: profile governance and fixture maintenance are required.
Neutral: future vendors can be onboarded without changing the core parser.

## Security and operations impact
Threats: malicious VSA payload parsing, profile poisoning, secret leakage through decoded attributes, downgrade to unsound legacy dictionaries. Permissions: only authorized ISP admins may publish/enable profiles. Migration: existing inline VSA mappings are exported into versioned profiles. Backup/recovery: profiles and fixtures are version-controlled with release artifacts. Observability: log profile ID/version, vendor ID, decode result, and drop/pass/reject reason; redact attribute values classified as sensitive.

## Validation plan
POC: two vendor profiles, one overlapping attribute name collision, one unknown VSA policy case, and one long attribute case. Tests: fixture decode/encode round trips, malformed VSA rejection, version selection, enum/type validation, redaction assertions, and profile rollback. Measurements: profile compile time and decode overhead. Evidence: EC-M14-0001 integration/security checks and GATE-M14 review.

## Follow-up requirements/tasks
- ISP-VSA-01: versioned VSA profile schema and registry.
- ISP-FIXTURE-01: canonical packet fixture suite and regeneration policy.
- ISP-VSA-POLICY-01: unknown/drop/pass/reject handling policy.
- ISP-VSA-REDACT-01: sensitive attribute classification and redaction.
- ISP-VSA-ROLLBACK-01: profile publication and rollback workflow.
