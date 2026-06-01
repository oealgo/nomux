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
