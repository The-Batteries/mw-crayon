//! CRAYON ORM, model registry, and add-on kernel (M03).

pub mod error;
pub mod lifecycle;
pub mod manifest;
pub mod registry;
pub mod resolver;
pub mod version;

pub use error::{OrmError, OrmResult};
pub use lifecycle::{
    AddonLifecycleManager, AddonRecord, AddonState, ApprovalToken, MigrationPhase, MigrationPlan,
    MigrationStep, approval_token_for, can_transition,
};
pub use manifest::{
    ALLOWED_CAPABILITIES, AddonCapabilities, AddonDependencies, AddonIdentity,
    AddonLifecycleFlags, AddonManifest, AddonOwnership, AddonPermissions, validate_addon_id,
    validate_permission,
};
pub use registry::{
    ComputedField, FieldDescriptor, FieldType, ModelDescriptor, ModelKind, ModelRegistry,
    OnDelete, RelationType,
};
pub use resolver::{AddonNode, DependencyGraph, DependencyRequirement, DependencyResolution};
pub use version::{Version, VersionComparator, VersionRange};

pub fn crate_name() -> &'static str {
    "crayon-orm"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addon_id_and_version_validation() {
        assert!(validate_addon_id("crayon.isp.radius").is_ok());
        assert!(validate_addon_id("INVALID ID").is_err());
        let v = Version::parse("1.2.3").unwrap();
        let range = VersionRange::parse(">=1.0.0").unwrap();
        assert!(range.matches(&v));
    }
}
