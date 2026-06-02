#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StatusContext {
    pub workspace: Option<String>,
    pub tab_label: Option<String>,
    pub tab_index: Option<usize>,
    pub pane_count: Option<usize>,
    pub mouse_enabled: Option<bool>,
    pub fallback_hints: bool,
}

pub fn render_status_line(context: &StatusContext, width: usize) -> String {
    if width == 0 {
        return String::new();
    }

    let hints = fallback_hints();
    let context_parts = context_parts(context);

    let candidates = [
        join_parts(&context_parts, &hints),
        hints.join("  "),
        "[F1] Help  [F10] Detach".to_string(),
        "F1 F10".to_string(),
    ];

    for candidate in candidates {
        if candidate.chars().count() <= width {
            return candidate;
        }
    }

    "F1 F10".chars().take(width).collect()
}

pub fn context_prefix(context: &StatusContext) -> String {
    context_parts(context).join(" ")
}

fn context_parts(context: &StatusContext) -> Vec<String> {
    let mut parts = Vec::new();

    if let Some(workspace) = context.workspace.as_deref().map(str::trim) {
        if !workspace.is_empty() {
            parts.push(workspace.to_string());
        }
    }

    if let Some(tab_label) = context.tab_label.as_deref().map(str::trim) {
        if !tab_label.is_empty() {
            parts.push(format!("tab:{tab_label}"));
        }
    } else if let Some(tab_index) = context.tab_index {
        parts.push(format!("tab:{tab_index}"));
    }

    if let Some(pane_count) = context.pane_count {
        parts.push(format!("{pane_count} {}", pane_label(pane_count)));
    }

    if let Some(enabled) = context.mouse_enabled {
        parts.push(if enabled { "mouse:on" } else { "mouse:off" }.to_string());
    }

    parts
}

fn fallback_hints() -> Vec<String> {
    vec![
        "[Alt] Menu".to_string(),
        "[F1/?] Help".to_string(),
        "[F10] Detach".to_string(),
    ]
}

fn join_parts(context_parts: &[String], hints: &[String]) -> String {
    if context_parts.is_empty() {
        hints.join("  ")
    } else if hints.is_empty() {
        context_parts.join(" ")
    } else {
        format!("{}  {}", context_parts.join(" "), hints.join("  "))
    }
}

fn pane_label(count: usize) -> &'static str {
    if count == 1 {
        "pane"
    } else {
        "panes"
    }
}
