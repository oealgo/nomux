use assert_cmd::Command;
use predicates::str::contains;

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
