//! Cost accounting in micro-USD (i64). One dollar == 1_000_000 micros.
//!
//! `rust_decimal` is intentionally not used: all arithmetic is integer
//! micro-USD to keep costs exact and dependency-free.

use std::collections::BTreeMap;

/// Micro-USD units per whole USD.
pub const MICROS_PER_USD: i64 = 1_000_000;

/// Converts whole USD (as integer dollars) to micro-USD.
pub fn usd_to_micros(usd: i64) -> i64 {
    usd.saturating_mul(MICROS_PER_USD)
}

/// Converts micro-USD to whole cents (10_000 micros == 1 cent), truncating.
pub fn micros_to_cents(micros: i64) -> i64 {
    micros / 10_000
}

/// Formats micro-USD as a USD decimal string, e.g. `1234500 -> "$1.23"`.
pub fn format_micros_usd(micros: i64) -> String {
    let sign = if micros < 0 { "-" } else { "" };
    let abs = micros.unsigned_abs();
    let dollars = abs / MICROS_PER_USD as u64;
    let cents = (abs % MICROS_PER_USD as u64) / 10_000;
    format!("{}${}.{:02}", sign, dollars, cents)
}

/// Per-universe cumulative cost ledger in micro-USD.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct CostTracker {
    cost_micros_by_universe: BTreeMap<String, i64>,
    budget_micros_by_universe: BTreeMap<String, i64>,
}

impl CostTracker {
    pub fn new() -> Self {
        Self::default()
    }

    /// Records `cost_micros` against `universe`; returns the new running total.
    pub fn record(&mut self, universe: &str, cost_micros: i64) -> i64 {
        let entry = self.cost_micros_by_universe.entry(universe.to_string()).or_insert(0);
        *entry = entry.saturating_add(cost_micros);
        *entry
    }

    pub fn total_micros(&self, universe: &str) -> i64 {
        self.cost_micros_by_universe.get(universe).copied().unwrap_or(0)
    }

    /// Total across all universes.
    pub fn grand_total_micros(&self) -> i64 {
        self.cost_micros_by_universe.values().fold(0i64, |acc, v| acc.saturating_add(*v))
    }

    pub fn universes(&self) -> impl Iterator<Item = &str> {
        self.cost_micros_by_universe.keys().map(|s| s.as_str())
    }

    /// Sets a spend budget (micro-USD) for a universe; returns previous budget.
    pub fn set_budget_micros(&mut self, universe: &str, budget_micros: i64) -> Option<i64> {
        self.budget_micros_by_universe.insert(universe.to_string(), budget_micros)
    }

    pub fn budget_micros(&self, universe: &str) -> Option<i64> {
        self.budget_micros_by_universe.get(universe).copied()
    }

    /// True when spend meets or exceeds the configured budget (always false if none).
    pub fn is_over_budget(&self, universe: &str) -> bool {
        match self.budget_micros(universe) {
            Some(b) => self.total_micros(universe) >= b,
            None => false,
        }
    }

    /// Remaining budget in micro-USD; `None` when no budget is set.
    pub fn remaining_micros(&self, universe: &str) -> Option<i64> {
        self.budget_micros(universe)
            .map(|b| b.saturating_sub(self.total_micros(universe)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn micros_math_and_formatting() {
        assert_eq!(usd_to_micros(2), 2_000_000);
        assert_eq!(micros_to_cents(12_345), 1);
        assert_eq!(format_micros_usd(1_234_500), "$1.23");
        assert_eq!(format_micros_usd(0), "$0.00");
        assert_eq!(format_micros_usd(-500_000), "-$0.50");
    }

    #[test]
    fn per_universe_totals_and_budgets() {
        let mut t = CostTracker::new();
        t.record("U08-CLOUD", 250_000);
        t.record("U08-CLOUD", 750_000);
        t.record("U09-NETWORK", 100);
        assert_eq!(t.total_micros("U08-CLOUD"), 1_000_000);
        assert_eq!(t.total_micros("missing"), 0);
        assert_eq!(t.grand_total_micros(), 1_000_100);

        t.set_budget_micros("U08-CLOUD", 500_000);
        assert!(t.is_over_budget("U08-CLOUD"));
        assert_eq!(t.remaining_micros("U08-CLOUD"), Some(-500_000));
        assert!(!t.is_over_budget("U09-NETWORK"));
    }
}
