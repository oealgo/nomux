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
        menu::{
            menu_bar_with_config_entries, DangerLevel, MenuAction, MenuBar, MenuCategory, MenuItem,
        },
        panels::{render_help_panel, render_layout_panel, PanelGlyphMode},
        render::{render_action_bar, render_action_bar_with_context, ActionBarContext, GlyphMode},
        session_picker::{
            parse_lobby_choice, LobbyChoice, SessionPickerAction, SessionPickerFooterMode,
            SessionPickerRow, SessionPickerState, SessionPickerTable,
        },
        tabs::{parse_zellij_tabs, render_tab_manager, TabRow},
    },
    history::{append_history, read_history, CommandHistoryEntry},
    layouts::{
        builtin_layout, materialize_builtin_layout_with_context,
        materialize_quick_layouts_with_surface, materialize_quick_layouts_with_surface_and_context,
        materialize_zellij_config_with_surface, resolve_layout_reference_with_context,
        ActionSurface, BuiltinLayoutContext, BUILTIN_LAYOUTS,
    },
    metadata::{ReconciledState, WorkspaceMetadata},
    paths::NomuxPaths,
    shell::quote_command_arg,
};
use std::io::IsTerminal;
use std::io::Write;

use serde::Serialize;

#[derive(Debug, Parser)]
#[command(
    name = "nomux",
    version,
    about = "Friendly terminal sessions without mux pain",
    disable_help_subcommand = true
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Debug, Subcommand)]
#[allow(clippy::enum_variant_names)]
pub enum Command {
    New {
        #[arg(long)]
        layout: Option<String>,
        #[arg(long, conflicts_with = "switch")]
        detach: bool,
        #[arg(long, conflicts_with = "detach")]
        switch: bool,
        name: Option<String>,
    },
    Demo {
        #[arg(long)]
        detach: bool,
    },
    Attach {
        workspace: Option<String>,
    },
    Sessions {
        #[arg(long)]
        json: bool,
    },
    Workspaces {
        #[arg(long, global = true)]
        current: Option<String>,
        #[arg(long)]
        interactive: bool,
        #[command(subcommand)]
        command: Option<WorkspaceCommand>,
    },
    Tabs {
        #[arg(long)]
        interactive: bool,
        #[command(subcommand)]
        command: Option<TabCommand>,
    },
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
    NewTab,
    NextTab,
    PreviousTab,
    CloseTab {
        #[arg(long)]
        yes: bool,
    },
    RenameTab {
        label: String,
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
    NativeSessions,
    NativeLayouts,
    Bar {
        #[arg(long)]
        width: Option<usize>,
        #[arg(long)]
        watch: bool,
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
    Menu {
        #[arg(long)]
        json: bool,
        #[arg(long)]
        plugin_release: bool,
    },
    Help,
}

#[derive(Debug, Subcommand)]
pub enum WorkspaceCommand {
    Switch {
        workspace: String,
    },
    New,
    Kill {
        workspace: String,
        #[arg(long)]
        yes: bool,
    },
    KillOthers {
        #[arg(long)]
        yes: bool,
    },
    CleanupStale {
        #[arg(long)]
        yes: bool,
    },
}

#[derive(Debug, Subcommand)]
pub enum TabCommand {
    Switch {
        tab: usize,
    },
    New,
    Close {
        #[arg(long)]
        yes: bool,
    },
    Refresh,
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
        let app_shell = config
            .as_ref()
            .map(|config| config.ui.app_shell.clone())
            .unwrap_or_default();
        let surface = ActionSurface::from_mode(&paths, show_action_bar, app_shell)?;
        let quick = materialize_quick_layouts_with_surface(&paths, surface)?;
        let zellij_config = materialize_zellij_config_with_surface(&paths, mouse, quick)?;
        ZellijBackend::with_config("zellij", zellij_config)
    };
    let manager = WorkspaceManager::new(backend.clone(), paths.metadata_dir.clone());

    match command {
        None => run_default(
            &paths,
            config
                .as_ref()
                .expect("config is loaded for workspace commands"),
            &manager,
        ),
        Some(Command::New {
            layout,
            detach,
            switch,
            name,
        }) => {
            let name = match name {
                Some(name) => name,
                None => manager.available_workspace_name(&default_workspace_name())?,
            };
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
                action_surface_for_config(
                    &paths,
                    config
                        .as_ref()
                        .expect("config is loaded for workspace commands"),
                )?,
            )?;
            if !detach && !switch {
                print_first_run_tip();
            }
            let detached = detach || switch;
            let metadata = manager.create_workspace_with_action_bar(
                name,
                layout,
                detached,
                config
                    .as_ref()
                    .expect("config is loaded for workspace commands")
                    .ui
                    .show_action_bar,
            )?;
            println!(
                "Created session {} ({})",
                metadata.display_name, metadata.backend_session
            );
            if switch {
                if std::env::var_os("ZELLIJ").is_some() {
                    backend.switch_session(&metadata.backend_session)?;
                    println!("Switched to session {}", metadata.display_name);
                } else {
                    manager.attach_workspace(Some(&metadata.display_name))?;
                    println!("Attached session {}", metadata.display_name);
                }
            } else if detach {
                println!(
                    "Reconnect with: nomux attach {}",
                    quote_command_arg(&metadata.display_name)
                );
                print_first_run_tip();
            }
            Ok(())
        }
        Some(Command::Demo { detach }) => run_demo(
            &paths,
            config
                .as_ref()
                .expect("config is loaded for workspace commands"),
            &manager,
            detach,
        ),
        Some(Command::Attach { workspace }) => {
            let metadata = manager.attach_workspace(workspace.as_deref())?;
            println!("Attached session {}", metadata.display_name);
            Ok(())
        }
        Some(Command::Sessions { json }) => {
            let report = manager.session_report()?;
            print_backend_warning(report.backend_warning.as_deref());
            if json {
                print_sessions_json(&report.sessions)?;
            } else {
                print_sessions(&report.sessions);
                print_session_guidance(&report.sessions);
            }
            Ok(())
        }
        Some(Command::Workspaces {
            current,
            interactive,
            command,
        }) => run_workspaces(
            &paths,
            config
                .as_ref()
                .expect("config is loaded for workspace commands"),
            &manager,
            &backend,
            current.as_deref(),
            interactive,
            command,
        ),
        Some(Command::Tabs {
            interactive,
            command,
        }) => run_tabs(&backend, interactive, command),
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
                action_surface_for_config(
                    &paths,
                    config
                        .as_ref()
                        .expect("config is loaded for workspace commands"),
                )?,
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
                "Started session {} ({})",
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

fn run_tabs(backend: &ZellijBackend, interactive: bool, command: Option<TabCommand>) -> Result<()> {
    match command {
        Some(TabCommand::Switch { tab }) => {
            if tab == 0 {
                bail!("tab numbers start at 1");
            }
            let rows = current_tab_rows(backend)?;
            if !rows.iter().any(|row| row.position + 1 == tab) {
                bail!("No tab {tab}");
            }
            backend.go_to_tab(tab)?;
            println!("Switched to tab {tab}");
            Ok(())
        }
        Some(TabCommand::New) => {
            backend.new_active_tab("")?;
            println!("Opened a new tab");
            Ok(())
        }
        Some(TabCommand::Close { yes }) => {
            if !yes {
                bail!("refusing to close current tab\nConfirm with: nomux tabs close --yes");
            }
            backend.close_active_tab("")?;
            println!("Closed current tab");
            Ok(())
        }
        Some(TabCommand::Refresh) | None => {
            if interactive {
                run_tabs_interactive(backend)
            } else {
                let rows = current_tab_rows(backend)?;
                let selected = selected_tab_index(&rows);
                print!("{}", render_tab_manager(&rows, selected));
                Ok(())
            }
        }
    }
}

fn current_tab_rows(backend: &ZellijBackend) -> Result<Vec<TabRow>> {
    let json = backend.list_tabs_json()?;
    parse_zellij_tabs(&json).map_err(anyhow::Error::msg)
}

fn selected_tab_index(rows: &[TabRow]) -> Option<usize> {
    rows.iter()
        .position(|row| row.active)
        .or_else(|| (!rows.is_empty()).then_some(0))
}

fn run_tabs_interactive(backend: &ZellijBackend) -> Result<()> {
    let mut selected = 0usize;
    loop {
        let rows = current_tab_rows(backend)?;
        let selected_for_render = if rows.is_empty() {
            None
        } else {
            if selected >= rows.len() {
                selected = 0;
            }
            Some(selected)
        };
        print!("{}", render_tab_manager(&rows, selected_for_render));
        std::io::stdout().flush()?;

        let mut input = String::new();
        if std::io::stdin().read_line(&mut input)? == 0 {
            return Ok(());
        }
        let input = input.trim();
        match input {
            "" | "s" | "S" => {
                let Some(row) = rows.get(selected) else {
                    eprintln!("No tab selected.");
                    continue;
                };
                backend.go_to_tab(row.position + 1)?;
                println!("Switched to tab {}", row.position + 1);
                return Ok(());
            }
            "q" | "Q" => return Ok(()),
            "n" | "N" => {
                backend.new_active_tab("")?;
                println!("Opened a new tab");
                return Ok(());
            }
            "r" | "R" => continue,
            "k" | "K" => {
                let Some(row) = rows.get(selected) else {
                    eprintln!("No tab selected.");
                    continue;
                };
                if let Some(tab_id) = row.id {
                    eprintln!(
                        "Close tab {} ({})? Type `yes` to confirm.",
                        row.position + 1,
                        row.name
                    );
                    let mut confirmation = String::new();
                    if std::io::stdin().read_line(&mut confirmation)? == 0 {
                        return Ok(());
                    }
                    if confirmation.trim() == "yes" {
                        backend.close_tab_by_id(tab_id)?;
                        println!("Closed tab {}", row.position + 1);
                        return Ok(());
                    }
                    println!("Close cancelled.");
                } else {
                    eprintln!("Cannot close selected tab safely because Zellij did not report a stable tab id. Close the current tab with: nomux tabs close --yes");
                }
            }
            value => {
                if let Ok(number) = value.parse::<usize>() {
                    if number == 0 {
                        eprintln!("Tab numbers start at 1.");
                    } else if let Some(index) =
                        rows.iter().position(|row| row.position + 1 == number)
                    {
                        selected = index;
                        println!("Selected tab {number}.");
                    } else {
                        eprintln!("No tab {number}.");
                    }
                } else {
                    eprintln!("Unknown command: {value}");
                }
            }
        }
    }
}

fn print_help_topic(topic: Option<&str>) -> Result<()> {
    match topic.unwrap_or("topics") {
        "topics" => {
            println!("NoMux help topics");
            println!("  sessions  Session list, native Zellij managers, and metadata notes");
            println!("  actions   Pane actions, F-keys, and confirmation behavior");
            println!("  commands  Saved/custom command workflows");
            println!("  panes     Saved pane presets");
            println!("  presets   Shortcut alias for pane presets");
            println!("  palette   Search actions, sessions, commands, presets, layouts, and help");
            println!("  tabs      Current tab list and tab-manager actions");
            println!("  terminal  Terminal compatibility and fallback checks");
            println!("  layouts   Built-in layouts and session starts");
            println!("  demo      Start a guided sample session");
            println!("  config    User/project config precedence");
            println!("  workspaces Compatibility help for old workspace commands");
            Ok(())
        }
        "sessions" => {
            println!("Sessions");
            println!("  nomux");
            println!("  nomux sessions");
            println!("  nomux attach <name>");
            println!("  nomux new <name>");
            println!("  nomux doctor");
            println!("Zellij session manager owns rich native session switching, resurrection, and cleanup.");
            println!("NoMux metadata is only a friendly annotation for names, last-used order, layout hints, and cleanup guidance.");
            println!("Compatibility: older `nomux workspaces` commands still work, but sessions are the primary public language.");
            Ok(())
        }
        "workspaces" => {
            println!("Workspaces compatibility");
            println!("Use `nomux sessions` for the primary session view.");
            println!("`nomux workspaces` is kept as a compatibility alias for NoMux-managed session metadata.");
            println!("For native live session management, use Zellij's session manager from inside Zellij.");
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
            println!("  F10 Leave Running Return later with: nomux");
            println!("  Sessions          nomux sessions");
            println!("  Zellij Sessions   nomux action native-sessions");
            println!("  Zellij Layouts    nomux action native-layouts");
            println!("  Compatibility     nomux workspaces");
            println!("  Attach by name    nomux attach <name>");
            println!("  New Tab           nomux action new-tab");
            println!("  Next Tab          nomux action next-tab");
            println!("  Previous Tab      nomux action previous-tab");
            println!("  Rename Tab        nomux action rename-tab <label>");
            println!("  Close Tab...      nomux action close-tab --yes");
            println!("  F6 Close Pane...  nomux action close-pane --yes");
            println!("  F6 close pane may terminate the command running there");
            println!("  CLI close still requires: nomux action close-pane --yes");
            println!("  F-keys not working? Run `nomux help terminal` for fallbacks.");
            Ok(())
        }
        "tabs" => {
            println!("Tabs");
            println!("  nomux tabs");
            println!("  nomux tabs --interactive");
            println!("  nomux tabs switch 2");
            println!("  nomux tabs new");
            println!("  nomux tabs close --yes");
            println!(
                "Inside the app shell, click the top-right Tab N/M label to open the tab manager."
            );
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
            println!(
                "  [[menu_entries]] add configured workflow rows to the Commands menu and palette"
            );
            println!("  [[saved_prompts]] add text-template prompt rows to the Commands menu and palette");
            println!("  palette shows workflows and prompts but does not run them yet");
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
            println!("  rows show type, label, and the exact command or recovery text");
            println!(
                "  workflow and prompt rows are discoverable-only until confirmation/prompt UI exists"
            );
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
            println!("  If Alt+M types text, configure Alt/Meta to send Esc, or use mouse/CLI.");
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
                "  This is keybinding-only; current Zellij releases have no `zellij action toggle-mouse-mode` CLI fallback."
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
            println!("  F9 opens layout help inside a session");
            println!("  Alt+1 applies side-by-side, Alt+2 stacked, Alt+4 grid when Zellij supports runtime layout override");
            println!("  nomux action layout 2x1");
            println!("  nomux action layout 1x2");
            println!("  nomux action layout 2x2");
            Ok(())
        }
        "demo" => {
            println!("Demo");
            println!("  nomux demo");
            println!("  nomux demo --detach");
            println!("  nomux attach demo");
            println!("  Starts a sample session with a shell, monitor, notes, and app shell.");
            println!(
                "  Use it to try the menu, pane splits, tabs, layouts, detach, and reconnect flow."
            );
            println!("  Remove it later with: nomux kill demo --yes");
            Ok(())
        }
        "config" => {
            println!("Config");
            println!("  1. CLI flags");
            println!("  2. .nomux/config.toml");
            println!("  3. user config under NOMUX_HOME or platform data directory");
            println!("  4. built-in defaults");
            println!("  [[menu_entries]] expose configured workflow commands");
            println!("  menu = \"Commands\"");
            println!("  danger = \"destructive\" requires confirm = true");
            println!("  [[saved_prompts]] are text templates, not shell commands");
            Ok(())
        }
        other => {
            anyhow::bail!(
                "unknown help topic '{other}'; available topics: sessions, actions, commands, panes, palette, tabs, terminal, layouts, demo, config, workspaces"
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
    ConfiguredWorkflow { label: String, confirm: bool },
    SavedPrompt(String),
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
            println!("Attached session {}", metadata.display_name);
            Ok(())
        }
        PaletteExecutable::HelpTopic(topic) => print_help_topic(Some(topic)),
        PaletteExecutable::LayoutPreview(name) => {
            run_layout_command(LayoutCommand::Preview { name: name.clone() })
        }
        PaletteExecutable::ConfiguredWorkflow { label, confirm } => {
            if *confirm {
                anyhow::bail!(
                    "configured workflow '{label}' is discoverable only; confirmation UI is not implemented yet"
                );
            }
            anyhow::bail!(
                "configured workflow '{label}' is discoverable only; run the shown command manually"
            )
        }
        PaletteExecutable::SavedPrompt(name) => {
            anyhow::bail!("saved prompt '{name}' is a text template; prompt insertion UI is not implemented yet")
        }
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
    entries.extend(config.menu_entries.iter().map(|entry| PaletteEntry {
        kind: "workflow",
        label: entry.label.clone(),
        command: configured_workflow_palette_command(entry),
        executable: PaletteExecutable::ConfiguredWorkflow {
            label: entry.label.clone(),
            confirm: entry.confirm,
        },
    }));
    entries.extend(config.saved_prompts.iter().map(|prompt| PaletteEntry {
        kind: "prompt",
        label: prompt.name.clone(),
        command: format!("text template: {}", prompt.text),
        executable: PaletteExecutable::SavedPrompt(prompt.name.clone()),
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

fn configured_workflow_palette_command(entry: &nomux::config::MenuEntry) -> String {
    if entry.confirm {
        format!(
            "configured command: {} (confirmation required)",
            entry.command
        )
    } else {
        format!("configured command: {}", entry.command)
    }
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
            label: "new-tab".to_string(),
            command: "nomux action new-tab".to_string(),
            executable: PaletteExecutable::Action(ActionCommand::NewTab),
        },
        PaletteEntry {
            kind: "action",
            label: "next-tab".to_string(),
            command: "nomux action next-tab".to_string(),
            executable: PaletteExecutable::Action(ActionCommand::NextTab),
        },
        PaletteEntry {
            kind: "action",
            label: "previous-tab".to_string(),
            command: "nomux action previous-tab".to_string(),
            executable: PaletteExecutable::Action(ActionCommand::PreviousTab),
        },
        PaletteEntry {
            kind: "action",
            label: "rename-tab".to_string(),
            command: "nomux action rename-tab <label>".to_string(),
            executable: PaletteExecutable::None,
        },
        PaletteEntry {
            kind: "action",
            label: "close-tab".to_string(),
            command: "nomux action close-tab --yes".to_string(),
            executable: PaletteExecutable::None,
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
            command: "nomux action detach".to_string(),
            executable: PaletteExecutable::Action(ActionCommand::Detach),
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
    let mut quote = None;
    let mut escaped = false;
    let mut started = false;

    for ch in input.chars() {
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
    if let ActionCommand::Menu {
        json,
        plugin_release,
    } = command
    {
        return print_action_menu(config, json, plugin_release);
    }
    if let ActionCommand::Bar {
        width,
        watch,
        ascii,
        workspace_name,
        pane_count,
        mouse,
    } = command
    {
        print_action_bar(
            width,
            watch,
            ascii || config.ui.unicode == UnicodeMode::Ascii,
            workspace_name,
            pane_count,
            mouse.as_deref().map(parse_mouse_context).transpose()?,
        );
        return Ok(());
    }

    ensure_attached_zellij_client()?;
    let current_session = std::env::var("ZELLIJ_SESSION_NAME").ok();
    let workspace_selector = workspace.or(current_session.as_deref());
    let metadata = manager.running_workspace(workspace_selector)?;
    ensure_current_zellij_session_matches(&metadata)?;
    if let ActionCommand::Layout { shape } = command {
        let shape_label = shape.clone();
        let layout_path = match shape.as_str() {
            "reset" | "simple" => materialize_builtin_layout_with_context(
                paths,
                "simple",
                Some(BuiltinLayoutContext {
                    workspace_name: metadata.display_name.clone(),
                    mouse: config.ui.mouse.clone(),
                }),
                action_surface_for_config(paths, config)?,
            )?,
            "2x1" | "1x2" | "2x2" => {
                let context = BuiltinLayoutContext {
                    workspace_name: metadata.display_name.clone(),
                    mouse: config.ui.mouse.clone(),
                };
                let quick = materialize_quick_layouts_with_surface_and_context(
                    paths,
                    action_surface_for_config(paths, config)?,
                    Some(&context),
                )?;
                match shape.as_str() {
                    "2x1" => quick.side_by_side,
                    "1x2" => quick.stacked,
                    "2x2" => quick.grid,
                    _ => unreachable!("matched known quick layout shapes"),
                }
            }
            other => {
                bail!("unknown layout '{other}'; expected 2x1, 1x2, 2x2, or reset")
            }
        };
        backend.override_active_tab_layout(&metadata.backend_session, &layout_path, false)?;
        let printed_shape = if shape_label == "simple" {
            "reset"
        } else {
            shape_label.as_str()
        };
        println!(
            "Applied layout {printed_shape} to {}",
            metadata.display_name
        );
        return Ok(());
    }
    if matches!(command, ActionCommand::NewTab) {
        let layout_path = materialize_builtin_layout_with_context(
            paths,
            "simple",
            Some(BuiltinLayoutContext {
                workspace_name: metadata.display_name.clone(),
                mouse: config.ui.mouse.clone(),
            }),
            action_surface_for_config(paths, config)?,
        )?;
        backend.new_active_tab_with_layout(&metadata.backend_session, &layout_path)?;
        println!("Action applied to {}", metadata.display_name);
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
        ActionCommand::NewTab => unreachable!("handled before action dispatch"),
        ActionCommand::NextTab => (Action::NextTab, false),
        ActionCommand::PreviousTab => (Action::PreviousTab, false),
        ActionCommand::CloseTab { yes } => (Action::CloseTab, yes),
        ActionCommand::RenameTab { label } => (Action::RenameTab(label), false),
        ActionCommand::ClosePane { yes } => (Action::ClosePane, yes),
        ActionCommand::Rename { label } => (Action::RenamePane(label), false),
        ActionCommand::Detach => (Action::Detach, false),
        ActionCommand::NativeSessions => (Action::OpenNativeSessionManager, false),
        ActionCommand::NativeLayouts => (Action::OpenNativeLayoutManager, false),
        ActionCommand::Bar { .. } => unreachable!("handled before workspace lookup"),
        ActionCommand::Layout { .. } => unreachable!("handled before action dispatch"),
        ActionCommand::Layouts => unreachable!("handled before workspace lookup"),
        ActionCommand::Menu { .. } => unreachable!("handled before workspace lookup"),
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

#[derive(Debug, Serialize)]
struct MenuExport {
    categories: Vec<MenuCategoryExport>,
}

#[derive(Debug, Serialize)]
struct MenuCategoryExport {
    label: String,
    shortcut: Option<String>,
    items: Vec<MenuItemExport>,
}

#[derive(Debug, Serialize)]
struct MenuItemExport {
    label: String,
    shortcut: Option<String>,
    palette_query: Option<String>,
    danger: &'static str,
    disabled_reason: Option<&'static str>,
    action: Option<MenuActionExport>,
    #[serde(skip_serializing_if = "Option::is_none")]
    plugin_release: Option<PluginReleaseExport>,
}

#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum MenuActionExport {
    Control { command: String },
    ConfirmThenControl { command: String },
    PromptedControl { prompt: &'static str },
    Layout { name: &'static str },
    CommandPicker,
    SessionLobby,
    KillWorkspace,
    UserCommand { command: String, confirm: bool },
    SavedPrompt { text: String },
}

#[derive(Debug, Serialize)]
struct PluginReleaseExport {
    availability: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    hint: Option<String>,
}

fn print_action_menu(config: &Config, json: bool, plugin_release: bool) -> Result<()> {
    let menu = menu_bar_with_config_entries(&config.menu_entries, &config.saved_prompts);
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&menu_export(&menu, plugin_release))?
        );
        return Ok(());
    }

    for category in &menu.categories {
        println!("{}", category.label);
        for item in &category.items {
            if plugin_release {
                let projection = plugin_release_export(item);
                if let Some(hint) = projection.hint {
                    println!("  {} [{}: {}]", item.label, projection.availability, hint);
                } else {
                    println!("  {} [{}]", item.label, projection.availability);
                }
            } else {
                println!("  {}", item.label);
            }
        }
    }
    Ok(())
}

fn menu_export(menu: &MenuBar, plugin_release: bool) -> MenuExport {
    MenuExport {
        categories: menu
            .categories
            .iter()
            .map(|category| menu_category_export(category, plugin_release))
            .collect(),
    }
}

fn menu_category_export(category: &MenuCategory, plugin_release: bool) -> MenuCategoryExport {
    MenuCategoryExport {
        label: category.label.to_string(),
        shortcut: category
            .shortcut
            .as_ref()
            .map(|shortcut| shortcut.label.to_string()),
        items: category
            .items
            .iter()
            .map(|item| menu_item_export(item, plugin_release))
            .collect(),
    }
}

fn menu_item_export(item: &MenuItem, plugin_release: bool) -> MenuItemExport {
    MenuItemExport {
        label: item.label.clone(),
        shortcut: item
            .shortcut
            .as_ref()
            .map(|shortcut| shortcut.label.to_string()),
        palette_query: item.palette_query.clone(),
        danger: danger_export_label(item.danger),
        disabled_reason: item.disabled_reason,
        action: item.action.as_ref().map(menu_action_export),
        plugin_release: plugin_release.then(|| plugin_release_export(item)),
    }
}

fn danger_export_label(danger: DangerLevel) -> &'static str {
    match danger {
        DangerLevel::Safe => "safe",
        DangerLevel::Caution => "caution",
        DangerLevel::Destructive => "destructive",
    }
}

fn menu_action_export(action: &MenuAction) -> MenuActionExport {
    match action {
        MenuAction::Control(action) => MenuActionExport::Control {
            command: action_export_name(action),
        },
        MenuAction::ConfirmThenControl(action) => MenuActionExport::ConfirmThenControl {
            command: action_export_name(action),
        },
        MenuAction::PromptedControl { prompt, .. } => MenuActionExport::PromptedControl { prompt },
        MenuAction::Layout(name) => MenuActionExport::Layout { name },
        MenuAction::CommandPicker => MenuActionExport::CommandPicker,
        MenuAction::SessionLobby => MenuActionExport::SessionLobby,
        MenuAction::KillWorkspace => MenuActionExport::KillWorkspace,
        MenuAction::UserCommand { command, confirm } => MenuActionExport::UserCommand {
            command: command.clone(),
            confirm: *confirm,
        },
        MenuAction::SavedPrompt { text } => MenuActionExport::SavedPrompt { text: text.clone() },
    }
}

fn plugin_release_export(item: &MenuItem) -> PluginReleaseExport {
    match item.action.as_ref() {
        Some(MenuAction::Control(action)) if plugin_enabled_control_action(action) => {
            PluginReleaseExport {
                availability: "enabled",
                hint: None,
            }
        }
        Some(MenuAction::ConfirmThenControl(_)) => PluginReleaseExport {
            availability: "confirmation_required",
            hint: Some("confirmation UI not validated".to_string()),
        },
        Some(MenuAction::PromptedControl { prompt, .. }) => PluginReleaseExport {
            availability: "prompt_required",
            hint: Some(format!("{prompt} prompt UI not validated")),
        },
        Some(MenuAction::SessionLobby) => PluginReleaseExport {
            availability: "enabled",
            hint: None,
        },
        Some(MenuAction::KillWorkspace) => PluginReleaseExport {
            availability: "confirmation_required",
            hint: Some("kills the current session from inside the app shell".to_string()),
        },
        Some(MenuAction::CommandPicker) => PluginReleaseExport {
            availability: "enabled",
            hint: None,
        },
        Some(MenuAction::Layout(shape)) => PluginReleaseExport {
            availability: "hint_only",
            hint: Some(format!("Run: nomux action layout {shape}")),
        },
        Some(MenuAction::Control(action)) => PluginReleaseExport {
            availability: "hint_only",
            hint: Some(format!("Run: {}", action_cli_hint(action))),
        },
        Some(MenuAction::UserCommand { .. }) | Some(MenuAction::SavedPrompt { .. }) => {
            PluginReleaseExport {
                availability: "enabled",
                hint: None,
            }
        }
        None if item.label == "Detach" => PluginReleaseExport {
            availability: "enabled",
            hint: None,
        },
        None => PluginReleaseExport {
            availability: "unsupported_for_plugin",
            hint: item
                .disabled_reason
                .map(str::to_string)
                .or_else(|| Some("no plugin runtime action".to_string())),
        },
    }
}

fn plugin_enabled_control_action(action: &Action) -> bool {
    matches!(
        action,
        Action::Help
            | Action::OpenNativeSessionManager
            | Action::OpenNativeLayoutManager
            | Action::NewShell
            | Action::Split(_)
            | Action::ToggleZoom
            | Action::FocusNextPane
            | Action::NewTab
            | Action::NextTab
            | Action::PreviousTab
            | Action::Detach
    )
}

fn action_export_name(action: &Action) -> String {
    match action {
        Action::OpenActions => "actions".to_string(),
        Action::OpenNativeSessionManager => "open_native_session_manager".to_string(),
        Action::OpenNativeLayoutManager => "open_native_layout_manager".to_string(),
        Action::NewShell => "new_shell".to_string(),
        Action::RunCommand(_) => "run_command".to_string(),
        Action::Split(SplitDirection::Right) => "split_right".to_string(),
        Action::Split(SplitDirection::Down) => "split_down".to_string(),
        Action::Resize { amount, direction } => resize_export_name(amount, direction.as_ref()),
        Action::ToggleZoom => "zoom".to_string(),
        Action::FocusNextPane => "focus_next".to_string(),
        Action::FocusPreviousPane => "focus_previous".to_string(),
        Action::MoveFocus(direction) => format!("focus_{}", pane_direction_label(direction)),
        Action::ClosePane => "close_pane".to_string(),
        Action::RenamePane(_) => "rename_pane".to_string(),
        Action::NewTab => "new_tab".to_string(),
        Action::NextTab => "next_tab".to_string(),
        Action::PreviousTab => "previous_tab".to_string(),
        Action::CloseTab => "close_tab".to_string(),
        Action::RenameTab(_) => "rename_tab".to_string(),
        Action::Detach => "detach".to_string(),
        Action::Help => "help".to_string(),
        Action::Cancel => "cancel".to_string(),
    }
}

fn action_cli_hint(action: &Action) -> String {
    match action {
        Action::OpenActions => "nomux action layouts".to_string(),
        Action::OpenNativeSessionManager => "zellij session manager".to_string(),
        Action::OpenNativeLayoutManager => "zellij layout manager".to_string(),
        Action::NewShell => "nomux action new-shell".to_string(),
        Action::RunCommand(command) => {
            if command.is_empty() {
                "nomux action run <command>".to_string()
            } else {
                format!("nomux action run {}", shell_words(command))
            }
        }
        Action::Split(SplitDirection::Right) => "nomux action split-right".to_string(),
        Action::Split(SplitDirection::Down) => "nomux action split-down".to_string(),
        Action::Resize { amount, direction } => match direction {
            Some(direction) => format!(
                "nomux action resize {} {}",
                resize_amount_label(amount),
                pane_direction_label(direction)
            ),
            None => format!("nomux action resize {}", resize_amount_label(amount)),
        },
        Action::ToggleZoom => "nomux action zoom".to_string(),
        Action::FocusNextPane => "nomux action focus-next".to_string(),
        Action::FocusPreviousPane => "nomux action focus-previous".to_string(),
        Action::MoveFocus(direction) => {
            format!("nomux action focus {}", pane_direction_label(direction))
        }
        Action::ClosePane => "nomux action close-pane --yes".to_string(),
        Action::RenamePane(_) => "nomux action rename <label>".to_string(),
        Action::NewTab => "nomux action new-tab".to_string(),
        Action::NextTab => "nomux action next-tab".to_string(),
        Action::PreviousTab => "nomux action previous-tab".to_string(),
        Action::CloseTab => "nomux action close-tab --yes".to_string(),
        Action::RenameTab(_) => "nomux action rename-tab <label>".to_string(),
        Action::Detach => "nomux action detach".to_string(),
        Action::Help => "nomux action help".to_string(),
        Action::Cancel => "nomux action help".to_string(),
    }
}

fn shell_words(command: &[String]) -> String {
    command
        .iter()
        .map(|part| quote_command_arg(part))
        .collect::<Vec<_>>()
        .join(" ")
}

fn resize_amount_label(amount: &ResizeAmount) -> &'static str {
    match amount {
        ResizeAmount::Increase => "increase",
        ResizeAmount::Decrease => "decrease",
    }
}

fn resize_export_name(amount: &ResizeAmount, direction: Option<&PaneDirection>) -> String {
    let amount = match amount {
        ResizeAmount::Increase => "increase",
        ResizeAmount::Decrease => "decrease",
    };
    match direction {
        Some(direction) => format!("resize_{amount}_{}", pane_direction_label(direction)),
        None => format!("resize_{amount}"),
    }
}

fn pane_direction_label(direction: &PaneDirection) -> &'static str {
    match direction {
        PaneDirection::Left => "left",
        PaneDirection::Right => "right",
        PaneDirection::Up => "up",
        PaneDirection::Down => "down",
    }
}

fn print_action_bar(
    width: Option<usize>,
    watch: bool,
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

    if watch {
        let mut last = String::new();
        loop {
            let output = render_action_bar_output(
                &actions,
                width,
                glyphs,
                workspace_name.clone(),
                pane_count,
                mouse_enabled,
            );
            if output != last {
                print!("\x1b[2J\x1b[H{output}");
                if !output.ends_with('\n') {
                    println!();
                }
                let _ = std::io::stdout().flush();
                last = output;
            }
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
    }

    println!(
        "{}",
        render_action_bar_output(
            &actions,
            width,
            glyphs,
            workspace_name,
            pane_count,
            mouse_enabled
        )
    );
}

fn resolve_action_bar_width(explicit: Option<usize>) -> usize {
    explicit
        .or_else(terminal_width)
        .or_else(|| {
            std::env::var("COLUMNS")
                .ok()
                .and_then(|value| value.parse::<usize>().ok())
                .filter(|width| *width > 0)
        })
        .unwrap_or(80)
}

fn render_action_bar_output(
    actions: &[nomux::control::actions::ActionLabel],
    width: Option<usize>,
    glyphs: GlyphMode,
    workspace_name: Option<String>,
    pane_count: Option<usize>,
    mouse_enabled: Option<bool>,
) -> String {
    let width = resolve_action_bar_width(width);
    if workspace_name.is_some() || pane_count.is_some() || mouse_enabled.is_some() {
        render_action_bar_with_context(
            actions,
            ActionBarContext {
                workspace: workspace_name,
                pane_count,
                mouse_enabled,
            },
            width,
            glyphs,
        )
    } else {
        render_action_bar(actions, width, glyphs)
    }
}

#[cfg(unix)]
fn terminal_width() -> Option<usize> {
    use std::os::fd::AsRawFd;

    let stdout = std::io::stdout();
    let mut size = std::mem::MaybeUninit::<libc::winsize>::zeroed();
    let result = unsafe { libc::ioctl(stdout.as_raw_fd(), libc::TIOCGWINSZ, size.as_mut_ptr()) };
    if result != 0 {
        return None;
    }
    let size = unsafe { size.assume_init() };
    let width = usize::from(size.ws_col);
    (width > 0).then_some(width)
}

#[cfg(not(unix))]
fn terminal_width() -> Option<usize> {
    None
}

fn parse_mouse_context(value: &str) -> Result<bool> {
    match value {
        "on" | "enabled" | "true" => Ok(true),
        "off" | "disabled" | "false" => Ok(false),
        other => bail!("unknown mouse context '{other}'; expected on or off"),
    }
}

fn action_surface_for_config(paths: &NomuxPaths, config: &Config) -> Result<ActionSurface> {
    ActionSurface::from_mode(
        paths,
        config.ui.show_action_bar,
        config.ui.app_shell.clone(),
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DefaultRuntimeMode {
    Interactive,
    NonInteractive,
}

fn default_runtime_mode() -> DefaultRuntimeMode {
    if std::io::stdin().is_terminal() && std::io::stdout().is_terminal() {
        DefaultRuntimeMode::Interactive
    } else {
        DefaultRuntimeMode::NonInteractive
    }
}

fn run_default(
    paths: &NomuxPaths,
    config: &Config,
    manager: &WorkspaceManager<ZellijBackend>,
) -> Result<()> {
    if std::env::var_os("ZELLIJ").is_some() {
        println!("You are already inside NoMux/Zellij.");
        println!("Press F1 for help or F10 to leave a NoMux session.");
        return Ok(());
    }
    run_default_with_mode(paths, config, manager, default_runtime_mode())
}

fn run_default_with_mode(
    paths: &NomuxPaths,
    config: &Config,
    manager: &WorkspaceManager<ZellijBackend>,
    mode: DefaultRuntimeMode,
) -> Result<()> {
    let report = manager.session_report()?;
    let backend_unavailable = report.backend_warning.is_some();
    print_backend_warning(report.backend_warning.as_deref());
    match default_action_for_sessions(report.sessions) {
        DefaultAction::StartNew if backend_unavailable => {
            print_start_screen();
            print_first_run_tip();
        }
        DefaultAction::StartNew => match mode {
            DefaultRuntimeMode::Interactive => {
                let metadata =
                    create_default_workspace(paths, config, manager, default_workspace_name())?;
                println!("Started session {}", metadata.display_name);
            }
            DefaultRuntimeMode::NonInteractive => {
                print_start_screen();
                print_first_run_tip();
            }
        },
        DefaultAction::Attach(name) => match mode {
            DefaultRuntimeMode::Interactive => {
                let metadata = manager.attach_workspace(Some(&name))?;
                println!("Attached session {}", metadata.display_name);
            }
            DefaultRuntimeMode::NonInteractive => {
                let sessions = manager.sessions()?;
                print_sessions(&sessions);
                println!("Attach with: nomux attach {}", quote_command_arg(&name));
            }
        },
        DefaultAction::Lobby(sessions) => {
            run_lobby(paths, config, manager, &sessions, mode)?;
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
        [] if sessions.is_empty() => DefaultAction::StartNew,
        [] => DefaultAction::Lobby(sessions),
        [summary] => DefaultAction::Attach(summary.display_name.clone()),
        _ => DefaultAction::Lobby(sessions),
    }
}

fn create_default_workspace(
    paths: &NomuxPaths,
    config: &Config,
    manager: &WorkspaceManager<ZellijBackend>,
    name: String,
) -> Result<WorkspaceMetadata> {
    let layout = config.workspace.default_layout.clone();
    let layout = resolve_layout_reference_with_context(
        paths,
        &layout,
        Some(BuiltinLayoutContext {
            workspace_name: name.clone(),
            mouse: config.ui.mouse.clone(),
        }),
        action_surface_for_config(paths, config)?,
    )?;
    print_first_run_tip();
    manager.create_workspace_with_action_bar(name, layout, false, config.ui.show_action_bar)
}

fn run_demo(
    paths: &NomuxPaths,
    config: &Config,
    manager: &WorkspaceManager<ZellijBackend>,
    detach: bool,
) -> Result<()> {
    let name = manager.available_workspace_name("demo")?;
    let layout = resolve_layout_reference_with_context(
        paths,
        "demo",
        Some(BuiltinLayoutContext {
            workspace_name: name.clone(),
            mouse: config.ui.mouse.clone(),
        }),
        action_surface_for_config(paths, config)?,
    )?;
    if !detach {
        print_first_run_tip();
    }
    let metadata = manager.create_workspace_with_action_bar(
        name,
        layout,
        detach,
        config.ui.show_action_bar,
    )?;
    println!("Started NoMux demo session {}", metadata.display_name);
    if detach {
        println!(
            "Attach with: nomux attach {}",
            quote_command_arg(&metadata.display_name)
        );
        print_first_run_tip();
    }
    Ok(())
}

fn print_backend_warning(warning: Option<&str>) {
    if let Some(warning) = warning {
        eprintln!("Backend warning: {warning}");
        eprintln!("Run `nomux doctor` for setup details.");
    }
}

fn print_first_run_tip() {
    println!("Tip: NoMux sessions show F-key actions. Press F10 to leave the session running.");
}

fn print_start_screen() {
    println!("NoMux keeps terminal sessions running.");
    println!();
    println!("Start:");
    println!("  nomux new dev");
    println!();
    println!("Later:");
    println!("  nomux");
    println!("  nomux attach dev");
    println!();
    println!("Inside a session:");
    println!("  F1 Help    F9 Layouts    F10 Leave");
    println!();
    println!("More starts:");
    println!("  nomux new [name]");
    println!("  nomux start monitor --detach");
    println!("Inspect:");
    println!("  nomux sessions");
    println!("  nomux doctor");
}

fn run_workspaces(
    paths: &NomuxPaths,
    config: &Config,
    manager: &WorkspaceManager<ZellijBackend>,
    backend: &ZellijBackend,
    current: Option<&str>,
    interactive: bool,
    command: Option<WorkspaceCommand>,
) -> Result<()> {
    match command {
        Some(WorkspaceCommand::Switch { workspace }) => {
            switch_workspace_from_manager(manager, backend, &workspace)
        }
        Some(WorkspaceCommand::New) => {
            let name = manager.available_workspace_name(&default_workspace_name())?;
            let layout = config.workspace.default_layout.clone();
            let layout = resolve_layout_reference_with_context(
                paths,
                &layout,
                Some(BuiltinLayoutContext {
                    workspace_name: name.clone(),
                    mouse: config.ui.mouse.clone(),
                }),
                action_surface_for_config(paths, config)?,
            )?;
            let metadata = manager.create_workspace_with_action_bar(
                name,
                layout,
                true,
                config.ui.show_action_bar,
            )?;
            println!("Created session {}", metadata.display_name);
            println!(
                "Switch with: nomux workspaces switch {}",
                quote_command_arg(&metadata.display_name)
            );
            Ok(())
        }
        Some(WorkspaceCommand::Kill { workspace, yes }) => {
            let metadata = manager.kill_workspace(&workspace, yes)?;
            println!("Killed workspace {}", metadata.display_name);
            Ok(())
        }
        Some(WorkspaceCommand::KillOthers { yes }) => kill_other_workspaces(manager, current, yes),
        Some(WorkspaceCommand::CleanupStale { yes }) => cleanup_stale_workspaces(manager, yes),
        None if interactive || std::io::stdin().is_terminal() => {
            run_workspaces_interactive(paths, config, manager, backend, current)
        }
        None => print_workspaces_manager(manager, current),
    }
}

fn run_workspaces_interactive(
    paths: &NomuxPaths,
    config: &Config,
    manager: &WorkspaceManager<ZellijBackend>,
    backend: &ZellijBackend,
    current: Option<&str>,
) -> Result<()> {
    let mut selected_index = 0usize;
    loop {
        let rows = print_workspaces_manager_rows(manager, current, Some(selected_index))?;
        if selected_index >= rows.len() {
            selected_index = 0;
        }
        print!("Choice: ");
        std::io::stdout().flush()?;

        let mut input = String::new();
        if std::io::stdin().read_line(&mut input)? == 0 {
            return Ok(());
        }
        let input = input.trim();
        if matches!(input.to_ascii_lowercase().as_str(), "q" | "quit" | "esc") {
            return Ok(());
        }
        if input.eq_ignore_ascii_case("r") {
            continue;
        }
        if input.eq_ignore_ascii_case("n") {
            run_workspaces(
                paths,
                config,
                manager,
                backend,
                current,
                false,
                Some(WorkspaceCommand::New),
            )?;
            continue;
        }
        if input.eq_ignore_ascii_case("a") {
            let Some(current) = current else {
                println!("Kill all except current requires a known current workspace.");
                continue;
            };
            if confirm_prompt(&format!(
                "Kill all except current workspace {current}? [y/N] "
            ))? {
                kill_other_workspaces(manager, Some(current), true)?;
            }
            continue;
        }
        if input.eq_ignore_ascii_case("c") {
            if confirm_prompt("Clean up all stale workspace metadata? [y/N] ")? {
                cleanup_stale_workspaces(manager, true)?;
            }
            continue;
        }
        if input.eq_ignore_ascii_case("k") || input.to_ascii_lowercase().starts_with("k ") {
            let selected = input
                .split_whitespace()
                .nth(1)
                .and_then(|value| value.parse::<usize>().ok())
                .map(|number| number.saturating_sub(1))
                .inspect(|index| selected_index = *index)
                .and_then(|index| rows.get(index))
                .or_else(|| rows.get(selected_index));
            let Some(row) = selected else {
                eprintln!("No workspace selected.");
                continue;
            };
            if current == Some(row.name.as_str()) {
                if confirm_prompt(&format!("Kill current workspace {}? [y/N] ", row.name))? {
                    manager.kill_workspace(&row.name, true)?;
                    println!("Killed workspace {}", row.name);
                    return Ok(());
                }
            } else if matches!(
                row.state,
                SessionPickerState::Running | SessionPickerState::Exited
            ) {
                if confirm_prompt(&format!("Kill workspace {}? [y/N] ", row.name))? {
                    let metadata = manager.kill_workspace(&row.name, true)?;
                    println!("Killed workspace {}", metadata.display_name);
                }
            } else if row.state == SessionPickerState::Stale {
                println!("Stale row; press C to clean up stale metadata.");
            } else {
                println!("Unmanaged row; inspect backend before killing.");
            }
            continue;
        }

        let selected = if input.is_empty()
            || input.eq_ignore_ascii_case("s")
            || input.eq_ignore_ascii_case("switch")
        {
            rows.get(selected_index)
        } else if let Ok(number) = input.parse::<usize>() {
            let index = number.saturating_sub(1);
            if let Some(row) = rows.get(index) {
                selected_index = index;
                println!("Selected {}.", row.name);
            } else {
                eprintln!("Choose 1-{}.", rows.len());
            }
            continue;
        } else {
            None
        };
        let Some(row) = selected else {
            eprintln!("Choose a number, Enter, s, n, k, a, c, r, or q.");
            continue;
        };
        match &row.primary_action {
            SessionPickerAction::Attach { .. } | SessionPickerAction::Resurrect { .. } => {
                switch_workspace_from_manager(manager, backend, &row.name)?;
                return Ok(());
            }
            SessionPickerAction::Cleanup { .. } => {
                println!("Press C to clean up stale metadata.");
            }
            SessionPickerAction::InspectBackend { command } => println!("Run: {command}"),
        }
    }
}

fn print_workspaces_manager(
    manager: &WorkspaceManager<ZellijBackend>,
    current: Option<&str>,
) -> Result<()> {
    print_workspaces_manager_rows(manager, current, None)?;
    Ok(())
}

fn confirm_prompt(prompt: &str) -> Result<bool> {
    print!("{prompt}");
    std::io::stdout().flush()?;
    let mut input = String::new();
    if std::io::stdin().read_line(&mut input)? == 0 {
        return Ok(false);
    }
    Ok(matches!(
        input.trim().to_ascii_lowercase().as_str(),
        "y" | "yes"
    ))
}

fn print_workspaces_manager_rows(
    manager: &WorkspaceManager<ZellijBackend>,
    current: Option<&str>,
    selected: Option<usize>,
) -> Result<Vec<SessionPickerRow>> {
    let report = manager.session_report()?;
    print_backend_warning(report.backend_warning.as_deref());
    let table = SessionPickerTable::from_summaries(report.sessions);
    let selected = selected.and_then(|index| {
        if index < table.rows.len() {
            Some(index)
        } else {
            (!table.rows.is_empty()).then_some(0)
        }
    });

    println!("NoMux Session Metadata                               [Q] Close");
    println!("Compatibility view: Zellij owns live sessions. NoMux metadata adds friendly names, last-used order, and cleanup hints.");
    println!(
        "Open the native manager from Session -> Zellij Sessions... or Zellij's session mode."
    );
    println!("current: {}", current.unwrap_or("unknown"));
    if table.rows.is_empty() {
        println!();
        println!("No NoMux session metadata found.");
    }

    let groups = [
        ("Running", &[SessionPickerState::Running][..]),
        ("Recent / exited", &[SessionPickerState::Exited][..]),
        (
            "Recovery",
            &[SessionPickerState::Stale, SessionPickerState::Unmanaged][..],
        ),
    ];
    for (heading, states) in groups {
        let mut printed_heading = false;
        for (index, row) in table
            .rows
            .iter()
            .enumerate()
            .filter(|(_, row)| states.contains(&row.state))
        {
            if !printed_heading {
                println!();
                println!("{heading}");
                printed_heading = true;
            }
            print_workspace_manager_row(index, row, current, selected);
        }
    }

    println!();
    println!("[number] Select   [Enter/S] Switch   [N] New   [K or K 2] Kill selected   [A] Kill all except current   [C] Cleanup stale   [R] Refresh   [Q] Close");
    if let Some(current) = current {
        println!(
            "Kill all except current: nomux workspaces kill-others --current {} --yes",
            quote_command_arg(current)
        );
    } else {
        println!("Kill all except current requires: nomux workspaces --current <name>");
    }
    println!("Cleanup stale: nomux workspaces cleanup-stale --yes");

    Ok(table.rows)
}

fn print_workspace_manager_row(
    index: usize,
    row: &SessionPickerRow,
    current: Option<&str>,
    selected: Option<usize>,
) {
    let marker = match (current == Some(row.name.as_str()), selected == Some(index)) {
        (true, true) => "*> ",
        (true, false) => "* ",
        (false, true) => "> ",
        (false, false) => "  ",
    };
    println!(
        "{marker}[{}] {}  {}  {}",
        index + 1,
        row.name,
        row.state_label,
        row.panes
    );
    if let Some(detail) = row.pane_detail_text() {
        println!("      {detail}");
    }
    if let Some(project_path) = &row.project_path {
        println!("      Project: {project_path}");
    }
    match &row.primary_action {
        SessionPickerAction::Attach { command }
        | SessionPickerAction::Resurrect { command }
        | SessionPickerAction::Cleanup { command }
        | SessionPickerAction::InspectBackend { command } => {
            println!("      Action: {command}");
        }
    }
}

fn switch_workspace_from_manager(
    manager: &WorkspaceManager<ZellijBackend>,
    backend: &ZellijBackend,
    workspace: &str,
) -> Result<()> {
    let metadata = manager.attachable_workspace(Some(workspace))?;
    if std::env::var_os("ZELLIJ").is_some() {
        backend.switch_session(&metadata.backend_session)?;
        println!("Switched to session {}", metadata.display_name);
    } else {
        manager.attach_workspace(Some(&metadata.display_name))?;
        println!("Attached session {}", metadata.display_name);
    }
    Ok(())
}

fn kill_other_workspaces(
    manager: &WorkspaceManager<ZellijBackend>,
    current: Option<&str>,
    confirmed: bool,
) -> Result<()> {
    let Some(current) = current else {
        bail!("kill-others requires --current <workspace>");
    };
    if !confirmed {
        bail!(
            "refusing to kill other workspaces\nThis will terminate running commands outside {current}.\nConfirm with: nomux workspaces kill-others --current {} --yes",
            quote_command_arg(current)
        );
    }

    let metadata_backend_sessions = manager.metadata_backend_sessions()?;
    let sessions = manager.sessions()?;
    let targets: Vec<_> = sessions
        .iter()
        .filter(|session| session.display_name != current)
        .filter(|session| metadata_backend_sessions.contains(&session.backend_session))
        .filter(|session| {
            matches!(
                session.state,
                ReconciledState::Normal | ReconciledState::ExitedBackendSession
            )
        })
        .map(|session| session.display_name.clone())
        .collect();
    let skipped_backend_only = sessions
        .iter()
        .filter(|session| session.display_name != current)
        .filter(|session| !metadata_backend_sessions.contains(&session.backend_session))
        .filter(|session| {
            matches!(
                session.state,
                ReconciledState::ExitedBackendSession | ReconciledState::UnmanagedBackendSession
            )
        })
        .count();

    let mut killed = Vec::new();
    for target in targets {
        let metadata = manager.kill_workspace(&target, true)?;
        killed.push(metadata.display_name);
    }

    println!(
        "Killed {} {}{}",
        killed.len(),
        if killed.len() == 1 {
            "workspace"
        } else {
            "workspaces"
        },
        if killed.is_empty() { "." } else { ":" }
    );
    for name in killed {
        println!("  {name}");
    }
    if skipped_backend_only > 0 {
        println!(
            "Skipped {} backend-only {} without NoMux metadata.",
            skipped_backend_only,
            if skipped_backend_only == 1 {
                "session"
            } else {
                "sessions"
            }
        );
    }
    Ok(())
}

fn cleanup_stale_workspaces(
    manager: &WorkspaceManager<ZellijBackend>,
    confirmed: bool,
) -> Result<()> {
    if !confirmed {
        bail!("refusing to clean up stale workspaces\nConfirm with: nomux workspaces cleanup-stale --yes");
    }

    let sessions = manager.sessions()?;
    let targets: Vec<_> = sessions
        .into_iter()
        .filter(|session| session.state == ReconciledState::StaleMetadata)
        .map(|session| session.display_name)
        .collect();

    let mut cleaned = Vec::new();
    for target in targets {
        let metadata = manager.cleanup_stale_workspace(&target, true)?;
        cleaned.push(metadata.display_name);
    }

    println!(
        "Cleaned up {} stale {}{}",
        cleaned.len(),
        if cleaned.len() == 1 {
            "workspace"
        } else {
            "workspaces"
        },
        if cleaned.is_empty() { "." } else { ":" }
    );
    for name in cleaned {
        println!("  {name}");
    }
    Ok(())
}

fn run_lobby(
    paths: &NomuxPaths,
    config: &Config,
    manager: &WorkspaceManager<ZellijBackend>,
    sessions: &[WorkspaceSummary],
    mode: DefaultRuntimeMode,
) -> Result<()> {
    if sessions.is_empty() {
        print_start_screen();
        return Ok(());
    }

    let current_project = current_project_path_for_lobby();
    let table = SessionPickerTable::from_summaries_for_project(
        sessions.to_vec(),
        current_project.as_deref(),
    );

    match mode {
        DefaultRuntimeMode::NonInteractive => {
            print_lobby_commands(&table, sessions);
            Ok(())
        }
        DefaultRuntimeMode::Interactive => {
            print_lobby_interactive(&table);
            print!("Enter choice: ");
            std::io::stdout().flush()?;

            let mut input = String::new();
            if std::io::stdin().read_line(&mut input)? == 0 {
                return Ok(());
            }
            let (visible_rows, _) = visible_lobby_rows(&table);
            let rows: Vec<_> = visible_rows.into_iter().cloned().collect();
            match parse_lobby_choice(&input, rows.len()) {
                Ok(choice) => run_lobby_choice(paths, config, manager, &rows, choice),
                Err(err) => {
                    eprintln!("{err}");
                    eprintln!("Valid choices: Enter, 1-{}, n, d, ?, q", rows.len());
                    Ok(())
                }
            }
        }
    }
}

fn print_lobby_commands(table: &SessionPickerTable, sessions: &[WorkspaceSummary]) {
    println!("NoMux Sessions");
    println!("Run one of the shown commands to continue.");
    let (visible_rows, hidden_recovery_count) = visible_lobby_rows(table);
    for row in visible_rows {
        print_lobby_session(row);
    }
    print_hidden_recovery_summary(hidden_recovery_count);
    for line in SessionPickerTable::footer(SessionPickerFooterMode::Commands).lines {
        println!("{line}");
    }
    if hidden_recovery_count == 0 {
        print_session_guidance(sessions);
    }
}

fn print_lobby_interactive(table: &SessionPickerTable) {
    println!("NoMux Sessions");
    let (visible_rows, hidden_recovery_count) = visible_lobby_rows(table);
    for (index, row) in visible_rows.iter().enumerate() {
        print_lobby_session_numbered(index + 1, row);
    }
    print_hidden_recovery_summary(hidden_recovery_count);
    println!("Enter/1 Attach   N New   D Doctor   ? Help   Q Quit");
}

fn visible_lobby_rows(table: &SessionPickerTable) -> (Vec<&SessionPickerRow>, usize) {
    let running_rows: Vec<_> = table
        .rows
        .iter()
        .filter(|row| row.state == SessionPickerState::Running)
        .collect();
    if running_rows.is_empty() {
        return (table.rows.iter().collect(), 0);
    }

    let hidden = table.rows.len().saturating_sub(running_rows.len());
    (running_rows, hidden)
}

fn print_hidden_recovery_summary(hidden_recovery_count: usize) {
    if hidden_recovery_count == 0 {
        return;
    }
    let noun = if hidden_recovery_count == 1 {
        "session"
    } else {
        "sessions"
    };
    println!();
    println!(
        "{hidden_recovery_count} recovery {noun} hidden; run `nomux sessions` or `nomux workspaces` to inspect them."
    );
}

fn print_lobby_session_numbered(index: usize, row: &SessionPickerRow) {
    println!();
    println!("[{index}] {}  {}  {}", row.name, row.state_label, row.panes);
    print_lobby_session_details(row);
}

fn run_lobby_choice(
    paths: &NomuxPaths,
    config: &Config,
    manager: &WorkspaceManager<ZellijBackend>,
    rows: &[SessionPickerRow],
    choice: LobbyChoice,
) -> Result<()> {
    match choice {
        LobbyChoice::Row(index) => match &rows[index].primary_action {
            SessionPickerAction::Attach { .. } | SessionPickerAction::Resurrect { .. } => {
                let metadata = manager.attach_workspace(Some(&rows[index].name))?;
                println!("Attached session {}", metadata.display_name);
            }
            SessionPickerAction::Cleanup { .. } => {
                println!(
                    "Cleanup requires confirmation: nomux cleanup {} --yes",
                    quote_command_arg(&rows[index].name)
                );
            }
            SessionPickerAction::InspectBackend { command } => println!("Run: {command}"),
        },
        LobbyChoice::New => {
            let metadata =
                create_default_workspace(paths, config, manager, default_workspace_name())?;
            println!("Started session {}", metadata.display_name);
        }
        LobbyChoice::Doctor => {
            let report = nomux::commands::doctor::build_report();
            nomux::commands::doctor::print_report(&report);
        }
        LobbyChoice::Help => {
            print_start_screen();
        }
        LobbyChoice::Quit => {}
    }
    Ok(())
}

fn print_lobby_session(row: &SessionPickerRow) {
    println!();
    println!("{}  {}  {}", row.name, row.state_label, row.panes);
    print_lobby_session_details(row);
}

fn print_lobby_session_details(row: &SessionPickerRow) {
    if let Some(detail) = row.pane_detail_text() {
        println!("  {detail}");
    }
    if let Some(project_path) = &row.project_path {
        println!("  Project: {project_path}");
    }
    match &row.primary_action {
        SessionPickerAction::Attach { command } => println!("  Attach: {command}"),
        SessionPickerAction::Resurrect { command } => {
            println!("  Resurrect: {command}");
            println!(
                "  Remove backend: nomux kill {} --yes",
                quote_command_arg(&row.name)
            );
        }
        SessionPickerAction::Cleanup { command } => println!("  Clean up: {command}"),
        SessionPickerAction::InspectBackend { command } => println!("  Inspect backend: {command}"),
    }
}

fn print_sessions(sessions: &[WorkspaceSummary]) {
    if sessions.is_empty() {
        println!("No NoMux session metadata found.");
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

#[derive(Serialize)]
struct SessionJsonRow<'a> {
    display_name: &'a str,
    backend_session: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    project_path: Option<&'a str>,
    state: &'static str,
    layout: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pane_count: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pane_summary: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    last_used_at: Option<&'a str>,
}

fn print_sessions_json(sessions: &[WorkspaceSummary]) -> Result<()> {
    let rows: Vec<_> = sessions
        .iter()
        .map(|session| SessionJsonRow {
            display_name: &session.display_name,
            backend_session: &session.backend_session,
            project_path: session.project_path.as_deref(),
            state: state_label(&session.state),
            layout: &session.layout,
            pane_count: session.pane_count,
            pane_summary: session.pane_summary.as_deref(),
            last_used_at: session.last_used_at.as_deref(),
        })
        .collect();
    println!("{}", serde_json::to_string_pretty(&rows)?);
    Ok(())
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
        println!("Exited sessions are not running; attach to resurrect them or kill them to remove the backend session.");
    }
    if sessions
        .iter()
        .any(|session| session.state == ReconciledState::StaleMetadata)
    {
        println!("Stale session metadata can be removed with `nomux cleanup <name> --yes`.");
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

fn current_project_path_for_lobby() -> Option<String> {
    std::env::current_dir()
        .ok()
        .and_then(|path| path.to_str().map(str::to_string))
}

fn project_config_path() -> std::path::PathBuf {
    std::env::current_dir()
        .unwrap_or_else(|_| std::path::PathBuf::from("."))
        .join(".nomux")
        .join("config.toml")
}
