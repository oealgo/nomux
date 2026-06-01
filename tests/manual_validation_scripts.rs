use assert_cmd::Command;
use predicates::str::contains;
use std::fs;

#[test]
fn pty_program_smoke_self_test_documents_required_program_classes() {
    let mut cmd = Command::new("python3");
    cmd.args(["scripts/manual/pty_program_smoke.py", "--self-test"])
        .assert()
        .success()
        .stdout(contains("pty_program_smoke self-test ok"))
        .stdout(contains("less"))
        .stdout(contains("htop"))
        .stdout(contains("REPL"));
}

#[test]
fn pty_program_smoke_dry_run_lists_skipped_unavailable_programs() {
    let mut cmd = Command::new("python3");
    cmd.args([
        "scripts/manual/pty_program_smoke.py",
        "--dry-run",
        "--program",
        "definitely-not-installed-command",
    ])
    .assert()
    .success()
    .stdout(contains("skip definitely-not-installed-command: not found"));
}

#[test]
fn nested_mux_smoke_self_test_documents_mux_classes() {
    let mut cmd = Command::new("python3");
    cmd.args(["scripts/manual/nested_mux_smoke.py", "--self-test"])
        .assert()
        .success()
        .stdout(contains("nested_mux_smoke self-test ok"))
        .stdout(contains("tmux"))
        .stdout(contains("zellij-env"));
}

#[test]
fn nested_mux_smoke_dry_run_lists_skipped_unavailable_muxes() {
    let mut cmd = Command::new("python3");
    cmd.args([
        "scripts/manual/nested_mux_smoke.py",
        "--dry-run",
        "--mux",
        "definitely-not-installed-mux",
    ])
    .assert()
    .success()
    .stdout(contains("skip definitely-not-installed-mux: not found"));
}

#[test]
fn pty_small_terminal_smoke_self_test_documents_dimensions() {
    let mut cmd = Command::new("python3");
    cmd.args(["scripts/manual/pty_small_terminal_smoke.py", "--self-test"])
        .assert()
        .success()
        .stdout(contains("pty_small_terminal_smoke self-test ok"))
        .stdout(contains("40x12"));
}

#[test]
fn pty_small_terminal_smoke_dry_run_prints_requested_dimensions() {
    let mut cmd = Command::new("python3");
    cmd.args([
        "scripts/manual/pty_small_terminal_smoke.py",
        "--dry-run",
        "--cols",
        "36",
        "--rows",
        "10",
    ])
    .assert()
    .success()
    .stdout(contains("small terminal dimensions=36x10"));
}

#[test]
fn ssh_smoke_self_test_documents_bounded_scope() {
    let mut cmd = Command::new("python3");
    cmd.args(["scripts/manual/ssh_smoke.py", "--self-test"])
        .assert()
        .success()
        .stdout(contains("ssh_smoke self-test ok"))
        .stdout(contains("bounded SSH environment smoke"))
        .stdout(contains("does not replace human-attached SSH validation"));
}

#[test]
fn ssh_smoke_dry_run_prints_remote_plan_without_connecting() {
    let mut cmd = Command::new("python3");
    cmd.args([
        "scripts/manual/ssh_smoke.py",
        "--dry-run",
        "--host",
        "example.invalid",
        "--remote-dir",
        "/srv/nomux",
        "--workspace",
        "ssh-doc-smoke",
    ])
    .assert()
    .success()
    .stdout(contains("host=example.invalid"))
    .stdout(contains("remote_dir=/srv/nomux"))
    .stdout(contains("workspace=ssh-doc-smoke"))
    .stdout(contains(
        "checks: doctor ssh warning, detached create, second-connection sessions, cleanup",
    ));
}

#[test]
fn validation_report_label_generates_required_row_scope() {
    let mut cmd = Command::new("scripts/manual/validation_report.sh");
    cmd.args([
        "--label",
        "SSH to Linux host",
        "--nomux-bin",
        "target/debug/nomux",
    ])
    .assert()
    .success()
    .stdout(contains("SSH to Linux host"))
    .stdout(contains(
        "This row must record its own SSH/nested reconnect result",
    ))
    .stdout(contains("gate blocks evidence sections that still contain unchecked"))
    .stdout(contains(
        "| SSH to Linux host | TODO | TODO | TODO | TODO | TODO | TODO |",
    ))
    .stdout(contains("| Matrix cell | Result | Evidence summary |"))
    .stdout(contains(
        "| Core create/reconnect | TODO | TODO created, detached, listed, reattached, and cleaned up workspace |",
    ))
    .stdout(contains(
        "| Copy/scrollback | TODO | TODO terminal copy and scrollback fallback were usable |",
    ))
    .stdout(contains("| Key | Physical bytes | Observed behavior |"))
    .stdout(contains("| F2 | TODO | TODO opens a new shell pane |"))
    .stdout(contains(
        "| F10 | TODO | TODO detaches without killing the workspace |",
    ));
}

#[test]
fn validation_report_append_log_writes_requested_file() {
    let temp_dir = tempfile::tempdir().unwrap();
    let log_path = temp_dir.path().join("validation-log.md");

    let mut cmd = Command::new("scripts/manual/validation_report.sh");
    cmd.args([
        "--label",
        "Linux local terminal",
        "--nomux-bin",
        "target/debug/nomux",
        "--append-log",
    ])
    .env("NOMUX_VALIDATION_LOG", &log_path)
    .assert()
    .success()
    .stderr(contains("Appended validation report"))
    .stdout("");

    let text = fs::read_to_string(log_path).unwrap();
    assert!(text.contains("Linux local terminal"));
    assert!(text.contains("| Linux local terminal | TODO | TODO | N/A | TODO | TODO | TODO |"));
}

#[test]
fn preflight_validation_self_test_documents_required_checks() {
    let mut cmd = Command::new("scripts/manual/preflight_validation.sh");
    cmd.arg("--self-test")
        .assert()
        .success()
        .stdout(contains("preflight_validation self-test ok"));
}

#[test]
fn preflight_validation_dry_run_lists_local_and_optional_ssh_checks() {
    let mut cmd = Command::new("scripts/manual/preflight_validation.sh");
    cmd.args([
        "--dry-run",
        "--ssh-host",
        "example.invalid",
        "--ssh-remote-dir",
        "/srv/nomux repo",
    ])
    .assert()
    .success()
    .stdout(contains("scripts/manual/phase0_validation.sh"))
    .stdout(contains("scripts/manual/pty_fkey_smoke.py"))
    .stdout(contains("scripts/manual/pty_program_smoke.py"))
    .stdout(contains("scripts/manual/nested_mux_smoke.py"))
    .stdout(contains("scripts/manual/pty_small_terminal_smoke.py"))
    .stdout(contains("scripts/manual/validation_report.sh --self-test"))
    .stdout(contains("scripts/manual/release_gate.sh --self-test"))
    .stdout(contains(
        "scripts/manual/ssh_smoke.py --host example.invalid --remote-dir /srv/nomux\\ repo",
    ))
    .stdout(contains("human-attached validation"));
}
