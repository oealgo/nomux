use anyhow::Result;
use clap::{Parser, Subcommand};
use nomux::{
    backend::zellij::ZellijBackend,
    commands::workspace::{DefaultAction, WorkspaceManager, WorkspaceSummary},
    config::load_config,
    metadata::ReconciledState,
    paths::NomuxPaths,
};

#[derive(Debug, Parser)]
#[command(
    name = "nomux",
    version,
    about = "Friendly terminal workspaces without mux pain"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    New {
        #[arg(long)]
        layout: Option<String>,
        #[arg(long)]
        detach: bool,
        name: Option<String>,
    },
    Attach {
        workspace: Option<String>,
    },
    Sessions,
    Start {
        template: String,
        #[arg(long)]
        detach: bool,
    },
    Kill {
        workspace: String,
        #[arg(long)]
        yes: bool,
    },
    Doctor,
}

pub fn run(cli: Cli) -> Result<()> {
    let paths = NomuxPaths::resolve()?;
    let command = cli.command;
    let config = if matches!(command, Some(Command::Doctor)) {
        None
    } else {
        Some(load_config(&paths.config_path)?)
    };
    let manager = WorkspaceManager::new(ZellijBackend::new("zellij"), paths.metadata_dir);

    match command {
        None => run_default(&manager),
        Some(Command::New {
            layout,
            detach,
            name,
        }) => {
            let name = name.unwrap_or_else(default_workspace_name);
            let layout = layout.unwrap_or_else(|| {
                config
                    .as_ref()
                    .expect("config is loaded for workspace commands")
                    .workspace
                    .default_layout
                    .clone()
            });
            if !detach {
                println!("Tip: Press NoMux for actions. Use NoMux d to detach safely.");
            }
            let metadata = manager.create_workspace(name, layout, detach)?;
            println!(
                "Created workspace {} ({})",
                metadata.display_name, metadata.backend_session
            );
            if detach {
                println!("Tip: Press NoMux for actions. Use NoMux d to detach safely.");
            }
            Ok(())
        }
        Some(Command::Attach { workspace }) => {
            let metadata = manager.attach_workspace(workspace.as_deref())?;
            println!("Attached workspace {}", metadata.display_name);
            Ok(())
        }
        Some(Command::Sessions) => {
            let sessions = manager.sessions()?;
            print_sessions(&sessions);
            Ok(())
        }
        Some(Command::Start { template, detach }) => {
            let layout = config
                .as_ref()
                .expect("config is loaded for workspace commands")
                .workspace
                .default_layout
                .clone();
            if !detach {
                println!("Tip: Press NoMux for actions. Use NoMux d to detach safely.");
            }
            let metadata = manager.create_workspace(template, layout, detach)?;
            println!(
                "Started workspace {} ({})",
                metadata.display_name, metadata.backend_session
            );
            if detach {
                println!("Tip: Press NoMux for actions. Use NoMux d to detach safely.");
            }
            Ok(())
        }
        Some(Command::Kill { workspace, yes }) => {
            let metadata = manager.kill_workspace(&workspace, yes)?;
            println!("Killed workspace {}", metadata.display_name);
            Ok(())
        }
        Some(Command::Doctor) => {
            let report = nomux::commands::doctor::build_report();
            nomux::commands::doctor::print_report(&report);
            Ok(())
        }
    }
}

fn run_default(manager: &WorkspaceManager<ZellijBackend>) -> Result<()> {
    match manager.default_action()? {
        DefaultAction::Empty => {
            println!("No NoMux workspaces found.");
            println!("Run `nomux new <name>` to create one.");
            println!("Tip: Press NoMux for actions. Use NoMux d to detach safely.");
        }
        DefaultAction::Attach(name) => {
            let metadata = manager.attach_workspace(Some(&name))?;
            println!("Attached workspace {}", metadata.display_name);
        }
        DefaultAction::Lobby(sessions) => {
            print_sessions(&sessions);
        }
    }
    Ok(())
}

fn print_sessions(sessions: &[WorkspaceSummary]) {
    if sessions.is_empty() {
        println!("No NoMux workspaces found.");
        return;
    }

    for session in sessions {
        println!(
            "{}\t{}\t{}\t{}",
            session.display_name,
            state_label(&session.state),
            session.layout,
            session.backend_session
        );
    }
}

fn state_label(state: &ReconciledState) -> &'static str {
    match state {
        ReconciledState::Normal => "running",
        ReconciledState::StaleMetadata => "stale",
        ReconciledState::UnmanagedBackendSession => "unmanaged",
    }
}

fn default_workspace_name() -> String {
    std::env::current_dir()
        .ok()
        .and_then(|path| {
            path.file_name()
                .map(|name| name.to_string_lossy().to_string())
        })
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| "default".to_string())
}
