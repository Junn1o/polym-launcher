use std::cmp::Ordering;

use polym_toolcfg::{Tool, ToolConfig};

use crate::tools::{CategoryView, Platform, ToolCard, kind_key};

pub const OTHER_CATEGORY: &str = "";
const OTHER_NAME: &str = "Khác";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    pub categories: Vec<CategoryView>,
    pub pinned: Vec<ToolCard>,
}

pub fn visible(tool: &Tool, os: Platform) -> bool {
    tool.platforms.is_empty() || tool.platforms.iter().any(|p| p == os.key())
}

pub fn card(tool: &Tool) -> ToolCard {
    ToolCard {
        id: tool.id.clone(),
        name: tool.name.clone(),
        description: tool.description.clone(),
        icon: tool.icon.clone(),
        kind: kind_key(tool.kind),
        console: tool.console,
    }
}

// Declared order first, then by name; anything without an order goes after (spec FR-012).
fn by_order(a: (Option<i64>, &str), b: (Option<i64>, &str)) -> Ordering {
    match (a.0, b.0) {
        (Some(x), Some(y)) => x.cmp(&y),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
    .then_with(|| a.1.cmp(b.1))
}

pub fn build(cfg: &ToolConfig, os: Platform) -> Layout {
    let mut tools: Vec<&Tool> = cfg.tools.iter().filter(|t| visible(t, os)).collect();
    tools.sort_by(|a, b| by_order((a.order, &a.name), (b.order, &b.name)));

    let mut cats: Vec<_> = cfg.categories.iter().collect();
    cats.sort_by(|a, b| by_order((a.order, &a.name), (b.order, &b.name)));

    let mut categories: Vec<CategoryView> = cats
        .iter()
        .map(|c| CategoryView {
            id: c.id.clone(),
            name: c.name.clone(),
            tools: tools.iter().filter(|t| t.category.as_deref() == Some(&c.id)).map(|t| card(t)).collect(),
        })
        .collect();
    let loose: Vec<ToolCard> = tools.iter().filter(|t| t.category.is_none()).map(|t| card(t)).collect();
    categories.push(CategoryView { id: OTHER_CATEGORY.into(), name: OTHER_NAME.into(), tools: loose });
    categories.retain(|c| !c.tools.is_empty());

    let pinned = cfg
        .ui
        .home_pinned
        .iter()
        .filter_map(|id| tools.iter().find(|t| &t.id == id))
        .map(|t| card(t))
        .collect();

    Layout { categories, pinned }
}
