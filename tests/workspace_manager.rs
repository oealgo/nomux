use nomux::{
    backend::{Backend, BackendSession, SplitDirection},
    commands::workspace::WorkspaceManager,
    metadata::{write_metadata, ReconciledState, WorkspaceMetadata},
};
use std::{cell::RefCell, path::Path};

#[derive(Debug, Default)]
struct MockBackend {
    sessions: Vec<BackendSession>,
    list_error: bool,
    create_error: bool,
    created: RefCell<Vec<String>>,
    attached: RefCell<Vec<String>>,
    killed: RefCell<Vec<String>>,
}

impl Backend for MockBackend {
    fn list_sessions(&self) -> anyhow::Result<Vec<BackendSession>> {
        if self.list_error {
            anyhow::bail!("backend unavailable");
        }
        Ok(self.sessions.clone())
    }

    fn create_session(&self, name: &str, _layout: &str, _detached: bool) -> anyhow::Result<()> {
        if self.create_error {
            anyhow::bail!("create failed");
        }
        self.created.borrow_mut().push(name.to_string());
        Ok(())
    }

    fn attach_session(&self, name: &str) -> anyhow::Result<()> {
        self.attached.borrow_mut().push(name.to_string());
        Ok(())
    }

    fn kill_session(&self, name: &str) -> anyhow::Result<()> {
        self.killed.borrow_mut().push(name.to_string());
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
fn sessions_are_empty_when_no_metadata_and_backend_is_unavailable() {
    let temp_dir = tempfile::tempdir().unwrap();
    let manager = WorkspaceManager::new(
        MockBackend {
            list_error: true,
            ..MockBackend::default()
        },
        temp_dir.path(),
    );

    assert!(manager.sessions().unwrap().is_empty());
}

#[test]
fn sessions_reconcile_stale_running_and_unmanaged() {
    let temp_dir = tempfile::tempdir().unwrap();
    let running = write_workspace(temp_dir.path(), "app", "simple");
    let stale = write_workspace(temp_dir.path(), "old", "simple");
    let manager = WorkspaceManager::new(
        MockBackend {
            sessions: vec![
                BackendSession {
                    name: running.backend_session.clone(),
                    attached: None,
                },
                BackendSession {
                    name: "nomux-unmanaged".to_string(),
                    attached: None,
                },
            ],
            ..MockBackend::default()
        },
        temp_dir.path(),
    );

    let sessions = manager.sessions().unwrap();
    let app = sessions
        .iter()
        .find(|item| item.display_name == "app")
        .unwrap();
    let old = sessions
        .iter()
        .find(|item| item.display_name == "old")
        .unwrap();
    let unmanaged = sessions
        .iter()
        .find(|item| item.backend_session == "nomux-unmanaged")
        .unwrap();

    assert_eq!(app.state, ReconciledState::Normal);
    assert_eq!(old.backend_session, stale.backend_session);
    assert_eq!(old.state, ReconciledState::StaleMetadata);
    assert_eq!(unmanaged.state, ReconciledState::UnmanagedBackendSession);
}

#[test]
fn duplicate_workspace_names_are_rejected() {
    let temp_dir = tempfile::tempdir().unwrap();
    write_workspace(temp_dir.path(), "app", "simple");
    let manager = WorkspaceManager::new(MockBackend::default(), temp_dir.path());

    let error = manager
        .create_workspace("app".to_string(), "simple".to_string(), true)
        .expect_err("duplicate name should fail");

    assert!(error.to_string().contains("already exists"));
}

#[test]
fn failed_create_removes_metadata_file() {
    let temp_dir = tempfile::tempdir().unwrap();
    let manager = WorkspaceManager::new(
        MockBackend {
            create_error: true,
            ..MockBackend::default()
        },
        temp_dir.path(),
    );

    manager
        .create_workspace("app".to_string(), "simple".to_string(), true)
        .expect_err("backend create should fail");

    assert_eq!(std::fs::read_dir(temp_dir.path()).unwrap().count(), 0);
}

#[test]
fn kill_requires_explicit_confirmation() {
    let temp_dir = tempfile::tempdir().unwrap();
    write_workspace(temp_dir.path(), "app", "simple");
    let manager = WorkspaceManager::new(MockBackend::default(), temp_dir.path());

    let error = manager
        .kill_workspace("app", false)
        .expect_err("kill without confirmation should fail");

    assert!(error.to_string().contains("--yes"));
}

fn write_workspace(metadata_dir: &Path, display_name: &str, layout: &str) -> WorkspaceMetadata {
    let metadata = WorkspaceMetadata::new(display_name.to_string(), None, layout.to_string());
    let path = metadata_dir.join(format!("{}.json", metadata.id));
    write_metadata(&path, &metadata).unwrap();
    metadata
}
