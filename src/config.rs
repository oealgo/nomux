use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

use anyhow::{ensure, Context};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(default)]
    pub workspace: WorkspaceConfig,
    #[serde(default)]
    pub ui: UiConfig,
    #[serde(default)]
    pub saved_commands: Vec<SavedCommand>,
    #[serde(default)]
    pub saved_prompts: Vec<SavedPrompt>,
    #[serde(default)]
    pub pane_presets: Vec<PanePreset>,
    #[serde(default)]
    pub menu_entries: Vec<MenuEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct WorkspaceConfig {
    #[serde(default = "default_layout")]
    pub default_layout: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct UiConfig {
    #[serde(default = "default_true")]
    pub show_action_bar: bool,
    #[serde(default)]
    pub app_shell: AppShellMode,
    #[serde(default)]
    pub mouse: MouseMode,
    #[serde(default)]
    pub unicode: UnicodeMode,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SavedCommand {
    pub name: String,
    pub command: String,
    #[serde(default)]
    pub long_running: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SavedPrompt {
    pub name: String,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct PanePreset {
    pub name: String,
    #[serde(default)]
    pub command: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct MenuEntry {
    pub label: String,
    pub menu: String,
    pub command: String,
    #[serde(default = "default_true")]
    pub confirm: bool,
    #[serde(default)]
    pub danger: MenuEntryDanger,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MenuEntryDanger {
    Safe,
    Destructive,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MouseMode {
    Auto,
    Enabled,
    Disabled,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AppShellMode {
    Auto,
    Fallback,
    Plugin,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UnicodeMode {
    Auto,
    Enabled,
    Ascii,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct PartialConfig {
    #[serde(default)]
    workspace: PartialWorkspaceConfig,
    #[serde(default)]
    ui: PartialUiConfig,
    #[serde(default)]
    saved_commands: Vec<SavedCommand>,
    #[serde(default)]
    saved_prompts: Vec<SavedPrompt>,
    #[serde(default)]
    pane_presets: Vec<PanePreset>,
    #[serde(default)]
    menu_entries: Vec<MenuEntry>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct PartialWorkspaceConfig {
    default_layout: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct PartialUiConfig {
    show_action_bar: Option<bool>,
    app_shell: Option<AppShellMode>,
    mouse: Option<MouseMode>,
    unicode: Option<UnicodeMode>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            workspace: WorkspaceConfig::default(),
            ui: UiConfig::default(),
            saved_commands: Vec::new(),
            saved_prompts: Vec::new(),
            pane_presets: Vec::new(),
            menu_entries: Vec::new(),
        }
    }
}

impl Default for WorkspaceConfig {
    fn default() -> Self {
        Self {
            default_layout: default_layout(),
        }
    }
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            show_action_bar: true,
            app_shell: AppShellMode::Auto,
            mouse: MouseMode::Auto,
            unicode: UnicodeMode::Auto,
        }
    }
}

impl Default for AppShellMode {
    fn default() -> Self {
        Self::Auto
    }
}

impl Default for MouseMode {
    fn default() -> Self {
        Self::Auto
    }
}

impl Default for UnicodeMode {
    fn default() -> Self {
        Self::Auto
    }
}

impl Default for MenuEntryDanger {
    fn default() -> Self {
        Self::Safe
    }
}

pub fn load_config(path: &Path) -> anyhow::Result<Config> {
    let mut config = Config::default();
    apply_config_file(&mut config, path)?;
    Ok(config)
}

pub fn add_saved_command(path: &Path, command: SavedCommand) -> anyhow::Result<()> {
    validate_saved_command(&command)?;
    let mut config = load_config(path)?;
    upsert_saved_command(&mut config.saved_commands, command);
    write_config(path, &config)
}

pub fn remove_saved_command(path: &Path, name: &str) -> anyhow::Result<()> {
    let mut config = load_config(path)?;
    let original_len = config.saved_commands.len();
    config.saved_commands.retain(|command| command.name != name);
    ensure!(
        config.saved_commands.len() != original_len,
        "saved command '{name}' not found"
    );
    write_config(path, &config)
}

fn write_config(path: &Path, config: &Config) -> anyhow::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create config directory {}", parent.display()))?;
    }
    let text = toml::to_string_pretty(config).context("failed to serialize config")?;
    fs::write(path, text).with_context(|| format!("failed to write config at {}", path.display()))
}

pub fn load_config_with_project(user_path: &Path, project_path: &Path) -> anyhow::Result<Config> {
    let mut config = Config::default();
    apply_config_file(&mut config, user_path)?;
    apply_config_file(&mut config, project_path)?;
    Ok(config)
}

fn apply_config_file(config: &mut Config, path: &Path) -> anyhow::Result<()> {
    if !path.exists() {
        return Ok(());
    }
    let text = fs::read_to_string(path)
        .with_context(|| format!("failed to read config at {}", path.display()))?;
    let partial: PartialConfig = toml::from_str(&text)
        .with_context(|| format!("failed to parse config at {}", path.display()))?;
    validate_saved_commands(&partial.saved_commands)
        .with_context(|| format!("invalid saved commands at {}", path.display()))?;
    validate_saved_prompts(&partial.saved_prompts)
        .with_context(|| format!("invalid saved prompts at {}", path.display()))?;
    validate_pane_presets(&partial.pane_presets)
        .with_context(|| format!("invalid pane presets at {}", path.display()))?;
    validate_menu_entries(&partial.menu_entries)
        .with_context(|| format!("invalid menu entries at {}", path.display()))?;
    apply_partial_config(config, partial);
    validate_config(config).with_context(|| format!("invalid config at {}", path.display()))?;
    Ok(())
}

fn apply_partial_config(config: &mut Config, partial: PartialConfig) {
    if let Some(default_layout) = partial.workspace.default_layout {
        config.workspace.default_layout = default_layout;
    }
    if let Some(show_action_bar) = partial.ui.show_action_bar {
        config.ui.show_action_bar = show_action_bar;
    }
    if let Some(app_shell) = partial.ui.app_shell {
        config.ui.app_shell = app_shell;
    }
    if let Some(mouse) = partial.ui.mouse {
        config.ui.mouse = mouse;
    }
    if let Some(unicode) = partial.ui.unicode {
        config.ui.unicode = unicode;
    }
    for saved_command in partial.saved_commands {
        upsert_saved_command(&mut config.saved_commands, saved_command);
    }
    for saved_prompt in partial.saved_prompts {
        upsert_saved_prompt(&mut config.saved_prompts, saved_prompt);
    }
    for pane_preset in partial.pane_presets {
        upsert_pane_preset(&mut config.pane_presets, pane_preset);
    }
    for menu_entry in partial.menu_entries {
        upsert_menu_entry(&mut config.menu_entries, menu_entry);
    }
}

fn validate_config(config: &Config) -> anyhow::Result<()> {
    ensure!(
        !config.workspace.default_layout.trim().is_empty(),
        "workspace.default_layout must not be empty"
    );
    validate_saved_commands(&config.saved_commands)?;
    validate_saved_prompts(&config.saved_prompts)?;
    validate_pane_presets(&config.pane_presets)?;
    validate_menu_entries(&config.menu_entries)?;
    Ok(())
}

fn validate_saved_commands(commands: &[SavedCommand]) -> anyhow::Result<()> {
    let mut names = std::collections::HashSet::new();
    for command in commands {
        validate_saved_command(command)?;
        ensure!(
            names.insert(command.name.as_str()),
            "duplicate saved command name '{}'",
            command.name
        );
    }
    Ok(())
}

fn validate_saved_command(command: &SavedCommand) -> anyhow::Result<()> {
    ensure!(
        !command.name.trim().is_empty(),
        "saved command name must not be empty"
    );
    ensure!(
        !command.command.trim().is_empty(),
        "saved command '{}' command must not be empty",
        command.name
    );
    Ok(())
}

fn validate_saved_prompts(prompts: &[SavedPrompt]) -> anyhow::Result<()> {
    let mut names = std::collections::HashSet::new();
    for prompt in prompts {
        validate_saved_prompt(prompt)?;
        ensure!(
            names.insert(prompt.name.as_str()),
            "duplicate saved prompt name '{}'",
            prompt.name
        );
    }
    Ok(())
}

fn validate_saved_prompt(prompt: &SavedPrompt) -> anyhow::Result<()> {
    ensure!(
        !prompt.name.trim().is_empty(),
        "saved prompt name must not be empty"
    );
    ensure!(
        !prompt.text.trim().is_empty(),
        "saved prompt '{}' text must not be empty",
        prompt.name
    );
    Ok(())
}

fn validate_pane_presets(presets: &[PanePreset]) -> anyhow::Result<()> {
    let mut names = std::collections::HashSet::new();
    for preset in presets {
        validate_pane_preset(preset)?;
        ensure!(
            names.insert(preset.name.as_str()),
            "duplicate pane preset name '{}'",
            preset.name
        );
    }
    Ok(())
}

fn validate_pane_preset(preset: &PanePreset) -> anyhow::Result<()> {
    ensure!(
        !preset.name.trim().is_empty(),
        "pane preset name must not be empty"
    );
    if let Some(command) = &preset.command {
        ensure!(
            !command.trim().is_empty(),
            "pane preset '{}' command must not be empty",
            preset.name
        );
    }
    Ok(())
}

fn validate_menu_entries(entries: &[MenuEntry]) -> anyhow::Result<()> {
    let mut labels = std::collections::HashSet::new();
    for entry in entries {
        validate_menu_entry(entry)?;
        ensure!(
            labels.insert(entry.label.as_str()),
            "duplicate menu entry label '{}'",
            entry.label
        );
    }
    Ok(())
}

fn validate_menu_entry(entry: &MenuEntry) -> anyhow::Result<()> {
    ensure!(
        !entry.label.trim().is_empty(),
        "menu entry label must not be empty"
    );
    ensure!(
        entry.menu == "Commands",
        "menu entry '{}' menu must be one of: Commands",
        entry.label
    );
    ensure!(
        !entry.command.trim().is_empty(),
        "menu entry '{}' command must not be empty",
        entry.label
    );
    ensure!(
        entry.danger != MenuEntryDanger::Destructive || entry.confirm,
        "menu entry '{}' with danger = \"destructive\" requires confirm = true",
        entry.label
    );
    Ok(())
}

fn upsert_saved_command(commands: &mut Vec<SavedCommand>, command: SavedCommand) {
    if let Some(existing) = commands
        .iter_mut()
        .find(|existing| existing.name == command.name)
    {
        *existing = command;
    } else {
        commands.push(command);
    }
}

fn upsert_saved_prompt(prompts: &mut Vec<SavedPrompt>, prompt: SavedPrompt) {
    if let Some(existing) = prompts
        .iter_mut()
        .find(|existing| existing.name == prompt.name)
    {
        *existing = prompt;
    } else {
        prompts.push(prompt);
    }
}

fn upsert_pane_preset(presets: &mut Vec<PanePreset>, preset: PanePreset) {
    if let Some(existing) = presets
        .iter_mut()
        .find(|existing| existing.name == preset.name)
    {
        *existing = preset;
    } else {
        presets.push(preset);
    }
}

fn upsert_menu_entry(entries: &mut Vec<MenuEntry>, entry: MenuEntry) {
    if let Some(existing) = entries
        .iter_mut()
        .find(|existing| existing.label == entry.label)
    {
        *existing = entry;
    } else {
        entries.push(entry);
    }
}

fn default_layout() -> String {
    "simple".to_string()
}

fn default_true() -> bool {
    true
}
