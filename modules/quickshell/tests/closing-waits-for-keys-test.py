"""When launcher_on_niri's close_launcher presses its keys, apart from any niri.

A launcher says it's opening, then open, a moment before niri gives it the keys, and a key
pressed in that moment goes elsewhere and is neither taken nor dropped, which only a loaded
builder shows. Here a stand-in launcher answers as the shell does and fails at the first key
it's sent without the keys, so the order is held without a niri to be slow.
"""

from __future__ import annotations

import time
from typing import TYPE_CHECKING

import pytest
from launcher_on_niri import Shell

if TYPE_CHECKING:
    from pathlib import Path

    from launcher_on_niri import Json

# How many times the stand-in is read still opening, where a case has it so, and then how
# many times open before it holds the keys.
READS_OPENING = 2
READS_WITHOUT_KEYS = 3
# What closing reads of a launcher already shut: its one look for the keys.
READS_OF_ONE_SHUT = 1


class StoodIn(Shell):
    """A launcher that answers showing as the shell does, and takes keys as the launcher does.

    It opens on the find, as a link's does. Escape gives normal, and :q with Return closes it.
    A key sent while it holds no keys fails the case there, since on niri that key is lost.
    """

    def __init__(self, folder: Path, opening: int = 0, quiet: int = 0) -> None:
        """Stand open on the find, read as opening so many times, then open without the keys.

        The first `quiet` keys it's sent with the keys are dropped and counted, as a link's
        quiet drops them.
        """
        super().__init__(folder, folder)
        self.log.touch()
        self.up = True
        self.mode = "find"
        self.reads = 0
        self.opening = opening
        self.quiet = quiet
        self.dropped = 0
        self.sent: list[str] = []

    def drawn(self) -> bool:
        """Whether its first frame is drawn, so it says it's open and no longer opening."""
        return self.up and self.reads > self.opening

    def holds_keys(self) -> bool:
        """Whether niri has given it the keys yet."""
        return self.up and self.reads > self.opening + READS_WITHOUT_KEYS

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

    def taken(self, key: str) -> bool:
        """Count a key sent, failing for one sent without the keys, and say if it's taken."""
        assert self.holds_keys(), f"{key!r} was sent to a launcher not holding the keys"
        self.sent.append(key)
        if self.dropped < self.quiet:
            self.dropped += 1
            return False
        return True

    def send_key(self, key: str) -> None:
        """Take Escape as the launcher does, and Return after :q as its close."""
        if not self.taken(key):
            return
        if key == "esc":
            self.mode = "normal"
        elif key == "ret" and self.sent[-2:] == [":q", "ret"]:
            self.up = False
            self.dropped = 0

    def send_chars(self, text: str) -> None:
        """Take what's typed, which only :q before a Return acts on."""
        self.taken(text)


@pytest.fixture(autouse=True)
def no_waiting(monkeypatch: pytest.MonkeyPatch) -> None:
    """Let no wait sleep, since the stand-in moves by reads and keys alone."""
    monkeypatch.setattr(time, "sleep", lambda _seconds: None)


def test_a_launcher_open_without_the_keys_is_sent_none_until_it_holds_them(tmp_path: Path) -> None:
    """A launcher read open before it holds the keys is closed by keys sent after it does."""
    shell = StoodIn(tmp_path)
    again = shell.close_launcher()
    assert not shell.up, f"the launcher was left open, sent {shell.sent}"
    assert shell.sent == ["esc", ":q", "ret"], f"it was closed by {shell.sent}"
    assert again == 0, f"{again} keys were counted as dropped, with none dropped"


def test_a_launcher_still_opening_is_waited_for_and_closed(tmp_path: Path) -> None:
    """A launcher not yet drawn says it isn't open, and is closed all the same once it is."""
    shell = StoodIn(tmp_path, opening=READS_OPENING)
    shell.close_launcher()
    assert not shell.up, f"a launcher read while opening was left open, sent {shell.sent}"
    assert shell.sent == ["esc", ":q", "ret"], f"it was closed by {shell.sent}"


def test_a_key_the_quiet_dropped_is_sent_again_and_counted(tmp_path: Path) -> None:
    """A link's quiet drops the first Escape, so it's sent again, and the count says so."""
    shell = StoodIn(tmp_path, quiet=1)
    again = shell.close_launcher()
    assert not shell.up, f"the launcher was left open, sent {shell.sent}"
    assert shell.sent == ["esc", "esc", ":q", "ret"], f"it was closed by {shell.sent}"
    assert again == 1, f"{again} keys were counted as dropped, with one dropped"


def test_a_launcher_already_shut_is_sent_nothing(tmp_path: Path) -> None:
    """A shut launcher holds no keys and never will, so closing it neither waits nor presses."""
    shell = StoodIn(tmp_path)
    shell.up = False
    assert shell.close_launcher() == 0, "a shut launcher's close counted a dropped key"
    assert shell.sent == [], f"a shut launcher was sent {shell.sent}"
    assert shell.reads == READS_OF_ONE_SHUT, f"a shut launcher was read {shell.reads} times"
