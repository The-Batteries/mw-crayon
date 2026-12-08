# ADR-025 — RADIUS protocol library scope and RFC 9765 security direction

- Status: proposed
- Date: 2026-12-08
- Owners: Crayon architecture owner; ISP domain owner
- Related requirements: EC-M14-0001; GATE-M14; ADR-025
- Related domains: ISP (U09-NETWORK; M14)
- Supersedes: none

## Context
Contract question: which verified architecture and boundaries govern radius protocol library scope and RFC 9765 security direction?

M14 must operate RFC-compliant RADIUS AAA, idempotent accounting, CoA/Disconnect, VSAs, and IPAM. Contract risk for M14 is critical: double-counted accounting packets or logged RADIUS secrets. In `.brain/audit/reference_ledger.json`, `ref-18-toughradius` is verified MIT Go v9.4.0 with standard RADIUS auth/accounting, EAP/802.1X, RadSec, and web management. Its ledger entry explicitly requires enforcing RadSec (TLS) or VPN transport (WireGuard) and tracking RFC 9765 RADIUS/1.1 modernization; legacy Python/GPL-3.0 v2-v8 code and unencrypted UDP over untrusted WAN are rejected.

RFC status from the same ledger: RFC 2865 and RFC 2866 remain active base specs updated by RFC 9765; RFC 5080 addresses duplicate detection/state handling; RFC 6929 extends the attribute space; RFC 8044 formalizes data types; RFC 5176 defines CoA/Disconnect; RFC 8559 covers dynamic authorization proxying. RFC 9765 is Experimental, published April 2025, defines ALPN negotiation for RADIUS/1.1 over TLS/DTLS, removes shared secrets, and removes MD5-based packet authentication/obfuscation.

## Decision drivers
- Functional requirements: standards-aligned packet encoding/decoding, auth/accounting, CoA/Disconnect, attribute datatype registry, RadSec transport.
- Security: eliminate plaintext shared-secret/MD5 exposure on untrusted links, no secret logging, strict peer verification.
- Reliability: duplicate detection and state handling per RFC 5080.
- Performance: bounded packet sizes and concurrent request handling.
- Maintainability: isolate versioned protocol crate/module from application policy.
- Compatibility: interop with existing UDP/RadSec deployments while preparing for RFC 9765.
- Cost/resource limits: no vendoring of ToughRADIUS Go code; adopt verified architecture and security direction only.

## Options considered
### Option A
Rust-native modular design for radius protocol library scope and RFC 9765 security direction. Pros: typed protocol boundary, CRAYON-owned secret handling, deny-by-default transport policy, compatible with Rust stack. Cons: must implement/verify wire-format details. Risks: interoperability defects unless fixture-driven tests are comprehensive.

### Option B
Deferred external runtime dependency for radius protocol library scope and RFC 9765 security direction. Pros: faster parity with a mature RADIUS server. Cons: Go runtime coupling, legacy/GPL-era confusion, less control over CRAYON logging/authorization boundaries. Risks: unencrypted UDP, secret leakage, and supply-chain/license mistakes.

## Decision
This ADR proposes Option A.

- A versioned Rust protocol module owns packet framing, attribute encoding/decoding, and datatype registries aligned to RFC 2865, RFC 2866, RFC 5080, RFC 6929, RFC 8044, RFC 5176, and RFC 8559 where implemented.
- UDP with shared secrets is permitted only on trusted/managed segments; RadSec (TLS) or WireGuard VPN transport is required across untrusted WAN links.
- RFC 9765/RADIUS/1.1 is a tracked forward direction: ALPN negotiation, removal of shared secrets, and removal of MD5-based authentication/obfuscation are design targets, not yet a production default because the RFC is Experimental.
- RADIUS shared secrets, TLS keys, and packet authenticators are secret-class data and must never appear in logs/telemetry/error messages.
- ToughRADIUS v9+ MIT Go implementation is a verified reference for capabilities and RadSec posture only; CRAYON does not vendor it and rejects legacy Python/GPL-3.0 v2-v8 patterns.
- CoA/Disconnect and VSA handling are separate capabilities defined by ADR-026/ADR-027 contracts rather than embedded in the core packet layer.

## Consequences
Positive: security-forward transport policy, auditable protocol boundary, license-safe reuse of verified concepts.
Negative: RFC 9765 support requires later interoperability validation as ecosystem maturity changes.
Neutral: UDP interop remains available under explicit trust conditions.

## Security and operations impact
Threats: MD5/shared-secret attacks on UDP, MITM, secret leakage in logs, malformed-packet parsing abuse, replay. Permissions: RADIUS client/peer configuration is authorization-scoped and change-controlled. Migration: existing shared-secret UDP peers are inventoried and moved to RadSec/WireGuard where required. Backup/recovery: peer configs and trust material are backed up via CORE secret facilities. Observability: log peer ID, packet type, result code, latency, and redacted identifiers; never log secrets or authenticators.

## Validation plan
POC: encode/decode sample auth/accounting/CoA packets, one RadSec session, and one RFC 9765 ALPN feasibility probe. Tests: RFC fixture vectors, malformed packet rejection, attribute datatype handling, duplicate detection hooks, transport policy denial for untrusted UDP, and secret-redaction assertions. Measurements: packet throughput and p95 latency. Evidence: EC-M14-0001 integration/security checks and GATE-M14 review.

## Follow-up requirements/tasks
- ISP-PROTO-01: versioned RADIUS packet/attribute module.
- ISP-TRANSPORT-01: RadSec/WireGuard transport policy and UDP trust segmentation.
- ISP-9765-01: RFC 9765 ALPN/RADIUS-1.1 evaluation gate.
- ISP-SECRET-01: secret redaction and no-authenticator logging test suite.
- ISP-INTEROP-01: packet fixture and interop matrix.
