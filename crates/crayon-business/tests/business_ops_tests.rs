//! Integration tests for crayon-business: ledger, webhook HMAC, and outreach consent.

use chrono::{Duration, Utc};
use crayon_business::{
    crate_name, verify_webhook_signature, BillingLedger, ChannelStatus, ChannelTier,
    LedgerDirection, OutreachComplianceGate, ReachInbox, ReachInboxItem, ReachRegistry,
};
use hmac::{Hmac, Mac};
use rust_decimal::Decimal;
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

#[test]
fn billing_ledger_webhook_hmac_and_outreach_suppression() {
    let mut ledger = BillingLedger::default();
    ledger
        .post_entry("tenant_1", "usd", Decimal::new(5000, 2), LedgerDirection::Credit, "inv_1")
        .unwrap();
    assert_eq!(ledger.balance("tenant_1", "USD"), Decimal::new(5000, 2));
    assert!(ledger
        .post_entry("tenant_1", "USD", Decimal::new(6000, 2), LedgerDirection::Debit, "inv_2")
        .is_err());

    let now = Utc::now();
    let body = br#"{"event":"invoice.paid"}"#;
    let mut mac = HmacSha256::new_from_slice(b"whsec_test_key").unwrap();
    mac.update(body);
    let sig = hex::encode(mac.finalize().into_bytes());
    assert!(verify_webhook_signature(b"whsec_test_key", now, now, body, &sig).is_ok());
    assert!(verify_webhook_signature(b"whsec_test_key", now - Duration::seconds(600), now, body, &sig).is_err());

    let mut outreach = OutreachComplianceGate::default();
    assert!(outreach.can_send("user@example.com").is_err());
    outreach.grant_consent("user@example.com");
    assert!(outreach.can_send("user@example.com").is_ok());
    outreach.suppress("user@example.com");
    assert!(outreach.can_send("user@example.com").is_err());
}

#[test]
fn ledger_rejects_non_positive_amount_and_tracks_entries() {
    let mut ledger = BillingLedger::default();
    assert!(ledger
        .post_entry("t", "EUR", Decimal::ZERO, LedgerDirection::Credit, "r")
        .is_err());
    assert!(ledger
        .post_entry("t", "EUR", Decimal::new(-1, 0), LedgerDirection::Credit, "r")
        .is_err());
    let e = ledger
        .post_entry("t", "eur", Decimal::new(10, 0), LedgerDirection::Credit, "r")
        .unwrap();
    assert_eq!(e.currency, "EUR");
    assert_eq!(ledger.entries().len(), 1);
    let debit = ledger
        .post_entry("t", "EUR", Decimal::new(4, 0), LedgerDirection::Debit, "d")
        .unwrap();
    assert_eq!(debit.direction, LedgerDirection::Debit);
    assert_eq!(ledger.balance("t", "eur"), Decimal::new(6, 0));
}

#[test]
fn crate_name_is_stable() {
    assert_eq!(crate_name(), "crayon-business");
}

#[test]
fn outreach_consent_is_normalized_and_reply_attribution_works() {
    let mut gate = OutreachComplianceGate::default();
    gate.grant_consent("  Person@Example.COM ");
    assert_eq!(gate.can_send("person@example.com"), Ok(()));
    gate.record_reply("camp_a");
    gate.record_reply("camp_a");
    gate.record_reply("camp_b");
    assert_eq!(gate.replies_for("camp_a"), 2);
    assert_eq!(gate.replies_for("camp_b"), 1);
    assert_eq!(gate.replies_for("missing"), 0);

    // Suppression wins and revokes consent permanently.
    gate.suppress("Person@Example.com");
    assert!(gate.can_send("person@example.com").is_err());
    gate.grant_consent("person@example.com");
    assert!(gate.can_send("person@example.com").is_err());
}

#[test]
fn reach_registry_exposes_tiered_channels() {
    let reg = ReachRegistry::with_defaults();
    let channels = reg.channels();
    assert_eq!(channels.len(), 10);
    assert_eq!(reg.get("web").unwrap().tier, ChannelTier::Default);
    assert_eq!(reg.get("github").unwrap().tier, ChannelTier::Default);
    assert_eq!(reg.get("youtube").unwrap().tier, ChannelTier::Optional);
    assert_eq!(reg.get("xiaohongshu").unwrap().tier, ChannelTier::Experimental);
    assert!(channels.iter().all(|c| c.read_only_enforced));
}

#[test]
fn reach_doctor_reports_ready_and_missing_binaries_envelope() {
    let reg = ReachRegistry::with_defaults();
    let report = reg.doctor_with_lookup(|bin| bin == "gh");
    assert_eq!(report.schema_version, "1.0.0");
    assert_eq!(report.total_channels, 10);
    // 7 channels need no binary + github has "gh" present -> 8 ready, 2 missing yt-dlp/xreach (youtube, bilibili, twitter => 3 missing)
    assert_eq!(report.ready_count, 7);
    assert_eq!(report.missing_binary_count, 3);

    let yt = report.channels.iter().find(|c| c.id == "youtube").unwrap();
    assert_eq!(yt.status, ChannelStatus::MissingBinary);
    assert_eq!(yt.missing_binaries, vec!["yt-dlp"]);

    let env = reg.doctor_envelope();
    assert!(env.ok);
    assert_eq!(env.action, "doctor");
    assert_eq!(env.items.len(), 10);
}

#[test]
fn reach_enforces_read_only_boundary_against_write_verbs() {
    assert!(ReachRegistry::validate_action_read_only("search").is_ok());
    assert!(ReachRegistry::validate_action_read_only("read").is_ok());
    for verb in ["post", "comment", "reply", "like", "follow", "dm", "send", "publish"] {
        assert!(ReachRegistry::validate_action_read_only(verb).is_err());
    }
}

#[test]
fn reach_inbox_ingests_and_attributes_campaign_replies() {
    let reg = ReachRegistry::with_defaults();
    let mut gate = OutreachComplianceGate::default();
    let mut inbox = ReachInbox::default();

    let item = ReachInboxItem {
        item_id: "msg-001".to_string(),
        channel: "email_inbox".to_string(),
        sender: "alice@example.com".to_string(),
        subject: "Re: Campaign Invite".to_string(),
        body: "Interested in onboarding".to_string(),
        campaign_id: Some("camp_2026".to_string()),
        received_at: Utc::now(),
    };
    let env = inbox.ingest(&reg, &mut gate, item).unwrap();
    assert!(env.ok);
    assert_eq!(env.channel, "email_inbox");
    assert_eq!(inbox.items().len(), 1);
    assert_eq!(gate.replies_for("camp_2026"), 1);

    let bad = ReachInboxItem {
        item_id: "msg-002".to_string(),
        channel: "unknown_channel".to_string(),
        sender: "bob@example.com".to_string(),
        subject: "hi".to_string(),
        body: "test".to_string(),
        campaign_id: None,
        received_at: Utc::now(),
    };
    assert!(inbox.ingest(&reg, &mut gate, bad).is_err());
}
