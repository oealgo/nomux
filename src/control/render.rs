use crate::control::actions::ActionLabel;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlyphMode {
    Unicode,
    Ascii,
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
    for action in actions {
        parts.push(short_label(action.label).to_string());
    }

    let full = parts.join(separator);
    if full.chars().count() <= width {
        return full;
    }

    let important = [
        "New shell",
        "Split right",
        "Split down",
        "Focus next",
        "Detach",
    ];
    let mut compact_parts = Vec::new();
    for label in important {
        if actions.iter().any(|action| action.label == label) {
            compact_parts.push(short_label(label).to_string());
        }
    }
    let compact_bar = format!("{prefix}: {}", compact_parts.join(separator));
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

fn short_label(label: &str) -> &str {
    match label {
        "New shell" => "F2 New Pane",
        "Split right" => "F3 Split Right",
        "Split down" => "F4 Split Down",
        "Focus next" => "F7 Focus Next",
        "Zoom pane" => "F8 Zoom",
        "Resize pane" => "Resize",
        "Close pane" => "F6 Close Pane...",
        "Rename pane" => "F5 Rename",
        "Detach" => "F10 Leave",
        "Help" => "F1 Help",
        other => other,
    }
}
