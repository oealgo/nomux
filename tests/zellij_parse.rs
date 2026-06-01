use nomux::backend::zellij::parse_list_sessions;

#[test]
fn list_sessions_parser_strips_ansi_from_session_names() {
    let sessions =
        parse_list_sessions("\u{1b}[32;1mnomux-abc\u{1b}[m [Created \u{1b}[35;1m0s\u{1b}[m ago]\n");

    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0].name, "nomux-abc");
}

#[test]
fn list_sessions_parser_uses_first_plain_token() {
    let sessions = parse_list_sessions("demo [Created 0s ago] (EXITED - attach to resurrect)\n");

    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0].name, "demo");
}
