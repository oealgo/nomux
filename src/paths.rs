use directories::ProjectDirs;
use std::{env, path::PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NomuxPaths {
    pub home_dir: PathBuf,
    pub metadata_dir: PathBuf,
    pub config_path: PathBuf,
    pub history_path: PathBuf,
}

impl NomuxPaths {
    pub fn resolve() -> anyhow::Result<Self> {
        if let Some(home) = env::var_os("NOMUX_HOME") {
            return Ok(Self::from_home(PathBuf::from(home)));
        }

        let dirs = ProjectDirs::from("", "", "nomux")
            .ok_or_else(|| anyhow::anyhow!("could not resolve platform data directory"))?;
        Ok(Self::from_home(dirs.data_local_dir().to_path_buf()))
    }

    pub fn from_home(home_dir: PathBuf) -> Self {
        Self {
            metadata_dir: home_dir.join("workspaces"),
            config_path: home_dir.join("config.toml"),
            history_path: home_dir.join("command-history.json"),
            home_dir,
        }
    }
}
