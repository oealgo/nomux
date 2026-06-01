#[test]
fn simple_layout_shows_nomux_action_help_pane() {
    let layout = std::fs::read_to_string("layouts/simple.kdl").expect("read simple layout");

    assert!(layout.contains("nomux action help"));
    assert!(layout.contains("borderless=true"));
    assert!(layout.contains("size=8"));
}
