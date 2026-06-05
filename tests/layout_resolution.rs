use nomux::{
    config::{AppShellMode, MouseMode},
    layouts::{self, ActionSurface},
    paths::NomuxPaths,
};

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
    assert!(layout.contains("nomux action bar --watch"));
    assert!(layout.contains("tail -f /dev/null"));
    assert!(!layout.contains("sleep infinity"));
}

#[test]
fn builtin_layout_uses_plugin_app_shell_when_artifact_exists() {
    let temp_dir = tempfile::tempdir().unwrap();
    let paths = NomuxPaths::from_home(temp_dir.path().to_path_buf());
    let plugin_path = layouts::app_shell_plugin_path(&paths);
    std::fs::create_dir_all(plugin_path.parent().unwrap()).unwrap();
    std::fs::write(&plugin_path, b"wasm").unwrap();

    let layout_path = layouts::materialize_builtin_layout_with_context(
        &paths,
        "simple",
        None,
        ActionSurface::from_mode(&paths, true, AppShellMode::Auto).unwrap(),
    )
    .unwrap();
    let layout = std::fs::read_to_string(layout_path).unwrap();

    assert!(layout.contains("pane name=\"nomux-app-shell\" size=2 borderless=true"));
    assert!(layout.contains("plugin location=\"zellij:tab-bar\""));
    assert!(layout.contains("plugin location=\"zellij:status-bar\""));
    assert!(layout.contains(&format!(
        "plugin location=\"file:{}\"",
        plugin_path.display()
    )));
    assert!(layout.contains("nomux action menu --json --plugin-release"));
    assert!(layout.contains("pane name=\"shell\""));
    assert!(
        layout.find("plugin location=\"zellij:tab-bar\"").unwrap()
            < layout.find("pane name=\"nomux-app-shell\"").unwrap()
    );
    assert!(
        layout.find("pane name=\"nomux-app-shell\"").unwrap()
            < layout.find("pane name=\"shell\"").unwrap()
    );
    assert!(
        layout.find("pane name=\"shell\"").unwrap()
            < layout
                .find("plugin location=\"zellij:status-bar\"")
                .unwrap()
    );
    assert!(!layout.contains("nomux action bar --watch"));
}

#[test]
fn plugin_app_shell_layouts_keep_native_bars_and_one_nomux_menu() {
    let temp_dir = tempfile::tempdir().unwrap();
    let paths = NomuxPaths::from_home(temp_dir.path().to_path_buf());
    let plugin_path = layouts::app_shell_plugin_path(&paths);
    std::fs::create_dir_all(plugin_path.parent().unwrap()).unwrap();
    std::fs::write(&plugin_path, b"wasm").unwrap();

    for layout_name in ["simple", "default", "dev", "monitor", "grid"] {
        let layout_path = layouts::materialize_builtin_layout_with_context(
            &paths,
            layout_name,
            None,
            ActionSurface::Plugin {
                wasm_path: plugin_path.clone(),
            },
        )
        .unwrap();
        let layout = std::fs::read_to_string(layout_path).unwrap();
        assert_eq!(
            layout.matches("pane name=\"nomux-app-shell\"").count(),
            1,
            "{layout_name}"
        );
        assert!(
            layout.contains("pane name=\"nomux-app-shell\" size=2 borderless=true"),
            "{layout_name}"
        );
        assert!(
            layout.contains("plugin location=\"zellij:tab-bar\""),
            "{layout_name}"
        );
        assert!(
            layout.contains("plugin location=\"zellij:status-bar\""),
            "{layout_name}"
        );
        assert!(
            !layout.contains("pane name=\"nomux-app-shell\" size=3"),
            "{layout_name}"
        );
    }
}

#[test]
fn builtin_layout_plugin_configuration_includes_workspace_name() {
    let temp_dir = tempfile::tempdir().unwrap();
    let paths = NomuxPaths::from_home(temp_dir.path().to_path_buf());
    let plugin_path = layouts::app_shell_plugin_path(&paths);
    std::fs::create_dir_all(plugin_path.parent().unwrap()).unwrap();
    std::fs::write(&plugin_path, b"wasm").unwrap();

    let layout = layouts::resolve_layout_reference_with_context(
        &paths,
        "simple",
        Some(layouts::BuiltinLayoutContext {
            workspace_name: "client-api".to_string(),
            mouse: MouseMode::Auto,
        }),
        ActionSurface::from_mode(&paths, true, AppShellMode::Plugin).unwrap(),
    )
    .unwrap();

    let contents = std::fs::read_to_string(layout).unwrap();

    assert!(contents.contains("workspace_name \"client-api\""));
}

#[test]
fn app_shell_permission_cache_is_seeded_for_plugin_path() {
    let temp_dir = tempfile::tempdir().unwrap();
    let cache_path = temp_dir.path().join("zellij").join("permissions.kdl");
    let plugin_path = temp_dir.path().join("plugins").join("nomux_app_shell.wasm");

    layouts::append_app_shell_permission_cache(&cache_path, &plugin_path).unwrap();
    let cache = std::fs::read_to_string(&cache_path).unwrap();

    assert!(cache.contains(&format!("\"{}\"", plugin_path.display())));
    assert!(cache.contains("ReadApplicationState"));
    assert!(cache.contains("ChangeApplicationState"));
    assert!(cache.contains("RunCommands"));
    assert!(cache.contains("OpenTerminalsOrPlugins"));
    assert!(cache.contains("WriteToStdin"));
}

#[test]
fn app_shell_permission_cache_preserves_existing_entries() {
    let temp_dir = tempfile::tempdir().unwrap();
    let cache_path = temp_dir.path().join("permissions.kdl");
    let plugin_path = temp_dir.path().join("plugins").join("nomux_app_shell.wasm");
    std::fs::write(
        &cache_path,
        "\"file:/some/other/plugin.wasm\" {\n    ReadApplicationState\n}\n",
    )
    .unwrap();

    layouts::append_app_shell_permission_cache(&cache_path, &plugin_path).unwrap();
    let cache = std::fs::read_to_string(&cache_path).unwrap();

    assert!(cache.contains("\"file:/some/other/plugin.wasm\""));
    assert!(cache.contains(&format!("\"{}\"", plugin_path.display())));
}

#[test]
fn builtin_layout_auto_falls_back_when_plugin_artifact_is_missing() {
    let temp_dir = tempfile::tempdir().unwrap();
    let paths = NomuxPaths::from_home(temp_dir.path().to_path_buf());

    let layout_path = layouts::materialize_builtin_layout_with_context(
        &paths,
        "simple",
        None,
        ActionSurface::from_mode(&paths, true, AppShellMode::Auto).unwrap(),
    )
    .unwrap();
    let layout = std::fs::read_to_string(layout_path).unwrap();

    assert!(layout.contains("nomux action bar --watch"));
    assert!(!layout.contains("nomux-app-shell"));
}

#[test]
fn builtin_layout_plugin_mode_requires_installed_artifact() {
    let temp_dir = tempfile::tempdir().unwrap();
    let paths = NomuxPaths::from_home(temp_dir.path().to_path_buf());

    let error = ActionSurface::from_mode(&paths, true, AppShellMode::Plugin)
        .expect_err("forced plugin mode should require the wasm artifact");

    assert!(error
        .to_string()
        .contains("NoMux app-shell plugin is not installed"));
    assert!(error.to_string().contains("nomux_app_shell.wasm"));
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
    assert!(layout.contains("nomux action bar --watch"));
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
        assert!(layout.contains("nomux action bar --watch"));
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
    assert!(grid.contains("plugin location=\"zellij:tab-bar\""));
    assert!(grid.contains("plugin location=\"zellij:status-bar\""));
    assert!(grid.contains("Session | Pane | Tabs | Layout | Commands | Help"));
    assert!(grid.contains("nomux = choose session"));
    assert!(!grid.contains("F6 Close |"));
}

#[test]
fn quick_layouts_use_plugin_app_shell_when_artifact_exists() {
    let temp_dir = tempfile::tempdir().unwrap();
    let paths = NomuxPaths::from_home(temp_dir.path().to_path_buf());
    let plugin_path = layouts::app_shell_plugin_path(&paths);
    std::fs::create_dir_all(plugin_path.parent().unwrap()).unwrap();
    std::fs::write(&plugin_path, b"wasm").unwrap();

    let quick = layouts::materialize_quick_layouts_with_surface(
        &paths,
        ActionSurface::from_mode(&paths, true, AppShellMode::Auto).unwrap(),
    )
    .unwrap();
    let grid = std::fs::read_to_string(quick.grid).unwrap();

    assert!(grid.contains("pane name=\"nomux-app-shell\" size=2 borderless=true"));
    assert!(grid.contains("plugin location=\"zellij:tab-bar\""));
    assert!(grid.contains("plugin location=\"zellij:status-bar\""));
    assert!(grid.contains(&format!(
        "plugin location=\"file:{}\"",
        plugin_path.display()
    )));
    assert!(grid.contains("pane name=\"top-left\""));
    assert!(!grid.contains("nomux action bar --watch"));
}

#[test]
fn quick_layouts_can_omit_action_bar_pane() {
    let temp_dir = tempfile::tempdir().unwrap();
    let paths = NomuxPaths::from_home(temp_dir.path().to_path_buf());

    let quick = layouts::materialize_quick_layouts_with_action_bar(&paths, false).unwrap();
    let grid = std::fs::read_to_string(&quick.grid).unwrap();

    assert!(grid.contains("pane name=\"top-left\""));
    assert!(grid.contains("plugin location=\"zellij:tab-bar\""));
    assert!(grid.contains("plugin location=\"zellij:status-bar\""));
    assert!(!grid.contains("nomux action bar"));
    assert!(!grid.contains("pane size=2 borderless=true command=\"sh\""));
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
    assert!(config.contains("bind \"Alt m\""));
    assert!(config.contains("MoveFocus \"Up\""));
    assert!(config.contains("name \"nomux-open-menu\""));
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

#[test]
fn zellij_config_disables_zellij_startup_overlays() {
    let temp_dir = tempfile::tempdir().unwrap();
    let paths = NomuxPaths::from_home(temp_dir.path().to_path_buf());

    let config_path =
        layouts::materialize_zellij_config(&paths, MouseMode::Auto, true).expect("config");
    let config = std::fs::read_to_string(config_path).unwrap();

    assert!(config.contains("show_startup_tips false"));
    assert!(config.contains("show_release_notes false"));
}
