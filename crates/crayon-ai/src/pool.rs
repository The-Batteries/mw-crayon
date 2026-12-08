//! Encrypted/pooled account rotation.

use crate::CrayonResult;
use chrono::{DateTime, Duration, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderAccount {
    pub account_id: String,
    pub provider_id: String,
    pub priority: u32,
    pub enabled: bool,
    pub secret_ref_id: String,
    pub cooldown_until: Option<DateTime<Utc>>,
    pub quota_remaining: Option<u64>,
    pub cost_per_1k_tokens: Decimal,
}

#[derive(Debug, Default, Clone)]
pub struct ProviderRouter {
    accounts: Vec<ProviderAccount>,
}

impl ProviderRouter {
    pub fn new(accounts: Vec<ProviderAccount>) -> Self {
        Self { accounts }
    }

    pub fn select_account(
        &self,
        provider_id: &str,
        now: DateTime<Utc>,
    ) -> CrayonResult<&ProviderAccount> {
        let mut candidates: Vec<&ProviderAccount> = self
            .accounts
            .iter()
            .filter(|a| a.provider_id == provider_id && a.enabled)
            .filter(|a| a.cooldown_until.map(|u| now >= u).unwrap_or(true))
            .filter(|a| a.quota_remaining.map(|q| q > 0).unwrap_or(true))
            .collect();
        candidates.sort_by_key(|a| (a.priority, a.cost_per_1k_tokens));
        candidates
            .into_iter()
            .next()
            .ok_or_else(|| crate::CrayonError::QuotaExhausted {
                message: format!("no healthy unthrottled account available for `{provider_id}`"),
            })
    }

    pub fn record_rate_limit(
        &mut self,
        account_id: &str,
        now: DateTime<Utc>,
        cooldown_secs: i64,
    ) -> CrayonResult<()> {
        let acc = self
            .accounts
            .iter_mut()
            .find(|a| a.account_id == account_id)
            .ok_or_else(|| crate::CrayonError::not_found("provider_account", account_id))?;
        acc.cooldown_until = Some(now + Duration::seconds(cooldown_secs.max(1)));
        Ok(())
    }

    pub fn record_usage(&mut self, account_id: &str, total_tokens: u64) -> CrayonResult<()> {
        let acc = self
            .accounts
            .iter_mut()
            .find(|a| a.account_id == account_id)
            .ok_or_else(|| crate::CrayonError::not_found("provider_account", account_id))?;
        if let Some(rem) = acc.quota_remaining.as_mut() {
            *rem = rem.saturating_sub(total_tokens);
        }
        Ok(())
    }
}
