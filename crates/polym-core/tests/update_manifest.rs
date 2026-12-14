use polym_core::update::{ManifestError, build, parse};
use url::Url;

const EXAMPLE: &str = r#"{
  "version": "0.3.0",
  "min_supported": "0.2.0",
  "notes": "Sửa lỗi gửi file.\nThêm nút Kiểm tra cập nhật.",
  "pub_date": "2026-12-20T09:00:00Z",
  "platforms": {
    "windows-x86_64": {
      "url": "http://100.89.253.110:7000/release/Polym_0.3.0_x64-setup.exe",
      "signature": "c2ln"
    }
  },
  "fedora": { "url": "http://100.89.253.110:7000/release/Polym-0.3.0-1.x86_64.rpm" }
}"#;

fn with(f: impl FnOnce(&mut serde_json::Value)) -> Vec<u8> {
    let mut v: serde_json::Value = serde_json::from_str(EXAMPLE).unwrap();
    f(&mut v);
    serde_json::to_vec(&v).unwrap()
}

#[test]
fn parses_the_example() {
    let m = parse(EXAMPLE.as_bytes()).unwrap();
    assert_eq!(m.version.to_string(), "0.3.0");
    assert_eq!(m.min_supported.to_string(), "0.2.0");
    assert_eq!(m.notes, "Sửa lỗi gửi file.\nThêm nút Kiểm tra cập nhật.");
    assert_eq!(m.pub_date.as_deref(), Some("2026-12-20T09:00:00Z"));
    let w = m.windows.unwrap();
    assert_eq!(w.file_name, "Polym_0.3.0_x64-setup.exe");
    assert_eq!(w.signature, "c2ln");
    assert_eq!(m.fedora.unwrap().as_str(), "http://100.89.253.110:7000/release/Polym-0.3.0-1.x86_64.rpm");
}

#[test]
fn rejects_missing_required_fields() {
    for (key, field) in
        [("version", "version"), ("min_supported", "min_supported"), ("platforms", "platforms")]
    {
        let bytes = with(|v| {
            v.as_object_mut().unwrap().remove(key);
        });
        assert_eq!(parse(&bytes), Err(ManifestError::Field(field)), "{key}");
    }
}

#[test]
fn rejects_bad_json_and_bad_versions() {
    assert_eq!(parse(b"{not json"), Err(ManifestError::Json));
    assert_eq!(parse(b"[]"), Err(ManifestError::Json));
    let bytes = with(|v| v["version"] = "1.3".into());
    assert_eq!(parse(&bytes), Err(ManifestError::Field("version")));
    let bytes = with(|v| v["min_supported"] = 3.into());
    assert_eq!(parse(&bytes), Err(ManifestError::Field("min_supported")));
}

#[test]
fn accepts_a_v_prefix() {
    let bytes = with(|v| v["version"] = "v0.3.0".into());
    assert_eq!(parse(&bytes).unwrap().version.to_string(), "0.3.0");
}

#[test]
fn optional_fields_may_be_missing() {
    let bytes = with(|v| {
        let o = v.as_object_mut().unwrap();
        o.remove("notes");
        o.remove("pub_date");
        o.remove("fedora");
        o.insert("platforms".into(), serde_json::json!({}));
    });
    let m = parse(&bytes).unwrap();
    assert_eq!(m.notes, "");
    assert!(m.windows.is_none() && m.fedora.is_none() && m.pub_date.is_none());
}

#[test]
fn rejects_bad_packages() {
    let bad = [
        with(|v| v["platforms"]["windows-x86_64"]["signature"] = "".into()),
        with(|v| v["platforms"]["windows-x86_64"]["url"] = "/release/x.exe".into()),
        with(|v| v["platforms"]["windows-x86_64"]["url"] = "ftp://h/release/x.exe".into()),
        with(|v| v["platforms"]["windows-x86_64"]["url"] = "http://h/release/a..b.exe".into()),
        with(|v| v["platforms"]["windows-x86_64"]["url"] = "http://h/release/".into()),
    ];
    for b in bad {
        assert_eq!(parse(&b), Err(ManifestError::Field("platforms")), "{}", String::from_utf8_lossy(&b));
    }
    let b = with(|v| v["fedora"]["url"] = "not a url".into());
    assert_eq!(parse(&b), Err(ManifestError::Field("fedora")));
}

#[test]
fn ignores_unknown_fields_and_platforms() {
    let bytes = with(|v| {
        v["extra"] = "x".into();
        v["platforms"]["darwin-aarch64"] =
            serde_json::json!({ "url": "http://h/a.tar.gz", "signature": "s" });
    });
    assert!(parse(&bytes).is_ok());
}

#[test]
fn build_round_trips() {
    let exe = Url::parse("http://100.89.253.110:7000/release/Polym_0.3.0_x64-setup.exe").unwrap();
    let rpm = Url::parse("http://100.89.253.110:7000/release/Polym-0.3.0-1.x86_64.rpm").unwrap();
    let json =
        build("0.3.0", "0.2.0", "Ghi chú\ndòng 2", Some((exe.clone(), "c2ln".into())), Some(rpm.clone()))
            .unwrap();
    let m = parse(json.as_bytes()).unwrap();
    assert_eq!(m.version.to_string(), "0.3.0");
    assert_eq!(m.min_supported.to_string(), "0.2.0");
    assert_eq!(m.notes, "Ghi chú\ndòng 2");
    assert_eq!(m.windows.unwrap().url, exe);
    assert_eq!(m.fedora, Some(rpm));
    let v: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert!(v["pub_date"].is_string());
}

#[test]
fn build_rejects_what_parse_rejects() {
    assert_eq!(build("x", "0.2.0", "", None, None), Err(ManifestError::Field("version")));
    let bad = Url::parse("http://h/release/a..b.exe").unwrap();
    assert_eq!(
        build("0.3.0", "0.2.0", "", Some((bad, "s".into())), None),
        Err(ManifestError::Field("platforms"))
    );
}
