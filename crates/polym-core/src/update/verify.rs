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

pub fn verify(pubkey_b64: &str, signature_b64: &str, bytes: &[u8]) -> Result<(), SignatureError> {
    todo!("{pubkey_b64}{signature_b64}{}", bytes.len())
}
