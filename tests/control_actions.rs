use nomux::control::actions;

#[test]
fn essential_actions_include_safe_core_operations() {
    let labels: Vec<_> = actions::essential_actions()
        .into_iter()
        .map(|action| action.label)
        .collect();

    assert!(labels.contains(&"New shell"));
    assert!(labels.contains(&"Split right"));
    assert!(labels.contains(&"Split down"));
    assert!(labels.contains(&"Focus next"));
    assert!(labels.contains(&"Zoom pane"));
    assert!(labels.contains(&"Resize pane"));
    assert!(labels.contains(&"Close pane"));
    assert!(labels.contains(&"Rename pane"));
    assert!(labels.contains(&"Detach"));
    assert!(labels.contains(&"Help"));
}

#[test]
fn close_pane_is_marked_dangerous() {
    let close = actions::essential_actions()
        .into_iter()
        .find(|action| action.label == "Close pane")
        .expect("close action exists");

    assert!(close.dangerous);
}

#[test]
fn detach_description_names_nomux_binding() {
    let detach = actions::essential_actions()
        .into_iter()
        .find(|action| action.label == "Detach")
        .expect("detach action exists");

    assert!(detach.description.contains("F10"));
}

#[test]
fn native_manager_actions_have_plain_language_labels() {
    assert_eq!(
        actions::Action::OpenNativeSessionManager.label(),
        "Zellij Sessions"
    );
    assert_eq!(
        actions::Action::OpenNativeLayoutManager.label(),
        "Zellij Layouts"
    );
}
