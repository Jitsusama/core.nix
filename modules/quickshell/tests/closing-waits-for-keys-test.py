"""When launcher_on_niri's close_launcher presses its keys, apart from any niri.

A launcher says it's opening, then open, a moment before niri gives it the keys, and a key
pressed in that moment goes elsewhere and is neither taken nor dropped, which only a loaded
builder shows. Here a stand-in launcher answers as the shell does and fails at the first key
it's sent without the keys, on a clock only the waits move, so the order is held without a
niri to be slow and a wait that can't end fails at once.
"""

from __future__ import annotations

import time
from typing import TYPE_CHECKING

import pytest
from launcher_on_niri import LINK_QUIET, LOST_AFTER, Shell

if TYPE_CHECKING:
    from pathlib import Path

    from launcher_on_niri import Json

# How many times the stand-in is read still opening, where a case has it so, then how many
# times open before it holds the keys, and how many without them again after an Escape, where
# a case has them lapse: past the two reads a close makes of what the Escape did, so the next
# key's own wait is what finds them back.
READS_OPENING = 2
READS_WITHOUT_KEYS = 3
READS_LAPSED = 4
# What closing reads of a launcher already shut: its one look for the keys.
READS_OF_ONE_SHUT = 1


class Clock:
    """A clock the cases own: a wait's sleep moves it on, and nothing else does."""

    def __init__(self) -> None:
        """Start at nothing."""
        self.now = 0.0

    def sleep(self, seconds: float) -> None:
        """Pass the time a wait asked to sleep, at once."""
        self.now += seconds

    def monotonic(self) -> float:
        """Say the time passed."""
        return self.now


@pytest.fixture
def clock(monkeypatch: pytest.MonkeyPatch) -> Clock:
    """Give the waits a clock that only their own sleeps move."""
    clock = Clock()
    monkeypatch.setattr(time, "sleep", clock.sleep)
    monkeypatch.setattr(time, "monotonic", clock.monotonic)
    return clock


class StoodIn(Shell):
    """A launcher that answers showing as the shell does, and takes keys as the launcher does.

    It opens on the find, as a link's does. Escape gives normal, and :q with Return closes it.
    A key sent while it holds no keys fails the case there, since on niri that key is lost.
    A case sets what it has besides: `opening`, the reads it's still opening for; `quiet`, the
    seconds from its opening it drops and counts keys for, as a link's quiet does; `lapse`,
    the reads it's without the keys again after an Escape; `keyless`, never given them; and
    `loses`, how many keys it never hears though it reads as holding them, as one opened
    straight after a close can.
    """

    def __init__(self, folder: Path, clock: Clock) -> None:
        """Stand open on the find, without the keys for its first reads."""
        super().__init__(folder, folder)
        self.log.touch()
        self.clock = clock
        self.up = True
        self.mode = "find"
        self.reads = 0
        self.opening = 0
        self.quiet = 0.0
        self.lapse = 0
        self.keyless = False
        self.loses = 0
        self.lapsed_until = 0
        self.dropped = 0
        self.sent: list[str] = []

    def drawn(self) -> bool:
        """Whether its first frame is drawn, so it says it's open and no longer opening."""
        return self.up and self.reads > self.opening

    def holds_keys(self) -> bool:
        """Whether niri has given it the keys, and hasn't them lapsed."""
        given = self.reads > max(self.opening + READS_WITHOUT_KEYS, self.lapsed_until)
        return self.up and not self.keyless and given

    def showing(self) -> Json:
        """Answer what the launcher's showing call does, of what close_launcher reads."""
        self.reads += 1
        return {
            "open": self.drawn(),
            "opening": self.up and not self.drawn(),
            "keys": self.holds_keys(),
            "mode": self.mode,
            "held": [],
            "operator": "",
            "counted": "",
            "begun": "",
            "quietDropped": self.dropped,
        }

    def execute(self, command: str) -> tuple[int, str]:
        """Answer what's asked of niri, which a failed wait for the keys asks."""
        return 0, f"stood in for {command}"

    def taken(self, key: str) -> bool:
        """Count a key sent, failing for one sent without the keys, and say if it's taken."""
        assert self.holds_keys(), f"{key!r} was sent to a launcher not holding the keys"
        self.sent.append(key)
        if self.loses > 0:
            self.loses -= 1
            return False
        if self.clock.now < self.quiet:
            self.dropped += 1
            return False
        return True

    def send_key(self, key: str) -> None:
        """Take Escape as the launcher does, and Return after :q as its close."""
        if not self.taken(key):
            return
        if key == "esc":
            self.mode = "normal"
            self.lapsed_until = self.reads + self.lapse
        elif key == "ret" and self.sent[-2:] == [":q", "ret"]:
            self.up = False
            self.dropped = 0

    def send_chars(self, text: str) -> None:
        """Take what's typed, which only :q before a Return acts on."""
        self.taken(text)


@pytest.fixture
def shell(tmp_path: Path, clock: Clock) -> StoodIn:
    """Give a launcher stood in, open on the find, on the cases' clock."""
    return StoodIn(tmp_path, clock)


def test_a_launcher_open_without_the_keys_is_sent_none_until_it_holds_them(shell: StoodIn) -> None:
    """A launcher read open before it holds the keys is closed by keys sent after it does."""
    again = shell.close_launcher()
    assert not shell.up, f"the launcher was left open, sent {shell.sent}"
    assert shell.sent == ["esc", ":q", "ret"], f"it was closed by {shell.sent}"
    assert again == 0, f"{again} keys were counted as dropped, with none dropped"


def test_a_launcher_still_opening_is_waited_for_and_closed(shell: StoodIn) -> None:
    """A launcher not yet drawn says it isn't open, and is closed all the same once it is."""
    shell.opening = READS_OPENING
    shell.close_launcher()
    assert not shell.up, f"a launcher read while opening was left open, sent {shell.sent}"
    assert shell.sent == ["esc", ":q", "ret"], f"it was closed by {shell.sent}"


def test_each_key_waits_for_keys_that_lapsed_after_the_last(shell: StoodIn) -> None:
    """Keys gone again after an Escape are waited for before :q, not only before the first."""
    shell.lapse = READS_LAPSED
    shell.close_launcher()
    assert not shell.up, f"the launcher was left open, sent {shell.sent}"
    assert shell.sent == ["esc", ":q", "ret"], f"it was closed by {shell.sent}"


def test_a_key_the_quiet_dropped_is_sent_again_once_the_quiet_is_over(shell: StoodIn) -> None:
    """A link's quiet drops the first Escape, so it's sent again past it, and counted once."""
    shell.quiet = LINK_QUIET
    again = shell.close_launcher()
    assert not shell.up, f"the launcher was left open, sent {shell.sent}"
    assert shell.sent == ["esc", "esc", ":q", "ret"], f"it was closed by {shell.sent}"
    assert again == 1, f"{again} keys were counted as dropped, with one dropped"


def test_an_escape_never_heard_is_pressed_again_once_its_long_unheard(
    shell: StoodIn, clock: Clock
) -> None:
    """An Escape lost though the keys read as held moves nothing, so it's pressed again."""
    shell.loses = 1
    again = shell.close_launcher()
    assert not shell.up, f"the launcher was left open, sent {shell.sent}"
    assert shell.sent == ["esc", "esc", ":q", "ret"], f"it was closed by {shell.sent}"
    assert again == 0, f"{again} keys were counted as dropped by a quiet, with none dropped"
    waited = LOST_AFTER.total_seconds()
    assert clock.now >= waited, f"it was pressed again after {clock.now} s, not {waited}"


def test_a_launcher_never_given_the_keys_is_sent_none_and_niri_is_asked_why(
    shell: StoodIn,
) -> None:
    """A launcher open without the keys for the whole wait fails it saying what niri holds."""
    shell.keyless = True
    with pytest.raises(AssertionError, match="niri's layers:\nstood in for niri msg layers"):
        shell.close_launcher()
    assert shell.sent == [], f"a launcher never holding the keys was sent {shell.sent}"


def test_a_launcher_already_shut_is_sent_nothing(shell: StoodIn, clock: Clock) -> None:
    """A shut launcher holds no keys and never will, so closing it neither waits nor presses."""
    shell.up = False
    assert shell.close_launcher() == 0, "a shut launcher's close counted a dropped key"
    assert shell.sent == [], f"a shut launcher was sent {shell.sent}"
    assert shell.reads == READS_OF_ONE_SHUT, f"a shut launcher was read {shell.reads} times"
    assert clock.now == 0, f"a shut launcher was waited on for {clock.now} s"
