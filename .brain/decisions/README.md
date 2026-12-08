# CRAYON Architecture Decision Records (`ADR-001`–`ADR-035`)

Index of all 35 Architecture Decision Records referenced by `.brain/batches/contract.json` and `.brain/master_task.json`.

| ADR ID | Decision | Milestone | Domains | Impact | Status |
|---|---|---|---|---|---|
| `ADR-001` | [Repository and scaffold baseline plus supported target OS](ADR-001-repo-scaffold-and-target-os.md) | `M00` | `AUDIT, ARCH` | `high` | `proposed` |
| `ADR-002` | [Rust toolchain edition 2024 and Axum/Loco control plane versions](ADR-002-rust-toolchain-and-backend-versions.md) | `M01` | `ARCH, CORE` | `high` | `proposed` |
| `ADR-003` | [Persistence layer, ORM model metadata, and migration strategy](ADR-003-orm-persistence-and-migrations.md) | `M03` | `ORM` | `high` | `proposed` |
| `ADR-004` | [PostgreSQL shared mode vs local embedded database support](ADR-004-postgres-vs-local-embedded-db.md) | `M01` | `ARCH, ORM` | `high` | `proposed` |
| `ADR-005` | [Domain crate and workspace package boundaries](ADR-005-domain-crate-package-boundaries.md) | `M01` | `ARCH, CORE` | `high` | `proposed` |
| `ADR-006` | [Static Rust add-on registration vs future WASM sandbox](ADR-006-addon-static-registration-and-wasm.md) | `M03` | `ORM, ADDON` | `medium` | `proposed` |
| `ADR-007` | [Unified UI stack: React Vite Tailwind shadcn/ui and Rust desktop IDE engine](ADR-007-unified-ui-shadcn-and-desktop-ide.md) | `M04` | `DESKTOP, IDE` | `high` | `proposed` |
| `ADR-008` | [Server, worker, and host-agent process topology](ADR-008-server-worker-host-agent-topology.md) | `M01` | `ARCH, CLOUD` | `high` | `proposed` |
| `ADR-009` | [Durable job queue and bounded resource class pools](ADR-009-durable-job-queue-and-pools.md) | `M01` | `ARCH, FLOW` | `high` | `proposed` |
| `ADR-010` | [AI canonical request schema and protocol compatibility order](ADR-010-ai-canonical-schema-and-protocols.md) | `M05` | `AIGW` | `high` | `proposed` |
| `ADR-011` | [Provider adapter trait and authorized account pooling](ADR-011-provider-adapter-and-account-pool.md) | `M06` | `AIGW, AIROUTER` | `high` | `proposed` |
| `ADR-012` | [Credential vault AES-256-GCM encryption and key rotation](ADR-012-credential-vault-and-key-management.md) | `M02` | `CORE, AIROUTER` | `critical` | `proposed` |
| `ADR-013` | [Routing policy versioning and snapshot cache invalidation](ADR-013-routing-policy-versioning.md) | `M06` | `AIROUTER` | `medium` | `proposed` |
| `ADR-014` | [SSE stream event normalization and pre-stream retry boundary](ADR-014-sse-stream-and-retry-boundary.md) | `M05` | `AIGW` | `high` | `proposed` |
| `ADR-015` | [Quota truth model separating reported, observed, and estimated](ADR-015-quota-truth-and-adaptive-gates.md) | `M06` | `AIROUTER` | `medium` | `proposed` |
| `ADR-016` | [Separated agent harness, organization, and runtime adapters](ADR-016-agent-harness-org-runtime-separation.md) | `M07` | `AGENT, AGENTORG` | `high` | `proposed` |
| `ADR-017` | [Agent workspace sandbox containment and allow-ask-deny permissions](ADR-017-agent-sandbox-and-permissions.md) | `M07` | `AGENT` | `critical` | `proposed` |
| `ADR-018` | [Canonical work item model and execution status separation](ADR-018-work-item-model-and-state-machine.md) | `M09` | `WORK` | `medium` | `proposed` |
| `ADR-019` | [Workflow immutable revisions, durable waits, and SSRF guard](ADR-019-workflow-graph-and-durable-runtime.md) | `M11` | `FLOW` | `high` | `proposed` |
| `ADR-020` | [Markdown vault ownership, frontmatter preservation, and stable doc IDs](ADR-020-markdown-vault-and-doc-identity.md) | `M10` | `KNOW` | `medium` | `proposed` |
| `ADR-021` | [Knowledge FTS retrieval evaluation and optional vector search gate](ADR-021-knowledge-retrieval-and-vector-gate.md) | `M10` | `KNOW` | `low` | `proposed` |
| `ADR-022` | [IDE incremental text buffer, LSP lifecycle, terminal, and Git guards](ADR-022-ide-buffer-lsp-terminal-git.md) | `M12` | `IDE` | `medium` | `proposed` |
| `ADR-023` | [Typed host-agent operation protocol and SSH host-key trust](ADR-023-host-agent-protocol-and-ssh-trust.md) | `M13` | `CLOUD` | `critical` | `proposed` |
| `ADR-024` | [Reverse proxy, domain binding, and TLS adapter contract](ADR-024-reverse-proxy-domain-tls-adapter.md) | `M13` | `CLOUD` | `medium` | `proposed` |
| `ADR-025` | [RADIUS protocol library scope and RFC 9765 security direction](ADR-025-radius-protocol-and-rfc9765.md) | `M14` | `ISP` | `critical` | `proposed` |
| `ADR-026` | [Vendor VSA profile versioning and packet fixture suite](ADR-026-radius-vendor-vsa-profiles.md) | `M14` | `ISP` | `medium` | `proposed` |
| `ADR-027` | [RADIUS accounting deduplication, reconciliation, and HA prerequisites](ADR-027-radius-accounting-and-ha.md) | `M14` | `ISP` | `critical` | `proposed` |
| `ADR-028` | [WireGuard desired-state reconciliation and private key protection](ADR-028-wireguard-desired-state-and-keys.md) | `M15` | `VPN` | `critical` | `proposed` |
| `ADR-029` | [Decimal money, multi-currency, tax jurisdiction, and payment adapters](ADR-029-business-decimal-money-and-payments.md) | `M16` | `BIZ` | `critical` | `proposed` |
| `ADR-030` | [Media render manifest pinning, FFmpeg arg isolation, and asset license gate](ADR-030-media-render-manifest-and-licensing.md) | `M17` | `MEDIA` | `high` | `proposed` |
| `ADR-031` | [Outreach consent, suppression list, AgentReach ambiguity, and rate policy](ADR-031-outreach-consent-suppression-and-agentreach.md) | `M18` | `OUTREACH` | `high` | `proposed` |
| `ADR-032` | [Observability telemetry separation, hash-chained audit, and redaction](ADR-032-observability-audit-chain-redaction.md) | `M19` | `OBS` | `high` | `proposed` |
| `ADR-033` | [Desktop, web, server, CLI, and host-agent packaging and signing](ADR-033-packaging-updater-and-signing.md) | `M21` | `REL` | `medium` | `proposed` |
| `ADR-034` | [Backup, restore drills, and disaster recovery RPO/RTO targets](ADR-034-backup-restore-and-dr-targets.md) | `M21` | `CLOUD, REL` | `high` | `proposed` |
| `ADR-035` | [Local single-user vs self-hosted team synchronization semantics](ADR-035-local-vs-team-sync-expectations.md) | `M21` | `ARCH, REL` | `medium` | `proposed` |
