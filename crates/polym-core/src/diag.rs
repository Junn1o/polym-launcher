use std::path::Path;

use crate::secret::{TOKEN_PREFIX, shorten};

pub const LOG_TAIL_LINES: usize = 50;
const MIN_TOKEN_CHARS: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagnosticBundle {
    pub code: String,
    pub launcher_version: String,
    pub os: String,
    pub netbird_version: Option<String>,
    // Extra lines about the failing drive or tool.
    pub details: Option<String>,
    pub log_tail: String,
}

pub fn tool_line(tool_id: &str, exit_code: Option<i32>, stderr_tail: &[String]) -> String {
    let code = exit_code.map_or_else(|| "không có".to_string(), |c| c.to_string());
    let mut line = format!("Công cụ: {tool_id} — Mã thoát: {code}");
    if !stderr_tail.is_empty() {
        line.push_str("\n--- Đầu ra lỗi của công cụ ---\n");
        line.push_str(&stderr_tail.join("\n"));
    }
    line
}

// The other person and the size only: file names can be private (spec FR-041).
pub fn transfer_line(sending: bool, peer: &str, files: usize, bytes: u64, code: Option<&str>) -> String {
    let what = if sending { "Gửi file cho" } else { "Nhận file từ" };
    format!("{what}: {peer} — {files} file, {bytes} byte — Mã lỗi: {}", code.unwrap_or("không có"))
}

pub fn update_line(current: &str, target: Option<&str>, code: Option<&str>) -> String {
    format!("Cập nhật: {current} → {} — Mã: {}", target.unwrap_or("không rõ"), code.unwrap_or("không có"))
}

pub fn rename_line(host: bool, name: &str, code: Option<&str>, win32: Option<u32>) -> String {
    let what = if host { "Đổi tên máy" } else { "Đổi tên trong mạng" };
    let win32 = win32.map_or_else(|| "không có".to_string(), |c| c.to_string());
    format!("{what}: {name} — Mã: {} — Mã Windows: {win32}", code.unwrap_or("không có"))
}

pub fn config_line(lines: &[usize]) -> String {
    let lines: Vec<String> = lines.iter().map(ToString::to_string).collect();
    format!("Cấu hình công cụ: lỗi dòng {}", lines.join(", "))
}

pub fn drive_line(letter: char, share: &str, server_ip: Option<&str>, win32: Option<u32>) -> String {
    let win32 = win32.map_or_else(|| "không có".to_string(), |c| c.to_string());
    format!("Ổ: {letter}: ({share}) — Máy chủ: {} — Mã Windows: {win32}", server_ip.unwrap_or("không rõ"))
}

impl DiagnosticBundle {
    pub fn render(&self) -> String {
        let details = self.details.as_deref().map(|d| format!("{d}\n")).unwrap_or_default();
        let text = format!(
            "Mã lỗi: {}\nPolym launcher: {}\nHệ điều hành: {}\nNetBird: {}\n{details}--- 50 dòng log cuối ---\n{}",
            self.code,
            self.launcher_version,
            self.os,
            self.netbird_version.as_deref().unwrap_or("không rõ"),
            self.log_tail
        );
        redact_tokens(&text)
    }
}

pub fn read_log_tail(path: &Path, lines: usize) -> String {
    let Ok(bytes) = std::fs::read(path) else {
        return String::new();
    };
    let text = String::from_utf8_lossy(&bytes);
    let all: Vec<&str> = text.lines().collect();
    let start = all.len().saturating_sub(lines);
    all[start..].join("\n")
}

// Masks anything that looks like an invite token, in case one slipped into a log line.
pub fn redact_tokens(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(pos) = rest.find(TOKEN_PREFIX) {
        out.push_str(&rest[..pos]);
        let after = &rest[pos + TOKEN_PREFIX.len()..];
        let body_len = after.chars().take_while(|c| c.is_ascii_alphanumeric()).count();
        if body_len >= MIN_TOKEN_CHARS {
            let token = &rest[pos..pos + TOKEN_PREFIX.len() + body_len];
            out.push_str(&shorten(token));
            rest = &after[body_len..];
        } else {
            out.push_str(TOKEN_PREFIX);
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_full_tokens_only() {
        let t = format!("nbi_{}", "Ab1".repeat(12));
        let s = format!("tra {t} xong; nbi_ab… giữ; nbi_x ngắn");
        let r = redact_tokens(&s);
        assert!(!r.contains(&t));
        assert!(r.contains("tra nbi_Ab… xong"));
        assert!(r.contains("nbi_ab… giữ"));
        assert!(r.contains("nbi_x ngắn"));
    }

    #[test]
    fn render_redacts_log_tail() {
        let t = format!("nbi_{}", "z".repeat(36));
        let b = DiagnosticBundle {
            code: "NO_NETWORK".into(),
            launcher_version: "0.1.0".into(),
            os: "Windows 11".into(),
            netbird_version: None,
            details: None,
            log_tail: format!("lookup token={t}"),
        };
        let r = b.render();
        assert!(r.contains("Mã lỗi: NO_NETWORK"));
        assert!(!r.contains(&t));
    }

    #[test]
    fn tail_keeps_last_lines() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("launcher.log");
        let body: Vec<String> = (1..=60).map(|i| format!("dòng {i}")).collect();
        std::fs::write(&p, body.join("\n")).unwrap();
        let tail = read_log_tail(&p, LOG_TAIL_LINES);
        assert_eq!(tail.lines().count(), 50);
        assert!(tail.starts_with("dòng 11"));
        assert_eq!(read_log_tail(&dir.path().join("none"), 50), "");
    }
}
