//! Error taxonomy for the CRAYON ORM and add-on kernel.

use thiserror::Error;

/// Errors produced by the ORM registry, add-on manifest parser, dependency
/// resolver and lifecycle manager.
#[derive(Debug, Error)]
pub enum OrmError {
    #[error("model registration collision: `{0}` is already registered")]
    ModelCollision(String),

    #[error("field collision on model `{model}`: `{field}`")]
    FieldCollision { model: String, field: String },

    #[error("incompatible extension of model `{model}`: {reason}")]
    IncompatibleExtension { model: String, reason: String },

    #[error("cyclic relation detected: {0}")]
    CyclicRelation(String),

    #[error("missing relation target: field `{field}` on model `{model}` targets unknown model `{target}`")]
    MissingRelationTarget {
        model: String,
        field: String,
        target: String,
    },

    #[error("missing model: `{0}`")]
    MissingModel(String),

    #[error("invalid manifest: {0}")]
    InvalidManifest(String),

    #[error("invalid semantic version: {0}")]
    InvalidVersion(String),

    #[error("invalid version range: {0}")]
    InvalidVersionRange(String),

    #[error("api compatibility mismatch for addon `{addon}`: required `{required}`, runtime is `{runtime}`")]
    ApiIncompatible {
        addon: String,
        required: String,
        runtime: String,
    },

    #[error("missing dependency: `{0}`")]
    MissingDependency(String),

    #[error("dependency cycle: {0}")]
    DependencyCycle(String),

    #[error("duplicate extension registration: {0}")]
    DuplicateRegistration(String),

    #[error("invalid lifecycle transition for addon `{addon}`: {from} -> {to}")]
    InvalidStateTransition {
        addon: String,
        from: String,
        to: String,
    },

    #[error("destructive migration approval required for addon `{0}`")]
    ApprovalRequired(String),

    #[error("addon not found: `{0}`")]
    AddonNotFound(String),

    #[error("migration plan is invalid: {0}")]
    InvalidMigrationPlan(String),

    #[error("validation failed: {0}")]
    Validation(String),
}

/// Convenience result alias for the ORM crate.
pub type OrmResult<T> = Result<T, OrmError>;
