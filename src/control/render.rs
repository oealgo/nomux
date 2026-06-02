use crate::control::{
    actions::ActionLabel,
    status::{context_prefix, StatusContext},
};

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
    render_action_bar_inner(actions, "NoMux".to_string(), width, glyphs)
}

pub fn render_action_bar_with_context(
    actions: &[ActionLabel],
    context: ActionBarContext,
    width: usize,
    glyphs: GlyphMode,
) -> String {
    let status = StatusContext {
        workspace: context.workspace,
        tab_label: None,
        tab_index: None,
        pane_count: context.pane_count,
        mouse_enabled: context.mouse_enabled,
        fallback_hints: true,
    };
    let status_prefix = context_prefix(&status);
    let prefix = if status_prefix.is_empty() {
        "NoMux".to_string()
    } else {
        format!("NoMux {status_prefix}")
    };

    render_action_bar_inner(actions, prefix, width, glyphs)
}

fn render_action_bar_inner(
    actions: &[ActionLabel],
    prefix: String,
    width: usize,
    glyphs: GlyphMode,
) -> String {
    if width == 0 {
        return String::new();
    }

    let primary = primary_controls(actions, glyphs);
    let secondary = secondary_controls(actions, glyphs);
    let all = [primary.as_slice(), secondary.as_slice()].concat();
    let menu = menu_categories_line(&prefix);
    let menu_with_session_commands = menu_categories_line_with_session_commands(&prefix);
    let full_actions = menu_action_line(actions, glyphs, true);
    let compact_actions = menu_action_line(actions, glyphs, false);

    for candidate in [
        two_raw_lines(&menu_with_session_commands, &full_actions),
        two_raw_lines(&menu, &compact_actions),
        join_line(&prefix, &all),
        two_line(&prefix, &primary, &secondary),
        join_line(&prefix, &primary),
        join_line(&prefix, &minimal_controls(true)),
        join_line("", &minimal_controls(false)),
        "F1 F10".to_string(),
    ] {
        if fits(&candidate, width) {
            return candidate;
        }
    }

    truncate_chars("F1 F10", width)
}

fn menu_categories_line(prefix: &str) -> String {
    format!("{prefix}  Session | Pane | Tabs | Layout | Commands | Help")
}

fn menu_categories_line_with_session_commands(prefix: &str) -> String {
    format!(
        "{}  nomux = attach/switch  nomux new = new workspace",
        menu_categories_line(prefix)
    )
}

fn menu_action_line(actions: &[ActionLabel], glyphs: GlyphMode, include_secondary: bool) -> String {
    let mut controls = Vec::new();
    if actions.iter().any(|action| action.label == "Detach") {
        controls.push("[F10] Detach".to_string());
    }
    if actions.iter().any(|action| action.label == "Help") {
        controls.push("[F1/?] Help".to_string());
    }
    if actions.iter().any(|action| action.label == "New shell") {
        controls.push("[F2] New".to_string());
    }
    if actions.iter().any(|action| action.label == "Split right") {
        controls.push(format!(
            "[F3] Split{}",
            match glyphs {
                GlyphMode::Unicode => "→",
                GlyphMode::Ascii => ">",
            }
        ));
    }
    if actions.iter().any(|action| action.label == "Split down") {
        controls.push(format!(
            "[F4] Split{}",
            match glyphs {
                GlyphMode::Unicode => "↓",
                GlyphMode::Ascii => "v",
            }
        ));
    }

    if include_secondary {
        if actions.iter().any(|action| action.label == "Close pane") {
            controls.push(
                match glyphs {
                    GlyphMode::Unicode => "[F6] Close…",
                    GlyphMode::Ascii => "[F6] Close...",
                }
                .to_string(),
            );
        }
        if actions.iter().any(|action| action.label == "Rename pane") {
            controls.push("[F5] Rename".to_string());
        }
        if actions.iter().any(|action| action.label == "Focus next") {
            controls.push("[F7] Focus".to_string());
        }
        if actions.iter().any(|action| action.label == "Zoom pane") {
            controls.push("[F8] Zoom".to_string());
        }
        controls.push("[F9] Layouts".to_string());
    }

    controls.join("  ")
}

fn two_raw_lines(first: &str, second: &str) -> String {
    if second.is_empty() {
        first.to_string()
    } else {
        format!("{first}\n{second}")
    }
}

fn join_line(prefix: &str, controls: &[String]) -> String {
    let controls = controls.join("  ");
    if prefix.is_empty() {
        controls
    } else if controls.is_empty() {
        prefix.to_string()
    } else {
        format!("{prefix}  {controls}")
    }
}

fn two_line(prefix: &str, primary: &[String], secondary: &[String]) -> String {
    format!(
        "{}\n{}",
        join_line(prefix, primary),
        join_line("More", secondary)
    )
}

fn fits(candidate: &str, width: usize) -> bool {
    candidate.lines().all(|line| line.chars().count() <= width)
}

fn truncate_chars(value: &str, width: usize) -> String {
    value.chars().take(width).collect()
}

fn primary_controls(actions: &[ActionLabel], glyphs: GlyphMode) -> Vec<String> {
    let mut controls = Vec::new();
    controls.push("[Alt] Menu".to_string());
    if actions.iter().any(|action| action.label == "Help") {
        controls.push("[F1/?] Help".to_string());
    }
    if actions.iter().any(|action| action.label == "New shell") {
        controls.push("[F2] New".to_string());
    }
    if actions.iter().any(|action| action.label == "Split right") {
        controls.push(format!(
            "[F3] Split{}",
            match glyphs {
                GlyphMode::Unicode => "→",
                GlyphMode::Ascii => ">",
            }
        ));
    }
    if actions.iter().any(|action| action.label == "Split down") {
        controls.push(format!(
            "[F4] Split{}",
            match glyphs {
                GlyphMode::Unicode => "↓",
                GlyphMode::Ascii => "v",
            }
        ));
    }
    if actions.iter().any(|action| action.label == "Detach") {
        controls.push("[F10] Detach".to_string());
    }
    controls
}

fn secondary_controls(actions: &[ActionLabel], glyphs: GlyphMode) -> Vec<String> {
    let mut controls = Vec::new();
    if actions.iter().any(|action| action.label == "Close pane") {
        controls.push(
            match glyphs {
                GlyphMode::Unicode => "[F6] Close…",
                GlyphMode::Ascii => "[F6] Close...",
            }
            .to_string(),
        );
    }
    if actions.iter().any(|action| action.label == "Focus next") {
        controls.push("[F7] Focus".to_string());
    }
    if actions.iter().any(|action| action.label == "Zoom pane") {
        controls.push("[F8] Zoom".to_string());
    }
    if actions.iter().any(|action| action.label == "Rename pane") {
        controls.push("[F5] Rename".to_string());
    }
    controls.push("[F9] Layouts".to_string());
    controls.push("[F12] Mouse".to_string());
    controls
}

fn minimal_controls(with_menu_hint: bool) -> Vec<String> {
    if with_menu_hint {
        vec![
            "[Alt] Menu".to_string(),
            "[F1/?] Help".to_string(),
            "[F10] Detach".to_string(),
        ]
    } else {
        vec!["[F1] Help".to_string(), "[F10] Detach".to_string()]
    }
}
