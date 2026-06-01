use assert_cmd::Command;
use predicates::str::contains;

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
