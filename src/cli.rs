use anyhow::Result;
use clap::{Parser, Subcommand};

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
    match cli.command {
        None => {
            println!("NoMux session lobby spike");
            Ok(())
        }
        Some(Command::New {
            layout,
            detach,
            name,
        }) => {
            println!(
                "new workspace: name={} layout={} detach={}",
                name.unwrap_or_else(|| "default".to_string()),
                layout.unwrap_or_else(|| "simple".to_string()),
                detach
            );
            Ok(())
        }
        Some(Command::Attach { workspace }) => {
            println!(
                "attach workspace: {}",
                workspace.unwrap_or_else(|| "default".to_string())
            );
            Ok(())
        }
        Some(Command::Sessions) => {
            println!("sessions");
            Ok(())
        }
        Some(Command::Start { template, detach }) => {
            println!("start template: {template} detach={detach}");
            Ok(())
        }
        Some(Command::Kill { workspace, yes }) => {
            println!("kill workspace: {workspace} yes={yes}");
            Ok(())
        }
        Some(Command::Doctor) => {
            let report = nomux::commands::doctor::build_report();
            nomux::commands::doctor::print_report(&report);
            Ok(())
        }
    }
}
