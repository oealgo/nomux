use nomux::control::status::{render_status_line, StatusContext};

#[test]
fn status_line_renders_reliable_context_and_recovery_hints() {
    let line = render_status_line(
        &StatusContext {
            workspace: Some("os/dev".to_string()),
            tab_label: Some("main".to_string()),
            tab_index: None,
            pane_count: Some(2),
            mouse_enabled: Some(true),
            fallback_hints: true,
        },
        120,
    );

    assert!(line.contains("os/dev"));
    assert!(line.contains("tab:main"));
    assert!(line.contains("2 panes"));
    assert!(line.contains("mouse:on"));
    assert!(line.contains("[Alt] Menu"));
    assert!(line.contains("[F1/?] Help"));
    assert!(line.contains("[F10] Detach"));
    assert!(line.chars().count() <= 120);
}

#[test]
fn status_line_omits_unknown_state_instead_of_guessing() {
    let line = render_status_line(
        &StatusContext {
            workspace: Some("os".to_string()),
            tab_label: None,
            tab_index: None,
            pane_count: None,
            mouse_enabled: None,
            fallback_hints: true,
        },
        80,
    );

    assert!(line.contains("os"));
    assert!(!line.contains("tab:"));
    assert!(!line.contains("pane"));
    assert!(!line.contains("mouse:"));
}

#[test]
fn status_line_keeps_recovery_hints_at_narrow_widths() {
    let line = render_status_line(
        &StatusContext {
            workspace: Some("very-long-workspace-name".to_string()),
            tab_label: Some("long-tab".to_string()),
            tab_index: Some(3),
            pane_count: Some(12),
            mouse_enabled: Some(false),
            fallback_hints: true,
        },
        38,
    );

    assert_eq!(line, "[Alt] Menu  [F1/?] Help  [F10] Detach");
    assert!(line.chars().count() <= 38);
}

#[test]
fn status_line_degrades_to_help_and_detach_for_tiny_widths() {
    let line = render_status_line(&StatusContext::default(), 24);

    assert_eq!(line, "[F1] Help  [F10] Detach");
    assert!(line.chars().count() <= 24);
}
