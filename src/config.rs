use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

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
    if !path.exists() {
        return Ok(Config::default());
    }
    let text = fs::read_to_string(path)?;
    Ok(toml::from_str(&text)?)
}

fn default_layout() -> String {
    "simple".to_string()
}

fn default_true() -> bool {
    true
}
