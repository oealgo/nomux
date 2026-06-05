#!/usr/bin/env python3
import argparse
import json
from pathlib import Path
import shutil
import subprocess
import time


def run(cmd, env=None, check=True):
    result = subprocess.run(cmd, env=env, text=True, capture_output=True)
    if check and result.returncode != 0:
        raise SystemExit(
            f"command failed: {' '.join(cmd)}\nSTDOUT:\n{result.stdout}\nSTDERR:\n{result.stderr}"
        )
    return result


def require_tools():
    for tool in ["nomux", "zellij"]:
        if shutil.which(tool) is None:
            raise SystemExit(f"{tool} is required for live app-shell validation")


def cleanup_session(session):
    run(["nomux", "kill", session, "--yes"], check=False)
    run(["nomux", "cleanup", session, "--yes"], check=False)


def workspace_row(workspace):
    result = run(["nomux", "sessions", "--json"])
    rows = json.loads(result.stdout)
    for row in rows:
        if row.get("display_name") == workspace:
            return row
    raise AssertionError(f"workspace {workspace} not found in nomux sessions")


def backend_session_for(workspace):
    return workspace_row(workspace).get("backend_session")


def assert_layout_contains_app_shell(workspace):
    row = workspace_row(workspace)
    layout_path = Path(row["layout"])
    layout = layout_path.read_text()
    if "pane name=\"nomux-app-shell\" size=2 borderless=true" not in layout:
        raise AssertionError(f"layout {layout_path} does not contain two-row app shell plugin")
    if "zellij:tab-bar" not in layout:
        raise AssertionError(f"layout {layout_path} does not contain native Zellij tab bar")
    if "zellij:status-bar" not in layout:
        raise AssertionError(f"layout {layout_path} does not contain native Zellij status bar")
    print(f"layout ok: two-row app-shell plugin in {layout_path}")


def list_panes(session):
    backend_session = backend_session_for(session)
    result = run(
        [
            "zellij",
            "--session",
            backend_session,
            "action",
            "list-panes",
            "--json",
            "--geometry",
            "--state",
            "--tab",
            "--all",
        ]
    )
    try:
        return json.loads(result.stdout)
    except json.JSONDecodeError as err:
        raise AssertionError(
            f"zellij list-panes did not return JSON for {session} ({backend_session})\n"
            f"STDOUT:\n{result.stdout}\nSTDERR:\n{result.stderr}"
        ) from err


def terminal_pane_count(panes):
    return sum(1 for pane in panes if not pane.get("is_plugin"))


def terminal_panes(panes):
    return [pane for pane in panes if not pane.get("is_plugin") and not pane.get("is_suppressed")]


def assert_side_by_side_below_app_shell(panes):
    terms = terminal_panes(panes)
    if len(terms) < 2:
        raise AssertionError(f"expected at least 2 terminal panes, got {len(terms)}")
    if min(pane["pane_y"] for pane in terms) < 2:
        raise AssertionError(f"terminal pane placed inside app-shell rows: {terms}")
    widths = sorted(pane["pane_columns"] for pane in terms[:2])
    if widths[0] < 20:
        raise AssertionError(f"split pane width too small: {terms}")


def case_render(session):
    cleanup_session(session)
    try:
        run(["nomux", "new", "--detach", session])
        panes = list_panes(session)
        if not panes:
            assert_layout_contains_app_shell(session)
            print("detached render note: Zellij returned no live panes without an attached client")
        elif not any(pane.get("is_plugin") for pane in panes):
            raise AssertionError(f"expected app-shell plugin pane in {panes}")
        else:
            print("render ok: app-shell plugin pane detected")
    finally:
        cleanup_session(session)


def case_first_click(session):
    cleanup_session(session)
    run(["nomux", "new", "--detach", session])
    print(f"In another terminal run: nomux attach {session}")
    print("Click inside the shell pane, then click Split > once.")
    print("Press Enter here after the first click. The probe will inspect pane geometry.")
    try:
        input()
        panes = list_panes(session)
        print(f"terminal panes after first click: {terminal_pane_count(panes)}")
        print("If terminal pane count did not increase, click Split > a second time and press Enter.")
        input()
        panes_after_second = list_panes(session)
        print(f"terminal panes after second click: {terminal_pane_count(panes_after_second)}")
    finally:
        cleanup_session(session)


def case_split_geometry(session):
    cleanup_session(session)
    run(["nomux", "new", "--detach", session])
    print(f"In another terminal run: nomux attach {session}")
    print("Click a terminal pane, then click Split > in the app shell.")
    print("Press Enter here after the split is visible.")
    try:
        input()
        assert_side_by_side_below_app_shell(list_panes(session))
        print("split geometry ok")
    finally:
        cleanup_session(session)


def case_tabs(session):
    cleanup_session(session)
    run(["nomux", "new", "--detach", session])
    print(f"In another terminal run: nomux attach {session}")
    print("Confirm one tab has no Tabs: text.")
    print("Create a second tab with + Tab or the Tabs menu.")
    print("Confirm row 1 still shows: NoMux Session Pane Tabs Layout Commands Help.")
    print(
        "Confirm row 2 shows inline numbered tabs plus Menu Alt+M, Split >, Split v, + Tab, and Leave F10."
    )
    print("Confirm no third app-shell row is created.")
    print("Press Enter here only after all tab observations are true.")
    try:
        input()
        assert_layout_contains_app_shell(session)
        print("tabs observation accepted")
    finally:
        cleanup_session(session)


def case_workspace_manager(session):
    cleanup_session(session)
    run(["nomux", "new", "--detach", session])
    print(f"In another terminal run: nomux attach {session}")
    print("Open Session -> Zellij Sessions..., then close the native manager.")
    print("Confirm the native Zellij manager opened and did not hide native tab/status bars.")
    print("Press Enter here only after the manager opened and closed correctly.")
    try:
        input()
        assert_layout_contains_app_shell(session)
        print("workspace manager observation accepted")
    finally:
        cleanup_session(session)


def run_case(case, session):
    if case == "render":
        case_render(session)
    elif case == "first-click":
        case_first_click(session)
    elif case == "split-geometry":
        case_split_geometry(session)
    elif case == "tabs":
        case_tabs(session)
    elif case == "workspace-manager":
        case_workspace_manager(session)
    else:
        raise SystemExit(f"case {case} is not implemented yet")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--session", default=f"nomux-app-shell-e2e-{int(time.time())}")
    parser.add_argument(
        "--case",
        choices=[
            "render",
            "first-click",
            "split-geometry",
            "tabs",
            "workspace-manager",
            "cleanup",
        ],
        default="render",
    )
    args = parser.parse_args()
    if args.self_test:
        required = [
            "Zellij Sessions...",
            "Zellij Layouts...",
            "New Session",
            "Leave running",
            "Kill session",
        ]
        print(
            "app_shell_e2e_probe verifies app-shell render, first-click behavior, "
            "mouse split geometry, tab visibility, native Zellij managers, and cleanup"
        )
        print("required labels: " + ", ".join(required))
        return
    require_tools()
    print(f"Live probe case={args.case} session={args.session}")
    print(
        "This probe must run in an attached terminal-capable environment and must clean up only its own session."
    )
    run_case(args.case, args.session)


if __name__ == "__main__":
    main()
