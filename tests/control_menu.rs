use nomux::config::{MenuEntry, MenuEntryDanger, SavedPrompt};
use nomux::control::{
    actions::Action,
    menu::{
        default_menu_bar, menu_bar_with_config_entries, menu_bar_with_user_entries, DangerLevel,
        MenuAction,
    },
};

#[test]
fn top_level_menu_categories_match_product_spec() {
    let menu = default_menu_bar();
    let labels: Vec<_> = menu
        .categories
        .iter()
        .map(|category| category.label)
        .collect();

    assert_eq!(
        labels,
        vec!["Session", "Pane", "Tabs", "Layout", "Commands", "Help"]
    );
}

#[test]
fn menu_labels_use_user_language_and_have_recovery_hints() {
    let menu = default_menu_bar();

    for category in &menu.categories {
        assert!(
            !category.label.to_ascii_lowercase().contains("zellij"),
            "backend jargon in category {}",
            category.label
        );
        assert!(
            category.shortcut.is_some(),
            "category {} needs keyboard accelerator",
            category.label
        );
        for item in &category.items {
            assert!(
                !item.label.to_ascii_lowercase().contains("zellij"),
                "backend jargon in item {}",
                item.label
            );
            assert!(
                item.shortcut.is_some()
                    || item.palette_query.is_some()
                    || item.disabled_reason.is_some(),
                "item {} needs shortcut, palette fallback, or disabled explanation",
                item.label
            );
        }
    }
}

#[test]
fn pane_menu_maps_core_items_to_existing_actions() {
    let menu = default_menu_bar();
    let pane = menu.category("Pane").expect("Pane category");

    assert_eq!(
        pane.item("New Shell").and_then(|item| item.action.as_ref()),
        Some(&MenuAction::Control(Action::NewShell))
    );
    assert_eq!(
        pane.item("Split Right")
            .and_then(|item| item.action.as_ref()),
        Some(&MenuAction::Control(Action::Split(
            nomux::backend::SplitDirection::Right
        )))
    );
    assert_eq!(
        pane.item("Split Down")
            .and_then(|item| item.action.as_ref()),
        Some(&MenuAction::Control(Action::Split(
            nomux::backend::SplitDirection::Down
        )))
    );
    assert_eq!(
        pane.item("Close Pane...").map(|item| item.danger),
        Some(DangerLevel::Destructive)
    );
    assert_eq!(
        pane.item("Close Pane...")
            .and_then(|item| item.action.as_ref()),
        Some(&MenuAction::ConfirmThenControl(Action::ClosePane))
    );
    assert_eq!(
        pane.item("Rename Pane")
            .and_then(|item| item.action.as_ref()),
        Some(&MenuAction::PromptedControl {
            prompt: "Pane name",
            action: Action::RenamePane(String::new())
        })
    );
    assert_eq!(
        pane.item("Zoom").and_then(|item| item.action.as_ref()),
        Some(&MenuAction::Control(Action::ToggleZoom))
    );
}

#[test]
fn session_menu_exposes_attach_switch_entry_for_reconnect() {
    let menu = default_menu_bar();
    let session = menu.category("Session").expect("Session category");

    assert_eq!(
        session
            .item("Switch Workspace...")
            .and_then(|item| item.action.as_ref()),
        Some(&MenuAction::SessionLobby)
    );
    assert!(
        session.item("Attach / Reconnect").is_none(),
        "use picker language that also covers switching from inside a session"
    );
    assert!(session.item("Leave Running").is_some());
    let kill = session
        .item("Kill Workspace...")
        .expect("session menu should expose whole-workspace kill");
    assert_eq!(kill.danger, DangerLevel::Destructive);
    assert_eq!(kill.palette_query.as_deref(), Some("kill workspace"));
}

#[test]
fn tabs_menu_maps_wired_tab_actions() {
    let menu = default_menu_bar();
    let tabs = menu.category("Tabs").expect("Tabs category");

    assert_eq!(
        tabs.item("New Tab").and_then(|item| item.action.as_ref()),
        Some(&MenuAction::Control(Action::NewTab))
    );
    assert_eq!(
        tabs.item("Next Tab").and_then(|item| item.action.as_ref()),
        Some(&MenuAction::Control(Action::NextTab))
    );
    assert_eq!(
        tabs.item("Previous Tab")
            .and_then(|item| item.action.as_ref()),
        Some(&MenuAction::Control(Action::PreviousTab))
    );
    assert_eq!(
        tabs.item("Rename Tab")
            .and_then(|item| item.action.as_ref()),
        Some(&MenuAction::PromptedControl {
            prompt: "Tab name",
            action: Action::RenameTab(String::new())
        })
    );
    assert_eq!(
        tabs.item("Close Tab...").map(|item| item.danger),
        Some(DangerLevel::Destructive)
    );
    assert_eq!(
        tabs.item("Close Tab...")
            .and_then(|item| item.action.as_ref()),
        Some(&MenuAction::ConfirmThenControl(Action::CloseTab))
    );
}

#[test]
fn layout_commands_and_help_have_runnable_mappings() {
    let menu = default_menu_bar();
    let layout = menu.category("Layout").expect("Layout category");
    let commands = menu.category("Commands").expect("Commands category");
    let help = menu.category("Help").expect("Help category");

    assert_eq!(
        layout
            .item("2 Columns")
            .and_then(|item| item.action.as_ref()),
        Some(&MenuAction::Layout("2x1"))
    );
    assert_eq!(
        layout.item("2 Rows").and_then(|item| item.action.as_ref()),
        Some(&MenuAction::Layout("1x2"))
    );
    assert_eq!(
        layout
            .item("2x2 Grid")
            .and_then(|item| item.action.as_ref()),
        Some(&MenuAction::Layout("2x2"))
    );
    assert_eq!(
        layout
            .item("Single / Reset")
            .and_then(|item| item.action.as_ref()),
        Some(&MenuAction::Layout("reset"))
    );
    assert_eq!(
        commands
            .item("Saved Commands")
            .and_then(|item| item.action.as_ref()),
        Some(&MenuAction::CommandPicker)
    );
    assert_eq!(
        help.item("Help").and_then(|item| item.action.as_ref()),
        Some(&MenuAction::Control(Action::Help))
    );
}

#[test]
fn user_entries_render_under_commands_after_built_in_items() {
    let entries = vec![
        MenuEntry {
            label: "Run tests".to_string(),
            menu: "Commands".to_string(),
            command: "cargo test".to_string(),
            confirm: false,
            danger: MenuEntryDanger::Safe,
        },
        MenuEntry {
            label: "Deploy staging".to_string(),
            menu: "Commands".to_string(),
            command: "./deploy staging".to_string(),
            confirm: true,
            danger: MenuEntryDanger::Destructive,
        },
    ];

    let menu = menu_bar_with_user_entries(&entries);
    let commands = menu.category("Commands").expect("Commands category");
    let labels: Vec<_> = commands
        .items
        .iter()
        .map(|item| item.label.as_str())
        .collect();

    assert_eq!(
        labels,
        vec!["Saved Commands", "Run tests", "Deploy staging"]
    );
}

#[test]
fn user_entries_keep_command_and_confirmation_metadata_without_execution() {
    let entries = vec![
        MenuEntry {
            label: "Run tests".to_string(),
            menu: "Commands".to_string(),
            command: "cargo test".to_string(),
            confirm: false,
            danger: MenuEntryDanger::Safe,
        },
        MenuEntry {
            label: "Review prompt".to_string(),
            menu: "Commands".to_string(),
            command: "printf review".to_string(),
            confirm: true,
            danger: MenuEntryDanger::Safe,
        },
        MenuEntry {
            label: "Deploy staging".to_string(),
            menu: "Commands".to_string(),
            command: "./deploy staging".to_string(),
            confirm: true,
            danger: MenuEntryDanger::Destructive,
        },
    ];

    let menu = menu_bar_with_user_entries(&entries);
    let commands = menu.category("Commands").expect("Commands category");

    let run_tests = commands.item("Run tests").expect("Run tests entry");
    assert_eq!(run_tests.danger, DangerLevel::Safe);
    assert_eq!(
        run_tests.action.as_ref(),
        Some(&MenuAction::UserCommand {
            command: "cargo test".to_string(),
            confirm: false,
        })
    );

    let review_prompt = commands.item("Review prompt").expect("Review prompt entry");
    assert_eq!(review_prompt.danger, DangerLevel::Caution);
    assert_eq!(
        review_prompt.action.as_ref(),
        Some(&MenuAction::UserCommand {
            command: "printf review".to_string(),
            confirm: true,
        })
    );

    let deploy = commands
        .item("Deploy staging")
        .expect("Deploy staging entry");
    assert_eq!(deploy.danger, DangerLevel::Destructive);
    assert_eq!(
        deploy.action.as_ref(),
        Some(&MenuAction::UserCommand {
            command: "./deploy staging".to_string(),
            confirm: true,
        })
    );
}

#[test]
fn default_menu_bar_stays_built_in_only_without_config_entries() {
    let menu = default_menu_bar();
    let commands = menu.category("Commands").expect("Commands category");

    assert!(commands.item("Saved Commands").is_some());
    assert_eq!(commands.items.len(), 1);
}

#[test]
fn saved_prompts_render_as_distinct_non_executing_command_items() {
    let prompts = vec![SavedPrompt {
        name: "Review PR".to_string(),
        text: "Review this diff for correctness and missing tests.".to_string(),
    }];

    let menu = menu_bar_with_config_entries(&[], &prompts);
    let commands = menu.category("Commands").expect("Commands category");
    let prompt = commands
        .item("Prompt: Review PR")
        .expect("saved prompt menu item");

    assert_eq!(prompt.danger, DangerLevel::Safe);
    assert_eq!(prompt.palette_query.as_deref(), Some("prompt Review PR"));
    assert_eq!(
        prompt.action.as_ref(),
        Some(&MenuAction::SavedPrompt {
            text: "Review this diff for correctness and missing tests.".to_string()
        })
    );
}

#[test]
fn configured_commands_stay_above_saved_prompts_in_commands_menu() {
    let entries = vec![MenuEntry {
        label: "Run tests".to_string(),
        menu: "Commands".to_string(),
        command: "cargo test".to_string(),
        confirm: false,
        danger: MenuEntryDanger::Safe,
    }];
    let prompts = vec![SavedPrompt {
        name: "Review PR".to_string(),
        text: "Review this diff.".to_string(),
    }];

    let menu = menu_bar_with_config_entries(&entries, &prompts);
    let commands = menu.category("Commands").expect("Commands category");
    let labels: Vec<_> = commands
        .items
        .iter()
        .map(|item| item.label.as_str())
        .collect();

    assert_eq!(
        labels,
        vec!["Saved Commands", "Run tests", "Prompt: Review PR"]
    );
}
