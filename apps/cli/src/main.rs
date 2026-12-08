//! CRAYON Command Line Interface (`apps/cli`, M04/M21).

use clap::{Parser, Subcommand};
use crayon_business::ReachRegistry;
use crayon_core::ErrorClass;
use crayon_orm::{validate_addon_id, validate_permission};

/// All 12 CRAYON universes, in canonical order.
pub const UNIVERSES: [&str; 12] = [
    "U01-CORE",
    "U02-AI",
    "U03-AGENT",
    "U04-DEVELOPER",
    "U05-AUTOMATION",
    "U06-WORK",
    "U07-KNOWLEDGE",
    "U08-CLOUD",
    "U09-NETWORK",
    "U10-BUSINESS",
    "U11-GROWTH",
    "U12-OBSERVABILITY",
];

#[derive(Debug, Parser)]
#[command(name = "crayon", version, about = "CRAYON — COLORING UNIVERSE CLI")]
pub struct Cli {
    /// Emit machine-readable JSON instead of plain text (global flag).
    #[arg(long, global = true)]
    pub json: bool,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Print workspace kernel diagnostics.
    Doctor,
    /// Print overall workspace status.
    Status,
    /// List all 12 CRAYON universes.
    Universes,
    /// Validate an add-on identifier against ORM rules.
    CheckAddon { id: String },
    /// Validate a permission declaration (`namespace.action[.scope]`).
    CheckPermission { perm: String },
    /// Inspect CRAYON Agent-Reach multi-channel diagnostics and registry.
    Reach {
        #[command(subcommand)]
        action: ReachAction,
    },
}

#[derive(Debug, Subcommand)]
pub enum ReachAction {
    /// Run diagnostic probe across all Agent-Reach channels.
    Doctor,
    /// List configured Agent-Reach channels and tiers.
    Channels,
}

/// Render a command as plain-text output.
pub fn execute(cmd: Command) -> anyhow::Result<String> {
    match cmd {
        Command::Doctor => Ok(format!(
            "crayon-core={}; taxonomy={}; orm=ready; status=ok",
            env!("CARGO_PKG_VERSION"),
            ErrorClass::Validation.as_str()
        )),
        Command::Status => Ok(format!(
            "status=ok; universes={}; taxonomy={}",
            UNIVERSES.len(),
            ErrorClass::Validation.as_str()
        )),
        Command::Universes => Ok(UNIVERSES.join(",")),
        Command::CheckAddon { id } => {
            validate_addon_id(&id)?;
            Ok(format!("valid addon id `{id}`"))
        }
        Command::CheckPermission { perm } => {
            validate_permission(&perm)?;
            Ok(format!("valid permission `{perm}`"))
        }
        Command::Reach { action } => {
            let reg = ReachRegistry::with_defaults();
            match action {
                ReachAction::Doctor => {
                    let report = reg.doctor();
                    Ok(format!(
                        "reach_total={}; ready={}; missing_binary={}",
                        report.total_channels, report.ready_count, report.missing_binary_count
                    ))
                }
                ReachAction::Channels => {
                    let ids: Vec<String> = reg.channels().into_iter().map(|c| c.id).collect();
                    Ok(ids.join(","))
                }
            }
        }
    }
}

/// Render a command as machine-readable JSON (for the global `--json` flag).
pub fn execute_json(cmd: Command) -> anyhow::Result<String> {
    let value = match cmd {
        Command::Doctor => serde_json::json!({
            "command": "doctor",
            "status": "ok",
            "version": env!("CARGO_PKG_VERSION"),
            "taxonomy": ErrorClass::Validation.as_str(),
            "orm": "ready",
        }),
        Command::Status => serde_json::json!({
            "command": "status",
            "status": "ok",
            "universes": UNIVERSES.len(),
            "taxonomy": ErrorClass::Validation.as_str(),
        }),
        Command::Universes => serde_json::json!({
            "command": "universes",
            "count": UNIVERSES.len(),
            "universes": UNIVERSES,
        }),
        Command::CheckAddon { id } => {
            validate_addon_id(&id)?;
            serde_json::json!({ "command": "check-addon", "id": id, "valid": true })
        }
        Command::CheckPermission { perm } => {
            validate_permission(&perm)?;
            serde_json::json!({ "command": "check-permission", "perm": perm, "valid": true })
        }
        Command::Reach { action } => {
            let reg = ReachRegistry::with_defaults();
            match action {
                ReachAction::Doctor => serde_json::to_value(reg.doctor_envelope())?,
                ReachAction::Channels => serde_json::to_value(reg.channels_envelope())?,
            }
        }
    };
    Ok(serde_json::to_string_pretty(&value)?)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let out = if cli.json {
        execute_json(cli.command)?
    } else {
        execute(cli.command)?
    };
    println!("{out}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_parses_and_validates_addon_ids() {
        let parsed = Cli::try_parse_from(["crayon", "check-addon", "crayon.core.audit"]).unwrap();
        let msg = execute(parsed.command).unwrap();
        assert!(msg.contains("valid addon id"));
        assert!(execute(Command::CheckAddon { id: "bad".into() }).is_err());
    }

    #[test]
    fn doctor_reports_ready_kernel() {
        let out = execute(Command::Doctor).unwrap();
        assert!(out.contains("orm=ready"));
        assert!(out.contains("status=ok"));
        assert!(out.contains("taxonomy=validation"));

        let json: serde_json::Value =
            serde_json::from_str(&execute_json(Command::Doctor).unwrap()).unwrap();
        assert_eq!(json["command"], "doctor");
        assert_eq!(json["status"], "ok");
        assert_eq!(json["orm"], "ready");
    }

    #[test]
    fn status_reports_all_universes() {
        let out = execute(Command::Status).unwrap();
        assert!(out.contains("status=ok"));
        assert!(out.contains("universes=12"));

        let json: serde_json::Value =
            serde_json::from_str(&execute_json(Command::Status).unwrap()).unwrap();
        assert_eq!(json["universes"], 12);
    }

    #[test]
    fn universes_lists_twelve_ids() {
        let out = execute(Command::Universes).unwrap();
        let ids: Vec<&str> = out.split(',').collect();
        assert_eq!(ids.len(), 12);
        assert_eq!(ids[0], "U01-CORE");
        assert_eq!(ids[11], "U12-OBSERVABILITY");

        let json: serde_json::Value =
            serde_json::from_str(&execute_json(Command::Universes).unwrap()).unwrap();
        assert_eq!(json["count"], 12);
        assert_eq!(json["universes"].as_array().unwrap().len(), 12);
    }

    #[test]
    fn check_permission_validates_forms() {
        let parsed =
            Cli::try_parse_from(["crayon", "check-permission", "addon.install"]).unwrap();
        let msg = execute(parsed.command).unwrap();
        assert!(msg.contains("valid permission"));

        assert!(execute(Command::CheckPermission {
            perm: "single".into()
        })
        .is_err());
        assert!(execute(Command::CheckPermission {
            perm: "a.b.c.d".into()
        })
        .is_err());
        assert!(execute(Command::CheckPermission {
            perm: "ok.legit.scope".into()
        })
        .is_ok());
    }

    #[test]
    fn json_flag_is_global_and_applies_to_commands() {
        let parsed = Cli::try_parse_from(["crayon", "--json", "status"]).unwrap();
        assert!(parsed.json);
        let json: serde_json::Value = serde_json::from_str(&execute_json(parsed.command).unwrap()).unwrap();
        assert_eq!(json["command"], "status");

        // Flag may also appear after the subcommand thanks to `global = true`.
        let parsed = Cli::try_parse_from(["crayon", "doctor", "--json"]).unwrap();
        assert!(parsed.json);
        assert!(matches!(parsed.command, Command::Doctor));

        // Without the flag, plain text is used and is not JSON.
        let parsed = Cli::try_parse_from(["crayon", "universes"]).unwrap();
        assert!(!parsed.json);
        assert!(execute(parsed.command).unwrap().starts_with("U01-CORE"));
    }

    #[test]
    fn json_output_for_invalid_addon_is_an_error() {
        assert!(execute_json(Command::CheckAddon { id: "BAD ID".into() }).is_err());
        let json: serde_json::Value =
            serde_json::from_str(&execute_json(Command::CheckAddon { id: "a.b".into() }).unwrap())
                .unwrap();
        assert_eq!(json["valid"], true);
        assert_eq!(json["id"], "a.b");
    }

    #[test]
    fn reach_doctor_and_channels_emit_json_envelope() {
        let parsed = Cli::try_parse_from(["crayon", "--json", "reach", "doctor"]).unwrap();
        let json: serde_json::Value =
            serde_json::from_str(&execute_json(parsed.command).unwrap()).unwrap();
        assert_eq!(json["schema_version"], "1.0.0");
        assert_eq!(json["ok"], true);
        assert_eq!(json["action"], "doctor");
        assert_eq!(json["items"].as_array().unwrap().len(), 10);

        let parsed = Cli::try_parse_from(["crayon", "reach", "channels", "--json"]).unwrap();
        let ch_json: serde_json::Value =
            serde_json::from_str(&execute_json(parsed.command).unwrap()).unwrap();
        assert_eq!(ch_json["action"], "channels");
        assert_eq!(ch_json["items"].as_array().unwrap().len(), 10);
    }

    #[test]
    fn reach_plain_text_summarizes_channels() {
        let doc = execute(Command::Reach { action: ReachAction::Doctor }).unwrap();
        assert!(doc.contains("reach_total=10"));
        let ch = execute(Command::Reach { action: ReachAction::Channels }).unwrap();
        assert!(ch.contains("web"));
        assert!(ch.contains("email_inbox"));
    }
}
