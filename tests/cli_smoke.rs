use assert_cmd::Command;
use nomux::metadata::{read_metadata, write_metadata, WorkspaceMetadata};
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
        .stdout(contains("F10 to detach"))
        .stdout(is_match("Ctrl-o").unwrap().not());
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
fn help_exposes_cleanup_command() {
    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.arg("--help")
        .assert()
        .success()
        .stdout(contains("cleanup"));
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
        .stdout(contains("New shell"))
        .stdout(contains("Split right"))
        .stdout(contains("Close pane"));
}

#[test]
fn action_bar_renders_discoverable_actions() {
    let home = tempfile::tempdir().unwrap();
    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["action", "bar", "--width", "80"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("NoMux"))
        .stdout(contains("F3 R"))
        .stdout(contains("F10 Detach"))
        .stdout(contains("nomux action help"));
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
