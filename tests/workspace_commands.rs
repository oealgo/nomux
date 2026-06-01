use nomux::{
    backend::{Backend, BackendSession, SplitDirection},
    commands::workspace::{DefaultAction, WorkspaceManager},
    metadata::{read_metadata, ReconciledState},
};
use std::{cell::RefCell, path::Path, rc::Rc};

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
}

impl MockBackend {
    fn with_sessions(sessions: Vec<&str>) -> Self {
        let backend = Self::default();
        backend.state.borrow_mut().sessions = sessions
            .into_iter()
            .map(|name| BackendSession {
                name: name.to_string(),
                attached: None,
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
}

impl Backend for MockBackend {
    fn list_sessions(&self) -> anyhow::Result<Vec<BackendSession>> {
        Ok(self.state.borrow().sessions.clone())
    }

    fn create_session(&self, name: &str, layout: &str, detached: bool) -> anyhow::Result<()> {
        self.state
            .borrow_mut()
            .created
            .push((name.to_string(), layout.to_string(), detached));
        self.state.borrow_mut().sessions.push(BackendSession {
            name: name.to_string(),
            attached: None,
        });
        Ok(())
    }

    fn attach_session(&self, name: &str) -> anyhow::Result<()> {
        self.state.borrow_mut().attached.push(name.to_string());
        Ok(())
    }

    fn kill_session(&self, name: &str) -> anyhow::Result<()> {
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
    assert!(error.to_string().contains("rerun with --yes"));
    assert!(path.exists());

    manager.kill_workspace("app", true).unwrap();
    assert_eq!(backend.killed(), vec![metadata.backend_session]);
    assert!(!path.exists());
}

fn metadata_path(dir: &Path, id: &str) -> std::path::PathBuf {
    dir.join(format!("{id}.json"))
}
