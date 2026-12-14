use std::path::PathBuf;

use polym_core::update::{SignatureError, UPDATE_PUBKEY, verify};

fn fixture(name: &str) -> Vec<u8> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/update").join(name);
    std::fs::read(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn text(name: &str) -> String {
    String::from_utf8(fixture(name)).unwrap().trim().to_string()
}

#[test]
fn accepts_a_good_signature() {
    assert_eq!(verify(&text("test.pub"), &text("sample.bin.sig"), &fixture("sample.bin")), Ok(()));
}

#[test]
fn rejects_a_changed_byte() {
    let mut data = fixture("sample.bin");
    data[500] ^= 1;
    assert_eq!(verify(&text("test.pub"), &text("sample.bin.sig"), &data), Err(SignatureError::Mismatch));
}

#[test]
fn rejects_another_key() {
    let r = verify(&text("other.pub"), &text("sample.bin.sig"), &fixture("sample.bin"));
    assert!(r.is_err(), "{r:?}");
    let r = verify(UPDATE_PUBKEY, &text("sample.bin.sig"), &fixture("sample.bin"));
    assert!(r.is_err(), "{r:?}");
}

#[test]
fn rejects_malformed_input_without_panicking() {
    let data = fixture("sample.bin");
    let pk = text("test.pub");
    assert_eq!(verify(&pk, "", &data), Err(SignatureError::Malformed));
    assert_eq!(verify(&pk, "!!!not base64", &data), Err(SignatureError::Malformed));
    assert_eq!(verify(&pk, "aGVsbG8=", &data), Err(SignatureError::Malformed));
    assert_eq!(verify("", &text("sample.bin.sig"), &data), Err(SignatureError::Key));
    assert_eq!(verify("aGVsbG8=", &text("sample.bin.sig"), &data), Err(SignatureError::Key));
}

#[test]
fn embedded_key_matches_tauri_conf() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../launcher/src-tauri/tauri.conf.json");
    let conf: serde_json::Value = serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap();
    assert_eq!(conf["plugins"]["updater"]["pubkey"].as_str(), Some(UPDATE_PUBKEY));
}

// The plugin refuses http endpoints at start-up (the launcher panics) unless this flag is on; the gateway is http
// inside the WireGuard tunnel and every package is signature-checked (specs/008 research R1).
#[test]
fn http_endpoints_carry_the_insecure_transport_flag() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../launcher/src-tauri/tauri.conf.json");
    let conf: serde_json::Value = serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap();
    let updater = &conf["plugins"]["updater"];
    let http =
        updater["endpoints"].as_array().unwrap().iter().any(|e| e.as_str().unwrap().starts_with("http://"));
    if http {
        assert_eq!(updater["dangerousInsecureTransportProtocol"].as_bool(), Some(true));
    }
}
