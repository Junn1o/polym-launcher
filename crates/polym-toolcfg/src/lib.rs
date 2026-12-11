use std::collections::{BTreeMap, HashSet};
use std::ops::Range;
use std::path::Path;

use serde::Deserialize;
use toml::Spanned;

pub const SCHEMA_VERSION: i64 = 1;
pub const DEFAULT_ACCENT: &str = "#2F6FED";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summary {
    pub tools: usize,
    pub categories: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineError {
    pub line: usize,
    pub message: String,
    // The file was written for a newer launcher; the UI says so instead of listing lines.
    pub unsupported_schema: bool,
}

impl std::fmt::Display for LineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "dòng {}: {}", self.line, self.message)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolKind {
    Python,
    Exe,
    Bat,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Ui {
    pub title: String,
    pub accent: String,
    pub announcement: String,
    pub home_pinned: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub order: Option<i64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Tool {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: Option<String>,
    pub order: Option<i64>,
    pub icon: Option<String>,
    pub kind: ToolKind,
    pub runtime: Option<String>,
    pub entry: String,
    pub args: Vec<String>,
    pub console: bool,
    pub platforms: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ToolConfig {
    pub ui: Ui,
    pub features: BTreeMap<String, bool>,
    pub runtimes: BTreeMap<String, String>,
    pub categories: Vec<Category>,
    pub tools: Vec<Tool>,
}

impl ToolConfig {
    pub fn summary(&self) -> Summary {
        Summary { tools: self.tools.len(), categories: self.categories.len() }
    }
}

#[derive(Deserialize)]
struct RawConfig {
    schema: Spanned<i64>,
    #[serde(default)]
    ui: RawUi,
    #[serde(default)]
    features: BTreeMap<String, toml::Value>,
    #[serde(default)]
    runtimes: BTreeMap<String, Spanned<String>>,
    #[serde(default)]
    category: Vec<RawCategory>,
    #[serde(default)]
    tool: Vec<RawTool>,
}

#[derive(Deserialize, Default)]
struct RawUi {
    title: Option<String>,
    accent: Option<toml::Value>,
    announcement: Option<String>,
    #[serde(default)]
    home_pinned: Vec<String>,
}

#[derive(Deserialize)]
struct RawCategory {
    id: Spanned<String>,
    name: String,
    order: Option<i64>,
}

#[derive(Deserialize)]
struct RawTool {
    id: Spanned<String>,
    name: String,
    description: Option<String>,
    category: Option<Spanned<String>>,
    order: Option<i64>,
    icon: Option<Spanned<String>>,
    kind: Spanned<String>,
    runtime: Option<Spanned<String>>,
    entry: Spanned<String>,
    #[serde(default)]
    args: Vec<String>,
    #[serde(default)]
    console: bool,
    #[serde(default)]
    platforms: Vec<String>,
}

pub fn validate(path: &Path) -> Result<Summary, Vec<LineError>> {
    let src = std::fs::read_to_string(path).map_err(|e| {
        vec![LineError {
            line: 0, message: format!("không đọc được file: {e}"), unsupported_schema: false
        }]
    })?;
    validate_str(&src)
}

pub fn validate_str(src: &str) -> Result<Summary, Vec<LineError>> {
    parse(src).map(|c| c.summary())
}

pub fn parse(src: &str) -> Result<ToolConfig, Vec<LineError>> {
    let lines = LineIndex::new(src);
    let raw: RawConfig = toml::from_str(src).map_err(|e| {
        let line = e.span().map(|s| lines.line(s.start)).unwrap_or(0);
        vec![LineError {
            line,
            message: format!("lỗi cú pháp: {}", e.message().trim()),
            unsupported_schema: false,
        }]
    })?;

    let mut errors = Vec::new();
    if *raw.schema.get_ref() != SCHEMA_VERSION {
        errors.push(LineError {
            line: lines.line(raw.schema.span().start),
            message: format!(
                "schema = {} không được hỗ trợ (chỉ hỗ trợ {SCHEMA_VERSION})",
                raw.schema.get_ref()
            ),
            unsupported_schema: true,
        });
    }
    let mut err = |span: Range<usize>, message: String| {
        errors.push(LineError { line: lines.line(span.start), message, unsupported_schema: false });
    };

    for (name, path) in &raw.runtimes {
        if !is_safe_relative(path.get_ref()) {
            err(path.span(), format!("runtimes.\"{name}\": đường dẫn phải nằm trong ổ tool"));
        }
    }

    let mut category_ids = HashSet::new();
    for c in &raw.category {
        if c.id.get_ref().trim().is_empty() {
            err(c.id.span(), "category.id không được để trống".into());
        } else if !category_ids.insert(c.id.get_ref().clone()) {
            err(c.id.span(), format!("category.id \"{}\" bị trùng", c.id.get_ref()));
        }
    }

    let mut tool_ids = HashSet::new();
    let mut tools = Vec::with_capacity(raw.tool.len());
    for t in &raw.tool {
        let id = t.id.get_ref();
        if id.trim().is_empty() {
            err(t.id.span(), "tool.id không được để trống".into());
        } else if !tool_ids.insert(id.clone()) {
            err(t.id.span(), format!("tool.id \"{id}\" bị trùng"));
        }

        if let Some(cat) = &t.category {
            if !category_ids.contains(cat.get_ref()) {
                err(cat.span(), format!("tool \"{id}\": category \"{}\" không tồn tại", cat.get_ref()));
            }
        }

        let kind = match t.kind.get_ref().as_str() {
            "python" => Some(ToolKind::Python),
            "exe" => Some(ToolKind::Exe),
            "bat" => Some(ToolKind::Bat),
            other => {
                err(
                    t.kind.span(),
                    format!("tool \"{id}\": kind \"{other}\" không hợp lệ (python | exe | bat)"),
                );
                None
            }
        };

        if kind == Some(ToolKind::Python) {
            match &t.runtime {
                None => err(t.kind.span(), format!("tool \"{id}\": kind python bắt buộc có runtime")),
                Some(rt) if !raw.runtimes.contains_key(rt.get_ref()) => err(
                    rt.span(),
                    format!("tool \"{id}\": runtime \"{}\" không có trong [runtimes]", rt.get_ref()),
                ),
                Some(_) => {}
            }
        }

        if !is_safe_relative(t.entry.get_ref()) {
            err(t.entry.span(), format!("tool \"{id}\": entry phải là đường dẫn tương đối trong ổ tool"));
        }

        if let Some(icon) = &t.icon {
            let v = icon.get_ref();
            if !v.starts_with("lucide:") && !is_safe_relative(v) {
                err(
                    icon.span(),
                    format!("tool \"{id}\": icon phải là lucide:<tên> hoặc đường dẫn trong ổ tool"),
                );
            }
        }

        if let Some(kind) = kind {
            tools.push(Tool {
                id: id.clone(),
                name: t.name.clone(),
                description: t.description.clone().unwrap_or_default(),
                category: t.category.as_ref().map(|c| c.get_ref().clone()),
                order: t.order,
                icon: t.icon.as_ref().map(|i| i.get_ref().clone()),
                kind,
                runtime: t.runtime.as_ref().map(|r| r.get_ref().clone()),
                entry: t.entry.get_ref().clone(),
                args: t.args.clone(),
                console: t.console,
                platforms: t.platforms.clone(),
            });
        }
    }

    if !errors.is_empty() {
        errors.sort_by_key(|e| e.line);
        return Err(errors);
    }

    let accent = match &raw.ui.accent {
        Some(toml::Value::String(s)) if is_hex_color(s) => s.clone(),
        _ => DEFAULT_ACCENT.to_string(),
    };

    Ok(ToolConfig {
        ui: Ui {
            title: raw.ui.title.clone().unwrap_or_else(|| "Polym".into()),
            accent,
            announcement: raw.ui.announcement.clone().unwrap_or_default(),
            home_pinned: raw.ui.home_pinned.clone(),
        },
        features: raw.features.iter().filter_map(|(k, v)| v.as_bool().map(|b| (k.clone(), b))).collect(),
        runtimes: raw.runtimes.iter().map(|(k, v)| (k.clone(), v.get_ref().clone())).collect(),
        categories: raw
            .category
            .iter()
            .map(|c| Category { id: c.id.get_ref().clone(), name: c.name.clone(), order: c.order })
            .collect(),
        tools,
    })
}

fn is_hex_color(s: &str) -> bool {
    let hex = s.strip_prefix('#').unwrap_or("");
    matches!(hex.len(), 3 | 6) && hex.chars().all(|c| c.is_ascii_hexdigit())
}

// Path must stay inside the tool share: relative, no drive/UNC/root, no `..` segment.
fn is_safe_relative(p: &str) -> bool {
    if p.trim().is_empty() || p.starts_with('/') || p.starts_with('\\') || p.contains(':') {
        return false;
    }
    !p.split(['/', '\\']).any(|seg| seg == "..")
}

struct LineIndex {
    starts: Vec<usize>,
}

impl LineIndex {
    fn new(src: &str) -> Self {
        let mut starts = vec![0];
        starts.extend(src.match_indices('\n').map(|(i, _)| i + 1));
        Self { starts }
    }

    fn line(&self, offset: usize) -> usize {
        match self.starts.binary_search(&offset) {
            Ok(i) => i + 1,
            Err(i) => i,
        }
    }
}
