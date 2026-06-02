use assert_cmd::Command;
use nomux::{
    config::load_config,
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
        .stdout(contains("Mouse:"))
        .stdout(contains("configured mouse mode: auto"))
        .stdout(contains("live capture: unknown"))
        .stdout(contains("mouse = \"disabled\""))
        .stdout(contains("Metadata:"))
        .stdout(contains("Terminal:"));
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
        .stdout(contains("No NoMux workspaces found."))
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
        .stdout(contains("Exited workspaces are not running; attach to resurrect them or kill them to remove the backend session."));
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
fn default_lobby_shows_attach_commands_for_multiple_running_workspaces() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some("nomux-app\nnomux-monitor\n"));
    let metadata_dir = home.path().join("workspaces");

    let mut app = WorkspaceMetadata::new("app one".to_string(), None, "simple".to_string());
    app.backend_session = "nomux-app".to_string();
    write_metadata(&metadata_dir.join(format!("{}.json", app.id)), &app).unwrap();

    let mut monitor = WorkspaceMetadata::new("monitor".to_string(), None, "monitor".to_string());
    monitor.backend_session = "nomux-monitor".to_string();
    write_metadata(&metadata_dir.join(format!("{}.json", monitor.id)), &monitor).unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .stdout(contains("NoMux workspaces"))
        .stdout(contains("app one"))
        .stdout(contains("Attach: nomux attach 'app one'"))
        .stdout(contains("monitor"))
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
fn default_lobby_orders_attachable_rows_before_recovery_rows() {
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
    let assert = cmd
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .stdout(contains("Inspect backend: zellij attach nomux-unmanaged"));
    let stdout = String::from_utf8(assert.get_output().stdout.clone()).unwrap();

    let running_index = stdout.find("z-running  running").unwrap();
    let exited_index = stdout.find("a-exited  exited").unwrap();
    let stale_index = stdout.find("b-stale  stale").unwrap();
    let unmanaged_index = stdout.find("nomux-unmanaged  unmanaged").unwrap();

    assert!(running_index < exited_index);
    assert!(exited_index < stale_index);
    assert!(stale_index < unmanaged_index);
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
    assert!(!layout.contains("pane size=8 borderless=true command=\"sh\""));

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
        .stdout(contains("F10 to leave the workspace running"))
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
        .stdout(contains("NoMux keeps terminal workspaces running"))
        .stdout(contains("Start:"))
        .stdout(contains("nomux new dev"))
        .stdout(contains("Later:"))
        .stdout(contains("nomux attach dev"))
        .stdout(contains("Inside a workspace:"))
        .stdout(contains("F1 Help"))
        .stdout(contains("F9 Layouts"))
        .stdout(contains("F10 Leave"));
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
fn palette_run_detach_points_to_f10_instead_of_unsupported_action_api() {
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
        .assert()
        .failure()
        .stderr(contains("press F10 in a NoMux-created session to detach"));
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
        .stdout(contains("config"));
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
        .stdout(contains("nomux command run tests --workspace"));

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
        .stdout(contains("nomux palette --run logs --workspace"));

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
        .stdout(contains("F10 Leave"))
        .stdout(contains("Return later with: nomux"))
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
        .stdout(contains("F10 Leave Running"))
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
fn action_bar_renders_discoverable_actions() {
    let home = tempfile::tempdir().unwrap();
    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["action", "bar", "--width", "180"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("NoMux"))
        .stdout(contains("F3 Split Right"))
        .stdout(contains("F4 Split Down"))
        .stdout(contains("F5 Rename"))
        .stdout(contains("F7 Focus Next"))
        .stdout(contains("F8 Zoom"))
        .stdout(contains("F6 Close Pane..."))
        .stdout(contains("F10 Leave"))
        .stdout(contains("• Resize •").not())
        .stdout(contains("nomux action help"));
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

    for label in [
        "F1 Help",
        "F2 New Pane",
        "F3 Split Right",
        "F4 Split Down",
        "F6 Close Pane...",
        "F7 Focus Next",
        "F8 Zoom",
        "F9 Layouts",
        "F10 Leave",
        "F12 Mouse",
    ] {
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

    assert!(screenshot.contains("F2 New Pane"));
    assert!(screenshot.contains("F6 Close Pane..."));
    assert!(screenshot.contains("F10 Leave"));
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
    assert!(log.contains("--retain-existing-terminal-panes"));
    assert!(log.contains("--apply-only-to-active-tab"));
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
        .stdout(contains("NoMux"))
        .stdout(contains("F10"))
        .stdout(contains("|"));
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
        .stdout(contains(" | "))
        .stdout(is_match("•").unwrap().not());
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
        .stdout(contains("F2 New Pane"))
        .stdout(contains("F3 Split Right"))
        .stdout(contains("F4 Split Down"))
        .stdout(contains("F10 Leave"))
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
    .stdout(contains("mouse on"))
    .stdout(contains("F1 Help"))
    .stdout(contains("F10 Leave"));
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
        "nomux action bar --width 80 --workspace-name mouse-off --pane-count 2 --mouse off"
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
        .stdout(contains("Started workspace monitor"))
        .stdout(contains("nomux attach monitor"));

    let metadata = only_workspace_metadata(home.path());
    assert_eq!(metadata.display_name, "monitor");
    let expected_layout = home.path().join("layouts").join("monitor.kdl");
    assert_eq!(metadata.layout, expected_layout.display().to_string());

    let layout = std::fs::read_to_string(expected_layout).unwrap();
    assert!(layout.contains("pane name=\"monitor\""));
    assert!(layout.contains("nomux action bar"));
    assert!(layout.contains("tail -f /dev/null"));

    let zellij_config = std::fs::read_to_string(home.path().join("zellij").join("config.kdl"))
        .expect("zellij config should be materialized");
    assert!(zellij_config.contains("bind \"F10\" { Detach; }"));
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
        .stdout(contains("Created workspace dev space"))
        .stdout(contains("Reconnect with: nomux attach 'dev space'"));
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
        "nomux action bar --width 80 --workspace-name dev-layout --pane-count 4 --mouse on"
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
        "nomux action bar --width 80 --workspace-name 'dev \\\"space'\\\\''s\\\"' --pane-count 2 --mouse on"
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

fn fake_zellij_dir(list_sessions_output: Option<&str>) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let binary = dir.path().join("zellij");
    let output = list_sessions_output.unwrap_or("");
    std::fs::write(
        &binary,
        format!(
            "#!/bin/sh\nif [ \"$1\" = \"list-sessions\" ]; then\n  printf '%s' '{}'\n  exit 0\nfi\nexit 0\n",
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
