//! CRAYON Business, Billing Ledger, Media Factory & Outreach Control (M16, M17, M18):
//! Decimal-only accounting ledger, HMAC-SHA256 webhook verification with replay window,
//! media job stages, and strict opt-in consent + suppression enforcement for outreach.

pub mod billing;
pub mod commerce;
pub mod crm;
pub mod media;
pub mod outreach;
pub mod reach;

pub use billing::{BillingLedger, LedgerDirection, LedgerEntry};
pub use commerce::verify_webhook_signature;
pub use crm::crate_name;
pub use media::{MediaJob, MediaStage};
pub use outreach::OutreachComplianceGate;
pub use reach::{
    ChannelDiagnostic, ChannelSpec, ChannelStatus, ChannelTier, ReachDoctorReport, ReachEnvelope,
    ReachInbox, ReachInboxItem, ReachRegistry,
};
