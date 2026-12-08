//! Provider routing: account selection, quota gating, and protocol adaptation.

use crate::canonical::{Capability, CanonicalRequest, ProviderProtocol};
use crate::pool::{ProviderAccount, ProviderRouter};
use crate::quota::QuotaRegistry;
use crate::CrayonResult;
use chrono::{DateTime, Utc};

/// Selects an account for a provider, respecting quota gates and cooldowns.
#[derive(Debug, Clone)]
pub struct AccountSelector {
    router: ProviderRouter,
    quotas: QuotaRegistry,
}

impl AccountSelector {
    pub fn new(router: ProviderRouter, quotas: QuotaRegistry) -> Self {
        Self { router, quotas }
    }

    pub fn select(
        &mut self,
        provider_id: &str,
        now: DateTime<Utc>,
        tokens_needed: u64,
    ) -> CrayonResult<(String, ProviderAccount)> {
        let acc = self.router.select_account(provider_id, now)?;
        // Refill and consume quota.
        if let Some(gate) = self.quotas.gate(&acc.account_id) {
            gate.refill(now);
        }
        self.quotas.consume(&acc.account_id, tokens_needed)?;
        Ok((acc.account_id.clone(), acc.clone()))
    }

    pub fn record_rate_limit(
        &mut self,
        account_id: &str,
        now: DateTime<Utc>,
        cooldown_secs: i64,
    ) -> CrayonResult<()> {
        self.router.record_rate_limit(account_id, now, cooldown_secs)
    }

    pub fn record_usage(&mut self, account_id: &str, total_tokens: u64) -> CrayonResult<()> {
        self.router.record_usage(account_id, total_tokens)
    }
}

/// Validates that the requested outbound protocol supports the canonical request's
/// required capabilities and refuses silent passthrough drops across protocols.
pub fn validate_egress_conversion(
    req: &CanonicalRequest,
    outbound: ProviderProtocol,
    supported: &std::collections::BTreeSet<Capability>,
) -> CrayonResult<()> {
    crate::canonical::validate_egress_conversion(req, outbound, supported)
}

/// Returns the set of capabilities supported by the given protocol adapter.
pub fn protocol_capabilities(protocol: ProviderProtocol) -> std::collections::BTreeSet<Capability> {
    match protocol {
        ProviderProtocol::OpenAiChatCompletions => crate::openai::openai_capabilities(),
        ProviderProtocol::AnthropicMessages => crate::anthropic::anthropic_capabilities(),
        ProviderProtocol::GeminiGenerateContent => {
            std::collections::BTreeSet::from([Capability::Streaming, Capability::ToolCalling])
        }
        ProviderProtocol::OpenAiResponses => crate::openai::openai_capabilities(),
    }
}
