use nomux::config;
use std::path::Path;

#[test]
fn missing_config_uses_defaults() {
    let loaded = config::load_config(Path::new("/definitely/missing/nomux/config.toml")).unwrap();
    assert_eq!(loaded.workspace.default_layout, "simple");
    assert_eq!(loaded.ui.control_entry, "auto");
}

#[test]
fn valid_config_parses() {
    let loaded = config::load_config(Path::new("tests/fixtures/config/valid.toml")).unwrap();
    assert!(loaded.workspace.show_help_bar);
    assert_eq!(loaded.ui.mouse, "auto");
}

#[test]
fn invalid_config_errors() {
    let error = config::load_config(Path::new("tests/fixtures/config/invalid.toml"))
        .expect_err("invalid config must fail");
    assert!(error.to_string().contains("TOML"));
}
