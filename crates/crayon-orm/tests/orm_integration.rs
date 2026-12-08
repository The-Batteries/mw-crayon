use crayon_orm::{
    AddonLifecycleManager, AddonManifest, AddonNode, AddonState, DependencyGraph, FieldDescriptor,
    FieldType, MigrationPhase, MigrationPlan, MigrationStep, ModelDescriptor, ModelRegistry,
    OnDelete, RelationType, Version, VersionRange, approval_token_for, can_transition,
    validate_addon_id, validate_permission,
};

#[test]
fn model_registry_relations_and_ready_check() {
    let mut reg = ModelRegistry::new();
    let org = ModelDescriptor::new("core.organization", "Organization")
        .with_field(FieldDescriptor::new("name", FieldType::String { max_length: Some(120) }).required(true))
        .unwrap();
    reg.register_model(org).unwrap();

    let proj = ModelDescriptor::new("work.project", "Project")
        .with_field(
            FieldDescriptor::new(
                "org_id",
                FieldType::Relation(RelationType::Many2One {
                    target: "core.organization".into(),
                    on_delete: OnDelete::Restrict,
                }),
            )
            .required(true),
        )
        .unwrap();
    reg.register_model(proj).unwrap();
    reg.mark_ready().unwrap();
    assert!(reg.is_ready());
}

#[test]
fn addon_manifest_dependency_graph_and_lifecycle() {
    assert!(validate_addon_id("crayon.isp.radius").is_ok());
    assert!(validate_addon_id("BadId").is_err());
    assert!(validate_permission("radius.client.write").is_ok());

    let v = Version::parse("2.1.0").unwrap();
    let req = VersionRange::parse(">=2.0.0, <3.0.0").unwrap();
    assert!(req.matches(&v));

    let base_toml = r#"
[addon]
id = "crayon.core.kernel"
name = "Core Kernel"
version = "1.0.0"
api_compatibility = ">=1.0.0"

[ownership]
team = "core"
"#;
    let radius_toml = r#"
[addon]
id = "crayon.isp.radius"
name = "ISP RADIUS"
version = "2.1.0"
api_compatibility = ">=1.0.0"

[ownership]
team = "network"

[dependencies]
required = ["crayon.core.kernel"]

[capabilities]
models = true
routes = true

[permissions]
requested = ["radius.client.read"]
"#;
    let base_manifest = AddonManifest::parse(base_toml).unwrap();
    let radius_manifest = AddonManifest::parse(radius_toml).unwrap();

    let mut graph = DependencyGraph::new();
    graph
        .register(AddonNode {
            id: base_manifest.addon.id.clone(),
            manifest: base_manifest,
        })
        .unwrap();
    graph
        .register(AddonNode {
            id: radius_manifest.addon.id.clone(),
            manifest: radius_manifest,
        })
        .unwrap();
    graph.validate().unwrap();
    let res = graph.resolve(&["crayon.isp.radius".to_string()]).unwrap();
    assert!(res.order.contains(&"crayon.isp.radius".to_string()));

    assert!(can_transition(AddonState::Discovered, AddonState::Validated));
    let _mgr = AddonLifecycleManager::new();
    let plan = MigrationPlan::build(
        "crayon.isp.radius",
        MigrationPhase::Install,
        vec![MigrationStep::new("m1", 0, 1, false)],
    )
    .unwrap();
    assert!(!approval_token_for(&plan).is_empty());
}
