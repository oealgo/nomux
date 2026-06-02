use nomux::{layouts, paths::NomuxPaths};

#[test]
fn simple_layout_is_materialized_into_nomux_home() {
    let temp_dir = tempfile::tempdir().unwrap();
    let paths = NomuxPaths::from_home(temp_dir.path().to_path_buf());

    let layout_path = layouts::materialize_builtin_layout(&paths, "simple").unwrap();
    let layout = std::fs::read_to_string(&layout_path).unwrap();

    assert_eq!(
        layout_path,
        temp_dir.path().join("layouts").join("simple.kdl")
    );
    assert!(layout.contains("nomux action bar"));
    assert!(layout.contains("tail -f /dev/null"));
    assert!(!layout.contains("sleep infinity"));
}

#[test]
fn monitor_layout_is_materialized_into_nomux_home() {
    let temp_dir = tempfile::tempdir().unwrap();
    let paths = NomuxPaths::from_home(temp_dir.path().to_path_buf());

    let layout_path = layouts::materialize_builtin_layout(&paths, "monitor").unwrap();
    let layout = std::fs::read_to_string(&layout_path).unwrap();

    assert_eq!(
        layout_path,
        temp_dir.path().join("layouts").join("monitor.kdl")
    );
    assert!(layout.contains("pane name=\"monitor\""));
    assert!(layout.contains("nomux action bar"));
    assert!(layout.contains("tail -f /dev/null"));
    assert!(!layout.contains("sleep infinity"));
}

#[test]
fn workflow_layouts_are_materialized_into_nomux_home() {
    let temp_dir = tempfile::tempdir().unwrap();
    let paths = NomuxPaths::from_home(temp_dir.path().to_path_buf());

    for name in ["default", "dev", "grid"] {
        let layout_path = layouts::materialize_builtin_layout(&paths, name).unwrap();
        let layout = std::fs::read_to_string(&layout_path).unwrap();

        assert_eq!(
            layout_path,
            temp_dir.path().join("layouts").join(format!("{name}.kdl"))
        );
        assert!(layout.contains("nomux action bar"));
        assert!(layout.contains("tail -f /dev/null"));
        assert!(!layout.contains("sleep infinity"));
    }
}

#[test]
fn unknown_builtin_layout_is_rejected() {
    let temp_dir = tempfile::tempdir().unwrap();
    let paths = NomuxPaths::from_home(temp_dir.path().to_path_buf());

    let error = layouts::materialize_builtin_layout(&paths, "missing")
        .expect_err("unknown built-in layout should fail");

    assert!(error.to_string().contains("unknown built-in layout"));
}

#[test]
fn zellij_config_materializes_nomux_function_key_bindings() {
    let temp_dir = tempfile::tempdir().unwrap();
    let paths = NomuxPaths::from_home(temp_dir.path().to_path_buf());

    let config_path = layouts::materialize_zellij_config(&paths).unwrap();
    let config = std::fs::read_to_string(&config_path).unwrap();

    assert_eq!(
        config_path,
        temp_dir.path().join("zellij").join("config.kdl")
    );
    assert!(config.contains("bind \"F1\""));
    assert!(config.contains("Run \"nomux\" \"action\" \"help\""));
    assert!(config.contains("floating true"));
    assert!(config.contains("width \"80%\""));
    assert!(config.contains("height \"70%\""));
    assert!(config.contains("name \"NoMux Help\""));
    assert!(config.contains("bind \"F2\" { NewPane; }"));
    assert!(config.contains("bind \"F3\" { NewPane \"Right\"; }"));
    assert!(config.contains("bind \"F4\" { NewPane \"Down\"; }"));
    assert!(config.contains("bind \"F5\" { SwitchToMode \"RenamePane\"; PaneNameInput 0; }"));
    assert!(config.contains("bind \"F6\" { CloseFocus; }"));
    assert!(config.contains("bind \"F7\" { FocusNextPane; }"));
    assert!(config.contains("bind \"F8\" { ToggleFocusFullscreen; }"));
    assert!(config.contains("bind \"Alt Left\" { MoveFocus \"Left\"; }"));
    assert!(config.contains("bind \"Alt Right\" { MoveFocus \"Right\"; }"));
    assert!(config.contains("bind \"Alt Up\" { MoveFocus \"Up\"; }"));
    assert!(config.contains("bind \"Alt Down\" { MoveFocus \"Down\"; }"));
    assert!(config.contains("bind \"F10\" { Detach; }"));
}
