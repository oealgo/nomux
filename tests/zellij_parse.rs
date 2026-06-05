use nomux::backend::{
    zellij::{parse_list_sessions, parse_zellij_version, ZellijBackend, ZellijCapability},
    Backend,
};
use std::path::Path;

#[test]
fn list_sessions_parser_strips_ansi_from_session_names() {
    let sessions =
        parse_list_sessions("\u{1b}[32;1mnomux-abc\u{1b}[m [Created \u{1b}[35;1m0s\u{1b}[m ago]\n");

    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0].name, "nomux-abc");
}

#[test]
fn list_sessions_parser_uses_first_plain_token() {
    let sessions = parse_list_sessions("demo [Created 0s ago] (EXITED - attach to resurrect)\n");

    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0].name, "demo");
}

#[test]
fn list_sessions_parser_marks_exited_resurrectable_sessions() {
    let sessions = parse_list_sessions(
        "dead [Created 0s ago] (EXITED - attach to resurrect)\nlive [Created 0s ago]\n",
    );

    assert_eq!(sessions.len(), 2);
    assert_eq!(sessions[0].name, "dead");
    assert!(sessions[0].exited);
    assert_eq!(sessions[1].name, "live");
    assert!(!sessions[1].exited);
}

#[test]
fn list_sessions_requests_unformatted_output() {
    let fake_zellij = fake_zellij_dir();
    let log_path = fake_zellij.path().join("zellij.log");
    let backend = ZellijBackend::new(fake_zellij.path().join("zellij").display().to_string());

    let sessions = backend.list_sessions().unwrap();

    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0].name, "demo");
    let log = std::fs::read_to_string(log_path).unwrap();
    assert!(log.contains("list-sessions --no-formatting"));
}

#[test]
fn list_sessions_treats_no_active_sessions_exit_as_empty() {
    let fake_zellij = fake_zellij_dir_with_no_active_sessions();
    let backend = ZellijBackend::new(fake_zellij.path().join("zellij").display().to_string());

    let sessions = backend.list_sessions().unwrap();

    assert!(sessions.is_empty());
}

#[test]
fn zellij_version_parser_extracts_semver_components() {
    let version = parse_zellij_version("zellij 0.44.3").unwrap();
    assert_eq!(version.major, 0);
    assert_eq!(version.minor, 44);
    assert_eq!(version.patch, 3);
}

#[test]
fn zellij_version_parser_rejects_unknown_text() {
    assert!(parse_zellij_version("not zellij").is_none());
}

#[test]
fn zellij_044_reports_new_native_capabilities() {
    let version = parse_zellij_version("zellij 0.44.0").unwrap();
    assert!(version.supports(ZellijCapability::ActionDetach));
    assert!(version.supports(ZellijCapability::ActionSwitchSession));
    assert!(version.supports(ZellijCapability::ActionListTabs));
    assert!(version.supports(ZellijCapability::LayoutManager));
    assert!(version.supports(ZellijCapability::MouseResize));
}

#[test]
fn zellij_043_keeps_layout_manager_version_gated() {
    let version = parse_zellij_version("zellij 0.43.1").unwrap();
    assert!(!version.supports(ZellijCapability::LayoutManager));
    assert!(!version.supports(ZellijCapability::MouseResize));
}

fn fake_zellij_dir() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let binary = dir.path().join("zellij");
    std::fs::write(
        &binary,
        r#"#!/bin/sh
printf '%s\n' "$*" >> "$(dirname "$0")/zellij.log"
if [ "$1" = "list-sessions" ] && [ "$2" = "--no-formatting" ]; then
  printf '%s\n' "demo [Created 0s ago]"
  exit 0
fi
exit 2
"#,
    )
    .unwrap();
    make_executable(&binary);
    dir
}

fn fake_zellij_dir_with_no_active_sessions() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let binary = dir.path().join("zellij");
    std::fs::write(
        &binary,
        r#"#!/bin/sh
if [ "$1" = "list-sessions" ] && [ "$2" = "--no-formatting" ]; then
  printf '%s\n' "No active zellij sessions found." >&2
  exit 1
fi
exit 2
"#,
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
