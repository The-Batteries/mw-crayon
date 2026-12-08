//! Decimal-only append-only accounting ledger (M16).

use chrono::{DateTime, Utc};
use crayon_core::{CrayonError, CrayonResult};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LedgerDirection {
    Credit,
    Debit,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LedgerEntry {
    pub entry_id: Uuid,
    pub account_id: String,
    pub currency: String,
    pub amount: Decimal,
    pub direction: LedgerDirection,
    pub reference: String,
    pub created_at: DateTime<Utc>,
}

/// Append-only decimal ledger rejecting negative amounts or insufficient debit balances.
#[derive(Debug, Default)]
pub struct BillingLedger {
    entries: Vec<LedgerEntry>,
}

impl BillingLedger {
    pub fn post_entry(
        &mut self,
        account_id: &str,
        currency: &str,
        amount: Decimal,
        direction: LedgerDirection,
        reference: &str,
    ) -> CrayonResult<LedgerEntry> {
        if amount <= Decimal::ZERO {
            return Err(CrayonError::validation_field(
                "amount",
                "ledger entry amount must be strictly positive",
            ));
        }
        if direction == LedgerDirection::Debit {
            let bal = self.balance(account_id, currency);
            if bal < amount {
                return Err(CrayonError::QuotaExhausted {
                    message: format!("insufficient `{currency}` balance ({bal} < {amount})"),
                });
            }
        }
        let entry = LedgerEntry {
            entry_id: Uuid::new_v4(),
            account_id: account_id.to_string(),
            currency: currency.to_ascii_uppercase(),
            amount,
            direction,
            reference: reference.to_string(),
            created_at: Utc::now(),
        };
        self.entries.push(entry.clone());
        Ok(entry)
    }

    pub fn balance(&self, account_id: &str, currency: &str) -> Decimal {
        let cur = currency.to_ascii_uppercase();
        self.entries
            .iter()
            .filter(|e| e.account_id == account_id && e.currency == cur)
            .fold(Decimal::ZERO, |acc, e| match e.direction {
                LedgerDirection::Credit => acc + e.amount,
                LedgerDirection::Debit => acc - e.amount,
            })
    }

    pub fn entries(&self) -> &[LedgerEntry] {
        &self.entries
    }
}
