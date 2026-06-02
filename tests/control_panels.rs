use nomux::control::panels::{render_help_panel, render_layout_panel, PanelGlyphMode};

#[test]
fn help_panel_uses_boxed_unicode_layout() {
    let panel = render_help_panel(PanelGlyphMode::Unicode);

    assert!(panel.contains("┌ NoMux Help"));
    assert!(panel.contains("Common actions"));
    assert!(panel.contains("F2 New Pane"));
    assert!(panel.contains("F9 Layouts"));
    assert!(panel.contains("F10 Leave Running"));
    assert!(panel.contains("Dangerous"));
    assert!(panel.contains("F6 Close Pane may terminate"));
    assert!(panel.contains("Hold Shift"));
    assert!(panel.contains("Drag borders to resize"));
    assert!(panel.contains("Mouse wheel behavior depends"));
    assert!(panel.contains("F12 toggles mouse"));
    assert!(panel.contains("└"));
}

#[test]
fn layout_panel_uses_boxed_unicode_layout() {
    let panel = render_layout_panel(PanelGlyphMode::Unicode);

    assert!(panel.contains("┌ NoMux Layouts"));
    assert!(panel.contains("Try a runtime layout"));
    assert!(panel.contains("Alt+1  Side by side"));
    assert!(panel.contains("Alt+2  Stacked"));
    assert!(panel.contains("Alt+4  Grid"));
    assert!(panel.contains("nomux action layout 2x2"));
    assert!(panel.contains("Needs Zellij override support"));
    assert!(panel.contains("Esc Cancel"));
}

#[test]
fn panels_have_ascii_fallback() {
    let help = render_help_panel(PanelGlyphMode::Ascii);
    let layouts = render_layout_panel(PanelGlyphMode::Ascii);

    assert!(help.contains("+ NoMux Help"));
    assert!(help.contains("| Common actions"));
    assert!(!help.contains("┌"));
    assert!(layouts.contains("+ NoMux Layouts"));
    assert!(!layouts.contains("┌"));
}

#[test]
fn panels_fit_in_80_columns() {
    for panel in [
        render_help_panel(PanelGlyphMode::Unicode),
        render_help_panel(PanelGlyphMode::Ascii),
        render_layout_panel(PanelGlyphMode::Unicode),
        render_layout_panel(PanelGlyphMode::Ascii),
    ] {
        for line in panel.lines() {
            assert!(
                line.chars().count() <= 80,
                "line is wider than 80 columns: {line}"
            );
        }
    }
}
