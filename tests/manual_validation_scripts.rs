use assert_cmd::Command;
use predicates::str::contains;
use std::fs;

#[test]
fn release_workflow_uses_current_macos_intel_runner_label() {
    let workflow = fs::read_to_string(".github/workflows/release.yml").unwrap();

    assert!(workflow.contains("target: x86_64-apple-darwin"));
    assert!(workflow.contains("os: macos-15-intel"));
    assert!(!workflow.contains("os: macos-13"));
}

#[test]
fn release_workflow_uses_node24_action_majors() {
    let workflow = fs::read_to_string(".github/workflows/release.yml").unwrap();

    assert!(workflow.contains("actions/checkout@v5"));
    assert!(workflow.contains("actions/upload-artifact@v7"));
    assert!(workflow.contains("actions/download-artifact@v8"));
    assert!(workflow.contains("softprops/action-gh-release@v3"));
    assert!(!workflow.contains("actions/checkout@v4"));
    assert!(!workflow.contains("actions/upload-artifact@v4"));
    assert!(!workflow.contains("actions/download-artifact@v4"));
    assert!(!workflow.contains("softprops/action-gh-release@v2"));
}

#[test]
fn release_workflow_runs_tests_before_packaging() {
    let workflow = fs::read_to_string(".github/workflows/release.yml").unwrap();

    assert!(workflow.contains("name: Test"));
    assert!(workflow.contains("run: cargo test --locked"));
    assert!(workflow.contains("needs: test"));
}

#[test]
fn install_script_dry_run_documents_one_command_install_path() {
    let mut cmd = Command::new("sh");
    cmd.args(["install.sh", "--dry-run"])
        .assert()
        .success()
        .stdout(contains("Installing NoMux release binary for"))
        .stdout(contains(
            "https://github.com/oldrichsmejkal/nomux/releases/latest/download/nomux-",
        ))
        .stdout(contains("+ mkdir -p"))
        .stdout(contains("+ install -m 755"))
        .stdout(contains("nomux doctor"))
        .stdout(contains("nomux"));
}

#[test]
fn install_script_source_mode_is_explicit_fallback() {
    let mut cmd = Command::new("sh");
    cmd.args(["install.sh", "--dry-run", "--from-source"])
        .assert()
        .success()
        .stdout(contains("Building and installing NoMux from source."))
        .stdout(contains(
            "+ cargo install --git https://github.com/oldrichsmejkal/nomux.git --locked --force nomux",
        ));
}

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
    ))
    .stdout(contains("Visible controls are readable without unexplained abbreviations"))
    .stdout(contains("Alt+Arrow focus moves between panes"))
    .stdout(contains("F1 help opens without losing the workspace"))
    .stdout(contains("F9 layout menu is readable"))
    .stdout(contains("Mouse click-to-focus behavior is recorded"))
    .stdout(contains("Mouse border-drag resize behavior is recorded"))
    .stdout(contains("Mouse wheel behavior is recorded"))
    .stdout(contains("Mouse focus: works / does not work / not tested"))
    .stdout(contains("Mouse border resize: works / does not work / not tested"))
    .stdout(contains("Mouse wheel: terminal scrollback / pane app / inconsistent / not tested"))
    .stdout(contains("F12 mouse toggle behavior is recorded"))
    .stdout(contains("F12 toggle: works / intercepted / not tested"))
    .stdout(contains("Shift-selection copy works when mouse is enabled"))
    .stdout(contains("Shift-copy: works / terminal-specific exception / not tested"))
    .stdout(contains(
        "`mouse = \"disabled\"` leaves terminal selection usable",
    ))
    .stdout(contains(
        "Durable fallback: mouse = \"disabled\" confirmed / not tested",
    ))
    .stdout(contains("nomux action bar --workspace-name dev --pane-count 3 --mouse on --width 120"))
    .stdout(contains("nomux action bar --mouse maybe"))
    .stdout(contains("NO_COLOR=1 nomux action bar --width 80"))
    .stdout(contains("nomux action bar --width 40 --ascii"))
    .stdout(contains(
        "`nomux help actions` gives a CLI fallback for each visible key",
    ))
    .stdout(contains("`nomux command history` gives a recovery clue"))
    .stdout(contains("reconnect with `nomux` is understandable"));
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
fn interactive_validation_self_test_documents_human_scope() {
    let mut cmd = Command::new("scripts/manual/interactive_validation.sh");
    cmd.arg("--self-test")
        .assert()
        .success()
        .stdout(contains("interactive_validation self-test ok"))
        .stdout(contains("human-attached terminal validation"))
        .stdout(contains("does not mark matrix rows as pass"));
}

#[test]
fn interactive_validation_dry_run_guides_required_row() {
    let mut cmd = Command::new("scripts/manual/interactive_validation.sh");
    cmd.args([
        "--dry-run",
        "--label",
        "Linux local terminal",
        "--nomux-bin",
        "target/debug/nomux",
    ])
    .assert()
    .success()
    .stdout(contains("Interactive NoMux validation"))
    .stdout(contains("label=Linux local terminal"))
    .stdout(contains("scripts/manual/validation_report.sh --label 'Linux local terminal' --nomux-bin target/debug/nomux --append-log"))
    .stdout(contains("scripts/manual/ssh_validation.md"))
    .stdout(contains("scripts/manual/apply_validation_result.py --label 'Linux local terminal' --anchor <anchor>"))
    .stdout(contains("scripts/manual/release_gate.sh"));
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
    .stdout(contains(
        "scripts/manual/interactive_validation.sh --self-test",
    ))
    .stdout(contains(
        "scripts/manual/apply_validation_result.py --self-test",
    ))
    .stdout(contains("scripts/manual/release_gate.sh --self-test"))
    .stdout(contains(
        "scripts/manual/ssh_smoke.py --host example.invalid --remote-dir /srv/nomux\\ repo",
    ))
    .stdout(contains("human-attached validation"));
}

#[test]
fn apply_validation_result_self_test_documents_matrix_update() {
    let mut cmd = Command::new("python3");
    cmd.args(["scripts/manual/apply_validation_result.py", "--self-test"])
        .assert()
        .success()
        .stdout(contains("apply_validation_result self-test ok"));
}

#[test]
fn apply_validation_result_dry_run_uses_completed_matrix_cell_evidence() {
    let temp_dir = tempfile::tempdir().unwrap();
    let matrix_path = temp_dir.path().join("dogfood-matrix.md");
    let log_path = temp_dir.path().join("validation-log.md");

    fs::write(
        &matrix_path,
        "# Dogfood Matrix\n\n| Environment | Core create/reconnect | F-key actions | SSH/nested reconnect | Full-screen programs | Small terminal | Copy/scrollback | Evidence link |\n| --- | --- | --- | --- | --- | --- | --- | --- |\n| Linux local terminal | Not run | Not run | N/A | Not run | Not run | Not run | TODO |\n",
    )
    .unwrap();
    fs::write(
        &log_path,
        "# Validation Log\n\n## 2026-06-02 Linux Local Terminal\n\nResult:\n\n- Overall: Pass\n- Scoped: F5 unsupported in this terminal\n\nMatrix Cell Evidence:\n\n| Matrix cell | Result | Evidence summary |\n| --- | --- | --- |\n| Core create/reconnect | Pass | created and reattached |\n| F-key actions | Scoped: F5 unsupported in this terminal | scoped |\n| SSH/nested reconnect | N/A | local row |\n| Full-screen programs | Pass | tested |\n| Small terminal | Pass | tested |\n| Copy/scrollback | Pass | tested |\n",
    )
    .unwrap();

    let mut cmd = Command::new("python3");
    cmd.args([
        "scripts/manual/apply_validation_result.py",
        "--label",
        "Linux local terminal",
        "--anchor",
        "2026-06-02-linux-local-terminal",
        "--matrix",
        matrix_path.to_str().unwrap(),
        "--validation-log",
        log_path.to_str().unwrap(),
        "--dry-run",
    ])
    .assert()
    .success()
    .stdout(contains(
        "| Linux local terminal | Pass | Scoped: F5 unsupported in this terminal | N/A | Pass | Pass | Pass | [validation evidence](validation-log.md#2026-06-02-linux-local-terminal) |",
    ));
}

#[test]
fn apply_validation_result_refuses_todo_evidence() {
    let temp_dir = tempfile::tempdir().unwrap();
    let matrix_path = temp_dir.path().join("dogfood-matrix.md");
    let log_path = temp_dir.path().join("validation-log.md");

    fs::write(
        &matrix_path,
        "# Dogfood Matrix\n\n| Environment | Core create/reconnect | F-key actions | SSH/nested reconnect | Full-screen programs | Small terminal | Copy/scrollback | Evidence link |\n| --- | --- | --- | --- | --- | --- | --- | --- |\n| Linux local terminal | Not run | Not run | N/A | Not run | Not run | Not run | TODO |\n",
    )
    .unwrap();
    fs::write(
        &log_path,
        "# Validation Log\n\n## 2026-06-02 Linux Local Terminal\n\nResult:\n\n- Overall: Pass\n\nMatrix Cell Evidence:\n\n| Matrix cell | Result | Evidence summary |\n| --- | --- | --- |\n| Core create/reconnect | TODO | TODO |\n",
    )
    .unwrap();

    let mut cmd = Command::new("python3");
    cmd.args([
        "scripts/manual/apply_validation_result.py",
        "--label",
        "Linux local terminal",
        "--anchor",
        "2026-06-02-linux-local-terminal",
        "--matrix",
        matrix_path.to_str().unwrap(),
        "--validation-log",
        log_path.to_str().unwrap(),
        "--dry-run",
    ])
    .assert()
    .failure()
    .stderr(contains("validation section still contains TODO"));
}

#[test]
fn apply_validation_result_refuses_fkey_pass_without_key_behavior_evidence() {
    let temp_dir = tempfile::tempdir().unwrap();
    let matrix_path = temp_dir.path().join("dogfood-matrix.md");
    let log_path = temp_dir.path().join("validation-log.md");

    fs::write(
        &matrix_path,
        "# Dogfood Matrix\n\n| Environment | Core create/reconnect | F-key actions | SSH/nested reconnect | Full-screen programs | Small terminal | Copy/scrollback | Evidence link |\n| --- | --- | --- | --- | --- | --- | --- | --- |\n| Linux local terminal | Not run | Not run | N/A | Not run | Not run | Not run | TODO |\n",
    )
    .unwrap();
    fs::write(
        &log_path,
        "# Validation Log\n\n## 2026-06-02 Linux Local Terminal\n\nResult:\n\n- Overall: Pass\n\nMatrix Cell Evidence:\n\n| Matrix cell | Result | Evidence summary |\n| --- | --- | --- |\n| Core create/reconnect | Pass | created and reattached |\n| F-key actions | Pass | all function-key behaviors were observed |\n| SSH/nested reconnect | N/A | local row |\n| Full-screen programs | Pass | tested |\n| Small terminal | Pass | tested |\n| Copy/scrollback | Pass | tested |\n",
    )
    .unwrap();

    let mut cmd = Command::new("python3");
    cmd.args([
        "scripts/manual/apply_validation_result.py",
        "--label",
        "Linux local terminal",
        "--anchor",
        "2026-06-02-linux-local-terminal",
        "--matrix",
        matrix_path.to_str().unwrap(),
        "--validation-log",
        log_path.to_str().unwrap(),
        "--dry-run",
    ])
    .assert()
    .failure()
    .stderr(contains(
        "F-key actions Pass requires complete physical byte and behavior evidence",
    ));
}

#[test]
fn apply_validation_result_refuses_pass_with_placeholder_summary() {
    let temp_dir = tempfile::tempdir().unwrap();
    let matrix_path = temp_dir.path().join("dogfood-matrix.md");
    let log_path = temp_dir.path().join("validation-log.md");

    fs::write(
        &matrix_path,
        "# Dogfood Matrix\n\n| Environment | Core create/reconnect | F-key actions | SSH/nested reconnect | Full-screen programs | Small terminal | Copy/scrollback | Evidence link |\n| --- | --- | --- | --- | --- | --- | --- | --- |\n| Linux local terminal | Not run | Not run | N/A | Not run | Not run | Not run | TODO |\n",
    )
    .unwrap();
    fs::write(
        &log_path,
        "# Validation Log\n\n## 2026-06-02 Linux Local Terminal\n\nResult:\n\n- Overall: Pass\n\nMatrix Cell Evidence:\n\n| Matrix cell | Result | Evidence summary |\n| --- | --- | --- |\n| Core create/reconnect | Pass | unknown |\n| F-key actions | Scoped: F5 unsupported in this terminal | Scoped: F5 unsupported in this terminal |\n| SSH/nested reconnect | N/A | local row |\n| Full-screen programs | Pass | tested |\n| Small terminal | Pass | tested |\n| Copy/scrollback | Pass | tested |\n",
    )
    .unwrap();

    let mut cmd = Command::new("python3");
    cmd.args([
        "scripts/manual/apply_validation_result.py",
        "--label",
        "Linux local terminal",
        "--anchor",
        "2026-06-02-linux-local-terminal",
        "--matrix",
        matrix_path.to_str().unwrap(),
        "--validation-log",
        log_path.to_str().unwrap(),
        "--dry-run",
    ])
    .assert()
    .failure()
    .stderr(contains(
        "Core create/reconnect Pass requires a non-placeholder evidence summary",
    ));
}
