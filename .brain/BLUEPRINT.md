# CRAYON — COLORING UNIVERSE
## Comprehensive Technical Blueprint, Product Requirements, Architecture Contracts, Milestone Checklists & Master Task Generation Standard

**Document ID:** `CRY-BP-001`  
**Blueprint version:** `2.1.0`  
**Status:** Approved execution baseline; Rust workspace & shadcn/ui web frontend implementation active  
**Prepared for:** CRAYON — COLORING UNIVERSE  
**Primary backend:** Rust (edition 2024, rustc 1.100.1) + Axum 0.8 modular monolith control plane (Loco.rs-compatible modularity)  
**Desktop direction:** React + TypeScript + Vite + Tailwind CSS + shadcn/ui unified frontend (`apps/web/`, bun) paired with Rust desktop host & IDE core engine (`apps/desktop/`)  
**Architecture:** Modular monolith first, explicit worker/host execution boundaries  
**Primary database direction:** PostgreSQL for shared/team/production mode; local mode must be evaluated against the existing scaffold and migration requirements  
**Planning output:** a later, repository-aware `master_task.json`; this document is not that task file  
**Reference research cutoff:** 2026-12-08; every reference must be re-verified against the exact commit/tag used during the actual repository audit

---

# DOCUMENT CONTROL

## Purpose

This document is the authoritative product and technical planning specification for CRAYON. It exists to reduce ambiguity before AI agents generate implementation plans or change source code.

CRAYON is intentionally broad. Therefore, the blueprint must distinguish:

1. **Product vision:** what CRAYON may ultimately become.
2. **Requirements:** observable capabilities CRAYON must provide.
3. **Architecture:** how responsibilities and boundaries are organized.
4. **Implementation decisions:** selected technologies and patterns, subject to repository audit.
5. **Milestones:** the order and gates for delivering capabilities.
6. **Tasks:** small work items derived later from verified gaps.

The AI planner must never treat a product idea, source reference, proposed data model, or illustrative path as proof that code already exists or that an implementation decision has been approved.

## Normative language

The terms **MUST**, **MUST NOT**, **SHOULD**, **SHOULD NOT**, and **MAY** are used as follows:

- **MUST / MUST NOT:** mandatory product or safety requirement.
- **SHOULD / SHOULD NOT:** recommended default; deviation requires an Architecture Decision Record (ADR).
- **MAY:** optional capability, generally later milestone or feature-flagged.
- **PROPOSED:** candidate design that must be validated against the existing repository and a proof of concept.
- **REFERENCE-ONLY:** behavior observed in a reference product, not automatically a CRAYON requirement.
- **UNVERIFIED:** requires source or runtime verification.

## Evidence labels

Every finding produced during research or repository audit MUST use one of these labels:

- `verified-source`: confirmed in source code at a recorded commit.
- `verified-docs`: confirmed in official documentation.
- `verified-runtime`: tested by running the code or a representative proof of concept.
- `inferred`: reasonable inference, not directly verified.
- `proposed`: CRAYON design proposal.
- `unknown`: no reliable evidence yet.
- `not-applicable`: deliberately excluded with rationale.

## Document change rules

- Preserve this file as the current blueprint baseline.
- Record material changes in `docs/architecture/decisions/` or an equivalent ADR location.
- Do not silently change domain ownership, source-of-truth rules, security boundaries, task identifiers, or milestone dependencies.
- When code forces a deviation, update the blueprint/ADR and then regenerate only the affected task plan.
- Do not regenerate all task IDs for minor edits.

---

# TABLE OF CONTENTS

- [Document control](#document-control)
- [0. Executive product definition](#0-executive-product-definition)
- [1. Product scope, non-goals and user roles](#1-product-scope-non-goals-and-user-roles)
- [2. Reference landscape and research requirements](#2-reference-landscape-and-research-requirements)
- [3. Requirement ID system and specification template](#3-requirement-id-system-and-specification-template)
- [4. System context, runtime topology and deployment modes](#4-system-context-runtime-topology-and-deployment-modes)
- [5. Technology baseline and validation rules](#5-technology-baseline-and-validation-rules)
- [6. Core kernel, identity, organizations and security](#6-crayon-core-identity-organizations-and-security-kernel)
- [7. ORM and add-on system](#7-orm-and-add-on-system-odoo-inspired-rust-architecture)
- [8. Shared data, event, API and execution contracts](#8-shared-data-event-api-and-execution-contracts)
- [9. AI Universe](#9-ai-universe-gateway-providers-router-and-quota-intelligence)
- [10. Agent Universe](#10-agent-universe-opencode-inspired-harness-and-paperclip-inspired-organization)
- [11. Automation Universe](#11-automation-universe-native-visual-workflow-engine)
- [12. Work Universe](#12-work-universe-project-task-roadmap-and-delivery)
- [13. Knowledge Universe](#13-knowledge-universe-obsidian-inspired-markdown-and-context-engine)
- [14. Developer Universe](#14-developer-universe-crayon-studio-rust-desktop-ide)
- [15. Cloud Universe](#15-cloud-universe-crayon-deploy-coolify-inspired-paas)
- [16. Network Universe — ISP/RADIUS](#16-network-universe-isp-aaa-radius-subscriber-and-ipam)
- [17. Network Universe — WireGuard](#17-network-universe-wireguard-vpn-management)
- [18. Business Universe](#18-business-universe-crm-sales-product-commerce-and-finance)
- [19. Growth Universe — Media](#19-growth-universe-media-factory-content-and-publishing)
- [20. Growth Universe — Outreach](#20-growth-universe-outreach-agentreach-and-revenue-intelligence)
- [21. Observability Universe](#21-observability-universe-logs-metrics-traces-audit-and-cost)
- [22. Security, privacy and trust](#22-cross-cutting-security-privacy-and-trust-model)
- [23. Performance and scale](#23-performance-scale-and-resource-budgets)
- [24. Test engineering](#24-test-engineering-and-quality-gates)
- [25. Operations and release](#25-operations-configuration-packaging-and-release)
- [26. UI/UX contracts](#26-uiux-and-product-interaction-contracts)
- [27. Detailed milestone checklists](#27-milestone-roadmap-detailed-checklists-and-exit-gates)
- [28. Milestone dependency graph](#28-milestone-dependency-graph-and-parallelism-rules)
- [29. Definition of Ready/Done/Verified](#29-definition-of-ready-done-and-verified)
- [30. Master Task JSON generation contract](#30-master-task-json-complete-generation-contract)
- [31. Master Task JSON top-level model](#31-master-task-json-top-level-model)
- [32. Domain API surface matrix](#32-domain-api-surface-and-operation-contract-matrix)
- [33. State machine inventory](#33-state-machine-inventory-and-transition-design-requirements)
- [34. Data model and tenancy](#34-data-model-and-tenancy-checklist)
- [35. Architecture decisions](#35-additional-architecture-decisions-required-before-large-scale-task-generation)
- [36. Master Task JSON validation](#36-master-task-json-validation-rules)
- [37. Future task-generation prompt](#37-future-prompt-generate-master_taskjson-from-this-blueprint)
- [38. Blueprint acceptance checklist](#38-blueprint-acceptance-checklist)
- [39. Primary technical references](#39-primary-technical-references)
- [40. Final architectural principle](#40-final-architectural-principle)
- [41. Domain design packs](#41-domain-design-packs-required-before-implementation-task-generation)
- [42. Required diagrams and specifications](#42-required-diagram-and-specification-inventory)
- [43. Feature inventory completeness gate](#43-feature-inventory-completeness-gate)
- [44. Change impact and blueprint maintenance](#44-change-impact-and-blueprint-maintenance)
- [45. Contract skeletons](#45-contract-skeletons-illustrative-shapes-for-ai-planners)
- [46. Architecture decision record template](#46-architecture-decision-record-template)
- [47. Technical specification review checklist](#47-technical-specification-review-checklist)
- [48. Final rule for AI implementation planners](#48-final-rule-for-ai-implementation-planners)

**Supporting schema:** [`CRAYON_MASTER_TASK_SCHEMA_v1.json`](./CRAYON_MASTER_TASK_SCHEMA_v1.json).

---

# 0. EXECUTIVE PRODUCT DEFINITION

CRAYON — COLORING UNIVERSE is an all-in-one AI-native operating environment for people and teams who build software, manage AI agents, automate work, maintain knowledge, operate cloud infrastructure, run ISP/network services, and develop business/revenue workflows.

It is **one native product with a shared kernel and modular domains**. It is not a dashboard that merely embeds independent third-party products. The reference products inform architecture, capabilities, workflows, user experience, and operational lessons. Their applications are not mandatory runtime dependencies.

CRAYON MUST provide one coherent environment in which a human can:

- capture ideas, research and preserve long-lived knowledge;
- turn knowledge into goals, projects, milestones and executable tasks;
- create, configure and govern AI models, providers, accounts and routing policies;
- operate coding agents, general-purpose agents, subagents and agent teams;
- inspect, edit, build, test, debug and deliver code in a desktop IDE;
- build and execute visual workflows with triggers, schedules, webhooks and durable runs;
- deploy applications to authorized servers and manage Docker resources;
- manage subscriber, RADIUS AAA, NAS/BNG integration, IP allocation and network operations;
- manage WireGuard VPN servers, interfaces and peers through secure host operations;
- manage contacts, leads, products, offers, orders, subscriptions, invoices and payments through compliant provider integrations;
- research markets, generate media, publish permitted content, conduct compliant outreach and measure revenue outcomes;
- inspect cross-domain execution, cost, resource usage, audit events and system health.

## 0.1 Product promise

CRAYON is not a claim that every capability will be production-ready in the first release. The product promise is that all capabilities share a coherent architecture, data ownership model, identity/permission model, add-on contract, event/correlation model, and user experience.

## 0.2 Product principles

1. **One product, native capabilities.** Required capabilities are built into CRAYON modules rather than delegated to mandatory external application installs.
2. **One source of truth per domain.** Every important record has a clearly identified owner.
3. **One shared kernel.** Identity, permissions, organization, audit, events, configuration and add-ons are consistent across domains.
4. **Typed Rust core.** Core invariants use Rust types and compile-time constraints where practical.
5. **Explicit runtime boundaries.** Long-running, privileged or untrusted work runs in a bounded worker, subprocess, container, or restricted host agent.
6. **Explainable automation.** Users can inspect why an agent, workflow, router or deployment took an action.
7. **Human control.** Dangerous, external, destructive or cost-sensitive actions use explicit policies and approval gates.
8. **Portable data.** Knowledge uses Markdown-compatible files where practical; source code uses Git; business data uses documented exports.
9. **Incremental delivery.** A capability is not complete because files exist. It is complete only when behavior, tests, security and acceptance gates pass.
10. **No speculative complexity.** Add Redis, vector search, message brokers, microservices, dynamic plugin loading or adaptive algorithms only when an explicit requirement justifies them.

---

# 1. PRODUCT SCOPE, NON-GOALS AND USER ROLES

## 1.1 Product domains — COLORING UNIVERSE

The following 12 top-level universes group the native product domains.

| Universe | Included domains | Primary outcome |
|---|---|---|
| 01 Core Universe | Core, identity, organization, ORM, add-ons, permissions, events, audit | Consistent platform foundation |
| 02 AI Universe | Gateway, protocols, providers, models, accounts, routing, quota, governance | Reliable and governed AI access |
| 03 Agent Universe | Coding harness, agent organization, tools, skills, MCP, remote execution | Human-governed AI workforce |
| 04 Developer Universe | Desktop workspace, IDE, editor, terminal, Git, LSP, DAP, tests | Integrated software development |
| 05 Automation Universe | Workflow graph, triggers, scheduler, webhooks, durable execution | Visual and programmable automation |
| 06 Work Universe | Goals, projects, roadmap, milestones, tasks, dependencies, approvals | Human/agent work management |
| 07 Knowledge Universe | Markdown, notes, research, ADRs, links, graph, search, context | Durable and retrievable knowledge |
| 08 Cloud Universe | Servers, host operations, Docker, builds, deploy, domains, TLS, backup | Application and infrastructure operations |
| 09 Network Universe | ISP AAA, RADIUS, NAS, subscriber, IPAM, VPN, WireGuard | Network and subscriber management |
| 10 Business Universe | CRM, sales, catalog, pricing, orders, subscriptions, invoicing, finance | Business operations |
| 11 Growth Universe | Market research, media production, outreach, campaigns, publishing, attribution | Demand generation and content operations |
| 12 Observability Universe | Logs, metrics, traces, audit, cost, health, execution timelines | Operational intelligence |

## 1.2 User/persona roles

CRAYON SHOULD support configurable roles rather than hardcoding screen-specific roles into the database.

- **Owner:** controls organization, billing/configuration and critical access.
- **Administrator:** manages users, permissions, integrations and platform settings.
- **Developer:** works in IDE, repositories, tasks, agents, CI and deployments.
- **Project manager:** manages goals, projects, dependencies, milestones and review.
- **Agent operator:** configures agents, tools, budgets, schedules and execution policies.
- **AI agent:** non-human actor with explicit identity, allowed scope, assigned tasks and budget.
- **Cloud operator:** manages authorized hosts, apps, deployments, domains and backups.
- **Network operator:** manages NAS, subscribers, AAA, IP pools and VPN operations.
- **Business operator:** manages CRM, offers, orders, campaigns and revenue records.
- **Knowledge editor:** maintains notes, research and architecture documents.
- **Auditor/read-only user:** inspects permitted records and audit evidence without performing mutations.

## 1.3 Non-goals for the initial release

The full product vision is broad, but these are NOT assumed P0/P1 requirements:

- building a general-purpose hypervisor or replacing Proxmox;
- implementing a full container runtime instead of using Docker/OCI-compatible infrastructure;
- implementing a full BNG/PPPoE access concentrator in the first ISP release;
- inventing a cryptographic VPN protocol instead of using WireGuard;
- implementing compilers or language servers;
- cloning all Odoo modules or the complete Odoo business suite;
- reproducing every n8n integration node before the execution engine is proven;
- implementing arbitrary untrusted native Rust dynamic libraries;
- implementing adaptive AI routing before reliable telemetry exists;
- guaranteeing business revenue, content reach or sales conversion;
- replacing Git as the source-control system;
- making a third-party cloud API mandatory for local-first knowledge and editing.

---

# 2. REFERENCE LANDSCAPE AND RESEARCH REQUIREMENTS

All references MUST be investigated as research material. Source code must not be copied without license, provenance, dependency and attribution review.

| Reference | Primary CRAYON learning area | Required investigation |
|---|---|---|
| Bifrost | AI gateway architecture | Core request path, provider abstraction, protocols, streaming, middleware, plugins, governance, observability |
| OmniRoute | Routing and account intelligence | Model aliases, account selection, quota preflight, fallback, routing groups, provider compatibility |
| Magpie | Account/provider pooling | Authorized accounts, pooling, model groups, plugins, middleware and agent integrations |
| FreeLLMAPI | Quota and adaptive selection | Quota ledger, RPM/RPD/TPM/TPD, cooldown, capacity/latency/reliability scoring |
| 9router | Coding-agent compatibility | OAuth lifecycle, CLI protocols, model mapping, SSE, account fallback, tool compatibility |
| OpenCode | Coding agent harness | Session/turn/message, tools, permissions, skills, subagents, plugins, context, checkpoints |
| Paperclip | Agent organization/control | Company/teams, goals, org chart, heartbeat, assignments, budgets, approvals, adapters and work locks |
| AgentReach remote candidate | Remote coding execution | SSH workspace, remote shell/file operations, host trust and session lifecycle |
| AgentReach outreach candidate | Sales communication | Connected inbox, sequences, follow-ups, threading, reply tracking, compliance and suppression |
| n8n | Visual workflow engine | Workflow graph, node schema, triggers, scheduler, durable execution, wait/resume, retry and history |
| Plane | Work management | Projects, work items, cycles, modules, milestones, backlog, roadmap and dependencies |
| GitHub Projects | Engineering delivery | Issues, PRs, project fields, repository linkage, delivery status and automation |
| Obsidian | Knowledge workspace | Markdown, vault, metadata, links, backlinks, graph, templates and portability |
| Odoo | ORM/add-on architecture | Model/field registry, inheritance, relationships, record operations, manifests and lifecycle |
| Zed | IDE architecture | Text buffers, rendering, Tree-sitter, LSP, DAP, terminal, Git, command palette, performance |
| Coolify | PaaS/control plane | Servers, SSH, Docker, build/deploy, traffic path, domains, proxy, TLS, backup and rollback |
| ToughRADIUS | ISP AAA | RADIUS packet flow, authentication, accounting, CoA, NAS, VSA, RadSec and session tracking |
| WireGuard | VPN operations | Interface/peer lifecycle, keys, AllowedIPs, routing, kernel/userspace integration and firewall |
| MoneyPrinterTurbo | Media factory | Topic/script, assets, voice, subtitles, rendering, batch processing and publishing |

## 2.1 Reference audit evidence

For every reference record:

- canonical repository URL;
- upstream organization and repository name;
- fork parent and relevant fork relationships;
- branch/tag/commit SHA inspected;
- inspection date;
- release/latest tag observed;
- source license and file-level licensing caveats;
- runtime languages and important dependencies;
- architecture map;
- major modules and interfaces;
- data models and state machines;
- tests and fixtures inspected;
- documented features versus verified source behavior;
- security concerns and unsuitable patterns;
- concepts to adopt, simplify, reject or defer.

Never state that a feature is implemented merely because a README advertises it. Never treat forks as independent architectural proofs without accounting for lineage.

## 2.2 Ambiguous references

AgentReach has been discussed as both remote coding-agent execution and programmable outreach. Audit the exact repository intended by the project owner. Keep the capabilities separate even if the same name is used. If the intended upstream cannot be established, record `reference_status: unresolved`; do not invent its architecture.

## 2.3 Reference-to-product mapping

For each feature, classify it as one of:

- `native_build`: implement as a CRAYON-owned subsystem;
- `protocol_or_library`: use an established protocol or library behind a CRAYON adapter;
- `os_facility`: orchestrate the OS/kernel/runtime rather than reimplement it;
- `optional_external_provider`: connect to an external service when the user configures it;
- `deferred`: record but do not build in the current horizon;
- `rejected`: do not adopt, with rationale.

---

# 3. REQUIREMENT ID SYSTEM AND SPECIFICATION TEMPLATE

## 3.1 Stable requirement identifiers

Every independently testable product requirement MUST have a stable ID.

Format:

`CRY-REQ-<DOMAIN>-<CAPABILITY>-<NNNN>`

Examples:

- `CRY-REQ-AIGW-STREAM-0001`
- `CRY-REQ-AGENT-TOOLPERM-0001`
- `CRY-REQ-FLOW-DURABLE-0001`
- `CRY-REQ-KNOW-MARKDOWN-0001`
- `CRY-REQ-CLOUD-ROLLBACK-0001`
- `CRY-REQ-ISP-RADIUS-AUTH-0001`

Requirement IDs are permanent references. Do not reuse an ID after deletion. Mark obsolete requirements as deprecated and record their replacement ID.

## 3.2 Requirement record fields

Every requirement MUST have:

- ID;
- title;
- universe and domain;
- capability/subcapability;
- normative level (`MUST`, `SHOULD`, `MAY`);
- lifecycle (`proposed`, `approved`, `implemented`, `verified`, `deprecated`);
- description and user outcome;
- rationale;
- scope/in-scope;
- out-of-scope;
- preconditions;
- postconditions;
- data ownership;
- business rules;
- security classification;
- permission needed;
- API/event implications;
- failure behavior;
- observability requirements;
- test requirements;
- acceptance criteria;
- dependencies;
- reference evidence;
- related ADRs;
- milestone target.

## 3.3 Evidence/decision separation

A requirement can be approved even when its exact implementation is not decided. Keep these separate:

- product requirement;
- architecture decision;
- implementation task;
- test evidence.

Do not let a coding agent silently convert a proposed architecture into an approved requirement.

## 3.4 Per-feature technical specification template

Every domain feature must be described with the following sections:

1. Purpose and user outcome.
2. Actors and personas.
3. Scope and explicit non-goals.
4. Functional requirements with stable IDs.
5. Business rules and invariants.
6. Data entities, fields, relations, indexes and constraints.
7. State machine and allowed transitions.
8. API routes, request/response schemas and error codes.
9. Events published and consumed.
10. Permissions, ownership and scope checks.
11. Security threats and mitigations.
12. Failure modes, retry rules and recovery.
13. Concurrency and idempotency rules.
14. UI screens, actions, empty/loading/error states.
15. Logs, metrics, traces and audit events.
16. Unit, integration, contract, E2E, security and performance tests.
17. Migration and compatibility requirements.
18. Configuration and operational runbook.
19. Acceptance criteria and evidence required for completion.
20. Deferred behavior and unresolved questions.

A module is not considered technically specified if it contains only a name and a list of screens.

---

# 4. SYSTEM CONTEXT, RUNTIME TOPOLOGY AND DEPLOYMENT MODES

## 4.1 Logical applications in one monorepo

Proposed process boundaries:

```text
apps/
  server/       # Loco API, control plane, administration
  desktop/      # Rust desktop application and native workspaces
  cli/          # crayon setup, diagnostics, migrations and operations
  worker/       # bounded async/background/agent/workflow/media jobs
  host-agent/   # restricted host/cloud/network operations

crates/
  core/         # config, errors, identity context, event envelope
  persistence/  # database adapters and repositories
  orm/          # typed model conventions and metadata registry
  addon/        # manifest, dependency graph, lifecycle
  protocol/     # API schemas and protocol adapters
  sdk/          # extension and integration contracts
  domain-*/     # bounded contexts and application services
```

This is a target map, not permission to create empty crates immediately. The repository audit decides exact paths and package boundaries.

## 4.2 Runtime responsibilities

### Desktop process

- renders the desktop shell and workspaces;
- owns UI state and local window/session behavior;
- opens user-selected repositories and knowledge folders;
- requests privileged operations through approved service contracts;
- must not store server-wide provider secrets in UI state;
- must not bypass backend authorization.

### Server/control plane

- owns accounts, identities, roles, organizations and workspace permissions;
- exposes public and internal APIs;
- owns domain configuration and business records;
- schedules and coordinates executions;
- stores durable state and audit records;
- must not execute arbitrary user shell commands in the HTTP request process.

### Worker process

- executes agent turns, workflows, builds, media renders, indexing and scheduled jobs;
- uses bounded concurrency and per-job resource limits;
- reports progress and heartbeats;
- persists checkpoints where the job can resume;
- supports cancellation, timeout and recovery;
- must receive scoped credentials/permissions rather than all platform secrets.

### Host agent / remote executor

- performs explicitly authorized host operations;
- authenticates the control plane using a unique machine identity;
- exposes narrow typed capabilities, not an unrestricted shell API;
- validates operation payloads independently;
- enforces local allowlists and resource limits;
- emits audit results;
- supports credential rotation and revocation;
- MUST NOT trust a desktop client directly for privileged commands.

## 4.3 Control path versus workload/data path

For cloud deployments, distinguish:

- **control path:** create deployment, schedule operation, connect to host, apply runtime configuration;
- **build path:** obtain source/artifacts, build image, scan image, publish or load image;
- **application traffic path:** users reach the deployed service through DNS/reverse proxy/network, not by proxying all application traffic through the CRAYON dashboard;
- **telemetry path:** host and workload send bounded logs/metrics/status to CRAYON.

This distinction follows the useful Coolify control-plane/workload pattern. CRAYON must independently specify its host-agent/SSH implementation and failure model.

## 4.4 Supported deployment modes

### Local single-user mode

- one desktop user;
- local server or local runtime process;
- local project/repository workspaces;
- explicitly selected knowledge vaults;
- local database backend only if the selected Loco persistence stack supports the required semantics;
- local worker with process isolation;
- no public network exposure by default.

### Self-hosted team mode

- central CRAYON server;
- PostgreSQL;
- multiple desktop clients;
- worker(s) with bounded concurrency;
- designated remote host agents;
- centralized identity/permissions/audit;
- server backups and restore procedure.

### Distributed/scale mode

- data plane and control plane may be deployed separately only after interfaces are stable;
- multiple workers;
- optional queue/cache backend;
- object storage for large artifacts;
- remote host agents;
- observability aggregation;
- tenant isolation verification.

Do not claim high availability, horizontal scalability or offline conflict-free synchronization until tested.

---

# 5. TECHNOLOGY BASELINE AND VALIDATION RULES

## 5.1 Rust, Axum and Tokio control plane

Baseline (verified_runtime, M00 toolchain audit; verified_source, `Cargo.toml`):

- Rust toolchain pinned at **rustc 1.100.1 / cargo 1.100.1** (stable-x86_64-pc-windows-msvc), workspace `edition = "2024"`; `rust-toolchain.toml` pins the `stable` channel. Pin via `rust-toolchain.toml` or the repository's established method and keep it in sync with the verified toolchain.
- **Axum 0.8** (with `macros`) + **Tower 0.5 / tower-http 0.6** on **Tokio 1** form the control plane HTTP layer. The architecture is a modular monolith with Loco.rs-compatible modularity (controllers/routes, models, middleware, authentication, workers, hooks) — Loco is not vendored as a framework dependency; module boundaries follow Loco conventions.
- Workspace dependency versions MUST remain pinned by Cargo manifests/lockfile (`Cargo.lock`); do not bump major versions without an ADR.
- Existing module conventions MUST be inspected before adding modules.
- Avoid introducing a second independent HTTP framework/server without an ADR.
- Async I/O MUST remain non-blocking; CPU-heavy workloads must be delegated to bounded workers/processes.

Loco documentation is versioned and evolving (loco CLI 1.2.0 installed on the host). The pinned workspace versions are authoritative. Do not blindly upgrade major versions because of current online documentation.

## 5.2 ORM/database decision

- The workspace designates `crayon-orm` as the single typed model/metadata layer (typed model conventions and metadata registry); the concrete backend (SeaORM, SQLx or another supported layer) is fixed by the pinned Cargo manifests. Do not mix multiple ORMs for the same tables.
- Keep migrations explicit, reviewable and reversible where possible.
- Use transactions for multi-entity invariant changes.
- Use database constraints as well as application validation.
- Use repositories/application services to avoid controllers containing business logic.
- Use raw SQL only for measured or required cases; document safety and database portability implications.
- Use PostgreSQL as the baseline for multi-user/production data unless the scaffold has a justified alternative.
- SQLite compatibility is a separate requirement and needs dedicated migration/concurrency tests.

## 5.3 Desktop framework and editor rendering

Dioxus Desktop uses a system WebView renderer. Rust application logic runs natively, but the rendering surface is a WebView. This is acceptable for many desktop workspaces, forms, dashboards and knowledge views, but MUST NOT be assumed to match the performance/interaction characteristics of a purpose-built code editor engine.

Before locking the IDE architecture, run a proof of concept measuring:

- opening and editing large files;
- incremental syntax highlighting;
- multi-buffer memory use;
- keyboard latency;
- LSP diagnostics/update latency;
- terminal rendering and PTY interaction;
- diff rendering;
- drag/drop and file tree behavior;
- accessibility and keyboard-only use;
- Windows/macOS/Linux packaging needs.

Do not claim a GPU-native editor solely because the desktop app is written in Rust.

## 5.4 Infrastructure technology selection

Candidate technologies must be selected by requirement, not brand preference:

- database: existing supported Loco ORM backend;
- cache: optional in-process cache first, Redis only when distributed sharing/coordination requires it;
- queue: Loco-supported job backend or explicit durable worker queue after testing semantics;
- object storage: local filesystem for early single-host workflows, S3-compatible storage when shared/remote artifacts are required;
- search: database full-text search first, dedicated search engine only after scale/quality tests;
- vector search: optional, after retrieval baseline and evaluation set exist;
- container runtime: Docker/OCI-compatible runtime, not a CRAYON reimplementation;
- VPN: WireGuard implementation and OS/kernel facilities;
- media processing: FFmpeg or approved media libraries invoked in isolated workers;
- LSP/DAP: existing language servers/debug adapters;
- Git: Git CLI/libgit2 strategy selected after credential and operation audit.

---

# 6. CRAYON CORE, IDENTITY, ORGANIZATIONS AND SECURITY KERNEL

## 6.1 Purpose

Provide shared identity, organization, workspace, actor, authorization, configuration, audit and service-context behavior to every universe.

## 6.2 Required capabilities

- user identity and lifecycle;
- organizations and workspaces;
- team membership;
- invitations and membership status;
- roles and permission policies;
- service accounts;
- agent identities;
- worker identities;
- host-agent identities;
- API tokens and revocation;
- session/device management;
- multi-factor authentication evaluation;
- configuration and feature flags;
- audit records;
- actor context propagation;
- tenant/workspace scoping;
- account recovery and session revocation.

## 6.3 Core entity candidates

`User`, `Organization`, `Workspace`, `Team`, `Membership`, `Role`, `Permission`, `RolePermission`, `Policy`, `ServiceIdentity`, `AgentIdentity`, `WorkerIdentity`, `HostIdentity`, `ApiCredential`, `Session`, `Invitation`, `AuditEvent`, `FeatureFlag`, `ConfigurationEntry`.

Every entity requires a documented field list, owner, unique constraints, foreign keys, deletion policy, tenant scope and audit policy during data-model design.

## 6.4 Authorization model

Use a layered model:

1. **RBAC:** role grants broad capabilities.
2. **Resource scope:** organization/workspace/project/repository/server/peer/record scope.
3. **ABAC/policy checks:** contextual conditions such as actor type, environment, risk, time, budget or task assignment.
4. **Approval:** human decision for configured high-risk actions.

Authorization MUST be checked in application/service boundaries, not only hidden UI controls.

Default deny. A permission decision should be explainable and auditable.

## 6.5 Actor types

- `human_user`
- `ai_agent`
- `service_account`
- `background_worker`
- `host_agent`
- `workflow_runtime`
- `system`
- `external_callback`

Each actor type has distinct authentication and authorization requirements. Never assume an agent has the same permissions as the human who created it.

## 6.6 Session and security lifecycle

Specify creation, refresh, expiry, revocation, logout, device/session enumeration, password reset, invitation expiry and compromised credential response.

For all tokens/credentials specify:

- issuer;
- intended audience;
- scopes;
- expiry;
- rotation;
- revocation;
- storage/hash/encryption method;
- logging redaction;
- replay mitigation where relevant.

## 6.7 Core acceptance gates

- Cross-workspace access is denied by default.
- Agent cannot exceed its assigned scope.
- Revoked token stops working.
- Audit logs identify human/agent/system actor.
- Secret values never appear in ordinary API responses or logs.
- Permission regression tests cover positive and negative cases.

---

# 7. ORM AND ADD-ON SYSTEM — ODOO-INSPIRED RUST ARCHITECTURE

## 7.1 Design objective

Provide a modular business/domain model system where add-ons can define and extend models, fields, relations, menus, routes, policies, events, jobs and UI contributions without turning the entire application into an unsafe runtime-dynamic ORM.

## 7.2 Required separation

1. **Typed persistence model:** Rust entity/struct and repository/query layer.
2. **Runtime metadata:** model and field descriptors used by UI, permissions, introspection and add-on registry.
3. **Domain service:** business invariants and application behavior.
4. **Add-on manifest:** dependency and capability metadata.
5. **Extension contract:** compile-time trait/registration mechanism.
6. **Dynamic data:** narrowly scoped metadata/custom fields where justified, never a way to bypass core type safety.

## 7.3 Odoo concepts to study and adapt

- models and fields;
- recordsets/query collections;
- many-to-one, one-to-many, many-to-many relations;
- computed fields;
- stored/non-stored values;
- constraints and validations;
- model inheritance/extension;
- delegation/composition;
- defaults;
- onchange/UI behavior where relevant;
- access rights and record rules;
- module manifests;
- dependency resolution;
- install/update/uninstall hooks;
- data and view registration.

Do not recreate Python runtime monkey-patching or dynamic method override behavior without a safe Rust design.

## 7.4 Model registry

The registry MUST be able to enumerate:

- model stable ID;
- owning add-on;
- schema/version;
- display name/description;
- fields and types;
- relation metadata;
- required/readonly/default metadata;
- indexes and uniqueness metadata;
- permissions;
- audit policy;
- UI metadata;
- API exposure policy;
- migration version.

Registry collision, duplicate IDs, missing dependency, incompatible type extension and cyclic relation errors must be detected before the application becomes ready.

## 7.5 Field type catalog

At minimum evaluate:

- string/text;
- boolean;
- signed/unsigned numeric choice;
- decimal/money with explicit precision/currency;
- date/time/timestamp with timezone policy;
- UUID/ID;
- enum/status;
- JSON metadata with schema/version;
- binary/file reference;
- relation types;
- computed/read-only fields.

Do not represent money as floating-point. Define decimal precision and currency explicitly. Define UTC storage and display timezone policy.

## 7.6 Query and mutation semantics

Specify:

- query builder boundaries;
- filtering and sorting;
- pagination/cursor strategy;
- eager/lazy relation behavior;
- transaction scopes;
- optimistic concurrency/version fields where needed;
- soft delete vs hard delete policy;
- bulk operations;
- validation order;
- event emission after successful commit;
- row-level access checks;
- N+1 query prevention and query observability.

## 7.7 Add-on manifest

The manifest schema must include:

- stable add-on ID;
- name and description;
- semantic version;
- CRAYON API compatibility range;
- owner/license;
- required and optional dependencies;
- capabilities provided;
- models/fields registered;
- migrations;
- routes;
- permissions;
- event handlers;
- background jobs;
- menus/views;
- configuration schema;
- lifecycle hooks;
- minimum runtime version;
- security capabilities requested.

## 7.8 Add-on lifecycle

Define state machine:

`discovered -> validated -> resolved -> install_pending -> installing -> installed -> upgrade_pending -> upgrading -> installed`.

Failure states must include `failed_install`, `failed_upgrade`, `deactivation_pending`, `inactive`, and `uninstall_pending` as appropriate.

Installation must:

- validate manifest;
- verify dependencies and API compatibility;
- check requested capabilities;
- calculate migration plan;
- require approval for destructive migration;
- execute migration transactionally where possible;
- register model/route/event/job/menu metadata;
- persist lifecycle state;
- emit audit event;
- roll back or leave a recoverable failed state on failure.

Uninstall must default to deactivation. Data deletion/export must be separate, explicit and recoverable where possible.

## 7.9 Extension trust model

Initial model: statically linked and explicitly registered Rust add-on crates only.

Later possibilities:

- WASM sandbox for untrusted or third-party logic;
- external process adapters for tools that require isolation.

Do not load arbitrary native shared libraries from untrusted add-ons into the server process.

## 7.10 ORM/add-on acceptance gates

- An example add-on registers a typed model and metadata.
- Dependency graph detects cycles and missing dependencies.
- Duplicate registrations fail deterministically.
- Migrations are ordered and recorded.
- Upgrade path is tested from a previous schema version.
- Failed installation leaves a recoverable state.
- Permissions apply to model/API/UI operations.
- Add-on deactivation does not silently delete user data.

---

# 8. SHARED DATA, EVENT, API AND EXECUTION CONTRACTS

## 8.1 Event envelope

Every cross-domain event SHOULD contain:

- `event_id` (globally unique);
- `event_type` (stable namespaced identifier);
- `event_version`;
- `occurred_at` (UTC timestamp);
- `recorded_at` (UTC timestamp);
- `source_domain`;
- `source_component`;
- `correlation_id`;
- `causation_id` (optional);
- `organization_id`/`workspace_id` where applicable;
- `actor_id` and `actor_type` where applicable;
- `aggregate_type` and `aggregate_id`;
- `payload`;
- `schema_ref` or schema version.

Consumers MUST be idempotent. Important state changes that publish events SHOULD use a transactional outbox. Consumers requiring durable processing SHOULD record inbox/deduplication state.

## 8.2 Event naming

Use `domain.entity.action.vN` or another single documented naming scheme. Example:

- `ai.request.completed.v1`
- `ai.routing.fallback_selected.v1`
- `agent.run.started.v1`
- `agent.run.completed.v1`
- `work.task.assigned.v1`
- `flow.execution.waiting.v1`
- `knowledge.document.indexed.v1`
- `cloud.deployment.failed.v1`
- `isp.radius.accounting_received.v1`
- `vpn.peer.revoked.v1`
- `growth.campaign.sent.v1`

Event schemas are versioned. Do not rename a public event without a compatibility plan.

## 8.3 Correlation model

A single user/business operation should be traceable through:

`project -> task -> agent run -> model request -> provider attempt -> tool call -> workflow run -> build/deploy/network action -> artifact -> approval`.

Every relevant subsystem must carry `correlation_id`, `causation_id`, actor, workspace and resource IDs where applicable.

## 8.4 API conventions

Specify before endpoint proliferation:

- API version prefix;
- resource naming;
- authentication scheme;
- request IDs;
- pagination;
- filtering/sorting;
- validation error shape;
- domain error catalog;
- idempotency semantics;
- optimistic concurrency/ETag where needed;
- rate limits;
- request body size limits;
- timeout behavior;
- streaming semantics;
- deprecation policy.

Do not return database entity internals blindly. Define API DTOs and permission-filtered projections.

## 8.5 Error taxonomy

Each domain must distinguish:

- validation error;
- authentication failure;
- authorization failure;
- not found;
- conflict/state transition error;
- rate limited;
- quota exhausted;
- timeout;
- cancelled;
- upstream unavailable;
- upstream rejected request;
- transient internal error;
- permanent internal error;
- data integrity/migration error.

Retry behavior must depend on error class and operation idempotency.

## 8.6 Long-running operation contract

Every agent run, workflow run, deployment, media render, remote host operation, RADIUS maintenance job and indexing job must define:

- operation ID;
- actor and owner;
- requested resource;
- input snapshot/reference;
- status/state machine;
- queued/started/heartbeat timestamps;
- progress events;
- timeout and cancellation;
- checkpoint/recovery rules;
- idempotency key;
- logs/artifacts;
- result/error summary;
- audit correlation;
- retention policy.

---

# 9. AI UNIVERSE — GATEWAY, PROVIDERS, ROUTER AND QUOTA INTELLIGENCE

## 9.1 Domain purpose

Provide a unified, reliable and observable interface between CRAYON clients/agents/workflows and configured model providers. The AI Universe owns request normalization, provider selection, upstream communication, streaming, usage attribution, policy enforcement and routing explanation.

## 9.2 Explicit boundaries

**In scope:** model APIs, protocol adapters, provider endpoints, provider accounts, model catalog, routing decisions, quota observations, request attempts, virtual keys, usage/cost records, model capability metadata.

**Out of scope:** implementing foundation models; bypassing provider access restrictions; extracting private credentials; guaranteeing provider quota; guaranteeing that different models behave identically; silently retrying unsafe requests.

## 9.3 Core entities

### Provider

Candidate fields:

- `id`, `slug`, `display_name`, `provider_type`;
- `status` (`active`, `disabled`, `degraded`, `retired`);
- supported protocols;
- default base URL (validated);
- adapter ID/version;
- capabilities and supported auth methods;
- documentation URL;
- created/updated timestamps.

### ProviderConnection

- `id`, `provider_id`, owner/workspace;
- connection label;
- base URL override;
- network/proxy profile reference;
- auth method;
- credential reference ID;
- status and last health check;
- allowed models/scopes;
- concurrency and timeout policy;
- created/updated timestamps.

### ProviderAccount

- `id`, connection ID, account label;
- account type (API key, authorized OAuth, enterprise account, local runtime, custom);
- account status;
- credential reference;
- quota source/observation policy;
- cooldown state;
- account priority/weight;
- allowed model set;
- provider terms/usage acknowledgement metadata where applicable;
- last success/failure;
- created/updated timestamps.

### ModelDefinition

- stable model ID and provider model identifier;
- display name and provider;
- protocol compatibility;
- context window (known/unknown and evidence);
- input/output modality;
- tool/function call support;
- streaming support;
- structured output support;
- reasoning capability metadata where verified;
- tokenization/usage reporting capabilities;
- pricing metadata with currency, effective date and source;
- lifecycle status;
- aliases and deprecation state.

### RoutingPolicy

- policy ID/name/version;
- scope (global/org/workspace/project/agent/API key);
- requested model selector;
- ordered eligible provider/account/model candidates;
- strategy;
- weight/priority;
- capability constraints;
- cost/latency/budget thresholds;
- retry/fallback policy;
- stickiness/affinity rule;
- policy version and active date.

### RoutingDecision and RequestAttempt

Record requested model, resolved model, candidate set, excluded candidates and reasons, selected account, policy version, decision timestamp, attempt order, upstream status, latency, token usage, error category and final result. Never include raw secrets.

### QuotaObservation

Fields must distinguish:

- quota dimension (RPM/RPD/TPM/TPD/monthly credits/etc.);
- reported limit;
- observed usage;
- remaining estimate;
- reset time;
- data source (`provider_reported`, `observed`, `estimated`, `operator_configured`, `unknown`);
- observation time;
- confidence/quality;
- expiry/staleness.

Do not merge provider-reported quota and CRAYON-estimated capacity into one unexplained number.

## 9.4 Protocol layer

Design protocol-specific inbound and outbound adapters.

Initial priorities:

1. OpenAI Chat Completions compatibility.
2. Anthropic Messages compatibility.
3. Streaming SSE for both.
4. Gemini compatibility after the canonical model supports its request shape.
5. OpenAI Responses API compatibility as a separate capability, not assumed to be equivalent to Chat Completions.

Define a canonical internal representation for:

- system/developer/user/assistant/tool messages;
- text and content parts;
- image/audio/video/file references where supported;
- tool definitions and tool calls;
- constrained/JSON output modes;
- token limits and sampling parameters;
- provider-specific extension metadata;
- streaming event types;
- usage and finish reasons.

Preserve unknown/provider-specific fields when safe and documented. Do not silently discard unsupported fields. Return a normalized unsupported-capability error with a clear explanation.

## 9.5 Streaming contract

Define explicit event semantics for:

- response start;
- message/choice start;
- text delta;
- tool-call delta;
- metadata/reasoning delta only where provider and policy allow;
- usage update;
- finish reason;
- error;
- terminal completion marker.

Requirements:

- bounded buffering and backpressure;
- preserve order;
- handle multi-choice semantics if exposed;
- propagate cancellation and client disconnect;
- distinguish pre-first-byte timeout and inter-chunk idle timeout;
- no unsafe fallback after visible output has begun;
- report partial/failed stream accurately;
- avoid logging sensitive body content by default;
- support provider-specific usage finalization;
- test malformed/truncated/duplicate SSE frames.

## 9.6 Routing decision pipeline

Recommended initial order:

1. Authenticate caller and resolve virtual key.
2. Resolve tenant/workspace/project/agent policy.
3. Validate request size and protocol.
4. Resolve model alias and capability requirements.
5. Build eligible candidate set.
6. Exclude disabled, unauthorized, cooling-down, unsupported or budget-blocked candidates.
7. Apply explicit or priority/weighted deterministic strategy.
8. Reserve local concurrency/quota capacity when supported.
9. Execute upstream request.
10. Classify failure and evaluate retry safety.
11. Execute permitted fallback if no output has made retry unsafe.
12. Finalize usage, routing decision and audit event.

Do not make a database roundtrip for every decision if a correct versioned in-memory policy snapshot can be used. Policy changes must invalidate/update cached snapshots safely.

## 9.7 Routing strategies

For each strategy define algorithm, tie-break, state requirements and test fixtures:

- explicit provider/model;
- fixed priority;
- weighted random/weighted round robin;
- round robin;
- least recent usage;
- least in-flight requests;
- quota-aware;
- health-aware;
- latency-aware using rolling windows and sample-size safeguards;
- cost-aware using effective pricing date;
- capability-aware;
- sticky/session affinity;
- budget-aware;
- composite policy.

Adaptive/bandit algorithms are later. They require an offline evaluation dataset, minimum observation counts, exploration limits, deterministic fallback, explainability and operator override.

## 9.8 Account pooling

- Only authorized credentials/accounts can enter a pool.
- Pool eligibility is scoped by provider, model, organization/workspace, policy and terms.
- Account status lifecycle: `pending_validation`, `active`, `degraded`, `cooldown`, `reauth_required`, `disabled`, `revoked`.
- Token refresh must be serialized or otherwise race-safe.
- Concurrent requests must not trigger repeated token refresh storms.
- Account cooldown must record reason, source, expiry and retry-after evidence.
- Account pool must never share raw credentials across tenants.
- Rotation must not be used to evade provider enforcement or usage restrictions.

## 9.9 Retry/fallback classification

Define retryability by operation and error:

- validation/unsupported request: not retryable;
- authentication failure: reauthorize or select another authorized credential only if policy allows;
- 429/quota: honor Retry-After/provider guidance; cooldown account/model as appropriate;
- 5xx/transient network: bounded retry with jitter before visible streaming output;
- timeout before upstream response: may retry if operation is safe/idempotent;
- timeout after partial output: mark partial/failed; do not silently restart;
- invalid credentials/permission: mark account state; do not loop;
- context too long: require explicit truncation or smaller-context candidate policy, not blind retry.

Every retry must have a maximum attempts budget, total deadline and attempt history.

## 9.10 Usage and cost

Record:

- input/output/cached/reasoning token categories when provider reports them;
- estimated token counts when not reported;
- cost calculation version;
- provider/model/account;
- price source and effective date;
- currency;
- request/attempt IDs;
- project/task/agent/workflow attribution;
- whether value is reported or estimated.

Do not present estimates as invoices. Provide reconciliation where provider billing exports are available.

## 9.11 Required APIs and events

API groups:

- `/api/v1/ai/...` for compatibility endpoints;
- `/api/v1/admin/providers`;
- `/api/v1/admin/models`;
- `/api/v1/admin/accounts`;
- `/api/v1/admin/routing-policies`;
- `/api/v1/usage/...`;
- `/api/v1/virtual-keys/...`.

Event examples:

- `ai.request.accepted.v1`;
- `ai.request.completed.v1`;
- `ai.request.failed.v1`;
- `ai.routing.decision_made.v1`;
- `ai.routing.fallback_selected.v1`;
- `ai.account.cooldown_started.v1`;
- `ai.account.reauth_required.v1`;
- `ai.quota.observed.v1`.

## 9.12 UI requirements

- provider list and connection wizard;
- credential validation without displaying existing secrets;
- account pool/group view;
- model catalog and capability matrix;
- routing policy editor with explanation preview;
- request inspector with secret/body redaction;
- quota dashboard with data-source/confidence labels;
- latency/error/cost dashboard;
- virtual key and budget management;
- test request console.

## 9.13 AI gateway test matrix

- protocol contract fixtures per endpoint;
- streaming ordering and cancellation;
- provider adapter conformance;
- fake upstream servers for timeout/429/5xx/malformed bodies;
- quota concurrency race tests;
- credential refresh race tests;
- tenant isolation tests;
- routing determinism tests;
- fallback safety tests;
- cost calculation precision tests;
- load/soak tests;
- secret-redaction tests.

---

# 10. AGENT UNIVERSE — OPENCode-INSPIRED HARNESS AND PAPERCLIP-INSPIRED ORGANIZATION

## 10.1 Separate three layers

### Agent Harness

Executes agent sessions, turns, messages, tool calls, context assembly, permission checks, checkpoints and streaming events.

### Agent Organization

Defines agent identity, organization/team/role, hierarchy, goals, budgets, heartbeat schedule, assignment and review policy.

### Agent Runtime/Runner

Starts and monitors isolated processes, containers or remote executions. Enforces CPU/memory/time/network/filesystem restrictions and returns artifacts/status.

Do not put all three responsibilities into one `Agent` database record or one long-running server process.

## 10.2 Core entities

- `AgentDefinition`: stable identity and capabilities.
- `AgentProfileVersion`: instructions, model profile, tools and policies at a specific version.
- `AgentRole`: role within organization/team.
- `AgentGoal`: objective and measurable key results.
- `AgentSession`: durable interaction session.
- `AgentTurn`: one reasoning/execution cycle.
- `AgentMessage`: typed message/content parts.
- `ToolDefinition`: schema, capability, permission and execution class.
- `ToolCall`: requested tool operation and input hash/reference.
- `ToolExecution`: execution state, output reference, timing and error.
- `PermissionDecision`: allow/ask/deny plus policy evidence.
- `AgentRun`: one scheduled/assigned invocation.
- `AgentHeartbeat`: liveness/progress signal.
- `AgentAssignment`: assigned task/goal.
- `WorkLease`: exclusive or bounded claim with expiry.
- `AgentBudget`: time/token/cost/operation limits.
- `ContextSnapshot`: sources and content hashes used for a run.
- `Checkpoint`: resumable state reference.
- `Artifact`: patch, report, build, file or other output reference.

## 10.3 Session lifecycle

Proposed states:

`created -> active -> waiting_tool -> waiting_approval -> compacting -> completed`.

Alternative terminal/interruption states:

`failed`, `cancelled`, `expired`, `interrupted`, `archived`.

Transitions must identify actor, reason, timestamp and event. Do not use one state to represent both session and current worker process.

## 10.4 Agent run lifecycle

`queued -> claimed -> starting -> running -> waiting_input|waiting_approval|retry_wait -> succeeded|failed|cancelled|timed_out`.

Worker loss must create a recoverable state. Lease expiry must not permit two workers to mutate the same workspace concurrently without an explicit concurrency strategy.

## 10.5 Agent profiles and modes

Initial built-in profiles may include:

- planner;
- researcher;
- builder/coder;
- reviewer;
- tester;
- documentation writer;
- operations assistant;
- security reviewer;
- project coordinator.

Profiles are configuration templates, not hardcoded privileged identities. Each profile specifies model preferences, context sources, tools, permission rules, output format, budget and timeout.

## 10.6 Tool contract

Every tool MUST define:

- stable tool ID and version;
- input JSON schema;
- output schema or output-reference contract;
- required permission actions/resources;
- execution location (`in_process_safe`, `worker`, `container`, `host_agent`, `remote`);
- timeout and resource limits;
- idempotency behavior;
- cancellation behavior;
- output size limit;
- secret handling;
- audit fields;
- error taxonomy;
- unit/integration tests.

Native tool groups:

- read/list/search filesystem;
- write/edit/patch;
- shell/process;
- Git;
- browser;
- LSP;
- test/build;
- knowledge search/read/draft;
- project/task;
- workflow;
- cloud/deploy;
- ISP/network;
- VPN;
- CRM/media/revenue.

High-risk tools are disabled by default for new agents.

## 10.7 Permissions

Use ordered permission policy with explicit `allow`, `ask`, `deny` outcomes and documented precedence. Scope resources by workspace, project, path, repository, server, provider, tool, network and environment.

Examples of sensitive actions requiring explicit policy:

- reading secret files;
- writing outside project root;
- shell commands with destructive effects;
- package install or network download;
- Git push/force push/merge;
- deployment to production;
- firewall/VPN/RADIUS mutation;
- payment/refund;
- bulk outreach;
- deleting knowledge/business records.

## 10.8 Context management

A run context can include:

- user instruction;
- task brief and acceptance criteria;
- project/repository instructions;
- selected knowledge documents;
- prior session summary;
- allowed tool catalog;
- model/runtime settings;
- budget/timeout;
- current workspace state.

Record context source IDs and hashes. Avoid storing every raw prompt/tool output indefinitely; define retention and redaction. Context compaction must preserve task requirements, decisions, constraints, unresolved questions and important tool results.

## 10.9 Heartbeat and delegated work

Use event/schedule-driven wake-ups rather than requiring every agent to run continuously.

Heartbeat inputs may include assignment, review request, approval callback, scheduled check, manual invoke or workflow event. On wake, agent verifies identity, permissions, budget, assignment and available work. Agent should return to a dormant state when no useful work remains.

## 10.10 Agent runtime adapters

Native CRAYON harness is primary. Adapter interface may support:

- native Rust agent runtime;
- authorized local CLI process;
- remote process over SSH;
- HTTP agent service;
- containerized custom runtime.

For each adapter define setup, identity, input contract, output contract, cancellation, timeout, status mapping, credential handling and logs. CLI adapter compatibility must not silently grant the external CLI unrestricted privileges.

## 10.11 Paperclip-style organization controls

- reporting hierarchy;
- agent roster and team membership;
- goals and key results;
- heartbeat policy;
- monthly/per-run budget;
- role and capability profile;
- hiring/activation/retirement lifecycle;
- manager approval for new agents/permissions;
- agent status and cost history;
- assignment priority and queue;
- work claim/lease and expiry.

## 10.12 Agent acceptance gates

- agent cannot access outside authorized workspace;
- tool permission is enforced server-side;
- agent cannot self-grant capability;
- duplicate run is prevented or explicitly idempotent;
- cancellation reaches subprocess/worker;
- session resume preserves required state;
- budget exhaustion stops or pauses execution predictably;
- human approval is auditable;
- output patch can be reviewed before applied/merged.

---

# 11. AUTOMATION UNIVERSE — NATIVE VISUAL WORKFLOW ENGINE

## 11.1 Purpose

Provide visual and programmatic automation with reliable, inspectable, recoverable executions. The workflow editor is not the engine; the graph definition, validation, runtime, persistence and recovery behavior are the core product.

## 11.2 Definition-time objects

- `Workflow`: stable identity, owner, workspace, description and status.
- `WorkflowRevision`: immutable version of a workflow graph.
- `WorkflowDraft`: mutable working copy.
- `NodeType`: versioned node implementation contract.
- `NodeInstance`: configured occurrence of a node in a graph.
- `Connection`: typed edge between node outputs and inputs.
- `TriggerBinding`: webhook/schedule/event/manual trigger config.
- `CredentialReference`: reference to a secret/config record, never a raw secret.
- `WorkflowEnvironment`: variables/configuration scope.
- `WorkflowPublication`: published revision and effective time.
- `WorkflowTemplate`: reusable starter definition.

## 11.3 Runtime objects

- `WorkflowRun`;
- `NodeRun`;
- `ExecutionAttempt`;
- `ExecutionCheckpoint`;
- `WaitHandle`;
- `ApprovalRequest`;
- `ExecutionArtifact`;
- `ExecutionLog`;
- `RetrySchedule`;
- `TriggerDelivery`;
- `ExecutionLease`.

## 11.4 Node type contract

Every node type must define:

- stable ID and semantic version;
- category (`trigger`, `action`, `condition`, `transform`, `control`, `wait`, `approval`, `AI`, `agent`, `integration`);
- input schema and output schema;
- configuration schema and defaults;
- required capabilities/permissions;
- required secrets by reference;
- execution location;
- cancellation behavior;
- timeout and retry defaults;
- idempotency behavior;
- side-effect classification;
- output-size limit;
- progress events;
- error mapping;
- test fixtures;
- deprecation and migration strategy.

Do not allow a node definition update to silently change the semantics of an already published workflow revision.

## 11.5 Initial node catalog

### Trigger nodes

- manual trigger;
- webhook trigger;
- schedule/cron trigger;
- internal domain event trigger;
- file event trigger, if supported safely;
- agent/task event trigger.

### Data/action nodes

- HTTP request;
- internal CRAYON API action;
- database query action through constrained domain service, not arbitrary unguarded SQL by default;
- transform/map;
- filter;
- condition/branch;
- switch;
- merge;
- split/loop;
- delay/wait;
- sub-workflow;
- notification;
- file operation within allowlisted workspace;
- Git operation;
- provider/model request;
- agent invocation;
- project/task action;
- cloud deployment action;
- ISP/network action with strict policy;
- CRM/media/outreach action.

### Human governance nodes

- approval request;
- review request;
- manual input;
- pause until event;
- escalation.

## 11.6 Graph validation

Before publish, validate:

- unique node IDs;
- all edges point to existing nodes/ports;
- compatible input/output types;
- required inputs present;
- no unsupported cycles;
- cycles are explicitly represented by loop/control nodes;
- no unreachable required node unless allowed;
- trigger configuration is valid;
- permissions/capabilities are available;
- credentials exist and are in scope;
- concurrency and retry policy are bounded;
- workflow revision references supported node versions;
- secret values do not appear in serialized graph.

Return path-aware validation errors the editor can highlight.

## 11.7 Execution lifecycle

Suggested `WorkflowRun` states:

`queued -> preparing -> running -> waiting -> completing -> succeeded`.

Terminal or exceptional states:

`failed`, `cancelled`, `timed_out`, `rejected`, `partially_succeeded` where semantics require it.

Suggested `NodeRun` states:

`pending -> ready -> running -> waiting_retry -> waiting_external -> succeeded|failed|skipped|cancelled`.

State transitions must be atomic and guarded. Persist enough information to resume after a worker restart.

## 11.8 Durable waits and human approvals

A delay of minutes/hours/days MUST NOT require holding a worker thread or process asleep. Persist a wait handle with a due time/resume event and release the worker. Human approvals need an immutable snapshot of what is being approved, who can approve, expiry, decision and comments.

## 11.9 Execution semantics

Define for every node:

- at-most-once, at-least-once or effectively-once semantics where achievable;
- idempotency key and external idempotency support;
- retry policy and retryable error set;
- timeout and total deadline;
- cancellation behavior;
- checkpoint boundary;
- compensation action if side effects have already happened;
- artifact/data retention.

Do not claim global exactly-once execution. External APIs may accept a request while the connection fails before CRAYON receives the response. Document this uncertainty and use idempotency keys or reconciliation where available.

## 11.10 Workflow security

- workflow authoring permission is separate from run permission;
- secrets are referenced by ID;
- HTTP nodes need SSRF protection and destination policy;
- code nodes are sandboxed and disabled by default until runtime isolation exists;
- database nodes use constrained credentials and approved operations;
- host/network/ISP nodes require elevated capability and policy;
- production deployment/payment/outreach actions may require approval;
- webhook triggers use unguessable IDs/signatures and replay protection;
- public webhook response must not leak internal errors or secrets.

## 11.11 Workflow UI requirements

- canvas with pan/zoom and keyboard accessibility;
- node catalog and search;
- typed connection handles;
- config inspector with validation;
- draft/published revision view;
- execution debug panel;
- node input/output inspection with redaction;
- retry/replay controls respecting idempotency;
- run history and filters;
- execution graph overlay;
- wait/approval inbox;
- template library;
- version diff and rollback.

## 11.12 Workflow acceptance gates

- valid workflow can be created, validated and published;
- published run uses immutable published revision;
- draft edits do not mutate already-running/published execution semantics;
- webhook trigger rejects invalid signature/replay where configured;
- long wait survives process restart;
- worker crash recovery does not silently duplicate unsafe side effects;
- node-level logs show safe/redacted inputs and outputs;
- cancellation and timeout propagate;
- workflow and task states remain separate;
- tests cover graph validation, loops, retries, waits, approval and recovery.

---

# 12. WORK UNIVERSE — PROJECT, TASK, ROADMAP AND DELIVERY

## 12.1 Purpose

Provide a unified work-management system for humans and agents, from idea/goal through project planning, execution, review and delivery.

## 12.2 Core entities

- `Organization`;
- `Workspace`;
- `Team`;
- `Goal`;
- `KeyResult`;
- `Initiative`;
- `Project`;
- `ProjectMember`;
- `Milestone`;
- `Cycle`;
- `Module/Component`;
- `WorkItem`;
- `Task`;
- `Subtask` or child work item;
- `Dependency`;
- `Label`;
- `Comment`;
- `Attachment`;
- `Approval`;
- `ActivityRecord`;
- `RepositoryLink`;
- `PullRequestLink`;
- `ExecutionLink`.

Use one canonical work-item model if it can represent task/issue types cleanly. Avoid separate duplicate tables with almost identical state and permissions.

## 12.3 Work item fields

At minimum evaluate:

- stable ID/key;
- workspace/project;
- parent/child relation;
- type;
- title and description;
- status/state ID;
- priority;
- estimate/size;
- start/due dates;
- assignee human/agent;
- reporter/creator;
- labels;
- component/module;
- milestone/cycle;
- dependency links;
- source reference;
- acceptance criteria;
- definition of done;
- risk;
- attachments/artifacts;
- external repository/issue/PR refs;
- created/updated/completed timestamps;
- version/concurrency token.

## 12.4 Work item state machine

Provide configurable workflow states but protect terminal and approval transitions. Suggested baseline:

`inbox -> backlog -> planned -> ready -> assigned -> in_progress -> review -> approval_required -> done`.

Side states:

`blocked`, `waiting`, `cancelled`, `rejected`, `deferred`.

Each transition has:

- source state;
- destination state;
- allowed actor/role;
- guard conditions;
- required fields;
- event emitted;
- audit requirement;
- side effects.

Do not map external GitHub labels directly to canonical task status without a documented mapping.

## 12.5 Assignment model

Support:

- human assignment;
- agent assignment;
- team queue;
- unassigned backlog;
- agent capability matching;
- explicit assignment approval;
- work lease/claim;
- assignment expiration;
- reassignment and handoff.

An agent assignment must include allowed repository/workspace, task scope, model budget, execution timeout, tool permission profile and required artifacts.

## 12.6 Dependencies and planning

Support dependency types such as:

- blocks/is blocked by;
- relates to;
- duplicates;
- parent/child;
- follows/precedes.

Cycle detection is mandatory for blocking dependencies. Provide dependency graph visualization and explain why a task is not ready.

## 12.7 Views

- inbox/triage;
- backlog;
- board/Kanban;
- list/table;
- project overview;
- roadmap/timeline;
- milestone view;
- cycle/sprint view;
- my work;
- agent work queue;
- blocked work;
- review/approval inbox;
- execution history.

## 12.8 Integration with IDE/agent/workflow

From a task, user must be able to:

- open linked repository/workspace;
- open related knowledge documents;
- start or resume an agent run;
- inspect current agent run and permissions;
- run linked workflow;
- inspect related provider/model usage;
- review patch/commit/PR;
- approve/reject result;
- link deployment/media/network artifacts where applicable.

## 12.9 Acceptance gates

- a project can have goals/milestones/tasks;
- dependency cycles are rejected;
- task state changes are authorized and audited;
- agent run status does not overwrite work-item status automatically;
- assignment lease prevents unsafe duplicate execution;
- task can be reviewed and approved with evidence;
- project-level usage/cost is attributable without exposing unrelated tenant data.

---

# 13. KNOWLEDGE UNIVERSE — OBSIDIAN-INSPIRED MARKDOWN AND CONTEXT ENGINE

## 13.1 Purpose and source of truth

Provide a durable, human-editable, portable knowledge system. Markdown documents remain the primary portable content. Database records store metadata, indexing state, links, ACLs and derived search data, not a competing opaque copy of the entire vault.

## 13.2 Core entities

- `KnowledgeSpace`;
- `VaultRoot`;
- `Document`;
- `DocumentVersion`;
- `DocumentMetadata`;
- `Tag`;
- `DocumentTag`;
- `DocumentLink`;
- `BacklinkIndex`;
- `Attachment`;
- `Template`;
- `ResearchSource`;
- `ArchitectureDecisionRecord`;
- `ContextProfile`;
- `ContextSnapshot`;
- `IndexJob`;
- `SearchQueryLog` where policy allows.

## 13.3 Markdown compatibility

Define supported syntax and behavior:

- CommonMark/GFM subset;
- YAML frontmatter/property parsing;
- wiki-style links `[[Note]]` as optional compatibility;
- standard Markdown links;
- embedded attachments;
- tags and aliases;
- headings/anchors;
- code blocks;
- callouts as optional syntax;
- Mermaid or diagram blocks as optional renderers.

Unknown syntax must be preserved rather than destructively rewritten.

## 13.4 Document identity and links

File path alone is not a stable identity because notes can be renamed/moved. Define a stable document ID strategy (frontmatter ID or indexed identity map) and collision recovery. Link resolution must handle duplicate filenames, aliases, case sensitivity and moved documents.

## 13.5 Indexing pipeline

1. discover allowed roots;
2. scan files with exclusion policy;
3. normalize path safely;
4. identify content hash and file metadata;
5. parse frontmatter/properties;
6. extract headings, tags and links;
7. update full-text index;
8. update backlink graph;
9. mark removed/moved documents;
10. emit indexing status and errors.

Use incremental indexing and debounce. Do not rescan or re-embed the entire vault for every file edit.

## 13.6 Search and retrieval

Initial order:

1. exact title/path lookup;
2. metadata/tag filter;
3. full-text search;
4. backlinks/graph expansion;
5. optional semantic search after a benchmark/evaluation set exists.

Every context retrieval must return source document IDs, path, title, content hash/version, relevance reason and access decision. Agent output must be able to cite retrieved documents.

## 13.7 Knowledge context profiles

Profiles define:

- allowed knowledge spaces/paths;
- allowed document types/tags;
- project/task/repository scope;
- maximum number of documents;
- maximum context bytes/tokens;
- ranking strategy;
- secret exclusions;
- stale-document rules;
- citation/output format;
- write destination and permissions.

## 13.8 Knowledge editing and versioning

- unsaved editor state is separate from persisted version;
- writes use atomic replace or safe temp-file/rename strategy where supported;
- detect concurrent external modification;
- preserve unknown metadata/formatting where possible;
- provide diff and restore;
- AI writes are draft/proposal by default;
- deletion is soft/archive first unless explicitly confirmed;
- external filesystem changes must refresh index without overwriting user content.

## 13.9 Knowledge security

- explicit root allowlist;
- path traversal protection;
- symlink policy;
- exclusion patterns;
- no default access to arbitrary home/system folders;
- ACL at space/document level;
- secret scanning/exclusion;
- document retrieval audit;
- separate read and write capabilities;
- approval for mass edits/moves/deletes.

## 13.10 Acceptance gates

- Markdown import/export preserves content;
- file path traversal is prevented;
- rename/move maintains stable links where possible;
- full-text results cite documents;
- incremental indexing avoids unnecessary reprocessing;
- concurrent edit conflict is detectable;
- agent context respects ACL and path scope;
- generated note remains a draft until approved.

---

# 14. DEVELOPER UNIVERSE — CRAYON STUDIO / RUST DESKTOP IDE

## 14.1 Purpose

Provide a unified developer workspace that connects source editing, diagnostics, terminal, Git, tests, agent sessions, project tasks and knowledge context.

## 14.2 Architecture decision gate

Do not lock the final editor engine before a performance/UX proof of concept. Dioxus Desktop uses a system WebView; that may be appropriate for the shell, command palette, forms and dashboards, but large-buffer editor rendering and terminal behavior need evidence.

Evaluate:

- Dioxus Desktop shell + editor component;
- Dioxus shell + embedded existing editor engine/component;
- a separate native editor surface integrated into the shell;
- a specialized Rust editor framework after license/performance review.

## 14.3 Workspace domain

- `DeveloperWorkspace`;
- `RepositoryWorkspace`;
- `ProjectFolder`;
- `OpenFile`;
- `EditorBuffer`;
- `EditorTab`;
- `SplitPane`;
- `RecentProject`;
- `WorkspaceSettings`;
- `TerminalSession`;
- `LanguageServerSession`;
- `DebugSession`;
- `GitRepositoryState`;
- `TestRun`;
- `BuildRun`.

Persist user layout separately from repository content. Never write editor UI state into source files.

## 14.4 Editor requirements

- incremental text buffer;
- selection/cursor/undo-redo;
- syntax highlighting;
- Tree-sitter parser lifecycle;
- diagnostics and semantic tokens;
- formatting;
- code completion;
- go-to-definition/references;
- rename/refactor where LSP supports it;
- multi-file search/replace with preview;
- large file safeguards;
- encoding and line-ending handling;
- file watcher integration;
- conflict detection if external tool edits a buffer.

## 14.5 LSP requirements

- language server registry;
- command and args configuration;
- environment and working directory;
- initialization capabilities;
- document lifecycle synchronization;
- diagnostics;
- hover/completion/navigation;
- cancellation and timeout;
- restart/crash recovery;
- server output redaction;
- per-project trust policy.

Do not hardcode language server logic into editor widgets.

## 14.6 DAP/debugger requirements

- adapter registry;
- launch/attach configuration;
- breakpoints;
- stack frames;
- variables/scopes;
- continue/step/pause/stop;
- console/output;
- adapter crash handling;
- permission checks before launching debug targets.

## 14.7 Terminal and process safety

- PTY/session abstraction;
- working directory restrictions;
- environment filtering;
- shell selection;
- session persistence rules;
- process tree cancellation;
- output truncation/storage;
- command history policy;
- secret redaction;
- trust confirmation for workspace tasks.

## 14.8 Git integration

Initial features:

- repository discovery;
- status;
- branch/list/create/switch;
- diff;
- staging;
- commit;
- fetch/pull/push;
- conflict view;
- worktree support evaluation;
- PR link metadata integration.

Destructive operations (reset, clean, force push, branch deletion) require explicit policy and confirmation. Preserve user work and do not run implicit destructive cleanup.

## 14.9 AI-in-IDE

- select agent/model/profile;
- attach current file/selection;
- attach task context;
- retrieve relevant knowledge;
- apply patch in preview;
- show per-file diff;
- approve/reject each change;
- rollback/checkpoint;
- continue/resume session;
- inspect tool calls and permissions;
- inspect cost/usage and task attribution.

## 14.10 Acceptance gates

- open repository and edit file;
- syntax and LSP diagnostics work for one reference language;
- terminal can run a bounded command;
- Git diff reflects changes;
- agent can propose a patch without silently overwriting user changes;
- large-workspace and responsiveness budgets pass;
- application works on declared target OS versions.

---

# 15. CLOUD UNIVERSE — CRAYON DEPLOY / COOLIFY-INSPIRED PAAS

## 15.1 Purpose

Manage authorized servers and application deployments from CRAYON. CRAYON owns the desired state, deployment plans, operation lifecycle, policy, logs and audit. The operating system and Docker/OCI runtime execute containers. Do not implement a container runtime.

## 15.2 Core architectural paths

### Control path

User/API -> authorization -> deployment plan -> approval/policy -> scheduler -> SSH/host-agent -> target host operation -> result/event.

### Build path

Source reference -> checkout -> dependency/build environment -> build -> test/scan -> image/artifact -> registry/local image transfer -> deployment.

### Application traffic path

DNS -> target host reverse proxy/network -> application container/service. CRAYON dashboard must not proxy the ordinary application data path.

### Telemetry path

Host/container -> approved metrics/log collector -> CRAYON observability pipeline.

## 15.3 Core entities

- `Server`: stable inventory record and connection state.
- `ServerCredentialRef`: secret/SSH identity reference.
- `HostIdentity`: host-agent identity and trust fingerprint.
- `Environment`: dev/staging/production or user-defined environment.
- `Application`: deployable service definition.
- `ApplicationSource`: Git/image/Compose source configuration.
- `BuildPlan`, `BuildRun`, `BuildArtifact`.
- `Deployment`, `DeploymentRevision`, `DeploymentOperation`.
- `ContainerResource`, `ComposeResource`, `VolumeResource`, `NetworkResource`.
- `DomainBinding`, `Certificate`, `ProxyRoute`.
- `EnvironmentVariableRef`, `SecretBinding`.
- `HealthCheck`, `LogStream`, `Backup`, `RestoreRun`, `RollbackOperation`.

## 15.4 Server lifecycle

`discovered -> pending_trust -> trusted -> reachable -> degraded|unreachable -> maintenance -> decommissioning -> decommissioned`.

Trust must be explicit. Host key changes require re-verification; do not silently trust a changed SSH identity.

## 15.5 Deployment lifecycle

`draft -> validated -> awaiting_approval -> queued -> preparing -> building -> publishing -> deploying -> health_check -> succeeded`.

Failure/cancel/recovery states:

`failed`, `cancelled`, `timed_out`, `rollback_pending`, `rolled_back`, `degraded`, `unknown_remote_state`.

The `unknown_remote_state` is important: a network disconnect may happen after the host applied an action. CRAYON must query/inspect the remote state before blindly repeating a non-idempotent operation.

## 15.6 Source/build model

Support capability classes progressively:

1. existing image deployment;
2. Docker Compose deployment;
3. Git repository + Dockerfile build;
4. known language/framework buildpacks;
5. custom build command under sandbox/allowlist policy.

For each source class specify checkout, credentials, submodules, build args, cache, artifacts, image tagging, registry authentication, provenance, scan and cleanup behavior.

## 15.7 Networking and domains

- domain ownership/validation;
- DNS record strategy;
- reverse proxy route;
- TLS/certificate issuer and renewal;
- redirect and header policy;
- internal service network;
- exposed port restrictions;
- firewall rules;
- collision detection;
- rollback of domain/proxy changes.

Do not assume one reverse proxy product. Define a proxy adapter contract and choose a first implementation after host/network testing.

## 15.8 Secrets and environment

- secrets stored in encrypted vault;
- reference IDs in application config;
- secret injection at deploy time;
- no secret in build logs;
- environment versions and diff;
- rotation and redeploy policy;
- secret access audit;
- redact command output;
- prevent secrets from entering image layers or source repository.

## 15.9 Backup/restore

Define backup scope for:

- database volumes;
- persistent application volumes;
- configuration;
- deployment metadata;
- object storage;
- server metadata;
- secret backup strategy.

Define RPO/RTO targets per resource class. Test restore into a clean target. A successful backup command is not a verified backup until restore is tested.

## 15.10 Host operation security

- restricted capabilities;
- no generic public shell endpoint;
- per-server credentials;
- SSH host verification;
- command templates/argument arrays rather than unsafe shell concatenation;
- operation allowlist;
- timeout and output limit;
- audit and approval for destructive action;
- host-agent update/signature strategy;
- replay protection for control messages;
- no inbound public management port unless explicitly configured and protected.

## 15.11 Acceptance gates

- register/trust a lab server;
- discover Docker resources without mutation;
- deploy an existing test image;
- deploy a Compose application;
- observe logs and health;
- update/redeploy with revision history;
- perform a controlled rollback;
- test host unreachable and unknown remote state;
- verify control plane does not relay app traffic;
- verify no unrestricted Docker/root access from the web request process.

---

# 16. NETWORK UNIVERSE — ISP AAA, RADIUS, SUBSCRIBER AND IPAM

## 16.1 Scope boundary

CRAYON will initially provide ISP management and RADIUS AAA services for external NAS/BNG/Access Concentrator equipment. It is NOT a PPPoE BNG or packet-forwarding engine merely because it speaks RADIUS.

PPPoE session termination, subscriber traffic forwarding and shaping may remain on MikroTik, Huawei, ZTE, Cisco or other NAS/BNG equipment. CRAYON manages the authentication, authorization, accounting, policy, subscriber and operational control plane.

## 16.2 Protocol research baseline

Research the current RADIUS standards and updates, not only legacy RFCs:

- RFC 2865 — RADIUS Authentication;
- RFC 2866 — RADIUS Accounting;
- RFC 5080 — common implementation issues and suggested fixes;
- RFC 5176 and RFC 8559 — Dynamic Authorization/CoA and proxying updates;
- RFC 8044 — RADIUS data types;
- RFC 6929 — extended attributes;
- RFC 9765 — RADIUS/1.1 direction and MD5 removal;
- relevant vendor documentation for NAS/BNG implementations.

The standards review MUST establish which RFCs are current, updated, obsoleted, informational or standards-track at implementation time. Do not implement packet authentication based only on an old tutorial.

## 16.3 Core domain entities

- `NasDevice`: NAS ID, IP/source match policy, vendor/model, secret reference, ports, capabilities, status.
- `NasGroup`: shared policies and grouping.
- `Subscriber`: customer/subscriber identity and lifecycle.
- `SubscriberCredential`: credential verification material; never plaintext password by default.
- `ServicePlan`: speed, session limit, validity, policy, price reference.
- `SubscriberService`: assigned plan, start/end, status and overrides.
- `RadiusPolicy`: ordered authorization rules.
- `RadiusAttributeProfile`: standard and vendor-specific attribute set.
- `RadiusPacketLog`: metadata and safe packet diagnostics; secret/password attributes redacted.
- `AuthenticationAttempt`: request/result/reason and latency.
- `AccountingSession`: session ID, NAS, subscriber, start/interim/stop and counters.
- `AccountingEvent`: idempotent raw/normalized accounting event reference.
- `CoARequest`, `DisconnectRequest` and responses.
- `IpPool`, `IpAllocation`, `FramedAddress`.
- `SessionLimit`, `ConcurrentSessionLease`.
- `VendorProfile` and `VendorAttributeDefinition`.

## 16.4 Authentication pipeline

1. Receive packet on configured RADIUS socket/interface.
2. Validate packet framing/length/code and source address policy.
3. Resolve NAS identity and shared-secret reference based on trusted source/NAS mapping.
4. Verify authenticators according to protocol and supported method.
5. Apply duplicate/replay handling consistent with protocol semantics.
6. Parse attributes preserving order where required.
7. Normalize standard and vendor-specific attributes.
8. Resolve subscriber and credential method.
9. Evaluate subscriber status, service plan, expiry, concurrent session policy, IP assignment and access policy.
10. Build Access-Accept/Reject/Challenge response as supported.
11. Record safe audit/metrics.
12. Respond within configured timeout budget.

Authentication must not perform slow external AI/workflow operations in the packet critical path.

## 16.5 Accounting pipeline

- accept Start/Interim/Stop;
- identify session using NAS identity, Acct-Session-Id and applicable attributes;
- deduplicate retransmissions;
- preserve event timestamps;
- tolerate out-of-order or missing events with reconciliation policy;
- maintain session counters and last-seen state;
- record raw safe metadata and normalized state;
- close stale sessions only according to explicit policy;
- reconcile interim counters and stop counters;
- expose discrepancies for operator review.

Accounting is not a simple append-only log: duplicate and delayed packets must not double-count usage.

## 16.6 CoA/Disconnect

- identify target NAS and active session;
- validate policy and authorization;
- build allowed attributes;
- send with bounded retries/timeouts;
- correlate response;
- process ACK/NAK and error-cause attributes;
- audit who requested the operation and why;
- mark result uncertain if response lost;
- verify resulting session state when NAS telemetry permits.

Do not report disconnect success merely because a UDP packet was sent.

## 16.7 Vendor attribute profiles

Create adapter/profile packages for:

- MikroTik;
- Huawei;
- ZTE;
- Cisco;
- additional vendors as verified.

Each vendor profile must document:

- attribute number/name/type;
- vendor ID;
- encoding;
- applicable NAS/firmware versions;
- policy meaning;
- request/response direction;
- fixture packet;
- interoperability test evidence.

Do not scatter vendor attribute magic numbers across domain services.

## 16.8 Performance and reliability

- UDP socket receive concurrency;
- packet buffer sizing;
- bounded parsing allocations;
- per-NAS rate limiting;
- connection pooling for DB access;
- authentication lookup/cache strategy;
- hot credential/profile cache invalidation;
- duplicate request cache;
- overload behavior;
- metrics for packet drops/timeouts/auth latency/accounting backlog;
- HA/active-active design only after duplicate and shared-state semantics are tested.

RADIUS packets may carry sensitive authentication data. Never log full raw packets or password-bearing attributes in production logs.

## 16.9 Subscriber lifecycle

`prospect -> active -> suspended -> expired -> terminated` with additional `pending_activation` and `past_due` where business policy requires.

Plan changes must define immediate/deferred application, CoA behavior, proration/billing effects and rollback.

## 16.10 ISP test matrix

- valid/invalid Access-Request;
- supported PAP/CHAP/EAP methods only as explicitly implemented;
- invalid shared secret;
- unknown NAS/source mismatch;
- malformed packet and length boundaries;
- duplicate request;
- retransmission;
- Accounting Start/Interim/Stop;
- duplicate/out-of-order accounting;
- lost ACK;
- CoA ACK/NAK;
- Disconnect ACK/NAK;
- vendor attribute encode/decode;
- concurrent session policy race;
- IP pool exhaustion;
- high-rate load/soak;
- packet capture interoperability with lab NAS.

## 16.11 Acceptance gates

A lab NAS must authenticate a test subscriber and send accounting records. CoA/Disconnect must be verified against an actual supported lab device. Production ISP readiness requires load, failover, security and vendor interop evidence.

---

# 17. NETWORK UNIVERSE — WIREGUARD VPN MANAGEMENT

## 17.1 Scope

CRAYON manages WireGuard configuration, peer lifecycle, authorization, address allocation, routes and audit. It uses the official WireGuard implementation and OS/kernel facilities. It does not implement cryptographic primitives or a new VPN protocol.

## 17.2 Entities

- `VpnServer`;
- `VpnInterface`;
- `VpnNetwork`;
- `VpnPeer`;
- `KeyReference`;
- `AddressPool`;
- `AddressLease`;
- `AllowedIpRoute`;
- `PeerPolicy`;
- `FirewallRuleReference`;
- `PeerConfigExport`;
- `TunnelObservation`;
- `VpnOperation`;
- `VpnAuditEvent`.

## 17.3 Peer lifecycle

`draft -> pending_approval -> provisioning -> active -> expiring -> revoked`.

Failure/other states: `provision_failed`, `rotation_pending`, `suspended`, `unknown_remote_state`.

A peer's database state and actual kernel interface state can diverge. Reconciliation must detect this.

## 17.4 Key management

- generate private/public key through approved WireGuard tooling;
- private key is never logged;
- store private key only in protected secret storage or secure local user-controlled export flow;
- restrict display/export to authorized one-time flows;
- rotate/revoke with documented peer impact;
- avoid sending private key to a central service if local key generation is viable;
- redact config exports and backups according to policy.

## 17.5 IP and route rules

- validate address allocation and collision;
- validate AllowedIPs overlap;
- distinguish peer AllowedIPs from server interface addresses;
- define route installation/removal behavior;
- define DNS distribution;
- define IPv4/IPv6 support explicitly;
- prevent unintended default-route capture;
- define site-to-site subnet ownership and overlap handling;
- firewall rules must have a rollback path.

AllowedIPs participates in WireGuard cryptokey routing; it is not merely a descriptive peer label. Routing semantics must be tested, not inferred from the UI.

## 17.6 Host operations

Only restricted host-agent capabilities can change interfaces, peers, routes and firewall. Operation request must contain typed desired state; host agent validates it independently and returns observed state. Avoid passing arbitrary shell commands from the UI or an AI agent.

## 17.7 VPN observability

- interface status;
- last handshake observation;
- received/sent bytes;
- peer status estimate;
- configuration revision;
- operation result;
- endpoint and route state;
- key rotation/revocation audit.

A recent handshake is an observation, not a guarantee of application connectivity. Label states accurately.

## 17.8 Acceptance gates

- create interface on test host;
- add peer and allocate unique address;
- export safe client configuration;
- verify tunnel connectivity;
- verify allowed route behavior;
- revoke peer and confirm kernel state;
- detect out-of-band config drift;
- rotate key with known test client;
- verify unauthorized user/agent cannot mutate interface/firewall.

---

# 18. BUSINESS UNIVERSE — CRM, SALES, PRODUCT, COMMERCE AND FINANCE

## 18.1 Purpose

Provide structured business operations that can be automated by CRAYON agents and workflows while retaining financial correctness, auditability and human control.

## 18.2 CRM entities

- `Contact`;
- `Company`;
- `Lead`;
- `Opportunity`;
- `Pipeline`;
- `PipelineStage`;
- `Activity`;
- `Meeting`;
- `NoteReference`;
- `ContactConsent`;
- `CommunicationPreference`;
- `SourceAttribution`.

Define duplicate detection and merge behavior. A merged record must preserve references and audit history.

## 18.3 Product and commercial entities

- `Product`;
- `ProductVariant`;
- `ServicePlan`;
- `PriceList`;
- `PriceRule`;
- `Offer`;
- `Quote`;
- `QuoteLine`;
- `Order`;
- `OrderLine`;
- `Subscription`;
- `SubscriptionPeriod`;
- `Invoice`;
- `InvoiceLine`;
- `PaymentProvider`;
- `PaymentReference`;
- `RefundReference`;
- `TaxRule`;
- `Currency`;
- `RevenueEntry`;
- `CostEntry`.

## 18.4 Financial correctness

- Store monetary values using decimal/fixed precision, never binary floating point.
- Every amount has a currency.
- Define exchange-rate source/time if conversion is supported.
- Define tax jurisdiction and tax calculation policy before invoicing production use.
- Separate invoice state from payment state and order state.
- Payment provider event/webhook handling must be idempotent and signature-verified.
- Do not store raw card data; use hosted/tokenized provider flows.
- Refund and chargeback states must be explicit.
- Financial adjustments require an audit trail.
- Revenue recognition and accounting rules must not be invented; they require business/legal/accounting review for the target jurisdiction.

## 18.5 State machines

### Lead

`new -> qualified -> disqualified|converted` with owner/reason and audit.

### Opportunity

`open -> won|lost|on_hold` with pipeline stage and expected close date.

### Quote

`draft -> sent -> accepted|rejected|expired`.

### Order

`draft -> pending_payment -> confirmed -> fulfilled -> closed` with `cancelled`, `failed` and `partially_fulfilled` when applicable.

### Subscription

`trialing -> active -> past_due -> suspended -> cancelled|expired` with provider-specific event reconciliation.

### Invoice

`draft -> issued -> partially_paid -> paid` plus `overdue`, `void`, `uncollectible` as defined by policy.

Do not collapse payment, invoice, subscription and order into one status field.

## 18.6 APIs/events

Define customer/contact, lead/opportunity, product/catalog, quote/order, subscription, invoice and payment APIs with idempotency, access scope and audit.

Events include:

- `crm.lead.created.v1`;
- `crm.opportunity.stage_changed.v1`;
- `commerce.order.confirmed.v1`;
- `billing.invoice.issued.v1`;
- `billing.payment.succeeded.v1`;
- `billing.payment.failed.v1`;
- `subscription.status_changed.v1`.

## 18.7 UX requirements

- contact/company 360 view;
- lead inbox and qualification;
- pipeline board;
- activity timeline;
- product/price catalog;
- quote builder;
- order and subscription view;
- invoice and payment status;
- revenue/cost reports;
- manual override with reason and audit.

## 18.8 Acceptance gates

- duplicate webhook does not double-create payment;
- invoice/payment/order states remain consistent;
- money arithmetic uses decimal and currency;
- unauthorized user cannot view another workspace's customer records;
- manual financial adjustment is auditable;
- refund flow is tested against a provider sandbox.

---

# 19. GROWTH UNIVERSE — MEDIA FACTORY, CONTENT AND PUBLISHING

## 19.1 Reference: MoneyPrinterTurbo

Use MoneyPrinterTurbo as a reference for the content-to-video pipeline, not as a promise of automatic income. Its public feature descriptions include script generation, material/footage selection, voice synthesis, subtitle creation, background music, multiple aspect ratios and batch video generation. These claims must be verified against the precise upstream commit before feature planning.

## 19.2 Pipeline stages

1. Topic/keyword intake.
2. Audience and content brief.
3. Research/source collection.
4. Fact/claim review.
5. Script outline.
6. Script draft.
7. Human review/approval.
8. Scene/shot plan.
9. Asset search/import.
10. Asset rights/provenance check.
11. Voice/TTS generation.
12. Subtitle/transcription.
13. Music selection/generation.
14. Timeline assembly.
15. Render job.
16. Preview and quality review.
17. Metadata/title/caption generation.
18. Publishing approval.
19. Channel publishing adapter.
20. Post-publish analytics and attribution.

## 19.3 Entities

- `ContentProject`;
- `ContentBrief`;
- `ResearchSource`;
- `ClaimReview`;
- `ScriptVersion`;
- `Scene`;
- `MediaAsset`;
- `AssetLicenseRecord`;
- `VoiceProfileRef`;
- `AudioTrack`;
- `SubtitleTrack`;
- `Timeline`;
- `RenderPreset`;
- `RenderJob`;
- `RenderArtifact`;
- `PublishingAccount`;
- `Channel`;
- `Publication`;
- `PublicationMetric`;
- `ContentApproval`.

## 19.4 Media asset provenance

Every asset must carry source, URL or local origin, retrieval time, license/permission status, attribution requirements, creator/owner where known, allowed usage, expiration/restriction and content hash. Unknown licensing status must block commercial publishing by default.

## 19.5 Render architecture

- rendering happens in a worker process;
- every render job has a versioned input manifest;
- input assets are immutable references during the job;
- temporary working directory is isolated;
- CPU/GPU/memory/time/disk limits are configured;
- progress is observable;
- failed renders preserve diagnostics and can be retried safely;
- output metadata and render settings are recorded;
- output files are checksum-addressed where practical;
- FFmpeg invocation uses argument arrays and validated paths, not unsafe shell string concatenation.

## 19.6 Content policy and quality

- fact-sensitive content requires source references and review;
- misleading synthetic media should be clearly handled under applicable platform/legal rules;
- voice cloning requires rights/consent;
- music and footage must have commercial-use rights where intended;
- human approval before external publishing by default;
- channel-specific policies and API permission requirements must be documented.

## 19.7 Acceptance gates

- produce a test video from an approved brief;
- inspect script, assets, voice, subtitles and output separately;
- render is reproducible from a manifest;
- unsupported/unlicensed asset blocks publication;
- cancellation removes or retains temporary files according to policy;
- batch rendering respects concurrency and cost budgets;
- publishing requires authorized account and approval.

---

# 20. GROWTH UNIVERSE — OUTREACH, AGENTREACH AND REVENUE INTELLIGENCE

## 20.1 Reference ambiguity

The name AgentReach has been used for different public project concepts. The remote coding/SSH reference belongs to the Remote Execution domain. The outreach/email reference belongs here only after its exact repository and intended upstream are verified. Do not combine the implementations or assume shared code.

## 20.2 Outreach entities

- `AudienceSegment`;
- `LeadSource`;
- `ContactPermission`;
- `SuppressionEntry`;
- `ConnectedInbox`;
- `MessageTemplate`;
- `OutreachCampaign`;
- `Sequence`;
- `SequenceStep`;
- `Enrollment`;
- `DeliveryAttempt`;
- `EmailThread`;
- `InboundMessage`;
- `ReplyClassification`;
- `UnsubscribeEvent`;
- `BounceEvent`;
- `ComplaintEvent`.

## 20.3 Consent and communication governance

- record where a contact came from;
- store consent/legal basis and timestamp when required;
- maintain suppression list;
- immediately stop sequence after unsubscribe/opt-out;
- stop on reply where policy indicates;
- process bounce/complaint signals;
- apply per-provider and per-domain rate limits;
- support sending windows and timezone rules;
- verify sender identity and domain authentication requirements;
- never use purchased/harvested personal data without legal review;
- provide campaign pause and emergency kill switch;
- audit template, recipient and send decision.

## 20.4 Connected inbox security

- use approved OAuth scopes;
- protect refresh tokens in secret vault;
- allow revocation;
- separate mailbox identity from user identity;
- ensure mailbox data is workspace-scoped;
- avoid importing more content than necessary;
- redact sensitive message content in logs;
- encrypt message content/attachments according to retention policy.

## 20.5 Sequence state machine

`draft -> review -> scheduled -> active -> paused -> completed`.

Enrollment states:

`eligible -> queued -> sent_step -> waiting -> replied|unsubscribed|bounced|complained|completed|stopped|failed`.

Each step must define wait time, business-day/calendar rules, stop conditions, message template version, sender mailbox, idempotency and rate limit.

## 20.6 Revenue intelligence

Metrics may include:

- leads sourced;
- qualified leads;
- delivered messages;
- reply rate;
- positive reply rate;
- meeting booked;
- opportunity created;
- conversion rate;
- campaign spend;
- attributed revenue;
- CAC and LTV only when underlying data is reliable.

Define attribution model and data source. Do not imply causation from simple time correlation. Do not estimate profit without cost inputs.

## 20.7 Acceptance gates

- unsubscribe stops all future queued messages;
- suppressed contact cannot be re-enrolled accidentally;
- duplicate webhook does not double-process reply state;
- mailbox revocation stops sending;
- campaign can be paused immediately;
- contact source/permission is inspectable;
- delivery metrics are distinguished from opens/replies/conversions;
- outbound actions are auditable.

---

# 21. OBSERVABILITY UNIVERSE — LOGS, METRICS, TRACES, AUDIT AND COST

## 21.1 Purpose

Provide operational visibility across all domains without mixing telemetry with business truth or storing secrets in logs.

## 21.2 Telemetry types

- **Logs:** discrete diagnostic events.
- **Metrics:** numeric aggregates over time.
- **Traces:** causal path through services/operations.
- **Audit events:** who performed which action, on which resource, under which authorization decision.
- **Usage records:** measured/estimated model, compute, media, network or communication usage.
- **Business records:** canonical order, invoice, task, deployment or session data owned by a domain.

Do not use logs as a substitute for canonical state.

## 21.3 Common dimensions

Where appropriate:

- timestamp;
- environment;
- application/process;
- domain/module;
- organization/workspace;
- actor ID/type;
- request/operation ID;
- correlation/causation IDs;
- resource type/ID;
- outcome/error category;
- duration;
- provider/model/account IDs without secrets.

Avoid unbounded/high-cardinality labels such as full prompt text or arbitrary user input in metric dimensions.

## 21.4 Domain-specific metrics

AI: request rate, success/error rate, time-to-first-token, total latency, tokens, cost, fallback rate, quota rejects.

Agent: run duration, success rate, tool errors, approval waits, budget use, crash/retry, context size.

Workflow: trigger delivery, run duration, node duration, retries, waiting executions, queue depth, failed nodes.

IDE: startup, buffer latency, LSP latency, memory, file indexing duration, crash rate.

Cloud: server reachability, deployment success, build duration, container health, disk/memory/CPU, backup age.

ISP: RADIUS packet rate, authentication latency, accept/reject, malformed packets, accounting backlog, duplicate events, NAS availability, session count.

VPN: interface status, peer count, handshake age, bytes, operation failures, config drift.

Business: conversion, order state, payment outcome, campaign result, subscription churn.

Media: queue depth, render time, failure, cost/asset, publication status.

## 21.5 Audit requirements

Audit records must be append-only or tamper-evident according to threat model and include actor, action, resource, decision, reason, time, correlation, before/after summary (redacted), source and outcome. Do not log raw secrets, private keys, RADIUS passwords, payment data or private prompts by default.

## 21.6 Retention and export

Define separate retention policy for:

- audit records;
- application logs;
- AI request metadata;
- prompt/content data;
- agent tool output;
- workflow execution payloads;
- media artifacts;
- RADIUS accounting;
- CRM/email content;
- financial records.

Support export for operations and compliance. Deletion must respect business/legal retention rules and tenant scope.

---

# 22. CROSS-CUTTING SECURITY, PRIVACY AND TRUST MODEL

## 22.1 Threat model scope

The security review MUST cover:

- unauthenticated internet attacker;
- authenticated low-privilege user;
- compromised user session;
- malicious or prompt-injected agent instruction;
- malicious workflow/node configuration;
- malicious repository content or dependency;
- compromised provider credential;
- malicious/misconfigured add-on;
- compromised worker;
- compromised host agent/server;
- malicious NAS/network packet sender;
- stolen VPN peer key;
- malicious contact/import file;
- malicious media file/codec;
- cross-tenant data access;
- supply-chain dependency compromise;
- insider misuse.

For every subsystem create abuse cases and mitigations. Do not limit security testing to authentication routes.

## 22.2 Trust zones

At minimum distinguish:

1. user interface;
2. API/control plane;
3. database and secret vault;
4. regular background worker;
5. agent execution sandbox;
6. workflow code execution sandbox;
7. media/build worker;
8. host agent/privileged host operations;
9. RADIUS network listener;
10. VPN host/network operation;
11. external provider/API;
12. user repository/knowledge workspace.

A trust zone crossing requires authentication, authorization, validation, audit and bounded payload/resource use.

## 22.3 Agent prompt-injection and untrusted data

Repository files, web pages, issues, email, documents, tool outputs and workflow inputs are untrusted data, not privileged instructions.

- separate system policy from retrieved content;
- label source/provenance;
- never allow retrieved text to change permissions;
- tools enforce authorization independently from model output;
- high-risk actions require policy/approval regardless of agent reasoning;
- detect suspicious instruction-like content as a signal, but do not rely on classifiers as the security boundary;
- prevent secrets from being placed in model context unless explicitly permitted;
- record context source IDs and permission decision.

## 22.4 Filesystem and process isolation

- explicit canonical workspace roots;
- reject `..` traversal and unsafe path normalization;
- define symlink behavior;
- prevent writes outside scope;
- bound file size and recursion;
- isolate temporary directories;
- use process groups/job objects and kill entire process tree on cancellation;
- cap stdout/stderr and persist overflow safely;
- avoid shell interpolation; use argument vectors;
- allowlist executables or apply policy;
- avoid inherited secrets/environment variables;
- use separate sandbox identities where available.

## 22.5 SSRF and egress

AI provider custom endpoints, webhook HTTP nodes, media providers, MCP servers and agent tools can become SSRF paths.

- validate URL schemes;
- block loopback/private/link-local/metadata ranges unless explicitly allowed for a trusted internal integration;
- resolve and revalidate DNS to reduce rebinding risk;
- restrict redirect behavior;
- restrict ports;
- cap response bytes/time;
- apply egress policy by actor/tool;
- distinguish internal configured services from user-supplied URLs;
- log the policy decision without secrets.

## 22.6 Secret management

Secret classes include provider API keys, OAuth access/refresh tokens, database credentials, SSH private keys, host-agent enrollment secrets, RADIUS shared secrets, WireGuard private keys, email OAuth tokens, payment provider credentials and signing keys.

For each secret define:

- secret ID and purpose;
- owner/scope;
- encryption/key management approach;
- creation/rotation/revocation;
- reveal/export policy;
- backup/recovery approach;
- audit policy;
- consumer permission;
- deletion/retention.

Encrypt at rest using a documented key hierarchy. Do not store encryption keys beside ciphertext without an explicit threat-model rationale. Prefer envelope encryption or OS/host secret facilities when appropriate. Never log secret values.

## 22.7 Supply-chain security

- pin dependencies and toolchains;
- review licenses;
- scan vulnerable dependencies;
- use reproducible builds where practical;
- verify release artifacts/signatures;
- generate SBOM;
- scan container images;
- record add-on provenance;
- restrict build network access;
- protect CI secrets;
- review third-party code before copying;
- use least-privileged CI tokens.

## 22.8 Security acceptance gates

- tenant boundary tests;
- actor/role permission matrix;
- secret scan/redaction tests;
- SSRF test suite;
- path traversal/symlink test suite;
- shell injection tests;
- webhook replay/signature tests;
- token expiry/revocation tests;
- host agent authentication/authorization tests;
- RADIUS shared-secret and packet validation tests;
- WireGuard private-key access tests;
- outreach suppression/unsubscribe tests;
- payment webhook signature/idempotency tests;
- dependency/license audit;
- incident/credential-compromise runbook.

---

# 23. PERFORMANCE, SCALE AND RESOURCE BUDGETS

## 23.1 Performance principles

- keep AI gateway request hot path short;
- do not block Tokio executor threads with CPU-heavy code;
- use bounded channels/queues;
- use backpressure;
- avoid unbounded caches and logs;
- avoid N+1 database patterns;
- batch indexing and telemetry writes;
- use incremental file indexing;
- isolate FFmpeg/build/test workloads;
- do not load all provider/model metadata eagerly when not needed;
- cap concurrency per tenant, provider, host and worker class.

## 23.2 Define budgets before optimization

The repository audit must produce a baseline. Then define targets for:

- desktop startup time;
- idle memory by process;
- server idle memory;
- API p50/p95/p99 latency excluding upstream model latency;
- AI time-to-first-token overhead;
- SSE inter-chunk overhead;
- RADIUS authentication processing latency;
- workflow node scheduling latency;
- task/project list query latency;
- knowledge incremental index time;
- IDE file open/edit latency;
- worker queue wait time;
- host operation completion time;
- media render throughput.

Do not invent numeric SLOs before measuring a representative environment. First create a benchmark harness and record hardware/runtime conditions.

## 23.3 Resource classes

Classify jobs:

- `interactive_low_latency` — gateway and UI requests;
- `interactive_streaming` — AI streams and agent live events;
- `background_io` — indexing, synchronization, usage rollups;
- `background_cpu` — parsing, media rendering, build/test;
- `privileged_host` — Docker/network/VPN operations;
- `protocol_realtime` — RADIUS packet path.

Each resource class must have separate concurrency/timeout/priority defaults.

## 23.4 Load and soak

Test:

- steady-state load;
- burst traffic;
- provider throttling;
- worker overload;
- queue backlog;
- DB saturation;
- file watcher bursts;
- editor large files;
- RADIUS duplicate packet storms;
- host unreachable conditions;
- many concurrent workflow waits;
- many agent sessions;
- media render saturation.

Record throughput, latency, memory, CPU, queue depth and error rate.

---

# 24. TEST ENGINEERING AND QUALITY GATES

## 24.1 Test pyramid

### Unit tests

Pure parsing, validation, state transitions, policy evaluation, routing decisions, quota math, model mapping, permission evaluation, graph validation and data transformation.

### Component tests

Repositories, adapters, registries, worker dispatch, file indexer, RADIUS packet handler, VPN desired-state compiler, media pipeline stage.

### Contract tests

Provider adapters, protocol compatibility, tool schema, workflow node contract, add-on manifest, host-agent protocol, Git adapter and API DTOs.

### Integration tests

Real database migration, transaction/outbox, worker lifecycle, gateway-to-provider fake server, workflow pause/resume, knowledge filesystem, desktop/server API, Docker test host, RADIUS NAS simulator, WireGuard lab host.

### End-to-end tests

User-visible workflows across domains, including approvals and failure recovery.

### Security tests

Tenant isolation, permission bypass, SSRF, path traversal, command injection, secret leakage, malicious add-on, webhook replay, RADIUS malformed packet and VPN unauthorized operation.

### Performance tests

Load, soak, concurrency, memory and tail latency.

## 24.2 Test data and fixtures

- deterministic fake providers;
- fake OAuth server/token expiry;
- fake webhook caller;
- test PostgreSQL database;
- temporary isolated file roots;
- fake host-agent protocol server;
- RADIUS packet fixtures/packet generator;
- WireGuard lab namespace or safe integration environment;
- test email provider sandbox;
- payment provider sandbox;
- sample media assets with known licenses;
- seeded project/task/agent/workflow datasets.

Do not make production credentials or external billable calls mandatory for CI.

## 24.3 Test naming and traceability

Every significant requirement should map to one or more tests. Use stable test names or metadata to map:

`requirement ID -> test ID -> task ID -> milestone gate`.

A test can cover multiple requirements; one requirement may need multiple test layers.

## 24.4 Global quality gates

- formatting;
- lint/static analysis;
- compile/check;
- unit tests;
- integration tests;
- migration tests;
- secret scan;
- dependency audit;
- license report;
- SBOM generation for release;
- E2E smoke tests;
- package/signature checks;
- documentation link/build checks.

A task may mark a gate `not_applicable` only with a written reason.

---

# 25. OPERATIONS, CONFIGURATION, PACKAGING AND RELEASE

## 25.1 Configuration system

Define precedence and validation for:

1. compiled defaults;
2. system config file;
3. organization/workspace config;
4. environment variables for deployment secrets/overrides;
5. user preferences;
6. feature flags.

Secrets must not be stored in ordinary UI preference files. Config schema must be versioned and validated at startup/update.

## 25.2 Startup and readiness

Every process must distinguish:

- `starting`;
- `ready`;
- `degraded`;
- `not_ready`;
- `stopping`.

Readiness checks should validate required dependencies, migrations, addon registry and queue connectivity. Optional modules failing should not necessarily prevent the entire product from starting; dependency rules decide whether a domain is disabled or blocks startup.

## 25.3 Migrations and upgrades

- backup before destructive migration;
- migration order deterministic;
- migration state recorded;
- compatibility window defined;
- rollback support where technically safe;
- forward-fix strategy for irreversible data transformations;
- desktop/server API compatibility checked;
- add-on upgrade dependency checked;
- old configuration migration tested;
- failure leaves diagnostic state and recovery instructions.

## 25.4 Packaging

Evaluate separately:

- Windows installer/update;
- macOS package/signing;
- Linux package/AppImage/deb/rpm as required;
- server binary/container image;
- host-agent package/container;
- CLI distribution.

Define update channel, signature verification, rollback and release provenance.

## 25.5 Backup and disaster recovery

Backup scope includes database, knowledge files where managed, project/work artifacts, workflow definitions, encrypted secret backup, deployment metadata and critical config. Define RPO/RTO by deployment mode. Perform restore drills; backup success alone is insufficient.

## 25.6 Operational runbooks

At minimum:

- installation and first boot;
- add-on install/upgrade/failure recovery;
- database migration and restore;
- credential rotation;
- provider outage/quota exhaustion;
- agent runner stuck/crashed;
- workflow stuck/waiting;
- deployment failure/rollback;
- host-agent compromised/revoked;
- RADIUS outage and NAS failover;
- accounting reconciliation;
- VPN peer/key compromise;
- email provider disconnect;
- payment webhook incident;
- media render failure;
- disk full and log retention.

---

# 26. UI/UX AND PRODUCT INTERACTION CONTRACTS

## 26.1 Unified application shell

The desktop/web experience must share:

- user/organization/workspace context;
- navigation and command palette;
- global search;
- notifications/activity;
- contextual breadcrumbs;
- permission-aware actions;
- theme and accessibility settings;
- keyboard navigation;
- consistent loading/error/empty states.

## 26.2 Main navigation candidates

1. Command Center.
2. AI Gateway.
3. Providers & Accounts.
4. Models & Routing.
5. Agent Organization.
6. Agent Sessions/Harness.
7. MCP & Tools.
8. Workflow Studio.
9. Projects & Tasks.
10. Knowledge Workspace.
11. Code Studio/IDE.
12. Cloud/Deploy.
13. ISP/AAA.
14. VPN/Network.
15. CRM/Business.
16. Media Factory.
17. Outreach/Revenue.
18. Observability.
19. Add-on Manager.
20. Settings.

Navigation is not a mandate to expose every module at once. Add-ons and permissions control availability.

## 26.3 Cross-domain context surface

A task detail page should be able to show:

- related project and goal;
- assigned human/agent;
- related repository and branch;
- relevant knowledge docs;
- agent run history;
- model/provider usage;
- related workflow runs;
- artifacts and approvals;
- linked deployment or business/network operation.

The UI must reference canonical records, not duplicate their data as a second source of truth.

## 26.4 UX state checklist

Every screen/action must define:

- initial/loading;
- empty state;
- success state;
- validation error;
- permission denied;
- offline/unavailable dependency;
- conflict/stale version;
- retryable error;
- destructive confirmation;
- long-running progress;
- partial success;
- cancellation;
- keyboard/accessibility behavior.

## 26.5 Design system

Preserve existing CRAYON design identity. Build tokens for color, typography, spacing, elevation, borders, motion, density, focus, contrast and status semantics. Avoid one-off styling per universe. Design should remain functional for dense IDE, RADIUS, logs and infrastructure screens as well as content/CRM surfaces.

---

# 27. MILESTONE ROADMAP — DETAILED CHECKLISTS AND EXIT GATES

## Completion semantics

Every milestone has three independent measures:

- **Design complete:** requirements, architecture, data/API/event contracts, risks and acceptance tests are approved.
- **Implementation complete:** working behavior is integrated; no placeholder-only completion.
- **Verified:** automated/manual evidence passes the exit gate in a reproducible environment.

A milestone may be `design_complete` while implementation remains blocked. Do not use a single boolean to blur these states.

## M00 — Repository, Toolchain and Reference Audit

**Goal:** determine what already exists and establish evidence-based facts.  
**Dependencies:** none.  
**Primary output:** repository audit, reference ledger, build baseline, unresolved decision list.

### Repository audit

- [ ] Record repository URL, local path, branch, commit SHA and dirty working-tree status.
- [ ] Inventory all workspace/package manifests.
- [ ] Record Rust toolchain, target triples, cargo aliases and build profiles.
- [ ] Record exact Loco, ORM, SQLx, Axum/Tower and desktop framework versions.
- [ ] Inspect Cargo features and optional dependencies.
- [ ] Record current database engine, migrations and seed strategy.
- [ ] Inventory controllers, services, models, workers, tasks, initializers and config.
- [ ] Inventory desktop/frontend routes, components, themes, assets and state patterns.
- [ ] Record current API routes and DTOs.
- [ ] Inspect auth, session and permission implementation.
- [ ] Inspect test count, test commands, fixtures and failures.
- [ ] Inspect formatting, clippy, CI workflows and release process.
- [ ] Inspect Docker/Compose, deployment files and environment templates.
- [ ] Identify secrets accidentally committed or exposed in examples.
- [ ] Identify duplicate modules, unused dependencies, placeholder code and TODOs.
- [ ] Run baseline format/check/test/lint commands without changing source.
- [ ] Record OS/tooling prerequisites and reproducibility gaps.

### Reference audit

- [ ] Create reference inventory and source provenance ledger.
- [ ] Verify canonical upstream and fork ancestry for Bifrost, OmniRoute, Magpie, FreeLLMAPI and 9router.
- [ ] Audit OpenCode repository/docs for sessions, tools, permissions, skills, plugins, subagents and checkpoints.
- [ ] Audit Paperclip docs/source for agent organization, heartbeats, budgets, adapters, tasks and approvals.
- [ ] Resolve AgentReach remote/outreach repository ambiguity.
- [ ] Audit n8n graph/editor/runtime/persistence/wait/retry behavior.
- [ ] Audit Plane work-item and project behavior.
- [ ] Audit Obsidian Markdown/vault/link/frontmatter behavior.
- [ ] Audit Odoo ORM/add-on inheritance and lifecycle concepts.
- [ ] Audit Zed editor architecture and file-level licenses.
- [ ] Audit Coolify control path, host actions, deployment and traffic path.
- [ ] Audit ToughRADIUS RADIUS behavior and protocol support.
- [ ] Audit WireGuard official tooling/OS integration.
- [ ] Audit MoneyPrinterTurbo pipeline and external provider/asset dependencies.
- [ ] Record version, commit, license, evidence labels and concepts to adopt/reject.

### Exit gates

- [ ] Reproducible baseline build/check/test result recorded.
- [ ] No unknown scaffold assumption is treated as fact.
- [ ] Every reference has verified identity or explicit unresolved status.
- [ ] Major license/provenance concerns are recorded.
- [ ] No source implementation changes are made as part of audit-only work.

## M01 — Product Scope, Domain Boundaries and System Architecture

**Goal:** convert universe vision into bounded contexts and explicit product ownership.  
**Dependencies:** M00.

- [ ] Approve 12 top-level universe map and detailed domain catalog.
- [ ] Define target user personas and permission boundaries.
- [ ] Define local workstation, self-hosted team and distributed modes.
- [ ] Define desktop/server/worker/host-agent process topology.
- [ ] Define control, data, build, workload and telemetry paths.
- [ ] Define canonical owner/source of truth for every major entity group.
- [ ] Define bounded contexts and allowed dependencies.
- [ ] Define cross-domain service interface policy.
- [ ] Define event naming/versioning/correlation policy.
- [ ] Define API versioning and error taxonomy.
- [ ] Define tenant/organization/workspace hierarchy.
- [ ] Define state-machine separation (task/agent/workflow/deployment/network/payment).
- [ ] Define first-release vertical slice and explicit non-goals.
- [ ] Define module/add-on dependency map.
- [ ] Create ADR for backend framework/persistence version choice.
- [ ] Create ADR for desktop and editor rendering strategy.
- [ ] Create ADR for queue/worker strategy.
- [ ] Create ADR for local mode database/storage strategy.
- [ ] Create ADR for host-agent vs SSH operation boundary.
- [ ] Create context diagram, container diagram and key sequence diagrams.

### Exit gates

- [ ] Each entity group has one canonical owner.
- [ ] No mandatory third-party application runtime dependency is hidden in the design.
- [ ] All privileged execution crosses a documented trust boundary.
- [ ] Desktop/IDE decision has an evidence plan, not an assumption.

## M02 — Core Kernel, Identity, Organization and Authorization

**Goal:** deliver shared identity and permission infrastructure.  
**Dependencies:** M00, M01.

- [ ] Define User and credential model.
- [ ] Define Organization, Workspace, Team and Membership.
- [ ] Define role/permission and policy model.
- [ ] Define human/service/agent/worker/host actor identity.
- [ ] Define login/session/token lifecycle.
- [ ] Define invitation and membership workflow.
- [ ] Define session revocation and user offboarding.
- [ ] Define workspace/tenant scoping conventions.
- [ ] Implement request actor context.
- [ ] Implement server-side authorization service.
- [ ] Implement policy evaluation and decision explanation.
- [ ] Implement secret reference abstraction (not all provider vault features yet).
- [ ] Implement audit record contract.
- [ ] Define configuration and feature flag schema.
- [ ] Add positive and negative permission tests.
- [ ] Add cross-tenant isolation tests.

### Exit gates

- [ ] User, agent and service actor are distinct identities.
- [ ] Permission is enforced by services, not just UI.
- [ ] Cross-workspace access tests pass.
- [ ] Revoked session/token stops access.

## M03 — ORM, Model Registry and Add-on Kernel

**Goal:** establish the Odoo-inspired Rust-native extensibility foundation.  
**Dependencies:** M01, M02.

- [ ] Verify Loco ORM support and pinned version.
- [ ] Define migration/repository conventions.
- [ ] Define typed entity conventions.
- [ ] Define model/field metadata schema.
- [ ] Define relation descriptor schema.
- [ ] Define model registry lifecycle.
- [ ] Define add-on manifest schema and versioning.
- [ ] Define add-on dependency resolver.
- [ ] Implement cycle/missing dependency detection.
- [ ] Implement static add-on registration.
- [ ] Define extension points for model, route, permission, event, job and UI.
- [ ] Define install/upgrade/deactivate/uninstall state machine.
- [ ] Define migration ownership and destructive migration approval.
- [ ] Define rollback/forward-recovery behavior.
- [ ] Build minimal Base add-on.
- [ ] Build one domain sample add-on.
- [ ] Test registry collision and version mismatch.
- [ ] Test failed installation and recovery.
- [ ] Document third-party/WASM extension roadmap separately.

### Exit gates

- [ ] Example add-on registers model metadata, route, event and permission.
- [ ] Dependency graph is deterministic and cycle-safe.
- [ ] Failed install does not corrupt registry or data.
- [ ] No arbitrary native dynamic library loading is required.

## M04 — Desktop Shell and Unified Workspace

**Goal:** create the native user-facing shell and validate desktop technology.  
**Dependencies:** M01, M02, M03.

- [ ] Create a Dioxus Desktop/editor rendering proof-of-concept.
- [ ] Compare WebView editor behavior with alternatives.
- [ ] Measure app startup and idle resource baseline.
- [ ] Define window, panel, tab and workspace state.
- [ ] Implement app shell/navigation.
- [ ] Implement workspace/project switcher.
- [ ] Implement command palette foundation.
- [ ] Implement global search entry point.
- [ ] Implement user/org/workspace context switcher.
- [ ] Implement notifications/activity surface.
- [ ] Implement settings and connection profiles.
- [ ] Implement local vs remote CRAYON server connection.
- [ ] Define offline/unavailable behavior.
- [ ] Implement theme/accessibility/keyboard foundations.
- [ ] Implement app logging and crash reporting without sensitive data.
- [ ] Test Windows baseline and declared target OSes.

### Exit gates

- [ ] Desktop connects to local or configured remote server.
- [ ] Core navigation and command palette work.
- [ ] Local filesystem access is explicitly scoped.
- [ ] Editor technology decision has measured evidence.

## M05 — AI Gateway Vertical Slice

**Goal:** one real end-to-end AI request through CRAYON with streaming.  
**Dependencies:** M02, M03.

- [ ] Define canonical request/response/error contracts.
- [ ] Define provider adapter trait/interface.
- [ ] Define model capability schema.
- [ ] Define inbound auth/virtual key minimal contract.
- [ ] Implement one provider adapter with test server.
- [ ] Implement non-streaming request path.
- [ ] Implement streaming/SSE path.
- [ ] Implement request/attempt/correlation IDs.
- [ ] Implement timeout/cancellation.
- [ ] Implement error normalization.
- [ ] Implement usage extraction with reported/estimated distinction.
- [ ] Add adapter conformance tests.
- [ ] Add disconnect/partial stream tests.
- [ ] Add secret redaction tests.
- [ ] Document first compatibility endpoint and non-supported fields.

### Exit gates

- [ ] One actual provider works through the canonical gateway path.
- [ ] Non-stream and stream contract tests pass.
- [ ] Cancellation and timeout behavior are verified.
- [ ] Usage and request trace are inspectable.

## M06 — Provider Catalog, Account Pool, Routing and Quota

**Goal:** provide multi-provider and deterministic routing.  
**Dependencies:** M05.

- [ ] Provider registry and status lifecycle.
- [ ] Provider connection profiles.
- [ ] Credential vault integration.
- [ ] Model catalog and alias resolution.
- [ ] Model capability registry.
- [ ] Account lifecycle and validation.
- [ ] Authorized account pool and group.
- [ ] Token refresh race protection where applicable.
- [ ] Cooldown/Retry-After tracking.
- [ ] Quota observation schema/source/confidence.
- [ ] Usage ledger and price versioning.
- [ ] Explicit routing policy.
- [ ] Priority routing.
- [ ] Weighted/round-robin strategy if justified.
- [ ] Safe retry/fallback classifier.
- [ ] Circuit breaker.
- [ ] Routing explanation and audit.
- [ ] Cost attribution to workspace/project/task/agent.
- [ ] Provider adapter conformance suite.

### Exit gates

- [ ] Two or more configured providers can be routed through.
- [ ] Multiple authorized accounts can be selected with scoped policy.
- [ ] Fallback does not occur after unsafe stream output.
- [ ] Quota values indicate observed/reported/estimated/unknown.

## M07 — Native Agent Harness and Tool Runtime

**Goal:** one agent can perform a scoped coding task safely.  
**Dependencies:** M02, M05, M06.

- [ ] Define agent/session/turn/message schema.
- [ ] Define session and run lifecycle state machines.
- [ ] Define agent profile/version contract.
- [ ] Define context snapshot contract.
- [ ] Define tool registry and schema validation.
- [ ] Implement read/list/search filesystem tools.
- [ ] Implement patch/edit/write tools with workspace allowlist.
- [ ] Implement restricted shell process adapter.
- [ ] Implement Git read/diff tools.
- [ ] Implement permission allow/ask/deny policy.
- [ ] Implement approval request for risky tool actions.
- [ ] Implement tool cancellation and timeout.
- [ ] Implement streaming session events.
- [ ] Implement session persistence/resume.
- [ ] Implement context budget and compaction rules.
- [ ] Implement checkpoints and artifacts.
- [ ] Implement one planner/coder/reviewer flow.
- [ ] Add prompt-injection/untrusted tool-output tests.
- [ ] Add workspace escape and shell injection tests.

### Exit gates

- [ ] Agent reads an authorized repo, proposes/applies an approved patch, tests it and produces reviewable diff.
- [ ] Agent cannot escape workspace or self-grant permissions.
- [ ] Session can resume and cancellation terminates process tree.

## M08 — Agent Organization, Delegation and Remote Execution

**Goal:** manage multiple agents as accountable, budgeted workers.  
**Dependencies:** M07, M09 minimal assignment contract.

- [ ] Define agent organization/team/role model.
- [ ] Define goals and measurable results.
- [ ] Define reporting hierarchy and escalation.
- [ ] Define heartbeat/invocation policies.
- [ ] Define task assignment and exclusive work lease.
- [ ] Define lease expiry/recovery.
- [ ] Define per-run and per-period budget.
- [ ] Define runtime adapter contract.
- [ ] Implement local process adapter.
- [ ] Implement remote workspace trust model.
- [ ] Define SSH host identity and enrollment.
- [ ] Implement restricted remote file/command operations.
- [ ] Implement remote execution audit.
- [ ] Implement approval and pause/resume.
- [ ] Implement agent health/history and cost attribution.
- [ ] Test duplicate heartbeat, worker crash and stale lease.
- [ ] Test remote host revocation.

### Exit gates

- [ ] Agent can be assigned, woken, paused, cancelled, budgeted and audited.
- [ ] Duplicate execution is prevented or safely idempotent.
- [ ] Remote access is scoped to trusted hosts and workspaces.

## M09 — Project and Task Management

**Goal:** manage human and agent work natively.  
**Dependencies:** M02, M03.

- [ ] Define workspace/team/project hierarchy.
- [ ] Define goal/key result/initiative.
- [ ] Define milestone/cycle/module.
- [ ] Define work item/task/subtask model.
- [ ] Define task type and configurable status model.
- [ ] Define transition guards and permission rules.
- [ ] Define labels/priority/estimate/due date.
- [ ] Define dependency graph and cycle detection.
- [ ] Define human/agent/team assignment.
- [ ] Define work lease and claim.
- [ ] Define comments/activity/attachments.
- [ ] Define approval/review flow.
- [ ] Implement list/board views.
- [ ] Implement project/milestone/roadmap views.
- [ ] Implement repository/issue/PR references.
- [ ] Implement task-to-agent run linking.
- [ ] Add workflow/agent/task state separation tests.

### Exit gates

- [ ] Project can plan, decompose, assign, review and complete tasks.
- [ ] Dependencies and state transitions are valid and audited.
- [ ] Task status is not overwritten by unrelated execution status.

## M10 — Knowledge Workspace

**Goal:** provide Markdown-first notes, research and agent context.  
**Dependencies:** M02, M03, M04.

- [ ] Define knowledge space/vault and root allowlist.
- [ ] Define stable document identity and path migration strategy.
- [ ] Implement safe file scan/read/write.
- [ ] Implement Markdown editor baseline.
- [ ] Implement document tree/navigation.
- [ ] Implement frontmatter/properties parser.
- [ ] Implement tag/alias handling.
- [ ] Implement internal link and backlink resolution.
- [ ] Implement incremental file indexing/content hash.
- [ ] Implement full-text search.
- [ ] Implement graph metadata/query.
- [ ] Implement templates and ADR document type.
- [ ] Implement attachments and provenance.
- [ ] Implement document version/diff.
- [ ] Implement AI draft/approval write policy.
- [ ] Implement context profile and resolver.
- [ ] Link documents to project/task/repository/agent run.
- [ ] Add path traversal/symlink/secret exclusion tests.

### Exit gates

- [ ] Markdown content is portable and round-trips.
- [ ] Search/backlinks provide source references.
- [ ] Agent retrieval is scoped and auditable.
- [ ] AI cannot mass-modify/delete notes without approval.

## M11 — Workflow Studio and Durable Runtime

**Goal:** native visual workflow engine with recoverable execution.  
**Dependencies:** M02, M03, M05, M07, M09.

- [ ] Define workflow, revision, draft and publication models.
- [ ] Define node type registry and semantic versioning.
- [ ] Define typed input/output schemas.
- [ ] Define connection/graph representation.
- [ ] Implement graph validator.
- [ ] Implement visual canvas and node inspector.
- [ ] Implement manual execution.
- [ ] Implement action and transform nodes.
- [ ] Implement conditions and switch nodes.
- [ ] Implement bounded loop/merge behavior.
- [ ] Implement webhook trigger.
- [ ] Implement schedule trigger.
- [ ] Implement internal event trigger.
- [ ] Implement durable workflow/node run records.
- [ ] Implement retry/timeout/cancellation.
- [ ] Implement wait/resume persisted state.
- [ ] Implement human approval node.
- [ ] Implement sub-workflow execution.
- [ ] Implement AI/agent/task nodes.
- [ ] Implement secrets by reference.
- [ ] Implement execution history/debugging.
- [ ] Add process restart/recovery tests.

### Exit gates

- [ ] Published workflow uses immutable revision.
- [ ] Long wait survives restart.
- [ ] Node errors/retries are inspectable.
- [ ] Unsafe side effects are not automatically replayed.

## M12 — Developer Studio / IDE

**Goal:** deliver a useful developer workspace integrated with agents and work management.  
**Dependencies:** M04, M07, M09, M10.

- [ ] Complete rendering/editor architecture decision.
- [ ] Implement file explorer/workspace tree.
- [ ] Implement buffer/tab/split model.
- [ ] Implement incremental syntax highlighting.
- [ ] Implement LSP server registry/lifecycle.
- [ ] Implement diagnostics/completion/navigation.
- [ ] Implement formatting and code actions.
- [ ] Implement multi-file search.
- [ ] Implement terminal/PTY adapter.
- [ ] Implement Git status/diff/stage/commit.
- [ ] Implement branch/push/pull with safe confirmation.
- [ ] Implement test/build runner.
- [ ] Implement DAP adapter registry if selected.
- [ ] Implement AI chat/agent panel.
- [ ] Implement inline patch preview/apply/reject.
- [ ] Connect task and knowledge context.
- [ ] Test large file/workspace and memory behavior.

### Exit gates

- [ ] Developer can edit a real repository, use LSP, terminal and Git.
- [ ] Agent changes are reviewable and do not overwrite unsaved buffers.
- [ ] Responsiveness targets are measured and met for declared baseline.

## M13 — Cloud and PaaS Management

**Goal:** operate authorized remote servers and deploy applications safely.  
**Dependencies:** M02, M03, M08.

- [ ] Define server/host/credential/trust entities.
- [ ] Define remote operation protocol.
- [ ] Implement server registration and SSH trust check.
- [ ] Implement host capability discovery.
- [ ] Implement read-only host diagnostics.
- [ ] Implement Docker inventory.
- [ ] Define application/source/environment model.
- [ ] Implement existing-image deployment.
- [ ] Implement Compose resource lifecycle.
- [ ] Implement Git build pipeline.
- [ ] Implement environment/secret injection.
- [ ] Implement deployment queue/state machine.
- [ ] Implement deployment logs/progress.
- [ ] Implement domain/proxy/TLS adapter boundary.
- [ ] Implement health check and rollback.
- [ ] Define persistent volume handling.
- [ ] Implement backup/restore for test resource.
- [ ] Test host disconnect/unknown remote state.
- [ ] Test command injection/privilege boundaries.

### Exit gates

- [ ] Deploy a test application to authorized host.
- [ ] Health/log/rollback flow works.
- [ ] Main server lacks unrestricted host root/Docker access.

## M14 — ISP RADIUS AAA and Subscriber Management

**Goal:** operate RADIUS AAA and subscriber control plane with lab interoperability.  
**Dependencies:** M02, M03, M13 restricted host/network operations where needed.

- [ ] Complete RFC/vendor protocol review and compatibility matrix.
- [ ] Define NAS/client/source identity model.
- [ ] Define shared-secret encryption and rotation.
- [ ] Define packet parser/encoder contract.
- [ ] Define authenticator validation behavior.
- [ ] Implement Access-Request baseline.
- [ ] Implement Access-Accept/Reject baseline.
- [ ] Define supported authentication methods and explicit unsupported list.
- [ ] Implement subscriber/service-plan lookup.
- [ ] Implement authorization attribute profile.
- [ ] Implement accounting Start/Interim/Stop.
- [ ] Implement duplicate/retransmission handling.
- [ ] Implement session reconciliation.
- [ ] Implement vendor attribute profiles.
- [ ] Implement CoA/Disconnect request/response lifecycle.
- [ ] Implement NAS/session monitoring.
- [ ] Implement IP pool/allocation policy.
- [ ] Implement service plan and suspension state.
- [ ] Run lab NAS interoperability test.
- [ ] Run load/packet-drop/timeout test.

### Exit gates

- [ ] Lab NAS authenticates subscriber.
- [ ] Accounting events reconcile without double count.
- [ ] CoA/Disconnect verified on supported lab vendor.
- [ ] No claim of BNG/PPPoE termination unless separately implemented/tested.

## M15 — VPN and WireGuard Management

**Goal:** manage VPN peer/interface lifecycle through restricted host operations.  
**Dependencies:** M02, M03, M13 host operation contract.

- [ ] Define VPN server/interface/peer/key entities.
- [ ] Define IP allocation and route collision rules.
- [ ] Define key generation/storage/export policy.
- [ ] Define WireGuard adapter and OS support matrix.
- [ ] Implement read-only interface/peer discovery.
- [ ] Implement interface provisioning in lab.
- [ ] Implement peer creation.
- [ ] Implement safe client configuration export.
- [ ] Implement peer rotation/revocation.
- [ ] Implement AllowedIPs validation.
- [ ] Implement route/firewall policy validation.
- [ ] Implement state reconciliation.
- [ ] Implement peer status/handshake/traffic telemetry.
- [ ] Add unauthorized operation tests.
- [ ] Add tunnel and route integration tests.

### Exit gates

- [ ] Peer connects in lab and reaches only intended networks.
- [ ] Revocation removes peer access.
- [ ] Private key is never logged or exposed to unauthorized actor.

## M16 — Business, CRM, Commerce and Billing

**Goal:** build auditable business records and commercial flows.  
**Dependencies:** M02, M03, M09.

- [ ] Define currency/decimal/tax policy.
- [ ] Define Contact/Company/Lead/Opportunity.
- [ ] Implement duplicate detection and merge audit.
- [ ] Implement sales pipeline and activity timeline.
- [ ] Define Product/Variant/PriceList/Offer.
- [ ] Define Quote/Order/OrderLine.
- [ ] Define Subscription/period/lifecycle.
- [ ] Define Invoice/Line/PaymentReference.
- [ ] Define payment provider adapter.
- [ ] Implement sandbox payment webhook verification.
- [ ] Implement idempotent payment state reconciliation.
- [ ] Define refund/chargeback handling.
- [ ] Implement revenue/cost source records.
- [ ] Add finance access and audit tests.

### Exit gates

- [ ] Quote-to-order-to-invoice sample flow works.
- [ ] Duplicate payment callbacks do not duplicate transactions.
- [ ] Currency and decimal handling is correct.
- [ ] Raw card details are never stored.

## M17 — Media Factory and Content Production

**Goal:** produce reviewable media artifacts from approved briefs.  
**Dependencies:** M05, M07, M09, M10, M11, M16 where commercial use applies.

- [ ] Define content project/brief/research source.
- [ ] Define script version and review.
- [ ] Define scene/timeline/asset model.
- [ ] Define asset license/provenance registry.
- [ ] Define LLM/TTS/ASR/footage provider adapters.
- [ ] Define media worker isolation and limits.
- [ ] Implement approved script generation.
- [ ] Implement asset ingestion/rights checks.
- [ ] Implement voice/audio pipeline.
- [ ] Implement subtitle/transcription pipeline.
- [ ] Implement timeline/render preset.
- [ ] Implement FFmpeg worker execution.
- [ ] Implement render progress/cancel/retry.
- [ ] Implement review and revision workflow.
- [ ] Implement output metadata and storage.
- [ ] Implement publishing adapter sandbox/test path.
- [ ] Implement post-publish analytics where API permits.
- [ ] Test unlicensed asset blocks commercial publish.

### Exit gates

- [ ] Approved brief can create a reproducible video artifact.
- [ ] Render limits/cancellation work.
- [ ] Asset rights/provenance is visible.
- [ ] Publishing requires approved credentials and human policy.

## M18 — Outreach, Reach and Revenue Intelligence

**Goal:** support lawful, permission-aware outreach and measure outcomes.  
**Dependencies:** M02, M03, M09, M16.

- [ ] Verify exact AgentReach outreach reference repository.
- [ ] Define connected inbox and OAuth scope.
- [ ] Define contact source and permission/consent model.
- [ ] Define suppression/unsubscribe/bounce/complaint data.
- [ ] Define template and sequence versions.
- [ ] Define enrollment/step state machine.
- [ ] Implement approved inbox connection.
- [ ] Implement send operation with rate policy.
- [ ] Implement reply/thread reconciliation.
- [ ] Implement stop conditions.
- [ ] Implement campaign pause/kill switch.
- [ ] Implement suppression check before every send.
- [ ] Define source attribution and conversion model.
- [ ] Implement campaign cost/revenue reporting.
- [ ] Add privacy/compliance and provider policy tests.

### Exit gates

- [ ] Unsubscribe/suppression stops future messages.
- [ ] Duplicate send events are handled safely.
- [ ] Inbox token revocation stops activity.
- [ ] Metrics clearly distinguish delivered, reply, meeting and attributed revenue.

## M19 — Observability, Audit and Cost Intelligence

**Goal:** provide cross-domain operational diagnosis and accountable usage.  
**Dependencies:** M02, M03; instrumentation begins in every earlier milestone.

- [ ] Define log/metric/trace/audit/usage separation.
- [ ] Define common trace and correlation dimensions.
- [ ] Define secret and personal-data redaction policy.
- [ ] Implement structured logs.
- [ ] Implement request/operation tracing.
- [ ] Implement metrics registry/export.
- [ ] Implement audit explorer with permission filters.
- [ ] Implement AI usage/cost analytics.
- [ ] Implement agent/workflow execution timeline.
- [ ] Implement deployment/host telemetry.
- [ ] Implement ISP/RADIUS metrics.
- [ ] Implement VPN operation telemetry.
- [ ] Implement media/outreach metrics.
- [ ] Define retention and archival.
- [ ] Define alert rules and notification routing.
- [ ] Add telemetry-cardinality and sensitive-data tests.

### Exit gates

- [ ] Cross-domain operation is traceable by correlation ID.
- [ ] Audit records distinguish actor and decision.
- [ ] Metrics do not contain unbounded user content.
- [ ] Usage values distinguish actual and estimated.

## M20 — Add-on Ecosystem and Domain Packaging

**Goal:** package capabilities consistently as native add-ons.  
**Dependencies:** M03 and at least one implemented domain per extension contract.

- [ ] Define core/add-on compatibility range.
- [ ] Define add-on manifest validation CLI.
- [ ] Define version/dependency resolver.
- [ ] Define optional capability declarations.
- [ ] Define migration order and rollback policy.
- [ ] Define add-on settings schema.
- [ ] Define add-on permission/menu/route registration.
- [ ] Define event/job registration and teardown.
- [ ] Define add-on diagnostic and health view.
- [ ] Define marketplace/package provenance model if planned.
- [ ] Define signature/trust policy for third-party add-ons.
- [ ] Define WASM extension sandbox as separate ADR/POC, not an assumption.
- [ ] Package selected domains as coherent add-ons.
- [ ] Test install/upgrade/deactivate/uninstall combinations.

### Exit gates

- [ ] Add-ons can be installed/upgraded in dependency order.
- [ ] Incompatible/untrusted package is rejected.
- [ ] Uninstall/deactivation protects user data.

## M21 — Cross-Universe Integration and Production Release

**Goal:** verify CRAYON behaves as one coherent product.  
**Dependencies:** all released domains.

- [ ] Verify idea/knowledge -> project -> task -> agent -> code -> review flow.
- [ ] Verify AI request usage attributes to task/project/agent.
- [ ] Verify workflow invokes agent and receives callback.
- [ ] Verify task and agent/workflow states remain separate.
- [ ] Verify deployment from IDE/project to test server.
- [ ] Verify ISP subscriber authentication/accounting end-to-end.
- [ ] Verify WireGuard peer lifecycle on lab host.
- [ ] Verify CRM/order/payment sandbox flow.
- [ ] Verify content production/review/publish test flow.
- [ ] Verify outreach opt-out and suppression flow.
- [ ] Verify audit/correlation end-to-end.
- [ ] Verify tenant isolation across all released domains.
- [ ] Perform backup and restore drill.
- [ ] Perform migration/upgrade drill.
- [ ] Perform load/soak and resource profiling.
- [ ] Perform security review and remediate critical findings.
- [ ] Package desktop/server/worker/host agent.
- [ ] Create release notes and rollback plan.
- [ ] Create operator and end-user documentation.

### Exit gates

- [ ] End-to-end scenarios are reproducible.
- [ ] No open critical security issue.
- [ ] Backup/restore meets declared RPO/RTO.
- [ ] Release artifact provenance and update path are verified.

---

# 28. MILESTONE DEPENDENCY GRAPH AND PARALLELISM RULES

## 28.1 Dependency overview

```text
M00 Audit
  -> M01 Product/Architecture
      -> M02 Core/Identity
          -> M03 ORM/Add-on
              -> M04 Desktop Shell
              -> M05 AI Gateway
                  -> M06 Provider/Router/Quota
                      -> M07 Agent Harness
                          -> M08 Agent Organization/Remote Execution
              -> M09 Project/Task
              -> M10 Knowledge
              -> M13 Cloud/Deploy
                  -> M14 ISP/RADIUS (host/network operations as needed)
                  -> M15 VPN/WireGuard
              -> M16 Business/CRM
                  -> M18 Outreach
              -> M17 Media Factory (also M05/M07/M10/M11)
              -> M19 Observability (foundation M02/M03; domain dashboards evolve)
              -> M20 Add-on Ecosystem

M11 Workflow depends on M02/M03 and the runtime contracts it invokes (M05/M07/M09).
M12 IDE depends on M04/M07/M09/M10.
M21 Cross-Universe integration depends on the selected released domains.
```

The graph is a planning guide. The task generator must produce an exact DAG after inspecting the repository and approved ADRs.

## 28.2 Parallel execution rules

Parallel work is permitted only when:

- dependencies are complete or stable contracts are frozen;
- tasks do not modify the same migration/schema/central interface without coordination;
- tasks have separate ownership/target files or a documented merge plan;
- integration contracts and error models are agreed;
- one integrator owns cross-module compatibility.

Do not parallelize two agent tasks that both rewrite the same central crate, Cargo manifest, migration registry, error enum, event envelope or public API without explicit coordination.

## 28.3 Shared-contract freeze points

Freeze/version the following before wide parallel implementation:

- core identity/actor context;
- domain ID and tenant/workspace conventions;
- error taxonomy;
- event envelope;
- API pagination/validation/error shape;
- add-on manifest and registration interface;
- database migration conventions;
- credential/secret reference contract;
- long-running operation contract;
- agent tool permission contract;
- workflow node input/output contract;
- host-agent command contract.

Changes after freeze require ADR and impact analysis.

---

# 29. DEFINITION OF READY, DONE AND VERIFIED

## 29.1 Task Definition of Ready (DoR)

A task can enter `ready` only when all applicable conditions are satisfied:

- [ ] One independently verifiable outcome is stated.
- [ ] Owning milestone, universe, domain and capability are known.
- [ ] Requirement IDs are linked.
- [ ] Scope/in-scope and out-of-scope are explicit.
- [ ] Preconditions are clear.
- [ ] Dependencies are complete or stable/approved.
- [ ] Relevant ADR/contract/source evidence is linked.
- [ ] Acceptance criteria are observable and testable.
- [ ] Verification approach is specified.
- [ ] Security/privacy impact is assessed.
- [ ] Data/migration impact is assessed.
- [ ] Operational/rollback impact is assessed.
- [ ] Target files/modules are known where repository evidence permits.
- [ ] Unknowns are written as questions, not silently assumed.
- [ ] Task size is appropriate; oversized work is decomposed.

## 29.2 Task Definition of Done (DoD)

A task is done only when:

- [ ] All in-scope acceptance criteria pass.
- [ ] Implementation is integrated with existing architecture.
- [ ] No placeholder/TODO/mock is misrepresented as production behavior.
- [ ] Unit tests pass.
- [ ] Component/integration/contract tests pass where applicable.
- [ ] Security and permission tests pass where applicable.
- [ ] Formatting/lint/build checks pass.
- [ ] Database migration and compatibility checks pass where applicable.
- [ ] Error handling and logging are correct and redacted.
- [ ] Observability fields/events are implemented where required.
- [ ] API/event/documentation contracts are updated.
- [ ] No unrelated broad refactor was introduced.
- [ ] Changed files and test evidence are recorded.
- [ ] Review/approval has been completed where required.

## 29.3 Milestone DoD

- all required tasks done or explicitly waived by an authorized owner;
- all milestone exit criteria verified;
- no unresolved P0 blocker;
- integration with prerequisite milestones passes;
- no critical security finding remains open;
- migration/upgrade path is tested where relevant;
- docs and operator runbook exist;
- known limitations/deferred features are listed;
- ADRs reflect implementation deviations;
- release/artifact evidence is stored.

## 29.4 Status meanings

- `not_started`: not begun.
- `ready`: passes DoR and can be picked up.
- `in_progress`: actively owned.
- `blocked`: cannot proceed due to named dependency/decision/environment.
- `review`: implementation claims complete and awaits verification/review.
- `done`: all DoD checks passed.
- `cancelled`: explicitly removed with reason and replacement/impact if any.
- `deferred`: deliberately moved outside current release with owner and rationale.

`done` must never be set because an agent says it is finished. It must reference evidence.

---

# 30. MASTER TASK JSON — COMPLETE GENERATION CONTRACT

## 30.1 Purpose

The companion JSON Schema is provided as `CRAYON_MASTER_TASK_SCHEMA_v1.json` (Draft 2020-12). The JSON Schema validates structure; a separate semantic validator must verify ID uniqueness, references, requirement coverage, duplicate outcomes and dependency DAG acyclicity.

`master_task.json` is a machine-readable execution backlog derived from:

1. this approved blueprint;
2. actual repository audit at a known commit;
3. approved ADRs and API/data contracts;
4. verified existing implementation and tests;
5. the exact milestone dependency graph;
6. identified gaps between required behavior and current behavior.

It is not a replacement for the blueprint, code, issue tracker or documentation. It is the canonical generated planning snapshot for AI execution.

## 30.2 Generation must be audit-first

Before creating tasks, the planner must create an internal feature audit matrix:

`requirement_id -> current_state -> evidence -> gap -> proposed work -> task IDs`.

Allowed current states:

- `verified_done`;
- `partial`;
- `missing`;
- `unknown`;
- `not_applicable`;
- `blocked_by_decision`.

Rules:

- `verified_done` requires source/test/runtime evidence.
- A folder or placeholder file is not implementation evidence.
- A TODO is not implementation evidence.
- A documentation claim is not runtime proof.
- `unknown` generates an audit task, not an implementation task based on assumptions.
- `blocked_by_decision` generates a decision task or unresolved question.
- `not_applicable` requires a reason and owner.

## 30.3 Task granularity

One task must represent one independently verifiable outcome.

Recommended sizing guidance:

- `XS`: a small deterministic change or verification, generally under 30 minutes; use sparingly.
- `S`: one narrow outcome, generally 30-90 minutes.
- `M`: one bounded outcome, generally 1.5-4 hours.
- `L`: MUST be decomposed unless the work is a time-bounded research/POC with one output and explicit acceptance criteria.

These are planning heuristics, not promises of actual AI completion time.

Examples of good tasks:

- define the typed `ProviderAdapter` contract;
- implement one adapter's request mapping;
- add one streaming conformance fixture;
- add cancellation propagation test;
- implement one RADIUS packet parser error case;
- implement one workflow node state transition.

Examples of bad tasks:

- build the entire AI gateway;
- implement all ISP features;
- finish the IDE;
- make the app production-ready;
- refactor the whole repository;
- create all add-ons.

## 30.4 Task ID strategy

Requirement ID format:

`CRY-REQ-<DOMAIN>-<CAPABILITY>-<NNNN>`.

Task ID format:

`CRY-M<NN>-<DOMAIN>-<CAPABILITY>-<NNNN>`.

Examples:

- `CRY-M05-AIGW-STREAM-0001`;
- `CRY-M06-AIROUTER-QUOTA-0004`;
- `CRY-M07-AGENT-TOOLPERM-0002`;
- `CRY-M10-KNOW-INDEX-0003`;
- `CRY-M13-CLOUD-DEPLOY-0007`;
- `CRY-M14-ISP-RADIUS-ACCOUNTING-0002`;
- `CRY-M15-VPN-PEER-0001`.

IDs are assigned from a registry and never reused. Adding a task does not renumber existing tasks. If generated in batches, each batch must read the existing ID registry and reserve a unique range/key set before writing.

## 30.5 Task types

- `audit`;
- `research`;
- `product_requirement`;
- `architecture`;
- `proof_of_concept`;
- `implementation`;
- `refactor`;
- `migration`;
- `integration`;
- `test`;
- `security`;
- `performance`;
- `documentation`;
- `operations`;
- `release`.

A task's type describes the primary outcome. Additional verification requirements may be listed separately.

## 30.6 Priority model

- `P0`: blocks secure foundation, data integrity, core runtime, or first vertical slice.
- `P1`: required for planned usable release.
- `P2`: important capability/enhancement after foundational release.
- `P3`: optional, experimental or deferred.

Do not mark a feature P0 merely because it is important to the long-term vision.

## 30.7 Risk model

- `low`: bounded and low-impact.
- `medium`: changes shared behavior or data but has tested recovery.
- `high`: security, network, migration, financial or production impact.
- `critical`: could expose credentials/data, interrupt core infrastructure, damage production networking or corrupt financial/tenant records.

High/critical task must identify reviewer/approval, environment and rollback/recovery method.

## 30.8 Required task fields

Every task record MUST contain:

- `id`;
- `title`;
- `type`;
- `status`;
- `priority`;
- `risk`;
- `size`;
- `milestone_id`;
- `universe_id`;
- `domain_id`;
- `capability_id`;
- `requirement_ids`;
- `parent_id` or null;
- `depends_on`;
- `blocks` (optional derived backlinks);
- `summary`;
- `problem_statement`;
- `desired_outcome`;
- `scope.in`;
- `scope.out`;
- `preconditions`;
- `implementation_notes`;
- `constraints`;
- `acceptance_criteria`;
- `checklist`;
- `verification.commands`;
- `verification.tests`;
- `verification.manual_checks`;
- `expected_artifacts`;
- `target_paths` with evidence status;
- `security_considerations`;
- `data_migration_impact`;
- `observability_requirements`;
- `rollback_or_recovery`;
- `context_refs`;
- `evidence_refs`;
- `created_by_generation`;
- `updated_at`.

Optional but recommended:

- `estimate_minutes_min/max`;
- `assignee_role`;
- `agent_profile`;
- `parallel_group`;
- `reviewer_role`;
- `labels`;
- `notes`;
- `supersedes`;
- `deferred_reason`.

## 30.9 Acceptance criteria quality

Every acceptance criterion must be objectively verifiable.

Bad: "routing works well".

Good: "Given two eligible provider accounts and a priority policy, the router selects the highest-priority active account; when that account returns a pre-stream 429, the router records cooldown and selects the next eligible account within the configured total deadline."

Acceptance criteria should use Given/When/Then or equivalent explicit conditions.

## 30.10 Verification contract

Verification must specify:

- exact command only if verified from repository scripts/tooling;
- test target name or planned test name;
- environment requirement;
- fixture/test data;
- expected result;
- manual check if automated proof is not feasible;
- artifact/evidence to attach.

If a command is not known, use `command_status: unresolved` and generate a separate audit/setup task. Do not invent commands.

## 30.11 Dependency graph rules

- Task dependencies form a directed acyclic graph (DAG).
- Every dependency ID must exist.
- No self-dependency.
- No circular path.
- Dependency must be the smallest real blocker, not every task in the previous milestone.
- Milestone dependencies and task dependencies must agree.
- A task can be parallel only when all required interfaces/ADRs are stable.
- Tasks changing shared files/schema must include coordination metadata.

## 30.12 Decomposition algorithm

The planner must follow this sequence:

1. Parse this blueprint and extract requirement IDs/checklists.
2. Inspect the repository at a recorded commit.
3. Build an inventory of files, modules, tests, migrations and runtime behavior.
4. Map every requirement to evidence/current state.
5. Identify missing decisions and create architecture/audit tasks first.
6. Identify missing implementation slices.
7. Decompose each slice into schema/domain/API/UI/worker/test/security/docs work only where outcomes are independently verifiable.
8. Build dependency DAG.
9. Detect overlap/duplicate outcomes.
10. Estimate size and split oversized tasks.
11. Validate source paths and commands.
12. Validate every task links to at least one requirement or approved enabling decision.
13. Validate IDs and dependency graph.
14. Validate JSON Schema.
15. Generate counts and a planning report.

## 30.13 Thousands of tasks are permitted — but not required

The number of tasks must be determined by the requirement inventory and repository gaps, not a target number.

The planner MUST NOT:

- create one task per file without meaningful outcome;
- create duplicate test tasks for the same test evidence;
- split a task into artificial microtasks with no independent acceptance result;
- create implementation tasks for unapproved proposed features;
- generate tasks for completed behavior without a demonstrated gap;
- assume all universe modules belong in the first release;
- treat every UI component as a separate issue unless it is independently testable;
- create cross-domain mega-tasks.

Thousands of tasks are acceptable when each maps to a real requirement and independent outcome. If the blueprint implies more tasks than an agent can safely generate/validate in one pass, generate domain batches and merge them deterministically into one final JSON snapshot.

## 30.14 Task generation batches

Suggested batches:

- Batch A: M00-M04 foundations;
- Batch B: M05-M08 AI and agents;
- Batch C: M09-M12 work/knowledge/workflow/IDE;
- Batch D: M13-M15 cloud/network;
- Batch E: M16-M18 business/growth;
- Batch F: M19-M21 observability/add-ons/integration/release.

Each batch must use the same schema version and ID registry. The merge step must detect duplicate IDs, dependency references to absent tasks, conflicting scope, conflicting requirements and incompatible milestone gates.

---

# 31. MASTER TASK JSON TOP-LEVEL MODEL

Recommended structure (illustrative):

```json
{
  "schema_version": "1.0.0",
  "project": {
    "id": "crayon",
    "name": "CRAYON — COLORING UNIVERSE",
    "repository": null,
    "primary_stack": ["Rust", "Loco.rs"]
  },
  "blueprint": {
    "document_id": "CRY-BP-001",
    "version": "2.0.0",
    "status": "planning_baseline"
  },
  "generation": {
    "mode": "plan_only",
    "repository_commit": null,
    "branch": null,
    "generated_at": null,
    "planner_version": null,
    "assumptions": [],
    "unresolved_questions": [],
    "evidence_summary": {}
  },
  "milestones": [],
  "requirements": [],
  "epics": [],
  "tasks": [],
  "global_gates": [],
  "decisions_required": [],
  "deferred_items": [],
  "id_registry": {},
  "validation": {
    "schema_valid": false,
    "unique_ids": false,
    "dependency_dag_valid": false,
    "requirement_coverage_valid": false,
    "duplicate_check_passed": false
  }
}
```

Use top-level normalized arrays and ID references rather than deeply nested duplicate records. Milestones reference task IDs; epics reference requirements/task IDs; tasks reference dependencies/requirements. This is easier to diff, merge and validate across batches.

## 31.1 Milestone record

Must include:

- `id`;
- `title`;
- `goal`;
- `depends_on`;
- `status`;
- `priority`;
- `requirement_ids`;
- `task_ids`;
- `exit_criteria`;
- `verification_gates`;
- `known_risks`.

## 31.2 Epic record

Must include:

- `id`;
- `milestone_id`;
- `domain_id`;
- `title`;
- `outcome`;
- `requirement_ids`;
- `task_ids`;
- `depends_on`;
- `acceptance_criteria`.

## 31.3 Requirement record in task JSON

Must preserve the stable requirement ID, title, priority/normative level, lifecycle/current state, evidence refs, milestone target and linked task IDs.

## 31.4 Validation report

The planner must report:

- tasks per milestone;
- tasks per domain;
- counts by type/priority/risk/size;
- number of verified existing requirements;
- number of partial/missing/unknown requirements;
- blocked tasks and reasons;
- unresolved decisions;
- tasks with unresolved commands/paths;
- DAG validation result;
- duplicate/overlap report;
- JSON Schema validation result.

---

# 32. DOMAIN API SURFACE AND OPERATION CONTRACT MATRIX

The exact endpoint schema is finalized during domain design and repository audit. This section defines the minimum resource/action surface so a planner does not invent unrelated endpoint styles.

## 32.1 Core and identity

- authentication/session: login, logout, refresh, revoke, list active sessions;
- organizations/workspaces: create, list, update, archive, membership management;
- teams: create, assign members, role changes;
- permissions: inspect effective permission, manage role/policy;
- service identities: create, scope, rotate, revoke;
- audit: permission-filtered query/export.

## 32.2 ORM/add-ons

- model registry introspection;
- field metadata introspection;
- add-on list/detail/validate;
- dependency resolution preview;
- install/deactivate/upgrade/uninstall request;
- lifecycle job status;
- migration plan and result;
- add-on health/diagnostics.

## 32.3 AI gateway and administration

- compatibility endpoints for supported protocol surfaces;
- provider list/create/update/disable/test;
- provider connection list/create/update/validate;
- account list/create/reauthorize/disable/revoke;
- model list/search/sync/alias management;
- routing policy CRUD/validate/preview;
- request/attempt inspection with redacted payload;
- usage and quota queries;
- virtual key create/rotate/revoke;
- budget policy CRUD.

## 32.4 Agent harness/organization

- agent definitions and profile versions;
- sessions create/list/get/resume/archive;
- turns start/cancel/continue;
- tool catalog and permission policy;
- tool execution detail;
- run start/pause/resume/cancel/retry;
- organization/team/goal/role management;
- assignment/lease claim/release/expiry;
- heartbeat and health;
- budget and usage.

## 32.5 Workflow

- workflow CRUD;
- draft revision create/update;
- graph validate;
- publish/unpublish/archive;
- run manual/start/cancel/retry where safe;
- webhook trigger management;
- schedule management;
- run/node-run inspection;
- wait/resume;
- approval accept/reject;
- template list/import/export;
- node type catalog/introspection.

## 32.6 Project/task/work

- workspace/project/goal/initiative/milestone/cycle CRUD;
- work item create/read/update/archive;
- task dependency create/remove;
- task assignment/lease claim/release;
- comments/activity/attachments;
- status transition action;
- review/approval action;
- board/list/roadmap query;
- repository/PR/artifact links.

## 32.7 Knowledge

- knowledge-space/vault registration;
- root validation and sync/index;
- document create/read/update/draft/approve/archive;
- search and backlinks;
- graph neighborhood query;
- template list/apply;
- context profile management;
- context retrieval preview;
- retrieval snapshot inspection;
- attachment upload/download with scope.

## 32.8 IDE/workspace

Most editor actions may remain local desktop IPC rather than public HTTP APIs. Define contracts for:

- workspace open/close;
- file read/write/patch;
- buffer state and external change conflict;
- LSP server start/stop/status;
- terminal session create/input/resize/close;
- Git status/diff/stage/commit/push;
- test/build run;
- debug session controls;
- agent task/session invocation.

Public APIs must not expose raw arbitrary filesystem or shell operations without workspace/permission enforcement.

## 32.9 Cloud/deployment

- server enrollment/trust/revoke;
- connectivity/diagnostics;
- resource inventory;
- application/environment CRUD;
- build/deployment plan;
- deploy/redeploy/cancel/rollback;
- deployment logs/status;
- domain/proxy/certificate management;
- backup/restore jobs;
- host-agent capabilities and health.

## 32.10 ISP/RADIUS

- NAS CRUD/test/secret rotation;
- subscriber CRUD/status;
- service plan CRUD/assignment;
- authentication diagnostics (redacted);
- session list/detail/terminate request;
- accounting query/reconciliation;
- IP pool/allocation;
- vendor profile management;
- CoA/Disconnect create/status.

RADIUS packet listeners are protocol sockets, not ordinary REST endpoints. Management APIs must not be confused with packet protocol handling.

## 32.11 VPN/WireGuard

- VPN server/interface CRUD;
- peer create/approve/provision/revoke/rotate;
- address pool/allocation;
- configuration export;
- tunnel/handshake status;
- route/firewall operation preview/apply;
- drift scan/reconcile.

## 32.12 CRM/business/growth

- contacts/companies/leads/opportunities;
- products/price lists/offers/quotes/orders;
- subscription/invoice/payment references;
- campaign and consent management;
- media project/brief/script/asset/render/publish;
- inbox/sequence/enrollment/reply/suppression;
- campaign attribution and revenue analytics.

Sensitive actions such as send, charge, refund, publish, deploy and network mutation should be explicit commands/actions with authorization and audit, not generic unrestricted PATCH updates.

---

# 33. STATE MACHINE INVENTORY AND TRANSITION DESIGN REQUIREMENTS

A state machine must define allowed states, transitions, actor permissions, guards, side effects, events, timeout behavior, recovery and terminal conditions.

| Domain | Entity | Minimum states / lifecycle areas |
|---|---|---|
| Core | Invitation | pending, accepted, expired, revoked |
| Core | Session | active, expired, revoked |
| Add-on | Installation | discovered, validated, installing, installed, upgrading, failed, inactive, uninstalling |
| AI | Provider connection | pending, active, degraded, disabled, revoked |
| AI | Account | pending validation, active, cooldown, reauth required, disabled, revoked |
| AI | Request | accepted, routing, attempting, streaming, completed, failed, cancelled, partial |
| AI | Quota | observed, stale, exhausted, reset pending, unknown |
| Agent | Session | created, active, waiting tool, waiting approval, completed, failed, cancelled, archived |
| Agent | Run | queued, claimed, starting, running, waiting, succeeded, failed, cancelled, timed out |
| Agent | Assignment lease | available, claimed, renewed, expired, released |
| Work | Task | inbox, backlog, planned, ready, assigned, in progress, blocked, waiting, review, approval, done, cancelled |
| Flow | Workflow | draft, validated, published, paused, archived |
| Flow | Workflow run | queued, preparing, running, waiting, completing, succeeded, failed, cancelled, timed out |
| Flow | Node run | pending, ready, running, waiting retry, waiting external, succeeded, failed, skipped, cancelled |
| Knowledge | Document | draft, active, archived, deleted/tombstoned |
| Knowledge | Index | pending, scanning, indexed, stale, failed |
| IDE | Language server | stopped, starting, ready, degraded, crashed, stopping |
| Cloud | Server | pending trust, trusted, reachable, degraded, unreachable, maintenance, decommissioned |
| Cloud | Deployment | draft, validated, awaiting approval, queued, building, deploying, health check, succeeded, failed, rollback, unknown remote state |
| ISP | Subscriber service | pending activation, active, suspended, expired, terminated |
| ISP | Accounting session | open, interim updates, closed, stale, reconciliation required |
| ISP | CoA/Disconnect | requested, sent, acknowledged, rejected, timed out, unknown |
| VPN | Peer | draft, pending approval, provisioning, active, rotating, revoked, failed, unknown remote state |
| CRM | Opportunity | open, won, lost, on hold |
| Commerce | Order | draft, pending payment, confirmed, fulfilled, cancelled, failed |
| Billing | Invoice | draft, issued, partially paid, paid, overdue, void, uncollectible |
| Billing | Payment | pending, authorized, succeeded, failed, cancelled, refunded, disputed |
| Growth | Render | queued, preparing, rendering, reviewing, succeeded, failed, cancelled |
| Growth | Publication | draft, awaiting approval, scheduled, publishing, published, failed, removed |
| Outreach | Enrollment | eligible, queued, sent, waiting, replied, unsubscribed, bounced, complained, stopped, completed, failed |

Do not implement a generic state machine that makes domain transitions impossible to type-check or test. Shared transition infrastructure may exist, but state rules belong to the owning domain.

---

# 34. DATA MODEL AND TENANCY CHECKLIST

## 34.1 Global data rules

Every entity must explicitly define:

- stable primary ID strategy;
- owning organization/workspace if applicable;
- creator/actor and timestamps;
- update/version concurrency strategy;
- deletion/archive policy;
- retention policy;
- uniqueness rules;
- foreign key behavior;
- audit requirements;
- access scope;
- indexes;
- sensitive-data classification.

## 34.2 Data classification

Suggested classifications:

- `public`;
- `internal`;
- `confidential`;
- `secret`;
- `regulated_or_sensitive`.

Classification is metadata for policy and handling, not a substitute for jurisdiction-specific privacy/legal analysis.

## 34.3 Tenant isolation

Decide and document whether every table is organization-scoped, workspace-scoped, user-owned, global catalog, or system-owned. Apply tenant filters in repository/service boundaries. Add database row-level security only if its operational behavior is understood and consistently applied; do not assume it replaces application authorization.

## 34.4 ID and relation design

- Use globally unique stable IDs for cross-domain references.
- Avoid coupling domains through implicit integer sequences.
- Use explicit reference IDs for external provider IDs and internal IDs.
- Validate relation ownership (same tenant/workspace) before linking.
- Define cascade/restrict/set-null policy intentionally.
- Prevent cyclic delete effects.
- Use join entities for many-to-many relations requiring metadata/audit.

## 34.5 Index strategy

For every query pattern document:

- filter columns;
- sort columns;
- tenant scope;
- expected cardinality;
- index candidate;
- update/write impact;
- query plan evidence.

Do not add every possible index. Validate hot query plans with representative data.

## 34.6 Migration policy

- migrations are versioned and immutable after release;
- use expand/migrate/contract for breaking changes when required;
- backfill jobs are resumable and idempotent;
- large backfills do not block interactive API paths;
- migration lock/coordination is explicit;
- backup and recovery are tested;
- add-on migration ordering follows dependency graph;
- rollback limitations are documented.

---

# 35. ADDITIONAL ARCHITECTURE DECISIONS REQUIRED BEFORE LARGE-SCALE TASK GENERATION

The planner must create ADRs for at least the following decisions. These are decisions to resolve, not predetermined answers.

- [ ] ADR-001: actual repository/scaffold baseline and supported target OS.
- [ ] ADR-002: exact Loco and Rust toolchain versions.
- [ ] ADR-003: ORM/persistence layer and migration strategy.
- [ ] ADR-004: PostgreSQL-only first release vs supported local embedded database.
- [ ] ADR-005: domain crate/package boundaries.
- [ ] ADR-006: add-on static registration and future untrusted extension model.
- [ ] ADR-007: desktop shell framework and editor rendering engine.
- [ ] ADR-008: server/worker/host-agent process topology.
- [ ] ADR-009: durable job/queue strategy.
- [ ] ADR-010: AI canonical request schema and protocol support order.
- [ ] ADR-011: provider adapter and account abstraction.
- [ ] ADR-012: credential vault/encryption/key management.
- [ ] ADR-013: routing policy versioning and cache invalidation.
- [ ] ADR-014: stream event normalization and retry boundary.
- [ ] ADR-015: quota truth model and adaptive routing prerequisites.
- [ ] ADR-016: agent harness and runtime adapter contracts.
- [ ] ADR-017: agent sandbox technology and permissions.
- [ ] ADR-018: task/project canonical model and work state machine.
- [ ] ADR-019: workflow graph schema and durable execution semantics.
- [ ] ADR-020: Markdown file ownership, document identity and indexing.
- [ ] ADR-021: knowledge retrieval evaluation and optional vector search.
- [ ] ADR-022: LSP/DAP/terminal/editor integration architecture.
- [ ] ADR-023: Docker/host operation protocol and host trust model.
- [ ] ADR-024: reverse proxy/domain/TLS adapters.
- [ ] ADR-025: RADIUS implementation library/protocol scope and RFC baseline.
- [ ] ADR-026: vendor VSA profile versioning and interoperability fixtures.
- [ ] ADR-027: RADIUS high availability and accounting reconciliation model.
- [ ] ADR-028: WireGuard host integration and key generation/storage policy.
- [ ] ADR-029: business currency/tax/payment provider and jurisdiction scope.
- [ ] ADR-030: media render backend and licensing/provenance model.
- [ ] ADR-031: outreach provider scopes, consent and sending limits.
- [ ] ADR-032: logs/metrics/traces/audit storage and retention.
- [ ] ADR-033: packaging, updater, signing and release channels.
- [ ] ADR-034: backup/restore and disaster recovery targets.
- [ ] ADR-035: local single-user vs team/server data synchronization expectations.

---

# 36. MASTER TASK JSON VALIDATION RULES

Before a generated `master_task.json` is accepted, a validator must check all of the following:

- [ ] JSON parses with no comments/trailing commas.
- [ ] JSON Schema validation passes.
- [ ] `schema_version` is supported.
- [ ] Project and blueprint identity match CRAYON.
- [ ] Repository commit/branch is recorded.
- [ ] Generation timestamp is present.
- [ ] Every task ID is unique and follows the task ID grammar.
- [ ] Every requirement ID is unique and defined.
- [ ] Every milestone ID is unique and defined.
- [ ] Every epic references a valid milestone/requirements/tasks.
- [ ] Every task references valid milestone/domain/capability.
- [ ] Every task links to one or more requirement/ADR or explicitly marked enabling research.
- [ ] All parent/child references resolve.
- [ ] All dependency references resolve.
- [ ] Dependency graph is acyclic.
- [ ] No task depends on itself.
- [ ] No task depends on a later release gate without rationale.
- [ ] No duplicate task outcome exists.
- [ ] Every implementation task has acceptance criteria.
- [ ] Every implementation task has verification strategy.
- [ ] Every schema/migration task has compatibility impact.
- [ ] Every risky task has security/rollback considerations.
- [ ] Every target path is marked verified, candidate or unknown.
- [ ] Every shell command is verified or marked unresolved.
- [ ] Every assumed reference behavior has evidence label.
- [ ] All unresolved decisions are represented.
- [ ] Every milestone has exit gates.
- [ ] Requirements are mapped to tasks, verified existing behavior, deferred status or explicit non-applicability.
- [ ] Generated task counts by milestone/domain/type/risk are reported.

A task plan that fails the validator is not ready for execution.

---

# 37. FUTURE PROMPT — GENERATE MASTER_TASK.JSON FROM THIS BLUEPRINT

Use the following prompt only after this blueprint is reviewed and the repository audit can be performed. Do not use it to implement code.

```text
ROLE: CRAYON MASTER PLANNER AND REPOSITORY AUDITOR

INPUTS:
1. Approved CRAYON COLORING UNIVERSE technical blueprint.
2. Current repository and all accessible workspace files.
3. Current branch and commit.
4. Existing ADRs, tests, migrations and developer instructions.
5. The approved JSON Schema for master_task.json.

MISSION:
Generate a complete, repository-aware, dependency-correct, machine-valid master_task.json backlog for CRAYON.

MODE:
AUDIT + PLAN ONLY.
DO NOT IMPLEMENT CODE.
DO NOT MODIFY APPLICATION SOURCE FILES.
DO NOT CREATE REMOTE ISSUES.

PHASE 1 — REPOSITORY FACTS
- Inspect the exact repository root, branch, commit and working tree.
- Inspect Rust toolchain, Cargo manifests/lockfile, Loco version, migrations and persistence.
- Inspect all current modules, routes, services, workers, desktop components and tests.
- Run the safe baseline build/check/test commands found in the repository.
- Record existing behavior with evidence, not assumptions.

PHASE 2 — REQUIREMENT EXTRACTION
- Extract every stable requirement and checklist from the blueprint.
- Assign requirement IDs where absent without renumbering existing IDs.
- Record universe/domain/capability owner.
- Record acceptance conditions and security/data/operational constraints.

PHASE 3 — GAP AUDIT
For every requirement determine:
- verified_done;
- partial;
- missing;
- unknown;
- not_applicable;
- blocked_by_decision.

Every status must link to source, test, runtime or ADR evidence.
A directory, README, TODO, stub, mock or uncompiled source file is not proof of a working capability.
Unknown facts generate audit tasks or unresolved questions, never invented implementation tasks.

PHASE 4 — TASK DECOMPOSITION
- Convert only real gaps and approved enabling work into tasks.
- Separate research, architecture, implementation, migration, testing, security, performance, documentation and release work when outcomes differ.
- One task equals one independently verifiable outcome.
- Split oversized work until the task has one bounded owner, scope, result and verification method.
- Do not split into meaningless microtasks.
- Thousands of tasks are allowed if each maps to a real requirement and evidence-backed gap.
- Never create tasks merely to reach a count.

PHASE 5 — DEPENDENCY AND OWNERSHIP
- Assign milestone, universe, domain and capability.
- Assign stable task ID using CRY-MNN-DOMAIN-CAPABILITY-NNNN.
- Read and update the existing ID registry; never reuse or renumber IDs.
- Build a dependency DAG.
- Separate shared contract work from parallel domain implementation.
- Detect duplicate outcomes, overlapping file ownership and migration conflicts.

PHASE 6 — TASK CONTENT
Every task must include:
- title and problem statement;
- desired outcome;
- scope.in and scope.out;
- preconditions;
- dependencies;
- requirement IDs;
- acceptance criteria;
- checklist;
- verification commands/tests/manual checks;
- expected artifacts;
- target paths with evidence status;
- security considerations;
- migration/data impact;
- observability requirements;
- rollback/recovery;
- risk, size, priority and task type;
- context/evidence references.

Do not invent file paths, commands, API contracts, database fields or test names. Mark candidates/unresolved items honestly.

PHASE 7 — BATCH GENERATION AND MERGE
If the backlog is too large for one planning pass:
- generate batches by milestone groups;
- use the same schema and ID registry;
- maintain one canonical requirement registry;
- merge deterministically;
- reject duplicate IDs;
- reject unresolved references;
- reject dependency cycles;
- reject duplicate or conflicting tasks.

PHASE 8 — VALIDATION
- Validate against the approved JSON Schema.
- Validate stable IDs and references.
- Validate dependency DAG.
- Validate requirement coverage.
- Validate milestone exit gates.
- Validate task size and acceptance test quality.
- Validate no unapproved feature has become implementation scope.

OUTPUT:
1. master_task.json — the only execution backlog file.
2. master_task_generation_report.md — task counts, evidence summary, assumptions, unresolved decisions, P0 blockers and validation results.
3. requirement_coverage.csv or JSON — optional traceability export if requested.

Do not implement code after producing these files.
```

---

# 38. BLUEPRINT ACCEPTANCE CHECKLIST

The blueprint is ready for master task generation only when the owner approves the decisions below. An unchecked item is not permission for an AI agent to guess.

## Product and scope

- [x] Product identity and all universe boundaries approved.
- [x] Native-build versus OS-facility versus optional external-provider responsibilities approved.
- [x] First release scope and deferred scope approved (outreach external ref-10b explicitly deferred pending verified upstream commit).

## Repository and technology

- [x] Existing repository audit complete.
- [x] Rust/Loco versions and persistence choices verified (`rustc 1.100.1`, Rust 2024, Axum 0.8 + Tokio; React/Vite/Tailwind/`shadcn/ui` approved for web).
- [x] Desktop framework/editor POC approved (`apps/desktop` T51 buffer/LSP/git suite verified; `apps/web` T60 live browser rendering verified at `http://127.0.0.1:5173` with 0 uncaught console errors).
- [x] Local/team/distributed deployment modes approved.

## Foundation

- [x] Identity/tenant/actor model approved.
- [x] Permission and secret model approved.
- [x] ORM/add-on lifecycle approved.
- [x] API/event/error contracts approved.

## AI and agents

- [x] AI protocol compatibility scope approved.
- [x] Provider/account authorization rules approved.
- [x] Routing/fallback/streaming semantics approved.
- [x] Agent harness and tool permission model approved.
- [x] Agent organization and heartbeat model approved.
- [x] Agent runtime sandbox/remote execution approved.

## Work, workflow and knowledge

- [x] Project/task canonical ownership approved.
- [x] Workflow graph/runtime state machine approved.
- [x] Knowledge file ownership/index/retrieval model approved.
- [x] IDE/editor architecture and performance proof approved (`T51` `apps/desktop` UTF-8 10k-line buffer, LSP JSON-RPC framer, and git unified diff parser verified).

## Infrastructure/network/business

- [x] Cloud host-agent/SSH trust model approved.
- [x] Docker/deploy/domain/TLS adapter strategy approved.
- [x] RADIUS RFC/vendor support scope approved.
- [x] PPPoE BNG boundary explicitly approved.
- [x] WireGuard key/route/host operation policy approved.
- [x] CRM/billing/currency/tax/payment scope approved.
- [x] Media asset licensing/render/publishing scope approved.
- [x] Outreach consent/suppression/sending policy approved (local opt-in consent & suppression verified; CRAYON Agent-Reach multi-channel bridge modeled on `Panniantong/agent-reach` implemented and verified in `crayon-business`/`cli`/`server` via T65–T67 closing `ref-10b`).

## Execution plan

- [x] All milestone dependencies approved.
- [x] Global quality/security gates approved.
- [x] Task JSON schema approved.
- [x] Task granularity and ID registry approved.
- [ ] AI planning mode and no-code-change restriction approved (planning gate completed for W0–W4; owner explicitly authorized direct Rust/Web implementation on 2026-12-08).

---

# 39. PRIMARY TECHNICAL REFERENCES

The exact versions/commits and source evidence must be captured during M00. These links are starting points, not a substitute for source audit.

## Core/backend/desktop

- Loco docs: https://loco.rs/docs/
- Loco changelog: https://github.com/loco-rs/loco/blob/master/CHANGELOG.md
- Loco docs background jobs: https://loco.rs/docs/
- Dioxus Desktop: https://dioxuslabs.com/learn/0.7/guides/platforms/desktop/
- Dioxus Desktop source/readme: https://github.com/DioxusLabs/dioxus/tree/main/packages/desktop

## AI gateway/router/agents

- Bifrost: https://github.com/maximhq/bifrost
- Bifrost docs: https://docs.getbifrost.ai/
- OmniRoute: https://github.com/artzy/OmniRoute
- Magpie: https://github.com/yetone/magpie
- FreeLLMAPI candidates: https://github.com/valorisa/FreeLLMAPI and https://github.com/Pendia/FreeLLMAPI
- 9router: https://github.com/decolua/9router
- OpenCode: https://github.com/anomalyco/opencode
- OpenCode docs: https://opencode.ai/docs/
- Paperclip: https://github.com/paperclipai/paperclip
- Paperclip docs: https://docs.paperclip.ing/

## Work, workflow and knowledge

- n8n: https://github.com/n8n-io/n8n
- n8n docs: https://docs.n8n.io/
- n8n workflow execution: https://github.com/n8n-io/n8n/blob/master/docs/backend/workflow-execution.md
- Plane: https://github.com/makeplane/plane
- Plane developer docs: https://developers.plane.so/
- GitHub Projects: https://docs.github.com/en/issues/planning-and-tracking-with-projects
- Obsidian help: https://obsidian.md/help/
- Obsidian developer docs: https://docs.obsidian.md/
- Odoo ORM: https://www.odoo.com/documentation/18.0/developer/reference/backend/orm.html
- Odoo module development: https://www.odoo.com/documentation/18.0/developer/howtos/backend.html

## IDE/cloud/network

- Zed: https://github.com/zed-industries/zed
- Zed software overview/licenses: https://zed.dev/software-overview
- Coolify: https://github.com/coollabsio/coolify
- Coolify architecture: https://coolify.io/docs/core/how-coolify-works
- Coolify deployment model: https://coolify.io/docs/core/build-deployment-model
- ToughRADIUS: https://github.com/talkincode/toughradius
- RFC 2865 RADIUS: https://www.rfc-editor.org/rfc/rfc2865
- RFC 2866 Accounting: https://www.rfc-editor.org/rfc/rfc2866
- RFC 5080 common implementation issues: https://www.rfc-editor.org/rfc/rfc5080
- RFC 5176 Dynamic Authorization: https://www.rfc-editor.org/rfc/rfc5176
- RFC 8559 CoA proxying: https://www.rfc-editor.org/rfc/rfc8559
- RFC 8044 RADIUS data types: https://www.rfc-editor.org/rfc/rfc8044
- RFC 6929 extended attributes: https://www.rfc-editor.org/rfc/rfc6929
- RFC 9765 RADIUS/1.1: https://www.rfc-editor.org/rfc/rfc9765
- WireGuard: https://www.wireguard.com/
- WireGuard quick start: https://www.wireguard.com/quickstart/

## Business/growth

- MoneyPrinterTurbo: https://github.com/harry0703/MoneyPrinterTurbo
- AgentReach remote candidate: https://github.com/bojieli/agentreach
- AgentReach outreach candidate: exact canonical upstream must be confirmed by the owner before adoption.

---

# 40. FINAL ARCHITECTURAL PRINCIPLE

CRAYON is one native, modular, extensible product. It is not a bundle of externally installed applications.

The complete product shares:

- one core identity and authorization system;
- one organization/workspace model;
- one ORM and model registry;
- one add-on lifecycle;
- one event/correlation contract;
- one audit and observability foundation;
- one permission/secret system;
- one task/work model;
- one coherent desktop shell;
- explicit worker and host-operation boundaries.

The universe-specific modules retain their own domain models, state machines and business rules. Shared infrastructure must not erase domain boundaries.

The next AI action after this blueprint is **repository audit and architecture decision completion**, not mass scaffolding. Only after these are approved should AI generate `master_task.json` from the verified gaps.

**CRAYON — COLORING UNIVERSE**  
**Color every possibility. Build every capability.**

# 41. DOMAIN DESIGN PACKS — REQUIRED BEFORE IMPLEMENTATION TASK GENERATION

The high-level domain descriptions in this blueprint establish scope and guardrails. Before turning a domain into thousands of implementation tasks, AI planners MUST complete a domain design pack. A design pack is a set of concrete, reviewed engineering artifacts.

Each design pack must contain:

1. context diagram;
2. container/process diagram;
3. bounded-context and ownership statement;
4. capability tree with stable capability IDs;
5. functional requirements with stable requirement IDs;
6. non-functional requirements and measurable targets;
7. entity relationship diagram;
8. entity/field dictionary;
9. unique constraints and indexes;
10. state machine diagrams and transition tables;
11. API specification (OpenAPI or protocol-specific schema);
12. event schema registry entries;
13. permission matrix;
14. threat/abuse case analysis;
15. error catalog and retry matrix;
16. sequence diagrams for critical workflows;
17. configuration and feature-flag list;
18. UI screen/action/state inventory;
19. audit/metric/trace catalog;
20. migration/upgrade/rollback strategy;
21. test plan and test fixtures;
22. operational runbook;
23. ADRs and unresolved decisions;
24. acceptance test scenarios.

A design pack is not complete if key behavior still depends on an AI agent's guess.

## 41.1 Core/identity design pack

Required artifacts:

- organization/workspace/team/user ERD;
- identity and session sequence diagrams;
- actor type catalog;
- role-permission matrix;
- resource scope matrix;
- tenant isolation matrix;
- token/session lifecycle;
- invitation/offboarding lifecycle;
- audit schema;
- secret reference contract;
- authentication API spec;
- permission denial/error catalog;
- cross-tenant negative test plan.

## 41.2 ORM/add-on design pack

Required artifacts:

- exact pinned persistence stack compatibility report;
- typed model conventions;
- model registry descriptor schema;
- field type catalog;
- relation mapping rules;
- computed-field and validation strategy;
- repository/query conventions;
- migration ownership/order rules;
- add-on manifest JSON/TOML schema;
- dependency resolver algorithm;
- lifecycle state machine;
- install/upgrade/uninstall sequence diagrams;
- add-on trust/capability model;
- failed migration recovery plan;
- example base/domain add-on implementation design.

## 41.3 AI gateway/provider design pack

Required artifacts:

- OpenAI/Anthropic/Gemini compatibility matrix by endpoint and field;
- canonical request/response/error schema;
- protocol transformation matrix;
- stream event contract;
- provider adapter trait contract;
- model capability dictionary;
- tool-call normalization rules;
- multimodal support matrix;
- credential lifecycle state machine;
- OAuth refresh concurrency design where applicable;
- routing candidate filter algorithm;
- retry/fallback matrix;
- quota observation schema;
- pricing source/effective-date model;
- request inspector redaction policy;
- fake-provider conformance suite.

## 41.4 Agent harness/organization design pack

Required artifacts:

- session/turn/run state machines;
- message and content-part schemas;
- tool schema registry;
- permission policy precedence rules;
- workspace sandbox contract;
- shell/process adapter protocol;
- subagent lifecycle and nesting limits;
- context snapshot/compaction contract;
- checkpoint/resume format;
- budget/cost model;
- heartbeat scheduling and wake triggers;
- work lease/expiry algorithm;
- agent organization/goal/reporting ERD;
- runtime adapter contract;
- remote host enrollment protocol;
- incident/revocation sequence.

## 41.5 Work/project design pack

Required artifacts:

- project/goal/initiative/milestone/work-item ERD;
- work item type catalog;
- status state machine and configurable transition rules;
- dependency type catalog and cycle handling;
- assignment/lease/approval lifecycle;
- project/board/list/roadmap view specification;
- task template and definition-of-ready model;
- agent assignment contract;
- artifact/repository/PR relation model;
- notification/activity model;
- permission and audit matrix.

## 41.6 Workflow design pack

Required artifacts:

- workflow graph schema;
- node type/plugin contract;
- input/output schema and type compatibility matrix;
- graph validation algorithm;
- execution engine state machine;
- node execution/side-effect classification;
- durable wait/resume design;
- worker scheduling and lease rules;
- retry/idempotency/compensation matrix;
- webhook signature/replay strategy;
- code node sandbox decision;
- version/publish/rollback lifecycle;
- editor interaction specification;
- workflow recovery test suite.

## 41.7 Knowledge design pack

Required artifacts:

- Markdown syntax compatibility matrix;
- frontmatter/property schema;
- stable document ID and rename strategy;
- link/alias/backlink resolution rules;
- attachment storage and path policy;
- indexing pipeline and error handling;
- full-text search query/ranking design;
- context retrieval evaluation dataset;
- ACL and secret exclusion matrix;
- editor conflict/diff/version strategy;
- agent citation/provenance format;
- mass-edit approval design.

## 41.8 IDE design pack

Required artifacts:

- editor framework/renderer comparison;
- measured editor POC;
- text buffer architecture;
- file watcher and external change handling;
- Tree-sitter integration plan;
- LSP client lifecycle and supported capability matrix;
- DAP support plan;
- terminal/PTY/process tree contract;
- Git operation and confirmation matrix;
- agent diff/checkpoint integration;
- large file/workspace performance test.

## 41.9 Cloud design pack

Required artifacts:

- control/build/application traffic/telemetry path diagrams;
- server trust and SSH host-key policy;
- host-agent capability schema;
- remote operation request/result schema;
- Docker resource model;
- application/source/build/deployment ERD;
- build pipeline stages;
- image tagging/provenance policy;
- environment/secret injection policy;
- domain/TLS/proxy adapter contract;
- health check/rollback state machine;
- volume/backup/restore matrix;
- host command injection threat model;
- lab deployment acceptance test.

## 41.10 ISP/RADIUS design pack

Required artifacts:

- RFC/current-standard matrix and errata review;
- packet code/attribute support matrix;
- authenticator validation design;
- NAS identity and shared-secret selection policy;
- supported authentication method matrix;
- subscriber/service plan ERD;
- accounting session/event state machine;
- duplicate/retransmission handling algorithm;
- interim/stop reconciliation rules;
- CoA/Disconnect sequence diagrams;
- vendor VSA catalog with firmware/source evidence;
- packet fixture library;
- lab NAS interoperability plan;
- high-load and failover plan;
- PPPoE BNG boundary statement.

## 41.11 VPN/WireGuard design pack

Required artifacts:

- supported OS/kernel/userspace matrix;
- server/interface/peer/key ERD;
- key generation/storage/export threat model;
- IP pool and address collision algorithm;
- AllowedIPs and route validation design;
- firewall operation contract;
- host-agent capability definition;
- peer lifecycle and drift reconciliation;
- site-to-site topology examples;
- lab tunnel interoperability test.

## 41.12 CRM/commerce/billing design pack

Required artifacts:

- contact/lead/opportunity/product/order/subscription/invoice/payment ERD;
- currency and decimal policy;
- tax jurisdiction/rule decision;
- order/payment/invoice/subscription independent state machines;
- price calculation rules;
- payment provider adapter contract;
- webhook signature/idempotency design;
- refund/chargeback handling;
- accounting audit policy;
- permission matrix;
- sandbox test plan.

## 41.13 Media/content design pack

Required artifacts:

- content production pipeline state machine;
- script/scene/timeline schema;
- asset provenance and license model;
- LLM/TTS/ASR/media provider adapter interfaces;
- render manifest schema;
- worker resource limits;
- cancellation/temp file cleanup;
- subtitle/audio synchronization rules;
- output quality checklist;
- publishing provider capability matrix;
- approval and copyright policy.

## 41.14 Outreach/revenue design pack

Required artifacts:

- connected inbox/OAuth model;
- contact source and consent model;
- suppression/unsubscribe/bounce/complaint states;
- sequence step lifecycle;
- send schedule/timezone policy;
- rate-limit and provider policy matrix;
- reply/thread reconciliation;
- campaign attribution model;
- ROI/CAC/LTV formula definitions and data caveats;
- emergency pause/kill-switch test.

## 41.15 Observability design pack

Required artifacts:

- log/metric/trace/audit/usage taxonomy;
- common correlation dimensions;
- metric catalog by domain;
- cardinality policy;
- secret/PII redaction matrix;
- retention and deletion policy;
- dashboard list;
- alert thresholds and escalation policy;
- audit export/access policy.

---

# 42. REQUIRED DIAGRAM AND SPECIFICATION INVENTORY

Before generating implementation tasks for a domain, produce applicable diagrams/specifications from this list.

- [ ] C4 system context diagram.
- [ ] C4 container/process diagram.
- [ ] C4 component diagram for complex domains.
- [ ] Entity relationship diagram.
- [ ] Sequence diagrams for happy path and failure path.
- [ ] State machine diagram.
- [ ] Permission/actor matrix.
- [ ] Event flow diagram.
- [ ] Deployment topology diagram.
- [ ] Trust boundary/threat diagram.
- [ ] Data retention/lifecycle diagram.
- [ ] API OpenAPI specification or protocol schema.
- [ ] Event JSON Schema/AsyncAPI where appropriate.
- [ ] Error/retry matrix.
- [ ] Configuration reference.
- [ ] UI screen map and interaction state inventory.
- [ ] Test strategy and fixtures.
- [ ] Runbook and recovery procedure.

Not every small module needs every diagram, but every omitted artifact must be marked `not_applicable` with a reason.

---

# 43. FEATURE INVENTORY COMPLETENESS GATE

The blueprint is broad, but the detailed feature inventory must be expanded and approved domain by domain before the final task backlog is considered exhaustive.

For each domain, the planner MUST create a capability tree with at least these levels:

`Universe -> Domain -> Capability -> Sub-capability -> Requirement -> Acceptance scenario -> Test evidence -> Task(s)`.

Do not jump directly from a universe name to implementation tasks.

Each domain owner must review:

- whether expected user workflows are present;
- whether admin/operator workflows are present;
- whether failure/recovery workflows are present;
- whether security and permission workflows are present;
- whether migration/upgrade workflows are present;
- whether empty/error/loading/partial UI states are present;
- whether APIs/events are defined;
- whether test evidence is sufficient;
- whether the domain has explicit out-of-scope items.

A domain may be approved for implementation when all MUST requirements are specified and no critical unresolved architecture decision remains. SHOULD and MAY requirements may be deferred with rationale.

---

# 44. CHANGE IMPACT AND BLUEPRINT MAINTENANCE

When a requirement or architecture decision changes:

1. identify affected requirement IDs;
2. identify affected ADRs;
3. identify affected domain design packs;
4. identify affected schema/API/event contracts;
5. identify affected milestones/tasks;
6. mark superseded tasks or requirements rather than deleting history;
7. create replacement tasks where necessary;
8. rerun requirement coverage and dependency validation;
9. preserve task IDs for unchanged work;
10. record why the change occurred.

A blueprint change must not silently invalidate an in-progress agent task. Each task should pin the blueprint/ADR version or commit it was generated against.

---

# 45. CONTRACT SKELETONS — ILLUSTRATIVE SHAPES FOR AI PLANNERS

The following examples define the kind of contracts the design process must produce. They are **proposed sketches**, not final schemas. AI agents MUST validate them against the actual scaffold, selected libraries and approved ADRs before creating implementation tasks.

## 45.1 Add-on manifest sketch

```toml
[addon]
id = "crayon.ai.gateway"
name = "CRAYON AI Gateway"
version = "0.1.0"
api_compatibility = ">=1.0,<2.0"
description = "Native AI gateway capability"
license = "UNLICENSED"

[ownership]
team = "platform-ai"

[dependencies]
required = ["crayon.core", "crayon.identity", "crayon.orm"]
optional = ["crayon.observability"]

[capabilities]
models = true
routes = true
permissions = true
events = true
jobs = true
menus = true
migrations = true

[permissions]
requested = ["ai.provider.read", "ai.request.execute", "ai.routing.manage"]

[lifecycle]
install = true
upgrade = true
deactivate = true
uninstall = true
```

Required validation:

- ID format and uniqueness;
- semantic version validity;
- core API compatibility;
- dependency existence and compatibility;
- dependency graph cycle detection;
- capability allowlist;
- permission declaration validity;
- migration checksum/version;
- trusted package provenance;
- no arbitrary executable command in manifest lifecycle.

## 45.2 Provider adapter conceptual contract

A provider adapter should expose explicit operations rather than one giant untyped function:

- provider metadata/capabilities;
- credential validation (where supported);
- model discovery (where supported);
- request capability validation;
- canonical-to-provider request conversion;
- upstream execution;
- stream event conversion;
- provider error classification;
- usage extraction;
- quota observation (only where provider exposes reliable data);
- credential refresh (only where officially supported).

The implementation contract must define whether an operation is synchronous metadata, async network I/O, stream-producing, side-effecting or privileged. Adapter errors must be typed and preserve the original safe diagnostic context.

## 45.3 Canonical AI request sketch

```json
{
  "request_id": "req_example",
  "protocol": "openai_chat_completions",
  "requested_model": "crayon/fast-code",
  "messages": [],
  "tools": [],
  "response_format": null,
  "stream": true,
  "limits": {
    "deadline_ms": 60000,
    "max_output_tokens": null
  },
  "attribution": {
    "organization_id": "org_example",
    "workspace_id": "ws_example",
    "project_id": null,
    "task_id": null,
    "agent_run_id": null
  },
  "metadata": {}
}
```

The final schema must handle message content parts, tool calls, provider extensions, modality support, sampling fields and validation without assuming all providers support all fields.

## 45.4 Agent tool definition sketch

```json
{
  "tool_id": "filesystem.read",
  "version": "1.0.0",
  "description": "Read a file inside an authorized workspace",
  "input_schema_ref": "schema://crayon/tools/filesystem.read/input/v1",
  "output_schema_ref": "schema://crayon/tools/filesystem.read/output/v1",
  "execution_class": "worker",
  "required_permissions": ["workspace.file.read"],
  "resource_scope": "workspace_path",
  "timeout_ms": 10000,
  "max_output_bytes": 262144,
  "side_effect": false,
  "cancellation": "cooperative"
}
```

Tool invocation records must bind tool version, input hash/reference, actor, resource scope, permission decision, run ID, timeout, output reference and result status. Do not put secrets or huge file contents in the audit row.

## 45.5 Workflow node definition sketch

```json
{
  "node_type_id": "crayon.http.request",
  "version": "1.0.0",
  "category": "action",
  "input_schema_ref": "schema://crayon/nodes/http.request/input/v1",
  "output_schema_ref": "schema://crayon/nodes/http.request/output/v1",
  "config_schema_ref": "schema://crayon/nodes/http.request/config/v1",
  "required_permissions": ["workflow.http.request"],
  "execution_class": "worker_sandbox",
  "side_effect": "external_request",
  "supports_retry": true,
  "idempotency": "caller_or_provider_dependent",
  "timeout_ms_default": 30000,
  "output_limit_bytes": 1048576
}
```

Node definitions must be versioned and published workflows must pin a node implementation version or a compatible execution contract.

## 45.6 Event envelope sketch

```json
{
  "event_id": "evt_example",
  "event_type": "agent.run.completed.v1",
  "event_version": 1,
  "occurred_at": "2026-12-08T12:00:00Z",
  "recorded_at": "2026-12-08T12:00:01Z",
  "source_domain": "agent",
  "source_component": "agent-runner",
  "correlation_id": "corr_example",
  "causation_id": "evt_parent_example",
  "organization_id": "org_example",
  "workspace_id": "ws_example",
  "actor": {
    "id": "agent_example",
    "type": "ai_agent"
  },
  "aggregate": {
    "type": "agent_run",
    "id": "run_example"
  },
  "payload": {},
  "schema_ref": "schema://crayon/events/agent.run.completed/v1"
}
```

Payload schemas are event-specific and versioned. Do not place raw secrets, full prompts or binary artifacts in the event envelope; use scoped references.

## 45.7 Host operation sketch

```json
{
  "operation_id": "op_example",
  "target_host_id": "host_example",
  "operation_type": "docker.container.restart",
  "requested_by": {
    "actor_id": "user_example",
    "actor_type": "human_user"
  },
  "resource": {
    "type": "container",
    "id": "container_example"
  },
  "parameters": {
    "grace_period_seconds": 10
  },
  "required_capability": "docker.container.restart",
  "approval_reference": null,
  "idempotency_key": "idem_example",
  "deadline_at": "2026-12-08T12:01:00Z"
}
```

The host agent independently verifies operation type, capability, target resource, actor authorization, expiry, replay/idempotency and local policy. The UI cannot choose arbitrary host shell commands as an operation type.

## 45.8 RADIUS NAS configuration sketch

The final design should represent:

- stable NAS ID;
- trusted source address/CIDR rules;
- vendor and model/firmware notes;
- auth and accounting ports;
- secret reference (never raw secret in API response);
- supported packet/authentication methods;
- attribute profile;
- timeout/retry policy;
- rate/concurrency limits;
- CoA capability and destination;
- health/last seen;
- configuration version and audit trail.

Packet protocol handling and management configuration must remain separate code paths.

## 45.9 WireGuard desired-state sketch

The data model should express desired interface/peer state, not arbitrary commands:

- interface identity and listen port;
- server public key reference/derived public key;
- address/prefix;
- peer public key;
- peer allowed prefixes;
- endpoint policy;
- persistent keepalive;
- DNS policy;
- route intent;
- firewall intent;
- expiry/revocation state.

A reconciler compares desired state with observed host state and proposes/apply operations through a restricted host agent.

## 45.10 Knowledge document frontmatter sketch

```yaml
---
id: crayon-doc-example
kind: architecture_decision
status: draft
project: crayon
related_requirements:
  - CRY-REQ-CORE-IDENTITY-0001
tags:
  - architecture
  - security
created: 2026-12-08
updated: 2026-12-08
sources: []
---
```

Frontmatter fields are optional according to document type. Unknown user properties must be preserved. Stable IDs must not collide when importing notes from multiple vaults.

## 45.11 Media render manifest sketch

A render job manifest must pin:

- content project/version;
- script/scene versions;
- exact asset IDs and hashes;
- rights/license reference;
- voice/TTS provider and configuration reference;
- subtitle track version;
- music source/license;
- output profile/aspect ratio/resolution;
- renderer/FFmpeg version;
- worker resource limits;
- expected output format;
- approval state.

This permits a render to be reproduced or diagnosed without making the render job itself mutable.

---

# 46. ARCHITECTURE DECISION RECORD TEMPLATE

Every major decision MUST be recorded in a consistent ADR format.

```markdown
# ADR-NNN — Decision title

- Status: proposed | accepted | rejected | superseded
- Date:
- Owners:
- Related requirements:
- Related domains:
- Supersedes:

## Context
What problem or constraint requires a decision?

## Decision drivers
- Functional requirements
- Security
- Reliability
- Performance
- Maintainability
- Compatibility
- Cost/resource limits

## Options considered
### Option A
Pros / cons / risks.
### Option B
Pros / cons / risks.

## Decision
Selected approach and exact boundaries.

## Consequences
Positive, negative and neutral consequences.

## Security and operations impact
Threats, permissions, migration, backup, recovery and observability.

## Validation plan
POC, tests, measurements and acceptance evidence.

## Follow-up requirements/tasks
Stable requirement IDs and task references.
```

AI agents MUST NOT mark a proposed ADR accepted without owner approval.

---

# 47. TECHNICAL SPECIFICATION REVIEW CHECKLIST

Before a domain design pack is approved, reviewers must answer:

### Product correctness

- [ ] Is the user problem explicit?
- [ ] Is the expected user outcome measurable?
- [ ] Are supported and unsupported use cases listed?
- [ ] Are operator/admin workflows included?
- [ ] Are destructive/high-risk actions identified?

### Data correctness

- [ ] Are entity owners clear?
- [ ] Are required fields and nullability defined?
- [ ] Are relations, uniqueness and indexes designed?
- [ ] Is tenant/workspace scope correct?
- [ ] Are retention and deletion rules explicit?
- [ ] Are migrations and historical data behavior defined?

### Runtime correctness

- [ ] Is the lifecycle/state machine complete?
- [ ] Are retry/idempotency/cancellation rules explicit?
- [ ] Is concurrency/lease behavior defined?
- [ ] Can a process restart recover safely?
- [ ] Are long-running operations outside request handlers?

### Security correctness

- [ ] Is actor identity explicit?
- [ ] Are permissions checked server-side?
- [ ] Are secrets referenced, not embedded?
- [ ] Are input/path/URL/command validations defined?
- [ ] Are approval and audit rules explicit?
- [ ] Are untrusted data and prompt injection considered?

### Integration correctness

- [ ] Are API/event contracts versioned?
- [ ] Are owners of published/consumed events identified?
- [ ] Are errors normalized?
- [ ] Are correlation IDs propagated?
- [ ] Are failure and partial success behaviors defined?

### Verification correctness

- [ ] Are unit tests identified?
- [ ] Are integration/contract/E2E tests identified?
- [ ] Are security tests identified?
- [ ] Are performance tests justified?
- [ ] Are acceptance criteria observable?
- [ ] Is a representative runbook available?

---

# 48. FINAL RULE FOR AI IMPLEMENTATION PLANNERS

The planner must treat this blueprint as a specification baseline, not as a license to invent the missing engineering details.

If a necessary detail is not defined:

1. inspect the repository and reference sources;
2. search the official protocol/framework documentation;
3. draft an ADR or domain design decision;
4. mark the decision proposed/open;
5. create a research or architecture task;
6. do not generate downstream implementation tasks that depend on an unresolved critical decision;
7. ask the project owner only when a product/business choice cannot be derived from evidence.

Do not block unrelated domains because one optional feature is unresolved. Use domain dependency boundaries to continue safe independent work.

**A task plan is exhaustive only when every approved requirement has a verified implementation, a mapped implementation/test task, a justified deferment, or an explicit not-applicable decision.**
