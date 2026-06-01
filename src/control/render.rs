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

    let priority = [
        "New shell",
        "Split right",
        "Split down",
        "Rename pane",
        "Focus next",
        "Zoom pane",
        "Close pane",
        "Detach",
    ];
    let mut priority_parts = Vec::new();
    for label in priority {
        if actions.iter().any(|action| action.label == label) {
            priority_parts.push(short_label(label).to_string());
        }
    }
    let priority_bar = format!("{prefix}: {}", priority_parts.join(separator));
    if priority_bar.chars().count() <= width {
        return priority_bar;
    }

    let compact = format!("{prefix}{separator}F10{separator}Help");
    if compact.chars().count() <= width {
        return compact;
    }

    let minimal_detach = "F10";
    if minimal_detach.chars().count() <= width {
        return minimal_detach.to_string();
    }

    "NoMux".chars().take(width).collect()
}

fn short_label(label: &str) -> &str {
    match label {
        "New shell" => "F2 New",
        "Split right" => "F3 R",
        "Split down" => "F4 D",
        "Focus next" => "F7 Next",
        "Zoom pane" => "F8 Zoom",
        "Resize pane" => "Resize",
        "Close pane" => "F6 Close",
        "Rename pane" => "F5 Ren",
        "Detach" => "F10 Detach",
        "Help" => "Help pane",
        other => other,
    }
}
