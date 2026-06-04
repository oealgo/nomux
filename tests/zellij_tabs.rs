use nomux::control::tabs::{parse_zellij_tabs, render_tab_manager, TabRow};

#[test]
fn parses_zellij_tab_json_rows() {
    let rows = parse_zellij_tabs(
        r#"[
            {"position":0,"name":"shell","active":false,"id":10},
            {"position":1,"name":"server","active":true,"id":11}
        ]"#,
    )
    .unwrap();

    assert_eq!(
        rows,
        vec![
            TabRow {
                position: 0,
                name: "shell".to_string(),
                active: false,
                id: Some(10),
            },
            TabRow {
                position: 1,
                name: "server".to_string(),
                active: true,
                id: Some(11),
            },
        ]
    );
}

#[test]
fn parses_tabs_without_stable_ids() {
    let rows = parse_zellij_tabs(r#"[{"position":0,"name":"shell","active":true}]"#).unwrap();

    assert_eq!(rows[0].id, None);
    assert_eq!(rows[0].position, 0);
    assert!(rows[0].active);
}

#[test]
fn invalid_tab_json_returns_actionable_error() {
    let error = parse_zellij_tabs("not json").unwrap_err();

    assert!(error.contains("invalid zellij tabs JSON"));
}

#[test]
fn tab_manager_lines_mark_current_tab() {
    let rows = vec![
        TabRow {
            position: 0,
            name: "shell".to_string(),
            active: false,
            id: Some(10),
        },
        TabRow {
            position: 1,
            name: "server".to_string(),
            active: true,
            id: Some(11),
        },
    ];

    let output = render_tab_manager(&rows, Some(1));

    assert!(output.contains("NoMux Tabs"));
    assert!(output.contains("> [2] server        current"));
    assert!(output.contains("[number] Select"));
    assert!(output.contains("[Enter/S] Switch"));
    assert!(output.contains("[N] New tab"));
    assert!(output.contains("[K] Close selected"));
    assert!(output.contains("[Q] Close"));
}

#[test]
fn tab_manager_footer_does_not_advertise_selected_close_without_ids() {
    let rows = vec![TabRow {
        position: 0,
        name: "shell".to_string(),
        active: true,
        id: None,
    }];

    let output = render_tab_manager(&rows, Some(0));

    assert!(output.contains("[K] Close current help"));
    assert!(!output.contains("[K] Close selected"));
}

#[test]
fn tab_manager_footer_uses_selected_row_id_not_any_row_id() {
    let rows = vec![
        TabRow {
            position: 0,
            name: "shell".to_string(),
            active: true,
            id: None,
        },
        TabRow {
            position: 1,
            name: "server".to_string(),
            active: false,
            id: Some(11),
        },
    ];

    let output = render_tab_manager(&rows, Some(0));

    assert!(output.contains("[K] Close current help"));
    assert!(!output.contains("[K] Close selected"));
}
