use nomux::{
    backend::{Backend, BackendSession, SplitDirection},
    commands::workspace::{DefaultAction, WorkspaceManager},
    control::session_picker::SessionPickerTable,
    metadata::{read_metadata, write_metadata, PaneKind, PaneMetadata, ReconciledState},
};
use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    rc::Rc,
};

#[derive(Clone, Default)]
struct MockBackend {
    state: Rc<RefCell<MockState>>,
}

#[derive(Default)]
struct MockState {
    sessions: Vec<BackendSession>,
    created: Vec<(String, String, bool)>,
    attached: Vec<String>,
    killed: Vec<String>,
    list_error: Option<String>,
    create_error: Option<String>,
    kill_error: Option<String>,
}

#[derive(Clone)]
struct MetadataCheckingBackend {
    inner: MockBackend,
    metadata_path: Rc<RefCell<PathBuf>>,
    metadata_existed_at_kill: Rc<RefCell<Option<bool>>>,
}

#[derive(Clone)]
struct MetadataRemovingAttachBackend {
    inner: MockBackend,
    metadata_path: Rc<RefCell<PathBuf>>,
}

impl MetadataRemovingAttachBackend {
    fn new(metadata_path: Rc<RefCell<PathBuf>>) -> Self {
        Self {
            inner: MockBackend::default(),
            metadata_path,
        }
    }
}

impl Backend for MetadataRemovingAttachBackend {
    fn list_sessions(&self) -> anyhow::Result<Vec<BackendSession>> {
        self.inner.list_sessions()
    }

    fn create_session(&self, name: &str, layout: &str, detached: bool) -> anyhow::Result<()> {
        self.inner.create_session(name, layout, detached)
    }

    fn attach_session(&self, name: &str) -> anyhow::Result<()> {
        self.inner.attach_session(name)?;
        let path = self.metadata_path.borrow();
        if path.exists() {
            std::fs::remove_file(&*path)?;
        }
        Ok(())
    }

    fn kill_session(&self, name: &str) -> anyhow::Result<()> {
        self.inner.kill_session(name)
    }

    fn split_pane(&self, session: &str, direction: SplitDirection) -> anyhow::Result<()> {
        self.inner.split_pane(session, direction)
    }

    fn close_active_pane(&self, session: &str) -> anyhow::Result<()> {
        self.inner.close_active_pane(session)
    }

    fn rename_active_pane(&self, session: &str, label: &str) -> anyhow::Result<()> {
        self.inner.rename_active_pane(session, label)
    }
}

impl MetadataCheckingBackend {
    fn new(metadata_path: Rc<RefCell<PathBuf>>) -> Self {
        Self {
            inner: MockBackend::default(),
            metadata_path,
            metadata_existed_at_kill: Rc::new(RefCell::new(None)),
        }
    }

    fn metadata_existed_at_kill(&self) -> Option<bool> {
        *self.metadata_existed_at_kill.borrow()
    }
}

impl Backend for MetadataCheckingBackend {
    fn list_sessions(&self) -> anyhow::Result<Vec<BackendSession>> {
        self.inner.list_sessions()
    }

    fn create_session(&self, name: &str, layout: &str, detached: bool) -> anyhow::Result<()> {
        self.inner.create_session(name, layout, detached)
    }

    fn attach_session(&self, name: &str) -> anyhow::Result<()> {
        self.inner.attach_session(name)
    }

    fn kill_session(&self, name: &str) -> anyhow::Result<()> {
        *self.metadata_existed_at_kill.borrow_mut() = Some(self.metadata_path.borrow().exists());
        self.inner.kill_session(name)
    }

    fn split_pane(&self, session: &str, direction: SplitDirection) -> anyhow::Result<()> {
        self.inner.split_pane(session, direction)
    }

    fn close_active_pane(&self, session: &str) -> anyhow::Result<()> {
        self.inner.close_active_pane(session)
    }

    fn rename_active_pane(&self, session: &str, label: &str) -> anyhow::Result<()> {
        self.inner.rename_active_pane(session, label)
    }
}

impl MockBackend {
    fn with_sessions(sessions: Vec<&str>) -> Self {
        let backend = Self::default();
        backend.state.borrow_mut().sessions = sessions
            .into_iter()
            .map(|name| BackendSession {
                name: name.to_string(),
                attached: None,
                exited: false,
            })
            .collect();
        backend
    }

    fn with_exited_sessions(sessions: Vec<&str>) -> Self {
        let backend = Self::default();
        backend.state.borrow_mut().sessions = sessions
            .into_iter()
            .map(|name| BackendSession {
                name: name.to_string(),
                attached: None,
                exited: true,
            })
            .collect();
        backend
    }

    fn created(&self) -> Vec<(String, String, bool)> {
        self.state.borrow().created.clone()
    }

    fn attached(&self) -> Vec<String> {
        self.state.borrow().attached.clone()
    }

    fn killed(&self) -> Vec<String> {
        self.state.borrow().killed.clone()
    }

    fn with_list_error(message: &str) -> Self {
        let backend = Self::default();
        backend.state.borrow_mut().list_error = Some(message.to_string());
        backend
    }

    fn with_create_error(message: &str) -> Self {
        let backend = Self::default();
        backend.state.borrow_mut().create_error = Some(message.to_string());
        backend
    }

    fn with_kill_error(message: &str) -> Self {
        let backend = Self::default();
        backend.state.borrow_mut().kill_error = Some(message.to_string());
        backend
    }
}

impl Backend for MockBackend {
    fn list_sessions(&self) -> anyhow::Result<Vec<BackendSession>> {
        if let Some(message) = &self.state.borrow().list_error {
            anyhow::bail!("{message}");
        }
        Ok(self.state.borrow().sessions.clone())
    }

    fn create_session(&self, name: &str, layout: &str, detached: bool) -> anyhow::Result<()> {
        if let Some(message) = &self.state.borrow().create_error {
            anyhow::bail!("{message}");
        }
        self.state
            .borrow_mut()
            .created
            .push((name.to_string(), layout.to_string(), detached));
        self.state.borrow_mut().sessions.push(BackendSession {
            name: name.to_string(),
            attached: None,
            exited: false,
        });
        Ok(())
    }

    fn attach_session(&self, name: &str) -> anyhow::Result<()> {
        self.state.borrow_mut().attached.push(name.to_string());
        Ok(())
    }

    fn kill_session(&self, name: &str) -> anyhow::Result<()> {
        if let Some(message) = &self.state.borrow().kill_error {
            anyhow::bail!("{message}");
        }
        self.state.borrow_mut().killed.push(name.to_string());
        self.state
            .borrow_mut()
            .sessions
            .retain(|session| session.name != name);
        Ok(())
    }

    fn split_pane(&self, _session: &str, _direction: SplitDirection) -> anyhow::Result<()> {
        Ok(())
    }

    fn close_active_pane(&self, _session: &str) -> anyhow::Result<()> {
        Ok(())
    }

    fn rename_active_pane(&self, _session: &str, _label: &str) -> anyhow::Result<()> {
        Ok(())
    }
}

#[test]
fn create_workspace_writes_metadata_and_starts_backend() {
    let temp_dir = tempfile::tempdir().unwrap();
    let backend = MockBackend::default();
    let manager = WorkspaceManager::new(backend.clone(), temp_dir.path());

    let metadata = manager
        .create_workspace("app".to_string(), "simple".to_string(), true)
        .unwrap();

    assert_eq!(metadata.display_name, "app");
    assert_eq!(
        backend.created(),
        vec![(metadata.backend_session.clone(), "simple".to_string(), true)]
    );

    let stored = read_metadata(&metadata_path(temp_dir.path(), &metadata.id.to_string())).unwrap();
    assert_eq!(stored.display_name, "app");
}

#[test]
fn duplicate_workspace_names_are_rejected() {
    let temp_dir = tempfile::tempdir().unwrap();
    let backend = MockBackend::default();
    let manager = WorkspaceManager::new(backend, temp_dir.path());

    manager
        .create_workspace("app".to_string(), "simple".to_string(), true)
        .unwrap();
    let error = manager
        .create_workspace("app".to_string(), "simple".to_string(), true)
        .expect_err("duplicate name must fail");

    assert!(error.to_string().contains("workspace app already exists"));
}

#[test]
fn sessions_reconcile_metadata_with_backend() {
    let temp_dir = tempfile::tempdir().unwrap();
    let setup_backend = MockBackend::default();
    let setup_manager = WorkspaceManager::new(setup_backend, temp_dir.path());
    let running = setup_manager
        .create_workspace("running".to_string(), "simple".to_string(), true)
        .unwrap();
    setup_manager
        .create_workspace("stale".to_string(), "simple".to_string(), true)
        .unwrap();

    let backend = MockBackend::with_sessions(vec![&running.backend_session]);
    let manager = WorkspaceManager::new(backend, temp_dir.path());
    let sessions = manager.sessions().unwrap();

    assert_eq!(sessions.len(), 2);
    assert_eq!(sessions[0].display_name, "running");
    assert_eq!(sessions[0].state, ReconciledState::Normal);
    assert_eq!(sessions[1].display_name, "stale");
    assert_eq!(sessions[1].state, ReconciledState::StaleMetadata);
}

#[test]
fn sessions_do_not_report_exited_backend_sessions_as_running() {
    let temp_dir = tempfile::tempdir().unwrap();
    let setup_manager = WorkspaceManager::new(MockBackend::default(), temp_dir.path());
    let metadata = setup_manager
        .create_workspace("exited".to_string(), "simple".to_string(), true)
        .unwrap();

    let backend = MockBackend::with_exited_sessions(vec![&metadata.backend_session]);
    let manager = WorkspaceManager::new(backend, temp_dir.path());
    let sessions = manager.sessions().unwrap();

    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0].display_name, "exited");
    assert_eq!(sessions[0].state, ReconciledState::ExitedBackendSession);
    assert_ne!(sessions[0].state, ReconciledState::Normal);
}

#[test]
fn sessions_include_metadata_backed_pane_summary() {
    let temp_dir = tempfile::tempdir().unwrap();
    let setup_backend = MockBackend::default();
    let setup_manager = WorkspaceManager::new(setup_backend, temp_dir.path());
    let mut metadata = setup_manager
        .create_workspace("app".to_string(), "custom-layout".to_string(), true)
        .unwrap();
    metadata.panes.push(PaneMetadata {
        id: "pane-tests".to_string(),
        label: "tests".to_string(),
        kind: PaneKind::Command,
        command: Some("cargo test".to_string()),
    });
    write_metadata(
        &metadata_path(temp_dir.path(), &metadata.id.to_string()),
        &metadata,
    )
    .unwrap();

    let backend = MockBackend::with_sessions(vec![&metadata.backend_session]);
    let manager = WorkspaceManager::new(backend, temp_dir.path());
    let sessions = manager.sessions().unwrap();

    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0].pane_count, Some(2));
    assert_eq!(
        sessions[0].pane_summary,
        Some("shell, tests: cargo test".to_string())
    );
}

#[test]
fn metadata_summary_does_not_claim_stale_panes_are_live_state() {
    let temp_dir = tempfile::tempdir().unwrap();
    let setup_manager = WorkspaceManager::new(MockBackend::default(), temp_dir.path());
    let metadata = setup_manager
        .create_workspace("dev".to_string(), "simple".to_string(), true)
        .unwrap();

    let manager = WorkspaceManager::new(MockBackend::default(), temp_dir.path());
    let sessions = manager.sessions().unwrap();
    let table = SessionPickerTable::from_summaries(sessions);
    let row = table
        .rows
        .iter()
        .find(|row| row.backend_session == metadata.backend_session)
        .expect("stale metadata row");

    assert_eq!(row.state_label, "stale metadata");
    assert!(row
        .pane_detail_text()
        .expect("pane detail")
        .contains("Last known panes"));
}

#[test]
fn built_in_dev_workspace_metadata_matches_layout_panes() {
    let temp_dir = tempfile::tempdir().unwrap();
    let setup_backend = MockBackend::default();
    let setup_manager = WorkspaceManager::new(setup_backend, temp_dir.path());
    let metadata = setup_manager
        .create_workspace("app".to_string(), "dev".to_string(), true)
        .unwrap();

    assert_eq!(metadata.panes.len(), 4);
    assert_eq!(metadata.panes[0].label, "editor");
    assert_eq!(metadata.panes[1].label, "server");
    assert_eq!(metadata.panes[2].label, "tests");
    assert_eq!(metadata.panes[3].label, "actions");

    let backend = MockBackend::with_sessions(vec![&metadata.backend_session]);
    let manager = WorkspaceManager::new(backend, temp_dir.path());
    let sessions = manager.sessions().unwrap();

    assert_eq!(sessions[0].pane_count, Some(4));
    assert_eq!(
        sessions[0].pane_summary,
        Some("editor, server, tests, actions".to_string())
    );
}

#[test]
fn pane_summary_sanitizes_control_whitespace() {
    let temp_dir = tempfile::tempdir().unwrap();
    let setup_backend = MockBackend::default();
    let setup_manager = WorkspaceManager::new(setup_backend, temp_dir.path());
    let mut metadata = setup_manager
        .create_workspace("app".to_string(), "simple".to_string(), true)
        .unwrap();
    metadata.panes.push(PaneMetadata {
        id: "pane-command".to_string(),
        label: "bad\tlabel".to_string(),
        kind: PaneKind::Command,
        command: Some("cargo\ntest".to_string()),
    });
    write_metadata(
        &metadata_path(temp_dir.path(), &metadata.id.to_string()),
        &metadata,
    )
    .unwrap();

    let backend = MockBackend::with_sessions(vec![&metadata.backend_session]);
    let manager = WorkspaceManager::new(backend, temp_dir.path());
    let sessions = manager.sessions().unwrap();

    assert_eq!(
        sessions[0].pane_summary,
        Some("shell, actions, bad label: cargo test".to_string())
    );
}

#[test]
fn sessions_are_empty_when_no_metadata_and_backend_is_unavailable() {
    let temp_dir = tempfile::tempdir().unwrap();
    let manager = WorkspaceManager::new(
        MockBackend::with_list_error("backend unavailable"),
        temp_dir.path(),
    );

    assert!(manager.sessions().unwrap().is_empty());
    let report = manager.session_report().unwrap();
    assert!(report.sessions.is_empty());
    assert_eq!(
        report.backend_warning,
        Some("backend unavailable: backend unavailable".to_string())
    );
}

#[test]
fn sessions_include_unmanaged_backend_sessions() {
    let temp_dir = tempfile::tempdir().unwrap();
    let backend = MockBackend::with_sessions(vec!["nomux-unmanaged"]);
    let manager = WorkspaceManager::new(backend, temp_dir.path());

    let sessions = manager.sessions().unwrap();

    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0].display_name, "nomux-unmanaged");
    assert_eq!(sessions[0].state, ReconciledState::UnmanagedBackendSession);
}

#[test]
fn default_action_shows_lobby_for_stale_or_unmanaged_workspaces() {
    let temp_dir = tempfile::tempdir().unwrap();
    let setup_manager = WorkspaceManager::new(MockBackend::default(), temp_dir.path());
    setup_manager
        .create_workspace("stale".to_string(), "simple".to_string(), true)
        .unwrap();

    let backend = MockBackend::with_sessions(vec!["nomux-unmanaged"]);
    let manager = WorkspaceManager::new(backend, temp_dir.path());

    match manager.default_action().unwrap() {
        DefaultAction::Lobby(sessions) => {
            assert_eq!(sessions.len(), 2);
            assert!(sessions
                .iter()
                .any(|session| session.state == ReconciledState::StaleMetadata));
            assert!(sessions
                .iter()
                .any(|session| session.state == ReconciledState::UnmanagedBackendSession));
        }
        action => panic!("expected lobby, got {action:?}"),
    }
}

#[test]
fn default_action_starts_new_workspace_when_no_sessions_exist() {
    let temp_dir = tempfile::tempdir().unwrap();
    let manager = WorkspaceManager::new(MockBackend::default(), temp_dir.path());

    assert_eq!(manager.default_action().unwrap(), DefaultAction::StartNew);
}

#[test]
fn default_action_uses_lobby_for_recovery_only_rows() {
    let temp_dir = tempfile::tempdir().unwrap();
    let setup_manager = WorkspaceManager::new(MockBackend::default(), temp_dir.path());
    let stale = setup_manager
        .create_workspace("old".to_string(), "simple".to_string(), true)
        .unwrap();
    assert_eq!(stale.display_name, "old");

    let manager = WorkspaceManager::new(MockBackend::default(), temp_dir.path());

    match manager.default_action().unwrap() {
        DefaultAction::Lobby(rows) => {
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].display_name, "old");
            assert_eq!(rows[0].state, ReconciledState::StaleMetadata);
        }
        other => panic!("expected lobby for stale row, got {other:?}"),
    }
}

#[test]
fn default_action_shows_lobby_when_running_workspace_has_recovery_rows() {
    let temp_dir = tempfile::tempdir().unwrap();
    let setup_manager = WorkspaceManager::new(MockBackend::default(), temp_dir.path());
    let running = setup_manager
        .create_workspace("running".to_string(), "simple".to_string(), true)
        .unwrap();
    setup_manager
        .create_workspace("stale".to_string(), "simple".to_string(), true)
        .unwrap();

    let backend = MockBackend::with_sessions(vec![&running.backend_session]);
    let manager = WorkspaceManager::new(backend, temp_dir.path());

    match manager.default_action().unwrap() {
        DefaultAction::Lobby(sessions) => {
            assert!(sessions
                .iter()
                .any(|session| session.state == ReconciledState::Normal));
            assert!(sessions
                .iter()
                .any(|session| session.state == ReconciledState::StaleMetadata));
        }
        action => panic!("expected lobby, got {action:?}"),
    }
}

#[test]
fn default_action_attaches_single_running_workspace() {
    let temp_dir = tempfile::tempdir().unwrap();
    let backend = MockBackend::default();
    let manager = WorkspaceManager::new(backend.clone(), temp_dir.path());
    let metadata = manager
        .create_workspace("app".to_string(), "simple".to_string(), true)
        .unwrap();

    assert_eq!(
        manager.default_action().unwrap(),
        DefaultAction::Attach("app".to_string())
    );

    manager.attach_workspace(None).unwrap();
    assert_eq!(backend.attached(), vec![metadata.backend_session]);
}

#[test]
fn attach_allows_exited_backend_session_to_resurrect_workspace() {
    let temp_dir = tempfile::tempdir().unwrap();
    let setup_manager = WorkspaceManager::new(MockBackend::default(), temp_dir.path());
    let metadata = setup_manager
        .create_workspace("exited".to_string(), "simple".to_string(), true)
        .unwrap();
    let backend = MockBackend::with_exited_sessions(vec![&metadata.backend_session]);
    let manager = WorkspaceManager::new(backend.clone(), temp_dir.path());

    manager.attach_workspace(Some("exited")).unwrap();

    assert_eq!(backend.attached(), vec![metadata.backend_session]);
}

#[test]
fn attach_without_selector_uses_only_attachable_metadata() {
    let temp_dir = tempfile::tempdir().unwrap();
    let setup_manager = WorkspaceManager::new(MockBackend::default(), temp_dir.path());
    let app = setup_manager
        .create_workspace("app".to_string(), "simple".to_string(), true)
        .unwrap();
    setup_manager
        .create_workspace("stale".to_string(), "simple".to_string(), true)
        .unwrap();
    let backend = MockBackend::with_sessions(vec![&app.backend_session]);
    let manager = WorkspaceManager::new(backend.clone(), temp_dir.path());

    manager.attach_workspace(None).unwrap();

    assert_eq!(backend.attached(), vec![app.backend_session]);
}

#[test]
fn attach_updates_workspace_last_used_timestamp() {
    let temp_dir = tempfile::tempdir().unwrap();
    let setup_manager = WorkspaceManager::new(MockBackend::default(), temp_dir.path());
    let metadata = setup_manager
        .create_workspace("dev".to_string(), "simple".to_string(), true)
        .unwrap();
    let path = temp_dir.path().join(format!("{}.json", metadata.id));
    let before = read_metadata(&path).unwrap().updated_at;

    let backend = MockBackend::with_sessions(vec![&metadata.backend_session]);
    let manager = WorkspaceManager::new(backend, temp_dir.path());
    manager.attach_workspace(Some("dev")).unwrap();

    let after = read_metadata(&path).unwrap().updated_at;
    assert_ne!(after, "1970-01-01T00:00:00Z");
    assert!(after >= before);
}

#[test]
fn attach_does_not_recreate_metadata_removed_while_attached() {
    let temp_dir = tempfile::tempdir().unwrap();
    let checked_metadata_path = Rc::new(RefCell::new(PathBuf::new()));
    let backend = MetadataRemovingAttachBackend::new(checked_metadata_path.clone());
    let manager = WorkspaceManager::new(backend, temp_dir.path());
    let metadata = manager
        .create_workspace("app".to_string(), "simple".to_string(), true)
        .unwrap();
    let path = metadata_path(temp_dir.path(), &metadata.id.to_string());
    *checked_metadata_path.borrow_mut() = path.clone();

    manager.attach_workspace(Some("app")).unwrap();

    assert!(!path.exists());
}

#[test]
fn attach_rejects_stale_workspace_before_backend_attach() {
    let temp_dir = tempfile::tempdir().unwrap();
    let setup_manager = WorkspaceManager::new(MockBackend::default(), temp_dir.path());
    setup_manager
        .create_workspace("stale".to_string(), "simple".to_string(), true)
        .unwrap();

    let backend = MockBackend::default();
    let manager = WorkspaceManager::new(backend.clone(), temp_dir.path());

    let error = manager
        .attach_workspace(Some("stale"))
        .expect_err("stale workspace should not attach");

    assert!(error.to_string().contains("stale"));
    assert!(backend.attached().is_empty());
}

#[test]
fn failed_create_removes_metadata_file() {
    let temp_dir = tempfile::tempdir().unwrap();
    let manager = WorkspaceManager::new(
        MockBackend::with_create_error("create failed"),
        temp_dir.path(),
    );

    manager
        .create_workspace("app".to_string(), "simple".to_string(), true)
        .expect_err("backend create should fail");

    assert_eq!(std::fs::read_dir(temp_dir.path()).unwrap().count(), 0);
}

#[test]
fn kill_requires_confirmation_and_removes_metadata() {
    let temp_dir = tempfile::tempdir().unwrap();
    let backend = MockBackend::default();
    let manager = WorkspaceManager::new(backend.clone(), temp_dir.path());
    let metadata = manager
        .create_workspace("app".to_string(), "simple".to_string(), true)
        .unwrap();
    let path = metadata_path(temp_dir.path(), &metadata.id.to_string());

    let error = manager
        .kill_workspace("app", false)
        .expect_err("unconfirmed kill must fail");
    let message = error.to_string();
    assert!(message.contains("refusing to kill workspace app"));
    assert!(message.contains("Project:"));
    assert!(message.contains(metadata.project_path.as_deref().unwrap()));
    assert!(message.contains("This will terminate running commands"));
    assert!(message.contains("nomux kill app --yes"));
    assert!(path.exists());

    manager.kill_workspace("app", true).unwrap();
    assert_eq!(backend.killed(), vec![metadata.backend_session]);
    assert!(!path.exists());
}

#[test]
fn kill_removes_metadata_before_backend_kill() {
    let temp_dir = tempfile::tempdir().unwrap();
    let checked_metadata_path = Rc::new(RefCell::new(PathBuf::new()));
    let backend = MetadataCheckingBackend::new(checked_metadata_path.clone());
    let manager = WorkspaceManager::new(backend.clone(), temp_dir.path());
    let metadata = manager
        .create_workspace("app".to_string(), "simple".to_string(), true)
        .unwrap();
    *checked_metadata_path.borrow_mut() = metadata_path(temp_dir.path(), &metadata.id.to_string());

    manager.kill_workspace("app", true).unwrap();

    assert_eq!(backend.metadata_existed_at_kill(), Some(false));
}

#[test]
fn failed_kill_restores_metadata() {
    let temp_dir = tempfile::tempdir().unwrap();
    let backend = MockBackend::with_kill_error("permission denied");
    let manager = WorkspaceManager::new(backend, temp_dir.path());
    let metadata = manager
        .create_workspace("app".to_string(), "simple".to_string(), true)
        .unwrap();
    let path = metadata_path(temp_dir.path(), &metadata.id.to_string());

    let error = manager
        .kill_workspace("app", true)
        .expect_err("failed backend kill should fail");

    assert!(error.to_string().contains("failed to kill workspace app"));
    assert!(path.exists());
}

#[test]
fn kill_confirmation_quotes_workspace_command() {
    let temp_dir = tempfile::tempdir().unwrap();
    let backend = MockBackend::default();
    let manager = WorkspaceManager::new(backend, temp_dir.path());
    manager
        .create_workspace("app one".to_string(), "simple".to_string(), true)
        .unwrap();

    let error = manager
        .kill_workspace("app one", false)
        .expect_err("unconfirmed kill must fail");

    assert!(error
        .to_string()
        .contains("Confirm with: nomux kill 'app one' --yes"));
}

#[test]
fn cleanup_requires_confirmation_and_removes_only_stale_metadata() {
    let temp_dir = tempfile::tempdir().unwrap();
    let setup_manager = WorkspaceManager::new(MockBackend::default(), temp_dir.path());
    let stale = setup_manager
        .create_workspace("stale".to_string(), "simple".to_string(), true)
        .unwrap();
    let path = metadata_path(temp_dir.path(), &stale.id.to_string());

    let manager = WorkspaceManager::new(MockBackend::default(), temp_dir.path());
    let error = manager
        .cleanup_stale_workspace("stale", false)
        .expect_err("cleanup without confirmation must fail");
    let message = error.to_string();
    assert!(message.contains("refusing to clean up workspace stale"));
    assert!(message.contains("Project:"));
    assert!(message.contains(stale.project_path.as_deref().unwrap()));
    assert!(message.contains("only removes stale NoMux metadata"));
    assert!(message.contains("does not kill running commands"));
    assert!(message.contains("nomux cleanup stale --yes"));
    assert!(path.exists());

    manager.cleanup_stale_workspace("stale", true).unwrap();
    assert!(!path.exists());
}

#[test]
fn cleanup_confirmation_quotes_workspace_command() {
    let temp_dir = tempfile::tempdir().unwrap();
    let setup_manager = WorkspaceManager::new(MockBackend::default(), temp_dir.path());
    setup_manager
        .create_workspace("stale one".to_string(), "simple".to_string(), true)
        .unwrap();

    let manager = WorkspaceManager::new(MockBackend::default(), temp_dir.path());
    let error = manager
        .cleanup_stale_workspace("stale one", false)
        .expect_err("cleanup without confirmation must fail");

    assert!(error
        .to_string()
        .contains("Confirm with: nomux cleanup 'stale one' --yes"));
}

#[test]
fn cleanup_refuses_running_workspace() {
    let temp_dir = tempfile::tempdir().unwrap();
    let setup_manager = WorkspaceManager::new(MockBackend::default(), temp_dir.path());
    let running = setup_manager
        .create_workspace("running".to_string(), "simple".to_string(), true)
        .unwrap();

    let backend = MockBackend::with_sessions(vec![&running.backend_session]);
    let manager = WorkspaceManager::new(backend, temp_dir.path());

    let error = manager
        .cleanup_stale_workspace("running", true)
        .expect_err("running workspace cleanup must fail");

    assert!(error.to_string().contains("still running"));
}

#[test]
fn cleanup_running_refusal_quotes_kill_command() {
    let temp_dir = tempfile::tempdir().unwrap();
    let setup_manager = WorkspaceManager::new(MockBackend::default(), temp_dir.path());
    let running = setup_manager
        .create_workspace("app one".to_string(), "simple".to_string(), true)
        .unwrap();

    let backend = MockBackend::with_sessions(vec![&running.backend_session]);
    let manager = WorkspaceManager::new(backend, temp_dir.path());

    let error = manager
        .cleanup_stale_workspace("app one", true)
        .expect_err("running workspace cleanup must fail");

    assert!(error
        .to_string()
        .contains("use `nomux kill 'app one' --yes` to stop it"));
}

fn metadata_path(dir: &Path, id: &str) -> std::path::PathBuf {
    dir.join(format!("{id}.json"))
}
