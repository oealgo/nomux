use nomux::{
    backend::{PaneDirection, ResizeAmount, SplitDirection},
    control::{
        actions::Action,
        executor::{execute_action, ActionBackend, ActionOutcome},
        render::{render_action_bar, render_action_bar_with_context, ActionBarContext, GlyphMode},
    },
};
use std::cell::RefCell;

#[derive(Default)]
struct MockActionBackend {
    calls: RefCell<Vec<String>>,
}

impl MockActionBackend {
    fn calls(&self) -> Vec<String> {
        self.calls.borrow().clone()
    }
}

impl ActionBackend for MockActionBackend {
    fn open_native_session_manager(&self, session: &str) -> anyhow::Result<()> {
        self.calls
            .borrow_mut()
            .push(format!("native-sessions:{session}"));
        Ok(())
    }

    fn open_native_layout_manager(&self, session: &str) -> anyhow::Result<()> {
        self.calls
            .borrow_mut()
            .push(format!("native-layouts:{session}"));
        Ok(())
    }

    fn new_shell(&self, session: &str) -> anyhow::Result<()> {
        self.calls.borrow_mut().push(format!("new:{session}"));
        Ok(())
    }

    fn run_command(&self, session: &str, command: &[String]) -> anyhow::Result<()> {
        self.calls
            .borrow_mut()
            .push(format!("run:{session}:{}", command.join(",")));
        Ok(())
    }

    fn split(&self, session: &str, direction: SplitDirection) -> anyhow::Result<()> {
        self.calls
            .borrow_mut()
            .push(format!("split:{session}:{direction:?}"));
        Ok(())
    }

    fn close_pane(&self, session: &str) -> anyhow::Result<()> {
        self.calls.borrow_mut().push(format!("close:{session}"));
        Ok(())
    }

    fn rename_pane(&self, session: &str, label: &str) -> anyhow::Result<()> {
        self.calls
            .borrow_mut()
            .push(format!("rename:{session}:{label}"));
        Ok(())
    }

    fn new_tab(&self, session: &str) -> anyhow::Result<()> {
        self.calls.borrow_mut().push(format!("new-tab:{session}"));
        Ok(())
    }

    fn next_tab(&self, session: &str) -> anyhow::Result<()> {
        self.calls.borrow_mut().push(format!("next-tab:{session}"));
        Ok(())
    }

    fn previous_tab(&self, session: &str) -> anyhow::Result<()> {
        self.calls
            .borrow_mut()
            .push(format!("previous-tab:{session}"));
        Ok(())
    }

    fn close_tab(&self, session: &str) -> anyhow::Result<()> {
        self.calls.borrow_mut().push(format!("close-tab:{session}"));
        Ok(())
    }

    fn rename_tab(&self, session: &str, label: &str) -> anyhow::Result<()> {
        self.calls
            .borrow_mut()
            .push(format!("rename-tab:{session}:{label}"));
        Ok(())
    }

    fn resize_pane(
        &self,
        session: &str,
        amount: ResizeAmount,
        direction: Option<PaneDirection>,
    ) -> anyhow::Result<()> {
        self.calls
            .borrow_mut()
            .push(format!("resize:{session}:{amount:?}:{direction:?}"));
        Ok(())
    }

    fn toggle_zoom(&self, session: &str) -> anyhow::Result<()> {
        self.calls.borrow_mut().push(format!("zoom:{session}"));
        Ok(())
    }

    fn focus_next_pane(&self, session: &str) -> anyhow::Result<()> {
        self.calls
            .borrow_mut()
            .push(format!("focus-next:{session}"));
        Ok(())
    }

    fn focus_previous_pane(&self, session: &str) -> anyhow::Result<()> {
        self.calls
            .borrow_mut()
            .push(format!("focus-previous:{session}"));
        Ok(())
    }

    fn move_focus(&self, session: &str, direction: PaneDirection) -> anyhow::Result<()> {
        self.calls
            .borrow_mut()
            .push(format!("focus:{session}:{direction:?}"));
        Ok(())
    }

    fn detach(&self, _session: &str) -> anyhow::Result<()> {
        anyhow::bail!("detach unsupported")
    }
}

#[test]
fn executor_dispatches_safe_actions() {
    let backend = MockActionBackend::default();

    assert_eq!(
        execute_action(&backend, "s1", Action::NewShell, false).unwrap(),
        ActionOutcome::Performed
    );
    assert_eq!(
        execute_action(&backend, "s1", Action::Split(SplitDirection::Right), false).unwrap(),
        ActionOutcome::Performed
    );
    assert_eq!(
        execute_action(
            &backend,
            "s1",
            Action::RunCommand(vec!["cargo".to_string(), "test".to_string()]),
            false
        )
        .unwrap(),
        ActionOutcome::Performed
    );

    assert_eq!(
        backend.calls(),
        vec![
            "new:s1".to_string(),
            "split:s1:Right".to_string(),
            "run:s1:cargo,test".to_string()
        ]
    );
}

#[test]
fn executor_dispatches_native_manager_actions() {
    let backend = MockActionBackend::default();

    assert_eq!(
        execute_action(&backend, "s1", Action::OpenNativeSessionManager, false).unwrap(),
        ActionOutcome::Performed
    );
    assert_eq!(
        execute_action(&backend, "s1", Action::OpenNativeLayoutManager, false).unwrap(),
        ActionOutcome::Performed
    );

    assert_eq!(
        backend.calls(),
        vec![
            "native-sessions:s1".to_string(),
            "native-layouts:s1".to_string()
        ]
    );
}

#[test]
fn run_command_rejects_empty_argv() {
    let backend = MockActionBackend::default();

    let error = execute_action(&backend, "s1", Action::RunCommand(Vec::new()), false)
        .expect_err("empty argv must fail");

    assert!(error.to_string().contains("command must not be empty"));
    assert!(backend.calls().is_empty());
}

#[test]
fn close_requires_confirmation() {
    let backend = MockActionBackend::default();

    let error = execute_action(&backend, "s1", Action::ClosePane, false)
        .expect_err("close must require confirmation");
    let message = error.to_string();
    assert!(message.contains("refusing to close the focused pane"));
    assert!(message.contains("may terminate the command"));
    assert!(message.contains("nomux action close-pane --yes"));

    assert_eq!(
        execute_action(&backend, "s1", Action::ClosePane, true).unwrap(),
        ActionOutcome::Performed
    );
    assert_eq!(backend.calls(), vec!["close:s1".to_string()]);
}

#[test]
fn executor_dispatches_resize_zoom_and_focus_actions() {
    let backend = MockActionBackend::default();

    assert_eq!(
        execute_action(
            &backend,
            "s1",
            Action::Resize {
                amount: ResizeAmount::Increase,
                direction: Some(PaneDirection::Right),
            },
            false,
        )
        .unwrap(),
        ActionOutcome::Performed
    );
    assert_eq!(
        execute_action(&backend, "s1", Action::ToggleZoom, false).unwrap(),
        ActionOutcome::Performed
    );
    assert_eq!(
        execute_action(&backend, "s1", Action::FocusNextPane, false).unwrap(),
        ActionOutcome::Performed
    );
    assert_eq!(
        execute_action(
            &backend,
            "s1",
            Action::MoveFocus(PaneDirection::Left),
            false,
        )
        .unwrap(),
        ActionOutcome::Performed
    );

    assert_eq!(
        backend.calls(),
        vec![
            "resize:s1:Increase:Some(Right)".to_string(),
            "zoom:s1".to_string(),
            "focus-next:s1".to_string(),
            "focus:s1:Left".to_string(),
        ]
    );
}

#[test]
fn executor_dispatches_safe_tab_actions() {
    let backend = MockActionBackend::default();

    assert_eq!(
        execute_action(&backend, "s1", Action::NewTab, false).unwrap(),
        ActionOutcome::Performed
    );
    assert_eq!(
        execute_action(&backend, "s1", Action::NextTab, false).unwrap(),
        ActionOutcome::Performed
    );
    assert_eq!(
        execute_action(&backend, "s1", Action::PreviousTab, false).unwrap(),
        ActionOutcome::Performed
    );
    assert_eq!(
        execute_action(&backend, "s1", Action::RenameTab("work".to_string()), false).unwrap(),
        ActionOutcome::Performed
    );

    assert_eq!(
        backend.calls(),
        vec![
            "new-tab:s1".to_string(),
            "next-tab:s1".to_string(),
            "previous-tab:s1".to_string(),
            "rename-tab:s1:work".to_string(),
        ]
    );
}

#[test]
fn close_tab_requires_confirmation() {
    let backend = MockActionBackend::default();

    let error = execute_action(&backend, "s1", Action::CloseTab, false)
        .expect_err("close tab must require confirmation");
    let message = error.to_string();
    assert!(message.contains("refusing to close the current tab"));
    assert!(message.contains("may terminate commands in that tab"));
    assert!(message.contains("nomux action close-tab --yes"));

    assert_eq!(
        execute_action(&backend, "s1", Action::CloseTab, true).unwrap(),
        ActionOutcome::Performed
    );
    assert_eq!(backend.calls(), vec!["close-tab:s1".to_string()]);
}

#[test]
fn help_returns_discoverable_actions() {
    let backend = MockActionBackend::default();
    let outcome = execute_action(&backend, "s1", Action::Help, false).unwrap();

    match outcome {
        ActionOutcome::Help(actions) => {
            assert!(actions.iter().any(|action| action.label == "Split right"));
        }
        other => panic!("expected help outcome, got {other:?}"),
    }
}

#[test]
fn unsupported_detach_is_reported_without_pretending_success() {
    let backend = MockActionBackend::default();
    let outcome = execute_action(&backend, "s1", Action::Detach, false).unwrap();

    assert_eq!(
        outcome,
        ActionOutcome::Unsupported("detach unsupported".to_string())
    );
}

#[test]
fn action_bar_shortens_to_fit_width_and_ascii_mode() {
    let actions = nomux::control::actions::essential_actions();

    let wide = render_action_bar(&actions, 180, GlyphMode::Unicode);
    assert!(wide.contains("Session | Pane | Tabs | Layout | Commands | Help"));
    assert!(wide.contains("[F10] Leave"));
    assert!(wide.contains("nomux = switch workspace"));
    assert!(wide.contains("nomux new = new workspace"));
    assert!(wide.contains("[F1/?] Help"));
    assert!(wide.contains("[F2] New"));
    assert!(wide.contains("[F3] Split→"));
    assert!(wide.contains("[F4] Split↓"));
    assert!(!wide.contains("• Resize •"));
    assert!(!wide.contains("F3 R"));
    assert!(!wide.contains("F4 D"));
    assert!(!wide.contains("F5 Ren •"));
    assert!(!wide.to_lowercase().contains("click"));

    let default_width = render_action_bar(&actions, 80, GlyphMode::Unicode);
    assert!(default_width.lines().all(|line| line.chars().count() <= 80));
    for label in [
        "Session",
        "Pane",
        "Layout",
        "Help",
        "[F2] New",
        "[F3] Split→",
        "[F4] Split↓",
        "[F10] Leave",
    ] {
        assert!(default_width.contains(label), "missing {label}");
    }
    assert!(!default_width.contains("F3 R"));
    assert!(!default_width.contains("F4 D"));
    assert!(!default_width.contains("F5 Ren"));
    assert!(!default_width.contains("F10 Detach"));

    let narrow = render_action_bar(&actions, 20, GlyphMode::Ascii);
    assert!(narrow.chars().count() <= 20);
    assert!(narrow.contains("F1"));
    assert!(narrow.contains("F10"));

    let ascii = render_action_bar(&actions, 120, GlyphMode::Ascii);
    assert!(ascii.contains("[F3] Split>"));
    assert!(ascii.contains("[F4] Splitv"));
}

#[test]
fn action_bar_shows_truthful_workspace_context() {
    let bar = render_action_bar_with_context(
        &nomux::control::actions::essential_actions(),
        ActionBarContext {
            workspace: Some("dev".to_string()),
            pane_count: Some(3),
            mouse_enabled: Some(true),
        },
        120,
        GlyphMode::Unicode,
    );

    assert!(bar.contains("NoMux dev"));
    assert!(bar.contains("3 panes"));
    assert!(bar.contains("mouse:on"));
    assert!(bar.contains("[F1/?] Help"));
    assert!(bar.contains("[F10] Leave"));
}

#[test]
fn action_bar_does_not_show_unknown_pane_count() {
    let bar = render_action_bar_with_context(
        &nomux::control::actions::essential_actions(),
        ActionBarContext {
            workspace: Some("dev".to_string()),
            pane_count: None,
            mouse_enabled: None,
        },
        80,
        GlyphMode::Ascii,
    );

    assert!(bar.contains("NoMux dev"));
    assert!(!bar.contains("panes"));
    assert!(bar.contains("[F1/?] Help"));
    assert!(bar.contains("[F10] Leave"));
}
