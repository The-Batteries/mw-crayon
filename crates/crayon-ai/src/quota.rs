//! Adaptive quota gates.

use crate::CrayonResult;
use chrono::{DateTime, Utc};
use std::collections::BTreeMap;

/// A token-bucket quota gate per provider/account.
#[derive(Debug, Clone)]
pub struct QuotaGate {
    pub account_id: String,
    pub capacity: u64,
    pub tokens: u64,
    pub refill_per_sec: u64,
    pub last_refill: DateTime<Utc>,
}

impl QuotaGate {
    pub fn new(account_id: impl Into<String>, capacity: u64, refill_per_sec: u64) -> Self {
        Self {
            account_id: account_id.into(),
            capacity,
            tokens: capacity,
            refill_per_sec,
            last_refill: Utc::now(),
        }
    }

    /// Refills tokens based on elapsed time.
    pub fn refill(&mut self, now: DateTime<Utc>) {
        let elapsed = now.signed_duration_since(self.last_refill);
        if elapsed.num_seconds() > 0 {
            let add = (elapsed.num_seconds() as u64) * self.refill_per_sec;
            self.tokens = self.tokens.saturating_add(add).min(self.capacity);
            self.last_refill = now;
        }
    }

    /// Attempts to consume `tokens`; returns Err if insufficient.
    pub fn consume(&mut self, tokens: u64) -> CrayonResult<()> {
        if self.tokens >= tokens {
            self.tokens -= tokens;
            Ok(())
        } else {
            Err(crate::CrayonError::QuotaExhausted {
                message: format!(
                    "quota exhausted for account `{}`: need {}, have {}",
                    self.account_id, tokens, self.tokens
                ),
            })
        }
    }

    pub fn remaining(&self) -> u64 {
        self.tokens
    }
}

/// A registry of quota gates keyed by account id.
#[derive(Debug, Default, Clone)]
pub struct QuotaRegistry {
    gates: BTreeMap<String, QuotaGate>,
}

impl QuotaRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, gate: QuotaGate) {
        self.gates.insert(gate.account_id.clone(), gate);
    }

    pub fn gate(&mut self, account_id: &str) -> Option<&mut QuotaGate> {
        self.gates.get_mut(account_id)
    }

    pub fn consume(&mut self, account_id: &str, tokens: u64) -> CrayonResult<()> {
        let gate = self
            .gate(account_id)
            .ok_or_else(|| crate::CrayonError::not_found("quota_gate", account_id))?;
        gate.consume(tokens)
    }

    pub fn refill_all(&mut self, now: DateTime<Utc>) {
        for gate in self.gates.values_mut() {
            gate.refill(now);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    #[test]
    fn consume_and_refill() {
        let mut gate = QuotaGate::new("acc_1", 10, 2);
        assert_eq!(gate.remaining(), 10);
        gate.consume(7).unwrap();
        assert_eq!(gate.remaining(), 3);

        let now = Utc::now();
        gate.last_refill = now;
        gate.refill(now + Duration::seconds(5));
        // 5 seconds * 2 refill_per_sec = 10, capped at capacity 10; but we had 3, add 10 -> cap 10
        assert_eq!(gate.remaining(), 10);
    }

    #[test]
    fn quota_exhausted() {
        let mut gate = QuotaGate::new("acc_1", 5, 0);
        gate.consume(5).unwrap();
        assert!(gate.consume(1).is_err());
    }

    #[test]
    fn registry_consume_and_refill_all() {
        let mut reg = QuotaRegistry::new();
        reg.register(QuotaGate::new("acc_1", 4, 0));
        reg.consume("acc_1", 4).unwrap();
        assert!(reg.consume("acc_1", 1).is_err());
        assert!(reg.gate("missing").is_none());
    }
}
