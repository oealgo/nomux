use nomux::metadata::{
    read_metadata, reconcile, write_metadata, PaneKind, PaneMetadata, ReconciledState,
    WorkspaceMetadata, CURRENT_SCHEMA_VERSION,
};

#[test]
fn new_workspace_metadata_has_schema_and_backend_session() {
    let meta = WorkspaceMetadata::new(
        "my-app".to_string(),
        Some("/tmp/my-app".to_string()),
        "simple".to_string(),
    );

    assert_eq!(CURRENT_SCHEMA_VERSION, 1);
    assert_eq!(meta.schema_version, CURRENT_SCHEMA_VERSION);
    assert_eq!(meta.display_name, "my-app");
    assert_eq!(meta.backend, "zellij");
    assert_eq!(meta.backend_session, format!("nomux-{}", meta.id));
    assert_eq!(meta.panes[0].id, "pane-shell");
    assert_eq!(meta.panes[0].label, "shell");
    assert_eq!(meta.panes[0].kind, PaneKind::Shell);
    assert_eq!(meta.panes[0].command, None);
}

#[test]
fn reconciliation_names_stale_metadata() {
    assert_eq!(reconcile(true, false), ReconciledState::StaleMetadata);
}

#[test]
fn reconciliation_names_unmanaged_backend_session() {
    assert_eq!(
        reconcile(false, true),
        ReconciledState::UnmanagedBackendSession
    );
}

#[test]
fn metadata_persistence_round_trips_and_uses_snake_case_pane_kind() {
    let mut meta = WorkspaceMetadata::new("my-app".to_string(), None, "simple".to_string());
    meta.panes.push(PaneMetadata {
        id: "pane-command".to_string(),
        label: "server".to_string(),
        kind: PaneKind::Command,
        command: Some("cargo run".to_string()),
    });

    let temp_dir = tempfile::tempdir().expect("create temp dir");
    let path = temp_dir.path().join("nested").join("metadata.json");

    write_metadata(&path, &meta).expect("write metadata");

    let json = std::fs::read_to_string(&path).expect("read serialized metadata");
    assert!(json.contains(r#""kind": "command""#));
    assert_eq!(read_metadata(&path).expect("read metadata"), meta);
}

#[test]
fn schema_zero_metadata_is_migrated_on_read() {
    let metadata =
        read_metadata(std::path::Path::new("tests/fixtures/metadata/schema0.json")).unwrap();

    assert_eq!(metadata.schema_version, CURRENT_SCHEMA_VERSION);
    assert_eq!(metadata.display_name, "legacy");
    assert_eq!(metadata.backend, "zellij");
    assert_eq!(metadata.backend_session, "nomux-legacy");
    assert_eq!(metadata.layout, "simple");
    assert_eq!(metadata.panes.len(), 1);
    assert_eq!(metadata.panes[0].kind, PaneKind::Shell);
}
