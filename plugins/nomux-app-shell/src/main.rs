use std::collections::BTreeMap;
use zellij_tile::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Category {
    Session,
    Pane,
    Tabs,
    Layout,
    Commands,
    Help,
}

const CATEGORIES: [Category; 6] = [
    Category::Session,
    Category::Pane,
    Category::Tabs,
    Category::Layout,
    Category::Commands,
    Category::Help,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MenuAction {
    OpenNativeSessionManager,
    NewSession,
    Detach,
    KillSessionConfirm,
    NewPane,
    SplitRight,
    SplitDown,
    ClosePaneConfirm,
    FocusNext,
    Zoom,
    NewTab,
    NextTab,
    PrevTab,
    CloseTabConfirm,
    Layout2Columns,
    Layout2Rows,
    Layout2x2,
    LayoutReset,
    OpenNativeLayoutManager,
    CommandPaletteHint,
    Help,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct MenuItem {
    label: &'static str,
    key: &'static str,
    action: MenuAction,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Mode {
    #[default]
    Idle,
    MenuOpen,
    HintOpen,
    ConfirmClosePane,
    ConfirmCloseTab,
    ConfirmKillSession,
    SessionPicker,
    CommandPicker,
    ConfirmCommand,
}

#[derive(Debug, Default)]
struct NomuxAppShell {
    mode: Mode,
    category: usize,
    item: usize,
    debug: bool,
    status: String,
    last_event: String,
    session_rows: Vec<SessionRow>,
    selected_session: usize,
    command_rows: Vec<CommandRow>,
    selected_command: usize,
    workspace_name: Option<String>,
    tabs: Vec<AppTab>,
    active_tab_position: Option<usize>,
    pane_count: Option<usize>,
    active_pane_title: Option<String>,
    last_focused_terminal_pane_id: Option<u32>,
    zellij_mode: Option<String>,
    last_cols: usize,
    tab_refresh_in_flight: bool,
    tab_refresh_budget: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct AppTab {
    position: usize,
    name: String,
    active: bool,
}

const STATUS_ROW_X: usize = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
enum HotspotAction {
    GoToTab(usize),
    NewTab,
    SplitRight,
    SplitDown,
    PrevTab,
    NextTab,
    LeaveRunning,
    Help,
    OpenMenu,
    OpenTabManager,
    SessionActivate,
    SessionPrev,
    SessionNext,
    SessionNew,
    SessionRefresh,
    CloseTab,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Hotspot {
    start: usize,
    end: usize,
    action: HotspotAction,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct SessionRow {
    name: String,
    backend_session: String,
    state: String,
    layout: String,
    pane_summary: Option<String>,
    last_used: Option<String>,
    command: Vec<String>,
}

#[derive(Debug, serde::Deserialize)]
struct SessionJsonRow {
    display_name: String,
    backend_session: String,
    state: String,
    layout: String,
    pane_summary: Option<String>,
    last_used_at: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
struct ZellijTabJsonRow {
    position: usize,
    name: String,
    active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CommandRow {
    label: String,
    action: CommandAction,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct StyledSegment {
    text: String,
    x: usize,
    y: usize,
    selected: bool,
    accent: bool,
    dim: bool,
    danger: bool,
    fills_row: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum CommandAction {
    UserCommand { command: String, confirm: bool },
    SavedPrompt { text: String },
    Hint { text: String },
}

#[derive(Debug, serde::Deserialize)]
struct MenuExport {
    categories: Vec<MenuCategoryExport>,
}

#[derive(Debug, serde::Deserialize)]
struct MenuCategoryExport {
    label: String,
    items: Vec<MenuItemExport>,
}

#[derive(Debug, serde::Deserialize)]
struct MenuItemExport {
    label: String,
    action: Option<serde_json::Value>,
    plugin_release: Option<PluginReleaseExport>,
}

#[derive(Debug, serde::Deserialize)]
struct PluginReleaseExport {
    hint: Option<String>,
}

impl Category {
    fn label(self) -> &'static str {
        match self {
            Self::Session => "Session",
            Self::Pane => "Pane",
            Self::Tabs => "Tabs",
            Self::Layout => "Layout",
            Self::Commands => "Commands",
            Self::Help => "Help",
        }
    }

    fn items(self) -> &'static [MenuItem] {
        match self {
            Self::Session => &[
                MenuItem {
                    label: "Zellij Sessions...",
                    key: "",
                    action: MenuAction::OpenNativeSessionManager,
                },
                MenuItem {
                    label: "New Session",
                    key: "",
                    action: MenuAction::NewSession,
                },
                MenuItem {
                    label: "Leave running",
                    key: "F10",
                    action: MenuAction::Detach,
                },
                MenuItem {
                    label: "Kill session",
                    key: "",
                    action: MenuAction::KillSessionConfirm,
                },
            ],
            Self::Pane => &[
                MenuItem {
                    label: "New pane",
                    key: "F2",
                    action: MenuAction::NewPane,
                },
                MenuItem {
                    label: "Split right",
                    key: "F3",
                    action: MenuAction::SplitRight,
                },
                MenuItem {
                    label: "Split down",
                    key: "F4",
                    action: MenuAction::SplitDown,
                },
                MenuItem {
                    label: "Focus next",
                    key: "F7",
                    action: MenuAction::FocusNext,
                },
                MenuItem {
                    label: "Zoom",
                    key: "F8",
                    action: MenuAction::Zoom,
                },
                MenuItem {
                    label: "Close pane",
                    key: "F6",
                    action: MenuAction::ClosePaneConfirm,
                },
            ],
            Self::Tabs => &[
                MenuItem {
                    label: "New tab",
                    key: "",
                    action: MenuAction::NewTab,
                },
                MenuItem {
                    label: "Next tab",
                    key: "",
                    action: MenuAction::NextTab,
                },
                MenuItem {
                    label: "Previous tab",
                    key: "",
                    action: MenuAction::PrevTab,
                },
            ],
            Self::Layout => &[
                MenuItem {
                    label: "Zellij Layouts...",
                    key: "",
                    action: MenuAction::OpenNativeLayoutManager,
                },
                MenuItem {
                    label: "Single / reset",
                    key: "",
                    action: MenuAction::LayoutReset,
                },
                MenuItem {
                    label: "2 columns",
                    key: "",
                    action: MenuAction::Layout2Columns,
                },
                MenuItem {
                    label: "2 rows",
                    key: "",
                    action: MenuAction::Layout2Rows,
                },
                MenuItem {
                    label: "2x2 grid",
                    key: "",
                    action: MenuAction::Layout2x2,
                },
            ],
            Self::Commands => &[MenuItem {
                label: "No saved commands configured",
                key: "nomux action palette",
                action: MenuAction::CommandPaletteHint,
            }],
            Self::Help => &[MenuItem {
                label: "Help",
                key: "F1",
                action: MenuAction::Help,
            }],
        }
    }
}

impl ZellijPlugin for NomuxAppShell {
    fn load(&mut self, configuration: BTreeMap<String, String>) {
        self.debug = configuration
            .get("debug")
            .map(|value| matches!(value.as_str(), "1" | "true" | "yes" | "on"))
            .unwrap_or(false);
        self.workspace_name = configuration
            .get("workspace_name")
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());
        self.status = "Alt+M menu  arrows move  Enter select  Esc close  F10 detach".to_string();
        dispatch_request_permission(&[
            PermissionType::ReadApplicationState,
            PermissionType::OpenTerminalsOrPlugins,
            PermissionType::ChangeApplicationState,
            PermissionType::RunCommands,
            PermissionType::WriteToStdin,
        ]);
        dispatch_subscribe(&[
            EventType::Key,
            EventType::Mouse,
            EventType::RunCommandResult,
            EventType::TabUpdate,
            EventType::PaneUpdate,
            EventType::ModeUpdate,
        ]);
        self.tab_refresh_budget = 3;
        self.request_tab_refresh();
    }

    fn update(&mut self, event: Event) -> bool {
        self.last_event = format!("{event:?}");
        match event {
            Event::Key(key) => self.handle_key(&key),
            Event::Mouse(mouse) => self.handle_mouse(&mouse),
            Event::RunCommandResult(exit_code, stdout, stderr, context) => {
                self.handle_run_command_result(exit_code, stdout, stderr, context)
            }
            Event::TabUpdate(tabs) => {
                self.set_tabs(
                    tabs.into_iter()
                        .map(|tab| AppTab {
                            position: tab.position,
                            name: if tab.name.trim().is_empty() {
                                format!("Tab {}", tab.position + 1)
                            } else {
                                tab.name
                            },
                            active: tab.active,
                        })
                        .collect(),
                );
                true
            }
            Event::PaneUpdate(manifest) => {
                self.update_pane_state(manifest);
                if self.tabs.len() <= 1 {
                    self.tab_refresh_budget = self.tab_refresh_budget.max(1);
                    self.request_tab_refresh();
                }
                true
            }
            Event::ModeUpdate(mode) => {
                self.zellij_mode = Some(format!("{:?}", mode.mode));
                self.tab_refresh_budget = self.tab_refresh_budget.max(2);
                self.request_tab_refresh();
                true
            }
            _ => false,
        }
    }

    fn pipe(&mut self, pipe_message: PipeMessage) -> bool {
        self.last_event = format!("pipe:{:?}", pipe_message.name);
        if pipe_message.name == "nomux-open-menu" {
            self.mode = Mode::MenuOpen;
            self.category = 0;
            self.item = 0;
            self.status = "Menu open. Arrows move, Enter selects, Esc closes.".to_string();
            return true;
        }
        false
    }

    fn render(&mut self, rows: usize, cols: usize) {
        self.last_cols = cols;
        if self.tabs.len() <= 1 {
            self.request_tab_refresh();
        }
        render_styled_segments(self.styled_menu_bar_segments(cols));
        if rows > 1 {
            render_styled_segments(self.styled_second_row_segments(cols));
        }
        if rows > 2 {
            render_styled_segments(self.styled_third_row_segments(cols));
        }
        if self.debug && rows > 3 {
            print_text_with_coordinates(
                Text::new(fit_line(&format!("event: {}", self.last_event), cols)),
                0,
                3,
                Some(cols),
                Some(1),
            );
        }
    }
}

impl NomuxAppShell {
    fn handle_key(&mut self, key: &KeyWithModifier) -> bool {
        if key.is_cancel_key() {
            self.mode = Mode::Idle;
            self.status = "Alt+M menu  F1 help  F2 new  F3 split right  F4 split down  F10 detach"
                .to_string();
            return true;
        }

        if self.mode == Mode::ConfirmClosePane {
            if key.bare_key == BareKey::Enter {
                self.execute(MenuAction::ClosePaneConfirm);
                return true;
            }
            return false;
        }
        if self.mode == Mode::ConfirmCloseTab {
            if key.bare_key == BareKey::Enter {
                self.execute(MenuAction::CloseTabConfirm);
                return true;
            }
            return false;
        }
        if self.mode == Mode::ConfirmKillSession {
            if key.bare_key == BareKey::Enter {
                self.execute(MenuAction::KillSessionConfirm);
                return true;
            }
            return false;
        }

        if self.mode == Mode::ConfirmCommand {
            if key.bare_key == BareKey::Enter {
                self.run_selected_command_after_confirmation();
                return true;
            }
            return false;
        }

        if self.mode == Mode::SessionPicker {
            if key.bare_key == BareKey::Down || key.bare_key == BareKey::Right {
                self.move_session_selection(1);
                return true;
            }
            if key.bare_key == BareKey::Up || key.bare_key == BareKey::Left {
                self.move_session_selection(-1);
                return true;
            }
            if key.bare_key == BareKey::Enter {
                self.activate_selected_session();
                return true;
            }
        }

        if self.mode == Mode::CommandPicker {
            if key.bare_key == BareKey::Down || key.bare_key == BareKey::Right {
                self.move_command_selection(1);
                return true;
            }
            if key.bare_key == BareKey::Up || key.bare_key == BareKey::Left {
                self.move_command_selection(-1);
                return true;
            }
            if key.bare_key == BareKey::Enter {
                self.activate_selected_command();
                return true;
            }
        }

        if key.bare_key == BareKey::F(1) || key.is_key_with_alt_modifier(BareKey::Char('h')) {
            self.execute(MenuAction::Help);
            return true;
        }
        if key.bare_key == BareKey::F(10) {
            self.execute(MenuAction::Detach);
            return true;
        }
        if key.is_key_with_alt_modifier(BareKey::Char('m')) {
            self.mode = Mode::MenuOpen;
            return true;
        }
        if key.bare_key == BareKey::Right {
            self.mode = Mode::MenuOpen;
            self.category = (self.category + 1) % CATEGORIES.len();
            self.item = 0;
            return true;
        }
        if key.bare_key == BareKey::Left {
            self.mode = Mode::MenuOpen;
            self.category = self
                .category
                .checked_sub(1)
                .unwrap_or(CATEGORIES.len().saturating_sub(1));
            self.item = 0;
            return true;
        }
        if key.bare_key == BareKey::Down {
            self.mode = Mode::MenuOpen;
            self.item = (self.item + 1) % self.current_items().len();
            return true;
        }
        if key.bare_key == BareKey::Up {
            self.mode = Mode::MenuOpen;
            self.item = self
                .item
                .checked_sub(1)
                .unwrap_or(self.current_items().len().saturating_sub(1));
            return true;
        }
        if key.bare_key == BareKey::Enter {
            self.execute(self.current_items()[self.item].action);
            return true;
        }
        false
    }

    fn handle_mouse(&mut self, mouse: &Mouse) -> bool {
        let Mouse::LeftClick(line, column) = mouse else {
            return false;
        };
        let Some(line) = usize::try_from(*line).ok() else {
            return false;
        };

        let detail_row_click = line == 1 || line == 2;
        if detail_row_click && matches!(self.mode, Mode::Idle | Mode::HintOpen) {
            let cols = if self.last_cols == 0 {
                80
            } else {
                self.last_cols
            };
            let hotspots = self.detail_status_hotspots(cols);
            if let Some(hotspot) = hotspots
                .into_iter()
                .find(|hotspot| (hotspot.start..hotspot.end).contains(column))
            {
                self.execute_hotspot(hotspot.action);
                return true;
            }
            self.status = "Controls focused. Click an action again, or use F3/F4/F10.".to_string();
            return true;
        }
        if detail_row_click && self.mode == Mode::ConfirmClosePane {
            let prompt = self.confirmation_line("Close focused pane?", "Close pane");
            if within_label(&prompt, "[Cancel]", *column) {
                self.mode = Mode::Idle;
                self.status = "Close cancelled.".to_string();
                return true;
            }
            if within_label(&prompt, "[Close pane]", *column) {
                self.execute(MenuAction::ClosePaneConfirm);
                return true;
            }
        }
        if detail_row_click && self.mode == Mode::ConfirmCloseTab {
            let prompt = self.confirmation_line("Close current tab?", "Close tab");
            if within_label(&prompt, "[Cancel]", *column) {
                self.mode = Mode::Idle;
                self.status = "Close cancelled.".to_string();
                return true;
            }
            if within_label(&prompt, "[Close tab]", *column) {
                self.execute(MenuAction::CloseTabConfirm);
                return true;
            }
        }
        if detail_row_click && self.mode == Mode::ConfirmKillSession {
            let prompt = self.confirmation_line("Kill current session?", "Kill session");
            if within_label(&prompt, "[Cancel]", *column) {
                self.mode = Mode::Idle;
                self.status = "Kill cancelled.".to_string();
                return true;
            }
            if within_label(&prompt, "[Kill session]", *column) {
                self.execute(MenuAction::KillSessionConfirm);
                return true;
            }
        }
        if detail_row_click
            && self.mode == Mode::MenuOpen
            && CATEGORIES[self.category] == Category::Tabs
        {
            if let Some(hotspot) = self
                .tabs_menu_hotspots()
                .into_iter()
                .find(|hotspot| (hotspot.start..hotspot.end).contains(column))
            {
                self.execute_hotspot(hotspot.action);
                return true;
            }
        }
        if detail_row_click && self.mode == Mode::MenuOpen {
            if let Some(index) = item_at_column(self.current_items(), *column) {
                self.item = index;
                self.execute(self.current_items()[index].action);
                return true;
            }
        }
        if detail_row_click && self.mode == Mode::SessionPicker {
            if let Some(hotspot) = self
                .session_picker_hotspots()
                .into_iter()
                .find(|hotspot| (hotspot.start..hotspot.end).contains(column))
            {
                self.execute_hotspot(hotspot.action);
                return true;
            }
        }
        if detail_row_click && self.mode == Mode::CommandPicker {
            self.activate_selected_command();
            return true;
        }
        if line == 0 {
            let cols = if self.last_cols == 0 {
                80
            } else {
                self.last_cols
            };
            if let Some(hotspot) = self.tab_indicator_hotspot(cols) {
                if (hotspot.start..hotspot.end).contains(column) {
                    self.execute_hotspot(hotspot.action);
                    return true;
                }
            }
        }
        if line <= 1 {
            if let Some(index) = category_at_column(*column) {
                self.category = index;
                self.item = 0;
                self.mode = Mode::MenuOpen;
                return true;
            }
        }
        false
    }

    fn handle_run_command_result(
        &mut self,
        exit_code: Option<i32>,
        stdout: Vec<u8>,
        stderr: Vec<u8>,
        context: BTreeMap<String, String>,
    ) -> bool {
        match context.get("nomux").map(String::as_str) {
            Some(value) if value.starts_with("layout:") => {
                let shape = value.trim_start_matches("layout:");
                if exit_code == Some(0) {
                    self.hint(&format!("Layout changed to {shape}."));
                } else {
                    let message = String::from_utf8_lossy(&stderr);
                    self.hint(&format!("Layout change failed: {}", message.trim()));
                }
                true
            }
            Some("new-session-switch") => {
                if exit_code == Some(0) {
                    self.hint("New session opened.");
                } else {
                    let message = String::from_utf8_lossy(&stderr);
                    self.hint(&format!("Could not create session: {}", message.trim()));
                }
                true
            }
            Some("kill-workspace") => {
                if exit_code == Some(0) {
                    self.hint("Session kill command completed.");
                } else {
                    let message = String::from_utf8_lossy(&stderr);
                    self.hint(&format!("Could not kill session: {}", message.trim()));
                }
                true
            }
            Some("native-session-manager") => {
                if exit_code == Some(0) {
                    self.hint("Zellij session manager opened.");
                } else {
                    let message = String::from_utf8_lossy(&stderr);
                    self.hint(&format!(
                        "Could not open Zellij session manager: {}",
                        message.trim()
                    ));
                }
                true
            }
            Some("native-layout-manager") => {
                if exit_code == Some(0) {
                    self.hint("Zellij layout manager opened.");
                } else {
                    let message = String::from_utf8_lossy(&stderr);
                    self.hint(&format!(
                        "Could not open Zellij layout manager: {}",
                        message.trim()
                    ));
                }
                true
            }
            Some("new-tab") => {
                if exit_code == Some(0) {
                    self.hint("Opened a new NoMux tab.");
                    self.tab_refresh_budget = self.tab_refresh_budget.max(5);
                    self.request_tab_refresh();
                } else {
                    let message = String::from_utf8_lossy(&stderr);
                    self.hint(&format!("Could not open tab: {}", message.trim()));
                }
                true
            }
            Some("zellij-tabs") => self.handle_zellij_tabs_result(exit_code, stdout),
            Some("sessions") => self.handle_sessions_result(exit_code, stdout, stderr),
            Some("menu") => self.handle_menu_result(exit_code, stdout, stderr),
            Some("tab-manager") => {
                if exit_code == Some(0) {
                    self.hint("Tab manager opened.");
                    self.tab_refresh_budget = self.tab_refresh_budget.max(3);
                    self.request_tab_refresh();
                } else {
                    let message = String::from_utf8_lossy(&stderr);
                    self.hint(&format!("Could not open tab manager: {}", message.trim()));
                }
                true
            }
            _ => false,
        }
    }

    fn handle_sessions_result(
        &mut self,
        exit_code: Option<i32>,
        stdout: Vec<u8>,
        stderr: Vec<u8>,
    ) -> bool {
        if exit_code != Some(0) {
            let message = String::from_utf8_lossy(&stderr);
            self.hint(&format!("Could not load sessions: {}", message.trim()));
            return true;
        }
        let json = String::from_utf8_lossy(&stdout);
        match parse_session_rows(&json) {
            Ok(rows) if rows.is_empty() => {
                self.session_rows.clear();
                self.hint("No running or recent NoMux sessions found.");
            }
            Ok(rows) => {
                self.session_rows = rows;
                self.selected_session = 0;
                self.mode = Mode::SessionPicker;
                self.status =
                    "Sessions loaded. Arrows choose, Enter switches, Esc closes.".to_string();
            }
            Err(err) => self.hint(&format!("Could not parse sessions: {err}")),
        }
        true
    }

    fn handle_zellij_tabs_result(&mut self, exit_code: Option<i32>, stdout: Vec<u8>) -> bool {
        self.tab_refresh_in_flight = false;
        if exit_code != Some(0) {
            return true;
        }
        let json = String::from_utf8_lossy(&stdout);
        if let Ok(tabs) = parse_zellij_tabs(&json) {
            if !tabs.is_empty() {
                self.set_tabs(tabs);
            }
        }
        true
    }

    fn set_tabs(&mut self, tabs: Vec<AppTab>) {
        self.tabs = tabs;
        self.active_tab_position = self
            .tabs
            .iter()
            .find(|tab| tab.active)
            .map(|tab| tab.position);
    }

    fn handle_menu_result(
        &mut self,
        exit_code: Option<i32>,
        stdout: Vec<u8>,
        stderr: Vec<u8>,
    ) -> bool {
        if exit_code != Some(0) {
            let message = String::from_utf8_lossy(&stderr);
            self.hint(&format!("Could not load commands: {}", message.trim()));
            return true;
        }
        let json = String::from_utf8_lossy(&stdout);
        match parse_command_rows(&json) {
            Ok(rows) if rows.is_empty() => {
                self.command_rows.clear();
                self.hint("No saved commands configured.");
            }
            Ok(rows) => {
                self.command_rows = rows;
                self.selected_command = 0;
                self.mode = Mode::CommandPicker;
                self.status =
                    "Commands loaded. Arrows choose, Enter runs/inserts, Esc closes.".to_string();
            }
            Err(err) => self.hint(&format!("Could not parse commands: {err}")),
        }
        true
    }

    fn execute(&mut self, action: MenuAction) {
        match action {
            MenuAction::OpenNativeSessionManager => self.open_native_session_manager(),
            MenuAction::NewSession => {
                let mut context = BTreeMap::new();
                context.insert("nomux".to_string(), "new-session-switch".to_string());
                dispatch_run_command(&["nomux", "new", "--switch"], context);
                self.hint("Starting and switching to a new session.");
            }
            MenuAction::Detach => {
                dispatch_detach();
                self.hint("Left session running. Reopen with `nomux`.");
            }
            MenuAction::KillSessionConfirm if self.mode != Mode::ConfirmKillSession => {
                self.mode = Mode::ConfirmKillSession;
                self.status = self.confirmation_line("Kill current session?", "Kill session");
            }
            MenuAction::KillSessionConfirm => self.kill_current_session(),
            MenuAction::NewPane => self.new_pane_near_terminal(),
            MenuAction::SplitRight => self.split_pane("right", "F3"),
            MenuAction::SplitDown => self.split_pane("down", "F4"),
            MenuAction::ClosePaneConfirm if self.mode != Mode::ConfirmClosePane => {
                self.mode = Mode::ConfirmClosePane;
                self.status = self.confirmation_line("Close focused pane?", "Close pane");
            }
            MenuAction::ClosePaneConfirm => {
                dispatch_close_focus();
                self.hint("Close pane dispatched.");
            }
            MenuAction::FocusNext => {
                dispatch_focus_next();
                self.hint("Moved focus to the next pane.");
            }
            MenuAction::Zoom => {
                dispatch_zoom();
                self.hint("Toggled zoom for the focused pane.");
            }
            MenuAction::NewTab => {
                let command = self.nomux_action_command(&["new-tab"]);
                let mut context = BTreeMap::new();
                context.insert("nomux".to_string(), "new-tab".to_string());
                dispatch_run_command_owned(&command, context);
                self.hint("Opening a new NoMux tab.");
            }
            MenuAction::NextTab => {
                dispatch_next_tab();
                self.tab_refresh_budget = self.tab_refresh_budget.max(3);
                self.request_tab_refresh();
                self.hint("Moved to next tab.");
            }
            MenuAction::PrevTab => {
                dispatch_prev_tab();
                self.tab_refresh_budget = self.tab_refresh_budget.max(3);
                self.request_tab_refresh();
                self.hint("Moved to previous tab.");
            }
            MenuAction::CloseTabConfirm if self.mode != Mode::ConfirmCloseTab => {
                self.mode = Mode::ConfirmCloseTab;
                self.status = self.confirmation_line("Close current tab?", "Close tab");
            }
            MenuAction::CloseTabConfirm => {
                if let Some(position) = self.active_tab_position {
                    dispatch_close_tab(position);
                    self.tab_refresh_budget = self.tab_refresh_budget.max(3);
                    self.request_tab_refresh();
                    self.hint("Close tab dispatched.");
                } else {
                    self.hint("No active tab known.");
                }
            }
            MenuAction::Layout2Columns => self.apply_layout("2x1", "2 columns"),
            MenuAction::Layout2Rows => self.apply_layout("1x2", "2 rows"),
            MenuAction::Layout2x2 => self.apply_layout("2x2", "2x2 grid"),
            MenuAction::LayoutReset => self.apply_layout("reset", "reset"),
            MenuAction::OpenNativeLayoutManager => self.open_native_layout_manager(),
            MenuAction::CommandPaletteHint => self.load_commands(),
            MenuAction::Help => {
                let help = self.contextual_help_text();
                self.hint(&help);
            }
        }
    }

    fn hint(&mut self, message: &str) {
        self.mode = Mode::HintOpen;
        self.status = message.to_string();
    }

    fn load_sessions(&mut self) {
        self.mode = Mode::SessionPicker;
        self.session_rows.clear();
        self.selected_session = 0;
        self.status = "Loading sessions...".to_string();
        let mut context = BTreeMap::new();
        context.insert("nomux".to_string(), "sessions".to_string());
        dispatch_run_command(&["nomux", "sessions", "--json"], context);
    }

    fn open_native_session_manager(&mut self) {
        let command = native_session_manager_command();

        let mut context = BTreeMap::new();
        context.insert("nomux".to_string(), "native-session-manager".to_string());
        dispatch_run_command_owned(&command, context);
        self.mode = Mode::HintOpen;
        self.status = "Opening Zellij session manager.".to_string();
    }

    fn open_native_layout_manager(&mut self) {
        let command = native_layout_manager_command();

        let mut context = BTreeMap::new();
        context.insert("nomux".to_string(), "native-layout-manager".to_string());
        dispatch_run_command_owned(&command, context);
        self.mode = Mode::HintOpen;
        self.status = "Opening Zellij layout manager.".to_string();
    }

    fn tab_manager_command(&self) -> Vec<String> {
        vec![
            "zellij".to_string(),
            "action".to_string(),
            "new-pane".to_string(),
            "--floating".to_string(),
            "--close-on-exit".to_string(),
            "--width".to_string(),
            "64%".to_string(),
            "--height".to_string(),
            "45%".to_string(),
            "--name".to_string(),
            "NoMux Tabs".to_string(),
            "--".to_string(),
            "nomux".to_string(),
            "tabs".to_string(),
            "--interactive".to_string(),
        ]
    }

    fn open_tab_manager(&mut self) {
        let command = self.tab_manager_command();
        let mut context = BTreeMap::new();
        context.insert("nomux".to_string(), "tab-manager".to_string());
        dispatch_run_command_owned(&command, context);
        self.hint("Opening tab manager.");
    }

    fn request_tab_refresh(&mut self) {
        if self.tab_refresh_in_flight || self.tab_refresh_budget == 0 {
            return;
        }
        self.tab_refresh_budget = self.tab_refresh_budget.saturating_sub(1);
        self.tab_refresh_in_flight = true;
        let mut context = BTreeMap::new();
        context.insert("nomux".to_string(), "zellij-tabs".to_string());
        dispatch_run_command(&["zellij", "action", "list-tabs", "--json"], context);
    }

    fn load_commands(&mut self) {
        self.mode = Mode::CommandPicker;
        self.command_rows.clear();
        self.selected_command = 0;
        self.status = "Loading commands...".to_string();
        let mut context = BTreeMap::new();
        context.insert("nomux".to_string(), "menu".to_string());
        dispatch_run_command(
            &["nomux", "action", "menu", "--json", "--plugin-release"],
            context,
        );
    }

    fn apply_layout(&mut self, shape: &str, label: &str) {
        let mut context = BTreeMap::new();
        context.insert("nomux".to_string(), format!("layout:{shape}"));
        let command = self.nomux_action_command(&["layout", shape]);
        dispatch_run_command_owned(&command, context);
        self.hint(&format!("Applying layout {label}."));
    }

    fn execute_hotspot(&mut self, action: HotspotAction) {
        match action {
            HotspotAction::GoToTab(position) => {
                dispatch_go_to_tab(position);
                self.tab_refresh_budget = self.tab_refresh_budget.max(3);
                self.request_tab_refresh();
                self.hint(&format!("Switching to tab {}.", position + 1));
            }
            HotspotAction::NewTab => self.execute(MenuAction::NewTab),
            HotspotAction::SplitRight => self.split_pane("right", "F3"),
            HotspotAction::SplitDown => self.split_pane("down", "F4"),
            HotspotAction::PrevTab => self.execute(MenuAction::PrevTab),
            HotspotAction::NextTab => self.execute(MenuAction::NextTab),
            HotspotAction::LeaveRunning => self.execute(MenuAction::Detach),
            HotspotAction::Help => self.execute(MenuAction::Help),
            HotspotAction::OpenMenu => {
                self.mode = Mode::MenuOpen;
                self.category = 0;
                self.item = 0;
                self.status = "Menu open. Arrows move, Enter selects, Esc closes.".to_string();
            }
            HotspotAction::OpenTabManager => self.open_tab_manager(),
            HotspotAction::SessionActivate => self.activate_selected_session(),
            HotspotAction::SessionPrev => self.move_session_selection(-1),
            HotspotAction::SessionNext => self.move_session_selection(1),
            HotspotAction::SessionNew => self.execute(MenuAction::NewSession),
            HotspotAction::SessionRefresh => self.load_sessions(),
            HotspotAction::CloseTab => self.execute(MenuAction::CloseTabConfirm),
        }
    }

    fn update_pane_state(&mut self, manifest: PaneManifest) {
        let tab_position = self.active_tab_position.unwrap_or(0);
        let panes = manifest
            .panes
            .get(&tab_position)
            .cloned()
            .unwrap_or_default();
        let terminal_panes: Vec<_> = panes
            .iter()
            .filter(|pane| !pane.is_plugin && !pane.is_suppressed)
            .collect();
        self.pane_count = Some(terminal_panes.len());
        self.active_pane_title = terminal_panes
            .iter()
            .find(|pane| pane.is_focused)
            .map(|pane| pane.title.clone())
            .filter(|title| !title.trim().is_empty());
        if let Some(pane) = terminal_panes.iter().find(|pane| pane.is_focused) {
            self.last_focused_terminal_pane_id = Some(pane.id);
        }
    }

    fn split_pane(&mut self, direction: &'static str, shortcut: &'static str) {
        let Some(pane_id) = self.last_focused_terminal_pane_id else {
            let label = if direction == "right" {
                "Split right"
            } else {
                "Split down"
            };
            self.hint(&format!(
                "Click a terminal pane first, then choose {label}. Keyboard fallback: {shortcut}."
            ));
            return;
        };
        let target = self
            .active_pane_title
            .as_deref()
            .filter(|title| !title.trim().is_empty())
            .unwrap_or("focused terminal");
        let label = if direction == "right" {
            "Split right"
        } else {
            "Split down"
        };
        dispatch_split(pane_id, direction);
        self.hint(&format!("{label}: {target} -> new pane."));
    }

    fn new_pane_near_terminal(&mut self) {
        let Some(pane_id) = self.last_focused_terminal_pane_id else {
            self.hint("Click a terminal pane first, then choose New pane.");
            return;
        };
        dispatch_split(pane_id, "right");
        self.hint(&format!(
            "Opening a new pane next to terminal pane {pane_id}."
        ));
    }

    fn kill_current_session(&mut self) {
        let Some(workspace) = self.workspace_name.clone() else {
            self.hint("No NoMux session name is configured.");
            return;
        };
        let mut context = BTreeMap::new();
        context.insert("nomux".to_string(), "kill-workspace".to_string());
        dispatch_run_command_owned(
            &[
                "nomux".to_string(),
                "kill".to_string(),
                workspace.clone(),
                "--yes".to_string(),
            ],
            context,
        );
        self.hint(&format!("Killing session {workspace}."));
    }

    fn move_session_selection(&mut self, delta: isize) {
        if self.session_rows.is_empty() {
            return;
        }
        let len = self.session_rows.len() as isize;
        let next = (self.selected_session as isize + delta).rem_euclid(len);
        self.selected_session = next as usize;
    }

    fn activate_selected_session(&mut self) {
        let Some(row) = self.session_rows.get(self.selected_session).cloned() else {
            self.hint("No session selected.");
            return;
        };
        if matches!(row.state.as_str(), "running" | "exited" | "unmanaged") {
            dispatch_switch_session(&row.backend_session);
            self.hint(&format!(
                "Switching to {}. CLI fallback: {}",
                row.name,
                row.command.join(" ")
            ));
        } else {
            self.hint(&format!(
                "Clean up stale workspace: {}",
                row.command.join(" ")
            ));
        }
    }

    fn session_picker_line(&self) -> String {
        if self.session_rows.is_empty() {
            return "Workspaces: none found  [New]  [Refresh]  Esc close".to_string();
        }
        let row = &self.session_rows[self.selected_session];
        let detail = row
            .pane_summary
            .as_deref()
            .or(row.last_used.as_deref())
            .unwrap_or("no details");
        let primary = if matches!(row.state.as_str(), "running" | "exited" | "unmanaged") {
            "Switch"
        } else {
            "Clean up"
        };
        fit_line(
            &format!(
                "Workspaces {}/{} {} {} {} [{}] [Prev][Next][New][Refresh]",
                self.selected_session + 1,
                self.session_rows.len(),
                row.name,
                row.state,
                detail,
                primary
            ),
            self.last_cols.max(80),
        )
    }

    fn session_picker_hotspots(&self) -> Vec<Hotspot> {
        let line = self.session_picker_line();
        let mut hotspots = Vec::new();
        for (label, action) in [
            ("[Switch]", HotspotAction::SessionActivate),
            ("[Clean up]", HotspotAction::SessionActivate),
            ("[Prev]", HotspotAction::SessionPrev),
            ("[Next]", HotspotAction::SessionNext),
            ("[New]", HotspotAction::SessionNew),
            ("[Refresh]", HotspotAction::SessionRefresh),
        ] {
            if let Some(start) = line.find(label) {
                hotspots.push(Hotspot {
                    start: STATUS_ROW_X + start,
                    end: STATUS_ROW_X + start + label.chars().count(),
                    action,
                });
            }
        }
        hotspots
    }

    fn move_command_selection(&mut self, delta: isize) {
        if self.command_rows.is_empty() {
            return;
        }
        let len = self.command_rows.len() as isize;
        let next = (self.selected_command as isize + delta).rem_euclid(len);
        self.selected_command = next as usize;
    }

    fn activate_selected_command(&mut self) {
        let Some(row) = self.command_rows.get(self.selected_command).cloned() else {
            self.hint("No command selected.");
            return;
        };
        match row.action {
            CommandAction::UserCommand {
                command,
                confirm: true,
            } => {
                self.mode = Mode::ConfirmCommand;
                self.status = format!("Run {}? Enter confirms, Esc cancels", row.label);
                self.command_rows[self.selected_command].action = CommandAction::UserCommand {
                    command,
                    confirm: false,
                };
            }
            CommandAction::UserCommand { command, .. } => {
                dispatch_user_command(&command);
                self.hint(&format!("Running {} in a new command pane.", row.label));
            }
            CommandAction::SavedPrompt { text } => {
                dispatch_write_chars(&text);
                self.hint(&format!("Inserted prompt: {}", row.label));
            }
            CommandAction::Hint { text } => self.hint(&text),
        }
    }

    fn run_selected_command_after_confirmation(&mut self) {
        self.activate_selected_command();
    }

    fn command_picker_line(&self) -> String {
        if self.command_rows.is_empty() {
            return self.status.clone();
        }
        let row = &self.command_rows[self.selected_command];
        let suffix = match &row.action {
            CommandAction::UserCommand { confirm: true, .. } => "confirm",
            CommandAction::UserCommand { .. } => "run",
            CommandAction::SavedPrompt { .. } => "insert",
            CommandAction::Hint { .. } => "hint",
        };
        format!(
            "Commands {}/{}: [{}] {}  Enter {}  Esc close",
            self.selected_command + 1,
            self.command_rows.len(),
            row.label,
            suffix,
            suffix
        )
    }

    fn current_items(&self) -> &'static [MenuItem] {
        CATEGORIES[self.category].items()
    }

    fn nomux_action_command(&self, action_args: &[&str]) -> Vec<String> {
        let mut command = vec!["nomux".to_string(), "action".to_string()];
        if let Some(workspace) = self.workspace_name.as_deref() {
            command.push("--workspace".to_string());
            command.push(workspace.to_string());
        }
        command.extend(action_args.iter().map(|arg| (*arg).to_string()));
        command
    }

    fn detail_status_text(&self, cols: usize) -> String {
        let actions = "Menu Alt+M Leave F10 + Tab Split > Split v Layout";
        let context = self.status_context_text();
        let mut parts = vec![actions.to_string()];
        if !context.trim().is_empty() {
            parts.push(context);
        }
        fit_line(&parts.join(" | "), cols)
    }

    fn status_context_text(&self) -> String {
        let mut parts = Vec::new();
        if self.status.starts_with("Controls focused.") {
            parts.push("Controls focused. Click again or use F3/F4/F10.".to_string());
        }
        parts.push(self.pane_summary_text());
        if let Some(workspace) = self.workspace_name.as_deref() {
            parts.push(workspace.to_string());
        }
        if let Some(mode) = self
            .zellij_mode
            .as_deref()
            .filter(|mode| *mode != "Normal" && *mode != "Locked")
        {
            parts.push(format!("mode: {mode}"));
        }
        parts.join(" | ")
    }

    fn pane_summary_text(&self) -> String {
        match (self.pane_count, self.active_pane_title.as_deref()) {
            (Some(count), Some(title)) => format!("{count} panes: {title}"),
            (Some(1), None) => "1 pane".to_string(),
            (Some(count), None) => format!("{count} panes"),
            (None, _) => "panes unknown".to_string(),
        }
    }

    fn tab_indicator_text(&self, cols: usize) -> Option<String> {
        if self.tabs.is_empty() {
            return None;
        }
        let active = self
            .tabs
            .iter()
            .find(|tab| tab.active)
            .or_else(|| {
                self.active_tab_position
                    .and_then(|position| self.tabs.iter().find(|tab| tab.position == position))
            })
            .unwrap_or(&self.tabs[0]);
        let prefix = format!("Tab {}/{}", active.position + 1, self.tabs.len());
        let full = format!("{prefix} {}", short_tab_name(&active.name));
        let available = cols.saturating_sub(2);
        if full.chars().count() <= available {
            Some(full)
        } else if prefix.chars().count() <= available {
            Some(prefix)
        } else {
            None
        }
    }

    #[cfg(test)]
    fn tab_strip_text(&self, cols: usize) -> String {
        let mut pieces = Vec::new();
        for tab in &self.tabs {
            let label = short_tab_name(&tab.name);
            if tab.active {
                pieces.push(format!("[{} {}]", tab.position + 1, label));
            } else {
                pieces.push(format!("{} {}", tab.position + 1, label));
            }
        }
        let full = pieces.join("  ");
        if full.chars().count() <= cols.saturating_sub(35) {
            full
        } else if let Some(tab) = self.tabs.iter().find(|tab| tab.active) {
            format!(
                "[{} {}]  ... {} total",
                tab.position + 1,
                short_tab_name(&tab.name),
                self.tabs.len()
            )
        } else {
            format!("{} tabs", self.tabs.len())
        }
    }

    fn detail_status_hotspots(&self, cols: usize) -> Vec<Hotspot> {
        let line = self.detail_status_text(cols);
        let mut hotspots = Vec::new();
        for (label, action) in [
            ("+ Tab", HotspotAction::NewTab),
            ("Split >", HotspotAction::SplitRight),
            ("Split v", HotspotAction::SplitDown),
            ("Prev", HotspotAction::PrevTab),
            ("Next", HotspotAction::NextTab),
            ("Leave F10", HotspotAction::LeaveRunning),
            ("Help F1", HotspotAction::Help),
            ("Menu Alt+M", HotspotAction::OpenMenu),
        ] {
            if let Some(start) = line.find(label) {
                let start = STATUS_ROW_X + start;
                hotspots.push(Hotspot {
                    start,
                    end: start + label.chars().count(),
                    action,
                });
            }
        }
        hotspots
    }

    fn tab_indicator_hotspot(&self, cols: usize) -> Option<Hotspot> {
        let indicator = self.tab_indicator_text(cols)?;
        let segment = self
            .styled_menu_bar_segments(cols)
            .into_iter()
            .find(|segment| segment.text.contains(&indicator))?;
        Some(Hotspot {
            start: segment.x,
            end: segment.x + indicator.chars().count(),
            action: HotspotAction::OpenTabManager,
        })
    }

    fn tabs_items_line(&self) -> String {
        let mut parts = self
            .tabs
            .iter()
            .map(|tab| {
                let label = short_tab_name(&tab.name);
                if tab.active {
                    format!("[{} {}]", tab.position + 1, label)
                } else {
                    format!("{} {}", tab.position + 1, label)
                }
            })
            .collect::<Vec<_>>();
        parts.extend([
            "+ New".to_string(),
            "Close...".to_string(),
            "Prev".to_string(),
            "Next".to_string(),
        ]);
        parts.join("  |  ")
    }

    fn tabs_menu_hotspots(&self) -> Vec<Hotspot> {
        let line = self.tabs_items_line();
        let mut hotspots = Vec::new();
        for tab in &self.tabs {
            let label = if tab.active {
                format!("[{} {}]", tab.position + 1, short_tab_name(&tab.name))
            } else {
                format!("{} {}", tab.position + 1, short_tab_name(&tab.name))
            };
            if let Some(start) = line.find(&label) {
                hotspots.push(Hotspot {
                    start: STATUS_ROW_X + start,
                    end: STATUS_ROW_X + start + label.chars().count(),
                    action: HotspotAction::GoToTab(tab.position),
                });
            }
        }
        for (label, action) in [
            ("+ New", HotspotAction::NewTab),
            ("Close...", HotspotAction::CloseTab),
            ("Prev", HotspotAction::PrevTab),
            ("Next", HotspotAction::NextTab),
        ] {
            if let Some(start) = line.find(label) {
                hotspots.push(Hotspot {
                    start: STATUS_ROW_X + start,
                    end: STATUS_ROW_X + start + label.chars().count(),
                    action,
                });
            }
        }
        hotspots
    }

    fn confirmation_line(&self, prompt: &str, destructive_label: &str) -> String {
        format!("{prompt}  [Cancel]  [{destructive_label}]  Enter confirms, Esc cancels")
    }

    fn contextual_help_text(&self) -> String {
        if self.tabs.len() > 1 {
            "Tab indicator shows the active tab. Open Tabs for switching. + Tab opens a tab. Leave F10 keeps the session running.".to_string()
        } else if self.mode == Mode::MenuOpen {
            "Arrows move. Enter selects. Esc closes menu. Click menu items when focused."
                .to_string()
        } else {
            "Menu Alt+M. Tab indicator shows current tab when known. Layout has single/reset, 2 columns, 2 rows, and 2x2. Leave F10 keeps work running.".to_string()
        }
    }

    fn styled_menu_bar_segments(&self, cols: usize) -> Vec<StyledSegment> {
        let mut segments = vec![StyledSegment::fill(0, cols)];
        let mut x = push_segment(&mut segments, 1, 0, "NoMux", |segment| {
            segment.accent = true;
        });
        x += 2;
        for (index, category) in CATEGORIES.iter().enumerate() {
            let selected = self.mode == Mode::MenuOpen && index == self.category;
            let text = if selected {
                format!(" {} ", category.label().to_ascii_uppercase())
            } else {
                format!(" {} ", category.label())
            };
            x = push_segment(&mut segments, x, 0, &text, |segment| {
                segment.selected = selected;
                segment.accent = selected;
                segment.dim = !selected && self.mode == Mode::MenuOpen;
            }) + 1;
        }
        let menu_end = x;
        if let Some(indicator) = self.tab_indicator_text(cols) {
            let width = indicator.chars().count();
            let start = cols.saturating_sub(width + 1);
            if start > menu_end + 1 {
                push_segment(&mut segments, start, 0, &indicator, |segment| {
                    segment.accent = true;
                });
            }
        }
        truncate_segments(segments, cols)
    }

    fn styled_second_row_segments(&self, cols: usize) -> Vec<StyledSegment> {
        self.styled_detail_row_segments(cols, 1)
    }

    fn styled_third_row_segments(&self, cols: usize) -> Vec<StyledSegment> {
        vec![StyledSegment::fill(2, cols)]
    }

    fn styled_detail_row_segments(&self, cols: usize, row: usize) -> Vec<StyledSegment> {
        let mut segments = vec![StyledSegment::fill(row, cols)];
        match self.mode {
            Mode::MenuOpen => self.push_styled_items_line(&mut segments, row),
            Mode::ConfirmClosePane => {
                let text = self.confirmation_line("Close focused pane?", "Close pane");
                push_segment(&mut segments, 1, row, &text, |segment| {
                    segment.danger = true;
                });
            }
            Mode::ConfirmCloseTab => {
                let text = self.confirmation_line("Close current tab?", "Close tab");
                push_segment(&mut segments, 1, row, &text, |segment| {
                    segment.danger = true;
                });
            }
            Mode::ConfirmKillSession => {
                let text = self.confirmation_line("Kill current session?", "Kill session");
                push_segment(&mut segments, 1, row, &text, |segment| {
                    segment.danger = true;
                });
            }
            Mode::SessionPicker => {
                push_segment(
                    &mut segments,
                    1,
                    row,
                    &self.session_picker_line(),
                    |segment| {
                        segment.accent = true;
                    },
                );
            }
            Mode::CommandPicker => {
                push_segment(
                    &mut segments,
                    1,
                    row,
                    &self.command_picker_line(),
                    |segment| {
                        segment.accent = true;
                    },
                );
            }
            Mode::ConfirmCommand => {
                push_segment(&mut segments, 1, row, "Run command?", |segment| {
                    segment.danger = true;
                });
                push_segment(
                    &mut segments,
                    15,
                    row,
                    "Enter confirms, Esc cancels",
                    |segment| {
                        segment.dim = true;
                    },
                );
            }
            Mode::Idle | Mode::HintOpen => {
                let text = if self.mode == Mode::Idle {
                    self.detail_status_text(cols)
                } else {
                    self.status.clone()
                };
                if !text.is_empty() {
                    push_segment(&mut segments, 1, row, &text, |segment| {
                        segment.accent = matches!(self.mode, Mode::HintOpen);
                    });
                }
            }
        }
        truncate_segments(segments, cols)
    }

    fn push_styled_items_line(&self, segments: &mut Vec<StyledSegment>, row: usize) {
        if CATEGORIES[self.category] == Category::Tabs && !self.tabs.is_empty() {
            let text = self.tabs_items_line();
            push_segment(segments, 1, row, &text, |segment| {
                segment.accent = true;
            });
            return;
        }
        let mut x = 1;
        for (index, item) in self.current_items().iter().enumerate() {
            let selected = index == self.item;
            x = push_segment(segments, x, row, item.label, |segment| {
                segment.selected = selected;
                segment.accent = selected;
                segment.danger = matches!(
                    item.action,
                    MenuAction::ClosePaneConfirm
                        | MenuAction::CloseTabConfirm
                        | MenuAction::KillSessionConfirm
                );
                segment.dim = !selected;
            });
            if !item.key.is_empty() {
                x = push_segment(segments, x + 1, row, item.key, |segment| {
                    segment.dim = true;
                });
            }
            x += 3;
            if index + 1 < self.current_items().len() {
                x = push_segment(segments, x, row, "|", |segment| {
                    segment.dim = true;
                }) + 3;
            }
        }
    }

    #[cfg(test)]
    fn menu_bar(&self) -> String {
        let mut parts = vec!["NoMux".to_string()];
        for (index, category) in CATEGORIES.iter().enumerate() {
            if self.mode == Mode::MenuOpen && index == self.category {
                parts.push(format!("[{}]", category.label()));
            } else {
                parts.push(category.label().to_string());
            }
        }
        parts.join("  ")
    }

    #[cfg(test)]
    fn items_line(&self) -> String {
        if CATEGORIES[self.category] == Category::Tabs && !self.tabs.is_empty() {
            return self.tabs_items_line();
        }
        self.current_items()
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let key = if item.key.is_empty() {
                    "".to_string()
                } else {
                    format!(" {}", item.key)
                };
                if index == self.item {
                    format!("[{}{}]", item.label, key)
                } else {
                    format!("{}{}", item.label, key)
                }
            })
            .collect::<Vec<_>>()
            .join("  |  ")
    }
}

impl StyledSegment {
    fn fill(y: usize, cols: usize) -> Self {
        Self {
            text: " ".repeat(cols),
            x: 0,
            y,
            selected: false,
            accent: false,
            dim: false,
            danger: false,
            fills_row: true,
        }
    }

    fn text(text: &str, x: usize, y: usize) -> Self {
        Self {
            text: text.to_string(),
            x,
            y,
            selected: false,
            accent: false,
            dim: false,
            danger: false,
            fills_row: false,
        }
    }

    fn to_text(&self) -> Text {
        let mut text = Text::new(&self.text).opaque();
        if self.selected {
            text = text.selected();
        }
        if self.danger {
            text = text.error_color_all();
        } else if self.accent {
            text = text.success_color_all();
        }
        if self.dim {
            text = text.dim_all();
        }
        text
    }
}

fn push_segment(
    segments: &mut Vec<StyledSegment>,
    x: usize,
    y: usize,
    text: &str,
    style: impl FnOnce(&mut StyledSegment),
) -> usize {
    let mut segment = StyledSegment::text(text, x, y);
    style(&mut segment);
    let next = x + segment.text.chars().count();
    segments.push(segment);
    next
}

fn truncate_segments(mut segments: Vec<StyledSegment>, cols: usize) -> Vec<StyledSegment> {
    for segment in &mut segments {
        if segment.x >= cols {
            segment.text.clear();
            continue;
        }
        let available = cols - segment.x;
        if segment.text.chars().count() > available {
            segment.text = segment.text.chars().take(available).collect();
        }
    }
    segments
        .into_iter()
        .filter(|segment| !segment.text.is_empty())
        .collect()
}

fn render_styled_segments(segments: Vec<StyledSegment>) {
    for segment in segments {
        print_text_with_coordinates(
            segment.to_text(),
            segment.x,
            segment.y,
            Some(segment.text.chars().count()),
            Some(1),
        );
    }
}

fn parse_session_rows(json: &str) -> Result<Vec<SessionRow>, String> {
    let rows: Vec<SessionJsonRow> =
        serde_json::from_str(json).map_err(|err| format!("invalid sessions JSON: {err}"))?;
    Ok(rows.into_iter().map(SessionRow::from).collect())
}

fn parse_zellij_tabs(json: &str) -> Result<Vec<AppTab>, String> {
    let rows: Vec<ZellijTabJsonRow> =
        serde_json::from_str(json).map_err(|err| format!("invalid zellij tabs JSON: {err}"))?;
    Ok(rows
        .into_iter()
        .map(|tab| AppTab {
            position: tab.position,
            name: if tab.name.trim().is_empty() {
                format!("Tab {}", tab.position + 1)
            } else {
                tab.name
            },
            active: tab.active,
        })
        .collect())
}

fn parse_command_rows(json: &str) -> Result<Vec<CommandRow>, String> {
    let export: MenuExport =
        serde_json::from_str(json).map_err(|err| format!("invalid menu JSON: {err}"))?;
    let Some(commands) = export
        .categories
        .into_iter()
        .find(|category| category.label == "Commands")
    else {
        return Ok(Vec::new());
    };

    let mut rows = Vec::new();
    for item in commands.items {
        let Some(action) = item.action else {
            continue;
        };
        let action_type = action
            .get("type")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default();
        match action_type {
            "user_command" => {
                if let Some(command) = action.get("command").and_then(serde_json::Value::as_str) {
                    let confirm = action
                        .get("confirm")
                        .and_then(serde_json::Value::as_bool)
                        .unwrap_or(true);
                    rows.push(CommandRow {
                        label: item.label,
                        action: CommandAction::UserCommand {
                            command: command.to_string(),
                            confirm,
                        },
                    });
                }
            }
            "saved_prompt" => {
                if let Some(text) = action.get("text").and_then(serde_json::Value::as_str) {
                    rows.push(CommandRow {
                        label: item.label,
                        action: CommandAction::SavedPrompt {
                            text: text.to_string(),
                        },
                    });
                }
            }
            _ => {
                if let Some(hint) = item.plugin_release.and_then(|release| release.hint) {
                    rows.push(CommandRow {
                        label: item.label,
                        action: CommandAction::Hint { text: hint },
                    });
                }
            }
        }
    }
    Ok(rows)
}

impl From<SessionJsonRow> for SessionRow {
    fn from(row: SessionJsonRow) -> Self {
        let command = match row.state.as_str() {
            "stale" => vec![
                "nomux".to_string(),
                "cleanup".to_string(),
                row.display_name.clone(),
                "--yes".to_string(),
            ],
            "unmanaged" => vec![
                "zellij".to_string(),
                "attach".to_string(),
                row.backend_session.clone(),
            ],
            _ => vec![
                "nomux".to_string(),
                "attach".to_string(),
                row.display_name.clone(),
            ],
        };
        Self {
            name: row.display_name,
            backend_session: row.backend_session,
            state: row.state,
            layout: row.layout,
            pane_summary: row.pane_summary,
            last_used: row.last_used_at,
            command,
        }
    }
}

fn category_at_column(column: usize) -> Option<usize> {
    let mut pos = 1 + "NoMux".chars().count() + 2;
    for (index, category) in CATEGORIES.iter().enumerate() {
        let width = category.label().chars().count() + 2;
        if (pos..pos + width).contains(&column) {
            return Some(index);
        }
        pos += width + 1;
    }
    None
}

fn item_at_column(items: &[MenuItem], column: usize) -> Option<usize> {
    let mut pos = 0usize;
    for (index, item) in items.iter().enumerate() {
        let width = item.label.chars().count()
            + item.key.chars().count()
            + usize::from(!item.key.is_empty());
        if (pos..pos + width + 2).contains(&column) {
            return Some(index);
        }
        pos += width + 5;
    }
    None
}

#[cfg(not(test))]
fn dispatch_detach() {
    detach();
}

#[cfg(test)]
fn dispatch_detach() {}

#[cfg(not(test))]
fn dispatch_split(pane_id: u32, direction: &'static str) {
    focus_pane_with_id(PaneId::Terminal(pane_id), false, false);
    let mut context = BTreeMap::new();
    context.insert("nomux".to_string(), format!("split-{direction}"));
    let command = split_new_pane_command(direction);
    let args: Vec<&str> = command.iter().map(String::as_str).collect();
    run_command(&args, context);
}

#[cfg(test)]
fn dispatch_split(_pane_id: u32, _direction: &'static str) {}

fn split_new_pane_command(direction: &'static str) -> Vec<String> {
    vec![
        "zellij".to_string(),
        "action".to_string(),
        "new-pane".to_string(),
        "--near-current-pane".to_string(),
        "--direction".to_string(),
        direction.to_string(),
    ]
}

fn native_session_manager_command() -> Vec<String> {
    vec![
        "zellij".to_string(),
        "action".to_string(),
        "launch-or-focus-plugin".to_string(),
        "--floating".to_string(),
        "--move-to-focused-tab".to_string(),
        "zellij:session-manager".to_string(),
    ]
}

fn native_layout_manager_command() -> Vec<String> {
    vec![
        "zellij".to_string(),
        "action".to_string(),
        "launch-or-focus-plugin".to_string(),
        "--floating".to_string(),
        "--move-to-focused-tab".to_string(),
        "zellij:layout-manager".to_string(),
    ]
}

#[cfg(not(test))]
fn dispatch_close_focus() {
    close_focus();
}

#[cfg(test)]
fn dispatch_close_focus() {}

#[cfg(not(test))]
fn dispatch_focus_next() {
    focus_next_pane();
}

#[cfg(test)]
fn dispatch_focus_next() {}

#[cfg(not(test))]
fn dispatch_zoom() {
    toggle_focus_fullscreen();
}

#[cfg(test)]
fn dispatch_zoom() {}

#[cfg(not(test))]
fn dispatch_next_tab() {
    go_to_next_tab();
}

#[cfg(test)]
fn dispatch_next_tab() {}

#[cfg(not(test))]
fn dispatch_prev_tab() {
    go_to_previous_tab();
}

#[cfg(test)]
fn dispatch_prev_tab() {}

#[cfg(not(test))]
fn dispatch_go_to_tab(position: usize) {
    go_to_tab(position as u32);
}

#[cfg(test)]
fn dispatch_go_to_tab(_position: usize) {}

#[cfg(not(test))]
fn dispatch_close_tab(position: usize) {
    close_tab_with_index(position);
}

#[cfg(test)]
fn dispatch_close_tab(_position: usize) {}

#[cfg(not(test))]
fn dispatch_run_command(cmd: &[&str], context: BTreeMap<String, String>) {
    run_command(cmd, context);
}

#[cfg(test)]
thread_local! {
    static DISPATCHED_COMMANDS: std::cell::RefCell<Vec<Vec<String>>> = const { std::cell::RefCell::new(Vec::new()) };
}

#[cfg(test)]
fn dispatch_run_command(cmd: &[&str], _context: BTreeMap<String, String>) {
    DISPATCHED_COMMANDS.with(|commands| {
        commands
            .borrow_mut()
            .push(cmd.iter().map(|part| (*part).to_string()).collect());
    });
}

#[cfg(not(test))]
fn dispatch_run_command_owned(cmd: &[String], context: BTreeMap<String, String>) {
    let args: Vec<_> = cmd.iter().map(String::as_str).collect();
    run_command(&args, context);
}

#[cfg(test)]
fn dispatch_run_command_owned(cmd: &[String], _context: BTreeMap<String, String>) {
    DISPATCHED_COMMANDS.with(|commands| {
        commands.borrow_mut().push(cmd.to_vec());
    });
}

#[cfg(test)]
fn take_dispatched_commands() -> Vec<Vec<String>> {
    DISPATCHED_COMMANDS.with(|commands| std::mem::take(&mut *commands.borrow_mut()))
}

#[cfg(not(test))]
fn dispatch_switch_session(backend_session: &str) {
    switch_session(Some(backend_session));
}

#[cfg(test)]
fn dispatch_switch_session(_backend_session: &str) {}

#[cfg(not(test))]
fn dispatch_user_command(command: &str) {
    let command_to_run = CommandToRun::new_with_args("sh", vec!["-lc", command]);
    let _ = open_command_pane_near_plugin(command_to_run, BTreeMap::new());
}

#[cfg(test)]
fn dispatch_user_command(_command: &str) {}

#[cfg(not(test))]
fn dispatch_write_chars(text: &str) {
    write_chars(text);
}

#[cfg(test)]
fn dispatch_write_chars(_text: &str) {}

#[cfg(not(test))]
fn dispatch_request_permission(permissions: &[PermissionType]) {
    request_permission(permissions);
}

#[cfg(test)]
fn dispatch_request_permission(_permissions: &[PermissionType]) {}

#[cfg(not(test))]
fn dispatch_subscribe(events: &[EventType]) {
    subscribe(events);
}

#[cfg(test)]
fn dispatch_subscribe(_events: &[EventType]) {}

fn fit_line(line: &str, cols: usize) -> String {
    if cols == 0 {
        return String::new();
    }
    let width = line.chars().count();
    if width >= cols {
        line.chars().take(cols).collect()
    } else {
        format!("{line:<cols$}")
    }
}

fn short_tab_name(name: &str) -> String {
    let clean = name.trim();
    let clean = if clean.is_empty() { "tab" } else { clean };
    clean.chars().take(12).collect()
}

fn within_label(line: &str, label: &str, column: usize) -> bool {
    line.find(label)
        .map(|start| {
            (STATUS_ROW_X + start..STATUS_ROW_X + start + label.chars().count()).contains(&column)
        })
        .unwrap_or(false)
}

register_plugin!(NomuxAppShell);

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn segments_to_string(segments: &[StyledSegment]) -> String {
        segments
            .iter()
            .filter(|segment| !segment.fills_row)
            .map(|segment| segment.text.as_str())
            .collect::<Vec<_>>()
            .join("")
    }

    #[test]
    fn plugin_load_reads_workspace_name_from_configuration() {
        let mut plugin = NomuxAppShell::default();
        let mut config = BTreeMap::new();
        config.insert("workspace_name".to_string(), "client-api".to_string());

        plugin.load(config);

        assert_eq!(plugin.workspace_name.as_deref(), Some("client-api"));
    }

    #[test]
    fn tab_update_tracks_visible_tabs_and_active_tab() {
        let mut plugin = NomuxAppShell::default();

        assert!(plugin.update(Event::TabUpdate(vec![
            TabInfo {
                position: 0,
                name: "shell".to_string(),
                active: false,
                ..Default::default()
            },
            TabInfo {
                position: 1,
                name: "server".to_string(),
                active: true,
                selectable_tiled_panes_count: 3,
                ..Default::default()
            },
        ])));

        assert_eq!(
            plugin.tabs,
            vec![
                AppTab {
                    position: 0,
                    name: "shell".to_string(),
                    active: false,
                },
                AppTab {
                    position: 1,
                    name: "server".to_string(),
                    active: true,
                },
            ]
        );
        assert_eq!(plugin.active_tab_position, Some(1));
    }

    #[test]
    fn zellij_tab_snapshot_updates_tabs_when_tab_update_is_missing() {
        let mut plugin = NomuxAppShell::default();
        let mut context = BTreeMap::new();
        context.insert("nomux".to_string(), "zellij-tabs".to_string());
        let json = br#"[
            {"position":0,"name":"Tab #1","active":false},
            {"position":1,"name":"server","active":true},
            {"position":2,"name":"logs","active":false}
        ]"#;

        assert!(plugin.handle_run_command_result(Some(0), json.to_vec(), Vec::new(), context));

        assert_eq!(
            plugin.tabs,
            vec![
                AppTab {
                    position: 0,
                    name: "Tab #1".to_string(),
                    active: false,
                },
                AppTab {
                    position: 1,
                    name: "server".to_string(),
                    active: true,
                },
                AppTab {
                    position: 2,
                    name: "logs".to_string(),
                    active: false,
                },
            ]
        );
        assert_eq!(plugin.active_tab_position, Some(1));
        assert_eq!(
            plugin.tab_indicator_text(120).as_deref(),
            Some("Tab 2/3 server")
        );
        assert!(!plugin.detail_status_text(120).contains("Tabs:"));
    }

    #[test]
    fn pane_update_tracks_active_tab_pane_count_and_title() {
        let mut plugin = NomuxAppShell {
            active_tab_position: Some(1),
            ..Default::default()
        };
        let mut panes = HashMap::new();
        panes.insert(
            1,
            vec![
                PaneInfo {
                    id: 1,
                    title: "shell".to_string(),
                    is_plugin: false,
                    is_focused: false,
                    ..Default::default()
                },
                PaneInfo {
                    id: 2,
                    title: "server".to_string(),
                    is_plugin: false,
                    is_focused: true,
                    ..Default::default()
                },
                PaneInfo {
                    id: 3,
                    title: "nomux-app-shell".to_string(),
                    is_plugin: true,
                    is_focused: false,
                    ..Default::default()
                },
            ],
        );

        assert!(plugin.update(Event::PaneUpdate(PaneManifest { panes })));

        assert_eq!(plugin.pane_count, Some(2));
        assert_eq!(plugin.active_pane_title.as_deref(), Some("server"));
        assert_eq!(plugin.last_focused_terminal_pane_id, Some(2));
    }

    #[test]
    fn tab_indicator_shows_single_tab_position_and_name() {
        let plugin = NomuxAppShell {
            tabs: vec![AppTab {
                position: 0,
                name: "shell".to_string(),
                active: true,
            }],
            active_tab_position: Some(0),
            ..Default::default()
        };

        assert_eq!(
            plugin.tab_indicator_text(80).as_deref(),
            Some("Tab 1/1 shell")
        );
    }

    #[test]
    fn tab_indicator_shows_active_tab_position_total_and_name() {
        let plugin = NomuxAppShell {
            tabs: vec![
                AppTab {
                    position: 0,
                    name: "shell".to_string(),
                    active: false,
                },
                AppTab {
                    position: 1,
                    name: "server".to_string(),
                    active: true,
                },
                AppTab {
                    position: 2,
                    name: "logs".to_string(),
                    active: false,
                },
            ],
            active_tab_position: Some(1),
            ..Default::default()
        };

        assert_eq!(
            plugin.tab_indicator_text(80).as_deref(),
            Some("Tab 2/3 server")
        );
    }

    #[test]
    fn tab_indicator_uses_position_when_active_flag_is_missing() {
        let plugin = NomuxAppShell {
            tabs: vec![
                AppTab {
                    position: 0,
                    name: "shell".to_string(),
                    active: false,
                },
                AppTab {
                    position: 1,
                    name: "server".to_string(),
                    active: false,
                },
            ],
            active_tab_position: Some(1),
            ..Default::default()
        };

        assert_eq!(
            plugin.tab_indicator_text(80).as_deref(),
            Some("Tab 2/2 server")
        );
    }

    #[test]
    fn tab_indicator_shortens_name_before_it_disappears() {
        let plugin = NomuxAppShell {
            tabs: vec![AppTab {
                position: 0,
                name: "very-long-build-and-test-tab".to_string(),
                active: true,
            }],
            active_tab_position: Some(0),
            ..Default::default()
        };

        assert_eq!(plugin.tab_indicator_text(18).as_deref(), Some("Tab 1/1"));
    }

    #[test]
    fn detail_status_shows_workspace_pane_count_and_actions_when_single_tab() {
        let plugin = NomuxAppShell {
            workspace_name: Some("client-api".to_string()),
            tabs: vec![AppTab {
                position: 0,
                name: "shell".to_string(),
                active: true,
            }],
            active_tab_position: Some(0),
            pane_count: Some(2),
            active_pane_title: Some("server".to_string()),
            ..Default::default()
        };

        let detail_line = plugin.detail_status_text(100);

        assert!(!detail_line.contains("Tabs:"));
        assert!(detail_line.contains("client-api"));
        assert!(detail_line.contains("+ Tab"));
        assert!(detail_line.contains("Layout"));
        assert!(detail_line.contains("2 panes"));
        assert!(detail_line.contains("Menu Alt+M"));
        assert!(detail_line.contains("Leave F10"));
    }

    #[test]
    fn detail_status_preserves_important_shortcuts_with_long_workspace_name() {
        let plugin = NomuxAppShell {
            workspace_name: Some("codex-review-smoke-1780481449".to_string()),
            pane_count: Some(1),
            active_pane_title: Some("shell".to_string()),
            ..Default::default()
        };

        let line = plugin.detail_status_text(80);

        assert!(line.contains("Menu Alt+M"));
        assert!(line.contains("Leave F10"));
        assert!(line.contains("+ Tab"));
        assert!(line.contains("Split >"));
        assert!(line.contains("Split v"));
        assert!(line.contains("Layout"));
        assert!(line.contains("1 pane"));
        assert!(line.chars().count() <= 80);
    }

    #[test]
    fn first_click_guidance_is_visible_when_controls_are_focused() {
        let plugin = NomuxAppShell {
            status: "Controls focused. Click an action again, or use F3/F4/F10.".to_string(),
            ..Default::default()
        };

        let line = plugin.detail_status_text(100);

        assert!(line.contains("Controls focused"));
        assert!(line.contains("F3"));
        assert!(line.contains("F10"));
    }

    #[test]
    fn single_tab_workspace_uses_status_row_without_tab_strip() {
        let plugin = NomuxAppShell {
            mode: Mode::Idle,
            workspace_name: Some("client-api".to_string()),
            tabs: vec![AppTab {
                position: 0,
                name: "shell".to_string(),
                active: true,
            }],
            active_tab_position: Some(0),
            pane_count: Some(2),
            active_pane_title: Some("server".to_string()),
            ..Default::default()
        };

        let second = segments_to_string(&plugin.styled_second_row_segments(120));
        let third = segments_to_string(&plugin.styled_third_row_segments(120));

        assert!(!second.contains("Tabs:"));
        assert!(second.contains("client-api"));
        assert!(second.contains("2 panes: server"));
        assert!(second.contains("+ Tab"));
        assert!(second.contains("Split >"));
        assert!(second.contains("Leave F10"));
        assert!(third.trim().is_empty());
    }

    #[test]
    fn two_row_contract_single_tab_has_no_tabs_prefix() {
        let plugin = NomuxAppShell {
            tabs: vec![AppTab {
                position: 0,
                name: "shell".to_string(),
                active: true,
            }],
            active_tab_position: Some(0),
            pane_count: Some(1),
            ..Default::default()
        };

        assert!(!plugin.detail_status_text(100).contains("Tabs:"));
        assert_eq!(
            plugin.tab_indicator_text(100).as_deref(),
            Some("Tab 1/1 shell")
        );
        assert!(segments_to_string(&plugin.styled_third_row_segments(100))
            .trim()
            .is_empty());
    }

    #[test]
    fn two_row_contract_multiple_tabs_show_top_indicator_not_status_tab_strip() {
        let plugin = NomuxAppShell {
            tabs: vec![
                AppTab {
                    position: 0,
                    name: "shell".to_string(),
                    active: true,
                },
                AppTab {
                    position: 1,
                    name: "logs".to_string(),
                    active: false,
                },
            ],
            active_tab_position: Some(0),
            pane_count: Some(1),
            ..Default::default()
        };

        let first = segments_to_string(&plugin.styled_menu_bar_segments(120));
        let second = plugin.detail_status_text(120);
        assert!(first.contains("Tab 1/2 shell"));
        assert!(!second.contains("Tabs:"));
        assert!(second.contains("Menu Alt+M"));
        assert!(second.contains("Split >"));
        assert!(second.contains("Leave F10"));
        assert!(segments_to_string(&plugin.styled_third_row_segments(120))
            .trim()
            .is_empty());
    }

    #[test]
    fn idle_status_does_not_show_placeholder_before_tab_update_arrives() {
        let plugin = NomuxAppShell {
            pane_count: Some(1),
            ..Default::default()
        };

        let second = segments_to_string(&plugin.styled_second_row_segments(100));
        let third = segments_to_string(&plugin.styled_third_row_segments(100));

        assert!(!second.contains("Tabs:"));
        assert!(!second.contains("[current]"));
        assert!(second.contains("+ Tab"));
        assert!(second.contains("Layout"));
        assert!(second.contains("Menu Alt+M"));
        assert!(third.trim().is_empty());
    }

    #[test]
    fn multi_tab_identity_stays_on_menu_row_without_polluting_status_row() {
        let plugin = NomuxAppShell {
            tabs: vec![
                AppTab {
                    position: 0,
                    name: "shell".to_string(),
                    active: true,
                },
                AppTab {
                    position: 1,
                    name: "server".to_string(),
                    active: false,
                },
                AppTab {
                    position: 2,
                    name: "logs".to_string(),
                    active: false,
                },
            ],
            active_tab_position: Some(0),
            pane_count: Some(3),
            ..Default::default()
        };

        let first = segments_to_string(&plugin.styled_menu_bar_segments(120));
        let second = plugin.detail_status_text(120);

        assert!(first.contains("Tab 1/3 shell"));
        assert!(!second.contains("Tabs:"));
        assert!(!second.contains("2 server"));
        assert!(!second.contains("3 logs"));
        assert!(second.contains("Split >"));
        assert!(second.contains("Leave F10"));
        assert!(second.contains("+ Tab"));
    }

    #[test]
    fn menu_items_stay_visible_when_multiple_tabs_exist() {
        let plugin = NomuxAppShell {
            mode: Mode::MenuOpen,
            category: 1,
            tabs: vec![
                AppTab {
                    position: 0,
                    name: "shell".to_string(),
                    active: true,
                },
                AppTab {
                    position: 1,
                    name: "server".to_string(),
                    active: false,
                },
            ],
            pane_count: Some(2),
            ..Default::default()
        };

        let second = segments_to_string(&plugin.styled_second_row_segments(120));
        let third = segments_to_string(&plugin.styled_third_row_segments(120));

        assert!(second.contains("Split right"));
        assert!(second.contains("Split down"));
        assert!(third.trim().is_empty());
    }

    #[test]
    fn multi_tab_workspace_keeps_tab_identity_on_menu_row_and_actions_on_status_row() {
        let plugin = NomuxAppShell {
            mode: Mode::Idle,
            workspace_name: Some("client-api".to_string()),
            tabs: vec![
                AppTab {
                    position: 0,
                    name: "shell".to_string(),
                    active: true,
                },
                AppTab {
                    position: 1,
                    name: "server".to_string(),
                    active: false,
                },
            ],
            pane_count: Some(2),
            active_pane_title: Some("server".to_string()),
            ..Default::default()
        };

        let first = segments_to_string(&plugin.styled_menu_bar_segments(120));
        let second = segments_to_string(&plugin.styled_second_row_segments(120));
        let third = segments_to_string(&plugin.styled_third_row_segments(120));

        assert!(first.contains("Tab 1/2 shell"));
        assert!(!second.contains("Tabs:"));
        assert!(!second.contains("2 server"));
        assert!(second.contains("client-api"));
        assert!(second.contains("2 panes: server"));
        assert!(second.contains("+ Tab"));
        assert!(second.contains("Split >"));
        assert!(second.contains("Leave F10"));
        assert!(third.trim().is_empty());
    }

    #[test]
    fn idle_status_shows_non_normal_zellij_mode_when_known() {
        let plugin = NomuxAppShell {
            pane_count: Some(2),
            zellij_mode: Some("Resize".to_string()),
            ..Default::default()
        };

        let line = plugin.detail_status_text(100);

        assert!(line.contains("mode: Resize"));
    }

    #[test]
    fn tab_strip_collapses_cleanly_when_tabs_do_not_fit() {
        let plugin = NomuxAppShell {
            tabs: (0..9)
                .map(|index| AppTab {
                    position: index,
                    name: format!("long-tab-name-{index}"),
                    active: index == 4,
                })
                .collect(),
            pane_count: Some(2),
            ..Default::default()
        };

        let line = plugin.tab_strip_text(50);

        assert!(line.contains("[5 long-tab-nam]"));
        assert!(line.contains("9 total"));
        assert!(line.chars().count() <= 50);
    }

    #[test]
    fn tab_strip_keeps_numbers_readable_for_long_names() {
        let plugin = NomuxAppShell {
            tabs: vec![
                AppTab {
                    position: 0,
                    name: "very-long-build-output-pane".to_string(),
                    active: true,
                },
                AppTab {
                    position: 1,
                    name: "server".to_string(),
                    active: false,
                },
                AppTab {
                    position: 2,
                    name: "logs".to_string(),
                    active: false,
                },
            ],
            active_tab_position: Some(0),
            ..Default::default()
        };

        let line = plugin.tab_strip_text(80);

        assert!(line.contains("[1 "));
        assert!(line.contains("3 total") || line.contains("2 server"));
        assert!(line.chars().count() <= 80);
    }

    #[test]
    fn menu_bar_exposes_core_categories() {
        let plugin = NomuxAppShell::default();

        assert_eq!(
            plugin.menu_bar(),
            "NoMux  Session  Pane  Tabs  Layout  Commands  Help"
        );
    }

    #[test]
    fn menu_bar_renders_right_aligned_tab_indicator_without_hiding_categories() {
        let plugin = NomuxAppShell {
            tabs: vec![AppTab {
                position: 0,
                name: "shell".to_string(),
                active: true,
            }],
            active_tab_position: Some(0),
            ..Default::default()
        };

        let line = segments_to_string(&plugin.styled_menu_bar_segments(100));

        assert!(line.contains("NoMux"));
        assert!(line.contains("Session"));
        assert!(line.contains("Pane"));
        assert!(line.contains("Tabs"));
        assert!(line.contains("Layout"));
        assert!(line.contains("Commands"));
        assert!(line.contains("Help"));
        assert!(line.contains("Tab 1/1 shell"));
    }

    #[test]
    fn menu_bar_hides_tab_indicator_before_truncating_core_menu_on_small_width() {
        let plugin = NomuxAppShell {
            tabs: vec![AppTab {
                position: 0,
                name: "shell".to_string(),
                active: true,
            }],
            active_tab_position: Some(0),
            ..Default::default()
        };

        let line = segments_to_string(&plugin.styled_menu_bar_segments(44));

        assert!(line.contains("NoMux"));
        assert!(line.contains("Session"));
        assert!(line.contains("Pane"));
        assert!(line.contains("Tabs"));
        assert!(!line.contains("Tab 1/1"));
    }

    #[test]
    fn keyboard_opens_menu_and_selects_categories() {
        let mut plugin = NomuxAppShell::default();

        assert!(plugin.handle_key(&KeyWithModifier::new(BareKey::Char('m')).with_alt_modifier()));
        assert_eq!(plugin.mode, Mode::MenuOpen);
        assert!(plugin.handle_key(&KeyWithModifier::new(BareKey::Right)));

        assert_eq!(CATEGORIES[plugin.category], Category::Pane);
        assert!(plugin.menu_bar().contains("[Pane]"));
    }

    #[test]
    fn styled_menu_bar_marks_selected_category_and_fills_the_row() {
        let plugin = NomuxAppShell {
            mode: Mode::MenuOpen,
            category: 1,
            ..Default::default()
        };

        let segments = plugin.styled_menu_bar_segments(80);

        assert!(segments.first().unwrap().fills_row);
        assert!(segments.iter().any(|segment| segment.text == "NoMux"));
        let pane = segments
            .iter()
            .find(|segment| segment.text.trim().eq_ignore_ascii_case("Pane"))
            .expect("pane segment");
        assert!(pane.selected);
        assert!(pane.accent);
    }

    #[test]
    fn styled_status_line_uses_the_same_block_treatment_and_dims_shortcuts() {
        let plugin = NomuxAppShell {
            mode: Mode::MenuOpen,
            category: 0,
            ..Default::default()
        };

        let segments = plugin.styled_second_row_segments(80);

        assert!(segments.first().unwrap().fills_row);
        assert!(segments
            .iter()
            .any(|segment| segment.text.contains("Zellij Sessions...")));
        assert!(segments
            .iter()
            .any(|segment| segment.text.contains("F10") && segment.dim));
    }

    #[test]
    fn keybind_pipe_opens_menu_without_plugin_focus() {
        let mut plugin = NomuxAppShell::default();
        let pipe = PipeMessage::new(
            PipeSource::Keybind,
            "nomux-open-menu",
            &Some("open".to_string()),
            &None,
            false,
        );

        assert!(plugin.pipe(pipe));

        assert_eq!(plugin.mode, Mode::MenuOpen);
        assert_eq!(CATEGORIES[plugin.category], Category::Session);
        assert!(plugin.menu_bar().contains("[Session]"));
    }

    #[test]
    fn pane_menu_surfaces_important_shortcuts() {
        let plugin = NomuxAppShell {
            mode: Mode::MenuOpen,
            category: 1,
            ..Default::default()
        };

        let line = plugin.items_line();

        assert!(line.contains("New pane F2"));
        assert!(line.contains("Split right F3"));
        assert!(line.contains("Split down F4"));
        assert!(line.contains("Close pane F6"));
    }

    #[test]
    fn pane_split_menu_items_hint_without_terminal_target() {
        let mut plugin = NomuxAppShell {
            mode: Mode::MenuOpen,
            category: 1,
            item: 1,
            ..Default::default()
        };

        assert!(plugin.handle_key(&KeyWithModifier::new(BareKey::Enter)));
        assert_eq!(plugin.mode, Mode::HintOpen);
        assert_eq!(
            plugin.status,
            "Click a terminal pane first, then choose Split right. Keyboard fallback: F3."
        );

        plugin.mode = Mode::MenuOpen;
        plugin.item = 2;
        assert!(plugin.handle_key(&KeyWithModifier::new(BareKey::Enter)));
        assert_eq!(
            plugin.status,
            "Click a terminal pane first, then choose Split down. Keyboard fallback: F4."
        );
    }

    #[test]
    fn pane_new_menu_item_requires_terminal_target() {
        let mut plugin = NomuxAppShell {
            mode: Mode::MenuOpen,
            category: 1,
            item: 0,
            ..Default::default()
        };

        assert!(plugin.handle_key(&KeyWithModifier::new(BareKey::Enter)));

        assert_eq!(plugin.mode, Mode::HintOpen);
        assert_eq!(
            plugin.status,
            "Click a terminal pane first, then choose New pane."
        );
    }

    #[test]
    fn pane_new_menu_item_targets_last_focused_terminal_pane() {
        let mut plugin = NomuxAppShell {
            mode: Mode::MenuOpen,
            category: 1,
            item: 0,
            last_focused_terminal_pane_id: Some(2),
            ..Default::default()
        };

        assert!(plugin.handle_key(&KeyWithModifier::new(BareKey::Enter)));

        assert_eq!(plugin.mode, Mode::HintOpen);
        assert_eq!(plugin.status, "Opening a new pane next to terminal pane 2.");
    }

    #[test]
    fn pane_split_menu_items_target_last_focused_terminal_pane() {
        let mut plugin = NomuxAppShell {
            mode: Mode::MenuOpen,
            category: 1,
            item: 1,
            last_focused_terminal_pane_id: Some(2),
            ..Default::default()
        };

        assert!(plugin.handle_key(&KeyWithModifier::new(BareKey::Enter)));
        assert_eq!(plugin.mode, Mode::HintOpen);
        assert_eq!(plugin.status, "Split right: focused terminal -> new pane.");

        plugin.mode = Mode::MenuOpen;
        plugin.item = 2;
        assert!(plugin.handle_key(&KeyWithModifier::new(BareKey::Enter)));
        assert_eq!(plugin.status, "Split down: focused terminal -> new pane.");
    }

    #[test]
    fn split_status_names_target_terminal_without_fkey_fallback_when_dispatched() {
        let mut plugin = NomuxAppShell {
            last_focused_terminal_pane_id: Some(7),
            active_pane_title: Some("server".to_string()),
            ..Default::default()
        };

        plugin.split_pane("right", "F3");

        assert!(plugin.status.contains("Split right"));
        assert!(plugin.status.contains("server"));
        assert!(!plugin.status.contains("If needed"));
    }

    #[test]
    fn split_without_target_tells_user_to_click_terminal_or_use_fkey() {
        let mut plugin = NomuxAppShell::default();

        plugin.split_pane("right", "F3");

        assert!(plugin.status.contains("Click a terminal pane first"));
        assert!(plugin.status.contains("F3"));
    }

    #[test]
    fn split_new_pane_command_uses_near_current_pane_without_shell_bridge() {
        assert_eq!(
            split_new_pane_command("right"),
            vec![
                "zellij".to_string(),
                "action".to_string(),
                "new-pane".to_string(),
                "--near-current-pane".to_string(),
                "--direction".to_string(),
                "right".to_string(),
            ]
        );
    }

    #[test]
    fn status_row_exposes_direct_split_actions() {
        let plugin = NomuxAppShell {
            pane_count: Some(1),
            last_focused_terminal_pane_id: Some(2),
            ..Default::default()
        };

        let line = plugin.detail_status_text(100);

        assert!(line.contains("Split >"));
        assert!(line.contains("Split v"));

        let hotspots = plugin.detail_status_hotspots(100);
        assert!(hotspots
            .iter()
            .any(|hotspot| matches!(hotspot.action, HotspotAction::SplitRight)));
        assert!(hotspots
            .iter()
            .any(|hotspot| matches!(hotspot.action, HotspotAction::SplitDown)));
    }

    #[test]
    fn clicking_status_split_right_targets_last_terminal_pane() {
        let mut plugin = NomuxAppShell {
            pane_count: Some(1),
            last_cols: 100,
            last_focused_terminal_pane_id: Some(2),
            ..Default::default()
        };
        let hotspot = plugin
            .detail_status_hotspots(100)
            .into_iter()
            .find(|hotspot| matches!(hotspot.action, HotspotAction::SplitRight))
            .expect("split right hotspot");

        assert!(plugin.handle_mouse(&Mouse::LeftClick(1, hotspot.start)));

        assert_eq!(plugin.mode, Mode::HintOpen);
        assert_eq!(plugin.status, "Split right: focused terminal -> new pane.");
    }

    #[test]
    fn multi_tab_status_row_exposes_actions_without_direct_tab_hotspots() {
        let plugin = NomuxAppShell {
            tabs: vec![
                AppTab {
                    position: 0,
                    name: "shell".into(),
                    active: true,
                },
                AppTab {
                    position: 1,
                    name: "server".into(),
                    active: false,
                },
            ],
            ..Default::default()
        };

        let detail_hotspots = plugin.detail_status_hotspots(100);

        assert!(!detail_hotspots
            .iter()
            .any(|hotspot| matches!(hotspot.action, HotspotAction::GoToTab(_))));
        assert!(detail_hotspots
            .iter()
            .any(|hotspot| matches!(hotspot.action, HotspotAction::NewTab)));
        assert!(detail_hotspots
            .iter()
            .any(|hotspot| matches!(hotspot.action, HotspotAction::LeaveRunning)));
        assert!(detail_hotspots
            .iter()
            .all(|hotspot| hotspot.start >= STATUS_ROW_X));
    }

    #[test]
    fn clicking_status_row_without_action_focuses_controls_instead_of_switching_tab() {
        let mut plugin = NomuxAppShell {
            tabs: vec![
                AppTab {
                    position: 0,
                    name: "shell".into(),
                    active: true,
                },
                AppTab {
                    position: 1,
                    name: "server".into(),
                    active: false,
                },
            ],
            last_cols: 100,
            ..Default::default()
        };

        assert!(plugin.handle_mouse(&Mouse::LeftClick(1, 95)));
        assert_eq!(
            plugin.status,
            "Controls focused. Click an action again, or use F3/F4/F10."
        );
    }

    #[test]
    fn layout_menu_exposes_direct_common_layouts_and_reset() {
        let plugin = NomuxAppShell {
            mode: Mode::MenuOpen,
            category: 3,
            ..Default::default()
        };

        let line = plugin.items_line();

        assert!(line.contains("Zellij Layouts..."));
        assert!(line.contains("Single / reset"));
        assert!(line.contains("2 columns"));
        assert!(line.contains("2 rows"));
        assert!(line.contains("2x2 grid"));
        assert!(!line.contains("Choose layout"));
    }

    #[test]
    fn session_menu_uses_user_language_for_leave_and_switch() {
        let plugin = NomuxAppShell {
            mode: Mode::MenuOpen,
            category: 0,
            ..Default::default()
        };

        let line = plugin.items_line();

        assert!(line.contains("Zellij Sessions..."));
        assert!(line.contains("New Session"));
        assert!(line.contains("Leave running F10"));
        assert!(line.contains("Kill session"));
        assert!(!line.contains("Workspaces..."));
        assert!(!line.contains("Detach current session"));
    }

    #[test]
    fn kill_workspace_requires_confirmation_before_dispatch() {
        let mut plugin = NomuxAppShell {
            mode: Mode::MenuOpen,
            category: 0,
            item: 3,
            workspace_name: Some("danger-zone".to_string()),
            ..Default::default()
        };

        assert!(plugin.handle_key(&KeyWithModifier::new(BareKey::Enter)));
        assert!(plugin.status.contains("Kill current session?"));
        assert!(plugin.status.contains("[Kill session]"));

        assert!(plugin.handle_key(&KeyWithModifier::new(BareKey::Enter)));
        assert_eq!(plugin.mode, Mode::HintOpen);
        assert_eq!(plugin.status, "Killing session danger-zone.");
    }

    #[test]
    fn kill_workspace_without_workspace_name_is_not_dispatched() {
        let mut plugin = NomuxAppShell {
            mode: Mode::MenuOpen,
            category: 0,
            item: 3,
            ..Default::default()
        };

        assert!(plugin.handle_key(&KeyWithModifier::new(BareKey::Enter)));
        assert!(plugin.handle_key(&KeyWithModifier::new(BareKey::Enter)));

        assert_eq!(plugin.mode, Mode::HintOpen);
        assert_eq!(plugin.status, "No NoMux session name is configured.");
    }

    #[test]
    fn new_session_action_creates_and_switches_to_session() {
        let _ = take_dispatched_commands();
        let mut plugin = NomuxAppShell::default();

        plugin.execute(MenuAction::NewSession);

        assert_eq!(plugin.mode, Mode::HintOpen);
        assert!(plugin.status.contains("Starting and switching"));
        assert_eq!(
            take_dispatched_commands(),
            vec![vec!["nomux", "new", "--switch"]]
        );
    }

    #[test]
    fn workspace_scoped_action_command_includes_current_workspace() {
        let plugin = NomuxAppShell {
            workspace_name: Some("os".to_string()),
            ..Default::default()
        };

        assert_eq!(
            plugin.nomux_action_command(&["new-tab"]),
            vec!["nomux", "action", "--workspace", "os", "new-tab"]
        );
    }

    #[test]
    fn workspace_scoped_action_command_falls_back_without_workspace_name() {
        let plugin = NomuxAppShell::default();

        assert_eq!(
            plugin.nomux_action_command(&["new-tab"]),
            vec!["nomux", "action", "new-tab"]
        );
    }

    #[test]
    fn workspace_picker_shows_state_and_direct_actions() {
        let plugin = NomuxAppShell {
            mode: Mode::SessionPicker,
            session_rows: vec![
                SessionRow {
                    name: "client-api".to_string(),
                    backend_session: "client-api".to_string(),
                    state: "running".to_string(),
                    layout: "dev".to_string(),
                    pane_summary: Some("3 panes".to_string()),
                    last_used: Some("2026-06-03T10:15:00Z".to_string()),
                    command: vec![
                        "nomux".to_string(),
                        "attach".to_string(),
                        "client-api".to_string(),
                    ],
                },
                SessionRow {
                    name: "old-probe".to_string(),
                    backend_session: "old-probe".to_string(),
                    state: "stale".to_string(),
                    layout: "grid".to_string(),
                    pane_summary: None,
                    last_used: None,
                    command: vec![
                        "nomux".to_string(),
                        "cleanup".to_string(),
                        "old-probe".to_string(),
                        "--yes".to_string(),
                    ],
                },
            ],
            selected_session: 0,
            ..Default::default()
        };

        let line = plugin.session_picker_line();

        assert!(line.contains("Workspaces 1/2"));
        assert!(line.contains("client-api"));
        assert!(line.contains("running"));
        assert!(line.contains("3 panes"));
        assert!(line.contains("[Switch]"));
        assert!(line.contains("[Prev]"));
        assert!(line.contains("[Next]"));
        assert!(line.contains("[New]"));
        assert!(line.contains("[Refresh]"));
    }

    #[test]
    fn tabs_menu_lists_actual_tabs_before_tab_actions() {
        let plugin = NomuxAppShell {
            mode: Mode::MenuOpen,
            category: 2,
            tabs: vec![
                AppTab {
                    position: 0,
                    name: "shell".into(),
                    active: true,
                },
                AppTab {
                    position: 1,
                    name: "server".into(),
                    active: false,
                },
            ],
            ..Default::default()
        };

        let line = plugin.items_line();

        assert!(line.contains("[1 shell]"));
        assert!(line.contains("2 server"));
        assert!(line.contains("+ New"));
        assert!(!line.contains("Rename"));
        assert!(line.contains("Close"));
    }

    #[test]
    fn clicking_tabs_menu_tab_switches_to_that_tab() {
        let mut plugin = NomuxAppShell {
            mode: Mode::MenuOpen,
            category: 2,
            tabs: vec![
                AppTab {
                    position: 0,
                    name: "shell".into(),
                    active: true,
                },
                AppTab {
                    position: 1,
                    name: "server".into(),
                    active: false,
                },
            ],
            ..Default::default()
        };
        let hotspot = plugin
            .tabs_menu_hotspots()
            .into_iter()
            .find(|hotspot| matches!(hotspot.action, HotspotAction::GoToTab(1)))
            .expect("server tab hotspot");

        assert!(plugin.handle_mouse(&Mouse::LeftClick(2, hotspot.start)));
        assert_eq!(plugin.mode, Mode::HintOpen);
        assert!(plugin.status.contains("Switching to tab 2"));
    }

    #[test]
    fn close_confirmation_renders_clickable_cancel_and_close_buttons() {
        let plugin = NomuxAppShell {
            mode: Mode::ConfirmClosePane,
            ..Default::default()
        };

        let line = plugin.confirmation_line("Close focused pane?", "Close pane");

        assert!(line.contains("[Cancel]"));
        assert!(line.contains("[Close pane]"));
        assert!(line.contains("Enter confirms"));
    }

    #[test]
    fn close_tab_uses_same_clickable_confirmation_surface() {
        let plugin = NomuxAppShell {
            mode: Mode::ConfirmCloseTab,
            ..Default::default()
        };

        let line = plugin.confirmation_line("Close current tab?", "Close tab");

        assert!(line.contains("[Cancel]"));
        assert!(line.contains("[Close tab]"));
    }

    #[test]
    fn kill_workspace_confirmation_has_clickable_cancel_and_kill_buttons() {
        let mut plugin = NomuxAppShell {
            mode: Mode::ConfirmKillSession,
            workspace_name: Some("danger-zone".to_string()),
            last_cols: 100,
            ..Default::default()
        };
        let line = plugin.confirmation_line("Kill current session?", "Kill session");
        let kill_column = line.find("[Kill session]").expect("kill button") + 1;

        assert!(line.contains("[Cancel]"));
        assert!(line.contains("[Kill session]"));
        assert!(plugin.handle_mouse(&Mouse::LeftClick(1, kill_column)));
        assert_eq!(plugin.mode, Mode::HintOpen);
        assert_eq!(plugin.status, "Killing session danger-zone.");
    }

    #[test]
    fn help_text_prioritizes_tabs_when_multiple_tabs_exist() {
        let plugin = NomuxAppShell {
            tabs: vec![
                AppTab {
                    position: 0,
                    name: "shell".into(),
                    active: true,
                },
                AppTab {
                    position: 1,
                    name: "server".into(),
                    active: false,
                },
            ],
            ..Default::default()
        };

        let help = plugin.contextual_help_text();

        assert!(help.contains("Tab indicator"));
        assert!(help.contains("Open Tabs"));
        assert!(help.contains("+ Tab"));
        assert!(help.contains("Leave F10"));
    }

    #[test]
    fn top_bar_click_opens_matching_category() {
        let mut plugin = NomuxAppShell::default();

        assert!(plugin.handle_mouse(&Mouse::LeftClick(0, 19)));

        assert_eq!(plugin.mode, Mode::MenuOpen);
        assert_eq!(CATEGORIES[plugin.category], Category::Pane);
    }

    #[test]
    fn tab_indicator_click_opens_tab_manager_without_opening_tabs_menu_category() {
        let mut plugin = NomuxAppShell {
            tabs: vec![AppTab {
                position: 0,
                name: "shell".to_string(),
                active: true,
            }],
            active_tab_position: Some(0),
            last_cols: 100,
            ..Default::default()
        };
        let segment = plugin
            .styled_menu_bar_segments(100)
            .into_iter()
            .find(|segment| segment.text.contains("Tab 1/1 shell"))
            .expect("tab indicator segment");
        let column = segment.x + segment.text.find("Tab 1/1").unwrap();

        assert!(plugin.handle_mouse(&Mouse::LeftClick(0, column)));

        assert_eq!(plugin.mode, Mode::HintOpen);
        assert!(plugin.status.contains("Opening tab manager"));
        assert_ne!(CATEGORIES[plugin.category], Category::Tabs);
    }

    #[test]
    fn tab_manager_command_opens_floating_pane_that_closes_on_exit() {
        let plugin = NomuxAppShell::default();
        let command = plugin.tab_manager_command();

        assert!(command.contains(&"--floating".to_string()));
        assert!(command.contains(&"--close-on-exit".to_string()));
        assert!(command.contains(&"NoMux Tabs".to_string()));
        assert!(command
            .windows(2)
            .any(|window| window[0] == "nomux" && window[1] == "tabs"));
        assert!(command.contains(&"--interactive".to_string()));
    }

    #[test]
    fn tab_manager_launcher_result_reports_opened_not_closed() {
        let mut plugin = NomuxAppShell::default();
        let mut context = BTreeMap::new();
        context.insert("nomux".to_string(), "tab-manager".to_string());

        assert!(plugin.handle_run_command_result(Some(0), Vec::new(), Vec::new(), context));

        assert_eq!(plugin.mode, Mode::HintOpen);
        assert_eq!(plugin.status, "Tab manager opened.");
    }

    #[test]
    fn rendered_top_bar_labels_are_clickable() {
        for (index, category) in CATEGORIES.iter().enumerate() {
            let mut plugin = NomuxAppShell::default();
            let segment = plugin
                .styled_menu_bar_segments(80)
                .into_iter()
                .find(|segment| segment.text.contains(category.label()))
                .expect("category segment");
            let label_offset = segment
                .text
                .find(category.label())
                .expect("label inside segment");

            assert!(
                plugin.handle_mouse(&Mouse::LeftClick(0, segment.x + label_offset)),
                "clicking rendered {category:?} label"
            );
            assert_eq!(plugin.mode, Mode::MenuOpen);
            assert_eq!(plugin.category, index);
        }
    }

    #[test]
    fn menu_item_click_opens_native_session_manager() {
        let mut plugin = NomuxAppShell {
            mode: Mode::MenuOpen,
            category: 0,
            workspace_name: Some("os".to_string()),
            ..Default::default()
        };

        assert!(plugin.handle_mouse(&Mouse::LeftClick(1, 5)));

        assert_eq!(plugin.mode, Mode::HintOpen);
        assert!(plugin.status.contains("Opening Zellij session manager"));
    }

    #[test]
    fn one_based_menu_item_click_opens_native_session_manager() {
        let mut plugin = NomuxAppShell {
            mode: Mode::MenuOpen,
            category: 0,
            workspace_name: Some("os".to_string()),
            ..Default::default()
        };

        assert!(plugin.handle_mouse(&Mouse::LeftClick(1, 5)));

        assert_eq!(plugin.mode, Mode::HintOpen);
        assert!(plugin.status.contains("Opening Zellij session manager"));
    }

    #[test]
    fn native_session_manager_command_opens_zellij_manager_as_floating_plugin() {
        let command = native_session_manager_command();

        assert!(command.contains(&"--floating".to_string()));
        assert!(command.contains(&"--move-to-focused-tab".to_string()));
        assert_eq!(
            command,
            vec![
                "zellij",
                "action",
                "launch-or-focus-plugin",
                "--floating",
                "--move-to-focused-tab",
                "zellij:session-manager"
            ]
        );
    }

    #[test]
    fn native_layout_manager_command_opens_zellij_manager_as_floating_plugin() {
        let command = native_layout_manager_command();

        assert!(command.contains(&"--floating".to_string()));
        assert!(command.contains(&"--move-to-focused-tab".to_string()));
        assert_eq!(
            command,
            vec![
                "zellij",
                "action",
                "launch-or-focus-plugin",
                "--floating",
                "--move-to-focused-tab",
                "zellij:layout-manager"
            ]
        );
    }

    #[test]
    fn close_pane_requires_confirmation_before_dispatch() {
        let mut plugin = NomuxAppShell {
            mode: Mode::MenuOpen,
            category: 1,
            item: 5,
            ..Default::default()
        };

        assert!(plugin.handle_key(&KeyWithModifier::new(BareKey::Enter)));
        assert_eq!(plugin.mode, Mode::ConfirmClosePane);
        assert!(plugin.handle_key(&KeyWithModifier::new(BareKey::Enter)));
        assert_eq!(plugin.mode, Mode::HintOpen);
        assert!(plugin.status.contains("Close pane dispatched"));
    }

    #[test]
    fn line_fitting_preserves_width() {
        assert_eq!(fit_line("NoMux", 8).chars().count(), 8);
        assert_eq!(fit_line("NoMux Session", 5), "NoMux");
    }

    #[test]
    fn session_json_parses_into_picker_rows_with_commands() {
        let json = r#"[
          {
            "display_name": "dev",
            "backend_session": "nomux-dev",
            "state": "running",
            "layout": "simple",
            "pane_count": 2,
            "pane_summary": "shell, actions",
            "last_used_at": "unix:200"
          },
          {
            "display_name": "old",
            "backend_session": "nomux-old",
            "state": "stale",
            "layout": "grid"
          }
        ]"#;

        let rows = parse_session_rows(json).unwrap();

        assert_eq!(rows[0].name, "dev");
        assert_eq!(rows[0].state, "running");
        assert_eq!(rows[0].last_used.as_deref(), Some("unix:200"));
        assert_eq!(rows[0].command, vec!["nomux", "attach", "dev"]);
        assert_eq!(rows[1].command, vec!["nomux", "cleanup", "old", "--yes"]);
    }

    #[test]
    fn session_picker_renders_rows_and_dispatches_selected_command() {
        let mut plugin = NomuxAppShell {
            session_rows: parse_session_rows(
                r#"[{"display_name":"dev","backend_session":"nomux-dev","state":"running","layout":"simple"}]"#,
            )
            .unwrap(),
            mode: Mode::SessionPicker,
            ..Default::default()
        };

        assert!(plugin.session_picker_line().contains("Workspaces 1/1"));
        assert!(plugin.session_picker_line().contains("dev"));
        assert!(plugin.session_picker_line().contains("running"));
        plugin.activate_selected_session();

        assert_eq!(plugin.mode, Mode::HintOpen);
        assert!(plugin.status.contains("nomux attach dev"));
    }

    #[test]
    fn command_menu_json_parses_user_commands_and_saved_prompts() {
        let json = r#"{
          "categories": [
            {
              "label": "Commands",
              "items": [
                {
                  "label": "Status",
                  "action": {"type": "user_command", "command": "git status", "confirm": false}
                },
                {
                  "label": "Deploy",
                  "action": {"type": "user_command", "command": "./deploy", "confirm": true}
                },
                {
                  "label": "Prompt: Review",
                  "action": {"type": "saved_prompt", "text": "Review this diff"}
                }
              ]
            }
          ]
        }"#;

        let rows = parse_command_rows(json).unwrap();

        assert_eq!(rows.len(), 3);
        assert_eq!(
            rows[0].action,
            CommandAction::UserCommand {
                command: "git status".to_string(),
                confirm: false
            }
        );
        assert_eq!(
            rows[1].action,
            CommandAction::UserCommand {
                command: "./deploy".to_string(),
                confirm: true
            }
        );
        assert_eq!(
            rows[2].action,
            CommandAction::SavedPrompt {
                text: "Review this diff".to_string()
            }
        );
    }

    #[test]
    fn command_picker_runs_safe_commands_confirms_destructive_and_inserts_prompts() {
        let mut plugin = NomuxAppShell {
            mode: Mode::CommandPicker,
            command_rows: vec![
                CommandRow {
                    label: "Status".to_string(),
                    action: CommandAction::UserCommand {
                        command: "git status".to_string(),
                        confirm: false,
                    },
                },
                CommandRow {
                    label: "Deploy".to_string(),
                    action: CommandAction::UserCommand {
                        command: "./deploy".to_string(),
                        confirm: true,
                    },
                },
                CommandRow {
                    label: "Prompt: Review".to_string(),
                    action: CommandAction::SavedPrompt {
                        text: "Review this diff".to_string(),
                    },
                },
            ],
            ..Default::default()
        };

        assert!(plugin.command_picker_line().contains("[Status] run"));
        plugin.activate_selected_command();
        assert_eq!(plugin.mode, Mode::HintOpen);
        assert!(plugin.status.contains("Running Status"));

        plugin.mode = Mode::CommandPicker;
        plugin.selected_command = 1;
        plugin.activate_selected_command();
        assert_eq!(plugin.mode, Mode::ConfirmCommand);
        plugin.run_selected_command_after_confirmation();
        assert_eq!(plugin.mode, Mode::HintOpen);
        assert!(plugin.status.contains("Running Deploy"));

        plugin.mode = Mode::CommandPicker;
        plugin.selected_command = 2;
        plugin.activate_selected_command();
        assert_eq!(plugin.mode, Mode::HintOpen);
        assert!(plugin.status.contains("Inserted prompt"));
    }
}
