"""When launcher_on_niri's close_launcher presses its keys, apart from any niri.

A launcher says it's opening, then open, a moment before niri gives it the keys, and a key
pressed in that moment goes elsewhere and is neither taken nor dropped, which only a loaded
builder shows. Here a stand-in launcher answers as the shell does and keeps each key it's
sent without the keys, on a clock the waits move, so the order is held without a niri to be
slow and a wait that can't end fails at once.
"""

from __future__ import annotations

import time
import warnings
from typing import TYPE_CHECKING

import pytest
from launcher_on_niri import (
    LINK_QUIET,
    LOST_AFTER,
    POLL,
    WAITING,
    LostKeyWarning,
    Shell,
    ShowingError,
)

if TYPE_CHECKING:
    from collections.abc import Iterator
    from pathlib import Path

    from launcher_on_niri import Json

# How many times the stand-in is read still opening, where a case has it so, then how many
# times open before it holds the keys, and how many without them again after an Escape, where
# a case has them lapse: past the two reads a close makes of what the Escape did, so the next
# key's own wait is what finds them back.
READS_OPENING = 2
READS_WITHOUT_KEYS = 3
READS_LAPSED = 4
# What closing reads of a launcher already shut, or of one holding the keys before its first
# key: its one look for the keys.
READS_BEFORE_A_KEY = 1
# How many keys a close presses before it gives up, each of them an Escape the stand-in in
# that case never takes.
KEYS_TRIED = 12
# What a read of the clock moves it by, so a wait that stopped sleeping still ends.
TICK = 1e-6
# How much later than LOST_AFTER an Escape may be pressed again: the poll it was found
# unmoved by, and the reads either side of it.
SLACK = 4 * POLL


class Clock:
    """A clock the cases own: a wait's sleep moves it on, and each read of it by a hair."""

    def __init__(self) -> None:
        """Start at nothing."""
        self.now = 0.0
        self.slept = 0.0

    def sleep(self, seconds: float) -> None:
        """Pass the time a wait asked to sleep, at once."""
        self.now += seconds
        self.slept += seconds

    def monotonic(self) -> float:
        """Say the time passed, which saying moves on, so no wait reads one instant for ever."""
        self.now += TICK
        return self.now


@pytest.fixture
def clock(monkeypatch: pytest.MonkeyPatch) -> Clock:
    """Give the waits a clock that their own sleeps move."""
    clock = Clock()
    monkeypatch.setattr(time, "sleep", clock.sleep)
    monkeypatch.setattr(time, "monotonic", clock.monotonic)
    return clock


class StoodIn(Shell):
    """A launcher that answers showing as the shell does, and takes keys as the launcher does.

    It opens on the find, as a link's does. Escape gives normal, and :q with Return closes it.
    A key sent while it holds no keys is lost, as on niri, and kept in `unheld` for the case
    to find: never raised, since a close catches an assertion as a wait running out. A case
    sets what it has besides: `opening`, the reads it's still opening for; `quiet`, the
    seconds from its opening it drops and counts keys for, as a link's quiet does; `lapse`,
    the reads it's without the keys again after an Escape; `keyless`, never given them;
    `given`, holding them from its first read; `deaf`, how many of each key it never takes
    though it reads as holding them, as one opened straight after a close can; `inert`,
    taking Escape and doing nothing by it, as the drawer's keys do; and `throws`, how many
    of its showings throw once a key is sent.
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
        self.given = False
        self.deaf: dict[str, int] = {}
        self.inert = False
        self.throws = 0
        self.lapsed_until = 0
        self.dropped = 0
        self.took = 0
        self.sent: list[str] = []
        self.sent_at: list[float] = []
        self.read_by: list[int] = []
        self.unheld: list[str] = []

    def drawn(self) -> bool:
        """Whether its first frame is drawn, so it says it's open and no longer opening."""
        return self.up and self.reads > self.opening

    def holds_keys(self) -> bool:
        """Whether niri has given it the keys, and hasn't them lapsed."""
        late = 0 if self.given else self.opening + READS_WITHOUT_KEYS
        return self.up and not self.keyless and self.reads > max(late, self.lapsed_until)

    def showing(self) -> Json:
        """Answer what the launcher's showing call does, of what close_launcher reads."""
        if self.throws > 0 and self.sent:
            self.throws -= 1
            message = "the stand-in's showing threw"
            raise ShowingError(message)
        self.reads += 1
        return {
            "open": self.drawn(),
            "opening": self.up and not self.drawn(),
            "keys": self.holds_keys(),
            "taken": self.took,
            "mode": self.mode,
            "held": [],
            "operator": "",
            "counted": "",
            "begun": "",
            "quietDropped": self.dropped,
        }

    def execute(self, command: str) -> tuple[int, str]:
        """Answer what's asked of niri, which a failure asks."""
        return 0, f"stood in for {command}"

    def taken(self, key: str) -> bool:
        """Count a key sent, and say if the launcher takes it and acts on it."""
        self.sent.append(key)
        self.sent_at.append(self.clock.now)
        self.read_by.append(self.reads)
        if not self.holds_keys():
            self.unheld.append(key)
            return False
        if self.deaf.get(key, 0) > 0:
            self.deaf[key] -= 1
            return False
        if self.clock.now < self.quiet:
            self.dropped += 1
            return False
        self.took += 1
        return not (self.inert and key == "esc")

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
def shell(tmp_path: Path, clock: Clock) -> Iterator[StoodIn]:
    """Give a launcher stood in, open on the find, on the cases' clock.

    A close that presses a lost Escape again warns, so here that fails a case that didn't
    ask for it, and no case passes by a key pressed twice unseen.
    """
    with warnings.catch_warnings():
        warnings.simplefilter("error", LostKeyWarning)
        yield StoodIn(tmp_path, clock)


def closed_by(shell: StoodIn, keys: list[str]) -> None:
    """Hold that the launcher was closed by these keys, each sent while it held the keys."""
    assert not shell.up, f"the launcher was left open, sent {shell.sent}"
    assert shell.sent == keys, f"it was closed by {shell.sent}, not {keys}"
    assert shell.unheld == [], f"{shell.unheld} were sent to a launcher not holding the keys"


def test_a_launcher_open_without_the_keys_is_sent_none_until_it_holds_them(shell: StoodIn) -> None:
    """A launcher read open before it holds the keys is closed by keys sent after it does."""
    again = shell.close_launcher()
    closed_by(shell, ["esc", ":q", "ret"])
    assert again == 0, f"{again} keys were counted as dropped, with none dropped"


def test_a_launcher_still_opening_is_waited_for_and_closed(shell: StoodIn) -> None:
    """A launcher not yet drawn says it isn't open, and is closed all the same once it is."""
    shell.opening = READS_OPENING
    shell.close_launcher()
    closed_by(shell, ["esc", ":q", "ret"])


def test_each_key_waits_for_keys_that_lapsed_after_the_last(shell: StoodIn) -> None:
    """Keys gone again after an Escape are waited for before :q, not only before the first."""
    shell.lapse = READS_LAPSED
    shell.close_launcher()
    closed_by(shell, ["esc", ":q", "ret"])


def test_a_launcher_holding_the_keys_is_pressed_on_its_first_read(
    shell: StoodIn, clock: Clock
) -> None:
    """One already holding the keys gets its Escape after one read, inside a link's quiet."""
    shell.given = True
    shell.quiet = LINK_QUIET
    again = shell.close_launcher()
    closed_by(shell, ["esc", "esc", ":q", "ret"])
    assert again == 1, f"{again} keys were counted as dropped, with one dropped"
    read = shell.read_by[0]
    assert read == READS_BEFORE_A_KEY, f"it was read {read} times before its first key"
    assert shell.sent_at[0] < POLL, f"its first key waited {shell.sent_at[0]} s, the keys held"
    assert clock.slept >= LINK_QUIET, f"the quiet was waited out for {clock.slept} s"


def test_a_key_the_quiet_dropped_is_sent_again_once_the_quiet_is_over(shell: StoodIn) -> None:
    """A link's quiet drops the first Escape, so it's sent again past it, and counted once."""
    shell.quiet = LINK_QUIET
    again = shell.close_launcher()
    closed_by(shell, ["esc", "esc", ":q", "ret"])
    assert again == 1, f"{again} keys were counted as dropped, with one dropped"


def test_an_escape_never_taken_is_pressed_again_and_said(shell: StoodIn) -> None:
    """An Escape lost though the keys read as held is pressed again, saying what niri held."""
    shell.deaf = {"esc": 1}
    with pytest.warns(LostKeyWarning, match="never took is pressed again\nniri's layers:"):
        again = shell.close_launcher()
    closed_by(shell, ["esc", "esc", ":q", "ret"])
    assert again == 0, f"{again} keys were counted as dropped by a quiet, with none dropped"
    waited = shell.sent_at[1] - shell.sent_at[0]
    soonest = LOST_AFTER.total_seconds()
    assert soonest <= waited < soonest + SLACK, f"it was pressed again after {waited} s"


def test_a_launcher_deaf_to_escape_fails_counting_them_and_saying_niris_side(
    shell: StoodIn, clock: Clock
) -> None:
    """One that never takes an Escape ends the close after twelve, with no :q sent blind."""
    shell.deaf = {"esc": KEYS_TRIED + 1}
    said = f"{KEYS_TRIED} it never took: .*\nniri's layers:\nstood in for niri msg layers"
    with pytest.warns(LostKeyWarning), pytest.raises(AssertionError, match=said):
        shell.close_launcher()
    assert shell.sent == ["esc"] * KEYS_TRIED, f"a launcher deaf to Escape was sent {shell.sent}"
    longest = KEYS_TRIED * (LOST_AFTER.total_seconds() + SLACK)
    assert clock.now < longest, f"the close took {clock.now} s to give up, past {longest}"


def test_an_escape_taken_that_moves_nothing_is_not_pressed_again(
    shell: StoodIn, clock: Clock
) -> None:
    """Where Escape does nothing, as in the drawer's keys, another would do no more."""
    shell.inert = True
    with pytest.raises(AssertionError, match="niri's focused window:"):
        shell.close_launcher()
    assert shell.sent == ["esc"], f"an Escape taken to no effect was followed by {shell.sent[1:]}"
    waited = WAITING.total_seconds()
    assert clock.now >= waited, f"it failed after {clock.now} s, short of the {waited} a key gets"


def test_a_lost_close_command_is_not_typed_again(shell: StoodIn) -> None:
    """A :q the launcher never took fails the close, since a second would type elsewhere."""
    shell.deaf = {":q": 1, "ret": 1}
    with pytest.raises(AssertionError, match="niri's layers:"):
        shell.close_launcher()
    assert shell.sent == ["esc", ":q", "ret"], f"a lost :q was followed by {shell.sent[3:]}"


def test_a_showing_that_throws_is_not_pressed_past(shell: StoodIn) -> None:
    """A read that threw is no key unheard, so the close ends on it with one Escape sent."""
    shell.given = True
    shell.throws = 1
    with pytest.raises(ShowingError, match="the stand-in's showing threw"):
        shell.close_launcher()
    assert shell.sent == ["esc"], f"a showing that threw was pressed past, sent {shell.sent}"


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
    assert shell.reads == READS_BEFORE_A_KEY, f"a shut launcher was read {shell.reads} times"
    assert clock.slept == 0, f"a shut launcher was waited on for {clock.slept} s"
