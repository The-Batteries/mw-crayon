//! RADIUS IP address pool allocation (IPAM).

use crayon_core::{CrayonError, CrayonResult};
use ipnet::Ipv4Net;
use std::collections::BTreeSet;
use std::net::Ipv4Addr;

/// A simple BTreeSet-backed IPv4 address pool for framed-IP assignment.
#[derive(Debug, Default, Clone)]
pub struct IpPool {
    allocated: BTreeSet<Ipv4Addr>,
}

impl IpPool {
    pub fn allocate(&mut self, pool: Ipv4Net) -> CrayonResult<Ipv4Addr> {
        for ip in pool.hosts() {
            if !self.allocated.contains(&ip) {
                self.allocated.insert(ip);
                return Ok(ip);
            }
        }
        Err(CrayonError::QuotaExhausted {
            message: format!("IPAM pool {pool} exhausted"),
        })
    }

    pub fn release(&mut self, ip: &Ipv4Addr) {
        self.allocated.remove(ip);
    }

    pub fn contains(&self, ip: &Ipv4Addr) -> bool {
        self.allocated.contains(ip)
    }

    pub fn len(&self) -> usize {
        self.allocated.len()
    }

    pub fn is_empty(&self) -> bool {
        self.allocated.is_empty()
    }
}
