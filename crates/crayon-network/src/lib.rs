//! CRAYON Network, RADIUS AAA (RFC 2865/2866/5176/9765) & WireGuard VPN (M14 & M15).

pub mod radius;
pub mod wireguard;

pub use radius::*;
pub use wireguard::*;

pub fn crate_name() -> &'static str {
    "crayon-network"
}
