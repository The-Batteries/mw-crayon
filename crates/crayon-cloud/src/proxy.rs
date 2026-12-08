//! Reverse proxy domain/TLS route registry.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TlsMode {
    Passthrough,
    Terminated,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProxyRoute {
    pub route_id: String,
    pub domain: String,
    pub upstream: String,
    pub tls_mode: TlsMode,
    pub tls_enabled: bool,
}

#[derive(Debug, Default)]
pub struct RouteRegistry {
    routes: BTreeMap<String, ProxyRoute>,
}

impl RouteRegistry {
    pub fn register(&mut self, route: ProxyRoute) -> Option<ProxyRoute> {
        self.routes.insert(route.domain.clone(), route)
    }

    pub fn lookup(&self, domain: &str) -> Option<&ProxyRoute> {
        self.routes.get(domain)
    }

    pub fn tls_enabled(&self, domain: &str) -> bool {
        self.routes
            .get(domain)
            .map(|route| route.tls_enabled)
            .unwrap_or(false)
    }

    pub fn remove(&mut self, domain: &str) -> Option<ProxyRoute> {
        self.routes.remove(domain)
    }

    pub fn len(&self) -> usize {
        self.routes.len()
    }
}
