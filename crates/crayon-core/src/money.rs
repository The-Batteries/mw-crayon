use std::fmt;
use std::str::FromStr;

use rust_decimal::Decimal;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::error::{CrayonError, CrayonResult};

/// ISO-4217 currency code without floating-point representation.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Currency {
    Usd,
    Eur,
    Gbp,
    Jpy,
    Cny,
    Cad,
    Aud,
    Chf,
    Sgd,
    Custom([u8; 3]),
}

impl Currency {
    pub fn from_code(code: &str) -> CrayonResult<Self> {
        let trimmed = code.trim();
        let bytes = trimmed.as_bytes();
        if bytes.len() != 3 || !bytes.iter().all(|b| b.is_ascii_alphabetic()) {
            return Err(CrayonError::validation_field(
                "currency",
                format!("invalid ISO-4217 currency code: '{code}'"),
            ));
        }
        let upper = [
            bytes[0].to_ascii_uppercase(),
            bytes[1].to_ascii_uppercase(),
            bytes[2].to_ascii_uppercase(),
        ];
        Ok(match &upper {
            b"USD" => Self::Usd,
            b"EUR" => Self::Eur,
            b"GBP" => Self::Gbp,
            b"JPY" => Self::Jpy,
            b"CNY" => Self::Cny,
            b"CAD" => Self::Cad,
            b"AUD" => Self::Aud,
            b"CHF" => Self::Chf,
            b"SGD" => Self::Sgd,
            _ => Self::Custom(upper),
        })
    }

    pub fn code(&self) -> &str {
        match self {
            Self::Usd => "USD",
            Self::Eur => "EUR",
            Self::Gbp => "GBP",
            Self::Jpy => "JPY",
            Self::Cny => "CNY",
            Self::Cad => "CAD",
            Self::Aud => "AUD",
            Self::Chf => "CHF",
            Self::Sgd => "SGD",
            Self::Custom(bytes) => {
                // Guaranteed ASCII uppercase from `from_code`
                std::str::from_utf8(bytes).unwrap_or("XXX")
            }
        }
    }

    pub const fn minor_unit_scale(self) -> u32 {
        match self {
            Self::Jpy => 0,
            _ => 2,
        }
    }
}

impl fmt::Debug for Currency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl fmt::Display for Currency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl FromStr for Currency {
    type Err = CrayonError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_code(s)
    }
}

impl Serialize for Currency {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.code())
    }
}

impl<'de> Deserialize<'de> for Currency {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let code = String::deserialize(deserializer)?;
        Self::from_code(&code).map_err(serde::de::Error::custom)
    }
}

/// Exact decimal monetary value paired with an ISO-4217 currency.
/// Zero floating-point arithmetic is used anywhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Money {
    pub amount: Decimal,
    pub currency: Currency,
}

impl Money {
    pub const fn new(amount: Decimal, currency: Currency) -> Self {
        Self { amount, currency }
    }

    pub fn zero(currency: Currency) -> Self {
        Self {
            amount: Decimal::ZERO,
            currency,
        }
    }

    pub fn from_minor_units(minor_units: i64, currency: Currency) -> Self {
        let scale = currency.minor_unit_scale();
        Self {
            amount: Decimal::new(minor_units, scale),
            currency,
        }
    }

    fn ensure_same_currency(&self, other: &Self) -> CrayonResult<()> {
        if self.currency != other.currency {
            return Err(CrayonError::validation_field(
                "currency",
                format!(
                    "currency mismatch: cannot combine {} with {}",
                    self.currency, other.currency
                ),
            ));
        }
        Ok(())
    }

    pub fn checked_add(&self, other: &Self) -> CrayonResult<Self> {
        self.ensure_same_currency(other)?;
        self.amount
            .checked_add(other.amount)
            .map(|amount| Self::new(amount, self.currency))
            .ok_or_else(|| CrayonError::validation("monetary addition overflow"))
    }

    pub fn checked_sub(&self, other: &Self) -> CrayonResult<Self> {
        self.ensure_same_currency(other)?;
        self.amount
            .checked_sub(other.amount)
            .map(|amount| Self::new(amount, self.currency))
            .ok_or_else(|| CrayonError::validation("monetary subtraction overflow"))
    }

    pub fn checked_mul(&self, factor: Decimal) -> CrayonResult<Self> {
        self.amount
            .checked_mul(factor)
            .map(|amount| Self::new(amount, self.currency))
            .ok_or_else(|| CrayonError::validation("monetary multiplication overflow"))
    }

    pub fn checked_div(&self, divisor: Decimal) -> CrayonResult<Self> {
        if divisor.is_zero() {
            return Err(CrayonError::validation("cannot divide monetary amount by zero"));
        }
        self.amount
            .checked_div(divisor)
            .map(|amount| Self::new(amount, self.currency))
            .ok_or_else(|| CrayonError::validation("monetary division overflow"))
    }

    pub fn round_to_minor_units(&self) -> Self {
        Self::new(
            self.amount.round_dp(self.currency.minor_unit_scale()),
            self.currency,
        )
    }

    pub fn is_zero(&self) -> bool {
        self.amount.is_zero()
    }

    pub fn is_negative(&self) -> bool {
        self.amount.is_sign_negative() && !self.amount.is_zero()
    }

    pub fn is_positive(&self) -> bool {
        self.amount.is_sign_positive() && !self.amount.is_zero()
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.amount, self.currency)
    }
}
