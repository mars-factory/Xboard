#![cfg(windows)]

use ssh2::{MethodType, Session};

#[test]
fn windows_supports_openssh_10_default_kex() {
    let session = Session::new().expect("create libssh2 session");
    let kex = session.supported_algs(MethodType::Kex).expect("list KEX");
    assert!(
        kex.contains(&"curve25519-sha256"),
        "Windows build lacks Curve25519 support: {kex:?}"
    );
}
