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

    let compact = format!("{prefix}{separator}Actions{separator}Help");
    if compact.chars().count() <= width {
        return compact;
    }

    "NoMux".chars().take(width).collect()
}

fn short_label(label: &str) -> &str {
    match label {
        "New shell" => "New",
        "Split right" => "Split R",
        "Split down" => "Split D",
        "Close pane" => "Close",
        "Rename pane" => "Rename",
        other => other,
    }
}
