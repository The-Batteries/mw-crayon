//! RADIUS Vendor-Specific Attributes (RFC 2865, Section 5.26).

use serde::{Deserialize, Serialize};

/// A single Vendor-Specific Attribute (VSA) value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Vsa {
    pub vendor_id: u32,
    pub vendor_type: u8,
    pub attribute: Vec<u8>,
}

impl Vsa {
    pub fn new(vendor_id: u32, vendor_type: u8, attribute: impl Into<Vec<u8>>) -> Self {
        Self {
            vendor_id,
            vendor_type,
            attribute: attribute.into(),
        }
    }
}

/// Collection of VSAs attached to a RADIUS packet.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VsaMap {
    pub entries: Vec<Vsa>,
}

impl VsaMap {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, vsa: Vsa) {
        self.entries.push(vsa);
    }

    pub fn find(&self, vendor_id: u32, vendor_type: u8) -> Option<&[u8]> {
        self.entries
            .iter()
            .find(|v| v.vendor_id == vendor_id && v.vendor_type == vendor_type)
            .map(|v| v.attribute.as_slice())
    }
}
