use nomux::config::{self, ControlEntry, MouseMode, UnicodeMode};
use std::path::Path;

#[test]
fn missing_config_uses_defaults() {
    let loaded = config::load_config(Path::new("/definitely/missing/nomux/config.toml")).unwrap();
    assert_eq!(loaded.workspace.default_layout, "simple");
    assert_eq!(loaded.ui.control_entry, ControlEntry::Auto);
    assert_eq!(loaded.ui.mouse, MouseMode::Auto);
    assert_eq!(loaded.ui.unicode, UnicodeMode::Auto);
}

#[test]
fn valid_config_parses() {
    let loaded = config::load_config(Path::new("tests/fixtures/config/valid.toml")).unwrap();
    assert!(loaded.workspace.show_help_bar);
    assert_eq!(loaded.ui.control_entry, ControlEntry::Prefix);
    assert_eq!(loaded.ui.mouse, MouseMode::Enabled);
    assert_eq!(loaded.ui.unicode, UnicodeMode::Ascii);
}

#[test]
fn partial_config_fills_defaults() {
    let loaded = config::load_config(Path::new("tests/fixtures/config/partial.toml")).unwrap();
    assert_eq!(loaded.workspace.default_layout, "simple");
    assert!(!loaded.workspace.resume_last_session);
    assert_eq!(loaded.ui.control_entry, ControlEntry::FunctionKey);
    assert!(loaded.ui.show_action_bar);
    assert_eq!(loaded.ui.mouse, MouseMode::Auto);
}

#[test]
fn malformed_config_errors() {
    let error = config::load_config(Path::new("tests/fixtures/config/malformed.toml"))
        .expect_err("invalid config must fail");
    let message = format!("{error:#}");
    assert!(message.contains("tests/fixtures/config/malformed.toml"));
    assert!(message.contains("TOML"));
}

#[test]
fn invalid_enum_value_errors() {
    let error = config::load_config(Path::new("tests/fixtures/config/invalid-value.toml"))
        .expect_err("invalid enum value must fail");
    let message = format!("{error:#}");
    assert!(message.contains("tests/fixtures/config/invalid-value.toml"));
    assert!(message.contains("unknown variant"));
}

#[test]
fn unknown_key_errors() {
    let error = config::load_config(Path::new("tests/fixtures/config/unknown-key.toml"))
        .expect_err("unknown keys must fail");
    let message = format!("{error:#}");
    assert!(message.contains("tests/fixtures/config/unknown-key.toml"));
    assert!(message.contains("unknown field"));
}

#[test]
fn empty_default_layout_errors() {
    let error = config::load_config(Path::new("tests/fixtures/config/empty-layout.toml"))
        .expect_err("empty default layout must fail");
    let message = format!("{error:#}");
    assert!(message.contains("tests/fixtures/config/empty-layout.toml"));
    assert!(message.contains("workspace.default_layout must not be empty"));
}

#[test]
fn project_config_overrides_user_config() {
    let loaded = config::load_config_with_project(
        Path::new("tests/fixtures/config/user-precedence.toml"),
        Path::new("tests/fixtures/config/project-precedence.toml"),
    )
    .unwrap();

    assert_eq!(loaded.workspace.default_layout, "monitor");
    assert_eq!(loaded.ui.unicode, UnicodeMode::Ascii);
}

#[test]
fn missing_project_config_keeps_user_config() {
    let loaded = config::load_config_with_project(
        Path::new("tests/fixtures/config/user-precedence.toml"),
        Path::new("tests/fixtures/config/missing-project.toml"),
    )
    .unwrap();

    assert_eq!(loaded.workspace.default_layout, "simple");
    assert_eq!(loaded.ui.unicode, UnicodeMode::Enabled);
}
