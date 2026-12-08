//! Add-on lifecycle state machine, migration planning and deactivation.
//!
//! States follow BLUEPRINT §7.8:
//! `discovered -> validated -> resolved -> install_pending -> installing ->
//! installed -> upgrade_pending -> upgrading -> installed`, with failure
//! states `failed_install`, `failed_upgrade`, `deactivation_pending`,
//! `inactive` and `uninstall_pending`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::{OrmError, OrmResult};

/// A single migration step.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationStep {
    /// Stable migration id, unique per add-on.
    pub id: String,
    /// From schema version.
    pub from: u32,
    /// To schema version.
    pub to: u32,
    /// Whether the migration drops or rewrites data irreversibly.
    pub destructive: bool,
}

impl MigrationStep {
    pub fn new(id: impl Into<String>, from: u32, to: u32, destructive: bool) -> Self {
        Self {
            id: id.into(),
            from,
            to,
            destructive,
        }
    }
}

/// The state of an add-on in the lifecycle manager.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum AddonState {
    Discovered,
    Validated,
    Resolved,
    InstallPending,
    Installing,
    Installed,
    UpgradePending,
    Upgrading,
    FailedInstall,
    FailedUpgrade,
    DeactivationPending,
    Inactive,
    UninstallPending,
}

impl AddonState {
    /// Stable string form used in diagnostics and persistence.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Discovered => "discovered",
            Self::Validated => "validated",
            Self::Resolved => "resolved",
            Self::InstallPending => "install_pending",
            Self::Installing => "installing",
            Self::Installed => "installed",
            Self::UpgradePending => "upgrade_pending",
            Self::Upgrading => "upgrading",
            Self::FailedInstall => "failed_install",
            Self::FailedUpgrade => "failed_upgrade",
            Self::DeactivationPending => "deactivation_pending",
            Self::Inactive => "inactive",
            Self::UninstallPending => "uninstall_pending",
        }
    }
}

impl std::fmt::Display for AddonState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Metadata about one add-on tracked by the lifecycle manager.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddonRecord {
    /// Stable add-on id.
    pub id: String,
    /// Current lifecycle state.
    pub state: AddonState,
    /// Last applied migration id, if any.
    pub applied_migration: Option<String>,
    /// Installed schema version, if any.
    pub installed_version: Option<u32>,
    /// Reason for the last failure, when the state is a failure state.
    pub failure_reason: Option<String>,
}

impl AddonRecord {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            state: AddonState::Discovered,
            applied_migration: None,
            installed_version: None,
            failure_reason: None,
        }
    }
}

/// The lifecycle phase a migration plan executes in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MigrationPhase {
    Install,
    Upgrade,
    Uninstall,
}

/// A fully ordered migration plan for one add-on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MigrationPlan {
    /// The add-on the plan belongs to.
    pub addon_id: String,
    /// Phase the plan executes in.
    pub phase: MigrationPhase,
    /// Deterministically ordered migration steps.
    pub steps: Vec<MigrationStep>,
    /// Whether approval is required before execution.
    pub requires_approval: bool,
}

impl MigrationPlan {
    /// Validates a migration step list.
    ///
    /// Steps must be contiguous (`to == from + 1`), unique and ordered
    /// ascending. Destructive steps trigger the approval gate.
    pub fn build(
        addon_id: &str,
        phase: MigrationPhase,
        mut steps: Vec<MigrationStep>,
    ) -> OrmResult<Self> {
        steps.sort_by_key(|s| s.from);
        let mut previous_to: Option<u32> = None;
        let mut seen = std::collections::BTreeSet::new();
        for step in &steps {
            if !seen.insert(step.id.clone()) {
                return Err(OrmError::InvalidMigrationPlan(format!(
                    "duplicate migration id `{}` in plan for `{addon_id}`",
                    step.id
                )));
            }
            if step.to <= step.from {
                return Err(OrmError::InvalidMigrationPlan(format!(
                    "migration `{}` must move forward (from {} to {})",
                    step.id, step.from, step.to
                )));
            }
            if let Some(prev) = previous_to {
                if step.from != prev {
                    return Err(OrmError::InvalidMigrationPlan(format!(
                        "migration steps for `{addon_id}` must be contiguous: step `{}` starts at {} but previous ends at {prev}",
                        step.id, step.from
                    )));
                }
            }
            previous_to = Some(step.to);
        }
        let requires_approval = steps.iter().any(|s| s.destructive);
        Ok(Self {
            addon_id: addon_id.to_owned(),
            phase,
            steps,
            requires_approval,
        })
    }

    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    /// The final schema version after the plan completes.
    pub fn target_version(&self) -> Option<u32> {
        self.steps.last().map(|s| s.to)
    }
}

/// A stable token authorising a destructive migration.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ApprovalToken(pub String);

/// The lifecycle manager drives the add-on state machine.
///
/// The manager is deliberately synchronous and in-memory: it owns the
/// transition rules, migration planning, approval gate and deactivation
/// semantics. Persistence of lifecycle state is the caller's concern.
#[derive(Clone, Debug, Default)]
pub struct AddonLifecycleManager {
    records: BTreeMap<String, AddonRecord>,
}

impl AddonLifecycleManager {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a newly discovered add-on.
    pub fn register(&mut self, id: &str) -> OrmResult<()> {
        if self.records.contains_key(id) {
            return Err(OrmError::DuplicateRegistration(format!(
                "add-on `{id}` is already tracked"
            )));
        }
        self.records.insert(id.to_owned(), AddonRecord::new(id));
        Ok(())
    }

    /// Returns the record of an add-on.
    pub fn record(&self, id: &str) -> Option<&AddonRecord> {
        self.records.get(id)
    }

    /// Records in deterministic id order.
    pub fn records(&self) -> impl Iterator<Item = &AddonRecord> {
        self.records.values()
    }

    /// Applies a validated state transition.
    pub fn transition(&mut self, id: &str, to: AddonState) -> OrmResult<()> {
        let record = self
            .records
            .get_mut(id)
            .ok_or_else(|| OrmError::AddonNotFound(id.to_owned()))?;
        if !can_transition(record.state, to) {
            return Err(OrmError::InvalidStateTransition {
                addon: id.to_owned(),
                from: record.state.as_str().to_owned(),
                to: to.as_str().to_owned(),
            });
        }
        record.state = to;
        if matches!(
            to,
            AddonState::Installed
                | AddonState::Inactive
                | AddonState::FailedInstall
                | AddonState::FailedUpgrade
        ) {
            record.failure_reason = None;
        }
        Ok(())
    }

    /// Marks a failure with a recoverable failure state.
    pub fn fail(&mut self, id: &str, state: AddonState, reason: impl Into<String>) -> OrmResult<()> {
        if !matches!(state, AddonState::FailedInstall | AddonState::FailedUpgrade) {
            return Err(OrmError::InvalidStateTransition {
                addon: id.to_owned(),
                from: "any".to_owned(),
                to: state.as_str().to_owned(),
            });
        }
        let record = self
            .records
            .get_mut(id)
            .ok_or_else(|| OrmError::AddonNotFound(id.to_owned()))?;
        record.state = state;
        record.failure_reason = Some(reason.into());
        Ok(())
    }

    /// Recovers from a failed install: rewinds to a recoverable state.
    ///
    /// `recover_install` keeps the add-on in `install_pending` so installation
    /// can be retried; the failure reason is preserved on the record until the
    /// retry succeeds.
    pub fn recover_install(&mut self, id: &str) -> OrmResult<()> {
        let record = self
            .records
            .get_mut(id)
            .ok_or_else(|| OrmError::AddonNotFound(id.to_owned()))?;
        match record.state {
            AddonState::FailedInstall => {
                record.state = AddonState::InstallPending;
                Ok(())
            }
            other => Err(OrmError::InvalidStateTransition {
                addon: id.to_owned(),
                from: other.as_str().to_owned(),
                to: AddonState::InstallPending.as_str().to_owned(),
            }),
        }
    }

    /// Marks the last migration id as applied.
    pub fn record_migration(&mut self, id: &str, step: &MigrationStep) -> OrmResult<()> {
        let record = self
            .records
            .get_mut(id)
            .ok_or_else(|| OrmError::AddonNotFound(id.to_owned()))?;
        record.applied_migration = Some(step.id.clone());
        record.installed_version = Some(step.to);
        Ok(())
    }

    /// Checks the destructive-migration approval gate.
    pub fn approval_required(&self, plan: &MigrationPlan) -> bool {
        plan.requires_approval
    }

    /// Verifies the approval token matches the plan before execution.
    pub fn verify_approval(
        &self,
        plan: &MigrationPlan,
        token: Option<&ApprovalToken>,
    ) -> OrmResult<()> {
        if !plan.requires_approval {
            return Ok(());
        }
        let Some(token) = token else {
            return Err(OrmError::ApprovalRequired(format!(
                "add-on `{}` requires approval for destructive migration",
                plan.addon_id
            )));
        };
        let expected = approval_token_for(plan);
        if token.0 == expected {
            Ok(())
        } else {
            Err(OrmError::ApprovalRequired(format!(
                "approval token mismatch for add-on `{}`",
                plan.addon_id
            )))
        }
    }

    /// Deactivates an add-on without deleting user data.
    ///
    /// Deactivation keeps data intact: only runtime registration (routes,
    /// event handlers, permissions) is torn down. The add-on record remains
    /// in `inactive` and can be reactivated later.
    pub fn deactivate(&mut self, id: &str) -> OrmResult<()> {
        let record = self
            .records
            .get_mut(id)
            .ok_or_else(|| OrmError::AddonNotFound(id.to_owned()))?;
        match record.state {
            AddonState::Installed | AddonState::Inactive => {
                record.state = AddonState::DeactivationPending;
                Ok(())
            }
            other => Err(OrmError::InvalidStateTransition {
                addon: id.to_owned(),
                from: other.as_str().to_owned(),
                to: AddonState::DeactivationPending.as_str().to_owned(),
            }),
        }
    }

    /// Completes a deactivation.
    pub fn complete_deactivation(&mut self, id: &str) -> OrmResult<()> {
        self.transition(id, AddonState::Inactive)
    }

    /// Reactivates an inactive add-on.
    pub fn reactivate(&mut self, id: &str) -> OrmResult<()> {
        self.transition(id, AddonState::Installed)
    }
}

/// Builds the deterministic approval token for a plan.
pub fn approval_token_for(plan: &MigrationPlan) -> String {
    use std::fmt::Write;
    let mut digest = String::new();
    let _ = write!(digest, "{}:{}:", plan.addon_id, plan.phase_letter());
    for step in &plan.steps {
        let _ = write!(digest, "{}:{}->{}:{};", step.id, step.from, step.to, step.destructive);
    }
    format!("approval-{:x}", stable_hash(&digest))
}

impl MigrationPlan {
    fn phase_letter(&self) -> char {
        match self.phase {
            MigrationPhase::Install => 'i',
            MigrationPhase::Upgrade => 'u',
            MigrationPhase::Uninstall => 'x',
        }
    }
}

/// Small FNV-1a hash used to derive stable approval tokens.
fn stable_hash(input: &str) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in input.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// Transition table of the add-on lifecycle state machine.
pub fn can_transition(from: AddonState, to: AddonState) -> bool {
    use AddonState::*;
    match (from, to) {
        // Discovery and validation.
        (Discovered, Validated) => true,
        (Validated, Resolved) => true,
        (Validated, FailedInstall) => true,
        (Resolved, InstallPending) => true,
        // Installation.
        (InstallPending, Installing) => true,
        (Installing, Installed) => true,
        (Installing, FailedInstall) => true,
        (InstallPending, FailedInstall) => true,
        // Recoverable failed install.
        (FailedInstall, InstallPending) => true,
        (FailedInstall, FailedInstall) => true,
        (FailedInstall, Installed) => true,
        // Upgrade.
        (Installed, UpgradePending) => true,
        (UpgradePending, Upgrading) => true,
        (Upgrading, Installed) => true,
        (Upgrading, FailedUpgrade) => true,
        (UpgradePending, FailedUpgrade) => true,
        (FailedUpgrade, UpgradePending) => true,
        (FailedUpgrade, FailedUpgrade) => true,
        (FailedUpgrade, Installed) => true,
        // Deactivation (data preserving).
        (Installed, DeactivationPending) => true,
        (Inactive, DeactivationPending) => true,
        (DeactivationPending, Inactive) => true,
        (DeactivationPending, Installed) => true,
        (Inactive, Installed) => true,
        // Uninstall.
        (Inactive, UninstallPending) => true,
        (Installed, UninstallPending) => true,
        (UninstallPending, Inactive) => true,
        (UninstallPending, FailedInstall) => true,
        // Diagnose/repair.
        (FailedInstall, Validated) => true,
        (FailedUpgrade, Validated) => true,
        _ => false,
    }
}
