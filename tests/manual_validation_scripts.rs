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
    assert!(workflow.contains("build-plugin:"));
    assert!(workflow.contains("name: nomux-app-shell-plugin"));
    assert!(workflow.contains("name: Download app-shell plugin"));
    assert!(workflow.contains("needs:\n      - test\n      - build-plugin"));
    assert!(workflow.contains(
        "cargo build --locked --manifest-path plugins/nomux-app-shell/Cargo.toml --target wasm32-wasip1 --release"
    ));
    assert!(workflow.contains("nomux_app_shell.wasm"));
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
        .stdout(contains("nomux_app_shell.wasm"))
        .stdout(contains("+ install -m 644"))
        .stdout(contains("NoMux installed."))
        .stdout(contains(
            "No Rust/Cargo knowledge is needed for normal use.",
        ))
        .stdout(contains("nomux doctor"))
        .stdout(contains("nomux"));
}

#[test]
fn install_script_source_mode_builds_cli_and_app_shell_plugin() {
    let mut cmd = Command::new("sh");
    cmd.args(["install.sh", "--dry-run", "--from-source"])
        .assert()
        .success()
        .stdout(contains("Building and installing NoMux from source."))
        .stdout(contains("+ cargo install --path . --locked --force"))
        .stdout(contains("+ rustup target add wasm32-wasip1"))
        .stdout(contains("+ cargo build --manifest-path"))
        .stdout(contains("nomux_app_shell.wasm"));

    let script = fs::read_to_string("install.sh").unwrap();
    assert!(script.contains("git clone --depth 1"));
}

#[test]
fn install_script_documents_zellij_dependency_without_silent_install() {
    let script = fs::read_to_string("install.sh").unwrap();
    assert!(script.contains("zellij"));
    assert!(script.contains("NoMux uses Zellij as its terminal session engine"));
    assert!(script.contains("https://zellij.dev/documentation/installation.html"));
    assert!(!script.contains("--with-zellij"));

    let readme = fs::read_to_string("README.md").unwrap();
    assert!(readme.contains("NoMux does not silently install or replace Zellij"));
    assert!(readme.contains("official Zellij install"));
}

#[test]
fn app_shell_e2e_probe_self_test_documents_scope() {
    let output = std::process::Command::new("python3")
        .args(["scripts/manual/app_shell_e2e_probe.py", "--self-test"])
        .output()
        .expect("run app shell e2e self-test");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("app-shell render"));
    assert!(stdout.contains("first-click behavior"));
    assert!(stdout.contains("mouse split geometry"));
    assert!(stdout.contains("tab visibility"));
    assert!(stdout.contains("native Zellij managers"));
    assert!(stdout.contains("Zellij Sessions..."));
    assert!(stdout.contains("Zellij Layouts..."));
    assert!(stdout.contains("New Session"));
    assert!(stdout.contains("Leave running"));
    assert!(stdout.contains("Kill session"));
}

#[test]
fn install_script_documents_local_source_install() {
    let script = fs::read_to_string("install.sh").unwrap();
    assert!(script.contains("--source-dir <dir>"));
    assert!(script.contains("NOMUX_SOURCE_DIR"));
    assert!(script.contains("cargo install --path \"$src_dir\" --locked --force"));
    assert!(script.contains("plugins/nomux-app-shell/Cargo.toml"));
}

#[test]
fn readme_documents_one_command_release_and_local_install() {
    let readme = fs::read_to_string("README.md").unwrap();
    assert!(readme.contains(
        "curl -fsSL https://raw.githubusercontent.com/oldrichsmejkal/nomux/main/install.sh | sh"
    ));
    assert!(readme.contains("./install.sh --from-source --source-dir ."));
    assert!(readme.contains("You do not need Rust, Cargo, Git, or build tools"));
    assert!(readme.contains("the normal install path"));
}

#[test]
fn readme_leads_with_one_command_install_without_cargo_requirement() {
    let readme = fs::read_to_string("README.md").unwrap();
    let install_index = readme.find("curl -fsSL").expect("one command install");
    let cargo_index = readme.find("Cargo").unwrap_or(usize::MAX);
    assert!(install_index < cargo_index);
    assert!(readme.contains("You do not need Rust, Cargo, Git, or build tools"));
    assert!(readme.contains("nomux doctor"));
}

#[test]
fn readme_positions_nomux_as_thin_beginner_layer() {
    let readme = fs::read_to_string("README.md").unwrap();

    let headline = "beginner-friendly terminal session manager";
    let powered = "built as a convenience layer on top of Zellij";
    let adds = "What NoMux Adds";
    let zellij_owns = "What Zellij Still Owns";
    let compatibility = "Compatibility Note";

    assert!(readme.contains(headline));
    assert!(readme.contains(powered));
    assert!(readme.contains(adds));
    assert!(readme.contains(zellij_owns));
    assert!(readme.contains(compatibility));
    assert!(readme.contains("NoMux is not a new terminal multiplexer engine."));
    assert!(readme.contains("nomux workspaces"));
    assert!(readme.contains("kept as a compatibility alias"));

    let cargo_index = readme.find("Cargo").unwrap_or(usize::MAX);
    let quick_start_index = readme.find("## Quick Start").expect("quick start section");
    assert!(
        quick_start_index < cargo_index,
        "source-build details must not lead the README"
    );
}

#[test]
fn readme_describes_current_app_shell_layout_without_workspace_first_copy() {
    let readme = fs::read_to_string("README.md").unwrap();

    assert!(readme.contains("native Zellij tab/status bars"));
    assert!(readme.contains("clickable app-shell menu"));
    assert!(readme.contains("Developers who use SSH and want sessions to survive disconnects."));
    assert!(!readme.contains("shell pane plus a visible NoMux action-help pane"));
    assert!(!readme.contains("server/tests panes and action-help pane"));
    assert!(!readme.contains("monitor workspace plus action-help pane"));
    assert!(!readme.contains("Start a guided sample workspace"));
    assert!(!readme.contains("Inside a workspace"));
    assert!(!readme.contains("JSON without opening a workspace"));
    assert!(!readme.contains("running workspaces, saved"));
    assert!(!readme.contains("workspace attach rows"));
    assert!(readme.contains("Inside a NoMux session"));
    assert!(readme.contains("JSON without opening a session"));
    assert!(readme.contains("running sessions, saved"));
    assert!(readme.contains("session attach rows"));
    assert!(readme.contains("Alt/Meta behavior to send Esc-prefixed keys"));
}

#[test]
fn screenshot_copy_uses_sessions_not_workspaces_as_primary_term() {
    let svg = fs::read_to_string("docs/assets/nomux-screenshot.svg").unwrap();
    assert!(svg.contains("sessions"));
    assert!(!svg.contains("terminal workspace screenshot"));
    assert!(!svg.contains("Reconnect to what is already alive, or start a new workspace."));
}

#[test]
fn zellij_ownership_matrix_records_native_entry_points_and_nomux_decisions() {
    let matrix = fs::read_to_string("docs/zellij-ownership-matrix.md").unwrap();

    assert!(matrix.contains("# Zellij Ownership Matrix"));
    assert!(matrix.contains("Reviewed against Zellij"));
    assert!(matrix.contains("https://zellij.dev/news/remote-sessions-windows-cli/"));
    assert!(matrix.contains("https://zellij.dev/documentation/cli-actions"));
    assert!(matrix.contains("https://zellij.dev/documentation/session-manager-alias.html"));
    assert!(matrix.contains("https://zellij.dev/documentation/status-bar-alias"));

    for feature in [
        "Session manager",
        "Layout manager",
        "Detach",
        "Switch session",
        "Pane split/focus/resize",
        "Tabs",
        "Mouse resize/focus",
        "Watch/share/read-only",
        "NoMux menu",
        "NoMux metadata",
    ] {
        assert!(matrix.contains(feature), "missing feature row: {feature}");
    }

    for decision in ["Native", "Wrap", "NoMux-owned", "Remove/demote"] {
        assert!(matrix.contains(decision), "missing decision: {decision}");
    }
}

#[test]
fn release_workflow_packages_binary_plugin_and_readme() {
    let workflow = fs::read_to_string(".github/workflows/release.yml").unwrap();
    assert!(workflow.contains("cargo test --locked"));
    assert!(
        workflow.contains("cargo test --locked --manifest-path plugins/nomux-app-shell/Cargo.toml")
    );
    assert!(workflow.contains(
        "cargo build --locked --manifest-path plugins/nomux-app-shell/Cargo.toml --target wasm32-wasip1 --release"
    ));
    assert!(
        workflow.contains("cp \"target/${{ matrix.target }}/release/nomux\" \"$staging/nomux\"")
    );
    assert!(workflow
        .contains("cp \"plugin-dist/nomux_app_shell.wasm\" \"$staging/nomux_app_shell.wasm\""));
    assert!(workflow.contains("cp README.md \"$staging/README.md\""));
    assert!(workflow.contains(
        "tar -czf \"${staging}.tar.gz\" -C \"$staging\" nomux nomux_app_shell.wasm README.md"
    ));
}

#[test]
fn dogfood_matrix_requires_app_shell_and_install_evidence() {
    let matrix = fs::read_to_string("docs/dogfood-matrix.md").unwrap();
    assert!(matrix.contains("App-shell plugin"));
    assert!(matrix.contains("Install behavior"));

    let validation_report = fs::read_to_string("scripts/manual/validation_report.sh").unwrap();
    assert!(validation_report.contains("App-shell plugin"));
    assert!(validation_report.contains("Install behavior"));
    assert!(validation_report.contains("plugin menu opens with keyboard and mouse"));
    assert!(validation_report.contains("one-command install or local source install was verified"));

    let release_gate = fs::read_to_string("scripts/manual/release_gate.sh").unwrap();
    assert!(release_gate.contains("App-shell plugin"));
    assert!(release_gate.contains("Install behavior"));
}

#[test]
fn dogfood_matrix_requires_thin_layer_validation_rows() {
    let matrix = fs::read_to_string("docs/dogfood-matrix.md").unwrap();

    for row in [
        "Native Zellij tab/status bars visible",
        "NoMux menu keyboard path",
        "NoMux menu mouse path",
        "Native Zellij session manager launcher",
        "Native Zellij layout manager launcher",
        "Workspace compatibility alias",
        "Missing Zellij guidance",
        "No nested session inside Zellij",
    ] {
        assert!(matrix.contains(row), "missing validation row: {row}");
    }
}

#[test]
fn plugin_mouse_probe_checks_native_bars_and_native_managers() {
    let probe = fs::read_to_string("scripts/manual/plugin_mouse_probe.md").unwrap();
    assert!(probe.contains("native Zellij tab bar is visible"));
    assert!(probe.contains("native Zellij status bar is visible"));
    assert!(probe.contains("click `Session -> Zellij Sessions...`"));
    assert!(probe.contains("click `Layout -> Zellij Layouts...`"));
    assert!(probe.contains("keyboard fallback works without mouse"));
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
fn plugin_layout_probe_assets_are_discoverable() {
    let layout = fs::read_to_string("layouts/app-shell-probe.kdl").unwrap();

    assert!(layout.contains("zellij:tab-bar"));
    assert!(layout.contains("zellij:status-bar"));
    assert!(layout.contains("nomux-plugin-probe-top"));
    assert!(layout.contains("nomux-plugin-probe-bottom"));

    let metadata = fs::metadata("scripts/manual/plugin_layout_probe.sh").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_ne!(
            metadata.permissions().mode() & 0o111,
            0,
            "plugin_layout_probe.sh must be executable"
        );
    }
}

#[test]
fn plugin_layout_probe_self_test_documents_scope() {
    let mut cmd = Command::new("scripts/manual/plugin_layout_probe.sh");
    cmd.arg("--self-test")
        .assert()
        .success()
        .stdout(contains("plugin_layout_probe self-test ok"))
        .stdout(contains("top plugin pane"))
        .stdout(contains("bottom status pane"))
        .stdout(contains("layout placement only"));
}

#[test]
fn plugin_layout_probe_dry_run_prints_bounded_session_plan() {
    let mut cmd = Command::new("scripts/manual/plugin_layout_probe.sh");
    cmd.args(["--dry-run", "--session", "nomux-test-probe"])
        .assert()
        .success()
        .stdout(contains("session=nomux-test-probe"))
        .stdout(contains("layouts/app-shell-probe.kdl"))
        .stdout(contains(
            "cleanup: zellij delete-session --force nomux-test-probe",
        ))
        .stdout(contains("bounded plugin layout placement probe"));
}

#[test]
fn plugin_layout_probe_dry_run_supports_placement_variants() {
    for (placement, layout) in [
        ("top-bottom", "layouts/app-shell-probe.kdl"),
        ("top-only", "layouts/app-shell-probe-top-only.kdl"),
        ("bottom-only", "layouts/app-shell-probe-bottom-only.kdl"),
        ("floating", "layouts/app-shell-probe-floating.kdl"),
    ] {
        let mut cmd = Command::new("scripts/manual/plugin_layout_probe.sh");
        cmd.args(["--dry-run", "--placement", placement])
            .assert()
            .success()
            .stdout(contains(format!("placement={placement}")))
            .stdout(contains(layout));
    }
}

#[test]
fn plugin_runtime_probe_self_test_documents_attached_runtime_scope() {
    let mut cmd = Command::new("scripts/manual/plugin_runtime_probe.sh");
    cmd.arg("--self-test")
        .assert()
        .success()
        .stdout(contains("plugin_runtime_probe self-test ok"))
        .stdout(contains("attached Zellij client"))
        .stdout(contains(
            "cargo build --manifest-path plugins/nomux-app-shell/Cargo.toml --target wasm32-wasip1 --release",
        ))
        .stdout(contains("start-or-reload-plugin"))
        .stdout(contains("plugin_mouse_probe.md"))
        .stdout(contains("does not prove human observations"));
}

#[test]
fn plugin_runtime_probe_dry_run_prints_exact_start_command() {
    let mut cmd = Command::new("scripts/manual/plugin_runtime_probe.sh");
    cmd.arg("--dry-run")
        .assert()
        .success()
        .stdout(contains("NoMux plugin attached runtime probe"))
        .stdout(contains(
            "plugins/nomux-app-shell/target/wasm32-wasip1/release/nomux_app_shell.wasm",
        ))
        .stdout(contains(
            "zellij action start-or-reload-plugin file:plugins/nomux-app-shell/target/wasm32-wasip1/release/nomux_app_shell.wasm",
        ))
        .stdout(contains("record results in docs/validation-log.md"));
}

#[test]
fn app_shell_plugin_scaffold_documents_build_target() {
    let manifest = fs::read_to_string("plugins/nomux-app-shell/Cargo.toml").unwrap();
    let readme = fs::read_to_string("plugins/nomux-app-shell/README.md").unwrap();
    let source = fs::read_to_string("plugins/nomux-app-shell/src/main.rs").unwrap();

    assert!(manifest.contains("zellij-tile"));
    assert!(!manifest.contains("crate-type = [\"cdylib\"]"));
    assert!(readme.contains("wasm32-wasip1"));
    assert!(readme.contains(
        "cargo build --manifest-path plugins/nomux-app-shell/Cargo.toml --target wasm32-wasip1 --release"
    ));
    assert!(readme.contains("Zellij 0.44.3"));
    assert!(readme.contains("`_start` export"));
    assert!(source.contains("register_plugin!"));
    assert!(source.contains("NoMux"));
    assert!(source.contains("Session"));
    assert!(source.contains("Pane"));
    assert!(source.contains("Help"));
}

#[test]
fn app_shell_plugin_packaging_decision_documents_auto_with_fallback() {
    let root_readme = fs::read_to_string("README.md").unwrap();
    let plugin_readme = fs::read_to_string("plugins/nomux-app-shell/README.md").unwrap();
    let mouse_probe = fs::read_to_string("scripts/manual/plugin_mouse_probe.md").unwrap();
    let validation_log = fs::read_to_string("docs/validation-log.md").unwrap();

    assert!(root_readme.contains("nomux_app_shell.wasm"));
    assert!(root_readme.contains("fallback"));
    assert!(root_readme.contains("clickable menu by default"));
    assert!(plugin_readme.contains("Release installs bundle the plugin artifact"));
    assert!(plugin_readme.contains("nomux_app_shell.wasm"));
    assert!(plugin_readme.contains("fallback"));
    assert!(mouse_probe.contains("nomux_app_shell.wasm"));
    assert!(mouse_probe.contains("fallback"));

    assert!(plugin_readme.contains("ui.app_shell = \"auto\""));
    assert!(plugin_readme.contains("ui.app_shell = \"plugin\""));
    assert!(plugin_readme.contains("ui.app_shell = \"fallback\""));
    assert!(validation_log.contains("Phase 3.5B B6 Plugin Packaging Decision"));
}

#[test]
fn readme_documents_user_workflow_config_metadata() {
    let readme = fs::read_to_string("README.md").unwrap();

    assert!(readme.contains("[[menu_entries]]"));
    assert!(readme.contains("menu = \"Commands\""));
    assert!(readme.contains("danger = \"destructive\""));
    assert!(readme.contains("confirm = true"));
    assert!(readme.contains("[[saved_prompts]]"));
    assert!(readme.contains("Saved prompts are text templates"));
    assert!(readme.contains("does not run prompts as shell commands"));
    assert!(readme.contains("When the app-shell plugin is installed"));
    assert!(readme.contains("configured commands open in a new command pane"));
    assert!(readme.contains("saved prompts are inserted as text"));
}

#[test]
fn app_shell_plugin_readme_documents_dispatch_matrix() {
    let readme = fs::read_to_string("plugins/nomux-app-shell/README.md").unwrap();

    assert!(readme.contains("## Dispatch Matrix"));
    assert!(readme.contains("Action"));
    assert!(readme.contains("Bridge"));
    assert!(readme.contains("Required permission"));
    assert!(readme.contains("Confirmation or prompt"));
    assert!(readme.contains("Failure message"));
    assert!(readme.contains("Pane -> Split Right"));
    assert!(readme.contains("direct Zellij plugin API"));
    assert!(readme.contains("OpenTerminalsOrPlugins"));
    assert!(readme.contains("Pane -> Close Pane..."));
    assert!(readme.contains("clickable confirmation"));
    assert!(readme.contains("[Close pane]"));
    assert!(readme.contains("Session -> Leave running"));
    assert!(readme.contains("Left session running"));
    assert!(readme.contains("Session -> Zellij Sessions..."));
    assert!(readme.contains("Session -> New Session"));
    assert!(readme.contains("nomux new --switch"));
    assert!(readme.contains("Layout -> Zellij Layouts..."));
    assert!(readme.contains("launch-or-focus-plugin"));
    assert!(readme.contains("User-defined commands"));
    assert!(readme.contains("nomux action menu --json --plugin-release"));
    assert!(readme.contains("config `confirm = true` requires Enter confirmation"));
    assert!(readme.contains("Saved prompts"));
    assert!(readme.contains("WriteToStdin"));
}

#[test]
fn plugin_mouse_probe_checklist_names_required_human_observations() {
    let checklist = fs::read_to_string("scripts/manual/plugin_mouse_probe.md").unwrap();

    assert!(checklist.contains("native Zellij tab bar is visible"));
    assert!(checklist.contains("native Zellij status bar is visible"));
    assert!(checklist.contains("press `Alt+M`; confirm NoMux menu opens"));
    assert!(checklist.contains("click `Help` selects the Help menu"));
    assert!(checklist.contains("click `Session -> Zellij Sessions...`"));
    assert!(checklist.contains("click `Layout -> Zellij Layouts...`"));
    assert!(checklist.contains("keyboard fallback works without mouse"));
    assert!(checklist.contains("NoMux menu does not hide native tab/session status"));
    assert!(checklist.contains("`nomux workspaces` still opens the compatibility metadata view"));
    assert!(checklist.contains("click `Pane` shows New, Split, Focus, Zoom, and Close operations"));
    assert!(checklist.contains("click `Pane -> Close pane` asks for confirmation"));
    assert!(checklist.contains("click `Commands`; if no saved commands exist"));
    assert!(checklist.contains("safe configured commands open in a new command pane"));
    assert!(checklist.contains("saved prompt rows insert text"));
    assert!(checklist.contains("arrows move category/row selection"));
    assert!(checklist.contains("Enter activates the selected item"));
    assert!(checklist.contains("Esc closes dropdown"));
    assert!(checklist.contains("shell typing works normally"));
    assert!(checklist.contains("resizing terminal changes rendered width"));
    assert!(checklist.contains("Zellij 0.44.3"));
    assert!(checklist.contains("wasm32-wasip1"));
}

#[test]
fn app_shell_plugin_source_tracks_menu_state_transitions() {
    let source = fs::read_to_string("plugins/nomux-app-shell/src/main.rs").unwrap();

    assert!(source.contains("MenuOpen"));
    assert!(source.contains("HintOpen"));
    assert!(source.contains("ConfirmClosePane"));
    assert!(source.contains("Category::Session"));
    assert!(source.contains("Category::Pane"));
    assert!(source.contains("Category::Layout"));
    assert!(source.contains("BareKey::Down"));
    assert!(source.contains("BareKey::Up"));
    assert!(source.contains("BareKey::Enter"));
    assert!(source.contains("Mouse::LeftClick"));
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
