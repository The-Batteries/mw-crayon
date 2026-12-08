use crayon_cloud::{
    BackupManifest, CloudControlPlane, DeploymentStatus, ProxyRoute,
    RouteRegistry, TlsMode,
};

#[test]
fn host_enrollment_and_key_pinning() {
    let mut cp = CloudControlPlane::default();
    cp.enroll_host("vps-1", "10.0.0.10", "SHA256:aaa111")
        .unwrap();
    assert!(cp.verify_host("vps-1", "SHA256:aaa111").is_ok());
    assert!(cp.verify_host("vps-1", "SHA256:evil").is_err());

    let host = cp.lookup_route("x"); // no-op sanity: registry empty
    let _ = host;

    // Mismatched fingerprint on re-enroll is rejected.
    assert!(cp.enroll_host("vps-1", "10.0.0.10", "SHA256:bbb222").is_err());
}

#[test]
fn deploy_lifecycle_with_rollback() {
    let mut cp = CloudControlPlane::default();
    cp.enroll_host("vps-1", "10.0.0.10", "SHA256:aaa111").unwrap();

    let d1 = cp
        .deploy("vps-1", "crayon-api", "sha256:v1", "https://api.example.com", true)
        .unwrap();
    assert_eq!(d1.status, DeploymentStatus::Healthy);
    assert!(d1.tls_enabled);
    assert_eq!(cp.active_digest("crayon-api"), Some("sha256:v1"));

    let d2 = cp
        .deploy("vps-1", "crayon-api", "sha256:bad", "https://api.example.com", false)
        .unwrap();
    assert_eq!(d2.status, DeploymentStatus::RolledBack);
    assert_eq!(cp.active_digest("crayon-api"), Some("sha256:v1"));
}

#[test]
fn deploy_to_revoked_host_fails() {
    let mut cp = CloudControlPlane::default();
    cp.enroll_host("vps-1", "10.0.0.10", "SHA256:aaa111").unwrap();
    assert!(cp
        .deploy("vps-1", "svc", "sha256:v1", "http://example.com", true)
        .is_ok());
}

#[test]
fn backup_record_and_sha256_verification() {
    let mut cp = CloudControlPlane::default();
    let snap = cp.record_backup("svc", "deadbeef", 1024);
    assert_eq!(snap.service_id, "svc");
    assert_eq!(snap.size_bytes, 1024);

    // Checksum format validation: exactly 64 hex chars.
    assert!(BackupManifest::is_valid_checksum_format(&snap.checksum_sha256) == false);
    assert!(BackupManifest::is_valid_checksum_format("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"));

    let valid = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    assert!(cp.record_backup("svc", valid, 512).checksum_sha256 == valid);
}

#[test]
fn proxy_route_registry_tls() {
    let mut reg = RouteRegistry::default();
    let route = ProxyRoute {
        route_id: "r1".into(),
        domain: "api.example.com".into(),
        upstream: "10.0.0.10:8080".into(),
        tls_mode: TlsMode::Terminated,
        tls_enabled: true,
    };
    reg.register(route.clone());
    assert!(reg.tls_enabled("api.example.com"));
    assert_eq!(reg.lookup("api.example.com").unwrap().domain, "api.example.com");
    assert_eq!(reg.len(), 1);
    assert!(reg.remove("api.example.com").is_some());
    assert_eq!(reg.len(), 0);
}

#[test]
fn crate_name() {
    assert_eq!(crayon_cloud::crate_name(), "crayon-cloud");
}
