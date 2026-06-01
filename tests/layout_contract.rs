#[test]
fn built_in_layouts_show_nomux_action_help_pane() {
    for layout_name in ["default", "dev", "grid", "monitor", "simple"] {
        let layout_path = format!("layouts/{layout_name}.kdl");
        let layout = std::fs::read_to_string(&layout_path).expect("read layout");

        assert!(layout.contains("nomux action bar"), "{layout_name}");
        assert!(layout.contains("F4 D"), "{layout_name}");
        assert!(layout.contains("F5 Ren"), "{layout_name}");
        assert!(layout.contains("F10 Detach"), "{layout_name}");
        assert!(layout.contains("borderless=true"), "{layout_name}");
        assert!(layout.contains("size=8"), "{layout_name}");
    }
}
