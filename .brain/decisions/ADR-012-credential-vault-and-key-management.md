# ADR-012 — Credential vault AES-256-GCM encryption and key rotation

- Status: proposed
- Date: 2026-12-08
- Owners: CORE domain owner (unassigned); security reviewer (unassigned)
- Related requirements: no `CRY-REQ-CORE-SECRET-*` IDs are allocated in `.brain/batches/contract.json` yet; see BLUEPRINT §6.6, §9.3 (credential reference), §22.6 and design packs §41.1 and §41.3 (credential lifecycle)
- Related domains: CORE (U01-CORE, M02); AIROUTER (primary consumer, M06); consumers in AGENT, FLOW, ISP, VPN, BIZ, OUTREACH, CLOUD
- Supersedes: none

## Context

BLUEPRINT §22.6 lists the secret classes CRAYON must hold — provider API keys, OAuth access/refresh tokens, database credentials, SSH private keys, host-agent enrollment secrets, RADIUS shared secrets, WireGuard private keys, email OAuth tokens, payment provider credentials and signing keys — and requires, for each: a documented encryption/key-management approach, creation/rotation/revocation, reveal/export policy, backup/recovery, audit, consumer permission, and deletion/retention. It states: "Encrypt at rest using a documented key hierarchy. Do not store encryption keys beside ciphertext without an explicit threat-model rationale. Prefer envelope encryption or OS/host secret facilities when appropriate. Never log secret values."

§6.6 requires issuer, audience, scopes, expiry, rotation, revocation, storage/hash/encryption method and logging redaction for every token or credential. §9.3 stores only a credential *reference ID* on `ProviderConnection`/`ProviderAccount`. §4.2 says workers receive scoped credentials, not all platform secrets.

The contract title for this record names AES-256-GCM. That fixes the data-encryption primitive; what remains undecided is the key hierarchy, where key-encryption keys live, how rotation works without downtime, and how a consumer obtains a secret without it leaking into logs, events or the canonical request path.

Deployment modes (§4.4) span local single-user (no central operator) to self-hosted team and distributed. A design that assumes a cloud KMS would not work in local mode; a design that assumes only an OS keychain would not work for a multi-worker server.

## Decision drivers

- Functional requirements: store, reference, resolve, rotate, revoke and delete every secret class in §22.6.
- Security: no plaintext at rest; no key beside its ciphertext without rationale; no secret in logs, events, API responses or `RoutingDecision`; tenant-scoped access; authenticated encryption with per-record associated data.
- Reliability: rotation without downtime or re-encrypt-all stalls; a lost or rotated KEK must not make all ciphertext permanently unreadable without a recovery path.
- Performance: resolution on the gateway hot path must not do a database read and AEAD open per request unless cached safely.
- Maintainability: one vault API for every universe; no per-domain crypto.
- Compatibility: works in all three §4.4 modes; uses the workspace Rust toolchain (§5.1) and reviewed crates only (§22.7).
- Cost/resource limits: no mandatory external KMS dependency; optional KMS/HSM support must be additive.

## Options considered

### Option A — Single master key, AES-256-GCM on every secret

One 256-bit key from configuration encrypts every secret directly. Rotation means re-encrypting all rows.

Pros / cons / risks.
- Pros: simplest to build and explain.
- Cons: rotation requires a full re-encrypt with downtime or a long migration; a leaked key exposes everything at once; the key must be present in every process that reads any secret.
- Risks: key sits beside ciphertext in the same database backup (configuration is typically backed up with the data), violating §22.6 unless separately justified.

### Option B — Envelope encryption: per-record DEK wrapped by a versioned KEK (recommended)

Each secret version gets a random 256-bit DEK that encrypts the plaintext with AES-256-GCM. The DEK is wrapped (also AES-256-GCM, or AES-KWP) by a key-encryption key (KEK) identified by `kek_id` and `kek_version`. KEK material lives in a `KeyProvider`; ciphertext rows carry only `kek_id`, `kek_version`, `wrapped_dek`, `nonce`, `ciphertext`, `aad_hash`.

Pros / cons / risks.
- Pros: KEK rotation re-wraps DEKs only (small, fast, online); DEK rotation re-encrypts one record; blast radius of a leaked DEK is one record; the KEK never needs to be in the database; the same design works with an OS keychain, a file-based KEK, or a KMS behind the `KeyProvider` trait.
- Cons: two layers to implement and test; wrapped-DEK storage adds bytes per row; requires a `KeyProvider` abstraction with at least two implementations.
- Risks: losing all KEK versions loses all data — recovery is entirely dependent on KEK backup, which must be documented and drilled.

### Option C — Delegate entirely to an external secret manager

Store only references; secrets live in HashiCorp Vault, a cloud secret manager, or the OS keychain.

Pros / cons / risks.
- Pros: strong key custody, audit and rotation from a mature system.
- Cons: hard external dependency in local single-user mode; adds an operational component for self-hosters; network roundtrip per resolution unless cached.
- Risks: inconsistent availability across §4.4 modes; CRAYON cannot guarantee the §22.6 per-secret metadata contract for an external store.

## Decision

Adopt Option B, with Option C available later as a `KeyProvider` backend, subject to owner approval.

1. **Key hierarchy.**
   - `KEK` — 256-bit key-encryption key, identified by `kek_id` (logical key) and `kek_version` (monotonic integer). Held by a `KeyProvider`. Exactly one version is `active` for wrapping; any non-retired version may unwrap.
   - `DEK` — random 256-bit data-encryption key, one per secret *version*, never reused across records or versions.
   - `SecretCiphertext` — the stored record: `secret_id`, `version`, `kek_id`, `kek_version`, `wrapped_dek`, `dek_nonce`, `data_nonce`, `ciphertext`, `aad_fingerprint`, `algorithm = "AES-256-GCM"`, `created_at`, `not_after?`, `state`.
2. **AEAD usage.**
   - AES-256-GCM with 96-bit random nonces generated by the OS CSPRNG; a nonce is never reused under the same key. Because each DEK encrypts exactly one plaintext, the random-nonce bound is not a practical concern.
   - Associated data is `secret_id || version || tenant_scope || purpose` so a ciphertext cannot be moved between records, versions, tenants or purposes without failing authentication. `aad_fingerprint` is a hash of the AAD used, for diagnostics only.
   - Plaintext is held in a zeroize-on-drop buffer; it is never converted to a `String` for logging, formatting or error messages.
3. **`KeyProvider` trait** — `wrap(dek) -> WrappedDek`, `unwrap(wrapped, kek_version) -> Dek`, `active_version() -> kek_version`, `list_versions()`. Required implementations:
   - `OsKeychainKeyProvider` — local single-user mode (§4.4); KEK in the OS secret facility (Windows Credential Manager / DPAPI, macOS Keychain, Linux Secret Service). Where no OS facility exists, a passphrase-derived KEK (Argon2id) is the documented fallback.
   - `FileKeyProvider` — self-hosted team mode; KEK versions in a file outside the database backup path, with file permissions restricted to the server process identity. This is the explicit §22.6 trade-off and is only acceptable when the file and the database are on different backup/protection boundaries; the deployment runbook must state this.
   - `KmsKeyProvider` — optional, later; wrap/unwrap calls to an external KMS/HSM. Not required for M02.
   `KeyProvider` MUST NOT expose raw KEK bytes to application code.
4. **`CredentialHandle` and resolution.** Consumers hold a `CredentialHandle { secret_id, version_hint? }`. Resolution goes through `Vault::resolve(handle, scope) -> SecretLease`, which:
   - checks the caller's tenant/workspace and declared `purpose` against the secret's owner/scope and consumer permission (§22.6);
   - returns a `SecretLease` that dereferences to plaintext only inside a bounded scope and zeroizes on drop;
   - records an audit event of *resolution* (who, what purpose, which secret version), never the value.
   Workers receive handles for exactly the secrets their job needs (§4.2); the worker resolves them locally and never receives a bundle of all platform secrets.
5. **Rotation.**
   - **KEK rotation:** create version N+1, mark active, then a background job re-wraps each DEK from its current version to N+1 in bounded batches. Records remain readable throughout. An old version is `retired` only when no ciphertext references it; it is never deleted while referenced.
   - **Secret rotation:** create secret version v+1, mark it active, keep v for an operator-configured grace period (consumers with `version_hint` or in-flight leases continue to work), then revoke v. A `CredentialHandle` without a version hint always resolves to the active version.
   - **Emergency rotation:** mark a KEK version or secret version `compromised`; it is immediately excluded from new wraps and from resolution, and an incident event is emitted (§22.8 "incident/credential-compromise runbook").
6. **Lifecycle states:** `pending`, `active`, `grace`, `revoked`, `compromised`, `deleted`. `revoked`, `compromised` and `deleted` never resolve. Deletion is a two-phase operation: revoke, then after the retention period destroy the ciphertext and wrapped DEK and record the destruction.
7. **Reveal/export policy:** there is no "reveal secret" API in v1. Operators can create, rotate, revoke, delete and *validate* (via the owning adapter's `validate`), but cannot read back a stored plaintext. Export, if ever added, is a separate decision.
8. **Validation without exposure:** the UI may submit a new secret and see a validation result (§9.12 "credential validation without displaying existing secrets"). The submitted value goes straight to the vault; the API response carries the handle and validation status only.
9. **Out of scope:** user passwords and session tokens (hashed, not encrypted — separate §6.6 decision), the agent tool permission model (ADR-017), and provider account status (ADR-011).

## Consequences

Positive
- §22.6's "documented key hierarchy" and "keys not beside ciphertext" are satisfied by design for `OsKeychain` and `Kms` providers, and by an explicit, documented boundary for `FileKeyProvider`.
- KEK rotation is online and cheap; compromise of one DEK exposes one secret version.
- A single vault API across universes; domains never implement crypto.
- Secret resolution is purpose-scoped and audited, which gives the request inspector and audit log (OBS universe) a non-sensitive trail.

Negative
- More moving parts than a single master key: two AEAD operations per write, one unwrap plus one open per cold read.
- Local-mode users depend on the OS keychain or must manage a passphrase; losing both without backup means unrecoverable provider credentials (re-entry is possible for API keys, not for OAuth tokens already issued).
- `FileKeyProvider` is only as strong as the operator's separation of database and key backups.

Neutral
- Stored rows are larger by roughly one wrapped DEK, two nonces and a GCM tag per version.

## Security and operations impact

- Threats: database exfiltration (ciphertext plus wrapped DEKs are useless without the KEK); KEK file theft (mitigated by process-identity file permissions and separation from DB backups); ciphertext relocation between tenants (defeated by AAD); nonce reuse (prevented by per-version DEK); secret leakage via logs, errors, `Debug` impls or crash dumps (mitigated by zeroizing buffers, redacting `Debug`, and the §22.8 redaction suite); prompt-injected agent asking a tool to read a secret (ADR-017 classifies secret-file reads as sensitive; the vault additionally requires consumer permission).
- Permissions: `vault.write`, `vault.rotate`, `vault.revoke`, `vault.resolve:<purpose>` scopes; resolution requires the consumer's declared purpose to be in the secret's allowed-consumer set. Agents resolve secrets only through adapters on behalf of an authorized execution; no agent tool returns plaintext (§10.7, §22.3).
- Migration: any plaintext or ad-hoc-encrypted credentials found by the M02 audit are migrated by writing them through `Vault::put` and deleting the source; migration is audited and is not complete until the source is destroyed.
- Backup/recovery: database backups contain only ciphertext and wrapped DEKs. KEK material is backed up per `KeyProvider` (OS facility export where supported, secure offline copy of the key file, or KMS-native durability). A restore drill that re-wraps under a fresh KEK is part of the REL `DRILL` capability.
- Observability: counters for wrap/unwrap/resolve by purpose and outcome; gauge of ciphertext rows per `kek_version` (drives retirement); audit events for create, rotate, revoke, compromise, delete and resolve — all without values.
- Resource limits: resolved secrets are cached in-process only inside `SecretLease` scope with a short TTL and are never written to disk or swap-intended structures.

## Validation plan

- POC: `FileKeyProvider` and one OS keychain provider; a vault with 10,000 secret versions; KEK rotation run concurrently with reads.
- Tests:
  - Round-trip and AAD: decryption succeeds with matching AAD; fails when any of `secret_id`, `version`, `tenant_scope`, `purpose` differs.
  - Tamper: flipping a bit in `ciphertext`, `wrapped_dek` or either nonce fails authentication.
  - Rotation: during KEK rotation, concurrent reads of old and new records all succeed; after completion no row references the retired version.
  - Grace: a handle with a version hint resolves during grace and fails after revocation.
  - Compromise: a `compromised` version stops resolving immediately, including for in-flight handles on their next resolve.
  - Redaction: `format!("{:?}")`, `Display`, serde serialisation and error chains for `SecretLease`, `SecretCiphertext` and vault errors contain no plaintext; a log capture test over all vault paths finds no seeded canary value.
  - Zeroize: heap inspection in a test harness confirms the plaintext buffer is zeroed after the lease is dropped (best-effort on the Rust side; documented limitation).
  - Key separation: a static check that `FileKeyProvider`'s configured path is not inside any database or backup directory configured for the same deployment.
  - Tenant isolation: a handle owned by tenant A does not resolve in tenant B's scope.
- Measurements: cold resolve (unwrap + open) p99 under 2 ms; cached resolve p99 under 100 µs (targets to be confirmed against §23.2).
- Acceptance evidence: the tests above in CI, a documented key hierarchy diagram in the §41.1 design pack, and a completed restore-and-rotate drill before M02 exit.

## Follow-up requirements/tasks

Stable `CRY-REQ-CORE-SECRET-*` IDs are not yet allocated in `contract.json`; allocate them when the M02 requirements are authored. This record is consumed by:

- ADR-011 (provider adapter and account pool) — `CredentialHandle` resolution and OAuth refresh material.
- ADR-017 (agent sandbox and permissions) — secret-file read classification and the rule that agents never receive plaintext.
- Later records for ISP (RADIUS shared secrets), VPN (WireGuard keys), CLOUD and OUTREACH credentials, which reuse this vault.

Open questions for the owner:
- Whether DEK wrapping uses AES-256-GCM (simpler, one primitive) or AES-KWP (RFC 5649, no nonce to manage). This record assumes AES-256-GCM for both layers.
- Whether `OsKeychainKeyProvider` is required for M02 or may follow in a later milestone with `FileKeyProvider` as the interim for all modes.
- Retention period default for `grace` and `revoked` states.
