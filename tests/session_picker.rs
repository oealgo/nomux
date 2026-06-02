use nomux::{
    commands::workspace::WorkspaceSummary,
    control::session_picker::{
        SessionPickerAction, SessionPickerFooterMode, SessionPickerState, SessionPickerTable,
    },
    metadata::ReconciledState,
};

fn summary(
    name: &str,
    backend: &str,
    layout: &str,
    state: ReconciledState,
    pane_count: Option<usize>,
    pane_summary: Option<&str>,
) -> WorkspaceSummary {
    summary_with_last_used(
        name,
        backend,
        layout,
        state,
        pane_count,
        pane_summary,
        Some("unix:100"),
    )
}

fn summary_with_last_used(
    name: &str,
    backend: &str,
    layout: &str,
    state: ReconciledState,
    pane_count: Option<usize>,
    pane_summary: Option<&str>,
    last_used_at: Option<&str>,
) -> WorkspaceSummary {
    WorkspaceSummary {
        display_name: name.to_string(),
        backend_session: backend.to_string(),
        project_path: Some(format!("/work/{name}")),
        layout: layout.to_string(),
        state,
        pane_count,
        pane_summary: pane_summary.map(str::to_string),
        last_used_at: last_used_at.map(str::to_string),
    }
}

#[test]
fn picker_rows_sort_attachable_and_recovery_states_for_fast_reconnect() {
    let table = SessionPickerTable::from_summaries(vec![
        summary(
            "z-stale",
            "nomux-z-stale",
            "simple",
            ReconciledState::StaleMetadata,
            Some(1),
            Some("shell"),
        ),
        summary(
            "a-running",
            "nomux-a-running",
            "dev",
            ReconciledState::Normal,
            Some(3),
            Some("shell, server, logs"),
        ),
        summary(
            "backend-only",
            "nomux-backend-only",
            "unknown",
            ReconciledState::UnmanagedBackendSession,
            None,
            None,
        ),
        summary(
            "b-exited",
            "nomux-b-exited",
            "grid",
            ReconciledState::ExitedBackendSession,
            Some(4),
            Some("shell, top, bottom, actions"),
        ),
    ]);

    let names: Vec<_> = table.rows.iter().map(|row| row.name.as_str()).collect();
    assert_eq!(
        names,
        vec!["a-running", "b-exited", "z-stale", "backend-only"]
    );
}

#[test]
fn picker_can_promote_current_project_match_within_same_state() {
    let table = SessionPickerTable::from_summaries_for_project(
        vec![
            summary(
                "alpha",
                "nomux-alpha",
                "simple",
                ReconciledState::Normal,
                Some(1),
                Some("shell"),
            ),
            summary(
                "z-current",
                "nomux-z-current",
                "simple",
                ReconciledState::Normal,
                Some(1),
                Some("shell"),
            ),
        ],
        Some("/work/z-current"),
    );

    let names: Vec<_> = table.rows.iter().map(|row| row.name.as_str()).collect();
    assert_eq!(names, vec!["z-current", "alpha"]);
}

#[test]
fn picker_sorts_recent_sessions_before_older_sessions_within_same_state() {
    let table = SessionPickerTable::from_summaries(vec![
        summary_with_last_used(
            "older",
            "nomux-older",
            "simple",
            ReconciledState::Normal,
            Some(1),
            Some("shell"),
            Some("unix:10"),
        ),
        summary_with_last_used(
            "newer",
            "nomux-newer",
            "simple",
            ReconciledState::Normal,
            Some(1),
            Some("shell"),
            Some("unix:20"),
        ),
    ]);

    let names: Vec<_> = table.rows.iter().map(|row| row.name.as_str()).collect();
    assert_eq!(names, vec!["newer", "older"]);
}

#[test]
fn picker_rows_use_human_labels_and_real_last_used() {
    let table = SessionPickerTable::from_summaries(vec![summary(
        "dev",
        "nomux-dev",
        "dev",
        ReconciledState::Normal,
        Some(2),
        Some("shell, agent"),
    )]);

    let row = &table.rows[0];
    assert_eq!(row.name, "dev");
    assert_eq!(row.project_path.as_deref(), Some("/work/dev"));
    assert_eq!(row.layout, "dev");
    assert_eq!(row.state, SessionPickerState::Running);
    assert_eq!(row.state_label, "running");
    assert_eq!(row.panes, "2 known panes");
    assert_eq!(row.pane_summary.as_deref(), Some("shell, agent"));
    assert_eq!(row.last_used.as_deref(), Some("unix:100"));
    assert_eq!(
        row.primary_action,
        SessionPickerAction::Attach {
            command: "nomux attach dev".to_string()
        }
    );
}

#[test]
fn picker_rows_distinguish_resurrect_cleanup_and_backend_inspection() {
    let table = SessionPickerTable::from_summaries(vec![
        summary(
            "exited",
            "nomux-exited",
            "simple",
            ReconciledState::ExitedBackendSession,
            Some(1),
            Some("shell"),
        ),
        summary(
            "stale",
            "nomux-stale",
            "simple",
            ReconciledState::StaleMetadata,
            Some(1),
            Some("shell"),
        ),
        summary(
            "nomux-unmanaged",
            "nomux-unmanaged",
            "unknown",
            ReconciledState::UnmanagedBackendSession,
            None,
            None,
        ),
    ]);

    assert_eq!(
        table.rows[0].primary_action,
        SessionPickerAction::Resurrect {
            command: "nomux attach exited".to_string()
        }
    );
    assert_eq!(
        table.rows[1].primary_action,
        SessionPickerAction::Cleanup {
            command: "nomux cleanup stale --yes".to_string()
        }
    );
    assert_eq!(
        table.rows[2].primary_action,
        SessionPickerAction::InspectBackend {
            command: "zellij attach nomux-unmanaged".to_string()
        }
    );
}

#[test]
fn picker_footer_has_compact_interactive_key_hints() {
    let footer = SessionPickerTable::footer(SessionPickerFooterMode::Interactive);

    assert_eq!(
        footer.lines,
        vec!["[Enter] Attach   [N] New   [K] Kill...   [D] Doctor   [F1/?] Help"]
    );
}

#[test]
fn picker_footer_has_explicit_commands_for_non_interactive_output() {
    let footer = SessionPickerTable::footer(SessionPickerFooterMode::Commands);

    assert_eq!(
        footer.lines,
        vec![
            "New: nomux new [name]",
            "Help: nomux help",
            "Attach: nomux attach <name>"
        ]
    );
}
