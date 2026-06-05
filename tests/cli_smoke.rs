use assert_cmd::Command;
use nomux::{
    config::load_config,
    layouts,
    metadata::{read_metadata, write_metadata, PaneKind, PaneMetadata, WorkspaceMetadata},
};
use predicates::prelude::PredicateBooleanExt;
use predicates::str::{contains, is_match};
use std::path::{Path, PathBuf};

#[test]
fn doctor_prints_actionable_sections() {
    let home = tempfile::tempdir().unwrap();
    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.arg("doctor")
        .env("NOMUX_HOME", home.path())
        .assert()
        .success()
        .stdout(contains("Zellij:"))
        .stdout(contains("Config:"))
        .stdout(contains("App Shell:"))
        .stdout(contains("plugin artifact missing"))
        .stdout(contains("new sessions use fallback strip"))
        .stdout(contains("Mouse:"))
        .stdout(contains("configured mouse mode: auto"))
        .stdout(contains("live capture: unknown"))
        .stdout(contains("mouse = \"disabled\""))
        .stdout(contains("Metadata:"))
        .stdout(contains("Terminal:"));
}

#[test]
fn doctor_reports_zellij_capabilities_and_no_silent_backend_install() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_version("zellij 0.44.3");

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.arg("doctor")
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .stdout(contains("Zellij version: zellij 0.44.3"))
        .stdout(contains("native detach: available"))
        .stdout(contains("native session manager: available"))
        .stdout(contains("native layout manager: available"))
        .stdout(contains("native mouse resize: available"))
        .stdout(contains(
            "NoMux does not silently install or replace Zellij",
        ));
}

#[test]
fn version_subcommand_prints_package_version() {
    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.arg("version")
        .assert()
        .success()
        .stdout(contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn sessions_succeeds_with_no_metadata_even_when_backend_is_missing() {
    let home = tempfile::tempdir().unwrap();
    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.arg("sessions")
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("No NoMux session metadata found."))
        .stderr(contains("Backend warning:"))
        .stderr(contains("nomux doctor"));
}

#[test]
fn sessions_show_metadata_backed_pane_summary() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some("nomux-running\n"));
    let metadata_dir = home.path().join("workspaces");
    let mut metadata = WorkspaceMetadata::new("running".to_string(), None, "dev".to_string());
    metadata.backend_session = "nomux-running".to_string();
    metadata.panes.push(PaneMetadata {
        id: "pane-tests".to_string(),
        label: "tests".to_string(),
        kind: PaneKind::Command,
        command: Some("cargo test".to_string()),
    });
    write_metadata(
        &metadata_dir.join(format!("{}.json", metadata.id)),
        &metadata,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.arg("sessions")
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .stdout(contains(
            "running\trunning\tdev\tnomux-running\t2 known panes\tshell, tests: cargo test",
        ));
}

#[test]
fn sessions_json_emits_structured_reliable_fields_without_fake_live_state() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some("nomux-running\n"));
    let metadata_dir = home.path().join("workspaces");
    let mut metadata = WorkspaceMetadata::new(
        "running".to_string(),
        Some("/work/running".to_string()),
        "dev".to_string(),
    );
    metadata.backend_session = "nomux-running".to_string();
    metadata.panes.push(PaneMetadata {
        id: "pane-tests".to_string(),
        label: "tests".to_string(),
        kind: PaneKind::Command,
        command: Some("cargo test".to_string()),
    });
    write_metadata(
        &metadata_dir.join(format!("{}.json", metadata.id)),
        &metadata,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    let output = cmd
        .args(["sessions", "--json"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let value: serde_json::Value = serde_json::from_slice(&output).unwrap();
    let rows = value.as_array().expect("sessions JSON should be an array");

    assert_eq!(rows.len(), 1);
    let row = &rows[0];
    assert_eq!(row["display_name"], "running");
    assert_eq!(row["backend_session"], "nomux-running");
    assert_eq!(row["project_path"], "/work/running");
    assert_eq!(row["state"], "running");
    assert_eq!(row["layout"], "dev");
    assert_eq!(row["pane_count"], 2);
    assert_eq!(row["pane_summary"], "shell, tests: cargo test");
    assert!(row.get("attached").is_none());
    assert!(row.get("last_used").is_none());
}

#[test]
fn sessions_json_includes_real_last_used_when_known() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir(Some("nomux-session\n"));
    let metadata_dir = home.path().join("workspaces");
    std::fs::create_dir_all(&metadata_dir).unwrap();
    let mut metadata = WorkspaceMetadata::new(
        "dev".to_string(),
        Some("/work/dev".to_string()),
        "simple".to_string(),
    );
    metadata.backend_session = "nomux-session".to_string();
    metadata.updated_at = "unix:200".to_string();
    write_metadata(
        &metadata_dir.join(format!("{}.json", metadata.id)),
        &metadata,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    let output = cmd
        .args(["sessions", "--json"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let json: serde_json::Value = serde_json::from_slice(&output).unwrap();

    assert_eq!(json[0]["display_name"], "dev");
    assert_eq!(json[0]["last_used_at"], "unix:200");
}

#[test]
fn sessions_json_includes_recovery_states_without_fake_live_fields() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some(
        "nomux-exited [Created 0s ago] (EXITED - attach to resurrect)\nnomux-unmanaged\n",
    ));
    let metadata_dir = home.path().join("workspaces");

    let mut exited = WorkspaceMetadata::new("exited".to_string(), None, "simple".to_string());
    exited.backend_session = "nomux-exited".to_string();
    write_metadata(&metadata_dir.join(format!("{}.json", exited.id)), &exited).unwrap();

    let mut stale = WorkspaceMetadata::new(
        "stale".to_string(),
        Some("/work/stale".to_string()),
        "dev".to_string(),
    );
    stale.backend_session = "nomux-missing".to_string();
    write_metadata(&metadata_dir.join(format!("{}.json", stale.id)), &stale).unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    let output = cmd
        .args(["sessions", "--json"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let value: serde_json::Value = serde_json::from_slice(&output).unwrap();
    let rows = value.as_array().expect("sessions JSON should be an array");

    let by_name: std::collections::HashMap<_, _> = rows
        .iter()
        .map(|row| (row["display_name"].as_str().unwrap(), row))
        .collect();

    assert_eq!(rows.len(), 3);
    assert_eq!(by_name["exited"]["state"], "exited");
    assert_eq!(by_name["exited"]["backend_session"], "nomux-exited");
    assert_eq!(by_name["exited"]["pane_count"], 1);

    assert_eq!(by_name["stale"]["state"], "stale");
    assert_eq!(by_name["stale"]["backend_session"], "nomux-missing");
    assert_eq!(by_name["stale"]["project_path"], "/work/stale");
    assert_eq!(by_name["stale"]["layout"], "dev");

    assert_eq!(by_name["nomux-unmanaged"]["state"], "unmanaged");
    assert_eq!(
        by_name["nomux-unmanaged"]["backend_session"],
        "nomux-unmanaged"
    );
    assert_eq!(by_name["nomux-unmanaged"]["layout"], "unknown");
    assert!(by_name["nomux-unmanaged"].get("project_path").is_none());
    assert!(by_name["nomux-unmanaged"].get("pane_count").is_none());

    for row in rows {
        assert!(row.get("attached").is_none());
        assert!(row.get("last_used").is_none());
    }
}

#[test]
fn sessions_show_exited_backend_sessions_without_calling_them_running() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some(
        "nomux-exited [Created 0s ago] (EXITED - attach to resurrect)\n",
    ));
    let metadata_dir = home.path().join("workspaces");
    let mut metadata = WorkspaceMetadata::new("exited".to_string(), None, "simple".to_string());
    metadata.backend_session = "nomux-exited".to_string();
    write_metadata(
        &metadata_dir.join(format!("{}.json", metadata.id)),
        &metadata,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.arg("sessions")
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .stdout(contains("exited\texited\tsimple\tnomux-exited"))
        .stdout(contains("exited\trunning").not())
        .stdout(contains("Exited sessions are not running; attach to resurrect them or kill them to remove the backend session."));
}

#[test]
fn kill_without_yes_explains_workspace_project_and_consequences() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some("nomux-running\n"));
    let metadata_dir = home.path().join("workspaces");
    let mut metadata = WorkspaceMetadata::new(
        "running".to_string(),
        Some("/tmp/nomux-project".to_string()),
        "simple".to_string(),
    );
    metadata.backend_session = "nomux-running".to_string();
    write_metadata(
        &metadata_dir.join(format!("{}.json", metadata.id)),
        &metadata,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["kill", "running"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .failure()
        .stderr(contains("refusing to kill workspace running"))
        .stderr(contains("Project: /tmp/nomux-project"))
        .stderr(contains("This will terminate running commands"))
        .stderr(contains("nomux kill running --yes"));
}

#[test]
fn default_command_lists_single_running_workspace_when_not_a_terminal() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some("nomux-running\n"));
    let log_path = fake_zellij.path().join("zellij.log");
    let metadata_dir = home.path().join("workspaces");
    let mut metadata = WorkspaceMetadata::new("running".to_string(), None, "simple".to_string());
    metadata.backend_session = "nomux-running".to_string();
    write_metadata(
        &metadata_dir.join(format!("{}.json", metadata.id)),
        &metadata,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
        .assert()
        .success()
        .stdout(contains("running\trunning"))
        .stdout(contains("Attach with: nomux attach running"));

    let log = std::fs::read_to_string(log_path).unwrap();
    assert!(!log.contains("attach nomux-running"));
}

#[test]
fn default_command_quotes_single_workspace_attach_command() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some("nomux-app\n"));
    let metadata_dir = home.path().join("workspaces");
    let mut metadata = WorkspaceMetadata::new("app one".to_string(), None, "simple".to_string());
    metadata.backend_session = "nomux-app".to_string();
    write_metadata(
        &metadata_dir.join(format!("{}.json", metadata.id)),
        &metadata,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .stdout(contains("app one\trunning"))
        .stdout(contains("Attach with: nomux attach 'app one'"));
}

#[test]
fn default_inside_zellij_does_not_start_nested_workspace() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some(""));

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("ZELLIJ", "1")
        .assert()
        .success()
        .stdout(contains("already inside NoMux/Zellij"))
        .stdout(contains("F1"))
        .stdout(contains("F10"));

    let sessions = std::fs::read_dir(home.path().join("workspaces"));
    assert!(sessions.is_err(), "nested nomux must not create metadata");
}

#[test]
fn help_uses_sessions_as_primary_term_and_marks_workspaces_compatibility() {
    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.arg("--help")
        .assert()
        .success()
        .stdout(contains("Friendly terminal sessions"));

    let mut topics = Command::cargo_bin("nomux").unwrap();
    topics
        .args(["help", "topics"])
        .assert()
        .success()
        .stdout(contains("layouts   Built-in layouts and session starts"))
        .stdout(contains("demo      Start a guided sample session"))
        .stdout(contains("workspace starts").not())
        .stdout(contains("sample workspace").not());

    let mut workspaces = Command::cargo_bin("nomux").unwrap();
    workspaces
        .args(["help", "workspaces"])
        .assert()
        .success()
        .stdout(contains("compatibility"))
        .stdout(contains(
            "Use `nomux sessions` for the primary session view",
        ));
}

#[test]
fn workspaces_command_is_clearly_compatibility_metadata_view() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some(""));

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .args(["workspaces"])
        .assert()
        .success()
        .stdout(contains("NoMux Session Metadata"))
        .stdout(contains("Compatibility view"))
        .stdout(contains("session metadata"))
        .stdout(contains("Zellij owns live sessions"))
        .stdout(contains("Zellij Sessions"));
}

#[test]
fn sessions_help_mentions_native_zellij_session_manager() {
    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["help", "sessions"])
        .assert()
        .success()
        .stdout(contains("Zellij session manager"))
        .stdout(contains("NoMux metadata is only a friendly annotation"));
}

#[test]
fn default_non_interactive_empty_state_shows_onboarding_without_starting() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some(""));

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env_remove("ZELLIJ")
        .env_remove("ZELLIJ_SESSION_NAME")
        .assert()
        .success()
        .stdout(contains("NoMux keeps terminal sessions running"))
        .stdout(contains("Start:"))
        .stdout(contains("nomux new dev"))
        .stdout(contains("Later:"));

    let sessions = std::fs::read_dir(home.path().join("workspaces"));
    assert!(
        sessions.is_err(),
        "non-interactive nomux must not create metadata"
    );
}

#[test]
fn default_backend_unavailable_does_not_autostart_workspace() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_list_error("zellij unavailable");

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env_remove("ZELLIJ")
        .env_remove("ZELLIJ_SESSION_NAME")
        .assert()
        .success()
        .stderr(contains("Backend warning"))
        .stderr(contains("nomux doctor"))
        .stdout(contains("NoMux keeps terminal sessions running"));

    let sessions = std::fs::read_dir(home.path().join("workspaces"));
    assert!(
        sessions.is_err(),
        "backend failure must not create workspace metadata"
    );
}

#[test]
fn default_lobby_shows_attach_commands_for_multiple_running_workspaces() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some("nomux-app\nnomux-monitor\n"));
    let metadata_dir = home.path().join("workspaces");

    let mut app = WorkspaceMetadata::new("app one".to_string(), None, "simple".to_string());
    app.backend_session = "nomux-app".to_string();
    app.project_path = Some("/work/app one".to_string());
    write_metadata(&metadata_dir.join(format!("{}.json", app.id)), &app).unwrap();

    let mut monitor = WorkspaceMetadata::new("monitor".to_string(), None, "monitor".to_string());
    monitor.backend_session = "nomux-monitor".to_string();
    monitor.project_path = Some("/work/monitor".to_string());
    write_metadata(&metadata_dir.join(format!("{}.json", monitor.id)), &monitor).unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .stdout(contains("NoMux Sessions"))
        .stdout(contains("app one"))
        .stdout(contains("/work/app one"))
        .stdout(contains("Attach: nomux attach 'app one'"))
        .stdout(contains("monitor"))
        .stdout(contains("/work/monitor"))
        .stdout(contains("Attach: nomux attach monitor"))
        .stdout(contains("New: nomux new [name]"))
        .stdout(contains("Help: nomux help"));
}

#[test]
fn default_lobby_shows_recovery_commands_for_stale_and_exited_workspaces() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some(
        "nomux-exited [Created 0s ago] (EXITED - attach to resurrect)\n",
    ));
    let metadata_dir = home.path().join("workspaces");

    let mut exited = WorkspaceMetadata::new("exited".to_string(), None, "simple".to_string());
    exited.backend_session = "nomux-exited".to_string();
    write_metadata(&metadata_dir.join(format!("{}.json", exited.id)), &exited).unwrap();

    let mut stale = WorkspaceMetadata::new("stale".to_string(), None, "simple".to_string());
    stale.backend_session = "nomux-missing".to_string();
    write_metadata(&metadata_dir.join(format!("{}.json", stale.id)), &stale).unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .stdout(contains("exited"))
        .stdout(contains("Resurrect: nomux attach exited"))
        .stdout(contains("Remove backend: nomux kill exited --yes"))
        .stdout(contains("stale"))
        .stdout(contains("Clean up: nomux cleanup stale --yes"));
}

#[test]
fn default_lobby_collapses_recovery_rows_when_running_sessions_exist() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some(
        "nomux-z-running\nnomux-a-exited [Created 0s ago] (EXITED - attach to resurrect)\nnomux-unmanaged\n",
    ));
    let metadata_dir = home.path().join("workspaces");

    let mut running = WorkspaceMetadata::new("z-running".to_string(), None, "simple".to_string());
    running.backend_session = "nomux-z-running".to_string();
    write_metadata(&metadata_dir.join(format!("{}.json", running.id)), &running).unwrap();

    let mut exited = WorkspaceMetadata::new("a-exited".to_string(), None, "simple".to_string());
    exited.backend_session = "nomux-a-exited".to_string();
    write_metadata(&metadata_dir.join(format!("{}.json", exited.id)), &exited).unwrap();

    let mut stale = WorkspaceMetadata::new("b-stale".to_string(), None, "simple".to_string());
    stale.backend_session = "nomux-missing".to_string();
    write_metadata(&metadata_dir.join(format!("{}.json", stale.id)), &stale).unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .stdout(contains("z-running  running"))
        .stdout(contains("Attach: nomux attach z-running"))
        .stdout(contains(
            "3 recovery sessions hidden; run `nomux sessions` or `nomux workspaces` to inspect them.",
        ))
        .stdout(contains("a-exited  exited").not())
        .stdout(contains("b-stale  stale metadata").not())
        .stdout(contains("nomux-unmanaged  native backend").not())
        .stdout(contains("Inspect backend: zellij attach nomux-unmanaged").not());
}

#[test]
fn sessions_command_remains_plain_tabular_without_lobby_chrome() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some("nomux-app\nnomux-monitor\n"));
    let metadata_dir = home.path().join("workspaces");

    let mut app = WorkspaceMetadata::new("app".to_string(), None, "simple".to_string());
    app.backend_session = "nomux-app".to_string();
    write_metadata(&metadata_dir.join(format!("{}.json", app.id)), &app).unwrap();

    let mut monitor = WorkspaceMetadata::new("monitor".to_string(), None, "monitor".to_string());
    monitor.backend_session = "nomux-monitor".to_string();
    write_metadata(&metadata_dir.join(format!("{}.json", monitor.id)), &monitor).unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.arg("sessions")
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .stdout(contains("app\trunning"))
        .stdout(contains("monitor\trunning"))
        .stdout(contains("NoMux workspaces").not())
        .stdout(contains("Attach:").not())
        .stdout(contains("New:").not())
        .stdout(contains("Help:").not());
}

#[test]
fn action_native_manager_launches_use_floating_focused_tab_flags() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some("nomux-running\n"));
    let log_path = fake_zellij.path().join("zellij.log");
    let metadata_dir = home.path().join("workspaces");
    let mut metadata = WorkspaceMetadata::new("running".to_string(), None, "simple".to_string());
    metadata.backend_session = "nomux-running".to_string();
    write_metadata(
        &metadata_dir.join(format!("{}.json", metadata.id)),
        &metadata,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
        .env("ZELLIJ", "1")
        .env("ZELLIJ_SESSION_NAME", "nomux-running")
        .args(["action", "--workspace", "running", "native-sessions"])
        .assert()
        .success()
        .stdout(contains("Action applied to running"));

    let log = std::fs::read_to_string(log_path).unwrap();
    assert!(
        log.contains(
            "action launch-or-focus-plugin --floating --move-to-focused-tab zellij:session-manager"
        ),
        "zellij log:\n{log}"
    );
}

#[test]
fn new_dev_workspace_sessions_show_layout_pane_summary() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(None);

    let mut new_cmd = Command::cargo_bin("nomux").unwrap();
    new_cmd
        .args(["new", "--detach", "--layout", "dev", "dev"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success();

    let metadata = only_workspace_metadata(home.path());
    let list_output = format!("{}\n", metadata.backend_session);
    let fake_zellij = fake_zellij_dir_with_log(Some(&list_output));
    let mut sessions = Command::cargo_bin("nomux").unwrap();
    sessions
        .args(["sessions"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .stdout(contains("dev\trunning"))
        .stdout(contains("4 known panes\teditor, server, tests, actions"));
}

#[test]
fn demo_command_starts_named_demo_workspace_detached() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some(""));
    let log_path = fake_zellij.path().join("zellij.log");

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["demo", "--detach"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
        .assert()
        .success()
        .stdout(contains("Started NoMux demo session demo"))
        .stdout(contains("Attach with: nomux attach demo"));

    let metadata = only_workspace_metadata(home.path());
    assert_eq!(metadata.display_name, "demo");
    assert_eq!(
        metadata.layout,
        home.path()
            .join("layouts")
            .join("demo.kdl")
            .display()
            .to_string()
    );
    let layout = std::fs::read_to_string(metadata.layout).unwrap();
    assert!(layout.contains("NoMux demo"));
    assert!(layout.contains("sample log"));
    assert!(
        layout.contains("pane name=\"nomux-app-shell\" size=2 borderless=true")
            || layout.contains("nomux action bar --watch")
    );
}

#[test]
fn show_action_bar_false_omits_generated_action_pane() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(None);
    std::fs::write(
        home.path().join("config.toml"),
        "[ui]\nshow_action_bar = false\n",
    )
    .unwrap();

    let mut new_cmd = Command::cargo_bin("nomux").unwrap();
    new_cmd
        .args(["new", "--detach", "--layout", "dev", "quiet"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success();

    let layout = std::fs::read_to_string(home.path().join("layouts").join("dev.kdl")).unwrap();
    assert!(!layout.contains("nomux action bar"));
    assert!(!layout.contains("pane size=2 borderless=true command=\"sh\""));

    let metadata = only_workspace_metadata(home.path());
    assert_eq!(metadata.panes.len(), 3);
    assert_eq!(metadata.panes[0].label, "editor");
    assert_eq!(metadata.panes[1].label, "server");
    assert_eq!(metadata.panes[2].label, "tests");

    let list_output = format!("{}\n", metadata.backend_session);
    let fake_zellij = fake_zellij_dir_with_log(Some(&list_output));
    let mut sessions = Command::cargo_bin("nomux").unwrap();
    sessions
        .args(["sessions"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .stdout(contains("quiet\trunning"))
        .stdout(contains("3 known panes\teditor, server, tests"))
        .stdout(contains("actions").not());
}

#[test]
fn first_run_hint_names_owned_detach_binding() {
    let home = tempfile::tempdir().unwrap();
    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("Start:"))
        .stdout(contains("nomux new [name]"))
        .stdout(contains("nomux start monitor --detach"))
        .stdout(contains("nomux doctor"))
        .stdout(contains("F-key actions"))
        .stdout(contains("F10 to leave the session running"))
        .stdout(is_match("Ctrl-o").unwrap().not());
}

#[test]
fn default_empty_state_shows_onboarding_workflow() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some(""));

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .stdout(contains("NoMux keeps terminal sessions running"))
        .stdout(contains("Start:"))
        .stdout(contains("nomux new dev"))
        .stdout(contains("Later:"))
        .stdout(contains("nomux attach dev"))
        .stdout(contains("Inside a session:"))
        .stdout(contains("F1 Help"))
        .stdout(contains("F9 Layouts"))
        .stdout(contains("F10 Leave"))
        .stdout(contains("F10 Detach").not());
}

#[test]
fn palette_query_finds_core_actions_presets_layouts_help_and_sessions() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some("nomux-running\n"));
    let metadata_dir = home.path().join("workspaces");
    let mut metadata = WorkspaceMetadata::new("running".to_string(), None, "dev".to_string());
    metadata.backend_session = "nomux-running".to_string();
    write_metadata(
        &metadata_dir.join(format!("{}.json", metadata.id)),
        &metadata,
    )
    .unwrap();
    std::fs::write(
        home.path().join("config.toml"),
        r#"[[saved_commands]]
name = "tests"
command = "cargo test"

[[saved_commands]]
name = "unit tests"
command = "cargo test -- --ignored"

[[pane_presets]]
name = "logs"
command = "tail -f app.log"

[[pane_presets]]
name = "log pane"
command = "tail -f app.log"

[[menu_entries]]
label = "Deploy staging"
menu = "Commands"
command = "./deploy staging"
danger = "destructive"
confirm = true

[[saved_prompts]]
name = "Review PR"
text = "Review this diff."
"#,
    )
    .unwrap();

    for (query, expected) in [
        ("split", "action\tsplit-right\tnomux action split-right"),
        (
            "logs",
            "preset\tlogs\tnomux preset run logs --workspace <workspace>",
        ),
        (
            "log pane",
            "preset\tlog pane\tnomux preset run 'log pane' --workspace <workspace>",
        ),
        (
            "unit tests",
            "command\tunit tests\tnomux command run 'unit tests' --workspace <workspace>",
        ),
        (
            "deploy",
            "workflow\tDeploy staging\tconfigured command: ./deploy staging (confirmation required)",
        ),
        (
            "review pr",
            "prompt\tReview PR\ttext template: Review this diff.",
        ),
        ("dev", "layout\tdev\tnomux new --layout dev [name]"),
        (
            "layout grid",
            "action\tlayout grid\tnomux action layout 2x2",
        ),
        ("commands", "help\tcommands\tnomux help commands"),
        ("running", "session\trunning\tnomux attach running"),
    ] {
        let mut cmd = Command::cargo_bin("nomux").unwrap();
        cmd.args(["palette", "--query", query])
            .env("NOMUX_HOME", home.path())
            .env("PATH", fake_zellij.path())
            .assert()
            .success()
            .stdout(contains(expected));
    }
}

#[test]
fn palette_run_does_not_execute_configured_workflow_metadata() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some("nomux-running\n"));
    let log_path = fake_zellij.path().join("zellij.log");
    let metadata_dir = home.path().join("workspaces");
    let mut metadata = WorkspaceMetadata::new("running".to_string(), None, "dev".to_string());
    metadata.backend_session = "nomux-running".to_string();
    write_metadata(
        &metadata_dir.join(format!("{}.json", metadata.id)),
        &metadata,
    )
    .unwrap();
    std::fs::write(
        home.path().join("config.toml"),
        r#"[[menu_entries]]
label = "Deploy staging"
menu = "Commands"
command = "./deploy staging"
danger = "destructive"
confirm = true

[[saved_prompts]]
name = "Review PR"
text = "Review this diff."
"#,
    )
    .unwrap();

    let mut workflow = Command::cargo_bin("nomux").unwrap();
    workflow
        .args([
            "palette",
            "--run",
            "Deploy staging",
            "--workspace",
            "running",
        ])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("ZELLIJ", "0")
        .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
        .assert()
        .failure()
        .stderr(contains(
            "configured workflow 'Deploy staging' is discoverable only",
        ));

    let mut prompt = Command::cargo_bin("nomux").unwrap();
    prompt
        .args(["palette", "--run", "Review PR"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .failure()
        .stderr(contains("saved prompt 'Review PR' is a text template"));

    let log = std::fs::read_to_string(log_path).unwrap_or_default();
    assert!(
        !log.contains("./deploy staging"),
        "palette must not execute configured workflow metadata yet"
    );
}

#[test]
fn palette_run_executes_matching_preset() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some("nomux-running\n"));
    let log_path = fake_zellij.path().join("zellij.log");
    let metadata_dir = home.path().join("workspaces");
    let mut metadata = WorkspaceMetadata::new("running".to_string(), None, "simple".to_string());
    metadata.backend_session = "nomux-running".to_string();
    write_metadata(
        &metadata_dir.join(format!("{}.json", metadata.id)),
        &metadata,
    )
    .unwrap();
    std::fs::write(
        home.path().join("config.toml"),
        r#"[[pane_presets]]
name = "logs"
command = "tail -f app.log"
"#,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["palette", "--run", "logs", "--workspace", "running"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("ZELLIJ", "0")
        .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
        .assert()
        .success()
        .stdout(contains("Running pane preset logs: tail -f app.log"))
        .stdout(contains("Preset applied to running"));

    let log = std::fs::read_to_string(log_path).unwrap();
    assert!(log.contains("action new-pane -- tail -f app.log"));
}

#[test]
fn palette_run_detach_dispatches_native_zellij_action() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some("nomux-running\n"));
    let metadata_dir = home.path().join("workspaces");
    let mut metadata = WorkspaceMetadata::new("running".to_string(), None, "simple".to_string());
    metadata.backend_session = "nomux-running".to_string();
    write_metadata(
        &metadata_dir.join(format!("{}.json", metadata.id)),
        &metadata,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["palette", "--run", "detach", "--workspace", "running"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("ZELLIJ", "0")
        .env(
            "NOMUX_FAKE_ZELLIJ_LOG",
            fake_zellij.path().join("zellij.log"),
        )
        .assert()
        .success()
        .stdout(contains("Action applied to running"));

    let log = std::fs::read_to_string(fake_zellij.path().join("zellij.log")).unwrap();
    assert!(log.contains("action detach"));
}

#[test]
fn invalid_config_fails_and_names_path() {
    let home = tempfile::tempdir().unwrap();
    let config_path = home.path().join("config.toml");
    std::fs::write(&config_path, "[ui\nunicode = \"ascii\"").unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.arg("sessions")
        .env("NOMUX_HOME", home.path())
        .assert()
        .failure()
        .stderr(contains(config_path.display().to_string()));
}

#[test]
fn doctor_reports_invalid_config_without_failing() {
    let home = tempfile::tempdir().unwrap();
    let config_path = home.path().join("config.toml");
    std::fs::write(&config_path, "[ui\nunicode = \"ascii\"").unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.arg("doctor")
        .env("NOMUX_HOME", home.path())
        .assert()
        .success()
        .stdout(contains("Config: invalid"))
        .stdout(contains(config_path.display().to_string()));
}

#[test]
fn doctor_reports_invalid_project_config_without_failing() {
    let home = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    let project_config_dir = project.path().join(".nomux");
    std::fs::create_dir(&project_config_dir).unwrap();
    let config_path = project_config_dir.join("config.toml");
    std::fs::write(&config_path, "[workspace]\ndefault_layout = \"   \"").unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.current_dir(project.path())
        .arg("doctor")
        .env("NOMUX_HOME", home.path())
        .assert()
        .success()
        .stdout(contains("Config: invalid"))
        .stdout(contains(config_path.display().to_string()))
        .stdout(contains("workspace.default_layout must not be empty"));
}

#[test]
fn doctor_summarizes_configured_workflow_metadata_counts() {
    let home = tempfile::tempdir().unwrap();
    std::fs::write(
        home.path().join("config.toml"),
        r#"[[saved_commands]]
name = "tests"
command = "cargo test"

[[menu_entries]]
label = "Deploy staging"
menu = "Commands"
command = "./deploy staging"
danger = "destructive"
confirm = true

[[saved_prompts]]
name = "Review PR"
text = "Review this diff."

[[pane_presets]]
name = "logs"
command = "tail -f app.log"
"#,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.arg("doctor")
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("Config: ok"))
        .stdout(contains("saved_commands=1"))
        .stdout(contains("menu_entries=1"))
        .stdout(contains("saved_prompts=1"))
        .stdout(contains("pane_presets=1"));
}

#[test]
fn doctor_reports_terminal_capability_warnings() {
    let home = tempfile::tempdir().unwrap();
    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.arg("doctor")
        .env("NOMUX_HOME", home.path())
        .env("TERM", "dumb")
        .env("NO_COLOR", "1")
        .env("TMUX", "/tmp/tmux")
        .env("SSH_CONNECTION", "127.0.0.1 123 127.0.0.1 22")
        .assert()
        .success()
        .stdout(contains("Terminal: TERM=dumb"))
        .stdout(contains("color=disabled"))
        .stdout(contains("unicode=limited"))
        .stdout(contains("ssh=true"))
        .stdout(contains("tmux=true"))
        .stdout(contains("warnings=dumb-terminal,nested-mux,ssh,no-color"));
}

#[test]
fn doctor_reports_stale_metadata_with_cleanup_hint() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some(""));
    let metadata_dir = home.path().join("workspaces");
    let mut metadata = WorkspaceMetadata::new("stale".to_string(), None, "simple".to_string());
    metadata.backend_session = "nomux-missing".to_string();
    write_metadata(
        &metadata_dir.join(format!("{}.json", metadata.id)),
        &metadata,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.arg("doctor")
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .stdout(contains("Metadata:"))
        .stdout(contains("stale=1"))
        .stdout(contains("session metadata files"))
        .stdout(contains("workspace files").not())
        .stdout(contains("nomux cleanup <name> --yes"));
}

#[test]
fn doctor_does_not_report_exited_backend_session_as_stale_metadata() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some(
        "nomux-exited [Created 0s ago] (EXITED - attach to resurrect)\n",
    ));
    let metadata_dir = home.path().join("workspaces");
    let mut metadata = WorkspaceMetadata::new("exited".to_string(), None, "simple".to_string());
    metadata.backend_session = "nomux-exited".to_string();
    write_metadata(
        &metadata_dir.join(format!("{}.json", metadata.id)),
        &metadata,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.arg("doctor")
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .stdout(contains("Metadata:"))
        .stdout(contains("stale=1").not())
        .stdout(contains("nomux cleanup <name> --yes").not());
}

#[test]
fn help_exposes_cleanup_command() {
    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.arg("--help")
        .assert()
        .success()
        .stdout(contains("cleanup"));
}

#[test]
fn contextual_help_lists_topics() {
    let home = tempfile::tempdir().unwrap();
    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.arg("help")
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("NoMux help topics"))
        .stdout(contains("actions"))
        .stdout(contains("commands"))
        .stdout(contains("palette"))
        .stdout(contains("layouts"))
        .stdout(contains("demo"))
        .stdout(contains("config"));
}

#[test]
fn contextual_help_exposes_demo_workspace() {
    let home = tempfile::tempdir().unwrap();
    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["help", "demo"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("Demo"))
        .stdout(contains("nomux demo"))
        .stdout(contains("nomux attach demo"))
        .stdout(contains("layout"))
        .stdout(contains("app shell"))
        .stdout(contains("action helper").not());
}

#[test]
fn contextual_help_actions_and_commands_are_discoverable() {
    let home = tempfile::tempdir().unwrap();

    let mut actions = Command::cargo_bin("nomux").unwrap();
    actions
        .args(["help", "actions"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("nomux action split-right"))
        .stdout(contains("nomux action resize increase right"))
        .stdout(contains("F1 Help"))
        .stdout(contains("Alt+Arrow Focus"))
        .stdout(contains("F7 Focus Next"))
        .stdout(contains("F10 Leave"))
        .stdout(contains(
            "F6 close pane may terminate the command running there",
        ))
        .stdout(contains(
            "CLI close still requires: nomux action close-pane --yes",
        ))
        .stdout(contains("nomux help terminal"));

    let mut commands = Command::cargo_bin("nomux").unwrap();
    commands
        .args(["help", "commands"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("nomux command pick --query test"))
        .stdout(contains("nomux command run tests --workspace"))
        .stdout(contains("[[menu_entries]]"))
        .stdout(contains("[[saved_prompts]]"))
        .stdout(contains(
            "palette shows workflows and prompts but does not run them yet",
        ));

    let mut palette = Command::cargo_bin("nomux").unwrap();
    palette
        .args(["help", "palette"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("nomux palette --query split"))
        .stdout(contains("nomux palette --query mouse"))
        .stdout(contains("nomux palette --query f12"))
        .stdout(contains("nomux palette --run logs --workspace"))
        .stdout(contains(
            "workflow and prompt rows are discoverable-only until confirmation/prompt UI exists",
        ));

    let mut config = Command::cargo_bin("nomux").unwrap();
    config
        .args(["help", "config"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("[[menu_entries]]"))
        .stdout(contains("danger = \"destructive\" requires confirm = true"))
        .stdout(contains("[[saved_prompts]]"))
        .stdout(contains("text templates, not shell commands"));

    let mut layouts = Command::cargo_bin("nomux").unwrap();
    layouts
        .args(["help", "layouts"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("F9 opens layout help"))
        .stdout(contains("Alt+1 applies side-by-side"))
        .stdout(contains("nomux action layout 2x1"))
        .stdout(contains("nomux action layout 2x2"));
}

#[test]
fn visible_controls_have_cli_and_help_fallbacks() {
    let mut help = Command::cargo_bin("nomux").unwrap();
    help.args(["help", "actions"])
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("F1 Help"))
        .stdout(contains("nomux action help"))
        .stdout(contains("F2 New Pane"))
        .stdout(contains("nomux action new-shell"))
        .stdout(contains("F3 Split Right"))
        .stdout(contains("nomux action split-right"))
        .stdout(contains("F4 Split Down"))
        .stdout(contains("nomux action split-down"))
        .stdout(contains("F5 Rename"))
        .stdout(contains("nomux action rename <label>"))
        .stdout(contains("Alt+Arrow Focus"))
        .stdout(contains("nomux action focus <left|right|up|down>"))
        .stdout(contains("F7 Focus Next"))
        .stdout(contains("nomux action focus-next"))
        .stdout(contains("F8 Zoom"))
        .stdout(contains("nomux action zoom"))
        .stdout(contains("F9 Layouts"))
        .stdout(contains("nomux action layouts"))
        .stdout(contains("nomux action layout 2x1|1x2|2x2"))
        .stdout(contains("F10 Leave Running"))
        .stdout(contains("Return later with: nomux"))
        .stdout(contains("Compatibility"))
        .stdout(contains("nomux workspaces"))
        .stdout(contains("nomux attach <name>"))
        .stdout(contains("New Tab"))
        .stdout(contains("nomux action new-tab"))
        .stdout(contains("Next Tab"))
        .stdout(contains("nomux action next-tab"))
        .stdout(contains("Previous Tab"))
        .stdout(contains("nomux action previous-tab"))
        .stdout(contains("Rename Tab"))
        .stdout(contains("nomux action rename-tab <label>"))
        .stdout(contains("Close Tab..."))
        .stdout(contains("nomux action close-tab --yes"))
        .stdout(contains("F6 Close Pane..."))
        .stdout(contains("nomux action close-pane --yes"));
}

#[test]
fn palette_exposes_visible_layout_and_focus_actions() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some(""));

    let mut layout = Command::cargo_bin("nomux").unwrap();
    layout
        .args(["palette", "--query", "layout"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .stdout(contains("nomux action layout 2x2"))
        .stdout(contains("nomux new --layout grid [name]"));

    let mut focus = Command::cargo_bin("nomux").unwrap();
    focus
        .args(["palette", "--query", "focus"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .stdout(contains("nomux action focus-next"))
        .stdout(contains("nomux action focus left"))
        .stdout(contains("nomux action focus right"))
        .stdout(contains("nomux action focus up"))
        .stdout(contains("nomux action focus down"));
}

#[test]
fn palette_exposes_tab_actions() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some(""));

    let mut tabs = Command::cargo_bin("nomux").unwrap();
    tabs.args(["palette", "--query", "tab"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .stdout(contains("new-tab"))
        .stdout(contains("nomux action new-tab"))
        .stdout(contains("next-tab"))
        .stdout(contains("nomux action next-tab"))
        .stdout(contains("previous-tab"))
        .stdout(contains("nomux action previous-tab"))
        .stdout(contains("rename-tab"))
        .stdout(contains("nomux action rename-tab <label>"))
        .stdout(contains("close-tab"))
        .stdout(contains("nomux action close-tab --yes"));
}

#[test]
fn palette_exposes_rename_for_visible_f5_control() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some(""));

    let mut rename = Command::cargo_bin("nomux").unwrap();
    rename
        .args(["palette", "--query", "rename"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .stdout(contains("action\trename-pane\tnomux action rename <label>"));

    let mut f5 = Command::cargo_bin("nomux").unwrap();
    f5.args(["palette", "--query", "f5"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .stdout(contains("action\tf5 rename\tnomux action rename <label>"));
}

#[test]
fn palette_exposes_mouse_help_for_visible_f12_control() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some(""));

    let mut query = Command::cargo_bin("nomux").unwrap();
    query
        .args(["palette", "--query", "mouse"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .stdout(contains("help\tmouse\tnomux help terminal"));

    let mut f12_query = Command::cargo_bin("nomux").unwrap();
    f12_query
        .args(["palette", "--query", "f12"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .stdout(contains("help\tf12 mouse\tnomux help terminal"));

    let mut run = Command::cargo_bin("nomux").unwrap();
    run.args(["palette", "--run", "mouse"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .stdout(contains("Mouse not behaving?"))
        .stdout(contains("F12 toggles Zellij mouse mode"));
}

#[test]
fn contextual_help_terminal_fallbacks_are_discoverable() {
    let home = tempfile::tempdir().unwrap();
    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["help", "terminal"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("F-keys or Alt+Arrows not working?"))
        .stdout(contains("nomux action split-right"))
        .stdout(contains("nomux action focus left"))
        .stdout(contains("If Alt+M types text"))
        .stdout(contains("Alt/Meta to send Esc"))
        .stdout(contains("Mouse not behaving?"))
        .stdout(contains("Keyboard fallback: Alt+Arrow or F7"))
        .stdout(contains(
            "Set mouse = \"disabled\" if this terminal needs normal selection by default",
        ))
        .stdout(contains(
            "NoMux cannot detect live mouse capture state from a detached CLI command yet",
        ))
        .stdout(contains("Drag pane borders to resize"))
        .stdout(contains("Mouse wheel behavior depends"))
        .stdout(contains("F12 toggles Zellij mouse mode"))
        .stdout(contains("Hold Shift"))
        .stdout(contains("keybinding-only"))
        .stdout(contains(
            "no `zellij action toggle-mouse-mode` CLI fallback",
        ))
        .stdout(contains("copy and scrollback"))
        .stdout(contains("nomux help actions"))
        .stdout(contains("NO_COLOR=1 nomux doctor"))
        .stdout(contains("TERM=dumb nomux doctor"))
        .stdout(contains("unicode = \"ascii\""))
        .stdout(contains("mouse = \"disabled\""))
        .stdout(contains("nomux action bar --width 40 --ascii"))
        .stdout(contains("nomux command history"))
        .stdout(contains("nomux command run <name>"));
}

#[test]
fn contextual_help_unknown_topic_fails_with_topics() {
    let home = tempfile::tempdir().unwrap();
    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["help", "missing"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .failure()
        .stderr(contains("unknown help topic 'missing'"))
        .stderr(contains("actions"))
        .stderr(contains("commands"));
}

#[test]
fn unknown_start_template_fails_before_backend_launch() {
    let home = tempfile::tempdir().unwrap();
    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["start", "unknown", "--detach"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .failure()
        .stderr(contains("unknown template 'unknown'"));
}

#[test]
fn action_help_prints_discoverable_operations() {
    let home = tempfile::tempdir().unwrap();
    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["action", "help"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("NoMux Help"))
        .stdout(contains("Common actions"))
        .stdout(contains("F1 Help"))
        .stdout(contains("F2 New Pane"))
        .stdout(contains("Alt+Arrow Focus"))
        .stdout(contains("F10 Leave"))
        .stdout(contains("Dangerous"))
        .stdout(contains("F6 Close Pane may terminate"));
}

#[test]
fn action_layouts_prints_discoverable_layout_panel() {
    let home = tempfile::tempdir().unwrap();
    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["action", "layouts"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("NoMux Layouts"))
        .stdout(contains("Alt+1  Side by side"))
        .stdout(contains("Alt+2  Stacked"))
        .stdout(contains("Alt+4  Grid"))
        .stdout(contains("nomux action layout 2x2"))
        .stdout(contains("Esc Cancel"));
}

#[test]
fn action_menu_json_exports_shared_config_aware_menu_model() {
    let home = tempfile::tempdir().unwrap();
    std::fs::write(
        home.path().join("config.toml"),
        r#"[[menu_entries]]
label = "Deploy staging"
menu = "Commands"
command = "./deploy staging"
danger = "destructive"
confirm = true

[[saved_prompts]]
name = "Review PR"
text = "Review this diff."
"#,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    let output = cmd
        .args(["action", "menu", "--json"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let value: serde_json::Value = serde_json::from_slice(&output).unwrap();
    let categories = value["categories"]
        .as_array()
        .expect("menu JSON should contain categories");

    let labels: Vec<_> = categories
        .iter()
        .map(|category| category["label"].as_str().unwrap())
        .collect();
    assert_eq!(
        labels,
        vec!["Session", "Pane", "Tabs", "Layout", "Commands", "Help"]
    );

    let commands = categories
        .iter()
        .find(|category| category["label"] == "Commands")
        .expect("Commands category");
    let items = commands["items"]
        .as_array()
        .expect("Commands should contain items");
    let item_labels: Vec<_> = items
        .iter()
        .map(|item| item["label"].as_str().unwrap())
        .collect();
    assert_eq!(
        item_labels,
        vec!["Saved Commands", "Deploy staging", "Prompt: Review PR"]
    );

    let deploy = items
        .iter()
        .find(|item| item["label"] == "Deploy staging")
        .expect("Deploy staging item");
    assert_eq!(deploy["danger"], "destructive");
    assert_eq!(deploy["action"]["type"], "user_command");
    assert_eq!(deploy["action"]["command"], "./deploy staging");
    assert_eq!(deploy["action"]["confirm"], true);

    let prompt = items
        .iter()
        .find(|item| item["label"] == "Prompt: Review PR")
        .expect("prompt item");
    assert_eq!(prompt["danger"], "safe");
    assert_eq!(prompt["action"]["type"], "saved_prompt");
    assert_eq!(prompt["action"]["text"], "Review this diff.");
}

#[test]
fn action_menu_json_plugin_release_projection_never_advertises_unvalidated_clicks() {
    let home = tempfile::tempdir().unwrap();
    std::fs::write(
        home.path().join("config.toml"),
        r#"[[menu_entries]]
label = "Deploy staging"
menu = "Commands"
command = "./deploy staging"
danger = "destructive"
confirm = true

[[saved_prompts]]
name = "Review PR"
text = "Review this diff."
"#,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    let output = cmd
        .args(["action", "menu", "--json", "--plugin-release"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let value: serde_json::Value = serde_json::from_slice(&output).unwrap();
    let categories = value["categories"]
        .as_array()
        .expect("menu JSON should contain categories");

    let session = categories
        .iter()
        .find(|category| category["label"] == "Session")
        .expect("Session category");
    let session_items = session["items"].as_array().unwrap();
    let native_sessions = session_items
        .iter()
        .find(|item| item["label"] == "Zellij Sessions...")
        .unwrap();
    let detach = session_items
        .iter()
        .find(|item| item["label"] == "Leave Running")
        .unwrap();
    assert_eq!(
        native_sessions["action"]["command"],
        "open_native_session_manager"
    );
    assert_eq!(native_sessions["plugin_release"]["availability"], "enabled");
    assert!(native_sessions["plugin_release"]["hint"].is_null());
    assert_eq!(detach["plugin_release"]["availability"], "enabled");
    assert!(detach["plugin_release"]["hint"].is_null());

    let pane = categories
        .iter()
        .find(|category| category["label"] == "Pane")
        .expect("Pane category");
    let pane_items = pane["items"].as_array().unwrap();
    let split_right = pane_items
        .iter()
        .find(|item| item["label"] == "Split Right")
        .unwrap();
    let close_pane = pane_items
        .iter()
        .find(|item| item["label"] == "Close Pane...")
        .unwrap();
    let rename_pane = pane_items
        .iter()
        .find(|item| item["label"] == "Rename Pane")
        .unwrap();
    assert_eq!(split_right["plugin_release"]["availability"], "enabled");
    assert!(split_right["plugin_release"]["hint"].is_null());
    assert_eq!(
        close_pane["plugin_release"]["availability"],
        "confirmation_required"
    );
    assert_eq!(
        rename_pane["plugin_release"]["availability"],
        "prompt_required"
    );

    let commands = categories
        .iter()
        .find(|category| category["label"] == "Commands")
        .expect("Commands category");
    let command_items = commands["items"].as_array().unwrap();
    let deploy = command_items
        .iter()
        .find(|item| item["label"] == "Deploy staging")
        .unwrap();
    let prompt = command_items
        .iter()
        .find(|item| item["label"] == "Prompt: Review PR")
        .unwrap();
    assert_eq!(deploy["plugin_release"]["availability"], "enabled");
    assert!(deploy["plugin_release"]["hint"].is_null());
    assert_eq!(prompt["plugin_release"]["availability"], "enabled");
    assert!(prompt["plugin_release"]["hint"].is_null());

    let help = categories
        .iter()
        .find(|category| category["label"] == "Help")
        .expect("Help category");
    let help_item = help["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["label"] == "Help")
        .unwrap();
    assert_eq!(help_item["plugin_release"]["availability"], "enabled");
}

#[test]
fn action_bar_renders_discoverable_actions() {
    let home = tempfile::tempdir().unwrap();
    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["action", "bar", "--width", "180"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("NoMux"))
        .stdout(contains("Session | Pane | Tabs | Layout | Commands | Help"))
        .stdout(contains("nomux = choose session"))
        .stdout(contains("nomux new = new session"))
        .stdout(contains("[F1/?] Help"))
        .stdout(contains("[F3] Split"))
        .stdout(contains("[F4] Split"))
        .stdout(contains("[F5] Rename"))
        .stdout(contains("[F7] Focus"))
        .stdout(contains("[F8] Zoom"))
        .stdout(contains("[F6] Close"))
        .stdout(contains("[F10] Leave"))
        .stdout(contains("• Resize •").not())
        .stdout(contains("nomux action help").not());
}

#[test]
fn default_action_bar_surfaces_secondary_controls_without_overflow() {
    let home = tempfile::tempdir().unwrap();
    let output = Command::cargo_bin("nomux")
        .unwrap()
        .args(["action", "bar", "--width", "80"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let stdout = String::from_utf8(output).unwrap();

    for label in ["Session", "Pane", "[F1/?] Help", "[F2] New", "[F10] Leave"] {
        assert!(stdout.contains(label), "missing {label}");
    }
    assert!(stdout
        .lines()
        .filter(|line| line.starts_with("NoMux") || line.starts_with("More"))
        .all(|line| line.chars().count() <= 80));
}

#[test]
fn screenshot_asset_uses_current_visible_control_labels() {
    let screenshot = include_str!("../docs/assets/nomux-screenshot.svg");

    assert!(screenshot.contains("Session | Pane | Tabs | Layout | Commands | Help"));
    assert!(screenshot.contains("F2 New Pane"));
    assert!(screenshot.contains("F10 Leave"));
    assert!(screenshot.contains("nomux new = new session"));
    assert!(!screenshot.contains("F2 New  "));
    assert!(!screenshot.contains("F6 Close  "));
    assert!(!screenshot.contains("F10 Detach"));
}

#[test]
fn pane_phase_two_actions_dispatch_to_zellij() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some("nomux-running\n"));
    let log_path = fake_zellij.path().join("zellij.log");
    let metadata_dir = home.path().join("workspaces");
    let mut metadata = WorkspaceMetadata::new("running".to_string(), None, "simple".to_string());
    metadata.backend_session = "nomux-running".to_string();
    write_metadata(
        &metadata_dir.join(format!("{}.json", metadata.id)),
        &metadata,
    )
    .unwrap();

    for args in [
        vec![
            "action",
            "--workspace",
            "running",
            "resize",
            "increase",
            "right",
        ],
        vec!["action", "--workspace", "running", "zoom"],
        vec!["action", "--workspace", "running", "focus-next"],
        vec!["action", "--workspace", "running", "focus", "left"],
    ] {
        let mut cmd = Command::cargo_bin("nomux").unwrap();
        cmd.args(args)
            .env("NOMUX_HOME", home.path())
            .env("PATH", fake_zellij.path())
            .env("ZELLIJ", "0")
            .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
            .assert()
            .success()
            .stdout(contains("Action applied to running"));
    }

    let log = std::fs::read_to_string(log_path).unwrap();
    assert!(log.contains("action resize increase right"));
    assert!(log.contains("action toggle-fullscreen"));
    assert!(log.contains("action focus-next-pane"));
    assert!(log.contains("action move-focus left"));
}

#[test]
fn layout_action_applies_quick_layout_to_active_tab() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some("nomux-running\n"));
    let log_path = fake_zellij.path().join("zellij.log");
    let plugin_path = layouts::app_shell_plugin_path(&nomux::paths::NomuxPaths::from_home(
        home.path().to_path_buf(),
    ));
    std::fs::create_dir_all(plugin_path.parent().unwrap()).unwrap();
    std::fs::write(&plugin_path, b"wasm").unwrap();
    let metadata_dir = home.path().join("workspaces");
    let mut metadata = WorkspaceMetadata::new("running".to_string(), None, "simple".to_string());
    metadata.backend_session = "nomux-running".to_string();
    write_metadata(
        &metadata_dir.join(format!("{}.json", metadata.id)),
        &metadata,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["action", "--workspace", "running", "layout", "2x2"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("ZELLIJ", "0")
        .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
        .env(
            "NOMUX_FAKE_ZELLIJ_ACTION_HELP",
            "SUBCOMMANDS:\n    override-layout\n",
        )
        .assert()
        .success()
        .stdout(contains("Applied layout 2x2 to running"));

    let log = std::fs::read_to_string(log_path).unwrap();
    assert!(log.contains("action override-layout"));
    assert!(log.contains("quick-2x2.kdl"));
    assert!(!log.contains("--retain-existing-terminal-panes"));
    assert!(log.contains("--apply-only-to-active-tab"));

    let quick_layout = std::fs::read_to_string(home.path().join("layouts").join("quick-2x2.kdl"))
        .expect("quick layout should be materialized");
    assert!(quick_layout.contains("pane name=\"nomux-app-shell\" size=2 borderless=true"));
    assert!(quick_layout.contains(&format!(
        "plugin location=\"file:{}\"",
        plugin_path.display()
    )));
    assert!(quick_layout.contains("workspace_name \"running\""));
    assert!(!quick_layout.contains("nomux action bar --watch"));
}

#[test]
fn layout_action_applies_reset_simple_layout_to_active_tab() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some("nomux-running\n"));
    let log_path = fake_zellij.path().join("zellij.log");
    let metadata_dir = home.path().join("workspaces");
    let mut metadata = WorkspaceMetadata::new("running".to_string(), None, "simple".to_string());
    metadata.backend_session = "nomux-running".to_string();
    write_metadata(
        &metadata_dir.join(format!("{}.json", metadata.id)),
        &metadata,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["action", "--workspace", "running", "layout", "reset"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("ZELLIJ", "0")
        .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
        .env(
            "NOMUX_FAKE_ZELLIJ_ACTION_HELP",
            "SUBCOMMANDS:\n    override-layout\n",
        )
        .assert()
        .success()
        .stdout(contains("Applied layout reset"));

    let log = std::fs::read_to_string(log_path).unwrap();
    assert!(log.contains("action override-layout"));
    assert!(log.contains("simple.kdl"));
}

#[test]
fn layout_action_explains_when_zellij_cannot_override_layouts() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some("nomux-running\n"));
    let log_path = fake_zellij.path().join("zellij.log");
    let metadata_dir = home.path().join("workspaces");
    let mut metadata = WorkspaceMetadata::new("running".to_string(), None, "simple".to_string());
    metadata.backend_session = "nomux-running".to_string();
    write_metadata(
        &metadata_dir.join(format!("{}.json", metadata.id)),
        &metadata,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["action", "--workspace", "running", "layout", "2x2"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("ZELLIJ", "0")
        .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
        .assert()
        .failure()
        .stderr(contains(
            "this Zellij version does not support runtime layout override",
        ))
        .stderr(contains("nomux action layouts"))
        .stderr(contains("upgrade Zellij"));

    let log = std::fs::read_to_string(log_path).unwrap();
    assert!(log.contains("action --help"));
    assert!(!log.contains("action override-layout"));
}

#[test]
fn action_bar_supports_ascii_and_small_width() {
    let home = tempfile::tempdir().unwrap();
    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["action", "bar", "--width", "24", "--ascii"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("[F1] Help"))
        .stdout(contains("F10"))
        .stdout(contains("→").not());
}

#[test]
fn action_bar_uses_ascii_when_config_requests_it() {
    let home = tempfile::tempdir().unwrap();
    std::fs::write(
        home.path().join("config.toml"),
        "[ui]\nunicode = \"ascii\"\n",
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["action", "bar", "--width", "80"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("[F3] Split>"))
        .stdout(contains("[F4] Splitv"))
        .stdout(is_match("→|↓").unwrap().not());
}

#[test]
fn action_bar_remains_keyboard_first_when_mouse_is_disabled() {
    let home = tempfile::tempdir().unwrap();
    std::fs::write(
        home.path().join("config.toml"),
        "[ui]\nmouse = \"disabled\"\n",
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["action", "bar", "--width", "80"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("[F2] New"))
        .stdout(contains("[F3] Split"))
        .stdout(contains("[F4] Split"))
        .stdout(contains("[F10] Leave"))
        .stdout(contains("F3 R").not())
        .stdout(contains("F4 D").not())
        .stdout(contains("F5 Ren").not())
        .stdout(contains("click").not());
}

#[test]
fn action_bar_accepts_explicit_workspace_context() {
    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args([
        "action",
        "bar",
        "--width",
        "120",
        "--workspace-name",
        "dev",
        "--pane-count",
        "3",
        "--mouse",
        "on",
    ])
    .env("PATH", "")
    .assert()
    .success()
    .stdout(contains("NoMux dev"))
    .stdout(contains("3 panes"))
    .stdout(contains("mouse:on"))
    .stdout(contains("[F1/?] Help"))
    .stdout(contains("[F10] Leave"));
}

#[test]
fn action_bar_uses_columns_when_width_is_omitted() {
    let home = tempfile::tempdir().unwrap();
    let output = Command::cargo_bin("nomux")
        .unwrap()
        .args(["action", "bar"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .env("COLUMNS", "42")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let stdout = String::from_utf8(output).unwrap();

    assert!(stdout
        .lines()
        .filter(|line| line.starts_with("NoMux")
            || line.starts_with("More")
            || line.starts_with("["))
        .all(|line| line.chars().count() <= 42));
    assert!(stdout.contains("[F10] Leave") || stdout.contains("F10"));
}

#[test]
fn action_bar_explicit_width_overrides_columns() {
    let home = tempfile::tempdir().unwrap();
    let output = Command::cargo_bin("nomux")
        .unwrap()
        .args(["action", "bar", "--width", "120"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .env("COLUMNS", "20")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let stdout = String::from_utf8(output).unwrap();

    assert!(stdout.contains("Session | Pane | Tabs | Layout | Commands | Help"));
    assert!(stdout.contains("[F3] Split"));
    assert!(stdout.lines().all(|line| line.chars().count() <= 120));
}

#[test]
fn action_bar_invalid_columns_falls_back_without_error() {
    let home = tempfile::tempdir().unwrap();
    let output = Command::cargo_bin("nomux")
        .unwrap()
        .args(["action", "bar"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .env("COLUMNS", "not-a-number")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let stdout = String::from_utf8(output).unwrap();

    assert!(stdout.contains("[F10] Leave") || stdout.contains("F10"));
    assert!(stdout.lines().all(|line| line.chars().count() <= 80));
}

#[test]
fn workspace_creation_applies_mouse_config_to_zellij_config() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir(None);
    std::fs::write(
        home.path().join("config.toml"),
        "[ui]\nmouse = \"disabled\"\n",
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["new", "--detach", "mouse-off"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success();

    let zellij_config = std::fs::read_to_string(home.path().join("zellij").join("config.kdl"))
        .expect("zellij config should be materialized");
    assert!(zellij_config.contains("mouse_mode false"));
    assert!(zellij_config.contains("bind \"F12\" { ToggleMouseMode; }"));

    let metadata = only_workspace_metadata(home.path());
    let layout = std::fs::read_to_string(metadata.layout).unwrap();
    assert!(layout.contains(
        "nomux action bar --watch --workspace-name mouse-off --pane-count 2 --mouse off"
    ));
}

#[test]
fn pane_action_requires_attached_zellij_client() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir(Some("nomux-running\n"));
    let metadata_dir = home.path().join("workspaces");
    let mut metadata = WorkspaceMetadata::new("running".to_string(), None, "simple".to_string());
    metadata.backend_session = "nomux-running".to_string();
    let metadata_path = metadata_dir.join(format!("{}.json", metadata.id));
    write_metadata(&metadata_path, &metadata).unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["action", "--workspace", "running", "split-right"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env_remove("ZELLIJ")
        .assert()
        .failure()
        .stderr(contains("must be run inside an attached Zellij client"));
}

#[test]
fn pane_action_without_workspace_uses_current_zellij_session() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some("nomux-running\nnomux-other\n"));
    let log_path = fake_zellij.path().join("zellij.log");
    let metadata_dir = home.path().join("workspaces");

    let mut running = WorkspaceMetadata::new("running".to_string(), None, "simple".to_string());
    running.backend_session = "nomux-running".to_string();
    write_metadata(&metadata_dir.join(format!("{}.json", running.id)), &running).unwrap();

    let mut other = WorkspaceMetadata::new("other".to_string(), None, "simple".to_string());
    other.backend_session = "nomux-other".to_string();
    write_metadata(&metadata_dir.join(format!("{}.json", other.id)), &other).unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["action", "new-tab"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("ZELLIJ", "0")
        .env("ZELLIJ_SESSION_NAME", "nomux-running")
        .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
        .assert()
        .success()
        .stdout(contains("Action applied to running"));

    let log = std::fs::read_to_string(log_path).unwrap();
    assert!(log.contains("action new-tab --layout"));
}

#[test]
fn pane_action_rejects_workspace_that_is_not_current_zellij_session() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some("nomux-target\nnomux-current\n"));
    let log_path = fake_zellij.path().join("zellij.log");
    let metadata_dir = home.path().join("workspaces");
    let mut target = WorkspaceMetadata::new("target one".to_string(), None, "simple".to_string());
    target.backend_session = "nomux-target".to_string();
    write_metadata(&metadata_dir.join(format!("{}.json", target.id)), &target).unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["action", "--workspace", "target one", "split-right"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("ZELLIJ", "0")
        .env("ZELLIJ_SESSION_NAME", "nomux-current")
        .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
        .assert()
        .failure()
        .stderr(contains("current Zellij session is nomux-current"))
        .stderr(contains("selected workspace target one uses nomux-target"))
        .stderr(contains("`nomux attach 'target one'`"));

    let log = std::fs::read_to_string(log_path).unwrap_or_default();
    assert!(log.contains("list-sessions"));
    assert!(!log.contains("action new-pane"));
}

#[test]
fn pane_navigation_and_resize_actions_call_zellij() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some("nomux-running\n"));
    let log_path = fake_zellij.path().join("zellij.log");
    let metadata_dir = home.path().join("workspaces");
    let mut metadata = WorkspaceMetadata::new("running".to_string(), None, "simple".to_string());
    metadata.backend_session = "nomux-running".to_string();
    write_metadata(
        &metadata_dir.join(format!("{}.json", metadata.id)),
        &metadata,
    )
    .unwrap();

    for args in [
        vec![
            "action",
            "--workspace",
            "running",
            "resize",
            "increase",
            "right",
        ],
        vec!["action", "--workspace", "running", "zoom"],
        vec!["action", "--workspace", "running", "focus-next"],
        vec!["action", "--workspace", "running", "focus", "left"],
    ] {
        let mut cmd = Command::cargo_bin("nomux").unwrap();
        cmd.args(args)
            .env("NOMUX_HOME", home.path())
            .env("PATH", fake_zellij.path())
            .env("ZELLIJ", "0")
            .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
            .assert()
            .success()
            .stdout(contains("Action applied to running"));
    }

    let log = std::fs::read_to_string(log_path).unwrap();
    assert!(log.contains("action resize increase right"));
    assert!(log.contains("action toggle-fullscreen"));
    assert!(log.contains("action focus-next-pane"));
    assert!(log.contains("action move-focus left"));
}

#[test]
fn tab_actions_dispatch_to_zellij_and_close_requires_confirmation() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some("nomux-running\n"));
    let log_path = fake_zellij.path().join("zellij.log");
    let metadata_dir = home.path().join("workspaces");
    let mut metadata = WorkspaceMetadata::new("running".to_string(), None, "simple".to_string());
    metadata.backend_session = "nomux-running".to_string();
    write_metadata(
        &metadata_dir.join(format!("{}.json", metadata.id)),
        &metadata,
    )
    .unwrap();

    let mut close_without_confirmation = Command::cargo_bin("nomux").unwrap();
    close_without_confirmation
        .args(["action", "--workspace", "running", "close-tab"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("ZELLIJ", "0")
        .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
        .assert()
        .failure()
        .stderr(contains("refusing to close the current tab"))
        .stderr(contains("nomux action close-tab --yes"));

    for args in [
        vec!["action", "--workspace", "running", "new-tab"],
        vec!["action", "--workspace", "running", "next-tab"],
        vec!["action", "--workspace", "running", "previous-tab"],
        vec!["action", "--workspace", "running", "rename-tab", "work"],
        vec!["action", "--workspace", "running", "close-tab", "--yes"],
    ] {
        let mut cmd = Command::cargo_bin("nomux").unwrap();
        cmd.args(args)
            .env("NOMUX_HOME", home.path())
            .env("PATH", fake_zellij.path())
            .env("ZELLIJ", "0")
            .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
            .assert()
            .success()
            .stdout(contains("Action applied to running"));
    }

    let log = std::fs::read_to_string(log_path).unwrap();
    assert!(log.contains("action new-tab --layout"));
    assert!(log.contains("simple.kdl"));
    assert!(log.contains("action go-to-next-tab"));
    assert!(log.contains("action go-to-previous-tab"));
    assert!(log.contains("action rename-tab work"));
    assert!(log.contains("action close-tab"));
}

#[test]
fn command_run_rejects_workspace_that_is_not_current_zellij_session() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some("nomux-target\nnomux-current\n"));
    let log_path = fake_zellij.path().join("zellij.log");
    let metadata_dir = home.path().join("workspaces");
    let mut target = WorkspaceMetadata::new("target one".to_string(), None, "simple".to_string());
    target.backend_session = "nomux-target".to_string();
    write_metadata(&metadata_dir.join(format!("{}.json", target.id)), &target).unwrap();
    std::fs::write(
        home.path().join("config.toml"),
        r#"[[saved_commands]]
name = "say"
command = "printf hello"
"#,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["command", "run", "say", "--workspace", "target one"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("ZELLIJ", "0")
        .env("ZELLIJ_SESSION_NAME", "nomux-current")
        .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
        .assert()
        .failure()
        .stderr(contains("current Zellij session is nomux-current"))
        .stderr(contains("selected workspace target one uses nomux-target"))
        .stderr(contains("`nomux attach 'target one'`"));

    let log = std::fs::read_to_string(log_path).unwrap_or_default();
    assert!(log.contains("list-sessions"));
    assert!(!log.contains("action new-pane"));
}

#[test]
fn start_monitor_detached_uses_monitor_layout() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir(None);
    let mut cmd = Command::cargo_bin("nomux").unwrap();

    cmd.args(["start", "monitor", "--detach"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .stdout(contains("Started session monitor"))
        .stdout(contains("nomux attach monitor"));

    let metadata = only_workspace_metadata(home.path());
    assert_eq!(metadata.display_name, "monitor");
    let expected_layout = home.path().join("layouts").join("monitor.kdl");
    assert_eq!(metadata.layout, expected_layout.display().to_string());

    let layout = std::fs::read_to_string(expected_layout).unwrap();
    assert!(layout.contains("pane name=\"monitor\""));
    assert!(layout.contains("nomux action bar --watch"));
    assert!(layout.contains("tail -f /dev/null"));

    let zellij_config = std::fs::read_to_string(home.path().join("zellij").join("config.kdl"))
        .expect("zellij config should be materialized");
    assert!(zellij_config.contains("bind \"F10\" { Detach; }"));
}

#[test]
fn new_workspace_uses_plugin_app_shell_when_artifact_is_installed() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir(None);
    let plugin_path = layouts::app_shell_plugin_path(&nomux::paths::NomuxPaths::from_home(
        home.path().to_path_buf(),
    ));
    std::fs::create_dir_all(plugin_path.parent().unwrap()).unwrap();
    std::fs::write(&plugin_path, b"wasm").unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["new", "--detach", "plugin-ui"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .stdout(contains("Created session plugin-ui"))
        .stdout(contains("nomux attach plugin-ui"));

    let metadata = only_workspace_metadata(home.path());
    let layout = std::fs::read_to_string(metadata.layout).unwrap();
    assert!(layout.contains("pane name=\"nomux-app-shell\" size=2 borderless=true"));
    assert!(layout.contains(&format!(
        "plugin location=\"file:{}\"",
        plugin_path.display()
    )));
    assert!(layout.contains("nomux action menu --json --plugin-release"));
    assert!(!layout.contains("nomux action bar --watch"));
}

#[test]
fn unnamed_new_workspace_uses_unique_default_when_project_name_exists() {
    let home = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    let project_name = project
        .path()
        .file_name()
        .unwrap()
        .to_string_lossy()
        .to_string();
    let fake_zellij = fake_zellij_dir(None);
    let metadata_dir = home.path().join("workspaces");
    let existing = WorkspaceMetadata::new(project_name.clone(), None, "simple".to_string());
    write_metadata(
        &metadata_dir.join(format!("{}.json", existing.id)),
        &existing,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["new", "--detach"])
        .current_dir(project.path())
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .stdout(contains(format!("Created session {project_name}-2")))
        .stdout(contains(format!(
            "Reconnect with: nomux attach {project_name}-2"
        )));
}

#[test]
fn detached_create_quotes_reconnect_command() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir(None);

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["new", "--detach", "dev space"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .stdout(contains("Created session dev space"))
        .stdout(contains("Reconnect with: nomux attach 'dev space'"));
}

#[test]
fn new_switch_creates_session_and_switches_current_zellij_client() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some(""));
    let log_path = fake_zellij.path().join("zellij.log");

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["new", "--switch", "fresh"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
        .env("ZELLIJ", "1")
        .env("ZELLIJ_SESSION_NAME", "nomux-current")
        .assert()
        .success()
        .stdout(contains("Created session fresh"))
        .stdout(contains("Switched to session fresh"))
        .stdout(contains("Reconnect with:").not());

    let metadata = only_workspace_metadata(home.path());
    assert_eq!(metadata.display_name, "fresh");
    let log = std::fs::read_to_string(log_path).unwrap();
    assert!(
        log.contains(&format!(
            "action switch-session {}",
            metadata.backend_session
        )),
        "zellij log:\n{log}"
    );
}

#[test]
fn new_rejects_detach_and_switch_together() {
    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["new", "--detach", "--switch", "confused"])
        .assert()
        .failure()
        .stderr(contains("--detach").and(contains("--switch")));
}

#[test]
fn project_config_default_layout_overrides_user_config_for_new_workspace() {
    let home = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir(None);
    std::fs::write(
        home.path().join("config.toml"),
        "[workspace]\ndefault_layout = \"simple\"\n",
    )
    .unwrap();
    std::fs::create_dir(project.path().join(".nomux")).unwrap();
    std::fs::write(
        project.path().join(".nomux").join("config.toml"),
        "[workspace]\ndefault_layout = \"monitor\"\n",
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.current_dir(project.path())
        .args(["new", "--detach", "project-layout"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success();

    let metadata = only_workspace_metadata(home.path());
    let expected_layout = home.path().join("layouts").join("monitor.kdl");
    assert_eq!(metadata.layout, expected_layout.display().to_string());
}

#[test]
fn cli_layout_overrides_project_config_for_new_workspace() {
    let home = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir(None);
    std::fs::create_dir(project.path().join(".nomux")).unwrap();
    std::fs::write(
        project.path().join(".nomux").join("config.toml"),
        "[workspace]\ndefault_layout = \"monitor\"\n",
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.current_dir(project.path())
        .args(["new", "--detach", "--layout", "simple", "cli-layout"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success();

    let metadata = only_workspace_metadata(home.path());
    let expected_layout = home.path().join("layouts").join("simple.kdl");
    assert_eq!(metadata.layout, expected_layout.display().to_string());
}

#[test]
fn new_workspace_accepts_dev_builtin_layout() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir(None);

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["new", "--detach", "--layout", "dev", "dev-layout"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success();

    let metadata = only_workspace_metadata(home.path());
    let expected_layout = home.path().join("layouts").join("dev.kdl");
    assert_eq!(metadata.layout, expected_layout.display().to_string());
    let layout = std::fs::read_to_string(expected_layout).unwrap();
    assert!(layout.contains("pane name=\"server\""));
    assert!(layout.contains("pane name=\"tests\""));
    assert!(layout.contains(
        "nomux action bar --watch --workspace-name dev-layout --pane-count 4 --mouse on"
    ));
}

#[test]
fn builtin_layout_action_bar_quotes_workspace_context() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir(None);

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["new", "--detach", "--layout", "simple", "dev \"space's\""])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success();

    let metadata = only_workspace_metadata(home.path());
    let layout = std::fs::read_to_string(metadata.layout).unwrap();
    assert!(layout.contains(
        "nomux action bar --watch --workspace-name 'dev \\\"space'\\\\''s\\\"' --pane-count 2 --mouse on"
    ));
}

#[test]
fn layout_list_and_preview_are_discoverable() {
    let home = tempfile::tempdir().unwrap();

    let mut list = Command::cargo_bin("nomux").unwrap();
    list.args(["layout", "list"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("simple\t"))
        .stdout(contains("dev\t"))
        .stdout(contains("grid\t"));

    let mut preview = Command::cargo_bin("nomux").unwrap();
    preview
        .args(["layout", "preview", "dev"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("Layout: dev"))
        .stdout(contains("pane name=\"server\""))
        .stdout(contains("pane name=\"tests\""));
}

#[test]
fn command_list_shows_saved_commands_from_config() {
    let home = tempfile::tempdir().unwrap();
    std::fs::write(
        home.path().join("config.toml"),
        r#"[[saved_commands]]
name = "tests"
command = "cargo test"

[[saved_commands]]
name = "server"
command = "npm run dev"
long_running = true
"#,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["command", "list"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("tests\tcargo test"))
        .stdout(contains("server\tlong-running\tnpm run dev"));
}

#[test]
fn command_add_and_remove_update_user_config() {
    let home = tempfile::tempdir().unwrap();

    let mut add = Command::cargo_bin("nomux").unwrap();
    add.args(["command", "add", "tests", "--", "cargo", "test"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("Saved command tests: cargo test"));

    let mut list = Command::cargo_bin("nomux").unwrap();
    list.args(["command", "list"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("tests\tcargo test"));

    let mut remove = Command::cargo_bin("nomux").unwrap();
    remove
        .args(["command", "remove", "tests"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("Removed saved command tests"));

    let config_text = std::fs::read_to_string(home.path().join("config.toml")).unwrap();
    assert!(!config_text.contains("cargo test"));
}

#[test]
fn command_add_quotes_arguments_with_spaces_for_later_run() {
    let home = tempfile::tempdir().unwrap();

    let mut add = Command::cargo_bin("nomux").unwrap();
    add.args(["command", "add", "greet", "--", "printf", "hello world"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success();

    let loaded = load_config(&home.path().join("config.toml")).unwrap();
    assert_eq!(loaded.saved_commands[0].command, "printf \"hello world\"");
}

#[test]
fn command_add_quotes_shell_sensitive_arguments_for_later_run() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some("nomux-running\n"));
    let log_path = fake_zellij.path().join("zellij.log");
    let metadata_dir = home.path().join("workspaces");
    let mut metadata = WorkspaceMetadata::new("running".to_string(), None, "simple".to_string());
    metadata.backend_session = "nomux-running".to_string();
    write_metadata(
        &metadata_dir.join(format!("{}.json", metadata.id)),
        &metadata,
    )
    .unwrap();

    let mut add = Command::cargo_bin("nomux").unwrap();
    add.args(["command", "add", "say", "--", "printf", "it's", "foo\\bar"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success();

    let loaded = load_config(&home.path().join("config.toml")).unwrap();
    assert_eq!(
        loaded.saved_commands[0].command,
        "printf \"it's\" \"foo\\\\bar\""
    );

    let mut run = Command::cargo_bin("nomux").unwrap();
    run.args(["command", "run", "say", "--workspace", "running"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("ZELLIJ", "0")
        .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
        .assert()
        .success();

    let log = std::fs::read_to_string(log_path).unwrap();
    assert!(log.contains("action new-pane -- printf it's foo\\bar"));
    assert!(!log.contains("sh -lc"));
}

#[test]
fn command_run_shows_saved_command_and_executes_without_shell_wrapper() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some("nomux-running\n"));
    let log_path = fake_zellij.path().join("zellij.log");
    let metadata_dir = home.path().join("workspaces");
    let mut metadata = WorkspaceMetadata::new("running".to_string(), None, "simple".to_string());
    metadata.backend_session = "nomux-running".to_string();
    write_metadata(
        &metadata_dir.join(format!("{}.json", metadata.id)),
        &metadata,
    )
    .unwrap();
    std::fs::write(
        home.path().join("config.toml"),
        r#"[[saved_commands]]
name = "tests"
command = "cargo test"
"#,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["command", "run", "tests", "--workspace", "running"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("ZELLIJ", "0")
        .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
        .assert()
        .success()
        .stdout(contains("Running saved command tests: cargo test"))
        .stdout(contains("Action applied to running"));

    let log = std::fs::read_to_string(log_path).unwrap();
    assert!(log.contains("action new-pane -- cargo test"));
    assert!(!log.contains("sh -lc"));

    let mut history = Command::cargo_bin("nomux").unwrap();
    history
        .args(["command", "history"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("tests\trunning\tcargo test"));
}

#[test]
fn pane_preset_list_shows_configured_shell_and_command_presets() {
    let home = tempfile::tempdir().unwrap();
    std::fs::write(
        home.path().join("config.toml"),
        r#"[[pane_presets]]
name = "scratch"

[[pane_presets]]
name = "logs"
command = "tail -f app.log"
"#,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["pane", "preset", "list"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("scratch\tshell"))
        .stdout(contains("logs\tcommand\ttail -f app.log"));
}

#[test]
fn pane_preset_run_executes_command_preset_without_shell_wrapper() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some("nomux-running\n"));
    let log_path = fake_zellij.path().join("zellij.log");
    let metadata_dir = home.path().join("workspaces");
    let mut metadata = WorkspaceMetadata::new("running".to_string(), None, "simple".to_string());
    metadata.backend_session = "nomux-running".to_string();
    write_metadata(
        &metadata_dir.join(format!("{}.json", metadata.id)),
        &metadata,
    )
    .unwrap();
    std::fs::write(
        home.path().join("config.toml"),
        r#"[[pane_presets]]
name = "logs"
command = "tail -f app.log"
"#,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["pane", "preset", "run", "logs", "--workspace", "running"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("ZELLIJ", "0")
        .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
        .assert()
        .success()
        .stdout(contains("Running pane preset logs: tail -f app.log"))
        .stdout(contains("Action applied to running"));

    let log = std::fs::read_to_string(log_path).unwrap();
    assert!(log.contains("action new-pane -- tail -f app.log"));
    assert!(!log.contains("sh -lc"));
}

#[test]
fn command_run_preserves_quoted_arguments_without_shell_wrapper() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some("nomux-running\n"));
    let log_path = fake_zellij.path().join("zellij.log");
    let metadata_dir = home.path().join("workspaces");
    let mut metadata = WorkspaceMetadata::new("running".to_string(), None, "simple".to_string());
    metadata.backend_session = "nomux-running".to_string();
    write_metadata(
        &metadata_dir.join(format!("{}.json", metadata.id)),
        &metadata,
    )
    .unwrap();
    std::fs::write(
        home.path().join("config.toml"),
        r#"[[saved_commands]]
name = "say"
command = "printf 'hello world'"
"#,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["command", "run", "say", "--workspace", "running"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("ZELLIJ", "0")
        .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
        .assert()
        .success()
        .stdout(contains("Running saved command say: printf 'hello world'"));

    let log = std::fs::read_to_string(log_path).unwrap();
    assert!(log.contains("action new-pane -- printf hello world"));
    assert!(!log.contains("'hello"));
    assert!(!log.contains("sh -lc"));
}

#[test]
fn command_run_unknown_saved_command_fails_before_backend_action() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some("nomux-running\n"));
    let log_path = fake_zellij.path().join("zellij.log");
    let metadata_dir = home.path().join("workspaces");
    let mut metadata = WorkspaceMetadata::new("running".to_string(), None, "simple".to_string());
    metadata.backend_session = "nomux-running".to_string();
    write_metadata(
        &metadata_dir.join(format!("{}.json", metadata.id)),
        &metadata,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["command", "run", "missing", "--workspace", "running"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("ZELLIJ", "0")
        .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
        .assert()
        .failure()
        .stderr(contains("saved command 'missing' not found"));

    assert!(!log_path.exists());
}

#[test]
fn command_pick_lists_generic_saved_and_custom_commands_without_hanging() {
    let home = tempfile::tempdir().unwrap();
    std::fs::write(
        home.path().join("config.toml"),
        r#"[[saved_commands]]
name = "tests"
command = "cargo test"
"#,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["command", "pick"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("Saved commands"))
        .stdout(contains("tests\tcargo test"))
        .stdout(contains("Custom command"))
        .stdout(is_match("(?i)codex|claude|ai agent").unwrap().not());
}

#[test]
fn command_pick_query_fuzzy_ranks_saved_commands() {
    let home = tempfile::tempdir().unwrap();
    std::fs::write(
        home.path().join("config.toml"),
        r#"[[saved_commands]]
name = "server"
command = "npm run dev"
long_running = true

[[saved_commands]]
name = "test-unit"
command = "cargo test --lib"

[[saved_commands]]
name = "tail-logs"
command = "tail -f logs/dev.log"
"#,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    let output = cmd
        .args(["command", "pick", "--query", "tl"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("Query: tl"))
        .stdout(contains("tail-logs\ttail -f logs/dev.log"))
        .get_output()
        .stdout
        .clone();

    let stdout = String::from_utf8(output).unwrap();
    let tail_index = stdout.find("tail-logs").unwrap();
    let test_index = stdout.find("test-unit").unwrap();
    assert!(tail_index < test_index);
    assert!(!stdout.contains("server\tlong-running\tnpm run dev"));
}

#[test]
fn command_pick_query_no_match_distinguishes_empty_results_from_empty_config() {
    let home = tempfile::tempdir().unwrap();
    std::fs::write(
        home.path().join("config.toml"),
        r#"[[saved_commands]]
name = "tests"
command = "cargo test"
"#,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["command", "pick", "--query", "zzz"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("Query: zzz"))
        .stdout(contains("No saved commands matched query zzz"))
        .stdout(predicates::str::contains("No saved commands found.").not());
}

#[test]
fn command_pick_run_executes_selected_saved_command() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some("nomux-running\n"));
    let log_path = fake_zellij.path().join("zellij.log");
    let metadata_dir = home.path().join("workspaces");
    let mut metadata = WorkspaceMetadata::new("running".to_string(), None, "simple".to_string());
    metadata.backend_session = "nomux-running".to_string();
    write_metadata(
        &metadata_dir.join(format!("{}.json", metadata.id)),
        &metadata,
    )
    .unwrap();
    std::fs::write(
        home.path().join("config.toml"),
        r#"[[saved_commands]]
name = "tests"
command = "cargo test"
"#,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args([
        "command",
        "pick",
        "--run",
        "tests",
        "--workspace",
        "running",
    ])
    .env("NOMUX_HOME", home.path())
    .env("PATH", fake_zellij.path())
    .env("ZELLIJ", "0")
    .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
    .assert()
    .success()
    .stdout(contains("Running saved command tests: cargo test"));

    let log = std::fs::read_to_string(log_path).unwrap();
    assert!(log.contains("action new-pane -- cargo test"));

    let mut history = Command::cargo_bin("nomux").unwrap();
    history
        .args(["command", "history"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("tests\trunning\tcargo test"));
}

#[test]
fn preset_list_shows_shell_and_command_pane_presets() {
    let home = tempfile::tempdir().unwrap();
    std::fs::write(
        home.path().join("config.toml"),
        r#"[[pane_presets]]
name = "scratch"

[[pane_presets]]
name = "logs"
command = "tail -f app.log"
"#,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["preset", "list"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("scratch\tshell"))
        .stdout(contains("logs\tcommand\ttail -f app.log"));
}

#[test]
fn preset_run_opens_shell_or_command_pane() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some("nomux-running\n"));
    let log_path = fake_zellij.path().join("zellij.log");
    let metadata_dir = home.path().join("workspaces");
    let mut metadata = WorkspaceMetadata::new("running".to_string(), None, "simple".to_string());
    metadata.backend_session = "nomux-running".to_string();
    write_metadata(
        &metadata_dir.join(format!("{}.json", metadata.id)),
        &metadata,
    )
    .unwrap();
    std::fs::write(
        home.path().join("config.toml"),
        r#"[[pane_presets]]
name = "scratch"

[[pane_presets]]
name = "logs"
command = "tail -f app.log"
"#,
    )
    .unwrap();

    for args in [
        vec!["preset", "run", "scratch", "--workspace", "running"],
        vec!["preset", "run", "logs", "--workspace", "running"],
    ] {
        let mut cmd = Command::cargo_bin("nomux").unwrap();
        cmd.args(args)
            .env("NOMUX_HOME", home.path())
            .env("PATH", fake_zellij.path())
            .env("ZELLIJ", "0")
            .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
            .assert()
            .success()
            .stdout(contains("Preset applied to running"));
    }

    let log = std::fs::read_to_string(log_path).unwrap();
    assert!(log.contains("action new-pane"));
    assert!(log.contains("action new-pane -- tail -f app.log"));
    assert!(!log.contains("sh -lc"));
}

#[test]
fn cleanup_stale_workspace_cli_removes_metadata() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir(None);
    let metadata_dir = home.path().join("workspaces");
    let metadata = WorkspaceMetadata::new("stale".to_string(), None, "simple".to_string());
    let metadata_path = metadata_dir.join(format!("{}.json", metadata.id));
    write_metadata(&metadata_path, &metadata).unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["cleanup", "stale", "--yes"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .stdout(contains("Removed stale workspace metadata for stale"));

    assert!(!metadata_path.exists());
}

#[test]
fn workspaces_command_shows_full_manager_with_current_workspace_and_actions() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir(Some("nomux-keep\n"));
    let metadata_dir = home.path().join("workspaces");

    let mut current = WorkspaceMetadata::new(
        "keep".to_string(),
        Some("/work/keep".to_string()),
        "simple".to_string(),
    );
    current.backend_session = "nomux-keep".to_string();
    write_metadata(&metadata_dir.join(format!("{}.json", current.id)), &current).unwrap();

    let stale = WorkspaceMetadata::new(
        "old".to_string(),
        Some("/work/old".to_string()),
        "simple".to_string(),
    );
    write_metadata(&metadata_dir.join(format!("{}.json", stale.id)), &stale).unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["workspaces", "--current", "keep"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .stdout(contains("NoMux Session Metadata"))
        .stdout(contains("Compatibility view"))
        .stdout(contains("[Q] Close"))
        .stdout(contains("current: keep"))
        .stdout(contains("* [1] keep"))
        .stdout(contains("running"))
        .stdout(contains("[2] old"))
        .stdout(contains("stale metadata"))
        .stdout(contains("Last known panes"))
        .stdout(contains("[number] Select"))
        .stdout(contains("[Enter/S] Switch"))
        .stdout(contains("[N] New"))
        .stdout(contains("[K or K 2] Kill selected"))
        .stdout(contains("[A] Kill all except current"))
        .stdout(contains("[C] Cleanup stale"))
        .stdout(contains(
            "nomux workspaces kill-others --current keep --yes",
        ))
        .stdout(contains("nomux workspaces cleanup-stale --yes"));
}

#[test]
fn workspaces_manager_groups_running_recent_stale_and_unmanaged_rows() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir(Some(
        "nomux-keep\nnomux-recent [Created 1s ago] (EXITED - attach to resurrect)\nnomux-unmanaged\n",
    ));
    let metadata_dir = home.path().join("workspaces");

    let mut current = WorkspaceMetadata::new(
        "keep".to_string(),
        Some("/work/keep".to_string()),
        "simple".to_string(),
    );
    current.backend_session = "nomux-keep".to_string();
    write_metadata(&metadata_dir.join(format!("{}.json", current.id)), &current).unwrap();

    let mut stale = WorkspaceMetadata::new(
        "stale-one".to_string(),
        Some("/work/stale".to_string()),
        "simple".to_string(),
    );
    stale.backend_session = "nomux-stale-one".to_string();
    write_metadata(&metadata_dir.join(format!("{}.json", stale.id)), &stale).unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["workspaces", "--current", "keep"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .stdout(contains("Running"))
        .stdout(contains("Recent / exited"))
        .stdout(contains("Recovery"))
        .stdout(contains("* [1] keep"))
        .stdout(contains("recent"))
        .stdout(contains("stale-one"))
        .stdout(contains("unmanaged"));
}

#[test]
fn workspaces_interactive_a_confirms_and_kills_other_workspaces() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some("nomux-keep\nnomux-old\n"));
    let log_path = fake_zellij.path().join("zellij.log");
    let metadata_dir = home.path().join("workspaces");

    let mut current = WorkspaceMetadata::new("keep".to_string(), None, "simple".to_string());
    current.backend_session = "nomux-keep".to_string();
    let current_path = metadata_dir.join(format!("{}.json", current.id));
    write_metadata(&current_path, &current).unwrap();

    let mut old = WorkspaceMetadata::new("old".to_string(), None, "simple".to_string());
    old.backend_session = "nomux-old".to_string();
    let old_path = metadata_dir.join(format!("{}.json", old.id));
    write_metadata(&old_path, &old).unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["workspaces", "--interactive", "--current", "keep"])
        .write_stdin("a\ny\nq\n")
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
        .assert()
        .success()
        .stdout(contains("Kill all except current workspace keep? [y/N]"))
        .stdout(contains("Killed 1 workspace"))
        .stdout(contains("old"));

    assert!(current_path.exists());
    assert!(!old_path.exists());
    let log = std::fs::read_to_string(log_path).unwrap();
    assert!(log.contains("kill-session nomux-old"));
    assert!(!log.contains("kill-session nomux-keep"));
}

#[test]
fn workspaces_interactive_a_refreshes_after_killing_other_workspaces() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_mutable_sessions(
        "nomux-backend-only [Created 1s ago] (EXITED - attach to resurrect)\nnomux-keep\nnomux-old\n",
    );
    let metadata_dir = home.path().join("workspaces");

    let mut current = WorkspaceMetadata::new("keep".to_string(), None, "simple".to_string());
    current.backend_session = "nomux-keep".to_string();
    write_metadata(&metadata_dir.join(format!("{}.json", current.id)), &current).unwrap();

    let mut old = WorkspaceMetadata::new("old".to_string(), None, "simple".to_string());
    old.backend_session = "nomux-old".to_string();
    let old_path = metadata_dir.join(format!("{}.json", old.id));
    write_metadata(&old_path, &old).unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    let assert = cmd
        .args(["workspaces", "--interactive", "--current", "keep"])
        .write_stdin("a\ny\nq\n")
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&assert.get_output().stdout);
    assert!(stdout.contains("Killed 1 workspace"), "stdout:\n{stdout}");
    let after_kill = stdout
        .split("Killed 1 workspace")
        .nth(1)
        .expect("manager output after kill");
    assert!(after_kill.contains("NoMux Session Metadata"));
    assert!(after_kill.contains("*> [1] keep  running"));
    assert!(!after_kill.contains("old  running"));
    assert!(!old_path.exists());
}

#[test]
fn workspaces_interactive_cleanup_stale_refreshes_manager() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_mutable_sessions("");
    let metadata_dir = home.path().join("workspaces");

    let stale = WorkspaceMetadata::new("stale-one".to_string(), None, "simple".to_string());
    let stale_path = metadata_dir.join(format!("{}.json", stale.id));
    write_metadata(&stale_path, &stale).unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    let assert = cmd
        .args(["workspaces", "--interactive"])
        .write_stdin("c\ny\nq\n")
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&assert.get_output().stdout);
    assert!(
        stdout.contains("Cleaned up 1 stale workspace"),
        "stdout:\n{stdout}"
    );
    let after_cleanup = stdout
        .split("Cleaned up 1 stale workspace")
        .nth(1)
        .expect("manager output after cleanup");
    assert!(
        after_cleanup.contains("NoMux Session Metadata")
            && after_cleanup.contains("No NoMux session metadata found."),
        "stdout after cleanup:\n{after_cleanup}"
    );
    assert!(!stale_path.exists());
}

#[test]
fn workspaces_interactive_k_kills_selected_workspace_after_confirmation() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_mutable_sessions("nomux-old\n");
    let metadata_dir = home.path().join("workspaces");

    let mut old = WorkspaceMetadata::new("old".to_string(), None, "simple".to_string());
    old.backend_session = "nomux-old".to_string();
    let old_path = metadata_dir.join(format!("{}.json", old.id));
    write_metadata(&old_path, &old).unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    let assert = cmd
        .args(["workspaces", "--interactive"])
        .write_stdin("1\nk\ny\nq\n")
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&assert.get_output().stdout);
    assert!(stdout.contains("Selected old."), "stdout:\n{stdout}");
    assert!(
        stdout.contains("Kill workspace old? [y/N]"),
        "stdout:\n{stdout}"
    );
    assert!(stdout.contains("Killed workspace old"), "stdout:\n{stdout}");
    let after_kill = stdout
        .split("Killed workspace old")
        .nth(1)
        .expect("manager output after selected kill");
    assert!(
        after_kill.contains("NoMux Session Metadata")
            && after_kill.contains("No NoMux session metadata found."),
        "stdout after kill:\n{after_kill}"
    );
    assert!(!old_path.exists());
}

#[test]
fn workspaces_interactive_keeps_selection_visible_after_killing_last_selected_row() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_mutable_sessions("nomux-keep\nnomux-old\n");
    let metadata_dir = home.path().join("workspaces");

    let mut keep = WorkspaceMetadata::new("keep".to_string(), None, "simple".to_string());
    keep.backend_session = "nomux-keep".to_string();
    write_metadata(&metadata_dir.join(format!("{}.json", keep.id)), &keep).unwrap();

    let mut old = WorkspaceMetadata::new("old".to_string(), None, "simple".to_string());
    old.backend_session = "nomux-old".to_string();
    let old_path = metadata_dir.join(format!("{}.json", old.id));
    write_metadata(&old_path, &old).unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    let assert = cmd
        .args(["workspaces", "--interactive"])
        .write_stdin("2\nk\ny\nq\n")
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&assert.get_output().stdout);
    assert!(stdout.contains("Selected old."), "stdout:\n{stdout}");
    assert!(stdout.contains("Killed workspace old"), "stdout:\n{stdout}");
    let after_kill = stdout
        .split("Killed workspace old")
        .nth(1)
        .expect("manager output after selected kill");
    assert!(
        after_kill.contains("> [1] keep  running"),
        "stdout after kill should visibly select remaining row:\n{after_kill}"
    );
    assert!(!old_path.exists());
}

#[test]
fn workspaces_kill_others_keeps_current_and_removes_other_running_metadata() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some("nomux-keep\nnomux-old\n"));
    let log_path = fake_zellij.path().join("zellij.log");
    let metadata_dir = home.path().join("workspaces");

    let mut current = WorkspaceMetadata::new("keep".to_string(), None, "simple".to_string());
    current.backend_session = "nomux-keep".to_string();
    let current_path = metadata_dir.join(format!("{}.json", current.id));
    write_metadata(&current_path, &current).unwrap();

    let mut old = WorkspaceMetadata::new("old".to_string(), None, "simple".to_string());
    old.backend_session = "nomux-old".to_string();
    let old_path = metadata_dir.join(format!("{}.json", old.id));
    write_metadata(&old_path, &old).unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["workspaces", "kill-others", "--current", "keep", "--yes"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
        .assert()
        .success()
        .stdout(contains("Killed 1 workspace"))
        .stdout(contains("old"));

    assert!(current_path.exists());
    assert!(!old_path.exists());
    let log = std::fs::read_to_string(log_path).unwrap();
    assert!(log.contains("kill-session nomux-old"));
    assert!(!log.contains("kill-session nomux-keep"));
}

#[test]
fn workspaces_kill_others_skips_backend_only_rows_and_kills_metadata_backed_workspaces() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some(
        "nomux-backend-only [Created 1s ago] (EXITED - attach to resurrect)\nnomux-keep\nnomux-old\n",
    ));
    let log_path = fake_zellij.path().join("zellij.log");
    let metadata_dir = home.path().join("workspaces");

    let mut current = WorkspaceMetadata::new("keep".to_string(), None, "simple".to_string());
    current.backend_session = "nomux-keep".to_string();
    let current_path = metadata_dir.join(format!("{}.json", current.id));
    write_metadata(&current_path, &current).unwrap();

    let mut old = WorkspaceMetadata::new("old".to_string(), None, "simple".to_string());
    old.backend_session = "nomux-old".to_string();
    let old_path = metadata_dir.join(format!("{}.json", old.id));
    write_metadata(&old_path, &old).unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["workspaces", "kill-others", "--current", "keep", "--yes"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
        .assert()
        .success()
        .stdout(contains("Killed 1 workspace"))
        .stdout(contains("old"))
        .stdout(contains("Skipped 1 backend-only session"));

    assert!(current_path.exists());
    assert!(!old_path.exists());
    let log = std::fs::read_to_string(log_path).unwrap();
    assert!(log.contains("kill-session nomux-old"));
    assert!(!log.contains("kill-session nomux-keep"));
    assert!(!log.contains("kill-session nomux-backend-only"));
}

#[test]
fn workspaces_cleanup_stale_removes_all_stale_metadata() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir(Some("nomux-running\n"));
    let metadata_dir = home.path().join("workspaces");

    let mut running = WorkspaceMetadata::new("running".to_string(), None, "simple".to_string());
    running.backend_session = "nomux-running".to_string();
    let running_path = metadata_dir.join(format!("{}.json", running.id));
    write_metadata(&running_path, &running).unwrap();

    let stale = WorkspaceMetadata::new("stale".to_string(), None, "simple".to_string());
    let stale_path = metadata_dir.join(format!("{}.json", stale.id));
    write_metadata(&stale_path, &stale).unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["workspaces", "cleanup-stale", "--yes"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .stdout(contains("Cleaned up 1 stale workspace"))
        .stdout(contains("stale"));

    assert!(running_path.exists());
    assert!(!stale_path.exists());
}

#[test]
fn workspaces_switch_exited_workspace_uses_zellij_switch_inside_zellij() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some(
        "nomux-old [Created 0s ago] (EXITED - attach to resurrect)\n",
    ));
    let log_path = fake_zellij.path().join("zellij.log");
    let metadata_dir = home.path().join("workspaces");

    let mut old = WorkspaceMetadata::new("old".to_string(), None, "simple".to_string());
    old.backend_session = "nomux-old".to_string();
    write_metadata(&metadata_dir.join(format!("{}.json", old.id)), &old).unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["workspaces", "switch", "old"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("ZELLIJ", "0")
        .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
        .assert()
        .success()
        .stdout(contains("Switched to session old"));

    let log = std::fs::read_to_string(log_path).unwrap();
    assert!(log.contains("action switch-session nomux-old"));
    assert!(!log.contains("attach nomux-old"));
}

#[test]
fn tabs_command_lists_current_tabs_with_actions() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_tabs_json(
        r#"[{"position":0,"name":"shell","active":false},{"position":1,"name":"server","active":true}]"#,
    );

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.arg("tabs")
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .stdout(contains("NoMux Tabs"))
        .stdout(contains("> [2] server"))
        .stdout(contains("[N] New tab"))
        .stdout(contains("[K] Close current help"));
}

#[test]
fn tabs_switch_dispatches_go_to_tab() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_tabs_json(
        r#"[{"position":0,"name":"shell","active":true},{"position":1,"name":"server","active":false}]"#,
    );
    let log_path = fake_zellij.path().join("zellij.log");

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["tabs", "switch", "2"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
        .assert()
        .success()
        .stdout(contains("Switched to tab 2"));

    let log = std::fs::read_to_string(log_path).unwrap();
    assert!(log.contains("action go-to-tab 2"));
}

#[test]
fn tabs_switch_rejects_unknown_tab_number_before_dispatch() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_tabs_json(
        r#"[{"position":0,"name":"shell","active":true},{"position":1,"name":"server","active":false}]"#,
    );
    let log_path = fake_zellij.path().join("zellij.log");

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["tabs", "switch", "9"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
        .assert()
        .failure()
        .stderr(contains("No tab 9"));

    let log = std::fs::read_to_string(log_path).unwrap();
    assert!(!log.contains("go-to-tab 9"));
}

#[test]
fn tabs_interactive_number_then_enter_switches_and_exits() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_tabs_json(
        r#"[{"position":0,"name":"shell","active":true},{"position":1,"name":"server","active":false}]"#,
    );
    let log_path = fake_zellij.path().join("zellij.log");

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["tabs", "--interactive"])
        .write_stdin("2\n\n")
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
        .assert()
        .success()
        .stdout(contains("Selected tab 2."))
        .stdout(contains("Switched to tab 2"));

    let log = std::fs::read_to_string(log_path).unwrap();
    assert!(log.contains("action go-to-tab 2"));
}

#[test]
fn tabs_interactive_k_closes_selected_tab_by_id_after_confirmation() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_tabs_json(
        r#"[{"position":0,"name":"shell","active":true,"id":10},{"position":1,"name":"server","active":false,"id":11}]"#,
    );
    let log_path = fake_zellij.path().join("zellij.log");

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["tabs", "--interactive"])
        .write_stdin("2\nk\nyes\n")
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
        .assert()
        .success()
        .stdout(contains("Selected tab 2."))
        .stdout(contains("Closed tab 2"));

    let log = std::fs::read_to_string(log_path).unwrap();
    assert!(log.contains("action close-tab-by-id 11"));
}

#[test]
fn tabs_interactive_k_without_stable_id_refuses_to_guess() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_tabs_json(
        r#"[{"position":0,"name":"shell","active":true},{"position":1,"name":"server","active":false}]"#,
    );
    let log_path = fake_zellij.path().join("zellij.log");

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["tabs", "--interactive"])
        .write_stdin("2\nk\nq\n")
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
        .assert()
        .success()
        .stdout(contains("Selected tab 2."))
        .stderr(contains("Cannot close selected tab safely"));

    let log = std::fs::read_to_string(log_path).unwrap();
    assert!(!log.contains("close-tab-by-id"));
    assert!(!log.contains("close-tab"));
}

#[test]
fn tabs_command_reports_list_tabs_failure() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_tabs_error("not inside a zellij session");

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.arg("tabs")
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .failure()
        .stderr(contains("zellij action list-tabs --json exited"));
}

#[test]
fn contextual_help_exposes_tabs_manager() {
    let home = tempfile::tempdir().unwrap();
    let mut cmd = Command::cargo_bin("nomux").unwrap();

    cmd.args(["help", "tabs"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("nomux tabs --interactive"))
        .stdout(contains("Tab N/M"));
}

fn fake_zellij_dir(list_sessions_output: Option<&str>) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let binary = dir.path().join("zellij");
    let output = list_sessions_output.unwrap_or("");
    std::fs::write(
        &binary,
        format!(
            "#!/bin/sh\nif [ \"$1\" = \"--config\" ]; then\n  shift 2\nfi\nif [ \"$1\" = \"list-sessions\" ]; then\n  printf '%s' '{}'\n  exit 0\nfi\nexit 0\n",
            output
        ),
    )
    .unwrap();
    make_executable(&binary);
    dir
}

fn fake_zellij_dir_with_log(list_sessions_output: Option<&str>) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let binary = dir.path().join("zellij");
    let output = list_sessions_output.unwrap_or("");
    std::fs::write(
        &binary,
        format!(
            "#!/bin/sh\nif [ -n \"$NOMUX_FAKE_ZELLIJ_LOG\" ]; then\n  printf '%s\\n' \"$*\" >> \"$NOMUX_FAKE_ZELLIJ_LOG\"\nfi\nif [ \"$1\" = \"--config\" ]; then\n  shift 2\nfi\nif [ \"$1\" = \"list-sessions\" ]; then\n  printf '%s' '{}'\n  exit 0\nfi\nif [ \"$1\" = \"action\" ] && [ \"$2\" = \"--help\" ]; then\n  printf '%s' \"$NOMUX_FAKE_ZELLIJ_ACTION_HELP\"\n  exit 0\nfi\nexit 0\n",
            output
        ),
    )
    .unwrap();
    make_executable(&binary);
    dir
}

fn fake_zellij_dir_with_version(version: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let binary = dir.path().join("zellij");
    std::fs::write(
        &binary,
        format!(
            "#!/bin/sh\nif [ \"$1\" = \"--version\" ]; then\n  printf '%s\\n' '{}'\n  exit 0\nfi\nif [ \"$1\" = \"list-sessions\" ]; then\n  exit 0\nfi\nexit 0\n",
            version
        ),
    )
    .unwrap();
    make_executable(&binary);
    dir
}

fn fake_zellij_dir_with_mutable_sessions(list_sessions_output: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let binary = dir.path().join("zellij");
    let state = dir.path().join("sessions.txt");
    let log = dir.path().join("zellij.log");
    std::fs::write(&state, list_sessions_output).unwrap();
    std::fs::write(
        &binary,
        format!(
            r#"#!/bin/sh
log={log}
state={state}
printf '%s\n' "$*" >> "$log"
if [ "$1" = "--config" ]; then
  shift 2
fi
if [ "$1" = "list-sessions" ]; then
  /bin/cat "$state"
  exit 0
fi
if [ "$1" = "kill-session" ]; then
  target="$2"
  tmp="${{state}}.tmp"
  /usr/bin/awk -v target="$target" '$1 != target {{ print }}' "$state" > "$tmp"
  /bin/mv "$tmp" "$state"
  exit 0
fi
if [ "$1" = "action" ] && [ "$2" = "--help" ]; then
  printf '%s' "$NOMUX_FAKE_ZELLIJ_ACTION_HELP"
  exit 0
fi
exit 0
"#,
            log = log.display(),
            state = state.display()
        ),
    )
    .unwrap();
    make_executable(&binary);
    dir
}

fn fake_zellij_dir_with_tabs_json(tabs_json: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let binary = dir.path().join("zellij");
    let log = dir.path().join("zellij.log");
    let tabs = dir.path().join("tabs.json");
    std::fs::write(&tabs, tabs_json).unwrap();
    std::fs::write(
        &binary,
        format!(
            r#"#!/bin/sh
if [ -n "$NOMUX_FAKE_ZELLIJ_LOG" ]; then
  printf '%s\n' "$*" >> "$NOMUX_FAKE_ZELLIJ_LOG"
fi
if [ "$1" = "--config" ]; then
  shift 2
fi
if [ "$1" = "action" ] && [ "$2" = "list-tabs" ]; then
  /bin/cat '{tabs_path}'
  exit 0
fi
if [ "$1" = "action" ] && [ "$2" = "go-to-tab" ]; then
  exit 0
fi
if [ "$1" = "action" ] && [ "$2" = "new-tab" ]; then
  exit 0
fi
if [ "$1" = "action" ] && [ "$2" = "close-tab" ]; then
  exit 0
fi
if [ "$1" = "action" ] && [ "$2" = "close-tab-by-id" ]; then
  exit 0
fi
exit 0
"#,
            tabs_path = tabs.display()
        ),
    )
    .unwrap();
    std::fs::write(&log, "").unwrap();
    make_executable(&binary);
    dir
}

fn fake_zellij_dir_with_tabs_error(message: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let binary = dir.path().join("zellij");
    std::fs::write(
        &binary,
        format!(
            r#"#!/bin/sh
if [ "$1" = "--config" ]; then
  shift 2
fi
if [ "$1" = "action" ] && [ "$2" = "list-tabs" ]; then
  echo "{message}" >&2
  exit 1
fi
exit 0
"#
        ),
    )
    .unwrap();
    make_executable(&binary);
    dir
}

fn fake_zellij_dir_with_list_error(message: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let binary = dir.path().join("zellij");
    std::fs::write(
        &binary,
        format!(
            r#"#!/bin/sh
if [ "$1" = "--config" ]; then
  shift 2
fi
if [ "$1" = "list-sessions" ]; then
  echo "{message}" >&2
  exit 1
fi
exit 0
"#
        ),
    )
    .unwrap();
    make_executable(&binary);
    dir
}

fn make_executable(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = std::fs::metadata(path).unwrap().permissions();
        permissions.set_mode(0o755);
        std::fs::set_permissions(path, permissions).unwrap();
    }
}

fn only_workspace_metadata(home: &Path) -> WorkspaceMetadata {
    let metadata_paths: Vec<PathBuf> = std::fs::read_dir(home.join("workspaces"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(metadata_paths.len(), 1);
    read_metadata(&metadata_paths[0]).unwrap()
}
