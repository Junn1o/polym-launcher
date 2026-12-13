use polym_core::update::{Decision, Manifest, Offer, Package, Target, decide};
use semver::Version;
use url::Url;

fn v(s: &str) -> Version {
    Version::parse(s).unwrap()
}

fn manifest(version: &str, min: &str, windows: bool, fedora: bool) -> Manifest {
    Manifest {
        version: v(version),
        min_supported: v(min),
        notes: "ghi chú".into(),
        pub_date: None,
        windows: windows.then(|| Package {
            url: Url::parse("http://h/release/a.exe").unwrap(),
            signature: "s".into(),
            file_name: "a.exe".into(),
        }),
        fedora: fedora.then(|| Url::parse("http://h/release/a.rpm").unwrap()),
    }
}

fn label(d: &Decision) -> String {
    match d {
        Decision::UpToDate => "UpToDate".into(),
        Decision::NoPackage => "NoPackage".into(),
        Decision::Optional(a) => format!("Optional {}", a.version),
        Decision::Required(a) => format!("Required {}", a.version),
    }
}

#[test]
fn table() {
    let cases = [
        ("1.2.0", "1.3.0", "1.1.0", true, "Optional 1.3.0"),
        ("1.0.0", "1.3.0", "1.1.0", true, "Required 1.3.0"),
        ("1.3.0", "1.3.0", "1.1.0", true, "UpToDate"),
        ("1.4.0", "1.3.0", "1.1.0", true, "UpToDate"),
        ("1.0.0", "0.9.0", "1.1.0", true, "UpToDate"),
        ("1.2.0", "1.3.0", "1.5.0", true, "Required 1.3.0"),
        ("1.3.0-rc.1", "1.3.0", "1.0.0", true, "Optional 1.3.0"),
        ("1.2.0", "1.3.0", "1.1.0", false, "NoPackage"),
        ("1.0.0", "1.3.0", "1.1.0", false, "NoPackage"),
    ];
    for target in [Target::Windows, Target::Fedora] {
        for (cur, ver, min, has, want) in cases {
            let m = match target {
                Target::Windows => manifest(ver, min, has, !has),
                Target::Fedora => manifest(ver, min, !has, has),
            };
            assert_eq!(label(&decide(&v(cur), &m, target)), want, "{target:?} {cur} {ver} {min} {has}");
        }
    }
}

#[test]
fn offer_matches_the_target() {
    let m = manifest("1.3.0", "1.1.0", true, true);
    let Decision::Optional(a) = decide(&v("1.2.0"), &m, Target::Windows) else { panic!() };
    assert!(matches!(a.offer, Offer::Windows(ref p) if p.file_name == "a.exe"));
    assert_eq!(a.notes, "ghi chú");
    let Decision::Optional(a) = decide(&v("1.2.0"), &m, Target::Fedora) else { panic!() };
    assert!(matches!(a.offer, Offer::Fedora(ref u) if u.as_str() == "http://h/release/a.rpm"));
}
