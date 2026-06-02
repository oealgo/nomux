use crate::control::actions::ActionLabel;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlyphMode {
    Unicode,
    Ascii,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ActionBarContext {
    pub workspace: Option<String>,
    pub pane_count: Option<usize>,
    pub mouse_enabled: Option<bool>,
}

pub fn render_action_bar(actions: &[ActionLabel], width: usize, glyphs: GlyphMode) -> String {
    let separator = match glyphs {
        GlyphMode::Unicode => " • ",
        GlyphMode::Ascii => " | ",
    };
    let prefix = match glyphs {
        GlyphMode::Unicode => "NoMux",
        GlyphMode::Ascii => "NoMux",
    };

    let mut parts = vec![prefix.to_string()];
    parts.extend(all_controls(actions).into_iter().map(ToString::to_string));

    let full = parts.join(separator);
    if full.chars().count() <= width {
        return full;
    }

    let compact_parts = primary_controls(actions);
    let compact_bar = format!("{prefix}: {}", compact_parts.join(separator));
    let secondary_bar = format!("More: {}", secondary_controls(actions).join(separator));
    if compact_bar.chars().count() <= width && secondary_bar.chars().count() <= width {
        return format!("{compact_bar}\n{secondary_bar}");
    }
    if compact_bar.chars().count() <= width {
        return compact_bar;
    }

    let help_leave = format!("{prefix}{separator}F1 Help{separator}F10 Leave");
    if help_leave.chars().count() <= width {
        return help_leave;
    }

    let minimal_leave = format!("{prefix}{separator}F10 Leave");
    if minimal_leave.chars().count() <= width {
        return minimal_leave;
    }

    let bare_leave = "F10";
    if bare_leave.chars().count() <= width {
        return bare_leave.to_string();
    }

    "NoMux".chars().take(width).collect()
}

pub fn render_action_bar_with_context(
    actions: &[ActionLabel],
    context: ActionBarContext,
    width: usize,
    glyphs: GlyphMode,
) -> String {
    let separator = " | ";
    let mut prefix_parts = vec![match context.workspace {
        Some(workspace) if !workspace.trim().is_empty() => format!("NoMux {}", workspace.trim()),
        _ => "NoMux".to_string(),
    }];

    if let Some(count) = context.pane_count {
        let noun = if count == 1 { "pane" } else { "panes" };
        prefix_parts.push(format!("{count} {noun}"));
    }
    if let Some(enabled) = context.mouse_enabled {
        prefix_parts.push(if enabled { "mouse on" } else { "mouse off" }.to_string());
    }

    let prefix = prefix_parts.join(separator);
    let full_controls = all_controls(actions).join(separator);
    let candidate = format!("{prefix}{separator}{full_controls}");
    if candidate.chars().count() <= width {
        return candidate;
    }

    let priority_controls = primary_controls(actions).join(separator);
    let secondary_controls = secondary_controls(actions).join(separator);
    let candidate = format!("{prefix}{separator}{priority_controls}");
    let secondary_candidate = format!("More{separator}{secondary_controls}");
    if candidate.chars().count() <= width && secondary_candidate.chars().count() <= width {
        return format!("{candidate}\n{secondary_candidate}");
    }
    if candidate.chars().count() <= width {
        return candidate;
    }

    let minimal_context = format!("{prefix}{separator}F1 Help{separator}F10 Leave");
    if minimal_context.chars().count() <= width {
        return minimal_context;
    }

    render_action_bar(actions, width, glyphs)
}

fn labels_for(
    actions: &[ActionLabel],
    label_for: impl Fn(&str) -> Option<&'static str>,
) -> Vec<&'static str> {
    actions
        .iter()
        .filter_map(|action| label_for(action.label))
        .collect()
}

fn all_controls(actions: &[ActionLabel]) -> Vec<&'static str> {
    let mut controls = labels_for(actions, short_label);
    controls.push("F9 Layouts");
    controls.push("F12 Mouse");
    controls
}

fn primary_controls(actions: &[ActionLabel]) -> Vec<&'static str> {
    let mut controls = Vec::new();
    for label in [
        "New shell",
        "Split right",
        "Split down",
        "Focus next",
        "Detach",
    ] {
        if actions.iter().any(|action| action.label == label) {
            controls.push(short_label(label).unwrap_or(label));
        }
    }
    controls
}

fn secondary_controls(actions: &[ActionLabel]) -> Vec<&'static str> {
    let mut controls = Vec::new();
    for label in ["Help", "Close pane", "Zoom pane"] {
        if actions.iter().any(|action| action.label == label) {
            controls.push(secondary_label(label).unwrap_or(label));
        }
    }
    controls.push("F9 Layouts");
    controls.push("F12 Mouse");
    controls
}

fn secondary_label(label: &str) -> Option<&'static str> {
    match label {
        "Help" => Some("F1 Help"),
        "Close pane" => Some("F6 Close Pane..."),
        "Zoom pane" => Some("F8 Zoom"),
        _ => None,
    }
}

fn short_label(label: &str) -> Option<&'static str> {
    match label {
        "New shell" => Some("F2 New Pane"),
        "Split right" => Some("F3 Split Right"),
        "Split down" => Some("F4 Split Down"),
        "Focus next" => Some("F7 Focus Next"),
        "Zoom pane" => Some("F8 Zoom"),
        "Resize pane" => Some("Resize"),
        "Close pane" => Some("F6 Close Pane..."),
        "Rename pane" => Some("F5 Rename"),
        "Detach" => Some("F10 Leave"),
        "Help" => Some("F1 Help"),
        _ => None,
    }
}
