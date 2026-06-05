use crate::{
    backend::SplitDirection,
    config::{MenuEntry, MenuEntryDanger, SavedPrompt},
    control::actions::Action,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuBar {
    pub categories: Vec<MenuCategory>,
}

impl MenuBar {
    pub fn category(&self, label: &str) -> Option<&MenuCategory> {
        self.categories
            .iter()
            .find(|category| category.label == label)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuCategory {
    pub label: &'static str,
    pub shortcut: Option<ShortcutHint>,
    pub items: Vec<MenuItem>,
}

impl MenuCategory {
    pub fn item(&self, label: &str) -> Option<&MenuItem> {
        self.items.iter().find(|item| item.label == label)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuItem {
    pub label: String,
    pub shortcut: Option<ShortcutHint>,
    pub palette_query: Option<String>,
    pub action: Option<MenuAction>,
    pub danger: DangerLevel,
    pub disabled_reason: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuAction {
    Control(Action),
    ConfirmThenControl(Action),
    PromptedControl {
        prompt: &'static str,
        action: Action,
    },
    Layout(&'static str),
    CommandPicker,
    SessionLobby,
    KillWorkspace,
    UserCommand {
        command: String,
        confirm: bool,
    },
    SavedPrompt {
        text: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShortcutHint {
    pub label: &'static str,
}

impl ShortcutHint {
    const fn new(label: &'static str) -> Self {
        Self { label }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DangerLevel {
    Safe,
    Caution,
    Destructive,
}

pub fn default_menu_bar() -> MenuBar {
    menu_bar_with_user_entries(&[])
}

pub fn menu_bar_with_user_entries(user_entries: &[MenuEntry]) -> MenuBar {
    menu_bar_with_config_entries(user_entries, &[])
}

pub fn menu_bar_with_config_entries(
    user_entries: &[MenuEntry],
    saved_prompts: &[SavedPrompt],
) -> MenuBar {
    MenuBar {
        categories: vec![
            session_menu(),
            pane_menu(),
            tabs_menu(),
            layout_menu(),
            commands_menu(user_entries, saved_prompts),
            help_menu(),
        ],
    }
}

fn session_menu() -> MenuCategory {
    MenuCategory {
        label: "Session",
        shortcut: Some(ShortcutHint::new("Alt+S")),
        items: vec![
            item(
                "Zellij Sessions...",
                None,
                Some("sessions"),
                Some(MenuAction::Control(Action::OpenNativeSessionManager)),
            ),
            item("New Session", None, Some("new session"), None),
            item(
                "Leave Running",
                Some("F10"),
                Some("detach"),
                Some(MenuAction::Control(Action::Detach)),
            ),
            item_with_danger(
                "Kill Session...",
                None,
                Some("kill session"),
                Some(MenuAction::KillWorkspace),
                DangerLevel::Destructive,
            ),
        ],
    }
}

fn pane_menu() -> MenuCategory {
    MenuCategory {
        label: "Pane",
        shortcut: Some(ShortcutHint::new("Alt+P")),
        items: vec![
            item(
                "New Shell",
                Some("F2"),
                Some("new shell"),
                Some(MenuAction::Control(Action::NewShell)),
            ),
            item(
                "Split Right",
                Some("F3"),
                Some("split right"),
                Some(MenuAction::Control(Action::Split(SplitDirection::Right))),
            ),
            item(
                "Split Down",
                Some("F4"),
                Some("split down"),
                Some(MenuAction::Control(Action::Split(SplitDirection::Down))),
            ),
            item(
                "Close Pane...",
                Some("F6"),
                Some("close pane"),
                Some(MenuAction::ConfirmThenControl(Action::ClosePane)),
            )
            .with_danger(DangerLevel::Destructive),
            item(
                "Rename Pane",
                Some("F5"),
                Some("rename pane"),
                Some(MenuAction::PromptedControl {
                    prompt: "Pane name",
                    action: Action::RenamePane(String::new()),
                }),
            ),
            item(
                "Zoom",
                Some("F8"),
                Some("zoom"),
                Some(MenuAction::Control(Action::ToggleZoom)),
            ),
            item(
                "Focus Next",
                Some("F7"),
                Some("focus next"),
                Some(MenuAction::Control(Action::FocusNextPane)),
            ),
        ],
    }
}

fn tabs_menu() -> MenuCategory {
    MenuCategory {
        label: "Tabs",
        shortcut: Some(ShortcutHint::new("Alt+T")),
        items: vec![
            item(
                "New Tab",
                None,
                Some("new tab"),
                Some(MenuAction::Control(Action::NewTab)),
            ),
            item(
                "Next Tab",
                None,
                Some("next tab"),
                Some(MenuAction::Control(Action::NextTab)),
            ),
            item(
                "Previous Tab",
                None,
                Some("previous tab"),
                Some(MenuAction::Control(Action::PreviousTab)),
            ),
            item(
                "Rename Tab",
                None,
                Some("rename tab"),
                Some(MenuAction::PromptedControl {
                    prompt: "Tab name",
                    action: Action::RenameTab(String::new()),
                }),
            ),
            item(
                "Close Tab...",
                None,
                Some("close tab"),
                Some(MenuAction::ConfirmThenControl(Action::CloseTab)),
            )
            .with_danger(DangerLevel::Destructive),
        ],
    }
}

fn layout_menu() -> MenuCategory {
    MenuCategory {
        label: "Layout",
        shortcut: Some(ShortcutHint::new("Alt+L")),
        items: vec![
            item(
                "Zellij Layouts...",
                None,
                Some("layouts"),
                Some(MenuAction::Control(Action::OpenNativeLayoutManager)),
            ),
            item(
                "Single / Reset",
                None,
                Some("layout reset"),
                Some(MenuAction::Layout("reset")),
            ),
            item(
                "2 Columns",
                Some("Alt+1"),
                Some("layout 2x1"),
                Some(MenuAction::Layout("2x1")),
            ),
            item(
                "2 Rows",
                Some("Alt+2"),
                Some("layout 1x2"),
                Some(MenuAction::Layout("1x2")),
            ),
            item(
                "2x2 Grid",
                Some("Alt+4"),
                Some("layout 2x2"),
                Some(MenuAction::Layout("2x2")),
            ),
            item(
                "Layout Help",
                Some("F9"),
                Some("layouts"),
                Some(MenuAction::Control(Action::OpenActions)),
            ),
        ],
    }
}

fn commands_menu(user_entries: &[MenuEntry], saved_prompts: &[SavedPrompt]) -> MenuCategory {
    let mut items = if user_entries.is_empty() && saved_prompts.is_empty() {
        vec![item_disabled(
            "No saved commands configured",
            "Add [[menu_entries]] or [[saved_prompts]] in config",
        )]
    } else {
        vec![item(
            "Saved Commands",
            None,
            Some("commands"),
            Some(MenuAction::CommandPicker),
        )]
    };
    items.extend(user_entries.iter().map(user_command_item));
    items.extend(saved_prompts.iter().map(saved_prompt_item));

    MenuCategory {
        label: "Commands",
        shortcut: Some(ShortcutHint::new("Alt+C")),
        items,
    }
}

fn item_disabled(label: &'static str, reason: &'static str) -> MenuItem {
    MenuItem {
        label: label.to_string(),
        shortcut: None,
        palette_query: None,
        action: None,
        danger: DangerLevel::Safe,
        disabled_reason: Some(reason),
    }
}

fn help_menu() -> MenuCategory {
    MenuCategory {
        label: "Help",
        shortcut: Some(ShortcutHint::new("Alt+H")),
        items: vec![item(
            "Help",
            Some("F1"),
            Some("help"),
            Some(MenuAction::Control(Action::Help)),
        )],
    }
}

fn item(
    label: &'static str,
    shortcut: Option<&'static str>,
    palette_query: Option<&'static str>,
    action: Option<MenuAction>,
) -> MenuItem {
    item_with_danger(label, shortcut, palette_query, action, DangerLevel::Safe)
}

fn item_with_danger(
    label: &'static str,
    shortcut: Option<&'static str>,
    palette_query: Option<&'static str>,
    action: Option<MenuAction>,
    danger: DangerLevel,
) -> MenuItem {
    MenuItem {
        label: label.to_string(),
        shortcut: shortcut.map(ShortcutHint::new),
        palette_query: palette_query.map(str::to_string),
        action,
        danger,
        disabled_reason: None,
    }
}

fn user_command_item(entry: &MenuEntry) -> MenuItem {
    MenuItem {
        label: entry.label.clone(),
        shortcut: None,
        palette_query: Some(entry.label.clone()),
        action: Some(MenuAction::UserCommand {
            command: entry.command.clone(),
            confirm: entry.confirm,
        }),
        danger: user_entry_danger(entry),
        disabled_reason: None,
    }
}

fn saved_prompt_item(prompt: &SavedPrompt) -> MenuItem {
    MenuItem {
        label: format!("Prompt: {}", prompt.name),
        shortcut: None,
        palette_query: Some(format!("prompt {}", prompt.name)),
        action: Some(MenuAction::SavedPrompt {
            text: prompt.text.clone(),
        }),
        danger: DangerLevel::Safe,
        disabled_reason: None,
    }
}

fn user_entry_danger(entry: &MenuEntry) -> DangerLevel {
    match entry.danger {
        MenuEntryDanger::Destructive => DangerLevel::Destructive,
        MenuEntryDanger::Safe if entry.confirm => DangerLevel::Caution,
        MenuEntryDanger::Safe => DangerLevel::Safe,
    }
}

impl MenuItem {
    fn with_danger(mut self, danger: DangerLevel) -> Self {
        self.danger = danger;
        self
    }
}
