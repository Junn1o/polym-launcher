use std::{env, fs, path::Path};

const DEFAULT_DOMAIN: &str = "vpn.junnio.online";

fn main() {
    println!("cargo:rerun-if-env-changed=POLYM_DOMAIN");
    println!("cargo:rerun-if-changed=capabilities/main.json.in");
    let domain = env::var("POLYM_DOMAIN").unwrap_or_else(|_| DEFAULT_DOMAIN.to_string());
    let template = fs::read_to_string("capabilities/main.json.in").expect("đọc capabilities/main.json.in");
    let rendered = template.replace("{{POLYM_DOMAIN}}", &domain);
    let out = Path::new("capabilities/main.json");
    if fs::read_to_string(out).ok().as_deref() != Some(rendered.as_str()) {
        fs::write(out, rendered).expect("ghi capabilities/main.json");
    }
    tauri_build::build();
}
