//! In-process metrics: counters, gauges, and latency-style histograms.
//!
//! All metrics are keyed by a plain string name; values are plain integers so
//! no external metrics backend is required.

use std::collections::BTreeMap;

/// A simple point-in-time view of one histogram.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistogramSnapshot {
    pub count: u64,
    pub sum: i64,
    pub min: i64,
    pub max: i64,
}

impl HistogramSnapshot {
    pub fn mean(&self) -> f64 {
        if self.count == 0 {
            0.0
        } else {
            self.sum as f64 / self.count as f64
        }
    }
}

/// Registry of named counters, gauges, and histograms.
#[derive(Debug, Default, Clone)]
pub struct MetricRegistry {
    counters: BTreeMap<String, u64>,
    gauges: BTreeMap<String, i64>,
    histograms: BTreeMap<String, HistogramSnapshot>,
}

impl MetricRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `delta` (may be 0) to `name`, creating it if absent; returns new value.
    pub fn increment_counter(&mut self, name: &str, delta: u64) -> u64 {
        let entry = self.counters.entry(name.to_string()).or_insert(0);
        *entry = entry.saturating_add(delta);
        *entry
    }

    pub fn counter(&self, name: &str) -> u64 {
        self.counters.get(name).copied().unwrap_or(0)
    }

    pub fn set_gauge(&mut self, name: &str, value: i64) {
        self.gauges.insert(name.to_string(), value);
    }

    pub fn gauge(&self, name: &str) -> i64 {
        self.gauges.get(name).copied().unwrap_or(0)
    }

    /// Records an observation (e.g. latency in milliseconds) into `name`.
    pub fn observe(&mut self, name: &str, value: i64) {
        let entry = self.histograms.entry(name.to_string()).or_insert(HistogramSnapshot {
            count: 0,
            sum: 0,
            min: i64::MAX,
            max: i64::MIN,
        });
        entry.count += 1;
        entry.sum = entry.sum.saturating_add(value);
        entry.min = entry.min.min(value);
        entry.max = entry.max.max(value);
    }

    pub fn histogram(&self, name: &str) -> Option<HistogramSnapshot> {
        self.histograms.get(name).cloned()
    }

    pub fn counter_names(&self) -> impl Iterator<Item = &str> {
        self.counters.keys().map(|s| s.as_str())
    }

    /// Renders all metrics as Prometheus text exposition format.
    pub fn render_prometheus(&self) -> String {
        let mut out = String::new();
        for (name, value) in &self.counters {
            out.push_str(&format!("crayon_{} {}\n", name, value));
        }
        for (name, value) in &self.gauges {
            out.push_str(&format!("crayon_{} {}\n", name, value));
        }
        for (name, snap) in &self.histograms {
            out.push_str(&format!("crayon_{}_count {}\n", name, snap.count));
            out.push_str(&format!("crayon_{}_sum {}\n", name, snap.sum));
            out.push_str(&format!("crayon_{}_min {}\n", name, snap.min));
            out.push_str(&format!("crayon_{}_max {}\n", name, snap.max));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counters_gauges_histograms() {
        let mut m = MetricRegistry::new();
        m.increment_counter("requests", 1);
        m.increment_counter("requests", 2);
        assert_eq!(m.counter("requests"), 3);
        assert_eq!(m.counter("missing"), 0);

        m.set_gauge("queue_depth", 7);
        assert_eq!(m.gauge("queue_depth"), 7);

        m.observe("latency_ms", 10);
        m.observe("latency_ms", 30);
        let h = m.histogram("latency_ms").unwrap();
        assert_eq!(h.count, 2);
        assert_eq!(h.sum, 40);
        assert_eq!(h.min, 10);
        assert_eq!(h.max, 30);
        assert!((h.mean() - 20.0).abs() < f64::EPSILON);

        let text = m.render_prometheus();
        assert!(text.contains("crayon_requests 3"));
        assert!(text.contains("crayon_latency_ms_count 2"));
    }
}
