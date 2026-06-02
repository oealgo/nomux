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
    AttachSwitchHint,
    Detach,
    NewPane,
    SplitRight,
    SplitDown,
    ClosePaneConfirm,
    FocusNext,
    Zoom,
    NewTab,
    NextTab,
    PrevTab,
    LayoutsHint,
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
                    label: "Attach / switch sessions",
                    key: "nomux",
                    action: MenuAction::AttachSwitchHint,
                },
                MenuItem {
                    label: "Detach current session",
                    key: "F10",
                    action: MenuAction::Detach,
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
            Self::Layout => &[MenuItem {
                label: "Choose layout",
                key: "F9",
                action: MenuAction::LayoutsHint,
            }],
            Self::Commands => &[MenuItem {
                label: "Command palette",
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
        self.status = "Alt+M menu  arrows move  Enter select  Esc close  F10 detach".to_string();
        request_permission(&[
            PermissionType::OpenTerminalsOrPlugins,
            PermissionType::ChangeApplicationState,
            PermissionType::RunCommands,
            PermissionType::WriteToStdin,
        ]);
        subscribe(&[EventType::Key, EventType::Mouse, EventType::RunCommandResult]);
    }

    fn update(&mut self, event: Event) -> bool {
        self.last_event = format!("{event:?}");
        match event {
            Event::Key(key) => self.handle_key(&key),
            Event::Mouse(mouse) => self.handle_mouse(&mouse),
            Event::RunCommandResult(exit_code, stdout, stderr, context) => {
                self.handle_run_command_result(exit_code, stdout, stderr, context)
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
        render_styled_segments(self.styled_menu_bar_segments(cols));
        if rows > 1 {
            render_styled_segments(self.styled_second_row_segments(cols));
        }
        if self.debug && rows > 2 {
            println!("{}", fit_line(&format!("event: {}", self.last_event), cols));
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
        if *line == 0 {
            if let Some(index) = category_at_column(*column) {
                self.category = index;
                self.item = 0;
                self.mode = Mode::MenuOpen;
                return true;
            }
        }
        if *line == 1 && self.mode == Mode::MenuOpen {
            if let Some(index) = item_at_column(self.current_items(), *column) {
                self.item = index;
                self.execute(self.current_items()[index].action);
                return true;
            }
        }
        if *line == 1 && self.mode == Mode::SessionPicker {
            self.activate_selected_session();
            return true;
        }
        if *line == 1 && self.mode == Mode::CommandPicker {
            self.activate_selected_command();
            return true;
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
            Some("sessions") => {
                return self.handle_sessions_result(exit_code, stdout, stderr);
            }
            Some("menu") => {
                return self.handle_menu_result(exit_code, stdout, stderr);
            }
            _ => return false,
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
                self.hint("No configured commands or saved prompts found.");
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
            MenuAction::AttachSwitchHint => self.load_sessions(),
            MenuAction::Detach => {
                dispatch_detach();
                self.hint("Detached. Reconnect with `nomux` or `nomux attach <name>`.");
            }
            MenuAction::NewPane => {
                dispatch_new_pane();
                self.hint("Opened a new pane.");
            }
            MenuAction::SplitRight => {
                dispatch_split_right();
                self.hint("Split right dispatched.");
            }
            MenuAction::SplitDown => {
                dispatch_split_down();
                self.hint("Split down dispatched.");
            }
            MenuAction::ClosePaneConfirm if self.mode != Mode::ConfirmClosePane => {
                self.mode = Mode::ConfirmClosePane;
                self.status = "Close focused pane? Enter confirms, Esc cancels".to_string();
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
                dispatch_new_tab();
                self.hint("Opened a new tab.");
            }
            MenuAction::NextTab => {
                dispatch_next_tab();
                self.hint("Moved to next tab.");
            }
            MenuAction::PrevTab => {
                dispatch_prev_tab();
                self.hint("Moved to previous tab.");
            }
            MenuAction::LayoutsHint => self.hint("Layouts: press F9, or use Alt+1 / Alt+2 / Alt+4 for quick shapes."),
            MenuAction::CommandPaletteHint => {
                self.load_commands()
            }
            MenuAction::Help => self.hint("Help: press F1 or run `nomux action help`. Menu: Alt+M, arrows, Enter, Esc."),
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
            self.hint(&format!("Recovery needed: {}", row.command.join(" ")));
        }
    }

    fn session_picker_line(&self) -> String {
        if self.session_rows.is_empty() {
            return self.status.clone();
        }
        let row = &self.session_rows[self.selected_session];
        let detail = row
            .pane_summary
            .as_deref()
            .or(row.last_used.as_deref())
            .unwrap_or("no details");
        format!(
            "Sessions {}/{}: [{} {} {}] {}  Enter switch  Esc close",
            self.selected_session + 1,
            self.session_rows.len(),
            row.name,
            row.state,
            row.layout,
            detail
        )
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
                self.command_rows[self.selected_command].action =
                    CommandAction::UserCommand { command, confirm: false };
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
        truncate_segments(segments, cols)
    }

    fn styled_second_row_segments(&self, cols: usize) -> Vec<StyledSegment> {
        let mut segments = vec![StyledSegment::fill(1, cols)];
        match self.mode {
            Mode::MenuOpen => self.push_styled_items_line(&mut segments),
            Mode::ConfirmClosePane => {
                push_segment(&mut segments, 1, 1, "Close focused pane?", |segment| {
                    segment.danger = true;
                });
                push_segment(&mut segments, 22, 1, "Enter confirms, Esc cancels", |segment| {
                    segment.dim = true;
                });
            }
            Mode::SessionPicker => {
                push_segment(&mut segments, 1, 1, &self.session_picker_line(), |segment| {
                    segment.accent = true;
                });
            }
            Mode::CommandPicker => {
                push_segment(&mut segments, 1, 1, &self.command_picker_line(), |segment| {
                    segment.accent = true;
                });
            }
            Mode::ConfirmCommand => {
                push_segment(&mut segments, 1, 1, "Run command?", |segment| {
                    segment.danger = true;
                });
                push_segment(&mut segments, 15, 1, "Enter confirms, Esc cancels", |segment| {
                    segment.dim = true;
                });
            }
            Mode::Idle | Mode::HintOpen => {
                push_segment(&mut segments, 1, 1, &self.status, |segment| {
                    segment.accent = matches!(self.mode, Mode::HintOpen);
                });
            }
        }
        truncate_segments(segments, cols)
    }

    fn push_styled_items_line(&self, segments: &mut Vec<StyledSegment>) {
        let mut x = 1;
        for (index, item) in self.current_items().iter().enumerate() {
            let selected = index == self.item;
            x = push_segment(segments, x, 1, item.label, |segment| {
                segment.selected = selected;
                segment.accent = selected;
                segment.danger = matches!(item.action, MenuAction::ClosePaneConfirm);
                segment.dim = !selected;
            });
            if !item.key.is_empty() {
                x = push_segment(segments, x + 1, 1, item.key, |segment| {
                    segment.dim = true;
                });
            }
            x += 3;
            if index + 1 < self.current_items().len() {
                x = push_segment(segments, x, 1, "|", |segment| {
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
    let mut pos = "NoMux  ".chars().count();
    for (index, category) in CATEGORIES.iter().enumerate() {
        let width = category.label().chars().count();
        if (pos..pos + width).contains(&column) {
            return Some(index);
        }
        pos += width + 2;
    }
    None
}

fn item_at_column(items: &[MenuItem], column: usize) -> Option<usize> {
    let mut pos = 0usize;
    for (index, item) in items.iter().enumerate() {
        let width = item.label.chars().count() + item.key.chars().count() + usize::from(!item.key.is_empty());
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
fn dispatch_new_pane() {
    let _ = open_terminal_near_plugin(".");
}

#[cfg(test)]
fn dispatch_new_pane() {}

#[cfg(not(test))]
fn dispatch_split_right() {
    let mut context = BTreeMap::new();
    context.insert("nomux".to_string(), "split-right".to_string());
    run_command(
        &["zellij", "action", "new-pane", "--direction", "right"],
        context,
    );
}

#[cfg(test)]
fn dispatch_split_right() {}

#[cfg(not(test))]
fn dispatch_split_down() {
    let mut context = BTreeMap::new();
    context.insert("nomux".to_string(), "split-down".to_string());
    run_command(
        &["zellij", "action", "new-pane", "--direction", "down"],
        context,
    );
}

#[cfg(test)]
fn dispatch_split_down() {}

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
fn dispatch_new_tab() {
    let _ = new_tab::<&str>(None, None);
}

#[cfg(test)]
fn dispatch_new_tab() {}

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
fn dispatch_run_command(cmd: &[&str], context: BTreeMap<String, String>) {
    run_command(cmd, context);
}

#[cfg(test)]
fn dispatch_run_command(_cmd: &[&str], _context: BTreeMap<String, String>) {}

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

register_plugin!(NomuxAppShell);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_bar_exposes_core_categories() {
        let plugin = NomuxAppShell::default();

        assert_eq!(
            plugin.menu_bar(),
            "NoMux  Session  Pane  Tabs  Layout  Commands  Help"
        );
    }

    #[test]
    fn keyboard_opens_menu_and_selects_categories() {
        let mut plugin = NomuxAppShell::default();

        assert!(plugin.handle_key(
            &KeyWithModifier::new(BareKey::Char('m')).with_alt_modifier()
        ));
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
            .any(|segment| segment.text.contains("Attach / switch sessions")));
        assert!(segments.iter().any(|segment| segment.text.contains("F10") && segment.dim));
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
    fn pane_split_menu_items_dispatch_instead_of_hinting() {
        let mut plugin = NomuxAppShell {
            mode: Mode::MenuOpen,
            category: 1,
            item: 1,
            ..Default::default()
        };

        assert!(plugin.handle_key(&KeyWithModifier::new(BareKey::Enter)));
        assert_eq!(plugin.mode, Mode::HintOpen);
        assert_eq!(plugin.status, "Split right dispatched.");

        plugin.mode = Mode::MenuOpen;
        plugin.item = 2;
        assert!(plugin.handle_key(&KeyWithModifier::new(BareKey::Enter)));
        assert_eq!(plugin.status, "Split down dispatched.");
    }

    #[test]
    fn top_bar_click_opens_matching_category() {
        let mut plugin = NomuxAppShell::default();

        assert!(plugin.handle_mouse(&Mouse::LeftClick(0, 16)));

        assert_eq!(plugin.mode, Mode::MenuOpen);
        assert_eq!(CATEGORIES[plugin.category], Category::Pane);
    }

    #[test]
    fn menu_item_click_starts_session_picker_loading() {
        let mut plugin = NomuxAppShell {
            mode: Mode::MenuOpen,
            category: 0,
            ..Default::default()
        };

        assert!(plugin.handle_mouse(&Mouse::LeftClick(1, 5)));

        assert_eq!(plugin.mode, Mode::SessionPicker);
        assert!(plugin.status.contains("Loading sessions"));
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
        let mut plugin = NomuxAppShell::default();
        plugin.session_rows = parse_session_rows(
            r#"[{"display_name":"dev","backend_session":"nomux-dev","state":"running","layout":"simple"}]"#,
        )
        .unwrap();
        plugin.mode = Mode::SessionPicker;

        assert!(plugin.session_picker_line().contains("[dev running simple]"));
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
