//! WireGuard VPN peer management and drift detection (M15).

use crayon_core::{CrayonError, CrayonResult};
use ipnet::IpNet;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WireGuardPeer {
    pub peer_id: String,
    pub public_key: String,
    pub allowed_ips: Vec<IpNet>,
    pub endpoint: Option<String>,
    pub preshared_key_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriftDiff {
    pub missing_peers: Vec<String>,
    pub extra_peers: Vec<String>,
    pub key_mismatches: Vec<String>,
}

impl DriftDiff {
    pub fn is_clean(&self) -> bool {
        self.missing_peers.is_empty()
            && self.extra_peers.is_empty()
            && self.key_mismatches.is_empty()
    }
}

/// Validates unique allowed-IP prefixes before applying WireGuard peer state.
pub fn validate_mesh_peers(peers: &[WireGuardPeer]) -> CrayonResult<()> {
    let mut seen_keys = BTreeSet::new();
    let mut seen_nets = BTreeSet::new();
    for p in peers {
        if p.public_key.trim().is_empty() || !seen_keys.insert(p.public_key.clone()) {
            return Err(CrayonError::conflict(format!(
                "duplicate or empty WireGuard public key for peer `{}`",
                p.peer_id
            )));
        }
        for net in &p.allowed_ips {
            if !seen_nets.insert(*net) {
                return Err(CrayonError::conflict(format!(
                    "overlapping WireGuard allowed_ips `{net}` across peers"
                )));
            }
        }
    }
    Ok(())
}

pub fn detect_drift(desired: &[WireGuardPeer], live: &[WireGuardPeer]) -> DriftDiff {
    let desired_map: BTreeMap<&str, &WireGuardPeer> =
        desired.iter().map(|p| (p.peer_id.as_str(), p)).collect();
    let live_map: BTreeMap<&str, &WireGuardPeer> =
        live.iter().map(|p| (p.peer_id.as_str(), p)).collect();

    let missing_peers = desired_map
        .keys()
        .filter(|id| !live_map.contains_key(*id))
        .map(|id| (*id).to_string())
        .collect();
    let extra_peers = live_map
        .keys()
        .filter(|id| !desired_map.contains_key(*id))
        .map(|id| (*id).to_string())
        .collect();
    let key_mismatches = desired_map
        .iter()
        .filter_map(|(id, d)| {
            live_map.get(id).and_then(|l| {
                if d.public_key != l.public_key || d.allowed_ips != l.allowed_ips {
                    Some((*id).to_string())
                } else {
                    None
                }
            })
        })
        .collect();

    DriftDiff {
        missing_peers,
        extra_peers,
        key_mismatches,
    }
}
