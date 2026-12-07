use polym_core::onboard::Idp;
use polym_core::recovery::{AccountInfo, MAX_ACCOUNTS, RecoveryEntries, is_valid_device_id, new_device_id};
use polym_core::secret::Secret;

fn key(s: &str) -> Secret {
    Secret::new(s.to_string())
}

#[test]
fn round_trips_through_json() {
    let mut e = RecoveryEntries::default();
    e.put("an@cty.vn", key("k-an"));
    e.put("binh@cty.vn", key("k-binh"));
    let back = RecoveryEntries::from_json(&e.to_json());
    assert_eq!(back.emails(), ["an@cty.vn", "binh@cty.vn"]);
    assert_eq!(back.get("an@cty.vn").unwrap().expose(), "k-an");
    assert_eq!(back.get("binh@cty.vn").unwrap().expose(), "k-binh");
}

#[test]
fn wire_shape_matches_data_model() {
    let mut e = RecoveryEntries::default();
    e.put("an@cty.vn", key("k"));
    let v: serde_json::Value = serde_json::from_str(&e.to_json()).unwrap();
    assert_eq!(v, serde_json::json!({"v": 1, "accounts": [{"email": "an@cty.vn", "key": "k"}]}));
}

#[test]
fn unknown_version_or_broken_json_is_empty() {
    assert!(RecoveryEntries::from_json(r#"{"v":2,"accounts":[{"email":"a@b.c","key":"k"}]}"#).is_empty());
    assert!(RecoveryEntries::from_json("not json").is_empty());
    assert!(RecoveryEntries::from_json("").is_empty());
}

#[test]
fn email_matches_ignoring_case_and_put_replaces() {
    let mut e = RecoveryEntries::default();
    e.put("An@Cty.vn", key("old"));
    e.put("an@cty.vn", key("new"));
    assert_eq!(e.emails().len(), 1);
    assert_eq!(e.get("AN@CTY.VN").unwrap().expose(), "new");
    assert!(e.remove("an@CTY.vn"));
    assert!(e.is_empty());
    assert!(!e.remove("an@cty.vn"));
}

#[test]
fn keeps_at_most_ten_dropping_the_oldest() {
    let mut e = RecoveryEntries::default();
    for i in 0..=MAX_ACCOUNTS {
        e.put(&format!("u{i}@cty.vn"), key("k"));
    }
    let emails = e.emails();
    assert_eq!(emails.len(), MAX_ACCOUNTS);
    assert_eq!(emails[0], "u1@cty.vn");
    assert_eq!(emails[MAX_ACCOUNTS - 1], format!("u{MAX_ACCOUNTS}@cty.vn"));
}

#[test]
fn debug_never_shows_keys() {
    let mut e = RecoveryEntries::default();
    e.put("an@cty.vn", key("SIEU-BI-MAT-KEY"));
    let s = format!("{e:?}");
    assert!(!s.contains("SIEU-BI-MAT-KEY"), "{s}");
}

#[test]
fn device_id_is_lowercase_uuid_v4() {
    let id = new_device_id();
    assert_eq!(id.len(), 36);
    assert_eq!(id, id.to_lowercase());
    assert!(is_valid_device_id(&id));
    assert_ne!(id, new_device_id());
    assert!(is_valid_device_id("3f0c2a4e-8b1d-4c6f-9a2e-5d7b8c9e0f12"));
    assert!(!is_valid_device_id("6ba7b810-9dad-11d1-80b4-00c04fd430c8"));
    assert!(!is_valid_device_id("3f0c2a4e8b1d4c6f9a2e5d7b8c9e0f12"));
    assert!(!is_valid_device_id(""));
}

#[test]
fn only_local_non_admin_accounts_can_reset() {
    let a = |idp, role: &str| AccountInfo::new("a@cty.vn", "A", idp, role);
    assert!(a(Idp::Local, "user").can_reset);
    assert!(!a(Idp::Local, "admin").can_reset);
    assert!(!a(Idp::Local, "owner").can_reset);
    assert!(!a(Idp::Google, "user").can_reset);
    assert!(!a(Idp::Other, "user").can_reset);
}
