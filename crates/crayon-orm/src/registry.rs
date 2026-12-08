//! Model, field and relation metadata registry.
//!
//! The registry is deterministic (all maps are ordered), rejects collisions
//! eagerly and performs a final readiness pass that validates relation
//! targets, detects cyclic relations and rejects incompatible model
//! extensions.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crayon_core::money::Currency;
use serde::{Deserialize, Serialize};

use crate::error::{OrmError, OrmResult};

/// The relation flavour of a field.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RelationType {
    /// A single target record.
    Many2One {
        target: String,
        #[serde(default)]
        on_delete: OnDelete,
    },
    /// A collection of target records owned by the source record.
    One2Many {
        target: String,
        #[serde(default)]
        inverse: Option<String>,
    },
    /// A collection of target records linked through an intermediate model.
    Many2Many {
        target: String,
        #[serde(default)]
        through: Option<String>,
    },
}

/// Referential action taken when a related record is removed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum OnDelete {
    /// Reject removal of a referenced record.
    #[default]
    Restrict,
    /// Set the relation to null.
    SetNull,
    /// Remove the related record as well.
    Cascade,
}

/// Concrete type of a field.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FieldType {
    /// Bounded or unbounded text.
    String {
        #[serde(default)]
        max_length: Option<u32>,
    },
    /// Unbounded multi-line text.
    Text,
    /// Boolean flag.
    Boolean,
    /// Integer, optionally unsigned.
    Integer {
        #[serde(default = "default_true")]
        signed: bool,
    },
    /// Fixed-point decimal with explicit precision and scale.
    Decimal {
        precision: u32,
        scale: u32,
    },
    /// Exact monetary decimal with explicit precision and currency.
    Money {
        precision: u32,
        currency: Currency,
    },
    /// Calendar date without timezone.
    Date,
    /// UTC timestamp; display timezone is a presentation concern.
    TimestampUtc,
    /// UUID identifier.
    Uuid,
    /// Closed set of string variants.
    Enum {
        variants: Vec<String>,
    },
    /// JSON document with a schema version.
    Json {
        schema_version: u32,
    },
    /// Binary payload or opaque file reference.
    Binary,
    /// Relation to another model.
    Relation(RelationType),
}

fn default_true() -> bool {
    true
}

impl FieldType {
    /// Stable discriminator used in diagnostics and serialization contracts.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::String { .. } => "string",
            Self::Text => "text",
            Self::Boolean => "boolean",
            Self::Integer { .. } => "integer",
            Self::Decimal { .. } => "decimal",
            Self::Money { .. } => "money",
            Self::Date => "date",
            Self::TimestampUtc => "timestamp_utc",
            Self::Uuid => "uuid",
            Self::Enum { .. } => "enum",
            Self::Json { .. } => "json",
            Self::Binary => "binary",
            Self::Relation(_) => "relation",
        }
    }

    /// True for relation fields.
    pub fn is_relation(&self) -> bool {
        matches!(self, Self::Relation(_))
    }

    /// Returns the relation descriptor of a relation field.
    pub fn relation(&self) -> Option<&RelationType> {
        match self {
            Self::Relation(rel) => Some(rel),
            _ => None,
        }
    }

    /// Returns the target model of a relation field.
    pub fn relation_target(&self) -> Option<&str> {
        match self {
            Self::Relation(RelationType::Many2One { target, .. })
            | Self::Relation(RelationType::One2Many { target, .. })
            | Self::Relation(RelationType::Many2Many { target, .. }) => Some(target),
            _ => None,
        }
    }
}

/// Computed field metadata.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComputedField {
    /// Declarative expression evaluated by the runtime (never arbitrary code).
    pub expression: String,
    /// Whether the computed value is persisted.
    #[serde(default)]
    stored: bool,
    /// Field names the computation depends on.
    #[serde(default)]
    pub depends_on: Vec<String>,
}

impl ComputedField {
    pub fn new(expression: impl Into<String>, depends_on: Vec<String>) -> Self {
        Self {
            expression: expression.into(),
            stored: false,
            depends_on,
        }
    }

    /// Marks the computed field as persisted.
    pub fn stored(mut self, stored: bool) -> Self {
        self.stored = stored;
        self
    }

    pub fn is_stored(&self) -> bool {
        self.stored
    }
}

/// A single field of a model.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldDescriptor {
    /// Field name, unique within its model.
    pub name: String,
    /// Field type.
    #[serde(rename = "type")]
    pub field_type: FieldType,
    /// Whether a value must be supplied.
    #[serde(default)]
    pub required: bool,
    /// Whether the field is immutable through normal writes.
    #[serde(default)]
    pub readonly: bool,
    /// Whether values must be unique across records.
    #[serde(default)]
    pub unique: bool,
    /// Whether an index should be maintained for this field.
    #[serde(default)]
    pub indexed: bool,
    /// Computed-field metadata, when the field is derived.
    #[serde(default)]
    pub computed: Option<ComputedField>,
    /// Human readable help text.
    #[serde(default)]
    pub help: Option<String>,
    /// Optional deprecation note.
    #[serde(default)]
    pub deprecated: bool,
}

impl FieldDescriptor {
    /// Creates a field descriptor with default metadata.
    pub fn new(name: impl Into<String>, field_type: FieldType) -> Self {
        Self {
            name: name.into(),
            field_type,
            required: false,
            readonly: false,
            unique: false,
            indexed: false,
            computed: None,
            help: None,
            deprecated: false,
        }
    }

    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    pub fn readonly(mut self, readonly: bool) -> Self {
        self.readonly = readonly;
        self
    }

    pub fn unique(mut self, unique: bool) -> Self {
        self.unique = unique;
        self
    }

    pub fn indexed(mut self, indexed: bool) -> Self {
        self.indexed = indexed;
        self
    }

    pub fn computed(mut self, computed: ComputedField) -> Self {
        self.field_type = FieldType::Boolean;
        self.readonly = true;
        self.computed = Some(computed);
        self
    }
}

/// The nature of a model registration.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ModelKind {
    /// A regular persisted model.
    #[default]
    Concrete,
    /// A model used only as a template for extensions.
    Prototype,
    /// A model providing shared behaviour without its own table.
    Abstract,
}

/// A registered model and its fields.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelDescriptor {
    /// Stable dotted model identifier, e.g. `catalog.product`.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Model nature.
    #[serde(default)]
    pub kind: ModelKind,
    /// Whether other add-ons may extend this model.
    #[serde(default = "default_true")]
    pub extendable: bool,
    /// Schema version of the model.
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    /// Fields keyed by field name.
    pub fields: BTreeMap<String, FieldDescriptor>,
}

fn default_schema_version() -> u32 {
    1
}

impl ModelDescriptor {
    /// Creates an empty concrete model.
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            kind: ModelKind::Concrete,
            extendable: true,
            schema_version: 1,
            fields: BTreeMap::new(),
        }
    }

    /// Adds a field, rejecting duplicate field names.
    pub fn with_field(mut self, field: FieldDescriptor) -> OrmResult<Self> {
        if self.fields.contains_key(&field.name) {
            return Err(OrmError::FieldCollision {
                model: self.id.clone(),
                field: field.name.clone(),
            });
        }
        self.fields.insert(field.name.clone(), field);
        Ok(self)
    }

    /// Adds a field, panicking on collision. Intended for static definitions.
    pub fn field(mut self, field: FieldDescriptor) -> Self {
        let name = field.name.clone();
        assert!(
            !self.fields.contains_key(&name),
            "duplicate field `{name}` on model `{}`",
            self.id
        );
        self.fields.insert(name, field);
        self
    }

    /// Field names in deterministic order.
    pub fn field_names(&self) -> Vec<&str> {
        self.fields.keys().map(String::as_str).collect()
    }
}

/// A deterministic registry of models and their fields.
#[derive(Clone, Debug, Default)]
pub struct ModelRegistry {
    models: BTreeMap<String, ModelDescriptor>,
    ready: bool,
}

impl ModelRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a model, rejecting duplicate identifiers.
    pub fn register_model(&mut self, model: ModelDescriptor) -> OrmResult<()> {
        if self.models.contains_key(&model.id) {
            return Err(OrmError::ModelCollision(model.id));
        }
        self.ready = false;
        self.models.insert(model.id.clone(), model);
        Ok(())
    }

    /// Returns the model with the given id.
    pub fn model(&self, id: &str) -> Option<&ModelDescriptor> {
        self.models.get(id)
    }

    /// Returns all models in deterministic identifier order.
    pub fn models(&self) -> impl Iterator<Item = &ModelDescriptor> {
        self.models.values()
    }

    /// Number of registered models.
    pub fn len(&self) -> usize {
        self.models.len()
    }

    pub fn is_empty(&self) -> bool {
        self.models.is_empty()
    }

    /// Extends an existing model with additional fields.
    ///
    /// The extension must be compatible: the base model must be extendable and
    /// every added field must be new. Replacing a field with an incompatible
    /// type is rejected.
    pub fn extend_model(
        &mut self,
        base_id: &str,
        extension: &ModelDescriptor,
    ) -> OrmResult<()> {
        let base = self
            .models
            .get_mut(base_id)
            .ok_or_else(|| OrmError::MissingModel(base_id.to_owned()))?;
        if !base.extendable {
            return Err(OrmError::IncompatibleExtension {
                model: base_id.to_owned(),
                reason: "base model is not extendable".into(),
            });
        }
        if base.kind == ModelKind::Concrete && extension.kind != ModelKind::Concrete {
            return Err(OrmError::IncompatibleExtension {
                model: base_id.to_owned(),
                reason: "extension kind differs from the concrete base model".into(),
            });
        }
        for (name, field) in &extension.fields {
            if let Some(existing) = base.fields.get(name) {
                if !types_are_compatible(&existing.field_type, &field.field_type) {
                    return Err(OrmError::IncompatibleExtension {
                        model: base_id.to_owned(),
                        reason: format!(
                            "field `{name}` already exists with incompatible type `{}` (extension declares `{}`)",
                            existing.field_type.kind(),
                            field.field_type.kind()
                        ),
                    });
                }
                return Err(OrmError::IncompatibleExtension {
                    model: base_id.to_owned(),
                    reason: format!("field `{name}` is already defined and cannot be redefined"),
                });
            }
        }
        for (name, field) in &extension.fields {
            base.fields.insert(name.clone(), field.clone());
        }
        base.schema_version = base.schema_version.max(extension.schema_version);
        self.ready = false;
        Ok(())
    }

    /// Validates the whole registry and marks it ready.
    ///
    /// Checks relation targets exist and that the relation graph is acyclic.
    pub fn mark_ready(&mut self) -> OrmResult<()> {
        self.validate_relations()?;
        self.ready = true;
        Ok(())
    }

    /// True when the registry passed its readiness validation.
    pub fn is_ready(&self) -> bool {
        self.ready
    }

    /// Validates relation targets and detects cyclic relations.
    pub fn validate_relations(&self) -> OrmResult<()> {
        for model in self.models.values() {
            for field in model.fields.values() {
                let Some(target) = field.field_type.relation_target() else {
                    continue;
                };
                if !self.models.contains_key(target) {
                    return Err(OrmError::MissingRelationTarget {
                        model: model.id.clone(),
                        field: field.name.clone(),
                        target: target.to_owned(),
                    });
                }
            }
        }
        self.detect_relation_cycles()
    }

    /// Detects cycles in the relation graph.
    ///
    /// Self-references are allowed (for example a parent/child hierarchy) but
    /// cycles spanning multiple models are rejected because they make eager
    /// loading and cascading deletes ambiguous.
    pub fn detect_relation_cycles(&self) -> OrmResult<()> {
        let mut adjacency: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for model in self.models.values() {
            let entry = adjacency.entry(model.id.clone()).or_default();
            for field in model.fields.values() {
                if let Some(target) = field.field_type.relation_target() {
                    // Direct self references (parent/child hierarchies) are
                    // legal and are therefore not part of the cycle graph.
                    if target != model.id && self.models.contains_key(target) {
                        entry.insert(target.to_owned());
                    }
                }
            }
        }

        #[derive(Clone, Copy, PartialEq)]
        enum Mark {
            Unvisited,
            InProgress,
            Done,
        }

        fn visit(
            node: &str,
            adjacency: &BTreeMap<String, BTreeSet<String>>,
            marks: &mut BTreeMap<String, Mark>,
            stack: &mut Vec<String>,
        ) -> OrmResult<()> {
            match marks.get(node).copied().unwrap_or(Mark::Unvisited) {
                Mark::Done => return Ok(()),
                Mark::InProgress => {
                    let start = stack.iter().position(|n| n == node).unwrap_or(0);
                    let mut cycle: Vec<String> = stack[start..].to_vec();
                    cycle.push(node.to_owned());
                    return Err(OrmError::CyclicRelation(cycle.join(" -> ")));
                }
                Mark::Unvisited => {}
            }
            marks.insert(node.to_owned(), Mark::InProgress);
            stack.push(node.to_owned());
            if let Some(next) = adjacency.get(node) {
                for child in next {
                    visit(child, adjacency, marks, stack)?;
                }
            }
            stack.pop();
            marks.insert(node.to_owned(), Mark::Done);
            Ok(())
        }

        let mut marks: BTreeMap<String, Mark> = adjacency
            .keys()
            .map(|k| (k.clone(), Mark::Unvisited))
            .collect();
        let mut stack: Vec<String> = Vec::new();

        for node in adjacency.keys() {
            visit(node, &adjacency, &mut marks, &mut stack)?;
        }
        Ok(())
    }
}

/// Determines whether an extension field type may replace an existing one.
fn types_are_compatible(existing: &FieldType, candidate: &FieldType) -> bool {
    if existing == candidate {
        return true;
    }
    match (existing, candidate) {
        // Widening a string bound is compatible.
        (
            FieldType::String { max_length: left },
            FieldType::String { max_length: right },
        ) => match (left, right) {
            (None, Some(_)) => true,
            (Some(a), Some(b)) => b >= a,
            _ => false,
        },
        // Money and decimal are distinct on purpose: a monetary field always
        // carries an explicit currency.
        _ => false,
    }
}

impl fmt::Display for ModelDescriptor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.id)
    }
}
