use std::collections::{BTreeSet, HashMap};
use std::fmt;

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::identity::ActorType;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConfigScope {
    Global,
    Organization(String),
    Workspace {
        organization_id: String,
        workspace_id: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "snake_case")]
pub enum ConfigValue {
    String(String),
    Integer(i64),
    Boolean(bool),
    Decimal(Decimal),
    Json(serde_json::Value),
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfigurationEntry {
    pub key: String,
    pub value: ConfigValue,
    pub scope: ConfigScope,
    pub is_sensitive: bool,
    pub description: String,
    pub updated_at: DateTime<Utc>,
    pub updated_by: String,
}

impl fmt::Debug for ConfigurationEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut s = f.debug_struct("ConfigurationEntry");
        s.field("key", &self.key).field("scope", &self.scope);
        if self.is_sensitive {
            s.field("value", &"[REDACTED]");
        } else {
            s.field("value", &self.value);
        }
        s.field("is_sensitive", &self.is_sensitive)
            .field("updated_at", &self.updated_at)
            .field("updated_by", &self.updated_by)
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FeatureFlag {
    pub key: String,
    pub enabled: bool,
    pub organization_id: Option<String>,
    pub workspace_id: Option<String>,
    pub allowed_actor_types: BTreeSet<ActorType>,
    pub description: String,
}

#[derive(Debug, Default)]
pub struct ConfigRegistry {
    entries: HashMap<(String, ConfigScope), ConfigurationEntry>,
    flags: Vec<FeatureFlag>,
}

impl ConfigRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_entry(&mut self, entry: ConfigurationEntry) {
        self.entries
            .insert((entry.key.clone(), entry.scope.clone()), entry);
    }

    pub fn get_entry(
        &self,
        key: &str,
        organization_id: Option<&str>,
        workspace_id: Option<&str>,
    ) -> Option<&ConfigurationEntry> {
        if let (Some(org), Some(ws)) = (organization_id, workspace_id)
            && let Some(entry) = self.entries.get(&(
                key.to_string(),
                ConfigScope::Workspace {
                    organization_id: org.to_string(),
                    workspace_id: ws.to_string(),
                },
            ))
        {
            return Some(entry);
        }
        if let Some(org) = organization_id
            && let Some(entry) = self
                .entries
                .get(&(key.to_string(), ConfigScope::Organization(org.to_string())))
        {
            return Some(entry);
        }
        self.entries.get(&(key.to_string(), ConfigScope::Global))
    }

    pub fn set_flag(&mut self, flag: FeatureFlag) {
        self.flags.retain(|f| {
            !(f.key == flag.key
                && f.organization_id == flag.organization_id
                && f.workspace_id == flag.workspace_id)
        });
        self.flags.push(flag);
    }

    pub fn is_flag_enabled(
        &self,
        key: &str,
        organization_id: Option<&str>,
        workspace_id: Option<&str>,
        actor_type: ActorType,
    ) -> bool {
        // Workspace override -> Org override -> Global
        let candidate = self
            .flags
            .iter()
            .find(|f| {
                f.key == key
                    && f.organization_id.as_deref() == organization_id
                    && f.workspace_id.as_deref() == workspace_id
                    && workspace_id.is_some()
            })
            .or_else(|| {
                self.flags.iter().find(|f| {
                    f.key == key
                        && f.organization_id.as_deref() == organization_id
                        && f.workspace_id.is_none()
                        && organization_id.is_some()
                })
            })
            .or_else(|| {
                self.flags
                    .iter()
                    .find(|f| f.key == key && f.organization_id.is_none() && f.workspace_id.is_none())
            });

        match candidate {
            Some(flag) if flag.enabled => {
                flag.allowed_actor_types.is_empty()
                    || flag.allowed_actor_types.contains(&actor_type)
            }
            _ => false,
        }
    }
}
