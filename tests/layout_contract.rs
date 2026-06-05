#[test]
fn built_in_layouts_show_nomux_action_help_pane() {
    for layout_name in ["default", "dev", "grid", "monitor", "simple"] {
        let layout_path = format!("layouts/{layout_name}.kdl");
        let layout = std::fs::read_to_string(&layout_path).expect("read layout");

        assert!(layout.contains("zellij:tab-bar"), "{layout_name}");
        assert!(layout.contains("zellij:status-bar"), "{layout_name}");
        assert!(layout.contains("nomux action bar --watch"), "{layout_name}");
        assert!(
            layout.contains("Session | Pane | Tabs | Layout | Commands | Help"),
            "{layout_name}"
        );
        assert!(layout.contains("[F3] Split>"), "{layout_name}");
        assert!(layout.contains("[F4] Splitv"), "{layout_name}");
        assert!(layout.contains("[F10] Leave"), "{layout_name}");
        assert!(layout.contains("nomux = switch workspace"), "{layout_name}");
        assert!(layout.contains("borderless=true"), "{layout_name}");
        assert!(layout.contains("size=2"), "{layout_name}");
        assert!(!layout.contains("--width 80"), "{layout_name}");
    }
}
