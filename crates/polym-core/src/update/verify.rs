use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use minisign_verify::{PublicKey, Signature};

// Must match plugins.updater.pubkey in launcher/src-tauri/tauri.conf.json (checked by tests/update_verify.rs).
pub const UPDATE_PUBKEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDk3NEZDNjM2ODFDNTI1NkYKUldSdkpjV0JOc1pQbDF4TFgrQTlSeCtxZ3cwMW9pTU5JQmM2S09NOWt1TEhEY2xrRTcyMzlhaHAK";

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum SignatureError {
    #[error("khoá công khai không hợp lệ")]
    Key,
    #[error("chữ ký không đọc được")]
    Malformed,
    #[error("chữ ký không khớp")]
    Mismatch,
}

// Tauri stores both the key and the signature as base64 of the minisign text files.
fn decode_text(b64: &str) -> Option<String> {
    let bytes = STANDARD.decode(b64.trim()).ok()?;
    String::from_utf8(bytes).ok()
}

pub fn verify(pubkey_b64: &str, signature_b64: &str, bytes: &[u8]) -> Result<(), SignatureError> {
    let key = decode_text(pubkey_b64).and_then(|t| PublicKey::decode(&t).ok()).ok_or(SignatureError::Key)?;
    let sig = decode_text(signature_b64)
        .and_then(|t| Signature::decode(&t).ok())
        .ok_or(SignatureError::Malformed)?;
    key.verify(bytes, &sig, false).map_err(|_| SignatureError::Mismatch)
}
