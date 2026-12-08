//! Integration tests for RADIUS AAA + WireGuard VPN public API.

use crayon_network::*;

#[test]
fn radius_code_and_transport_mode() {
    assert_eq!(RadiusCode::AccessRequest as u8, 1);
    assert_eq!(RadiusCode::AccessAccept as u8, 2);
    assert_eq!(RadiusCode::AccessReject as u8, 3);
    assert_eq!(RadiusCode::AccountingRequest as u8, 4);
    assert_eq!(RadiusCode::AccountingResponse as u8, 5);
    assert_eq!(RadiusCode::DisconnectRequest as u8, 40);
    assert_eq!(RadiusCode::CoaRequest as u8, 43);

    assert_eq!(crate_name(), "crayon-network");
}

#[test]
fn nas_client_and_radius_packet() {
    let nas = NasClient {
        nas_id: "nas-1".into(),
        cidr: "10.10.0.0/24".parse().unwrap(),
        transport: TransportMode::RadSecTls9765,
        shared_secret: "a-very-long-shared-secret".into(),
    };
    assert_eq!(nas.nas_id, "nas-1");
    assert_eq!(nas.transport, TransportMode::RadSecTls9765);

    let pkt = RadiusPacket {
        code: RadiusCode::AccessRequest,
        identifier: 42,
        authenticator: [0u8; 16],
        username: "alice".into(),
        session_id: "sess-1".into(),
        vsa_vendor_id: None,
    };
    assert_eq!(pkt.code, RadiusCode::AccessRequest);
    assert_eq!(pkt.identifier, 42);
}

#[test]
fn radius_server_register_nas_secret_validation() {
    let mut srv = RadiusServer::default();
    assert!(
        srv.register_nas(NasClient {
            nas_id: "weak".into(),
            cidr: "10.10.0.0/24".parse().unwrap(),
            transport: TransportMode::UdpLegacy,
            shared_secret: "short".into(),
        })
        .is_err()
    );
    srv.register_nas(NasClient {
        nas_id: "radsec-gw".into(),
        cidr: "10.10.0.0/24".parse().unwrap(),
        transport: TransportMode::RadSecTls9765,
        shared_secret: "radsec".into(),
    })
    .unwrap();
}

#[test]
fn radius_ipam_allocate() {
    let mut srv = RadiusServer::default();
    let ip1 = srv
        .allocate_ip("100.64.0.0/29".parse().unwrap())
        .unwrap();
    let ip2 = srv
        .allocate_ip("100.64.0.0/29".parse().unwrap())
        .unwrap();
    assert_ne!(ip1, ip2);
}

#[test]
fn radius_accounting_session_lifecycle() {
    let mut srv = RadiusServer::default();
    let ip = "100.64.0.1".parse().unwrap();
    srv.ingest_accounting("sess-1", "alice@isp", ip, 1024, 2048, false);
    assert!(srv.session("sess-1").unwrap().active);
    srv.ingest_accounting("sess-1", "alice@isp", ip, 2048, 4096, true);
    assert!(!srv.session("sess-1").unwrap().active);
}

#[test]
fn radius_vsa_map() {
    use crayon_network::radius::Vsa;
    let mut map = VsaMap::new();
    map.push(Vsa::new(9, 1, b"cisco-attr"));
    assert_eq!(map.find(9, 1), Some(b"cisco-attr".as_slice()));
    assert_eq!(map.find(9, 2), None::<&[u8]>);
}

#[test]
fn radius_coa_types() {
    let coa = CoaRequest {
        identifier: 7,
        authenticator: [1u8; 16],
        username: "bob".into(),
        session_id: "sess-2".into(),
        nas_ip: None,
    };
    assert_eq!(coa.identifier, 7);
    assert_eq!(coa.username, "bob");

    let disc = DisconnectRequest {
        identifier: 8,
        authenticator: [2u8; 16],
        username: "bob".into(),
        session_id: "sess-2".into(),
    };
    assert_eq!(disc.identifier, 8);
}

#[test]
fn wireguard_peer_and_drift() {
    let peers = vec![WireGuardPeer {
        peer_id: "node-a".into(),
        public_key: "pub_a".into(),
        allowed_ips: vec!["10.99.0.1/32".parse().unwrap()],
        endpoint: Some("198.51.100.1:51820".into()),
        preshared_key_id: None,
    }];
    validate_mesh_peers(&peers).unwrap();
    assert!(detect_drift(&peers, &peers).is_clean());

    let live = vec![WireGuardPeer {
        peer_id: "node-a".into(),
        public_key: "pub_a_changed".into(),
        allowed_ips: peers[0].allowed_ips.clone(),
        endpoint: None,
        preshared_key_id: None,
    }];
    let diff = detect_drift(&peers, &live);
    assert!(!diff.is_clean());
    assert!(diff.key_mismatches.contains(&"node-a".into()));
}

#[test]
fn wireguard_validate_duplicate_keys() {
    let peers = vec![
        WireGuardPeer {
            peer_id: "a".into(),
            public_key: "same-key".into(),
            allowed_ips: vec!["10.0.0.1/32".parse().unwrap()],
            endpoint: None,
            preshared_key_id: None,
        },
        WireGuardPeer {
            peer_id: "b".into(),
            public_key: "same-key".into(),
            allowed_ips: vec!["10.0.0.2/32".parse().unwrap()],
            endpoint: None,
            preshared_key_id: None,
        },
    ];
    assert!(validate_mesh_peers(&peers).is_err());
}
