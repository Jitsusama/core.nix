"""A copy asked of the shell from no environment is signed for its moment, on niri.

modules/quickshell/checks/clipboard.nix runs this through pytest inside tests/lib/nested-niri.sh,
with the shell launcher_on_niri.py starts. A node's act puts a session's text on the clipboard of
the desktop its person is at, and asks the shell first to sign the copy
(modules/quickshell/CopySign.qml): it copies only where the shell answers that the sign was
shown. The act is run with no environment, so here the shell is asked as the act asks it: with
nothing but the account's runtime folder, which the act knows from niri's socket, where the
account's configuration is, and a locale, on whatever display the shell is on. Quickshell finds
a running shell by the path of its configuration as it was named, never by where a link leads,
so the ask names the folder this shell was started from as the one its configurations are in;
an account's shell is started as its default configuration, which its home alone names. With no
locale Quickshell warns of one on its standard output, where the answer is read. Asked so, the
shell must answer shown and nothing else, draw the sign (modules/quickshell/CopySignLine.qml), begin its four
seconds at the frame niri shows of it rather than the one Qt hands over, and take it away by
those four seconds and not by its cap. How long that is, is Moment's own timer, which Qt's engine
holds (modules/quickshell/tests/meter-moment.qml), so no time is judged here; what the shell does
with each ask, and what drops one, is held offscreen (modules/quickshell/tests/copy-sign.qml).
"""

from __future__ import annotations

import os
import shutil
import subprocess
import time
from typing import TYPE_CHECKING

import launcher_on_niri
import pytest

if TYPE_CHECKING:
    from collections.abc import Iterator

    from launcher_on_niri import Shell

# What "seen" says when the moment began at niri's presented frame, and at Qt's swapped one.
PRESENTED, SWAPPED = "seen copy-sign presented", "seen copy-sign swapped"
# What "spent" says when its four seconds from that frame spent it, and when its cap did.
LASTED, CAPPED = "spent copy-sign in its moment", "spent copy-sign at its most"
# How long the shell may take to answer an ask, and the sign's reports to come: far past the
# four seconds it stays and the ten of its cap, for a builder slow to draw.
COMES = 60.0
# The address the ask is made with, which no session here goes by.
ASKER = "A1B2C3"


@pytest.fixture(scope="module")
def shell() -> Iterator[Shell]:
    """Give the shell, started once for the file."""
    with launcher_on_niri.running() as shell:
        yield shell


def asked_bare(shell: Shell) -> subprocess.CompletedProcess[str]:
    """Ask the shell to sign a copy of 12 bytes, as an act does: from no environment."""
    qs = shutil.which("qs")
    assert qs is not None, "no qs to ask the shell with"
    return subprocess.run(
        [
            shutil.which("env") or "env",
            "-i",
            f"XDG_RUNTIME_DIR={os.environ['XDG_RUNTIME_DIR']}",
            f"XDG_CONFIG_HOME={shell.folder.parent}",
            "LANG=C.UTF-8",
            qs,
            "ipc",
            "--any-display",
            "call",
            "clipboard",
            "copied",
            ASKER,
            "12",
        ],
        capture_output=True,
        text=True,
        timeout=COMES,
        check=False,
    )


def heard(shell: Shell, since: int, until: str) -> list[str]:
    """Give the sign's reports since the mark, in the order said, until `until`."""
    came: list[str] = []
    deadline = time.monotonic() + COMES
    while until not in came and time.monotonic() < deadline:
        reports, since = shell.said_since(since)
        came += [
            said
            for said in reports
            if said in ("drawn copy-sign", PRESENTED, SWAPPED, LASTED, CAPPED, "gone copy-sign")
        ]
        time.sleep(launcher_on_niri.POLL)
    return came


def test_a_copy_asked_from_no_environment_is_signed_for_its_moment(shell: Shell) -> None:
    """Ask as an act does, and see the sign answered shown, drawn, then gone by its moment."""
    since = shell.mark()
    answer = asked_bare(shell)
    assert (answer.returncode, answer.stdout) == (0, "shown\n"), (
        f"the shell answered {answer.stdout!r} and {answer.stderr!r}, exiting"
        f" {answer.returncode}: {shell.tail()}"
    )
    came = heard(shell, since, "gone copy-sign")
    told = f"{came}\n{shell.tail()}"
    assert "drawn copy-sign" in came, f"the sign was never drawn: {told}"
    assert SWAPPED not in came, f"its moment began at Qt's frame, not niri's: {told}"
    assert PRESENTED in came, f"niri never showed the sign: {told}"
    assert "gone copy-sign" in came, f"the sign never went: {told}"
    assert CAPPED not in came, f"the sign was spent by its cap, not its moment: {told}"
    assert LASTED in came, f"the sign went without its moment spending it: {told}"
    assert came.index(PRESENTED) < came.index(LASTED) < came.index("gone copy-sign"), (
        f"the sign's moment was spent out of its order: {told}"
    )
    journal = shell.log.read_text(errors="replace")
    assert f'clipboard: showed that "{ASKER}" copied 12 bytes' in journal, (
        f"the journal doesn't say the sign was shown: {shell.tail()}"
    )
