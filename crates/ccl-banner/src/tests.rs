use super::*;
use ccl_core::{Descriptor, HoneypotProfile, Software};

fn web_descriptor(honeypot: Option<HoneypotProfile>) -> Descriptor {
    Descriptor {
        id: "bank-web".into(),
        org_id: "bank".into(),
        name: "Bank Web".into(),
        host: "bank-web.corp.example".into(),
        kind: SvcKind::Web,
        exposure: ccl_core::Exposure::Public,
        auth: ccl_core::AuthMethod::Local,
        ports: vec!["tcp/80".into()],
        software: Some(Software {
            vendor: "nginx".into(),
            product: "nginx".into(),
            version: Some("1.25.3".into()),
            cve_id: None,
        }),
        honeypot,
        ip: None,
        network_id: None,
    }
}

fn ssh_honeypot(fp: HoneypotFingerprint) -> HoneypotProfile {
    HoneypotProfile {
        kind: HoneypotKind::Ssh,
        fingerprint: fp,
        os_hint: None,
        note: None,
    }
}

#[test]
fn http_banner_has_server_header() {
    let d = web_descriptor(None);
    let b = String::from_utf8(banner(&d, 80)).unwrap();
    assert!(b.starts_with("HTTP/1.1 200 OK\r\n"), "{}", b);
    assert!(b.contains("Server: nginx/nginx 1.25.3"), "{}", b);
}

#[test]
fn ssh_banner_format() {
    let d = web_descriptor(Some(ssh_honeypot(HoneypotFingerprint::Realistic)));
    let b = String::from_utf8(banner(&d, 22)).unwrap();
    assert!(b.starts_with("SSH-2.0-"), "{}", b);
    assert!(b.contains("nginx_1.25.3"), "{}", b);
    assert!(b.ends_with("\r\n"), "{}", b);
}

#[test]
fn honeypot_banner_tell_differs_from_realistic_http() {
    let d_real = web_descriptor(Some(HoneypotProfile {
        kind: HoneypotKind::Http,
        fingerprint: HoneypotFingerprint::Realistic,
        os_hint: None,
        note: None,
    }));
    let d_tell = web_descriptor(Some(HoneypotProfile {
        kind: HoneypotKind::Http,
        fingerprint: HoneypotFingerprint::HoneypotBanner,
        os_hint: None,
        note: None,
    }));
    let real = String::from_utf8(banner(&d_real, 80)).unwrap();
    let tell = String::from_utf8(banner(&d_tell, 80)).unwrap();
    assert!(real.contains("It works"));
    assert!(!real.contains("X-Honeypot"));
    assert!(tell.contains("X-Honeypot: clite"));
    assert!(tell.contains("clite honeypot"));
}

#[test]
fn honeypot_banner_tell_differs_from_realistic_ssh() {
    let d_real = web_descriptor(Some(ssh_honeypot(HoneypotFingerprint::Realistic)));
    let d_tell = web_descriptor(Some(ssh_honeypot(HoneypotFingerprint::HoneypotBanner)));
    let real = String::from_utf8(banner(&d_real, 22)).unwrap();
    let tell = String::from_utf8(banner(&d_tell, 22)).unwrap();
    assert!(!real.contains("HONEYPOT"));
    assert!(tell.contains("CLITE_HONEYPOT"));
}

#[test]
fn generic_kind_is_stub() {
    let d = Descriptor {
        id: "cam-01".into(),
        org_id: "bank".into(),
        name: "Cam".into(),
        host: "cam.example".into(),
        kind: SvcKind::Cctv,
        exposure: ccl_core::Exposure::Intranet,
        auth: ccl_core::AuthMethod::Local,
        ports: vec!["tcp/554".into()],
        software: None,
        honeypot: Some(HoneypotProfile {
            kind: HoneypotKind::Camera,
            fingerprint: HoneypotFingerprint::Realistic,
            os_hint: None,
            note: None,
        }),
        ip: None,
        network_id: None,
    };
    let b = String::from_utf8(banner(&d, 554)).unwrap();
    assert!(b.starts_with("clite-stub/"), "{}", b);
}

#[test]
fn ssh_uses_defaults_when_no_software() {
    let d = Descriptor {
        id: "x".into(),
        org_id: "o".into(),
        name: "n".into(),
        host: "h.example".into(),
        kind: SvcKind::Web,
        exposure: ccl_core::Exposure::Public,
        auth: ccl_core::AuthMethod::Local,
        ports: vec!["tcp/22".into()],
        software: None,
        honeypot: Some(ssh_honeypot(HoneypotFingerprint::Realistic)),
        ip: None,
        network_id: None,
    };
    let b = String::from_utf8(banner(&d, 22)).unwrap();
    assert!(b.contains("OpenSSH_8.9p1"), "{}", b);
}
