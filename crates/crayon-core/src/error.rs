use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Canonical error taxonomy classes from BLUEPRINT §8.5.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorClass {
    Validation,
    Authentication,
    Authorization,
    NotFound,
    Conflict,
    RateLimited,
    QuotaExhausted,
    Timeout,
    Cancelled,
    UpstreamUnavailable,
    UpstreamRejected,
    TransientInternal,
    PermanentInternal,
    DataIntegrity,
}

impl ErrorClass {
    pub const fn is_retryable(self) -> bool {
        matches!(
            self,
            Self::RateLimited
                | Self::Timeout
                | Self::UpstreamUnavailable
                | Self::TransientInternal
        )
    }

    pub const fn http_status(self) -> u16 {
        match self {
            Self::Validation => 400,
            Self::Authentication => 401,
            Self::Authorization => 403,
            Self::NotFound => 404,
            Self::Conflict => 409,
            Self::RateLimited => 429,
            Self::QuotaExhausted => 429,
            Self::Timeout => 504,
            Self::Cancelled => 499,
            Self::UpstreamUnavailable => 503,
            Self::UpstreamRejected => 502,
            Self::TransientInternal => 503,
            Self::PermanentInternal => 500,
            Self::DataIntegrity => 500,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Validation => "validation",
            Self::Authentication => "authentication",
            Self::Authorization => "authorization",
            Self::NotFound => "not_found",
            Self::Conflict => "conflict",
            Self::RateLimited => "rate_limited",
            Self::QuotaExhausted => "quota_exhausted",
            Self::Timeout => "timeout",
            Self::Cancelled => "cancelled",
            Self::UpstreamUnavailable => "upstream_unavailable",
            Self::UpstreamRejected => "upstream_rejected",
            Self::TransientInternal => "transient_internal",
            Self::PermanentInternal => "permanent_internal",
            Self::DataIntegrity => "data_integrity",
        }
    }
}

/// Core CRAYON error covering all 14 taxonomy classes from BLUEPRINT §8.5.
#[derive(Debug, Clone, PartialEq, Eq, Error, Serialize, Deserialize)]
#[serde(tag = "class", content = "detail", rename_all = "snake_case")]
pub enum CrayonError {
    #[error("validation error: {message}")]
    Validation {
        message: String,
        field: Option<String>,
    },
    #[error("authentication error: {message}")]
    Authentication { message: String },
    #[error("authorization denied: {message}")]
    Authorization {
        message: String,
        policy_id: Option<String>,
    },
    #[error("not found: {resource} ({id})")]
    NotFound { resource: String, id: String },
    #[error("conflict: {message}")]
    Conflict { message: String },
    #[error("rate limited: {message}")]
    RateLimited {
        message: String,
        retry_after_ms: Option<u64>,
    },
    #[error("quota exhausted: {message}")]
    QuotaExhausted { message: String },
    #[error("timeout: {message}")]
    Timeout { message: String },
    #[error("cancelled: {message}")]
    Cancelled { message: String },
    #[error("upstream unavailable: {message}")]
    UpstreamUnavailable { message: String },
    #[error("upstream rejected request: {message}")]
    UpstreamRejected { message: String },
    #[error("transient internal error: {message}")]
    TransientInternal { message: String },
    #[error("permanent internal error: {message}")]
    PermanentInternal { message: String },
    #[error("data integrity error: {message}")]
    DataIntegrity { message: String },
}

pub type CrayonResult<T> = Result<T, CrayonError>;

impl CrayonError {
    pub fn validation(message: impl Into<String>) -> Self {
        Self::Validation {
            message: message.into(),
            field: None,
        }
    }

    pub fn validation_field(field: impl Into<String>, message: impl Into<String>) -> Self {
        Self::Validation {
            message: message.into(),
            field: Some(field.into()),
        }
    }

    pub fn authentication(message: impl Into<String>) -> Self {
        Self::Authentication {
            message: message.into(),
        }
    }

    pub fn authorization(message: impl Into<String>) -> Self {
        Self::Authorization {
            message: message.into(),
            policy_id: None,
        }
    }

    pub fn authorization_with_policy(
        message: impl Into<String>,
        policy_id: Option<String>,
    ) -> Self {
        Self::Authorization {
            message: message.into(),
            policy_id,
        }
    }

    pub fn not_found(resource: impl Into<String>, id: impl Into<String>) -> Self {
        Self::NotFound {
            resource: resource.into(),
            id: id.into(),
        }
    }

    pub fn conflict(message: impl Into<String>) -> Self {
        Self::Conflict {
            message: message.into(),
        }
    }

    pub fn rate_limited(message: impl Into<String>, retry_after_ms: Option<u64>) -> Self {
        Self::RateLimited {
            message: message.into(),
            retry_after_ms,
        }
    }

    pub fn quota_exhausted(message: impl Into<String>) -> Self {
        Self::QuotaExhausted {
            message: message.into(),
        }
    }

    pub fn timeout(message: impl Into<String>) -> Self {
        Self::Timeout {
            message: message.into(),
        }
    }

    pub fn cancelled(message: impl Into<String>) -> Self {
        Self::Cancelled {
            message: message.into(),
        }
    }

    pub fn upstream_unavailable(message: impl Into<String>) -> Self {
        Self::UpstreamUnavailable {
            message: message.into(),
        }
    }

    pub fn upstream_rejected(message: impl Into<String>) -> Self {
        Self::UpstreamRejected {
            message: message.into(),
        }
    }

    pub fn transient_internal(message: impl Into<String>) -> Self {
        Self::TransientInternal {
            message: message.into(),
        }
    }

    pub fn permanent_internal(message: impl Into<String>) -> Self {
        Self::PermanentInternal {
            message: message.into(),
        }
    }

    pub fn data_integrity(message: impl Into<String>) -> Self {
        Self::DataIntegrity {
            message: message.into(),
        }
    }

    pub const fn error_class(&self) -> ErrorClass {
        match self {
            Self::Validation { .. } => ErrorClass::Validation,
            Self::Authentication { .. } => ErrorClass::Authentication,
            Self::Authorization { .. } => ErrorClass::Authorization,
            Self::NotFound { .. } => ErrorClass::NotFound,
            Self::Conflict { .. } => ErrorClass::Conflict,
            Self::RateLimited { .. } => ErrorClass::RateLimited,
            Self::QuotaExhausted { .. } => ErrorClass::QuotaExhausted,
            Self::Timeout { .. } => ErrorClass::Timeout,
            Self::Cancelled { .. } => ErrorClass::Cancelled,
            Self::UpstreamUnavailable { .. } => ErrorClass::UpstreamUnavailable,
            Self::UpstreamRejected { .. } => ErrorClass::UpstreamRejected,
            Self::TransientInternal { .. } => ErrorClass::TransientInternal,
            Self::PermanentInternal { .. } => ErrorClass::PermanentInternal,
            Self::DataIntegrity { .. } => ErrorClass::DataIntegrity,
        }
    }

    pub const fn is_retryable(&self) -> bool {
        self.error_class().is_retryable()
    }

    pub const fn http_status(&self) -> u16 {
        self.error_class().http_status()
    }

    pub const fn code(&self) -> &'static str {
        self.error_class().as_str()
    }
}
