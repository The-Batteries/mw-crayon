# CRAYON Reference Provenance Ledger

- Inspection Date: `2026-12-08`
- Total Reference Entries: `21` (20 blueprint references; AgentReach split into remote coding + outreach candidate)
- Total RADIUS RFC Entries: `8`
- Unresolved References: `ref-10b-agentreach-outreach`

## Reference Inventory

| ID | Name | Status | License | Classification | Evidence |
|---|---|---|---|---|---|
| `ref-01-loco-rs` | Loco.rs | `verified` | Apache-2.0 | `protocol_or_library` | `verified_source` |
| `ref-02-dioxus-desktop` | Dioxus Desktop | `verified` | MIT OR Apache-2.0 | `protocol_or_library` | `verified_docs` |
| `ref-03-bifrost` | Bifrost | `verified` | Apache-2.0 | `optional_external_provider` | `verified_docs` |
| `ref-04-omniroute` | OmniRoute | `partially_verified` | MIT | `optional_external_provider` | `verified_docs` |
| `ref-05-magpie` | Magpie | `verified` | MIT | `optional_external_provider` | `verified_docs` |
| `ref-06-freellmapi` | FreeLLMAPI | `partially_verified` | MIT | `deferred` | `verified_docs` |
| `ref-07-9router` | 9router | `partially_verified` | MIT | `optional_external_provider` | `verified_docs` |
| `ref-08-opencode` | OpenCode | `verified` | MIT | `optional_external_provider` | `verified_docs` |
| `ref-09-paperclip` | Paperclip | `verified` | MIT | `deferred` | `verified_docs` |
| `ref-10a-agentreach-remote-coding` | AgentReach (Remote Coding Candidate) | `verified` | MIT | `optional_external_provider` | `verified_docs` |
| `ref-10b-agentreach-outreach` | AgentReach (Outreach Candidate) | `unresolved` | unknown | `deferred` | `unknown` |
| `11` | n8n | `verified` | Sustainable Use License v1.0 (SUL) + n8n Enterprise License for .ee files | `reference_architecture_only (do_not_vendor_due_to_SUL)` | `verified_docs` |
| `12` | Plane | `verified` | AGPL-3.0 (Community Edition) + Commercial/Enterprise proprietary license | `reference_architecture_only (AGPL_copyleft_boundary)` | `verified_docs` |
| `13` | GitHub Projects | `verified` | Proprietary (GitHub Terms of Service) | `external_integration_and_ux_reference` | `verified_docs` |
| `14` | Obsidian | `verified` | Proprietary (free for personal and internal business use; core app closed-source) | `ux_and_storage_pattern_reference` | `verified_docs` |
| `15` | Odoo | `verified` | LGPLv3 (Odoo Community Edition / odoo/odoo) + Odoo Enterprise Edition License v1.0 (proprietary) | `reference_architecture_only (ORM_and_ERP_pattern_reference)` | `verified_docs` |
| `16` | Zed | `verified` | Mixed crate-level/file-level: GPL-3.0-or-later (core editor & collab server), Apache-2.0 (GPUI & extension APIs), historical AGPLv3 references on server modules | `selective_library_and_architecture_reference (strict_crate_license_audit_required)` | `verified_docs` |
| `17` | Coolify | `verified` | Apache-2.0 | `approved_deployment_platform_and_reference` | `verified_docs` |
| `18` | ToughRADIUS | `verified` | MIT | `candidate_reference_and_component (MIT_Go)` | `verified_docs` |
| `19` | WireGuard | `verified` | Split: GPLv2 (Linux kernel module, wireguard-tools, WireGuardNT) + MIT (wireguard-go, Windows/macOS/iOS apps) + Apache-2.0 (Android app) | `approved_infrastructure_transport_and_reference` | `verified_docs` |
| `20` | MoneyPrinterTurbo | `verified` | MIT | `reference_pipeline_and_prototype_source (MIT_with_external_media_deps)` | `verified_docs` |

## RADIUS IETF Standards Baseline

| RFC | Title | Status | Notes |
|---|---|---|---|
| `RFC 2865` | Remote Authentication Dial In User Service (RADIUS) | `Draft Standard (Standards Track)` | Core base specification for RADIUS authentication; remains active but updated by multiple subsequent RFCs including RFC  |
| `RFC 2866` | RADIUS Accounting | `Informational` | Base specification for RADIUS accounting; remains active Informational RFC. |
| `RFC 5080` | Common Remote Authentication Dial In User Service (RADIUS) Implementation Issues and Suggested Fixes | `Proposed Standard (Standards Track)` | Addresses common RADIUS implementation bugs, retransmission, duplicate detection, and state handling. |
| `RFC 5176` | Dynamic Authorization Extensions to Remote Authentication Dial In User Service (RADIUS) | `Informational` | Defines Change-of-Authorization (CoA) and Disconnect Messages (DM). |
| `RFC 6929` | Remote Authentication Dial In User Service (RADIUS) Protocol Extensions | `Proposed Standard (Standards Track)` | Published April 2013; extends 8-bit attribute space, adds grouping and attributes longer than 253 octets. |
| `RFC 8044` | Data Types in RADIUS | `Proposed Standard (Standards Track)` | Published January 2017; formalizes IANA registries for RADIUS attribute data types. |
| `RFC 8559` | Dynamic Authorization Proxying in the Remote Authentication Dial-In User Service (RADIUS) Protocol | `Proposed Standard (Standards Track)` | Published April 2019; defines realm-based proxying for CoA and Disconnect Messages. |
| `RFC 9765` | RADIUS/1.1: Leveraging Application-Layer Protocol Negotiation (ALPN) to Remove MD5 | `Experimental` | Published April 2025; defines ALPN negotiation for RADIUS/1.1 over TLS/DTLS, removing shared secrets and all MD5-based p |
