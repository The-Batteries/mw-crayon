//! Commerce webhook verification: HMAC-SHA256 signature with replay window (M17).

use chrono::{DateTime, Duration, Utc};
use crayon_core::{CrayonError, CrayonResult};
use hmac::{Hmac, Mac};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

pub fn verify_webhook_signature(
    secret: &[u8],
    timestamp: DateTime<Utc>,
    now: DateTime<Utc>,
    payload: &[u8],
    signature_hex: &str,
) -> CrayonResult<()> {
    if (now - timestamp).abs() > Duration::seconds(300) {
        return Err(CrayonError::authentication("webhook timestamp outside 300s replay window"));
    }
    let expected = hex::decode(signature_hex.trim())
        .map_err(|_| CrayonError::authentication("malformed hex signature"))?;
    let mut mac = HmacSha256::new_from_slice(secret)
        .map_err(|e| CrayonError::TransientInternal { message: e.to_string() })?;
    mac.update(payload);
    mac.verify_slice(&expected)
        .map_err(|_| CrayonError::authentication("invalid webhook HMAC-SHA256 signature"))
}
