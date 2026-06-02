#[test]
fn built_in_layouts_show_nomux_action_help_pane() {
    for layout_name in ["default", "dev", "grid", "monitor", "simple"] {
        let layout_path = format!("layouts/{layout_name}.kdl");
        let layout = std::fs::read_to_string(&layout_path).expect("read layout");

        assert!(layout.contains("nomux action bar"), "{layout_name}");
        assert!(layout.contains("F3 Split Right"), "{layout_name}");
        assert!(layout.contains("F4 Split Down"), "{layout_name}");
        assert!(layout.contains("F1 Help"), "{layout_name}");
        assert!(layout.contains("F6 Close"), "{layout_name}");
        assert!(layout.contains("F8 Zoom"), "{layout_name}");
        assert!(layout.contains("F9 Layouts"), "{layout_name}");
        assert!(layout.contains("F12 Mouse"), "{layout_name}");
        assert!(layout.contains("F10 Leave"), "{layout_name}");
        assert!(layout.contains("borderless=true"), "{layout_name}");
        assert!(layout.contains("size=8"), "{layout_name}");
    }
}
