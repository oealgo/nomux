use nomux::{config::MouseMode, layouts, paths::NomuxPaths};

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
fn quick_layouts_are_materialized_into_nomux_home() {
    let temp_dir = tempfile::tempdir().unwrap();
    let paths = NomuxPaths::from_home(temp_dir.path().to_path_buf());

    let quick = layouts::materialize_quick_layouts(&paths).unwrap();

    assert!(quick.side_by_side.ends_with("quick-2x1.kdl"));
    assert!(quick.stacked.ends_with("quick-1x2.kdl"));
    assert!(quick.grid.ends_with("quick-2x2.kdl"));

    let grid = std::fs::read_to_string(&quick.grid).unwrap();
    assert!(grid.contains("pane split_direction=\"vertical\""));
    assert!(grid.contains("pane split_direction=\"horizontal\""));
    assert!(grid.contains("F6 Close Pane..."));
    assert!(!grid.contains("F6 Close |"));
}

#[test]
fn quick_layouts_can_omit_action_bar_pane() {
    let temp_dir = tempfile::tempdir().unwrap();
    let paths = NomuxPaths::from_home(temp_dir.path().to_path_buf());

    let quick = layouts::materialize_quick_layouts_with_action_bar(&paths, false).unwrap();
    let grid = std::fs::read_to_string(&quick.grid).unwrap();

    assert!(grid.contains("pane name=\"top-left\""));
    assert!(!grid.contains("nomux action bar"));
    assert!(!grid.contains("pane size=8 borderless=true command=\"sh\""));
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

    let config_path = layouts::materialize_zellij_config(&paths, MouseMode::Auto, true).unwrap();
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
    assert!(config.contains("bind \"F9\""));
    assert!(config.contains("NoMux Layouts"));
    assert!(config.contains("bind \"Alt Left\" { MoveFocus \"Left\"; }"));
    assert!(config.contains("bind \"Alt Right\" { MoveFocus \"Right\"; }"));
    assert!(config.contains("bind \"Alt Up\" { MoveFocus \"Up\"; }"));
    assert!(config.contains("bind \"Alt Down\" { MoveFocus \"Down\"; }"));
    assert!(config.contains("bind \"Alt 1\""));
    assert!(config.contains("bind \"Alt 2\""));
    assert!(config.contains("bind \"Alt 4\""));
    assert!(config.contains("nomux action --workspace \\\"$ZELLIJ_SESSION_NAME\\\" layout 2x1"));
    assert!(config.contains("nomux action --workspace \\\"$ZELLIJ_SESSION_NAME\\\" layout 1x2"));
    assert!(config.contains("nomux action --workspace \\\"$ZELLIJ_SESSION_NAME\\\" layout 2x2"));
    assert!(config.contains("NoMux Layout 2x1"));
    assert!(!config.contains("OverrideLayout"));
    assert!(config.contains("bind \"F10\" { Detach; }"));
}

#[test]
fn zellij_config_enables_mouse_by_default() {
    let temp_dir = tempfile::tempdir().unwrap();
    let paths = NomuxPaths::from_home(temp_dir.path().to_path_buf());

    let config_path = layouts::materialize_zellij_config(&paths, MouseMode::Auto, true).unwrap();
    let config = std::fs::read_to_string(config_path).unwrap();

    assert!(config.contains("mouse_mode true"));
}

#[test]
fn zellij_config_can_disable_mouse() {
    let temp_dir = tempfile::tempdir().unwrap();
    let paths = NomuxPaths::from_home(temp_dir.path().to_path_buf());

    let config_path =
        layouts::materialize_zellij_config(&paths, MouseMode::Disabled, true).unwrap();
    let config = std::fs::read_to_string(config_path).unwrap();

    assert!(config.contains("mouse_mode false"));
}

#[test]
fn zellij_config_binds_f12_to_toggle_mouse_mode() {
    let temp_dir = tempfile::tempdir().unwrap();
    let paths = NomuxPaths::from_home(temp_dir.path().to_path_buf());

    let config_path = layouts::materialize_zellij_config(&paths, MouseMode::Auto, true).unwrap();
    let config = std::fs::read_to_string(config_path).unwrap();

    assert!(config.contains("bind \"F12\" { ToggleMouseMode; }"));
}
