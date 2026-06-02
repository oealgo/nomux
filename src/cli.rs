use anyhow::{bail, Result};
use clap::{Parser, Subcommand};
use nomux::{
    backend::{zellij::ZellijBackend, PaneDirection, ResizeAmount, SplitDirection},
    commands::workspace::{DefaultAction, WorkspaceManager, WorkspaceSummary},
    config::{
        add_saved_command, load_config_with_project, remove_saved_command, Config, MouseMode,
        SavedCommand, UnicodeMode,
    },
    control::{
        actions::{essential_actions, Action},
        executor::{execute_action, ActionOutcome},
        panels::{render_help_panel, render_layout_panel, PanelGlyphMode},
        render::{render_action_bar, render_action_bar_with_context, ActionBarContext, GlyphMode},
    },
    history::{append_history, read_history, CommandHistoryEntry},
    layouts::{
        builtin_layout, materialize_zellij_config, quick_layout_path_with_action_bar,
        resolve_layout_reference_with_context, BuiltinLayoutContext, BUILTIN_LAYOUTS,
    },
    metadata::ReconciledState,
    paths::NomuxPaths,
    shell::quote_command_arg,
};
use std::io::IsTerminal;

#[derive(Debug, Parser)]
#[command(
    name = "nomux",
    version,
    about = "Friendly terminal workspaces without mux pain",
    disable_help_subcommand = true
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
    Cleanup {
        workspace: String,
        #[arg(long)]
        yes: bool,
    },
    Action {
        #[arg(long)]
        workspace: Option<String>,
        #[command(subcommand)]
        action: ActionCommand,
    },
    Command {
        #[command(subcommand)]
        command: SavedCommandCommand,
    },
    Pane {
        #[command(subcommand)]
        command: PaneCommand,
    },
    Preset {
        #[command(subcommand)]
        command: PanePresetCommand,
    },
    Palette {
        #[arg(long)]
        query: Option<String>,
        #[arg(long)]
        run: Option<String>,
        #[arg(long)]
        workspace: Option<String>,
    },
    Layout {
        #[command(subcommand)]
        command: LayoutCommand,
    },
    Help {
        topic: Option<String>,
    },
    Version,
    Doctor,
}

#[derive(Debug, Clone, Subcommand)]
pub enum ActionCommand {
    NewShell,
    Run {
        #[arg(required = true, trailing_var_arg = true, allow_hyphen_values = true)]
        command: Vec<String>,
    },
    SplitRight,
    SplitDown,
    Resize {
        amount: String,
        direction: Option<String>,
    },
    Zoom,
    FocusNext,
    FocusPrevious,
    Focus {
        direction: String,
    },
    Layout {
        shape: String,
    },
    ClosePane {
        #[arg(long)]
        yes: bool,
    },
    Rename {
        label: String,
    },
    Detach,
    Bar {
        #[arg(long, default_value_t = 80)]
        width: usize,
        #[arg(long)]
        ascii: bool,
        #[arg(long)]
        workspace_name: Option<String>,
        #[arg(long)]
        pane_count: Option<usize>,
        #[arg(long)]
        mouse: Option<String>,
    },
    Layouts,
    Help,
}

#[derive(Debug, Subcommand)]
pub enum SavedCommandCommand {
    List,
    History,
    Add {
        name: String,
        #[arg(long)]
        long_running: bool,
        #[arg(required = true, trailing_var_arg = true, allow_hyphen_values = true)]
        command: Vec<String>,
    },
    Remove {
        name: String,
    },
    Pick {
        #[arg(long)]
        query: Option<String>,
        #[arg(long)]
        run: Option<String>,
        #[arg(long)]
        workspace: Option<String>,
    },
    Run {
        name: String,
        #[arg(long)]
        workspace: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
pub enum PaneCommand {
    Preset {
        #[command(subcommand)]
        command: PanePresetCommand,
    },
}

#[derive(Debug, Subcommand)]
pub enum PanePresetCommand {
    List,
    Run {
        name: String,
        #[arg(long)]
        workspace: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
pub enum LayoutCommand {
    List,
    Preview { name: String },
}

pub fn run(cli: Cli) -> Result<()> {
    let paths = NomuxPaths::resolve()?;
    let command = cli.command;
    let config = if matches!(command, Some(Command::Doctor)) {
        None
    } else {
        Some(load_config_with_project(
            &paths.config_path,
            &project_config_path(),
        )?)
    };
    let backend = if matches!(command, Some(Command::Doctor | Command::Version)) {
        ZellijBackend::new("zellij")
    } else {
        let mouse = config
            .as_ref()
            .map(|config| config.ui.mouse.clone())
            .unwrap_or(MouseMode::Auto);
        let show_action_bar = config
            .as_ref()
            .map(|config| config.ui.show_action_bar)
            .unwrap_or(true);
        let zellij_config = materialize_zellij_config(&paths, mouse, show_action_bar)?;
        ZellijBackend::with_config("zellij", zellij_config)
    };
    let manager = WorkspaceManager::new(backend.clone(), paths.metadata_dir.clone());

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
            let layout = resolve_layout_reference_with_context(
                &paths,
                &layout,
                Some(BuiltinLayoutContext {
                    workspace_name: name.clone(),
                    mouse: config
                        .as_ref()
                        .expect("config is loaded for workspace commands")
                        .ui
                        .mouse
                        .clone(),
                }),
                config
                    .as_ref()
                    .expect("config is loaded for workspace commands")
                    .ui
                    .show_action_bar,
            )?;
            if !detach {
                print_first_run_tip();
            }
            let metadata = manager.create_workspace_with_action_bar(
                name,
                layout,
                detach,
                config
                    .as_ref()
                    .expect("config is loaded for workspace commands")
                    .ui
                    .show_action_bar,
            )?;
            println!(
                "Created workspace {} ({})",
                metadata.display_name, metadata.backend_session
            );
            if detach {
                println!(
                    "Reconnect with: nomux attach {}",
                    quote_command_arg(&metadata.display_name)
                );
                print_first_run_tip();
            }
            Ok(())
        }
        Some(Command::Attach { workspace }) => {
            let metadata = manager.attach_workspace(workspace.as_deref())?;
            println!("Attached workspace {}", metadata.display_name);
            Ok(())
        }
        Some(Command::Sessions) => {
            let report = manager.session_report()?;
            print_backend_warning(report.backend_warning.as_deref());
            print_sessions(&report.sessions);
            print_session_guidance(&report.sessions);
            Ok(())
        }
        Some(Command::Start { template, detach }) => {
            let default_layout = config
                .as_ref()
                .expect("config is loaded for workspace commands")
                .workspace
                .default_layout
                .clone();
            let layout = resolve_start_template(&template, default_layout)?;
            let layout = resolve_layout_reference_with_context(
                &paths,
                &layout,
                Some(BuiltinLayoutContext {
                    workspace_name: template.clone(),
                    mouse: config
                        .as_ref()
                        .expect("config is loaded for workspace commands")
                        .ui
                        .mouse
                        .clone(),
                }),
                config
                    .as_ref()
                    .expect("config is loaded for workspace commands")
                    .ui
                    .show_action_bar,
            )?;
            if !detach {
                print_first_run_tip();
            }
            let metadata = manager.create_workspace_with_action_bar(
                template,
                layout,
                detach,
                config
                    .as_ref()
                    .expect("config is loaded for workspace commands")
                    .ui
                    .show_action_bar,
            )?;
            println!(
                "Started workspace {} ({})",
                metadata.display_name, metadata.backend_session
            );
            if detach {
                println!(
                    "Reconnect with: nomux attach {}",
                    quote_command_arg(&metadata.display_name)
                );
                print_first_run_tip();
            }
            Ok(())
        }
        Some(Command::Kill { workspace, yes }) => {
            let metadata = manager.kill_workspace(&workspace, yes)?;
            println!("Killed workspace {}", metadata.display_name);
            Ok(())
        }
        Some(Command::Cleanup { workspace, yes }) => {
            let metadata = manager.cleanup_stale_workspace(&workspace, yes)?;
            println!(
                "Removed stale workspace metadata for {}",
                metadata.display_name
            );
            Ok(())
        }
        Some(Command::Action { workspace, action }) => run_action(
            &manager,
            &backend,
            config
                .as_ref()
                .expect("config is loaded for action commands"),
            &paths,
            workspace.as_deref(),
            action,
        ),
        Some(Command::Command { command }) => run_saved_command_command(
            &manager,
            &backend,
            config
                .as_ref()
                .expect("config is loaded for saved command commands"),
            &paths,
            command,
        ),
        Some(Command::Pane { command }) => run_pane_command(
            &manager,
            &backend,
            config.as_ref().expect("config is loaded for pane commands"),
            &paths,
            command,
        ),
        Some(Command::Preset { command }) => run_pane_preset_command(
            &manager,
            &backend,
            config
                .as_ref()
                .expect("config is loaded for preset commands"),
            &paths,
            command,
        ),
        Some(Command::Palette {
            query,
            run,
            workspace,
        }) => run_palette_command(
            &manager,
            &backend,
            config
                .as_ref()
                .expect("config is loaded for palette commands"),
            &paths,
            query.as_deref(),
            run.as_deref(),
            workspace.as_deref(),
        ),
        Some(Command::Layout { command }) => run_layout_command(command),
        Some(Command::Help { topic }) => print_help_topic(topic.as_deref()),
        Some(Command::Version) => {
            println!("{}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Some(Command::Doctor) => {
            let report = nomux::commands::doctor::build_report();
            nomux::commands::doctor::print_report(&report);
            Ok(())
        }
    }
}

fn run_layout_command(command: LayoutCommand) -> Result<()> {
    match command {
        LayoutCommand::List => {
            for layout in BUILTIN_LAYOUTS {
                println!("{}\t{}", layout.name, layout.description);
            }
            Ok(())
        }
        LayoutCommand::Preview { name } => {
            let layout = builtin_layout(&name)?;
            println!("Layout: {}", layout.name);
            println!("{}", layout.description);
            println!();
            print!("{}", layout.contents);
            Ok(())
        }
    }
}

fn print_help_topic(topic: Option<&str>) -> Result<()> {
    match topic.unwrap_or("topics") {
        "topics" => {
            println!("NoMux help topics");
            println!("  actions   Pane actions, F-keys, and confirmation behavior");
            println!("  commands  Saved/custom command workflows");
            println!("  panes     Saved pane presets");
            println!("  presets   Shortcut alias for pane presets");
            println!("  palette   Search actions, sessions, commands, presets, layouts, and help");
            println!("  terminal  Terminal compatibility and fallback checks");
            println!("  layouts   Built-in layouts and workspace starts");
            println!("  config    User/project config precedence");
            Ok(())
        }
        "actions" => {
            println!("Actions");
            println!("Visible controls and command fallbacks");
            println!("  F1 Help           nomux action help");
            println!("  F2 New Pane       nomux action new-shell");
            println!("  F3 Split Right    nomux action split-right");
            println!("  F4 Split Down     nomux action split-down");
            println!("  F5 Rename         nomux action rename <label>");
            println!("  Alt+Arrow Focus   nomux action focus <left|right|up|down>");
            println!("  F7 Focus Next     nomux action focus-next");
            println!("  F8 Zoom           nomux action zoom");
            println!("  Resize Pane       nomux action resize increase right");
            println!("  F9 Layouts        nomux action layouts");
            println!("  Apply Layout      nomux action layout 2x1|1x2|2x2");
            println!("  F10 Leave         Return later with: nomux");
            println!("  F6 Close Pane...  nomux action close-pane --yes");
            println!("  F6 close pane may terminate the command running there");
            println!("  CLI close still requires: nomux action close-pane --yes");
            println!("  F-keys not working? Run `nomux help terminal` for fallbacks.");
            Ok(())
        }
        "commands" => {
            println!("Commands");
            println!("  nomux palette");
            println!("  nomux palette --query split");
            println!("  nomux palette --run logs --workspace <workspace>");
            println!("  nomux command list");
            println!("  nomux command history");
            println!("  nomux command pick");
            println!("  nomux command pick --query test");
            println!("  nomux command add tests -- cargo test");
            println!("  nomux command run tests --workspace <workspace>");
            println!("  nomux command remove tests");
            Ok(())
        }
        "panes" => {
            println!("Panes");
            println!("  nomux pane preset list");
            println!("  nomux pane preset run logs --workspace <workspace>");
            println!("  nomux preset list");
            println!("  nomux preset run logs --workspace <workspace>");
            println!("  presets without a command open a shell pane");
            Ok(())
        }
        "palette" => {
            println!("Palette");
            println!("  nomux palette");
            println!("  nomux palette --query split");
            println!("  nomux palette --query mouse");
            println!("  nomux palette --query f12");
            println!("  nomux palette --query running");
            println!("  nomux palette --run logs --workspace <workspace>");
            println!("  rows show type, label, and the exact command to run");
            Ok(())
        }
        "terminal" => {
            println!("Terminal");
            println!("F-keys or Alt+Arrows not working?");
            println!("  nomux help actions");
            println!("  nomux action split-right");
            println!("  nomux action split-down");
            println!("  nomux action focus-next");
            println!("  nomux action focus left");
            println!("Mouse not behaving?");
            println!("  Click panes to focus when supported.");
            println!("  Drag pane borders to resize when supported.");
            println!("  Keyboard fallback: Alt+Arrow or F7 changes focus without mouse.");
            println!(
                "  Mouse wheel behavior depends on terminal, Zellij mode, and focused program."
            );
            println!("  F12 toggles Zellij mouse mode for this client.");
            println!(
                "  Hold Shift to let the terminal select/copy text while mouse mode is enabled."
            );
            println!(
                "  Set mouse = \"disabled\" if this terminal needs normal selection by default."
            );
            println!(
                "  NoMux cannot detect live mouse capture state from a detached CLI command yet."
            );
            println!(
                "  This is keybinding-only; Zellij 0.43.1 has no `zellij action toggle-mouse-mode` CLI fallback."
            );
            println!("  copy and scrollback stay with the terminal emulator.");
            println!("Compatibility checks:");
            println!("  nomux doctor");
            println!("  NO_COLOR=1 nomux doctor");
            println!("  TERM=dumb nomux doctor");
            println!("  unicode = \"ascii\"");
            println!("  mouse = \"disabled\"");
            println!("  nomux action bar --width 40 --ascii");
            println!("Recovery:");
            println!("  nomux command history");
            println!("  Re-run saved commands with: nomux command run <name>");
            Ok(())
        }
        "layouts" => {
            println!("Layouts");
            println!("  nomux new --layout simple --detach");
            println!("  nomux new --layout default --detach");
            println!("  nomux new --layout dev --detach");
            println!("  nomux new --layout grid --detach");
            println!("  nomux start monitor --detach");
            println!("  F9 opens layout help inside a workspace");
            println!("  Alt+1 applies side-by-side, Alt+2 stacked, Alt+4 grid when Zellij supports runtime layout override");
            println!("  nomux action layout 2x1");
            println!("  nomux action layout 1x2");
            println!("  nomux action layout 2x2");
            Ok(())
        }
        "config" => {
            println!("Config");
            println!("  1. CLI flags");
            println!("  2. .nomux/config.toml");
            println!("  3. user config under NOMUX_HOME or platform data directory");
            println!("  4. built-in defaults");
            Ok(())
        }
        other => {
            anyhow::bail!(
                "unknown help topic '{other}'; available topics: actions, commands, panes, palette, terminal, layouts, config"
            )
        }
    }
}

fn run_pane_command(
    manager: &WorkspaceManager<ZellijBackend>,
    backend: &ZellijBackend,
    config: &Config,
    paths: &NomuxPaths,
    command: PaneCommand,
) -> Result<()> {
    match command {
        PaneCommand::Preset { command } => {
            run_pane_preset_command(manager, backend, config, paths, command)
        }
    }
}

fn run_pane_preset_command(
    manager: &WorkspaceManager<ZellijBackend>,
    backend: &ZellijBackend,
    config: &Config,
    paths: &NomuxPaths,
    command: PanePresetCommand,
) -> Result<()> {
    match command {
        PanePresetCommand::List => {
            if config.pane_presets.is_empty() {
                println!("No pane presets found.");
                return Ok(());
            }
            for preset in &config.pane_presets {
                if let Some(command) = &preset.command {
                    println!("{}\tcommand\t{}", preset.name, command);
                } else {
                    println!("{}\tshell", preset.name);
                }
            }
            Ok(())
        }
        PanePresetCommand::Run { name, workspace } => {
            run_pane_preset_by_name(manager, backend, config, paths, workspace.as_deref(), &name)
        }
    }
}

fn run_pane_preset_by_name(
    manager: &WorkspaceManager<ZellijBackend>,
    backend: &ZellijBackend,
    config: &Config,
    paths: &NomuxPaths,
    workspace: Option<&str>,
    name: &str,
) -> Result<()> {
    let preset = config
        .pane_presets
        .iter()
        .find(|preset| preset.name == name)
        .ok_or_else(|| anyhow::anyhow!("pane preset '{name}' not found"))?;

    if let Some(command) = &preset.command {
        let argv = parse_saved_command_words(command)
            .map_err(|err| anyhow::anyhow!("pane preset '{}' is invalid: {err}", preset.name))?;
        if argv.is_empty() || argv.iter().any(|part| part.trim().is_empty()) {
            anyhow::bail!("pane preset '{}' has no executable argv", preset.name);
        }
        println!("Running pane preset {}: {}", preset.name, command);
        run_action(
            manager,
            backend,
            config,
            paths,
            workspace,
            ActionCommand::Run { command: argv },
        )?;
    } else {
        println!("Opening pane preset {}: shell", preset.name);
        run_action(
            manager,
            backend,
            config,
            paths,
            workspace,
            ActionCommand::NewShell,
        )?;
    }
    if let Some(workspace) = workspace {
        println!("Preset applied to {workspace}");
    } else {
        println!("Preset applied.");
    }
    Ok(())
}

fn run_saved_command_command(
    manager: &WorkspaceManager<ZellijBackend>,
    backend: &ZellijBackend,
    config: &Config,
    paths: &NomuxPaths,
    command: SavedCommandCommand,
) -> Result<()> {
    match command {
        SavedCommandCommand::List => {
            if config.saved_commands.is_empty() {
                println!("No saved commands found.");
                return Ok(());
            }
            for saved_command in &config.saved_commands {
                if saved_command.long_running {
                    println!(
                        "{}\tlong-running\t{}",
                        saved_command.name, saved_command.command
                    );
                } else {
                    println!("{}\t{}", saved_command.name, saved_command.command);
                }
            }
            Ok(())
        }
        SavedCommandCommand::History => print_command_history(&paths.history_path),
        SavedCommandCommand::Add {
            name,
            long_running,
            command,
        } => {
            let command = format_command_argv(&command);
            add_saved_command(
                &paths.config_path,
                SavedCommand {
                    name: name.clone(),
                    command: command.clone(),
                    long_running,
                },
            )?;
            println!("Saved command {name}: {command}");
            Ok(())
        }
        SavedCommandCommand::Remove { name } => {
            remove_saved_command(&paths.config_path, &name)?;
            println!("Removed saved command {name}");
            Ok(())
        }
        SavedCommandCommand::Pick {
            query,
            run,
            workspace,
        } => {
            print_command_picker(config, query.as_deref());
            if let Some(name) = run {
                run_saved_command_by_name(
                    manager,
                    backend,
                    config,
                    paths,
                    &paths.history_path,
                    workspace.as_deref(),
                    &name,
                )
            } else {
                Ok(())
            }
        }
        SavedCommandCommand::Run { name, workspace } => run_saved_command_by_name(
            manager,
            backend,
            config,
            paths,
            &paths.history_path,
            workspace.as_deref(),
            &name,
        ),
    }
}

fn print_command_history(path: &std::path::Path) -> Result<()> {
    let entries = read_history(path)?;
    if entries.is_empty() {
        println!("No command history found.");
        return Ok(());
    }

    for entry in entries.iter().rev() {
        println!("{}\t{}\t{}", entry.label, entry.workspace, entry.command);
    }
    Ok(())
}

fn print_command_picker(config: &Config, query: Option<&str>) {
    println!("Saved commands");
    let query = query.filter(|query| !query.trim().is_empty());
    if let Some(query) = query {
        println!("Query: {query}");
    }

    let commands = picker_commands(&config.saved_commands, query);
    if commands.is_empty() {
        if let Some(query) = query {
            if config.saved_commands.is_empty() {
                println!("No saved commands found.");
            } else {
                println!("No saved commands matched query {query}.");
            }
        } else {
            println!("No saved commands found.");
        }
    } else {
        for saved_command in commands {
            if saved_command.long_running {
                println!(
                    "{}\tlong-running\t{}",
                    saved_command.name, saved_command.command
                );
            } else {
                println!("{}\t{}", saved_command.name, saved_command.command);
            }
        }
    }
    println!("Custom command");
    println!("Run a one-off command with: nomux action run -- <command> [args...]");
}

#[derive(Debug, Clone)]
struct PaletteEntry {
    kind: &'static str,
    label: String,
    command: String,
    executable: PaletteExecutable,
}

#[derive(Debug, Clone)]
enum PaletteExecutable {
    Action(ActionCommand),
    SavedCommand(String),
    PanePreset(String),
    AttachSession(String),
    HelpTopic(String),
    LayoutPreview(String),
    Instruction(String),
    None,
}

fn run_palette_command(
    manager: &WorkspaceManager<ZellijBackend>,
    backend: &ZellijBackend,
    config: &Config,
    paths: &NomuxPaths,
    query: Option<&str>,
    run: Option<&str>,
    workspace: Option<&str>,
) -> Result<()> {
    let report = manager.session_report()?;
    print_backend_warning(report.backend_warning.as_deref());
    let entries = palette_entries(config, &report.sessions);

    if let Some(run_query) = run {
        let entry = select_palette_entry(&entries, run_query)
            .ok_or_else(|| anyhow::anyhow!("no palette entry matched '{run_query}'"))?;
        return run_palette_entry(manager, backend, config, paths, workspace, entry);
    }

    print_palette_entries(&entries, query);
    Ok(())
}

fn print_palette_entries(entries: &[PaletteEntry], query: Option<&str>) {
    let query = query.filter(|query| !query.trim().is_empty());
    if let Some(query) = query {
        println!("Query: {query}");
    }

    let matches = matching_palette_entries(entries, query);
    if matches.is_empty() {
        if let Some(query) = query {
            println!("No palette entries matched query {query}.");
        } else {
            println!("No palette entries found.");
        }
        return;
    }

    for entry in matches {
        println!("{}\t{}\t{}", entry.kind, entry.label, entry.command);
    }
}

fn run_palette_entry(
    manager: &WorkspaceManager<ZellijBackend>,
    backend: &ZellijBackend,
    config: &Config,
    paths: &NomuxPaths,
    workspace: Option<&str>,
    entry: &PaletteEntry,
) -> Result<()> {
    match &entry.executable {
        PaletteExecutable::Action(action) => {
            run_action(manager, backend, config, paths, workspace, action.clone())
        }
        PaletteExecutable::SavedCommand(name) => run_saved_command_by_name(
            manager,
            backend,
            config,
            paths,
            &paths.history_path,
            workspace,
            name,
        ),
        PaletteExecutable::PanePreset(name) => {
            run_pane_preset_by_name(manager, backend, config, paths, workspace, name)
        }
        PaletteExecutable::AttachSession(name) => {
            let metadata = manager.attach_workspace(Some(name))?;
            println!("Attached workspace {}", metadata.display_name);
            Ok(())
        }
        PaletteExecutable::HelpTopic(topic) => print_help_topic(Some(topic)),
        PaletteExecutable::LayoutPreview(name) => {
            run_layout_command(LayoutCommand::Preview { name: name.clone() })
        }
        PaletteExecutable::Instruction(instruction) => anyhow::bail!("{instruction}"),
        PaletteExecutable::None => anyhow::bail!(
            "palette entry '{}' is discoverable only; run {} manually",
            entry.label,
            entry.command
        ),
    }
}

fn select_palette_entry<'a>(entries: &'a [PaletteEntry], query: &str) -> Option<&'a PaletteEntry> {
    matching_palette_entries(entries, Some(query))
        .into_iter()
        .next()
}

fn matching_palette_entries<'a>(
    entries: &'a [PaletteEntry],
    query: Option<&str>,
) -> Vec<&'a PaletteEntry> {
    let Some(query) = query.map(str::trim).filter(|query| !query.is_empty()) else {
        return entries.iter().collect();
    };

    let mut scored: Vec<_> = entries
        .iter()
        .filter_map(|entry| palette_score(entry, query).map(|score| (score, entry)))
        .collect();
    scored.sort_by(|(left_score, left), (right_score, right)| {
        left_score
            .cmp(right_score)
            .then_with(|| left.kind.cmp(right.kind))
            .then_with(|| left.label.cmp(&right.label))
    });
    scored.into_iter().map(|(_, entry)| entry).collect()
}

fn palette_score(entry: &PaletteEntry, query: &str) -> Option<usize> {
    [entry.kind, entry.label.as_str(), entry.command.as_str()]
        .iter()
        .filter_map(|candidate| fuzzy_score(candidate, query))
        .min()
}

fn palette_entries(config: &Config, sessions: &[WorkspaceSummary]) -> Vec<PaletteEntry> {
    let mut entries = Vec::new();
    entries.extend(action_palette_entries());
    entries.extend(sessions.iter().filter_map(session_palette_entry));
    entries.extend(config.saved_commands.iter().map(|command| PaletteEntry {
        kind: "command",
        label: command.name.clone(),
        command: format!(
            "nomux command run {} --workspace <workspace>",
            quote_command_arg(&command.name)
        ),
        executable: PaletteExecutable::SavedCommand(command.name.clone()),
    }));
    entries.extend(config.pane_presets.iter().map(|preset| PaletteEntry {
        kind: "preset",
        label: preset.name.clone(),
        command: format!(
            "nomux preset run {} --workspace <workspace>",
            quote_command_arg(&preset.name)
        ),
        executable: PaletteExecutable::PanePreset(preset.name.clone()),
    }));
    entries.extend(BUILTIN_LAYOUTS.iter().map(|layout| PaletteEntry {
        kind: "layout",
        label: layout.name.to_string(),
        command: format!("nomux new --layout {} [name]", layout.name),
        executable: PaletteExecutable::LayoutPreview(layout.name.to_string()),
    }));
    for topic in [
        "actions", "commands", "panes", "palette", "terminal", "layouts", "config",
    ] {
        entries.push(PaletteEntry {
            kind: "help",
            label: topic.to_string(),
            command: format!("nomux help {topic}"),
            executable: PaletteExecutable::HelpTopic(topic.to_string()),
        });
    }
    entries.push(PaletteEntry {
        kind: "help",
        label: "mouse".to_string(),
        command: "nomux help terminal".to_string(),
        executable: PaletteExecutable::HelpTopic("terminal".to_string()),
    });
    entries.push(PaletteEntry {
        kind: "help",
        label: "f12 mouse".to_string(),
        command: "nomux help terminal".to_string(),
        executable: PaletteExecutable::HelpTopic("terminal".to_string()),
    });
    entries
}

fn session_palette_entry(session: &WorkspaceSummary) -> Option<PaletteEntry> {
    (session.state == ReconciledState::Normal).then(|| PaletteEntry {
        kind: "session",
        label: session.display_name.clone(),
        command: format!("nomux attach {}", quote_command_arg(&session.display_name)),
        executable: PaletteExecutable::AttachSession(session.display_name.clone()),
    })
}

fn action_palette_entries() -> Vec<PaletteEntry> {
    vec![
        PaletteEntry {
            kind: "action",
            label: "new-shell".to_string(),
            command: "nomux action new-shell".to_string(),
            executable: PaletteExecutable::Action(ActionCommand::NewShell),
        },
        PaletteEntry {
            kind: "action",
            label: "split-right".to_string(),
            command: "nomux action split-right".to_string(),
            executable: PaletteExecutable::Action(ActionCommand::SplitRight),
        },
        PaletteEntry {
            kind: "action",
            label: "split-down".to_string(),
            command: "nomux action split-down".to_string(),
            executable: PaletteExecutable::Action(ActionCommand::SplitDown),
        },
        PaletteEntry {
            kind: "action",
            label: "focus-next".to_string(),
            command: "nomux action focus-next".to_string(),
            executable: PaletteExecutable::Action(ActionCommand::FocusNext),
        },
        PaletteEntry {
            kind: "action",
            label: "focus-left".to_string(),
            command: "nomux action focus left".to_string(),
            executable: PaletteExecutable::Action(ActionCommand::Focus {
                direction: "left".to_string(),
            }),
        },
        PaletteEntry {
            kind: "action",
            label: "focus-right".to_string(),
            command: "nomux action focus right".to_string(),
            executable: PaletteExecutable::Action(ActionCommand::Focus {
                direction: "right".to_string(),
            }),
        },
        PaletteEntry {
            kind: "action",
            label: "focus-up".to_string(),
            command: "nomux action focus up".to_string(),
            executable: PaletteExecutable::Action(ActionCommand::Focus {
                direction: "up".to_string(),
            }),
        },
        PaletteEntry {
            kind: "action",
            label: "focus-down".to_string(),
            command: "nomux action focus down".to_string(),
            executable: PaletteExecutable::Action(ActionCommand::Focus {
                direction: "down".to_string(),
            }),
        },
        PaletteEntry {
            kind: "action",
            label: "zoom".to_string(),
            command: "nomux action zoom".to_string(),
            executable: PaletteExecutable::Action(ActionCommand::Zoom),
        },
        PaletteEntry {
            kind: "action",
            label: "resize-right".to_string(),
            command: "nomux action resize increase right".to_string(),
            executable: PaletteExecutable::Action(ActionCommand::Resize {
                amount: "increase".to_string(),
                direction: Some("right".to_string()),
            }),
        },
        PaletteEntry {
            kind: "action",
            label: "rename-pane".to_string(),
            command: "nomux action rename <label>".to_string(),
            executable: PaletteExecutable::None,
        },
        PaletteEntry {
            kind: "action",
            label: "f5 rename".to_string(),
            command: "nomux action rename <label>".to_string(),
            executable: PaletteExecutable::None,
        },
        PaletteEntry {
            kind: "action",
            label: "close-pane".to_string(),
            command: "nomux action close-pane --yes".to_string(),
            executable: PaletteExecutable::None,
        },
        PaletteEntry {
            kind: "action",
            label: "detach".to_string(),
            command: "press F10 in a NoMux-created session".to_string(),
            executable: PaletteExecutable::Instruction(
                "press F10 in a NoMux-created session to detach; `nomux action detach` is unsupported by the current Zellij action API".to_string(),
            ),
        },
        PaletteEntry {
            kind: "action",
            label: "action-help".to_string(),
            command: "nomux action help".to_string(),
            executable: PaletteExecutable::Action(ActionCommand::Help),
        },
        PaletteEntry {
            kind: "action",
            label: "layout side by side".to_string(),
            command: "nomux action layout 2x1".to_string(),
            executable: PaletteExecutable::Action(ActionCommand::Layout {
                shape: "2x1".to_string(),
            }),
        },
        PaletteEntry {
            kind: "action",
            label: "layout stacked".to_string(),
            command: "nomux action layout 1x2".to_string(),
            executable: PaletteExecutable::Action(ActionCommand::Layout {
                shape: "1x2".to_string(),
            }),
        },
        PaletteEntry {
            kind: "action",
            label: "layout grid".to_string(),
            command: "nomux action layout 2x2".to_string(),
            executable: PaletteExecutable::Action(ActionCommand::Layout {
                shape: "2x2".to_string(),
            }),
        },
        PaletteEntry {
            kind: "action",
            label: "run-command".to_string(),
            command: "nomux action run -- <command> [args...]".to_string(),
            executable: PaletteExecutable::None,
        },
    ]
}

fn picker_commands<'a>(commands: &'a [SavedCommand], query: Option<&str>) -> Vec<&'a SavedCommand> {
    let Some(query) = query.map(str::trim).filter(|query| !query.is_empty()) else {
        return commands.iter().collect();
    };

    let mut scored: Vec<_> = commands
        .iter()
        .filter_map(|command| {
            fuzzy_score(&command.name, query)
                .or_else(|| fuzzy_score(&command.command, query))
                .map(|score| (score, command))
        })
        .collect();
    scored.sort_by(|(left_score, left), (right_score, right)| {
        left_score
            .cmp(right_score)
            .then_with(|| left.name.cmp(&right.name))
    });
    scored.into_iter().map(|(_, command)| command).collect()
}

fn fuzzy_score(candidate: &str, query: &str) -> Option<usize> {
    let candidate = candidate.to_lowercase();
    let query = query.to_lowercase();
    let mut start = None;
    let mut last = 0;
    let mut search_from = 0;

    for query_char in query.chars() {
        let found = candidate[search_from..]
            .char_indices()
            .find(|(_, candidate_char)| *candidate_char == query_char)?;
        let index = search_from + found.0;
        start.get_or_insert(index);
        last = index;
        search_from = index + query_char.len_utf8();
    }

    Some((last - start.unwrap_or(0)) + start.unwrap_or(0))
}

fn run_saved_command_by_name(
    manager: &WorkspaceManager<ZellijBackend>,
    backend: &ZellijBackend,
    config: &Config,
    paths: &NomuxPaths,
    history_path: &std::path::Path,
    workspace: Option<&str>,
    name: &str,
) -> Result<()> {
    let saved_command = config
        .saved_commands
        .iter()
        .find(|command| command.name == name)
        .ok_or_else(|| anyhow::anyhow!("saved command '{name}' not found"))?;
    let argv = saved_command_argv(saved_command)?;
    println!(
        "Running saved command {}: {}",
        saved_command.name, saved_command.command
    );
    run_action(
        manager,
        backend,
        config,
        paths,
        workspace,
        ActionCommand::Run { command: argv },
    )?;

    let entry = CommandHistoryEntry {
        label: saved_command.name.clone(),
        workspace: workspace.unwrap_or("-").to_owned(),
        command: saved_command.command.clone(),
    };
    if let Err(err) = append_history(history_path, entry) {
        eprintln!("Warning: could not write command history: {err:#}");
    }
    Ok(())
}

fn saved_command_argv(command: &SavedCommand) -> Result<Vec<String>> {
    let argv = parse_saved_command_words(&command.command)
        .map_err(|err| anyhow::anyhow!("saved command '{}' is invalid: {err}", command.name))?;
    if argv.is_empty() || argv.iter().any(|part| part.trim().is_empty()) {
        anyhow::bail!("saved command '{}' has no executable argv", command.name);
    }
    Ok(argv)
}

fn parse_saved_command_words(input: &str) -> Result<Vec<String>> {
    let mut words = Vec::new();
    let mut current = String::new();
    let mut chars = input.chars();
    let mut quote = None;
    let mut escaped = false;
    let mut started = false;

    while let Some(ch) = chars.next() {
        if escaped {
            current.push(ch);
            escaped = false;
            started = true;
            continue;
        }

        match quote {
            Some('\'') => {
                if ch == '\'' {
                    quote = None;
                } else {
                    current.push(ch);
                }
                started = true;
            }
            Some('"') => {
                if ch == '"' {
                    quote = None;
                } else if ch == '\\' {
                    escaped = true;
                } else {
                    current.push(ch);
                }
                started = true;
            }
            Some(_) => unreachable!("only single and double quote modes are used"),
            None => {
                if ch.is_whitespace() {
                    if started {
                        words.push(std::mem::take(&mut current));
                        started = false;
                    }
                } else if ch == '\'' || ch == '"' {
                    quote = Some(ch);
                    started = true;
                } else if ch == '\\' {
                    escaped = true;
                    started = true;
                } else {
                    current.push(ch);
                    started = true;
                }
            }
        }
    }

    if escaped {
        anyhow::bail!("trailing escape in command");
    }
    if let Some(quote) = quote {
        anyhow::bail!("unterminated {quote} quote in command");
    }
    if started {
        words.push(current);
    }

    Ok(words)
}

fn format_command_argv(argv: &[String]) -> String {
    argv.iter()
        .map(|part| {
            if part.is_empty()
                || part
                    .chars()
                    .any(|ch| ch.is_whitespace() || matches!(ch, '\'' | '"' | '\\'))
            {
                let escaped = part.replace('\\', "\\\\").replace('"', "\\\"");
                format!("\"{escaped}\"")
            } else {
                part.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn run_action(
    manager: &WorkspaceManager<ZellijBackend>,
    backend: &ZellijBackend,
    config: &Config,
    paths: &NomuxPaths,
    workspace: Option<&str>,
    command: ActionCommand,
) -> Result<()> {
    if matches!(command, ActionCommand::Help) {
        let glyphs = if config.ui.unicode == UnicodeMode::Ascii {
            PanelGlyphMode::Ascii
        } else {
            PanelGlyphMode::Unicode
        };
        println!("{}", render_help_panel(glyphs));
        return Ok(());
    }
    if matches!(command, ActionCommand::Layouts) {
        let glyphs = if config.ui.unicode == UnicodeMode::Ascii {
            PanelGlyphMode::Ascii
        } else {
            PanelGlyphMode::Unicode
        };
        println!("{}", render_layout_panel(glyphs));
        return Ok(());
    }
    if let ActionCommand::Bar {
        width,
        ascii,
        workspace_name,
        pane_count,
        mouse,
    } = command
    {
        print_action_bar(
            width,
            ascii || config.ui.unicode == UnicodeMode::Ascii,
            workspace_name,
            pane_count,
            mouse.as_deref().map(parse_mouse_context).transpose()?,
        );
        return Ok(());
    }

    ensure_attached_zellij_client()?;
    let metadata = manager.running_workspace(workspace)?;
    ensure_current_zellij_session_matches(&metadata)?;
    if let ActionCommand::Layout { shape } = command {
        let layout_path =
            quick_layout_path_with_action_bar(paths, &shape, config.ui.show_action_bar)?;
        backend.override_active_tab_layout(&metadata.backend_session, &layout_path)?;
        println!("Applied layout {shape} to {}", metadata.display_name);
        return Ok(());
    }

    let (action, confirmed) = match command {
        ActionCommand::NewShell => (Action::NewShell, false),
        ActionCommand::Run { command } => (Action::RunCommand(command), false),
        ActionCommand::SplitRight => (Action::Split(SplitDirection::Right), false),
        ActionCommand::SplitDown => (Action::Split(SplitDirection::Down), false),
        ActionCommand::Resize { amount, direction } => (
            Action::Resize {
                amount: parse_resize_amount(&amount)?,
                direction: direction.as_deref().map(parse_pane_direction).transpose()?,
            },
            false,
        ),
        ActionCommand::Zoom => (Action::ToggleZoom, false),
        ActionCommand::FocusNext => (Action::FocusNextPane, false),
        ActionCommand::FocusPrevious => (Action::FocusPreviousPane, false),
        ActionCommand::Focus { direction } => {
            (Action::MoveFocus(parse_pane_direction(&direction)?), false)
        }
        ActionCommand::ClosePane { yes } => (Action::ClosePane, yes),
        ActionCommand::Rename { label } => (Action::RenamePane(label), false),
        ActionCommand::Detach => (Action::Detach, false),
        ActionCommand::Bar { .. } => unreachable!("handled before workspace lookup"),
        ActionCommand::Layout { .. } => unreachable!("handled before action dispatch"),
        ActionCommand::Layouts => unreachable!("handled before workspace lookup"),
        ActionCommand::Help => unreachable!("handled before workspace lookup"),
    };

    match execute_action(backend, &metadata.backend_session, action, confirmed)? {
        ActionOutcome::Performed => {
            println!("Action applied to {}", metadata.display_name);
            Ok(())
        }
        ActionOutcome::Help(actions) => {
            print_action_labels(&actions);
            Ok(())
        }
        ActionOutcome::Cancelled => {
            println!("Action cancelled");
            Ok(())
        }
        ActionOutcome::Unsupported(message) => anyhow::bail!("unsupported action: {message}"),
    }
}

fn parse_resize_amount(value: &str) -> Result<ResizeAmount> {
    match value {
        "increase" => Ok(ResizeAmount::Increase),
        "decrease" => Ok(ResizeAmount::Decrease),
        other => bail!("unknown resize amount '{other}'; expected increase or decrease"),
    }
}

fn parse_pane_direction(value: &str) -> Result<PaneDirection> {
    match value {
        "right" => Ok(PaneDirection::Right),
        "left" => Ok(PaneDirection::Left),
        "up" => Ok(PaneDirection::Up),
        "down" => Ok(PaneDirection::Down),
        other => bail!("unknown pane direction '{other}'; expected right, left, up, or down"),
    }
}

fn ensure_attached_zellij_client() -> Result<()> {
    if std::env::var_os("ZELLIJ").is_some() {
        Ok(())
    } else {
        anyhow::bail!(
            "pane actions must be run inside an attached Zellij client; use `nomux attach <workspace>` first"
        )
    }
}

fn ensure_current_zellij_session_matches(
    metadata: &nomux::metadata::WorkspaceMetadata,
) -> Result<()> {
    let Some(current) = std::env::var_os("ZELLIJ_SESSION_NAME") else {
        return Ok(());
    };
    let current = current.to_string_lossy();
    if current == metadata.backend_session {
        return Ok(());
    }
    anyhow::bail!(
        "current Zellij session is {current}, but selected workspace {} uses {}; run this command inside the selected workspace or attach it with `nomux attach {}`",
        metadata.display_name,
        metadata.backend_session,
        quote_command_arg(&metadata.display_name)
    )
}

fn print_action_labels(actions: &[nomux::control::actions::ActionLabel]) {
    for action in actions {
        let marker = if action.dangerous { "!" } else { "-" };
        println!("{marker} {}\t{}", action.label, action.description);
    }
}

fn print_action_bar(
    width: usize,
    ascii: bool,
    workspace_name: Option<String>,
    pane_count: Option<usize>,
    mouse_enabled: Option<bool>,
) {
    let glyphs = if ascii {
        GlyphMode::Ascii
    } else {
        GlyphMode::Unicode
    };
    let actions = essential_actions();
    if workspace_name.is_some() || pane_count.is_some() || mouse_enabled.is_some() {
        println!(
            "{}",
            render_action_bar_with_context(
                &actions,
                ActionBarContext {
                    workspace: workspace_name,
                    pane_count,
                    mouse_enabled,
                },
                width,
                glyphs,
            )
        );
    } else {
        println!("{}", render_action_bar(&actions, width, glyphs));
    }
    println!(
        "Run `nomux action help` for details. In NoMux sessions, F10 leaves the workspace running."
    );
}

fn parse_mouse_context(value: &str) -> Result<bool> {
    match value {
        "on" | "enabled" | "true" => Ok(true),
        "off" | "disabled" | "false" => Ok(false),
        other => bail!("unknown mouse context '{other}'; expected on or off"),
    }
}

fn run_default(manager: &WorkspaceManager<ZellijBackend>) -> Result<()> {
    let report = manager.session_report()?;
    print_backend_warning(report.backend_warning.as_deref());
    match default_action_for_sessions(report.sessions) {
        DefaultAction::Empty => {
            print_start_screen();
            print_first_run_tip();
        }
        DefaultAction::Attach(name) => {
            if std::io::stdin().is_terminal() {
                let metadata = manager.attach_workspace(Some(&name))?;
                println!("Attached workspace {}", metadata.display_name);
            } else {
                let sessions = manager.sessions()?;
                print_sessions(&sessions);
                println!("Attach with: nomux attach {}", quote_command_arg(&name));
            }
        }
        DefaultAction::Lobby(sessions) => {
            print_lobby(&sessions);
        }
    }
    Ok(())
}

fn default_action_for_sessions(sessions: Vec<WorkspaceSummary>) -> DefaultAction {
    let normal: Vec<_> = sessions
        .iter()
        .filter(|summary| summary.state == ReconciledState::Normal)
        .cloned()
        .collect();

    if normal.len() != sessions.len() && !sessions.is_empty() {
        return DefaultAction::Lobby(sessions);
    }

    match normal.as_slice() {
        [] => DefaultAction::Empty,
        [summary] => DefaultAction::Attach(summary.display_name.clone()),
        _ => DefaultAction::Lobby(sessions),
    }
}

fn print_backend_warning(warning: Option<&str>) {
    if let Some(warning) = warning {
        eprintln!("Backend warning: {warning}");
        eprintln!("Run `nomux doctor` for setup details.");
    }
}

fn print_first_run_tip() {
    println!("Tip: NoMux sessions show F-key actions. Press F10 to leave the workspace running.");
}

fn print_start_screen() {
    println!("NoMux keeps terminal workspaces running.");
    println!();
    println!("Start:");
    println!("  nomux new dev");
    println!();
    println!("Later:");
    println!("  nomux");
    println!("  nomux attach dev");
    println!();
    println!("Inside a workspace:");
    println!("  F1 Help    F9 Layouts    F10 Leave");
    println!();
    println!("More starts:");
    println!("  nomux new [name]");
    println!("  nomux start monitor --detach");
    println!("Inspect:");
    println!("  nomux sessions");
    println!("  nomux doctor");
}

fn print_lobby(sessions: &[WorkspaceSummary]) {
    if sessions.is_empty() {
        print_start_screen();
        return;
    }

    println!("NoMux workspaces");
    println!("Run one of the shown commands to continue.");
    let mut sorted: Vec<_> = sessions.iter().collect();
    sorted.sort_by(|left, right| {
        lobby_state_rank(&left.state)
            .cmp(&lobby_state_rank(&right.state))
            .then_with(|| left.display_name.cmp(&right.display_name))
    });
    for session in sorted {
        print_lobby_session(session);
    }
    println!("New: nomux new [name]");
    println!("Help: nomux help");
    print_session_guidance(sessions);
}

fn lobby_state_rank(state: &ReconciledState) -> u8 {
    match state {
        ReconciledState::Normal => 0,
        ReconciledState::ExitedBackendSession => 1,
        ReconciledState::StaleMetadata => 2,
        ReconciledState::UnmanagedBackendSession => 3,
    }
}

fn print_lobby_session(session: &WorkspaceSummary) {
    let panes = session
        .pane_count
        .map(known_pane_label)
        .unwrap_or_else(|| "unknown panes".to_string());
    let pane_summary = session.pane_summary.as_deref().unwrap_or("unknown");
    println!();
    println!(
        "{}  {}  {}  {}",
        session.display_name,
        state_label(&session.state),
        panes,
        pane_summary
    );
    match session.state {
        ReconciledState::Normal => {
            println!(
                "  Attach: nomux attach {}",
                quote_command_arg(&session.display_name)
            );
        }
        ReconciledState::ExitedBackendSession => {
            println!(
                "  Resurrect: nomux attach {}",
                quote_command_arg(&session.display_name)
            );
            println!(
                "  Remove backend: nomux kill {} --yes",
                quote_command_arg(&session.display_name)
            );
        }
        ReconciledState::StaleMetadata => {
            println!(
                "  Clean up: nomux cleanup {} --yes",
                quote_command_arg(&session.display_name)
            );
        }
        ReconciledState::UnmanagedBackendSession => {
            println!(
                "  Inspect backend: zellij attach {}",
                quote_command_arg(&session.backend_session)
            );
        }
    }
}

fn print_sessions(sessions: &[WorkspaceSummary]) {
    if sessions.is_empty() {
        println!("No NoMux workspaces found.");
        return;
    }

    for session in sessions {
        let pane_count = session
            .pane_count
            .map(known_pane_label)
            .unwrap_or_else(|| "unknown panes".to_string());
        let pane_summary = session.pane_summary.as_deref().unwrap_or("unknown");
        println!(
            "{}\t{}\t{}\t{}\t{}\t{}",
            session.display_name,
            state_label(&session.state),
            session.layout,
            session.backend_session,
            pane_count,
            pane_summary
        );
    }
}

fn pane_label(count: usize) -> &'static str {
    if count == 1 {
        "pane"
    } else {
        "panes"
    }
}

fn known_pane_label(count: usize) -> String {
    format!("{count} known {}", pane_label(count))
}

fn print_session_guidance(sessions: &[WorkspaceSummary]) {
    if sessions
        .iter()
        .any(|session| session.state == ReconciledState::ExitedBackendSession)
    {
        println!("Exited workspaces are not running; attach to resurrect them or kill them to remove the backend session.");
    }
    if sessions
        .iter()
        .any(|session| session.state == ReconciledState::StaleMetadata)
    {
        println!("Stale workspace metadata can be removed with `nomux cleanup <name> --yes`.");
    }
    if sessions
        .iter()
        .any(|session| session.state == ReconciledState::UnmanagedBackendSession)
    {
        println!("Unmanaged sessions are backend sessions without NoMux metadata.");
    }
}

fn state_label(state: &ReconciledState) -> &'static str {
    match state {
        ReconciledState::Normal => "running",
        ReconciledState::ExitedBackendSession => "exited",
        ReconciledState::StaleMetadata => "stale",
        ReconciledState::UnmanagedBackendSession => "unmanaged",
    }
}

fn resolve_start_template(template: &str, _default_layout: String) -> Result<String> {
    match template {
        "monitor" => Ok("monitor".to_string()),
        other => anyhow::bail!("unknown template '{other}'; available template: monitor"),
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

fn project_config_path() -> std::path::PathBuf {
    std::env::current_dir()
        .unwrap_or_else(|_| std::path::PathBuf::from("."))
        .join(".nomux")
        .join("config.toml")
}
