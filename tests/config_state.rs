use nomux::config::{self, AppShellMode, MenuEntryDanger, MouseMode, SavedCommand, UnicodeMode};
use std::path::Path;

#[test]
fn missing_config_uses_defaults() {
    let loaded = config::load_config(Path::new("/definitely/missing/nomux/config.toml")).unwrap();
    assert_eq!(loaded.workspace.default_layout, "simple");
    assert!(loaded.ui.show_action_bar);
    assert_eq!(loaded.ui.app_shell, AppShellMode::Auto);
    assert_eq!(loaded.ui.mouse, MouseMode::Auto);
    assert_eq!(loaded.ui.unicode, UnicodeMode::Auto);
}

#[test]
fn valid_config_parses() {
    let loaded = config::load_config(Path::new("tests/fixtures/config/valid.toml")).unwrap();
    assert!(loaded.ui.show_action_bar);
    assert_eq!(loaded.ui.app_shell, AppShellMode::Auto);
    assert_eq!(loaded.ui.mouse, MouseMode::Enabled);
    assert_eq!(loaded.ui.unicode, UnicodeMode::Ascii);
    assert_eq!(loaded.saved_commands.len(), 2);
    assert_eq!(loaded.saved_commands[0].name, "tests");
    assert_eq!(loaded.saved_commands[0].command, "cargo test");
    assert!(!loaded.saved_commands[0].long_running);
    assert_eq!(loaded.saved_commands[1].name, "server");
    assert_eq!(loaded.saved_commands[1].command, "npm run dev");
    assert!(loaded.saved_commands[1].long_running);
    assert_eq!(loaded.pane_presets.len(), 2);
    assert_eq!(loaded.pane_presets[0].name, "scratch");
    assert_eq!(loaded.pane_presets[0].command, None);
    assert_eq!(loaded.pane_presets[1].name, "logs");
    assert_eq!(
        loaded.pane_presets[1].command.as_deref(),
        Some("tail -f app.log")
    );
}

#[test]
fn partial_config_fills_defaults() {
    let loaded = config::load_config(Path::new("tests/fixtures/config/partial.toml")).unwrap();
    assert_eq!(loaded.workspace.default_layout, "simple");
    assert!(loaded.ui.show_action_bar);
    assert_eq!(loaded.ui.app_shell, AppShellMode::Auto);
    assert_eq!(loaded.ui.mouse, MouseMode::Auto);
}

#[test]
fn app_shell_mode_can_be_forced_in_config() {
    let temp_dir = tempfile::tempdir().unwrap();
    let config_path = temp_dir.path().join("config.toml");
    std::fs::write(
        &config_path,
        r#"[ui]
app_shell = "plugin"
"#,
    )
    .unwrap();

    let loaded = config::load_config(&config_path).unwrap();

    assert_eq!(loaded.ui.app_shell, AppShellMode::Plugin);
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
fn invalid_user_config_is_not_masked_by_project_override() {
    let temp_dir = tempfile::tempdir().unwrap();
    let user_path = temp_dir.path().join("user.toml");
    let project_path = temp_dir.path().join("project.toml");
    std::fs::write(&user_path, "[workspace]\ndefault_layout = \"   \"").unwrap();
    std::fs::write(&project_path, "[workspace]\ndefault_layout = \"monitor\"").unwrap();

    let error = config::load_config_with_project(&user_path, &project_path)
        .expect_err("invalid user config must fail even when project overrides it");
    let message = format!("{error:#}");
    assert!(message.contains(&user_path.display().to_string()));
    assert!(message.contains("workspace.default_layout must not be empty"));
}

#[test]
fn invalid_project_config_names_project_path() {
    let temp_dir = tempfile::tempdir().unwrap();
    let user_path = temp_dir.path().join("user.toml");
    let project_path = temp_dir.path().join("project.toml");
    std::fs::write(&user_path, "[workspace]\ndefault_layout = \"simple\"").unwrap();
    std::fs::write(&project_path, "[workspace]\ndefault_layout = \"   \"").unwrap();

    let error = config::load_config_with_project(&user_path, &project_path)
        .expect_err("invalid project config must fail");
    let message = format!("{error:#}");
    assert!(message.contains(&project_path.display().to_string()));
    assert!(message.contains("workspace.default_layout must not be empty"));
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

#[test]
fn project_saved_commands_extend_user_saved_commands_by_name() {
    let loaded = config::load_config_with_project(
        Path::new("tests/fixtures/config/user-precedence.toml"),
        Path::new("tests/fixtures/config/project-precedence.toml"),
    )
    .unwrap();

    let names: Vec<_> = loaded
        .saved_commands
        .iter()
        .map(|command| command.name.as_str())
        .collect();
    assert_eq!(names, vec!["user-tests", "project-server"]);
}

#[test]
fn project_pane_presets_extend_user_presets_by_name() {
    let loaded = config::load_config_with_project(
        Path::new("tests/fixtures/config/user-precedence.toml"),
        Path::new("tests/fixtures/config/project-precedence.toml"),
    )
    .unwrap();

    let presets: Vec<_> = loaded
        .pane_presets
        .iter()
        .map(|preset| (preset.name.as_str(), preset.command.as_deref()))
        .collect();
    assert_eq!(
        presets,
        vec![
            ("scratch", Some("cargo test")),
            ("logs", Some("tail -f app.log"))
        ]
    );
}

#[test]
fn duplicate_saved_command_names_error() {
    let error = config::load_config(Path::new(
        "tests/fixtures/config/duplicate-saved-command.toml",
    ))
    .expect_err("duplicate saved command names must fail");
    let message = format!("{error:#}");
    assert!(message.contains("duplicate saved command name 'tests'"));
}

#[test]
fn empty_saved_command_fields_error() {
    let error = config::load_config(Path::new("tests/fixtures/config/empty-saved-command.toml"))
        .expect_err("empty saved command fields must fail");
    let message = format!("{error:#}");
    assert!(message.contains("saved command name must not be empty"));
}

#[test]
fn duplicate_pane_preset_names_error() {
    let temp_dir = tempfile::tempdir().unwrap();
    let config_path = temp_dir.path().join("config.toml");
    std::fs::write(
        &config_path,
        r#"[[pane_presets]]
name = "scratch"

[[pane_presets]]
name = "scratch"
"#,
    )
    .unwrap();

    let error =
        config::load_config(&config_path).expect_err("duplicate pane preset names must fail");
    let message = format!("{error:#}");
    assert!(message.contains("duplicate pane preset name 'scratch'"));
}

#[test]
fn empty_pane_preset_fields_error() {
    let temp_dir = tempfile::tempdir().unwrap();
    let empty_name_path = temp_dir.path().join("empty-name.toml");
    std::fs::write(
        &empty_name_path,
        r#"[[pane_presets]]
name = "   "
"#,
    )
    .unwrap();
    let error =
        config::load_config(&empty_name_path).expect_err("empty pane preset name must fail");
    let message = format!("{error:#}");
    assert!(message.contains("pane preset name must not be empty"));

    let empty_command_path = temp_dir.path().join("empty-command.toml");
    std::fs::write(
        &empty_command_path,
        r#"[[pane_presets]]
name = "logs"
command = "   "
"#,
    )
    .unwrap();
    let error =
        config::load_config(&empty_command_path).expect_err("empty pane preset command must fail");
    let message = format!("{error:#}");
    assert!(message.contains("pane preset 'logs' command must not be empty"));
}

#[test]
fn menu_entries_parse_with_conservative_confirmation_defaults() {
    let temp_dir = tempfile::tempdir().unwrap();
    let config_path = temp_dir.path().join("config.toml");
    std::fs::write(
        &config_path,
        r#"[[menu_entries]]
label = "Run tests"
menu = "Commands"
command = "cargo test"
confirm = false

[[menu_entries]]
label = "Deploy staging"
menu = "Commands"
command = "./deploy staging"
danger = "destructive"
confirm = true

[[menu_entries]]
label = "Review prompt"
menu = "Commands"
command = "nomux prompt review"
"#,
    )
    .unwrap();

    let loaded = config::load_config(&config_path).unwrap();

    assert_eq!(loaded.menu_entries.len(), 3);
    assert_eq!(loaded.menu_entries[0].label, "Run tests");
    assert_eq!(loaded.menu_entries[0].menu, "Commands");
    assert_eq!(loaded.menu_entries[0].command, "cargo test");
    assert!(!loaded.menu_entries[0].confirm);
    assert_eq!(loaded.menu_entries[0].danger, MenuEntryDanger::Safe);

    assert_eq!(loaded.menu_entries[1].danger, MenuEntryDanger::Destructive);
    assert!(loaded.menu_entries[1].confirm);

    assert_eq!(loaded.menu_entries[2].label, "Review prompt");
    assert!(loaded.menu_entries[2].confirm);
}

#[test]
fn invalid_menu_entries_error_with_actionable_messages() {
    for (contents, expected) in [
        (
            r#"[[menu_entries]]
label = "   "
menu = "Commands"
command = "cargo test"
"#,
            "menu entry label must not be empty",
        ),
        (
            r#"[[menu_entries]]
label = "Run tests"
menu = "Bogus"
command = "cargo test"
"#,
            "menu entry 'Run tests' menu must be one of: Commands",
        ),
        (
            r#"[[menu_entries]]
label = "Run tests"
menu = "Commands"
command = "   "
"#,
            "menu entry 'Run tests' command must not be empty",
        ),
        (
            r#"[[menu_entries]]
label = "Deploy"
menu = "Commands"
command = "./deploy"
danger = "destructive"
confirm = false
"#,
            "menu entry 'Deploy' with danger = \"destructive\" requires confirm = true",
        ),
    ] {
        let temp_dir = tempfile::tempdir().unwrap();
        let config_path = temp_dir.path().join("config.toml");
        std::fs::write(&config_path, contents).unwrap();

        let error = config::load_config(&config_path).expect_err("invalid menu entry must fail");
        let message = format!("{error:#}");
        assert!(
            message.contains(expected),
            "expected {expected:?} in {message:?}"
        );
    }
}

#[test]
fn project_menu_entries_extend_user_entries_by_label() {
    let temp_dir = tempfile::tempdir().unwrap();
    let user_path = temp_dir.path().join("user.toml");
    let project_path = temp_dir.path().join("project.toml");
    std::fs::write(
        &user_path,
        r#"[[menu_entries]]
label = "Run tests"
menu = "Commands"
command = "cargo test"
confirm = false

[[menu_entries]]
label = "Deploy"
menu = "Commands"
command = "./deploy prod"
danger = "destructive"
confirm = true
"#,
    )
    .unwrap();
    std::fs::write(
        &project_path,
        r#"[[menu_entries]]
label = "Run tests"
menu = "Commands"
command = "cargo test --workspace api"
confirm = false
"#,
    )
    .unwrap();

    let loaded = config::load_config_with_project(&user_path, &project_path).unwrap();
    let entries: Vec<_> = loaded
        .menu_entries
        .iter()
        .map(|entry| (entry.label.as_str(), entry.command.as_str()))
        .collect();

    assert_eq!(
        entries,
        vec![
            ("Run tests", "cargo test --workspace api"),
            ("Deploy", "./deploy prod")
        ]
    );
}

#[test]
fn saved_commands_can_be_added_and_removed_from_user_config() {
    let temp_dir = tempfile::tempdir().unwrap();
    let config_path = temp_dir.path().join("config.toml");

    config::add_saved_command(
        &config_path,
        SavedCommand {
            name: "tests".to_string(),
            command: "cargo test".to_string(),
            long_running: false,
        },
    )
    .unwrap();
    config::add_saved_command(
        &config_path,
        SavedCommand {
            name: "server".to_string(),
            command: "npm run dev".to_string(),
            long_running: true,
        },
    )
    .unwrap();

    let loaded = config::load_config(&config_path).unwrap();
    assert_eq!(loaded.saved_commands.len(), 2);
    assert_eq!(loaded.saved_commands[1].name, "server");
    assert!(loaded.saved_commands[1].long_running);

    config::remove_saved_command(&config_path, "tests").unwrap();

    let loaded = config::load_config(&config_path).unwrap();
    assert_eq!(loaded.saved_commands.len(), 1);
    assert_eq!(loaded.saved_commands[0].name, "server");
}

#[test]
fn saved_prompts_parse_as_named_text_templates() {
    let temp_dir = tempfile::tempdir().unwrap();
    let config_path = temp_dir.path().join("config.toml");
    std::fs::write(
        &config_path,
        r#"[[saved_prompts]]
name = "Review PR"
text = "Review this diff for correctness and missing tests."

[[saved_prompts]]
name = "Explain error"
text = "Explain this terminal error in plain language."
"#,
    )
    .unwrap();

    let loaded = config::load_config(&config_path).unwrap();

    assert_eq!(loaded.saved_prompts.len(), 2);
    assert_eq!(loaded.saved_prompts[0].name, "Review PR");
    assert_eq!(
        loaded.saved_prompts[0].text,
        "Review this diff for correctness and missing tests."
    );
}

#[test]
fn invalid_saved_prompts_error_with_actionable_messages() {
    for (contents, expected) in [
        (
            r#"[[saved_prompts]]
name = "   "
text = "Review this."
"#,
            "saved prompt name must not be empty",
        ),
        (
            r#"[[saved_prompts]]
name = "Review"
text = "   "
"#,
            "saved prompt 'Review' text must not be empty",
        ),
        (
            r#"[[saved_prompts]]
name = "Review"
text = "One"

[[saved_prompts]]
name = "Review"
text = "Two"
"#,
            "duplicate saved prompt name 'Review'",
        ),
    ] {
        let temp_dir = tempfile::tempdir().unwrap();
        let config_path = temp_dir.path().join("config.toml");
        std::fs::write(&config_path, contents).unwrap();

        let error = config::load_config(&config_path).expect_err("invalid prompt must fail");
        let message = format!("{error:#}");
        assert!(
            message.contains(expected),
            "expected {expected:?} in {message:?}"
        );
    }
}

#[test]
fn project_saved_prompts_extend_user_prompts_by_name() {
    let temp_dir = tempfile::tempdir().unwrap();
    let user_path = temp_dir.path().join("user.toml");
    let project_path = temp_dir.path().join("project.toml");
    std::fs::write(
        &user_path,
        r#"[[saved_prompts]]
name = "Review"
text = "General review."

[[saved_prompts]]
name = "Explain"
text = "Explain this."
"#,
    )
    .unwrap();
    std::fs::write(
        &project_path,
        r#"[[saved_prompts]]
name = "Review"
text = "Project-specific review."
"#,
    )
    .unwrap();

    let loaded = config::load_config_with_project(&user_path, &project_path).unwrap();
    let prompts: Vec<_> = loaded
        .saved_prompts
        .iter()
        .map(|prompt| (prompt.name.as_str(), prompt.text.as_str()))
        .collect();

    assert_eq!(
        prompts,
        vec![
            ("Review", "Project-specific review."),
            ("Explain", "Explain this.")
        ]
    );
}
