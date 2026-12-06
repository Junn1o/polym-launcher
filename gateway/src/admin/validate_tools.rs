use std::path::Path;

use serde_json::json;

use super::{AdminError, AdminResult, Report};

pub fn run(path: &Path) -> AdminResult {
    match polym_toolcfg::validate(path) {
        Ok(s) => Ok(Report {
            text: format!("Hợp lệ: {} công cụ, {} nhóm", s.tools, s.categories),
            json: json!({ "ok": true, "tools": s.tools, "categories": s.categories }),
        }),
        Err(errors) => {
            Err(AdminError::Business(errors.iter().map(ToString::to_string).collect::<Vec<_>>().join("\n")))
        }
    }
}
