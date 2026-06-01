use nomux::{layouts, paths::NomuxPaths};

#[test]
fn simple_layout_is_materialized_into_nomux_home() {
    let temp_dir = tempfile::tempdir().unwrap();
    let paths = NomuxPaths::from_home(temp_dir.path().to_path_buf());

    let layout_path = layouts::materialize_builtin_layout(&paths, "simple").unwrap();
    let layout = std::fs::read_to_string(&layout_path).unwrap();

    assert_eq!(
        layout_path,
        temp_dir.path().join("layouts").join("simple.kdl")
    );
    assert!(layout.contains("nomux action help"));
    assert!(layout.contains("tail -f /dev/null"));
    assert!(!layout.contains("sleep infinity"));
}

#[test]
fn monitor_layout_is_materialized_into_nomux_home() {
    let temp_dir = tempfile::tempdir().unwrap();
    let paths = NomuxPaths::from_home(temp_dir.path().to_path_buf());

    let layout_path = layouts::materialize_builtin_layout(&paths, "monitor").unwrap();
    let layout = std::fs::read_to_string(&layout_path).unwrap();

    assert_eq!(
        layout_path,
        temp_dir.path().join("layouts").join("monitor.kdl")
    );
    assert!(layout.contains("pane name=\"monitor\""));
    assert!(layout.contains("nomux action help"));
    assert!(layout.contains("tail -f /dev/null"));
    assert!(!layout.contains("sleep infinity"));
}

#[test]
fn unknown_builtin_layout_is_rejected() {
    let temp_dir = tempfile::tempdir().unwrap();
    let paths = NomuxPaths::from_home(temp_dir.path().to_path_buf());

    let error = layouts::materialize_builtin_layout(&paths, "missing")
        .expect_err("unknown built-in layout should fail");

    assert!(error.to_string().contains("unknown built-in layout"));
}
