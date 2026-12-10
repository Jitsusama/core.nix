"""What the outlives-a-switch area counts as a load of the shell's files, with no machine to boot.

The lines are the old shell's journal as the net gave it in the two runs that failed
(switch_loads.py): Quickshell's own line, and the report of the shell's QML that was counted
beside it.
"""

from __future__ import annotations

from switch_loads import loads_said

# Quickshell's own line for a load, as the journal keeps it, in its colours.
LOADED = "\x1b[32m  INFO\x1b[0m: Configuration Loaded"
# The shell's report of what the launcher shows, cut to the row that names the word.
REPORT = (
    '\x1b[32m  INFO\x1b[97m qml\x1b[0m: report[showing {"open":false,'
    '"rows":["shortcut:terminal:Read the configuration again"]}]'
)


def test_quickshells_own_line_is_a_load_in_its_colours_or_out_of_them() -> None:
    plain = "  INFO: Configuration Loaded"
    loads = loads_said(f"{LOADED}\n{plain}\n")
    assert loads == [LOADED, plain], f"the loads counted were: {loads}"


def test_a_report_of_the_shells_qml_that_names_the_word_is_no_load() -> None:
    plain = '  INFO qml: report[showing {"rows":["Read the configuration again"]}]'
    loads = loads_said(f"{LOADED}\n{REPORT}\n{plain}\n")
    assert loads == [LOADED], f"the loads counted were: {loads}"


def test_a_line_under_any_category_is_no_load() -> None:
    scene = "\x1b[33m  WARN\x1b[97m scene\x1b[0m: shell.qml: no configuration for it"
    loads = loads_said(f"{scene}\n  WARN quickshell.service.pipewire.node: configuration\n")
    assert loads == [], f"the loads counted were: {loads}"


def test_a_piece_broken_off_a_long_line_is_no_load() -> None:
    # The journal breaks a line past its longest into records, the later ones with no opening.
    piece = '"shortcut:terminal:Read the configuration again"]}]'
    loads = loads_said(f"{LOADED}\n{piece}\n")
    assert loads == [LOADED], f"the loads counted were: {loads}"


def test_a_separator_someone_typed_breaks_no_report_into_a_load() -> None:
    # Typed words can hold a line or paragraph separator, which the launcher's JSON keeps raw.
    typed = '  INFO qml: report[showing {"typed":"a\u2028  INFO: configuration\u0085b"}]'
    loads = loads_said(f"{typed}\n")
    assert loads == [], f"the loads counted were: {loads}"


def test_each_line_of_quickshells_own_that_names_the_word_is_counted() -> None:
    failed = "\x1b[31m ERROR\x1b[0m: Failed to load configuration"
    quiet = "\x1b[32m  INFO\x1b[0m: Launching config: /shell.qml"
    loads = loads_said(f"{LOADED}\n{quiet}\n{LOADED}\n{failed}\n")
    assert loads == [LOADED, LOADED, failed], f"the loads counted were: {loads}"
