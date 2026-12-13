// Used by scripts/release.ps1 (specs/008-launcher-self-update contracts/release-script.md step 4): checks the
// signature of the built installer against the key embedded in the launcher and prints manifest.json.
use std::collections::HashMap;
use std::path::Path;
use std::process::ExitCode;

use polym_core::update::{UPDATE_PUBKEY, build, parse, verify};
use url::Url;

const USAGE: &str = "release_manifest --version <v> --min <v> --notes <file> --exe <path> --sig <path> \
                     [--rpm-name <file>] [--base http://100.89.253.110:7000/release] [--out <file>]";

fn file_name(p: &str) -> Result<String, String> {
    Path::new(p)
        .file_name()
        .and_then(|n| n.to_str())
        .map(str::to_string)
        .ok_or(format!("không có tên file: {p}"))
}

fn run() -> Result<String, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() % 2 != 0 {
        return Err(USAGE.into());
    }
    let opts: HashMap<&str, &str> = args.chunks(2).map(|p| (p[0].as_str(), p[1].as_str())).collect();
    let get = |k: &str| opts.get(k).copied().ok_or(format!("thiếu {k}\n{USAGE}"));
    let base =
        opts.get("--base").copied().unwrap_or("http://100.89.253.110:7000/release").trim_end_matches('/');
    let notes =
        std::fs::read_to_string(get("--notes")?).map_err(|e| format!("không đọc được ghi chú: {e}"))?;
    let exe = get("--exe")?;
    let bytes = std::fs::read(exe).map_err(|e| format!("không đọc được bộ cài: {e}"))?;
    let sig = std::fs::read_to_string(get("--sig")?).map_err(|e| format!("không đọc được chữ ký: {e}"))?;
    let sig = sig.trim().to_string();
    verify(UPDATE_PUBKEY, &sig, &bytes).map_err(|e| format!("chữ ký không khớp khoá trong launcher: {e}"))?;
    let url = |name: &str| Url::parse(&format!("{base}/{name}")).map_err(|e| format!("URL sai: {e}"));
    let windows = Some((url(&file_name(exe)?)?, sig));
    let fedora = opts.get("--rpm-name").map(|n| url(n)).transpose()?;
    let json =
        build(get("--version")?, get("--min")?, notes.trim(), windows, fedora).map_err(|e| e.to_string())?;
    parse(json.as_bytes()).map_err(|e| e.to_string())?;
    Ok(json)
}

fn main() -> ExitCode {
    match run() {
        Ok(json) => {
            let out = std::env::args().skip_while(|a| a != "--out").nth(1);
            match out {
                Some(path) => {
                    if let Err(e) = std::fs::write(&path, &json) {
                        eprintln!("không ghi được {path}: {e}");
                        return ExitCode::FAILURE;
                    }
                }
                None => println!("{json}"),
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
