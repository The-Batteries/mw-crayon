//! Add-on manifest parsing and validation.
//!
//! The manifest mirrors BLUEPRINT §45.1 and is intentionally strict: unknown
//! sections and unknown fields are rejected so typos never silently disable
//! a capability or a lifecycle hook.

use std::collections::BTreeSet;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::error::{OrmError, OrmResult};
use crate::version::{Version, VersionRange};

/// Capabilities an add-on may declare.
pub const ALLOWED_CAPABILITIES: &[&str] = &[
    "models",
    "routes",
    "permissions",
    "events",
    "jobs",
    "menus",
    "migrations",
];

/// Identity and compatibility metadata of an add-on.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddonIdentity {
    /// Stable dotted identifier, e.g. `crayon.demo.catalog`.
    pub id: String,
    /// Human readable name.
    pub name: String,
    /// Semantic version.
    pub version: String,
    /// CRAYON API compatibility range.
    pub api_compatibility: String,
    /// Optional description.
    #[serde(default)]
    pub description: Option<String>,
    /// Optional license identifier.
    #[serde(default)]
    pub license: Option<String>,
}

/// Ownership metadata.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddonOwnership {
    /// Owning team.
    pub team: String,
    /// Optional contact address.
    #[serde(default)]
    pub contact: Option<String>,
}

/// Declared dependencies.
#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddonDependencies {
    /// Mandatory dependencies.
    #[serde(default)]
    pub required: Vec<String>,
    /// Optional dependencies.
    #[serde(default)]
    pub optional: Vec<String>,
}

/// Declared capabilities.
#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddonCapabilities {
    #[serde(default)]
    pub models: bool,
    #[serde(default)]
    pub routes: bool,
    #[serde(default)]
    pub permissions: bool,
    #[serde(default)]
    pub events: bool,
    #[serde(default)]
    pub jobs: bool,
    #[serde(default)]
    pub menus: bool,
    #[serde(default)]
    pub migrations: bool,
}

/// Permission declarations.
#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddonPermissions {
    /// Permissions the add-on requires to operate.
    #[serde(default)]
    pub requested: Vec<String>,
}

/// Lifecycle feature switches.
#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddonLifecycleFlags {
    #[serde(default)]
    pub install: bool,
    #[serde(default)]
    pub upgrade: bool,
    #[serde(default)]
    pub deactivate: bool,
    #[serde(default)]
    pub uninstall: bool,
}

/// A parsed and validated add-on manifest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddonManifest {
    pub addon: AddonIdentity,
    pub ownership: AddonOwnership,
    #[serde(default)]
    pub dependencies: AddonDependencies,
    #[serde(default)]
    pub capabilities: AddonCapabilities,
    #[serde(default)]
    pub permissions: AddonPermissions,
    #[serde(default)]
    pub lifecycle: AddonLifecycleFlags,
}

impl AddonManifest {
    /// Parses a manifest from TOML text.
    pub fn parse(source: &str) -> OrmResult<Self> {
        let raw: RawManifest = toml::from_str(source)
            .map_err(|err| OrmError::InvalidManifest(format!("malformed TOML: {err}")))?;
        let manifest = AddonManifest {
            addon: raw.addon,
            ownership: raw.ownership,
            dependencies: raw.dependencies,
            capabilities: raw.capabilities,
            permissions: raw.permissions,
            lifecycle: raw.lifecycle,
        };
        manifest.validate()?;
        Ok(manifest)
    }

    /// Validates identity, versions, capabilities and permission syntax.
    pub fn validate(&self) -> OrmResult<()> {
        validate_addon_id(&self.addon.id)?;
        if self.addon.name.trim().is_empty() {
            return Err(OrmError::InvalidManifest(
                "addon name must not be empty".into(),
            ));
        }
        Version::parse(&self.addon.version)?;
        VersionRange::parse(&self.addon.api_compatibility)?;
        if self.ownership.team.trim().is_empty() {
            return Err(OrmError::InvalidManifest(
                "ownership.team must not be empty".into(),
            ));
        }

        let mut seen = BTreeSet::new();
        for dep in self
            .dependencies
            .required
            .iter()
            .chain(self.dependencies.optional.iter())
        {
            validate_addon_id(dep)?;
            if !seen.insert(dep) {
                return Err(OrmError::InvalidManifest(format!(
                    "dependency `{dep}` is declared more than once"
                )));
            }
        }
        if self.dependencies.required.iter().any(|d| d == &self.addon.id) {
            return Err(OrmError::InvalidManifest(format!(
                "addon `{}` cannot depend on itself",
                self.addon.id
            )));
        }

        for capability in self.capability_names() {
            if !ALLOWED_CAPABILITIES.contains(&capability.as_str()) {
                return Err(OrmError::InvalidManifest(format!(
                    "capability `{capability}` is not in the allowlist"
                )));
            }
        }

        for permission in &self.permissions.requested {
            validate_permission(permission)?;
        }

        Ok(())
    }

    /// Names of the enabled capabilities in deterministic order.
    pub fn capability_names(&self) -> Vec<String> {
        let mut names = Vec::new();
        let pairs = [
            ("models", self.capabilities.models),
            ("routes", self.capabilities.routes),
            ("permissions", self.capabilities.permissions),
            ("events", self.capabilities.events),
            ("jobs", self.capabilities.jobs),
            ("menus", self.capabilities.menus),
            ("migrations", self.capabilities.migrations),
        ];
        for (name, enabled) in pairs {
            if enabled {
                names.push(name.to_owned());
            }
        }
        names
    }

    /// Parsed semantic version.
    pub fn semver(&self) -> OrmResult<Version> {
        Version::parse(&self.addon.version)
    }

    /// Parsed API compatibility range.
    pub fn api_range(&self) -> OrmResult<VersionRange> {
        VersionRange::parse(&self.addon.api_compatibility)
    }

    /// Verifies the runtime API version satisfies the declared range.
    pub fn check_api_compatibility(&self, runtime_version: &Version) -> OrmResult<()> {
        let range = self.api_range()?;
        if range.matches(runtime_version) {
            Ok(())
        } else {
            Err(OrmError::ApiIncompatible {
                addon: self.addon.id.clone(),
                required: self.addon.api_compatibility.clone(),
                runtime: runtime_version.to_string(),
            })
        }
    }
}

/// The raw TOML shape. `deny_unknown_fields` on each section keeps typos
/// from being silently ignored.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawManifest {
    addon: AddonIdentity,
    ownership: AddonOwnership,
    #[serde(default)]
    dependencies: AddonDependencies,
    #[serde(default)]
    capabilities: AddonCapabilities,
    #[serde(default)]
    permissions: AddonPermissions,
    #[serde(default)]
    lifecycle: AddonLifecycleFlags,
}

/// Validates the stable dotted add-on identifier format.
pub fn validate_addon_id(id: &str) -> OrmResult<()> {
    if id.is_empty() {
        return Err(OrmError::InvalidManifest(
            "addon id must not be empty".into(),
        ));
    }
    if id.len() > 128 {
        return Err(OrmError::InvalidManifest(
            "addon id must not exceed 128 characters".into(),
        ));
    }
    let mut segments = id.split('.');
    let count = segments.clone().count();
    if count < 2 {
        return Err(OrmError::InvalidManifest(format!(
            "addon id `{id}` must be a dotted identifier with at least two segments"
        )));
    }
    for segment in segments.by_ref() {
        if segment.is_empty() {
            return Err(OrmError::InvalidManifest(format!(
                "addon id `{id}` contains an empty segment"
            )));
        }
        if !segment
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
        {
            return Err(OrmError::InvalidManifest(format!(
                "addon id `{id}` contains invalid characters in `{segment}`"
            )));
        }
        if segment.starts_with('-') || segment.ends_with('-') {
            return Err(OrmError::InvalidManifest(format!(
                "addon id `{id}` contains a malformed segment `{segment}`"
            )));
        }
    }
    Ok(())
}

/// Validates a permission declaration (`namespace.action[.scope]`).
pub fn validate_permission(permission: &str) -> OrmResult<()> {
    if permission.is_empty() {
        return Err(OrmError::InvalidManifest(
            "permission must not be empty".into(),
        ));
    }
    let segments: Vec<&str> = permission.split('.').collect();
    if segments.len() < 2 || segments.len() > 3 {
        return Err(OrmError::InvalidManifest(format!(
            "permission `{permission}` must have the form `namespace.action` or `namespace.action.scope`"
        )));
    }
    for segment in segments {
        if segment.is_empty()
            || !segment
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        {
            return Err(OrmError::InvalidManifest(format!(
                "permission `{permission}` contains an invalid segment `{segment}`"
            )));
        }
    }
    Ok(())
}

impl fmt::Display for AddonManifest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}@{}", self.addon.id, self.addon.version)
    }
}
