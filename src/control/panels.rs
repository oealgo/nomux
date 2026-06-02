#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelGlyphMode {
    Unicode,
    Ascii,
}

pub fn render_help_panel(glyphs: PanelGlyphMode) -> String {
    match glyphs {
        PanelGlyphMode::Unicode => [
            "┌ NoMux Help ─────────────────────────────────────────────┐",
            "│ Common actions                                          │",
            "│ F1 Help           F2 New Pane       F3 Split Right      │",
            "│ F4 Split Down     Alt+Arrow Focus   F7 Focus Next       │",
            "│ F8 Zoom           F9 Layouts        F10 Detach          │",
            "│                                                         │",
            "│ Dangerous                                               │",
            "│ F6 Close Pane may terminate the command in that pane.   │",
            "│                                                         │",
            "│ Mouse                                                   │",
            "│ Click panes to focus when mouse is enabled.             │",
            "│ Drag borders to resize when supported.                  │",
            "│ Mouse wheel behavior depends on terminal/app support.   │",
            "│ F12 toggles mouse for this session.                     │",
            "│ Hold Shift to select/copy terminal text.                │",
            "└─────────────────────────────────────────────────────────┘",
        ]
        .join("\n"),
        PanelGlyphMode::Ascii => [
            "+ NoMux Help --------------------------------------------+",
            "| Common actions                                         |",
            "| F1 Help           F2 New Pane       F3 Split Right     |",
            "| F4 Split Down     Alt+Arrow Focus   F7 Focus Next      |",
            "| F8 Zoom           F9 Layouts        F10 Detach         |",
            "|                                                        |",
            "| Dangerous                                              |",
            "| F6 Close Pane may terminate the command in that pane.  |",
            "|                                                        |",
            "| Mouse                                                  |",
            "| Click panes to focus when mouse is enabled.            |",
            "| Drag borders to resize when supported.                 |",
            "| Mouse wheel behavior depends on terminal/app support.  |",
            "| F12 toggles mouse for this session.                    |",
            "| Hold Shift to select/copy terminal text.               |",
            "+--------------------------------------------------------+",
        ]
        .join("\n"),
    }
}

pub fn render_layout_panel(glyphs: PanelGlyphMode) -> String {
    match glyphs {
        PanelGlyphMode::Unicode => [
            "┌ NoMux Layouts ─────────────────────┐",
            "│ Try a runtime layout               │",
            "│                                    │",
            "│ Alt+1  Side by side  2 panes       │",
            "│ Alt+2  Stacked       2 panes       │",
            "│ Alt+4  Grid          4 panes       │",
            "│                                    │",
            "│ CLI: nomux action layout 2x2       │",
            "│ Needs Zellij override support      │",
            "│ Esc Cancel                         │",
            "└────────────────────────────────────┘",
        ]
        .join("\n"),
        PanelGlyphMode::Ascii => [
            "+ NoMux Layouts --------------------+",
            "| Try a runtime layout              |",
            "|                                   |",
            "| Alt+1  Side by side  2 panes      |",
            "| Alt+2  Stacked       2 panes      |",
            "| Alt+4  Grid          4 panes      |",
            "|                                   |",
            "| CLI: nomux action layout 2x2      |",
            "| Needs Zellij override support     |",
            "| Esc Cancel                        |",
            "+-----------------------------------+",
        ]
        .join("\n"),
    }
}
