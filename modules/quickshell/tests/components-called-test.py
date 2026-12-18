"""What components_called.py refuses, shown on a shell made by hand.

The shell itself holds no such call, so its check passes whether or not the lint can see one:
these cases write the call For You's Start Again made, beside each call like it that is right,
and hold the lint to refusing that one alone.
"""

from __future__ import annotations

from typing import TYPE_CHECKING

from components_called import failures

if TYPE_CHECKING:
    from pathlib import Path

# A component whose own file imports its script by the name they share, and calls it.
MADE = """import "Made.js" as Made
Item {
    function does(one) { return Made.does(one); }
}
"""
# A singleton, which is called by its name.
ONLY = """pragma Singleton
Item {}
"""


def shell(folder: Path, makes: str) -> Path:
    """Lay a shell in `folder`: the component, the singleton and a file that makes the first."""
    (folder / "launcher").mkdir()
    (folder / "launcher" / "Made.qml").write_text(MADE)
    (folder / "Only.qml").write_text(ONLY)
    (folder / "Makes.qml").write_text(makes)
    return folder


def test_a_call_on_a_component_a_file_makes_is_refused_where_it_stands(tmp_path: Path) -> None:
    """A file that makes a component and calls its name is told the line and the call."""
    makes = "Item {\n    Made { id: made }\n    readonly property var did: Made.does(1)\n}\n"
    said = failures(shell(tmp_path, makes))
    assert len(said) == 1, said
    assert said[0].startswith("Makes.qml:3 calls Made.does, "), said


def test_calls_that_reach_something_are_left_alone(tmp_path: Path) -> None:
    """A singleton's call, the component's own, a comment's and a value read pass."""
    makes = (
        "Item {\n"
        "    Made { id: made }\n"
        "    // Made.does(1) is the script's.\n"
        "    readonly property var did: [Only.does(1), made.does(1), Made.Kind]  // Made.does(1)\n"
        "}\n"
    )
    assert failures(shell(tmp_path, makes)) == []


def test_a_script_imported_by_another_name_is_called_by_it(tmp_path: Path) -> None:
    """A file that imports the script by a name of its own calls that, and passes."""
    makes = 'import "launcher/Made.js" as Script\nItem {\n    property var did: Script.does(1)\n}\n'
    assert failures(shell(tmp_path, makes)) == []
