//! Outreach control: strict opt-in consent + suppression enforcement.

use crayon_core::{CrayonError, CrayonResult};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Default)]
pub struct OutreachComplianceGate {
    opt_in_recipients: BTreeSet<String>,
    suppressed: BTreeSet<String>,
    attributed_replies: BTreeMap<String, usize>,
}

impl OutreachComplianceGate {
    pub fn grant_consent(&mut self, recipient: &str) {
        let norm = recipient.trim().to_ascii_lowercase();
        if !self.suppressed.contains(&norm) {
            self.opt_in_recipients.insert(norm);
        }
    }

    pub fn suppress(&mut self, recipient: &str) {
        let norm = recipient.trim().to_ascii_lowercase();
        self.suppressed.insert(norm.clone());
        self.opt_in_recipients.remove(&norm);
    }

    pub fn can_send(&self, recipient: &str) -> CrayonResult<()> {
        let norm = recipient.trim().to_ascii_lowercase();
        if self.suppressed.contains(&norm) {
            return Err(CrayonError::authorization("recipient is on global suppression list"));
        }
        if !self.opt_in_recipients.contains(&norm) {
            return Err(CrayonError::authorization("missing explicit opt-in consent for outreach"));
        }
        Ok(())
    }

    pub fn record_reply(&mut self, campaign_id: &str) {
        *self.attributed_replies.entry(campaign_id.to_string()).or_default() += 1;
    }

    pub fn replies_for(&self, campaign_id: &str) -> usize {
        self.attributed_replies.get(campaign_id).copied().unwrap_or(0)
    }
}
