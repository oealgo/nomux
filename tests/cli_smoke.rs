use assert_cmd::Command;
use predicates::str::contains;

#[test]
fn doctor_prints_actionable_sections() {
    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.arg("doctor")
        .assert()
        .success()
        .stdout(contains("Zellij:"))
        .stdout(contains("Config:"))
        .stdout(contains("Metadata:"))
        .stdout(contains("Terminal:"));
}
