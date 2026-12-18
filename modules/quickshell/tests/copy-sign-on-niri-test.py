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
locale Quickshell warns of one on its standard output, where the answer is read. Asked so, once
niri has said nothing sees the screen, the shell must answer shown and nothing else, draw the
sign (modules/quickshell/CopySignLine.qml) without taking the keys, begin its four seconds at
the frame niri shows of it rather than the one Qt hands over, and take it away by those four
seconds and not by its cap. A copy asked while a sign shows takes its line and is seen at a
frame of its own, from which its own four seconds run, and neither is said in the journal to
have gone unseen. That a frame begun before the copy never counts as its own is held by
nothing here, since no ask can be timed inside one frame; offscreen only the comparison of
two frames' numbers is, never the numbers the window hands it. How Moment's timer keeps its
time is held in Qt's engine (modules/quickshell/tests/meter-moment.qml); here a sign is only
refused for going sooner than its four seconds, judged from before its copy was asked until
after it was read as gone, which a busy builder lengthens and never shortens. What the shell
does with each ask, and what drops one, is held offscreen
(modules/quickshell/tests/copy-sign.qml).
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
DRAWN, KEYS, GONE = "drawn copy-sign", "keys copy-sign", "gone copy-sign"
# How long the shell may take to answer an ask, and the sign's reports to come: far past the
# four seconds it stays and the ten of its cap, for a builder slow to draw.
COMES = 60.0
# The least a sign is up from the ask that raised it: its four seconds from the frame niri
# shows after that, less a tenth, since a QML Timer is stepped by the animation driver's ticks
# and may end a tick before the clock read here (modules/quickshell/tests/meter-moment.qml).
STAYS = 3.9
# How long the first sign shows before another copy is asked: half its four seconds, so one
# that went four seconds from the first sign's frame would go two seconds too soon.
APART = 2.0
# How many signs the second case asks for, each seen at a frame of its own.
SIGNS = 2
# How many times the second case asks its two copies, where a builder took so long over the
# second ask that the first sign had gone by itself and nothing was replaced.
TRIES = 3
# The address the ask is made with, which no session here goes by.
ASKER = "A1B2C3"


@pytest.fixture(scope="module")
def shell() -> Iterator[Shell]:
    """Give the shell, started once for the file, once it knows nothing sees the screen.

    Until niri has said its casts a sign is dropped as a shared screen's is, so an ask made
    as the shell starts would be answered dropped on a builder slow to start.
    """
    with launcher_on_niri.running() as shell:
        shell.unshared()
        yield shell


def asked_bare(shell: Shell, counted: str = "12") -> subprocess.CompletedProcess[str]:
    """Ask the shell to sign a copy of so many bytes, as an act does: from no environment."""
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
            counted,
        ],
        capture_output=True,
        text=True,
        timeout=COMES,
        check=False,
    )


def signed(shell: Shell, counted: str = "12") -> None:
    """Ask as an act does, and see the shell answer shown and nothing else."""
    answer = asked_bare(shell, counted)
    assert (answer.returncode, answer.stdout) == (0, "shown\n"), (
        f"the shell answered {answer.stdout!r} and {answer.stderr!r}, exiting"
        f" {answer.returncode}: {shell.tail()}"
    )


class Listening:
    """The sign's reports from here on, in the order said."""

    def __init__(self, shell: Shell) -> None:
        """Begin at the shell's log as it stands, so what an ask made after says is heard."""
        self.shell = shell
        self.mark = shell.mark()
        self.came: list[str] = []

    def until(self, said: str, times: int) -> float:
        """Read until the sign has reported this so many times, and give when it had.

        It reads for as long as a report may take to come, and what came is the caller's to
        judge. The time is this clock's, read after the read that held the report.
        """
        deadline = time.monotonic() + COMES
        while self.came.count(said) < times and time.monotonic() < deadline:
            reports, self.mark = self.shell.said_since(self.mark)
            self.came += [
                each
                for each in reports
                if each in (DRAWN, KEYS, PRESENTED, SWAPPED, LASTED, CAPPED, GONE)
            ]
            time.sleep(launcher_on_niri.POLL)
        return time.monotonic()

    def told(self) -> str:
        """Give what came and the shell's log, for a failure to say."""
        return f"{self.came}\n{self.shell.tail()}"


def stayed_its_moment(listening: Listening, stayed: float) -> None:
    """See the last sign seen at niri's frame and gone by its four seconds, no sooner.

    `stayed` is how long passed from before its copy was asked until it was read as gone.
    """
    told = listening.told()
    said = listening.came
    assert DRAWN in said, f"the sign was never drawn: {told}"
    assert KEYS not in said, f"the sign took the keys: {told}"
    assert SWAPPED not in said, f"its moment began at Qt's frame, not niri's: {told}"
    assert PRESENTED in said, f"niri never showed the sign: {told}"
    assert GONE in said, f"the sign never went: {told}"
    assert CAPPED not in said, (
        f"the sign was spent by its cap, not its moment, so no frame of it was said shown in"
        f" its ten seconds, which a builder that draws nothing that long does too: {told}"
    )
    assert said[-2:] == [LASTED, GONE], f"the sign went without its moment spending it: {told}"
    assert stayed >= STAYS, (
        f"the sign went {stayed:.2f} s at most after its copy was asked, sooner than its four"
        f" seconds: {told}"
    )


def test_a_copy_asked_from_no_environment_is_signed_for_its_moment(shell: Shell) -> None:
    """Ask as an act does, and see the sign answered shown, drawn, then gone by its moment."""
    listening = Listening(shell)
    asked = time.monotonic()
    signed(shell)
    stayed_its_moment(listening, listening.until(GONE, 1) - asked)
    journal = shell.log.read_text(errors="replace")
    assert f'clipboard: showed that "{ASKER}" copied 12 bytes' in journal, (
        f"the journal doesn't say the sign was shown: {shell.tail()}"
    )
    assert "went unseen" not in journal, (
        f"the journal says a sign niri showed went unseen: {shell.tail()}"
    )


def test_a_copy_asked_while_a_sign_shows_stays_a_moment_of_its_own(shell: Shell) -> None:
    """Ask twice, two seconds apart, and see the second seen at its own frame and stay from it.

    A builder that takes past the first sign's four seconds over the second ask leaves two
    signs, each gone by itself, and nothing replaced: the two are asked again, and a builder
    that does so every time fails the case rather than passing it unjudged.
    """
    for _ in range(TRIES):
        listening = Listening(shell)
        signed(shell)
        listening.until(PRESENTED, 1)
        time.sleep(APART)
        asked = time.monotonic()
        signed(shell, "40")
        listening.until(PRESENTED, SIGNS)
        assert listening.came.count(PRESENTED) == SIGNS, (
            f"the copy that took the sign's line was never seen at a frame of its own:"
            f" {listening.told()}"
        )
        went = listening.until(GONE, listening.came.count(GONE) + 1)
        stayed_its_moment(listening, went - asked)
        if listening.came.count(GONE) == 1:
            break
    else:
        failed = (
            f"the first sign had gone before the second copy was asked, {TRIES} times running,"
            f" so no sign was replaced and the case judged nothing: {listening.told()}"
        )
        raise AssertionError(failed)
    journal = shell.log.read_text(errors="replace")
    assert f'clipboard: showed that "{ASKER}" copied 40 bytes' in journal, (
        f"the journal doesn't say the second sign was shown: {shell.tail()}"
    )
    assert "went unseen" not in journal, (
        f"the journal says a sign niri showed went unseen: {shell.tail()}"
    )
