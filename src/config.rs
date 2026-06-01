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
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct WorkspaceConfig {
    #[serde(default = "default_layout")]
    pub default_layout: String,
    #[serde(default = "default_true")]
    pub show_help_bar: bool,
    #[serde(default)]
    pub resume_last_session: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct UiConfig {
    #[serde(default)]
    pub control_entry: ControlEntry,
    #[serde(default = "default_true")]
    pub show_action_bar: bool,
    #[serde(default)]
    pub mouse: MouseMode,
    #[serde(default)]
    pub unicode: UnicodeMode,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ControlEntry {
    Auto,
    FunctionKey,
    Prefix,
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
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct PartialWorkspaceConfig {
    default_layout: Option<String>,
    show_help_bar: Option<bool>,
    resume_last_session: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct PartialUiConfig {
    control_entry: Option<ControlEntry>,
    show_action_bar: Option<bool>,
    mouse: Option<MouseMode>,
    unicode: Option<UnicodeMode>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            workspace: WorkspaceConfig::default(),
            ui: UiConfig::default(),
        }
    }
}

impl Default for WorkspaceConfig {
    fn default() -> Self {
        Self {
            default_layout: default_layout(),
            show_help_bar: true,
            resume_last_session: false,
        }
    }
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            control_entry: ControlEntry::Auto,
            show_action_bar: true,
            mouse: MouseMode::Auto,
            unicode: UnicodeMode::Auto,
        }
    }
}

impl Default for ControlEntry {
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

pub fn load_config(path: &Path) -> anyhow::Result<Config> {
    let mut config = Config::default();
    apply_config_file(&mut config, path)?;
    validate_config(&config).with_context(|| format!("invalid config at {}", path.display()))?;
    Ok(config)
}

pub fn load_config_with_project(user_path: &Path, project_path: &Path) -> anyhow::Result<Config> {
    let mut config = Config::default();
    apply_config_file(&mut config, user_path)?;
    apply_config_file(&mut config, project_path)?;
    validate_config(&config).with_context(|| {
        format!(
            "invalid config after applying {} and {}",
            user_path.display(),
            project_path.display()
        )
    })?;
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
    apply_partial_config(config, partial);
    Ok(())
}

fn apply_partial_config(config: &mut Config, partial: PartialConfig) {
    if let Some(default_layout) = partial.workspace.default_layout {
        config.workspace.default_layout = default_layout;
    }
    if let Some(show_help_bar) = partial.workspace.show_help_bar {
        config.workspace.show_help_bar = show_help_bar;
    }
    if let Some(resume_last_session) = partial.workspace.resume_last_session {
        config.workspace.resume_last_session = resume_last_session;
    }
    if let Some(control_entry) = partial.ui.control_entry {
        config.ui.control_entry = control_entry;
    }
    if let Some(show_action_bar) = partial.ui.show_action_bar {
        config.ui.show_action_bar = show_action_bar;
    }
    if let Some(mouse) = partial.ui.mouse {
        config.ui.mouse = mouse;
    }
    if let Some(unicode) = partial.ui.unicode {
        config.ui.unicode = unicode;
    }
}

fn validate_config(config: &Config) -> anyhow::Result<()> {
    ensure!(
        !config.workspace.default_layout.trim().is_empty(),
        "workspace.default_layout must not be empty"
    );
    Ok(())
}

fn default_layout() -> String {
    "simple".to_string()
}

fn default_true() -> bool {
    true
}
