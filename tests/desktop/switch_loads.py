"""How the outlives-a-switch area tells the lines in which Quickshell says it loaded its files.

A switch must hand the shell over without the old shell loading its files again, so the area
counts, in the old shell's journal, the lines in which Quickshell itself names its
configuration. Twice on the net, at 5a6aeab2 and 6f291ac8, a line of the shell's QML held the
word too, its report of the rows the launcher shows naming "Read the configuration again", and
was counted as a second load. It lives apart from the area's test so its cases run off any VM
(switch-loads-test.py), on the lines as the journal gave them.
"""

from __future__ import annotations

import re

# How a line of Quickshell's own opens in the journal: its level and nothing more before the
# colon, in its colours or out of them. A line under a category names it after the level
# ("INFO qml:"), and a piece broken off a long line opens with neither.
OWN = re.compile(r"(?:\x1b\[[0-9;]*m)*\s*[A-Z]+(?:\x1b\[[0-9;]*m)*:(?P<said>.*)")


def loads_said(journal: str) -> list[str]:
    """Give each line of a shell's journal in which Quickshell itself names its configuration.

    It splits only at a newline, as the journal does: what the launcher shows is JSON, which
    keeps a line or paragraph separator someone typed as it is, and Python's splitlines would
    break a report there into pieces that open as no line does.
    """
    lines = ((line, OWN.fullmatch(line)) for line in journal.split("\n"))
    return [line for line, own in lines if own and "configuration" in own["said"].lower()]
