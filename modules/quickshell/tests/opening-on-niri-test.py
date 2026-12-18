"""An opening draws home from what the launcher kept, then fills it in where it stands, on niri.

modules/quickshell/checks/core.nix runs this through pytest inside tests/lib/nested-niri.sh, with
the shell launcher_on_niri.py starts once a run. Through a storm of windows changing, every core
busy, an opening waited 25 to 48 ms on the shell waking for it before it could draw (2026-11-10),
so a closed launcher keeps home, and an opening draws that at once and wakes the rest after its
first frame. Kept, home is drawn as it stood, and the fill replaces in place only what changed:
a mark shown for a frame or two and then put back is a flash (VKCF3Z, 2026-11-10). Filled in,
the rows land where the kept ones stood and the cursor stays on its row, so nothing jumps or
flashes in (Y2YBTS, 2026-11-10). Home is kept a few seconds after the shell starts too, so its
first opening is drawn the same way. Every test starts with the launcher closed, and leaves it
so.

Long because every case here opens from what one shell kept, started once a run, through the
fixture that keeps home after each case and the helpers that read its openings, so a second
file would start a second shell and share them by import.
"""

from __future__ import annotations

import contextlib
import hashlib
import json
import os
import re
import shlex
import shutil
import signal
import socket
import subprocess
import threading
import time
from collections import Counter
from datetime import timedelta
from pathlib import Path
from typing import TYPE_CHECKING, cast

import launcher_on_niri
import pytest

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator

    from launcher_on_niri import Json, Shell

# What a row being read says at its right (launcher/PlaceRow.js's unfilled).
READING = "\u2026"

# What the shell says as it makes a closing's spots while shut, or makes them again a minute
# after (Launcher.qml's spotsMadeClosed and spotsFreshened).
SPOTS_MADE_SHUT = ("spots made while closed ", "spots freshened while closed ")
# Those, and what it says as an opening that came before a closing's making begins making the
# spots after its frames and ends (Launcher.qml's spotsBegin and spotsNext): any of them in a
# try lands rows not its own, the first said before any row is made.
SPOTS_MADE = (*SPOTS_MADE_SHUT, "spots begun after frames", "spots made after frames ")

# How many closings and reopenings a case tries before a closing's spots landing in each of them
# fails it.
REOPENINGS_TRIED = 3

# What the shell says as it hears the clock turn a minute (launcher/Now.qml's minuteTurned):
# heard while Now's rows are wanted, the time and the date are placed anew, which makes rows.
MINUTE_TURNED = "the clock turned a minute"

# How often the shell's log is read for its closing, between a closing and its reopening.
CLOSING_READ = 0.005

# What the shell says once when it can't write the open mark (Launcher.qml's markFailed).
MARK_UNWRITTEN = "launcher: couldn't write the open mark"

# The title a window takes while the launcher is shut, so its row is another.
RETITLED = "Gannet, retitled"

# How often niri is held as an opening's sources wake.
WAKES_HELD = 3
# How far a wait worked out again from a record's times may stand from the one it says, as each
# time is rounded apart from the others it's worked from.
WAKE_ROUNDED_MS = 2
# What the shell says as it takes the windows daemon's whole answer in place of niri's own
# stream, which stood in while the daemon didn't answer (Niri.qml's retake).
DAEMON_ANSWERS_AGAIN = b"niri: the windows daemon answers again"
# What the shell says once a kept opening is filled in, before its sources wake.
FILLED_SAID = b"launcher: filled the opening in "
# What the launcher says as sources still waiting to wake follow its open for something that
# wants their rows at once, and what it warns where one's rows were wanted before it followed.
FOLLOWED_EARLY = re.compile(rb"followed its open before their turn to wake, for a key: ")
# The same line where the source of the row stepped into, Keyboard's, was one of those it names.
STEPPED_WAITING = re.compile(FOLLOWED_EARLY.pattern + rb"[^\n]*\bkeyboard\b")
# The line where it was no key but rows wanted from outside, as a terminal's catalogue wants.
FOLLOWED_UNKEYED = re.compile(rb"followed its open before their turn to wake, for rows wanted")
# The line where it was a place entered, as a chord or an ask from outside enters one.
FOLLOWED_ENTERING = re.compile(rb"followed its open before their turn to wake, for a place")
# The line where it was a click on the card.
FOLLOWED_CLICKED = re.compile(rb"followed its open before their turn to wake, for a click")
# How far down the card a click lands on home's first row, Now's here, as a part of the card's
# height, and the place that row steps into.
FIRST_ROW = 8
CLICKED = "Now"
# The line where it was a walk a source began by itself, and where the stand-in's walk ends.
FOLLOWED_WALKED = re.compile(rb"followed its open before their turn to wake, for a walk")
WALKED = "Machine"
# Each such line's names, whatever it was for, and the source asked where every place's name
# leads, Now's, which so follows before any place is entered.
FOLLOWED_NAMED = re.compile(
    rb"sources followed its open before their turn to wake, for [^:\n]*: ([^\n]*)"
)
LEADS = "on"
# The stand-in source that holds a row of its own becoming when asked (stand-ins/holds-a-row.qml).
HOLDS = "holdsARow"
# The line where it was that source's row held becoming while it still waited to wake.
FOLLOWED_HOLDING = re.compile(
    rb"followed its open before their turn to wake, for a row becoming: holdsARow\n"
)
# The place stepped into for it, home's tenth row here, whose source is the twenty-sixth woken.
STEPPED = "Keyboard"
WANTED_UNFOLLOWED = b"rows were wanted before it followed the launcher's open"
# How an opening's line says its first frame's drawing, apart by its render thread's times
# (Thread.drawingApart), each part rounded apart, so the three may miss the whole by two: Joel's
# opening at 10:28 spent 121 ms drawing, which nothing told apart (2026-11-26).
DRAWING_SPLIT = re.compile(
    r"(?P<drawing>\d+) drawing it \((?P<syncing>\d+) syncing, (?P<rendering>\d+) rendering,"
    r" (?P<heard>\d+) before the shell heard it swapped\)"
)
DRAWING_ROUNDED_MS = 2

# How long a window opening is given to reach the closed shell, which hears niri's events
# within a few milliseconds of each.
SETTLING_S = 2

# How far the shell's minute may stand from this clock's, in seconds: its clock's timer can
# fire a little off the minute, and a loaded shell handles it late, so a minute this clock saw
# turn just before or after an act may be the one the shell turned during it. A For You case
# guarded by this clock alone failed so, on a minute turned around its act (FEH1HE,
# 2026-11-11, at 8c5ff8bf).
CLOCK_SLACK = 5

# How far into a minute an act timed against the clock may begin, in seconds, so the rest of
# the minute, less CLOCK_SLACK, holds the act: begun anywhere, both of a For You case's tries
# crossed a minute on a busy builder and it judged the second's (2026-11-12, at c015284d3).
MINUTE_BEGUN = 20

# How long a closing's spots are given to be freshened: a minute after they're made
# (Launcher.qml's spotsFreshened), and room for a loaded builder.
FRESHENING = timedelta(seconds=75)

# What fills a kept opening in with nothing shared and nothing clicked (Launcher.qml's filled):
# its frame drawn where niri can't say it was presented, niri saying it was or not saying in
# time, or a key before any of them. A click or a share begun fills it too, but neither comes
# where this is read.
FILLERS = frozenset({"frame", "presented", "unpresented", "key"})

# How many shares a case tries before a builder too busy to have the shell hear each before its
# opening's wait for niri gives up (Launcher.qml's fillUnpresented) fails it: heard later, the
# opening rightly fills as the wait gives up.
SHARES_TRIED = 3

# How many windows a case opens, so Windows has rows whose keys are weighed as it opens.
WINDOWS_WEIGHED = 3

# How many kept openings a case times its fill against niri's presenting in.
PRESENTED_OPENINGS = 5

# How long the closed launcher's frame count must hold to count as having drawn what it kept:
# keeping home says so before the pixel left on the screen draws it, which a loaded builder
# shows a frame late, and well inside the half second before a closing makes its spots.
KEPT_DRAWN = timedelta(milliseconds=200)

# How many rows down a case moves the cursor before a letter, so the letter has a row to take
# it from.
ROWS_DOWN = 3

# What the shell says once it has kept home and every chord's place as it started
# (Launcher.qml's warmNext), and how long after a restart a case waits for it: the pass is due
# a second and a half after the shell's start and takes about two more in a loaded builder.
WARMED_SAID = "places kept as the shell started"
WARMED = timedelta(seconds=20)

# What the shell says once it has drawn the card, unseen, as the pass ends (Launcher.qml's
# primeEnd), and how it says the drawing ended when two frames were swapped. The fixture's
# shell has kept home by then, and the drawing takes two frames, or three seconds at most.
PRIMED_SAID = "launcher: drawing the card ahead ended"
PRIMED_BY_FRAMES = "in 2 frames"
# Said of a card drawn whole, as it is while nothing shares the screen.
PRIMED_WHOLE = ", whole"
PRIMED = timedelta(seconds=10)

# What the shell says once it has drawn each chord's place, unseen, after home (Launcher.qml's
# placesAheadEnd): how many of those kept with rows it drew and, cut short, at which and by
# what, or that it drew none and why. Said once a start, after the pass has ended.
PLACES_DRAWN_SAID = "launcher: places drawn ahead after home, "
PLACES_DRAWN = re.compile(r"(\d+) of (\d+)(.*)")
PLACES_DRAWN_LATE = "as its frames were slow or didn't come"
# What a shell held back as it loaded says once it's released and shows its windows.
RELEASED_SAID = ": Released"
PLACES_DRAWN_OPENED = re.compile(r"\d+ of \d+, cut short at \w+ by an opening")

# What the shell says once it has collected after a closing (Launcher.qml's collectClosed), and
# how long past the drawing's end a case watches for one: the card's fall to clear swaps a frame,
# which a closing's collection follows by a turn, well inside it.
COLLECTED_SAID = "launcher: collected after closing"
COLLECTED_AFTER = timedelta(seconds=1)

# How the shell reports a try at laying the rows of the places a source leads to in the shut
# card: after this, each it laid by its name and the rows the list then held, or "nothing"
# (Launcher.qml's layLedAhead). A try that found the card busy says it was put off instead.
LAID_AHEAD = "laid ahead "

# How many searches a chord into a plain place runs with home kept and nothing typed: its fill
# opens the place, and the slice after its frame searches it once (Launcher.qml's fillFound), and
# what its sources say after is shown again in place (reshow), which the launcher doesn't count.
PLACE_SEARCHES = 1

# How long after his first chord into a restart Joel, seeing nothing open, presses it again.
PRESSED_AGAIN = timedelta(milliseconds=300)

# How long chords said into a restart are given to open the launcher once the new shell starts,
# and how long it's then watched staying open.
RESTARTED = timedelta(seconds=30)
STAYS = timedelta(seconds=1)

# How long a handover is given: the new shell's load and its keeping home, 10 s each at most
# (modules/quickshell/shell-hands-over.sh), and the old shell's end, with room for a busy builder.
HANDED_OVER = timedelta(seconds=40)

# How long a chord said through a handover may take to be presented here, software-rendered.
# One said as the new shell began loading took 454 to 1,262 ms over 15 runs, though the old
# shell drew its frame in 4 to 11 ms, and the rest 14 to 416, against 508 to 2,098 ms through
# a restart, one never opened, and 5,517 on the machine (2026-11-13).
PRESENTED_THROUGH_MS = 2000

# How long a chord's opening is waited for, and how far apart chords are said.
CHORD_OPENS = timedelta(seconds=5)
CHORDS_APART = timedelta(milliseconds=300)

# The fewest chords a handover is said through, which it lasts several seconds for.
CHORDS_THROUGH = 3

# What the shell says as niri presents an opening (Launcher.qml's presentedSaid).
# And what the shells say of loading, hearing a chord and drawing and presenting its opening.
CHORD_SAID = re.compile(
    r"Configuration Loaded|Held until released|Released|heard a chord|opening took|"
    r"opening presented|opening usable"
)
PRESENTED_SAID = re.compile(r"launcher: opening presented (\d+) ms from the chord")


@pytest.fixture(scope="module")
def shell() -> Iterator[Shell]:
    """Give the shell once it has kept home by itself, started once a run and never opened.

    It waits for niri to have said its casts too (Shell.unshared), as each case does after
    restarting the shell before it times a kept chord.
    """
    started = launcher_on_niri.started()
    started.unshared()
    started.launcher_until(lambda shown: shown.get("kept"))
    yield started
    started.stop()


@pytest.fixture(autouse=True)
def home_kept_after(shell: Shell) -> Iterator[None]:
    """Close the launcher after each test, and wait until it has kept home for the next.

    Home is put back a turn after the card has faded out, so the next test's opening would
    otherwise race it, and one failing with the launcher open fails alone. Home is waited for
    even when the close fails, whose failure is said after, so the next test never races it.
    """
    yield
    try:
        shell.launcher_left_closed()
    finally:
        shell.unshared()
        shell.launcher_until(lambda shown: shown.get("kept"))


def openings(shell: Shell) -> list[Json]:
    """Give the last openings the launcher timed, each from its ask to its first frame."""
    return cast("list[Json]", json.loads(shell.as_account(shell.ipc("openings"))))


def forget_the_copies() -> None:
    """Ask the clipboard's history to forget every copy, as Forget the Clipboard does."""
    with socket.socket(socket.AF_UNIX) as history:
        history.settimeout(10)
        history.connect(str(Path(os.environ["XDG_RUNTIME_DIR"]) / "clipboard-history.sock"))
        history.sendall(json.dumps({"id": 1, "ask": "clear"}).encode() + b"\n")
        answer = history.makefile().readline()
    assert json.loads(answer or "{}").get("cleared") is True, f"the copies stayed: {answer}"


def told(line: str) -> None:
    """Say a line down the launcher's socket from this process, as its chord's launcher-say does.

    No process is started for it, so two said in a row are as far apart as the shell makes them.
    """
    with socket.socket(socket.AF_UNIX) as said:
        said.connect(str(Path(os.environ["XDG_RUNTIME_DIR"]) / "launcher.sock"))
        said.sendall(f"{line}\n".encode())


class CastsStandIn:
    """Stand in for the windows daemon, answering every ask with nothing, its casts said or not.

    It says hello as answering, so the shell takes it for the daemon rather than hearing niri
    itself (Niri.qml's standIn). Said, its casts source answers and its places watch's whole
    answer holds no cast, so nothing sees the screen; unsaid, its sources say nothing of the
    casts, so they stay unsaid (NiriRecords.castsHeard) and the screen may be shared. Its word
    can change while it stands in, told down the places watch as the daemon tells a source's.
    """

    def __init__(self, path: Path, *, said: bool) -> None:
        """Listen on `path`, where the windows daemon listened, with its casts `said` or not."""
        self.path = path
        self.sources: Json = casts_said(said=said)
        # Held round who's come, so a client that comes as it closes is let go too; and apart,
        # round each line told, so one told as it answers never lands inside another. A send
        # the shell isn't reading never holds up close, which takes only the first.
        self.lock = threading.Lock()
        self.sending = threading.Lock()
        self.closed = False
        self.came: list[socket.socket] = []
        self.watching: list[socket.socket] = []
        # Set once the places watch, which says the casts, is answered: before that the shell
        # may still be hearing niri itself, which says them at once.
        self.casts_watched = threading.Event()
        # Set once the windows watch is answered, on the connection whose hello has the shell
        # leave niri's own stream (Niri.qml's standIn). Each of the shell's watches connects
        # by itself, so the places watch can be the stand-in's while niri's stream is still
        # about to stand in for the windows': the screen read shared as the daemon dropped,
        # then unshared once that stream said its casts, and a chord said between drew its
        # place as kept (twice red on 16 December 2026, at 5fa31179e0d2 and 73e47701f70b).
        self.windows_watched = threading.Event()
        self.listening = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.listening.bind(str(path))
        self.listening.listen()
        threading.Thread(target=self.accept, daemon=True).start()

    def accept(self) -> None:
        """Answer each client that connects, until it's closed."""
        while True:
            try:
                client, _ = self.listening.accept()
            except OSError:
                return
            with self.lock:
                if self.closed:
                    client.close()
                    return
                self.came.append(client)
            threading.Thread(target=self.serve, args=(client,), daemon=True).start()

    def serve(self, client: socket.socket) -> None:
        """Answer one client a line for each ask: hello as answering, any other with nothing.

        A line it can't read, or one that isn't an ask, is passed over, so the ask after it is
        still answered.
        """
        with contextlib.suppress(OSError), client.makefile("r") as lines:
            for line in lines:
                try:
                    asked = json.loads(line)
                except ValueError:
                    continue
                if not isinstance(asked, dict):
                    continue
                kind = asked.get("kind")
                casts = asked.get("ask") == "watch" and isinstance(kind, list) and "cast" in kind
                windows = asked.get("ask") == "watch" and kind == "window"
                with self.sending:
                    said: Json = {"id": asked.get("id"), "records": []}
                    if asked.get("ask") == "hello":
                        said = {"id": "hello", "version": 1, "state": "answering"}
                        said["sources"] = self.sources
                    client.sendall((json.dumps(said) + "\n").encode())
                    if casts and client not in self.watching:
                        self.watching.append(client)
                if casts:
                    self.casts_watched.set()
                if windows:
                    self.windows_watched.set()
        with self.sending:
            if client in self.watching:
                self.watching.remove(client)

    def say(self, *, said: bool) -> None:
        """Tell the places watch its casts are `said` or not, as the daemon tells a source's."""
        with self.sending:
            self.sources = casts_said(said=said)
            told = json.dumps({"id": "all", "sources": self.sources}) + "\n"
            # A watcher the shell has left, whose thread is yet to see it go, is dropped here,
            # so the case fails naming what's missing rather than on a broken pipe.
            for client in list(self.watching):
                try:
                    client.sendall(told.encode())
                except OSError:
                    self.watching.remove(client)
            assert self.watching, "nothing watches the stand-in's casts"

    def close(self) -> None:
        """Stop listening and let each client go, so the daemon started again is heard.

        Shut first, since each client's thread blocks reading it, and a bare close leaves the
        shell's end open until that read ends, as StandIn's close says.
        """
        with self.lock:
            self.closed = True
            with contextlib.suppress(OSError):
                self.listening.shutdown(socket.SHUT_RDWR)
            self.listening.close()
            for client in self.came:
                with contextlib.suppress(OSError):
                    client.shutdown(socket.SHUT_RDWR)
                client.close()
        self.path.unlink(missing_ok=True)


def casts_said(*, said: bool) -> Json:
    """Give the windows daemon's sources as it says them, its casts' stream answering or not."""
    return {"casts": "answering" if said else "not answering"}


@contextlib.contextmanager
def casts_stood_in(shell: Shell, *, said: bool) -> Iterator[CastsStandIn]:
    """Stand in for the windows daemon, its casts `said` or not, until the shell reads it so.

    The shell is first waited to say it hears the stand-in in the daemon's place
    (daemon_heard_again), since until then what it reads of the screen may be niri's own word.

    The real daemon is started again however it ends, once it was stopped, so a case after this
    one never runs without it.
    """
    stood: CastsStandIn | None = None
    shell.daemon_stopped("windows")
    # How far the shell's log has reached with no daemon listening: the shell says it hears
    # one again only as it takes a windows watch's whole answer (Niri.qml's retake), so past
    # this mark that line is said of the stand-in, and one said of the daemon just stopped
    # lies before it. Taken here, not as a windows watch comes: other parts of the shell
    # watch windows on connections of their own, and a mark taken at one of theirs can lie
    # past the line.
    marked = shell.mark()
    try:
        stood = CastsStandIn(windows_socket(), said=said)
        waited = stood.casts_watched.wait(launcher_on_niri.WAITING.total_seconds())
        assert waited, f"the shell never watched the stand-in's casts:\n{shell.tail()}"
        waited = stood.windows_watched.wait(launcher_on_niri.WAITING.total_seconds())
        assert waited, f"the shell never watched the stand-in's windows:\n{shell.tail()}"
        daemon_heard_again(shell, marked)
        read_shared(shell, shared=not said)
        yield stood
    finally:
        # The real daemon comes back even when closing the stand-in throws, or every case after
        # this would run without one.
        try:
            if stood is not None:
                stood.close()
        finally:
            shell.windows_daemon()


def windows_socket() -> Path:
    """Give the path the windows daemon listens on."""
    return Path(os.environ["XDG_RUNTIME_DIR"]) / "daemons" / "windows.sock"


def daemon_heard_again(shell: Shell, since: int) -> None:
    """Wait until the shell says, past the mark, that it hears the windows daemon again.

    The stand-in knows what it sent and never what the shell has heard. Its hello and its
    watch's answer are written before the shell reads either, and until the shell reads them
    niri's own stream still stands in for the daemon and says its casts whenever niri gets to
    them: the screen then read shared while the stream had yet to say them, unshared once it
    had, and shared again as the stand-in was heard, so a chord said after the first reading
    could meet the second and draw its place as kept (red once more on 16 December 2026,
    with the windows watch waited for since a0ff84c99a). The shell's own line is said as it
    leaves the stream, and from there only the stand-in's word of its casts is read.
    """
    deadline = time.monotonic() + launcher_on_niri.WAITING.total_seconds()
    while True:
        with shell.log.open("rb") as log:
            log.seek(since)
            if DAEMON_ANSWERS_AGAIN in log.read():
                return
        assert time.monotonic() < deadline, (
            f"the shell never said it hears the stand-in in the daemon's place:\n{shell.tail()}"
        )
        time.sleep(launcher_on_niri.POLL)


def read_shared(shell: Shell, *, shared: bool) -> None:
    """Wait until the launcher says the screen may be `shared`, or not."""
    deadline = time.monotonic() + launcher_on_niri.WAITING.total_seconds()
    while shell.showing().get("shared") is not shared:
        assert time.monotonic() < deadline, (
            f"the screen never read shared {shared}:\n{shell.tail()}"
        )
        time.sleep(launcher_on_niri.POLL)


def drawn_until(shell: Shell, test: Callable[[str], bool], what: str) -> str:
    """Wait until the JSON of the texts drawn on the card and its drawer passes `test`, and give it.

    Each text is cut to its first 60 characters and escaped as JSON, so `test` looks for words
    short and plain enough to read the same there.
    """
    deadline = time.monotonic() + launcher_on_niri.WAITING.total_seconds()
    drawn = shell.as_account(shell.ipc("drawnTexts"))
    while not test(drawn):
        assert time.monotonic() < deadline, f"the card never {what}: {drawn}"
        time.sleep(launcher_on_niri.POLL)
        drawn = shell.as_account(shell.ipc("drawnTexts"))
    return drawn


def heard_closing(shell: Shell, since: int) -> None:
    """Wait, reading the shell's log alone, until it says it's closing, failing on a hang."""
    deadline = time.monotonic() + launcher_on_niri.WAITING.total_seconds()
    while time.monotonic() < deadline:
        said, _ = shell.said_since(since)
        if "closing" in said:
            return
        time.sleep(CLOSING_READ)
    pytest.fail("the shell never said it was closing")


def minute_begun() -> None:
    """Wait, if the clock is past MINUTE_BEGUN or within CLOCK_SLACK of its minute, for the next."""
    into = time.time() % 60
    if into < CLOCK_SLACK or into > MINUTE_BEGUN:
        time.sleep((CLOCK_SLACK - into) % 60)


def latest(timed: list[Json]) -> int:
    """Give the number of the last opening timed, as only the last 20 are kept."""
    return cast("int", timed[-1].get("nth", len(timed))) if timed else 0


def opened_from_kept(shell: Shell) -> Json:
    """Open the launcher as its chord does, and give that opening as it was timed and filled.

    It waits for niri to have said its casts first, as a restart just before it leaves unsaid.
    """
    shell.unshared()
    shell.launcher_until(lambda shown: shown.get("kept"))
    timed = latest(openings(shell))
    shell.as_account(shell.ipc("toggle"))
    return filled_after(shell, timed)


def filled_after(shell: Shell, timed: int) -> Json:
    """Give the opening after the one numbered, once it's ready and filled in, kept."""
    shell.launcher_ready()
    each: list[Json] = []

    def filled(_: Json) -> bool:
        each[:] = openings(shell)
        return latest(each) > timed and "filled" in each[-1]

    shell.launcher_until(filled)
    opening = each[-1]
    assert opening.get("kept"), f"the opening wasn't drawn from what was kept: {opening}"
    return opening


def presented_after(shell: Shell, nth: int) -> Json:
    """Give the opening numbered once niri has said it presented it, or that it closed first."""
    each: list[Json] = []

    def presented(_: Json) -> bool:
        each[:] = [one for one in openings(shell) if one.get("nth") == nth]
        return bool(each) and "presented" in each[0]

    shell.launcher_until(presented)
    return each[0]


def frames_once_kept(shell: Shell) -> int:
    """Wait until home is kept and drawn, and give how many frames the launcher drew by then."""
    shell.launcher_until(lambda shown: shown.get("kept"))
    drawn = shell.frames()
    quiet = time.monotonic()
    giving_up = quiet + 5
    while time.monotonic() - quiet < KEPT_DRAWN.total_seconds():
        assert time.monotonic() < giving_up, "closed, the launcher kept drawing"
        # Polled, since a frame says nothing as it swaps but the count it adds to.
        time.sleep(0.05)
        if (now := shell.frames()) != drawn:
            drawn, quiet = now, time.monotonic()
    return drawn


def settled(shell: Shell) -> Json:
    """Wait until the launcher's rows have held still, and give the rows it shows then."""
    assert shell.held_still(), "the launcher never held still after it opened"
    return cast("Json", shell.showing()["seen"])


def test_the_card_is_drawn_before_its_first_opening(shell: Shell) -> None:
    """The card is drawn once, unseen, as home is kept, so its first opening isn't Qt's first.

    Clear, Qt Quick skips the card's whole tree, so the first opening since the shell started
    made its shaders, glyphs and batches: Joel's drew in 19 and 24 ms where later ones drew in 1
    to 4 (2026-11-16 and 17), and the lab on OpenGL in 100 and 72 (2026-11-17). It's drawn on
    two frames swapped, the second asked for, rather than by waiting out its cutoff, and whole
    while nothing shares the screen. Its fall to clear isn't a closing, so it collects nothing.
    First here, since any opening ends the drawing.
    """
    assert openings(shell) == [], "the launcher was opened before the test opened it"
    deadline = time.monotonic() + PRIMED.total_seconds()
    while not (
        said := [
            line
            for line in shell.log.read_bytes().decode(errors="replace").splitlines()
            if PRIMED_SAID in line
        ]
    ):
        assert time.monotonic() < deadline, (
            f"the card wasn't drawn before its first opening:\n{shell.tail()}"
        )
        time.sleep(launcher_on_niri.POLL)
    assert PRIMED_BY_FRAMES in said[0], f"the card's drawing didn't end on its frames: {said}"
    # Drawn all but clear, it was blended as no opening draws it; so it's drawn whole once niri
    # has said nothing's cast, which it has by the time the shell has kept home.
    assert PRIMED_WHOLE in said[0], f"the card wasn't drawn whole with nothing cast: {said}"
    time.sleep(COLLECTED_AFTER.total_seconds())
    log = shell.log.read_bytes().decode(errors="replace")
    collected = [
        line for line in log[log.index(PRIMED_SAID) :].splitlines() if COLLECTED_SAID in line
    ]
    assert not collected, (
        f"the card's fall to clear collected as a closing: {collected}\n{shell.tail()}"
    )


def places_drawn(shell: Shell, since: int, after: str = "") -> list[str]:
    """Wait until the shell has said which places it drew ahead, and give what each line says.

    Read since the mark and, where another shell wrote to the log since it too, after the last
    line holding `after`.
    """
    deadline = time.monotonic() + PRIMED.total_seconds()
    while True:
        log = shell.log.read_bytes()[since:].decode(errors="replace")
        begun = log.rfind(after) if after else 0
        said = [
            line.split(PLACES_DRAWN_SAID)[1]
            for line in log[max(begun, 0) :].splitlines()
            if begun >= 0 and PLACES_DRAWN_SAID in line
        ]
        if said:
            return said
        assert time.monotonic() < deadline, (
            f"the shell never said which places it drew ahead:\n{shell.tail()}"
        )
        time.sleep(launcher_on_niri.POLL)


def test_each_place_kept_as_the_shell_starts_is_drawn_after_home(shell: Shell) -> None:
    """Each chord's place is drawn once, unseen, after home, so a first chord isn't its first.

    Only home was drawn ahead, so a shell's first chord into a place was Qt Quick's first
    drawing of its rows: FM's and FN's took 35 and 32 ms to their frames, 13 and 7 of it
    rendering, where later ones took 12 to 14 (Joel's journal, 2026-12-15). Each place kept
    with rows is drawn after home's own frames have come, and home is held again after the
    last. One wait bounds them all, so a loaded builder's frames may leave the last ones
    undrawn, which the line then says. Before any opening here, since one ends the drawing.
    """
    assert openings(shell) == [], "the launcher was opened before the test read its drawing"
    drawn = PLACES_DRAWN.fullmatch(places_drawn(shell, 0)[0])
    assert drawn, f"the shell drew no place ahead after home:\n{shell.tail()}"
    whole = drawn[1] == drawn[2] and drawn[3] == ""
    late = 1 <= int(drawn[1]) <= int(drawn[2]) and drawn[3].endswith(PLACES_DRAWN_LATE)
    assert whole or late, f"a place kept with rows was left undrawn: {drawn[0]}"
    log = shell.log.read_bytes().decode(errors="replace")
    assert log.index(PRIMED_SAID) < log.index(PLACES_DRAWN_SAID), (
        f"the places were drawn ahead before home was:\n{shell.tail()}"
    )
    shell.launcher_until(lambda shown: shown.get("kept"))
    held = shell.showing()["held"]
    assert held == [], f"the shut card was left on a place, not home, after the drawing: {held}"
    said = places_drawn(shell, 0)
    assert len(said) == 1, f"the places' drawing was said more than once a start: {said}"


def test_the_first_opening_after_a_start_is_drawn_from_home_kept_as_it_started(
    shell: Shell,
) -> None:
    """The shell keeps home a few seconds after it starts, so its first opening draws from it.

    Made on the chord instead, the first opening after each switch made every row home reads
    before its frame: 489 on Joel's at 14:05, which took 3,521 ms (2026-11-10). Filled in, a
    source nothing changed since the start makes none of its rows again. Nor does it weigh
    the foot's verbs, which the shell weighed as it kept home: weighed at the first opening,
    every thing's verbs were walked in the frames his first keys were due in, and that
    opening was usable in 77 to 86 ms after three of seven switches (8 and 9 December).
    """
    assert openings(shell) == [], "the launcher was opened before the test opened it"
    opening = opened_from_kept(shell)
    assert opening.get("first"), f"the opening wasn't the first since the shell started: {opening}"
    assert opening.get("verbs") == 0, (
        f"the first opening weighed {opening.get('verbs')} things' verbs for the foot, which"
        f" the shell weighs as it warms: {opening}"
    )
    assert opening.get("madeBy", {}).get("applications", 0) == 0, (
        f"filling in remade applications' rows, which nothing changed since the start: {opening}"
    )


def test_home_kept_is_drawn_as_it_stood(shell: Shell) -> None:
    """Kept home is drawn as it was left, each row saying what it said, with nothing made first."""
    shell.as_account(shell.ipc("toggle"))
    shell.launcher_ready()
    left = settled(shell)
    shell.close_launcher()
    opening = opened_from_kept(shell)
    shown = opening["shown"]
    assert shown["keys"] == left["keys"], f"kept, the rows moved: {left} to {shown}"
    assert shown["sides"] == left["sides"], f"kept, a row's side changed: {left} to {shown}"
    assert opening["rows"] == 0, f"the kept opening made rows before its frame: {opening}"


def test_home_kept_fits_a_screen_that_shrank_while_it_was_shut(shell: Shell) -> None:
    """Kept at one scale and opened at a larger, the card fits inside the screen it opens on.

    The kept card was drawn at the height it was kept at, so kept at 1 and opened at 1.5, its
    foot ran 30 px off the bottom (vm-desktop-says-what-happens, 2026-11-10). How many rows fit
    reads the card's height but for its rows, and read from the card's height as it followed
    them, Qt warned of a loop for rows (the net, 2026-11-10, at bf0d237ec).
    """
    before = shell.showing()["card"]
    since = shell.mark()
    shell.as_account("niri msg output winit scale 2")
    try:
        shell.launcher_until(lambda shown: shown["card"]["screen"] < before["screen"])
        shell.launcher_until(lambda shown: shown.get("kept"))
        opened_from_kept(shell)
        card = shell.showing()["card"]
        assert card["foot"] < card["screen"], f"kept at 1, opened at 2, it's off the bottom: {card}"
        assert card["chrome"] == card["drawn"], f"its rows were fitted to a card it isn't: {card}"
        # The mark counts bytes, so the log is cut as bytes before it's read as text.
        warned = shell.log.read_bytes()[since:].decode(errors="replace").splitlines()
        looped = [line for line in warned if "Binding loop" in line]
        assert not looped, f"refitting, it looped: {looped}"
    finally:
        shell.as_account("niri msg output winit scale 1")


def test_an_open_card_fits_a_screen_that_shrinks_under_it(shell: Shell) -> None:
    """Open at one scale and shrunk under it to a larger, the card refits inside the screen.

    The card keeps the height it opened at, so its rows never jump as Joel reads them, and a
    screen that shrank under it (a new scale) left it taller than the screen:
    Networks' card stood 493.5 tall, its top 53 above a screen 388 high (the net, 2026-11-19
    and 20, at d1061758 and ed3c8438). It refits only as the room drops below it, so a screen
    that grows under it leaves it as it stands until it closes.
    """
    shell.as_account(shell.ipc("toggle"))
    shell.launcher_ready()
    settled(shell)
    # The selection on the card's last whole row, which the shorter card leaves below its
    # foot unless it's shown again.
    opened = shell.showing()
    last = opened["inView"]["bottom"]
    for _ in range(last - opened["current"]):
        shell.send_key("down")
    shell.launcher_until(lambda shown: shown["current"] == last)
    before = shell.showing()["card"]
    since = shell.mark()
    shell.as_account("niri msg output winit scale 2")
    try:
        shell.launcher_until(lambda shown: shown["card"]["screen"] < before["screen"])
        try:
            shell.launcher_until(
                lambda shown: (
                    shown["card"]["top"] >= 0
                    and shown["card"]["foot"] <= shown["card"]["screen"]
                    and shown["restsOnARow"]
                    and shown["cut"] == []
                )
            )
        except (AssertionError, launcher_on_niri.ShowingError) as missed:
            card = shell.showing()["card"]
            failed = f"open at 1 and shrunk to 2, the card ran off the screen: {card}"
            raise type(missed)(failed) from missed
        # Read once it holds still, so a fit the card only passed through isn't what's held.
        assert shell.held_still(), "the card never held still once it refitted"
        shown = shell.showing()
        fitted = shown["card"]
        assert fitted["top"] >= 0, shown
        assert fitted["foot"] <= fitted["screen"], shown
        assert shown["restsOnARow"], shown
        assert shown["cut"] == [], shown
        seen = shown["inView"]
        assert seen["bottom"] - seen["top"] < last - opened["inView"]["top"], (
            f"the card shrank to no fewer rows, so nothing shows the selection again: {shown}"
        )
        assert shown["current"] == last, shown
        assert seen["top"] <= last <= seen["bottom"], f"the selection fell out of view: {seen}"
        warned = shell.log.read_bytes()[since:].decode(errors="replace").splitlines()
        looped = [line for line in warned if "Binding loop" in line]
        assert not looped, f"refitting, it looped: {looped}"
        shell.as_account("niri msg output winit scale 1")
        shell.launcher_until(lambda shown: shown["card"]["screen"] > fitted["screen"])
        assert shell.held_still(), "the card never held still once the screen grew"
        grown = shell.showing()["card"]
        assert grown["foot"] - grown["top"] == fitted["foot"] - fitted["top"], (
            f"the screen grew under it and the card grew with it: {fitted} to {grown}"
        )
    finally:
        shell.as_account("niri msg output winit scale 1")


def test_a_chord_into_a_place_finds_no_home_first(shell: Shell) -> None:
    """Opened into a place by its chord, the launcher searches the place alone, not home first.

    Home was found as every opening began and then put away for the place: Super+V's openings
    made home's 51 and 60 rows first (Joel's journal, 2026-11-10, 20:40). This account's home
    rows are kept unchanged, so the searches counted, which no refresh adds to, show it instead.
    """
    timed = latest(openings(shell))
    before = int(shell.as_account(shell.ipc("searched")).strip())
    shell.as_account(shell.ipc("collection", "on"))
    shell.launcher_ready()
    each: list[Json] = []

    def timed_after(_: Json) -> bool:
        each[:] = openings(shell)
        return latest(each) > timed

    shell.launcher_until(timed_after)
    searches = int(shell.as_account(shell.ipc("searched")).strip()) - before
    # None where the place was kept as the shell started, and drawn from it.
    assert searches <= 1, f"opening into On searched {searches} times: {each[-1]}"


def test_a_chord_into_a_place_makes_only_its_rows(shell: Shell) -> None:
    """Opened into a place by its chord, no other source makes rows as it opens.

    The launcher was opened before the place's step was held, so for that instant it stood at
    home and every source home names made its rows, put away at once: each Super+Tab reopening
    made 35, of Capture, Today, Time and Agents (3TXW9E's measure, 2026-11-10). Now, Agents and
    Capture also made theirs as any opening began, by handlers of their own, until #3111, #3112
    and #3083 put each off until it's read or changed. The last case's closing makes its spots
    half a second after it, only while the launcher is shut, so they can land between reading
    the rows made and the ask, as Displays' 19 did in a gate of #3148 (RO9YDD, 2026-11-11):
    such a try counts nothing of the opening's, so it's closed, its own spots waited for, and
    made again.
    """
    made = made_by_others(shell, "windows")
    assert not made, f"opening into Windows, other sources made rows: {made}"


def viewers_line_opened(shell: Shell, timed: int) -> Json:
    """Say a viewer's command line down the socket, as : in swayimg does, and give its opening."""
    told("command-line swayimg 1 picture.png")
    seen: list[Json] = []

    def timed_after(_: Json) -> bool:
        seen[:] = openings(shell)
        return latest(seen) > timed

    shell.launcher_until(timed_after)
    return seen[-1]


def made_past(shell: Shell, before: dict[str, int]) -> dict[str, int]:
    """Give the rows each source has made past `before`, the count each stood at."""
    after = json.loads(shell.as_account(shell.ipc("made")))["rows"]
    return {
        name: rows - before.get(name, 0)
        for name, rows in after.items()
        if rows > before.get(name, 0)
    }


def viewers_line_made(
    shell: Shell, stood: Callable[[], None]
) -> tuple[dict[str, int], int, Json, int]:
    """Say a viewer's line over the shut card, and give what its opening made and searched.

    The closed card holds home first, then `stood` sets what stands before the line is said, as
    a window opened meanwhile. A try a closing's spots landed in counts nothing of the
    opening's, so it's closed, its own spots waited for, and made again. It gives the rows each
    source made, how many searches ran, the opening as it was timed, and the log's mark from
    before the line was said.
    """
    for _ in range(REOPENINGS_TRIED):
        shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
        stood()
        began = shell.mark()
        timed = latest(openings(shell))
        before = json.loads(shell.as_account(shell.ipc("made")))["rows"]
        searched = launcher_on_niri.searched(shell)
        opening = viewers_line_opened(shell, timed)
        searches = launcher_on_niri.searched(shell) - searched
        made = made_past(shell, before)
        said, _ = shell.said_since(began)
        if not any(line.startswith(SPOTS_MADE) for line in said):
            break
        closing = shell.mark()
        shell.close_launcher()
        shell.reported(SPOTS_MADE_SHUT[0], lambda _: True, closing)
    else:
        pytest.fail(f"a closing's spots were made as each of {REOPENINGS_TRIED} tries opened")
    return made, searches, opening, began


def test_a_viewers_command_line_makes_no_rows(shell: Shell) -> None:
    """A viewer's command line, as : in swayimg opens it, makes no source's rows as it opens.

    The line hides every row, yet it opened finding home, and every source home names made its
    rows for it: Joel's two at 23:43 made 84 and 38, and took 110 and 75 ms to their frames
    (2026-11-14). A try a closing's spots landed in counts nothing of the opening's, so it's
    closed, its own spots waited for, and made again. Nor does it say home opened whole, since it
    opens no home: the line that names who opened one whole spoke of every viewer's line.

    Nor does it search, which the launcher counts: emptied for the line, it searched home all the
    same, so each source home names that had changed since it was shut made its rows for a list
    the line hides. Joel's over swayimg made 40, of Applications, swayimg, Code and Jobs, and
    settled 50 ms with no work named (2026-12-03, 18:32:49). Here nothing changes while it's
    shut, so only the search shows it, said once the closed card holds home, as Joel's was.
    """
    made, searches, opening, began = viewers_line_made(shell, lambda: None)
    assert not made, f"opening a viewer's command line, sources made rows: {made}: {opening}"
    assert opening["rows"] == 0, f"a viewer's command line made rows before its frame: {opening}"
    assert searches == 0, f"a viewer's command line searched {searches} times: {opening}"
    whole = [
        line
        for line in shell.log.read_bytes()[began:].decode(errors="replace").splitlines()
        if "launcher: home opened whole" in line
    ]
    assert not whole, f"a viewer's command line was said as home opened whole: {whole}"


def test_no_source_follows_a_viewers_command_line(shell: Shell) -> None:
    """No source follows the opening of a viewer's line, said after a window opened while shut.

    The line is said over a viewer just opened, so something has always changed since the card
    shut: the viewer's own window at the least. A source that follows the launcher's open asks
    again for what it reads while the card is up, as Windows asks its daemon, which a closed
    launcher never hears, and makes its rows as the answer comes, in the opening's turn or a
    frame after it. Joel's two over swayimg on 11 December, each seconds after a pick opened a
    picture in it, made 32 and 34 rows, Applications' 12 and 11 the most, and took 52 and 60 ms
    to their frames, for a card that draws none of them. The rows come whenever the answers do,
    so it's who follows that is asked, which is so from the opening's first moment.
    """
    opened: list[Json] = []
    try:
        made, searches, opening, began = viewers_line_made(
            shell, lambda: opened.append(shell.opened(f"Petrel {len(opened)}"))
        )
        following = json.loads(shell.as_account(shell.ipc("following")))
        # A shut launcher answers that nothing follows it too, so the line is read as still
        # standing once the answer is in.
        shown = shell.showing()
    finally:
        for window in opened:
            shell.close(window)
    assert (shown.get("command") or {}).get("over") == ["picture.png"], (
        f"the viewer's line no longer stood as who follows it was asked: {shown}"
    )
    assert not following, f"sources followed a viewer's line as it opened: {following}"
    assert not made, f"a viewer's line after a window opened, sources made rows: {made}: {opening}"
    assert searches == 0, f"a viewer's line after a window opened searched {searches} times"
    assert opening.get("over") == "swayimg", f"the opening didn't say its viewer: {opening}"
    took: list[str] = []

    def its_line_said(_: Json) -> bool:
        said = shell.log.read_bytes()[began:].decode(errors="replace").splitlines()
        took[:] = [line for line in said if "launcher: opening took" in line]
        return bool(took)

    shell.launcher_until(its_line_said)
    assert ", over swayimg" in took[-1], f"the opening's line didn't name its viewer: {took[-1]}"


def line_over_the_open_launcher(shell: Shell) -> tuple[int, dict[str, int], Json, bool]:
    """Say a viewer's line over the launcher opened from what it kept, and give what it did.

    Given are the searches made, the rows each source made, what the sources follow after, and
    whether the shell heard the clock turn a minute meanwhile. The line is said once the
    opening's sources have all woken, as the case that reads this says why.
    """
    nth = opened_from_kept(shell)["nth"]

    def woken(_: Json) -> bool:
        return any("slices" in each for each in openings(shell) if each.get("nth") == nth)

    shell.launcher_until(woken)
    began = shell.mark()
    searched = launcher_on_niri.searched(shell)
    before = json.loads(shell.as_account(shell.ipc("made")))["rows"]
    told("command-line swayimg 1 picture.png")
    shell.launcher_until(lambda shown: (shown.get("command") or {}).get("over") == ["picture.png"])
    searches = launcher_on_niri.searched(shell) - searched
    made = made_past(shell, before)
    following = json.loads(shell.as_account(shell.ipc("following")))
    return searches, made, following, MINUTE_TURNED in shell.said_since(began)[0]


def test_a_viewers_command_line_over_an_open_launcher_searches_nothing(shell: Shell) -> None:
    """A viewer's line said over an open launcher searches nothing and stops no source.

    An open launcher doesn't hold home, and the line searched home wherever it wasn't held,
    every source home names making its rows for a list the line hides.

    Its sources follow the open already and go on following: stopped under the line, each
    would take the launcher as shut while its rows still stand behind the line. Windows and
    Applications stand for them, as the two that made the most rows under his lines.

    The line is said once the opening's sources have all woken (its `slices`), not as it's
    filled in: one still waking then made its rows as the opening's own work, which would be
    counted against the line, and a line that wrongly put them back to wait would be hidden
    by the waking that went on.

    A try the shell heard the clock turn a minute in is closed and made again: the launcher
    open, a turn rightly places the time and the date anew, which makes rows of Now's that are
    none of the line's. Read by what the shell says it heard, since it may hear a turn late.
    """
    for _ in range(REOPENINGS_TRIED):
        searches, made, following, turned = line_over_the_open_launcher(shell)
        if not turned:
            break
        shell.as_account(shell.ipc("toggle"))
        shell.launcher_closed()
    else:
        pytest.fail(f"the clock turned a minute as each of {REOPENINGS_TRIED} tries was made")
    stopped = {"windows", "applications"} - set(following)
    assert not stopped, f"a viewer's line over an open launcher stopped {sorted(stopped)}"
    assert searches == 0, f"a viewer's line over an open launcher searched {searches} times"
    assert not made, f"a viewer's line over an open launcher, sources made rows: {made}"


def test_a_viewers_line_said_before_home_is_kept_keeps_home_not_the_place(shell: Shell) -> None:
    """A viewer's line said over a shut card that hasn't kept home yet leaves home kept.

    A launcher shut from inside a place stands in it until the card is put back to home, a
    turn after it fades, and for as long as a parting word shows: 600 ms after a copy. Said
    then, the line's opening empties the steps and searches nothing, so the place's rows
    stood under an empty line with no step held, and the line's closing kept them as home:
    the next chord drew that place's rows as home (a council, 2026-12-12). With a word typed
    the closing keeps what it kept before, so the copy here is an emoji's, from inside a
    group of Emoji's with nothing typed. The word is held (holdParting), so the line is said
    inside it however long the calls take.
    """
    shell.unshared()
    shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
    home = shell.showing()["rows"]
    shell.as_account(shell.ipc("collection", "emoji"))
    shell.launcher_ready()
    settled(shell)
    shell.step_in()
    settled(shell)
    inside = shell.showing()
    assert inside["rows"] != home, f"the group's rows are home's, so the case shows nothing: {home}"
    # With no window under to paste into, an emoji's Return copies, and says so as it shuts.
    assert inside["selected"]["verb"] == "copy", f"the group's first row copies nothing: {inside}"
    shell.as_account(shell.ipc("holdParting", "true"))
    try:
        with shell.told("parted copied"):
            shell.send_key("ret")
        shell.launcher_closed()
        shut = shell.showing()
        assert not shut.get("kept"), f"home was kept while the parting word stood: {shut}"
        searched = launcher_on_niri.searched(shell)
        told("command-line swayimg 1 picture.png")
        shell.until_or_niri_says(
            lambda shown: (
                shown["keys"] and (shown.get("command") or {}).get("over") == ["picture.png"]
            )
        )
        searches = launcher_on_niri.searched(shell) - searched
    finally:
        shell.as_account(shell.ipc("holdParting", "false"))
    # Leaving the line closes the launcher, back to the viewer.
    shell.send_key("esc")
    shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
    kept = shell.showing()["rows"]
    assert searches == 0, f"a viewer's line said before home was kept searched {searches} times"
    assert kept == home, f"the line's closing kept {kept} as home, which was {home}"


def test_a_key_after_a_command_that_failed_on_a_viewers_line_wakes_no_source(shell: Shell) -> None:
    """The key after a command that failed on a viewer's line has no source follow the open.

    A command that doesn't read keeps the launcher up over the viewer, what went wrong said
    where the line was, and the keys go back to the launcher's own line. Every key there
    first has the sources still waiting to wake follow the open, which under a viewer's line
    is all of them: the : to try again had each ask its daemon and make its rows behind a
    line that hides them, and the journal said they followed before their turn to wake (a
    council, 2026-12-12).
    """
    _, _, _, began = viewers_line_made(shell, lambda: None)
    shell.launcher_ready()
    shell.send_chars("nosuchcommand")
    shell.send_key("ret")
    shell.launcher_until(
        lambda shown: shown["open"] and not shown.get("command") and shown.get("commandSaid")
    )
    shell.send_chars(":")
    shell.launcher_until(lambda shown: (shown.get("command") or {}).get("over") == ["picture.png"])
    following = json.loads(shell.as_account(shell.ipc("following")))
    said = launcher_on_niri.logged_since(shell, began)
    shell.send_key("esc")
    shell.launcher_closed()
    assert not following, f"the key after a failed command had sources follow: {following}"
    early = [line for line in said.splitlines() if "before their turn to wake" in line]
    assert not early, f"the journal said sources followed for that key: {early}"


def failed_on_a_viewers_line(shell: Shell) -> Json:
    """Run a command no viewer has on a viewer's line, and give the launcher as it then stands.

    It stands open over the viewer with the line gone and what went wrong said in its place.
    The wait before it passes on a state the launcher only went through, so what's given is
    read after it and held to still being that state: a key sent next is sent to it.
    """
    viewers_line_made(shell, lambda: None)
    shell.launcher_ready()
    shell.send_chars("nosuchcommand")
    shell.send_key("ret")
    shell.launcher_until(
        lambda shown: shown["open"] and not shown.get("command") and shown.get("commandSaid")
    )
    stands = shell.showing()
    assert stands["open"], f"the launcher shut before a key was sent to it: {stands}"
    assert stands["commandSaid"], f"what the command said had gone before a key: {stands}"
    return stands


@pytest.mark.parametrize("key", ["ret", "j", "esc"])
def test_a_key_after_a_command_that_failed_on_a_viewers_line_only_lets_go(
    shell: Shell, key: str
) -> None:
    """A key after a command that failed on a viewer's line lets the launcher go, and no more.

    The launcher stays up over the viewer for what went wrong to be read, home's rows hidden
    behind it, one of them selected still. A key there acted on that row, one he can't see:
    Return walked into Now, the launcher left open in it over the viewer (a run, 2026-12-12).
    As at Vim's hit-enter prompt, any key but : lets go, back to the viewer.

    Shut with home kept is where a hidden row's act that closes leaves it too, so the key is
    also held to being no key taken and to having stepped nowhere.
    """
    shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
    home = shell.showing()["rows"]
    before = failed_on_a_viewers_line(shell)
    hidden = before["selected"]
    assert hidden, "home has no row selected behind the line, so the case shows nothing"
    at = before["current"]
    shell.send_key(key)
    # The key has been taken once the launcher has gone, or has counted a key, as it did
    # where the key acted on what's hidden or, as Escape there, did nothing at all.
    shell.launcher_until(lambda shown: not shown["open"] or shown["taken"] != before["taken"])
    after = shell.showing()
    if after["open"]:
        # Left up over the viewer, where :q would be the viewer's line's to read.
        shell.as_account(shell.ipc("toggle"))
    shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
    kept = shell.showing()["rows"]
    assert not after["open"], (
        f"{key} over a viewer acted on what's hidden, from {hidden['name']} at {at}: "
        f"in {after.get('held')} at {after['current']}"
    )
    assert after["taken"] == before["taken"], (
        f"{key} over a viewer was a key taken, so it was read as an act: "
        f"{before['taken']} then {after['taken']}"
    )
    assert after["held"] == before["held"], (
        f"{key} over a viewer stepped from {before['held']} to {after['held']}"
    )
    assert kept == home, f"{key} over a viewer left {kept} kept as home, which was {home}"


def test_what_a_failed_command_said_on_a_viewers_line_goes_as_the_launcher_shuts(
    shell: Shell,
) -> None:
    """What a failed command said over a viewer is gone from the next opening and the next line.

    The words stand until the next key is counted, and the key that lets the launcher go is
    counted as none, so they outlived the closing: the next chord drew them in the head in
    place of the find line until its first key, and the viewer's next line drew them under
    what was typed (a council, 2026-12-12). Each is read with no key counted since the
    one that let go, as a key counted takes the words down by itself.
    """
    failed_on_a_viewers_line(shell)
    shell.send_key("j")
    shell.launcher_closed()
    shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
    told("command-line swayimg 1 picture.png")
    shell.launcher_until(lambda shown: (shown.get("command") or {}).get("over") == ["picture.png"])
    lined = shell.showing()
    shell.launcher_ready()
    # Leaving the line closes the launcher, back to the viewer.
    shell.send_key("esc")
    shell.launcher_closed()
    failed_on_a_viewers_line(shell)
    shell.send_key("j")
    shell.launcher_closed()
    opened_from_kept(shell)
    opened = shell.showing()
    assert lined["commandSaid"] == "", (
        f"the viewer's next line still said the last one's failure: {lined['commandSaid']}"
    )
    assert opened["open"], f"the chord after a failed command opened nothing: {opened}"
    assert opened["commandSaid"] == "", (
        f"the opening after a failed command still said it: {opened['commandSaid']}"
    )


def test_a_chord_over_what_a_failed_command_said_opens_its_place_afresh(shell: Shell) -> None:
    """A place's chord over what a failed command said opens the place as any chord does.

    The launcher was still the viewer's then: stepped into under it, the place stood behind
    a list the viewer's line hides, no source following but its own, the failure still said
    over it, and its first key let the launcher go (a council, 2026-12-12). The viewer's line
    is left first, as `:help` leaves it, so the place opens afresh: its rows shown, every
    source following, and its keys its own: a letter is counted, as one typed on its find
    line is, where the viewer's launcher counted none and shut.
    """
    failed_on_a_viewers_line(shell)
    shell.as_account(shell.ipc("collection", "emoji"))
    shell.launcher_until(lambda shown: shown["open"] and shown["held"])
    shell.launcher_ready()
    settled(shell)
    stepped = shell.showing()
    following = json.loads(shell.as_account(shell.ipc("following")))
    shell.send_key("j")
    shell.launcher_until(lambda shown: not shown["open"] or shown["taken"] != stepped["taken"])
    after = shell.showing()
    assert str(stepped["held"][:1]).lower() == "['emoji']", f"the chord opened in {stepped['held']}"
    assert stepped["commandSaid"] == "", (
        f"the place stood under what the viewer's line said: {stepped['commandSaid']}"
    )
    rest = {"windows", "applications"} - set(following)
    assert not rest, f"the place opened with sources following no opening: {sorted(rest)}"
    assert after["open"], "a key in the place the chord opened let the launcher go"
    assert after["taken"] != stepped["taken"], (
        f"a key in the place the chord opened was counted as none, at {stepped['taken']}"
    )


@pytest.mark.parametrize("door", ["ipc", "socket"])
def test_a_place_told_open_over_a_viewers_launcher_still_stands_told(
    shell: Shell, door: str
) -> None:
    """A place told open from outside over a viewer's launcher still stands told as it opens.

    The launcher's socket and its IPC are any process of the account's to write, so each marks
    the place it opens as told, and Passwords reads the mark to list as nobody, so his
    manager never asks him for what another process opened. The viewer's launcher shuts
    before the place opens, and the shut forgot the mark the door had set just before it: the
    place opened as if a chord of his own had asked (a council, 2026-12-12). Each door is
    run, the socket as a chord's launcher-say writes it.
    """
    failed_on_a_viewers_line(shell)
    if door == "ipc":
        shell.as_account(shell.ipc("collection", "emoji"))
    else:
        told("collection emoji")
    shell.launcher_until(lambda shown: shown["open"] and shown["held"])
    stepped = shell.showing()
    assert str(stepped["held"][:1]).lower() == "['emoji']", (
        f"the {door} opened in {stepped['held']}"
    )
    assert stepped["toldInto"] == "emoji", (
        f"a place told open by the {door} over a viewer's launcher stood as told "
        f"{stepped['toldInto']!r}, so it opened as his own"
    )


def test_help_on_a_viewers_line_opens_shortcuts_with_its_sources_following(shell: Shell) -> None:
    """`:help` on a viewer's line opens Shortcuts, and the sources follow that opening.

    No source follows the line's own opening, and each is let follow again only as the launcher
    closes. The line closes it before a command of its runs, so Shortcuts opens afresh; were
    it stepped into under the line instead, it would stand with nothing following, its rows
    as old as the last time the card was up.

    Every source follows it, not Shortcuts' alone: a place opened whole has its own source
    follow as it's entered, whatever the closing did, while the rest follow only if the
    closing let them. Windows and Applications stand for the rest, as the two that made the
    most rows under his lines.
    """
    viewers_line_made(shell, lambda: None)
    # The line says it's open before niri has given it the keys, and a key pressed then goes
    # to whatever held them.
    shell.launcher_ready()
    shell.send_chars("help")
    shell.send_key("ret")
    shell.launcher_until(lambda shown: shown["open"] and shown["held"] and not shown.get("command"))
    held = shell.showing()["held"]
    assert str(held[:1]).lower() == "['shortcuts']", f":help on a viewer's line opened in {held}"
    following = json.loads(shell.as_account(shell.ipc("following")))
    assert following, "Shortcuts opened from a viewer's line with no source following it"
    assert "shortcuts" in following, f"Shortcuts' own source doesn't follow it: {following}"
    rest = {"windows", "applications"} - set(following)
    assert not rest, f"the line's closing left sources following no later opening: {sorted(rest)}"


# What a Go To to a session not held says here: this check runs no node, so no session is
# ever heard, and nothing says the one asked for has ended (the launcher's goneSaid).
NOT_HELD = "its session isn't heard yet"


def told_gone_in_agents(shell: Shell) -> Json:
    """Ask to go to a session that isn't here, and give the opening that said so, once said."""
    shell.unshared()
    shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
    timed = latest(openings(shell))
    shell.as_account(shell.ipc("goTo", "godwit"))
    shell.launcher_ready()
    shell.launcher_until(
        lambda shown: (
            latest(openings(shell)) > timed
            and NOT_HELD in " ".join(shown["saying"]).replace("\xa0", " ")
        )
    )
    opening = openings(shell)[-1]
    shell.close_launcher()
    return opening


def test_a_go_to_told_in_agents_is_drawn_from_what_was_kept(shell: Shell) -> None:
    """A Go To's why, said by opening Agents, draws Agents as it was kept, as its chord does.

    Every such opening made Agents whole, home's sources making their rows behind it. Joel's
    three into Agents from an ask on 2 December, which no other way in fits, came 148 to 160
    ms from it, 109 to 128 of it settling. A session no longer here is told so (toldGone),
    in the foot; the first such opening keeps Agents, should nothing have kept it yet, so the
    second is drawn from what was kept.
    """
    told_gone_in_agents(shell)
    opening = told_gone_in_agents(shell)
    assert opening.get("into") == "agents", f"the Go To's why didn't open Agents: {opening}"
    assert opening.get("kept"), f"the Go To's why opened Agents whole: {opening}"
    assert opening.get("unsaid") == 0, f"the Go To's why waited past its first frame: {opening}"


def test_a_go_tos_why_shut_before_its_fill_is_told_as_it_next_opens(shell: Shell) -> None:
    """A Go To's why, drawn on a kept card shut again before its fill, is told at the next opening.

    The card says what waits to be told as it's drawn, and a card shut before its fill was
    barely seen, so what it said waits again for the next opening rather than going unread
    (#8006's round). Niri is held, so no frame comes and nothing fills it in.
    """
    told_gone_in_agents(shell)
    shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))

    def says_why(shown: Json) -> bool:
        return NOT_HELD in " ".join(shown["saying"]).replace("\xa0", " ")

    with launcher_on_niri.niri_held():
        shell.as_account(shell.ipc("goTo", "godwit"))
        shell.launcher_until(lambda shown: shown.get("opening") and says_why(shown))
        told("toggle")
        shell.launcher_until(lambda shown: not shown.get("opening"))
    since = shell.mark()
    shell.as_account(shell.ipc("toggle"))
    shell.launcher_ready()
    shell.reported("told ", lambda rest: NOT_HELD in rest.replace("\xa0", " "), since)
    shell.close_launcher()


def test_a_chord_first_after_a_restart_searches_no_more_than_a_later_one(shell: Shell) -> None:
    """The first chord after a restart searches no more than a later one, home kept as it started.

    Home kept as the shell started wasn't counted as kept for an opening into a place, so the
    first chord after each switch found home again whole on its way into the place, as no
    later one does. Home found again says no line of its own on a chord into a place ("home
    opened whole" is a home chord's), and makes no rows where its sources haven't changed
    since warming found it, but it always runs a search, which the launcher counts: the first
    chord's first try may run no more searches than a later chord into the same place, opened
    once home is kept again. It's said once the screen reads unshared and home is kept, as
    the other restart cases time a kept chord, since a source's change, shut or open, only
    shows what's there again, which the launcher never counts as a search. Each chord is said
    once, never tried again: its rows aren't held, since a change a source says late makes its
    row on whichever chord follows, as Spend's 1 row failed one (z6569, 2026-11-27), while
    with home found again put back a check on other sources' rows passed (#6890's run,
    2026-11-26), and a closing's spots, which a try is made again for, search nothing.
    """
    shell.restart()
    shell.unshared()
    shell.launcher_until(lambda shown: shown.get("kept"))
    first = searched_into(shell, "windows")
    shell.close_launcher()
    shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
    later = searched_into(shell, "windows")
    assert later >= 1, (
        f"a later chord into Windows searched {later} times, so searches can't show home found"
    )
    assert later <= PLACE_SEARCHES, (
        f"a later chord into Windows searched {later} times, more than its fill's"
        f" {PLACE_SEARCHES}, so a first chord could find home again and search no more"
    )
    assert first <= later, (
        f"first into Windows after a restart searched {first} times, a later chord {later},"
        f" as home found again would:\n{shell.tail()}"
    )


def test_a_chord_first_after_a_restart_is_drawn_from_its_place_kept_as_it_started(
    shell: Shell,
) -> None:
    """The first chord into a place after a restart draws it as the shell kept it, as it started.

    Only a place a chord had opened before was kept, so each place's first chord since a start
    was made whole: all 22 of Joel's on 2026-11-11, read by the shell's pid, took 70 to 413 ms
    to the frame, while every later chord drew from what was kept in 13 to 35.
    """
    shell.restart()
    shell.unshared()
    shell.launcher_until(lambda shown: shown.get("kept"))
    timed = latest(openings(shell))
    shell.as_account(shell.ipc("collection", "on"))
    shell.launcher_ready()
    each: list[Json] = []

    def timed_after(_: Json) -> bool:
        each[:] = openings(shell)
        return latest(each) > timed

    shell.launcher_until(timed_after)
    opening = each[-1]
    assert opening.get("into") == "on", f"the opening didn't say its chord: {opening}"
    assert opening.get("kept"), f"the first chord into On since the start was made whole: {opening}"
    assert opening["rows"] == 0, f"the kept opening made rows before its frame: {opening}"


def test_chords_said_as_the_shell_restarts_open_it_once_it_listens(shell: Shell) -> None:
    """Chords said while the shell restarts open the launcher once the new one listens, and stay.

    launcher-say fell to qs ipc as soon as the socket refused it, and that fails too until the
    new shell has loaded, so Joel's chords through a switch's restart went unanswered for over
    a minute (2026-11-12, 17:08). He presses again when nothing opens, so two are said, the
    second shutting nothing the first opened.
    """
    assert shell.process is not None, "the shell was never started"
    shell.process.terminate()
    shell.process.wait(timeout=10)
    # The launcher-say the check gives, as Joel's chords run it.
    said = [subprocess.Popen([os.environ["LAUNCHER_SAY"], "toggle"])]
    time.sleep(PRESSED_AGAIN.total_seconds())
    # The same launcher-say again, the second chord.
    said.append(subprocess.Popen([os.environ["LAUNCHER_SAY"], "toggle"]))
    # Started as Shell.launch does, but not waited on to answer closed, as these chords open it.
    with shell.log.open("ab") as log:
        shell.process = subprocess.Popen(
            ["qs", "-p", str(shell.folder)],
            stdout=log,
            stderr=subprocess.STDOUT,
        )
    exits = [each.wait(timeout=RESTARTED.total_seconds()) for each in said]
    deadline = time.monotonic() + RESTARTED.total_seconds()
    while (answered := shell.execute(shell.ipc("showing")))[0] != 0:
        assert time.monotonic() < deadline, f"the shell never answered:\n{shell.tail()}"
        time.sleep(launcher_on_niri.POLL)
    # As Shell.restart does, so the next word wtype types is read by its own keymap.
    subprocess.run(["wtype", "-k", "F24"], check=True)
    assert exits == [0, 0], f"launcher-say gave up on the restarting shell, exiting {exits}"
    shell.launcher_until(lambda shown: shown["open"], RESTARTED)
    time.sleep(STAYS.total_seconds())
    assert shell.showing()["open"], (
        f"the second chord shut what the first opened, first showing {answered[1]}:\n{shell.tail()}"
    )
    shell.launcher_ready()
    shell.close_launcher()
    shell.launcher_closed()


def running(pid: int) -> bool:
    """Say whether a process is running, one ended but not yet waited on counted as gone.

    A process reaped between the file's opening and its read raises ProcessLookupError, which
    failed a handover's cleanup after every assert had passed (2026-11-19).
    """
    try:
        state = Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()[0]
    except FileNotFoundError, ProcessLookupError, IndexError:
        return False
    return state != "Z"


def shown_by(pid: int) -> Json | None:
    """Give what the launcher of the shell with this process shows, or none if it can't say."""
    said = subprocess.run(
        ["qs", "ipc", "--pid", str(pid), "call", "launcher", "showing"],
        capture_output=True,
        text=True,
        check=False,
    )
    return cast("Json", json.loads(said.stdout)) if said.returncode == 0 else None


def closed_in(*pids: int) -> None:
    """Close the launcher of whichever of these shells has it up, and wait until none has.

    Up while it's opening as well as open: one drawn from what it kept is presented before it's
    filled in and says open, and left up, the next chord would shut it rather than open it.
    """
    deadline = time.monotonic() + CHORD_OPENS.total_seconds()
    while True:
        shown = {pid: shown_by(pid) for pid in pids if running(pid)}
        opened = [
            pid
            for pid, said in shown.items()
            if said is not None and (said["open"] or said["opening"])
        ]
        if not opened:
            return
        assert time.monotonic() < deadline, f"the launcher never closed: {shown}"
        for pid in opened:
            subprocess.run(
                ["qs", "ipc", "--pid", str(pid), "call", "launcher", "toggle"], check=False
            )
        time.sleep(launcher_on_niri.POLL * 4)


def presented_after_chord(shell: Shell) -> int | None:
    """Say a chord as launcher-say does, and give how long niri took to present its opening."""
    since = shell.mark()
    subprocess.run(
        [os.environ["LAUNCHER_SAY"], "toggle"], check=True, timeout=HANDED_OVER.total_seconds()
    )
    deadline = time.monotonic() + CHORD_OPENS.total_seconds()
    while time.monotonic() < deadline:
        with shell.log.open("rb") as log:
            log.seek(since)
            found = PRESENTED_SAID.search(log.read().decode(errors="replace"))
        if found:
            return int(found[1])
        time.sleep(launcher_on_niri.POLL)
    return None


def said_of_chords(shell: Shell, since: int) -> str:
    """Give what the shells said since the mark of loading, hearing and presenting chords."""
    said = shell.log.read_bytes()[since:].decode(errors="replace").splitlines()
    return "\n".join(line for line in said if CHORD_SAID.search(line))


def layers(shell: Shell) -> Counter[str]:
    """Count the layer surfaces niri holds, by their namespace."""
    said = cast("list[Json]", json.loads(shell.as_account("niri msg --json layers")))
    return Counter(cast("str", layer["namespace"]) for layer in said)


def old_shell_alone(shell: Shell) -> subprocess.Popen[bytes]:
    """Start the shell again in a session of its own, as systemd starts a unit's commands.

    The handover ends the old shell's whole process group, which would otherwise be pytest's.
    It's waited on as it ends, as systemd waits on a unit's processes, so it's gone, not a
    zombie the handover waits out.
    """
    assert shell.process is not None, "the shell was never started"
    shell.process.terminate()
    shell.process.wait(timeout=10)
    with shell.log.open("ab") as log:
        old = subprocess.Popen(
            ["qs", "-p", str(shell.folder)],
            stdout=log,
            stderr=subprocess.STDOUT,
            start_new_session=True,
        )
    shell.process = old
    deadline = time.monotonic() + RESTARTED.total_seconds()
    while (said := shown_by(old.pid)) is None or not said.get("kept"):
        assert time.monotonic() < deadline, f"the old shell never kept home:\n{shell.tail()}"
        time.sleep(launcher_on_niri.POLL)
    # As Shell.restart does, so the next word wtype types is read by its own keymap.
    subprocess.run(["wtype", "-k", "F24"], check=True)
    threading.Thread(target=old.wait, daemon=True).start()
    return old


class SystemdSocket:
    """The socket systemd hears a unit's notifications on, standing in for it."""

    def __init__(self) -> None:
        """Listen at a path in the runtime directory, taking each message as it comes."""
        self.path = Path(os.environ["XDG_RUNTIME_DIR"]) / "handover-notify"
        self.path.unlink(missing_ok=True)
        self.told: list[str] = []
        self.socket = socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM)
        self.socket.bind(str(self.path))
        self.socket.settimeout(launcher_on_niri.POLL)
        self.listening = threading.Event()
        self.listening.set()
        self.hearing = threading.Thread(target=self.heard, daemon=True)
        self.hearing.start()

    def heard(self) -> None:
        """Take what systemd-notify says, closing the file it waits on, as systemd does.

        Each line of a message is told on its own, as systemd reads it, split at its newlines
        alone: on a kernel that numbers a process's handle, systemd-notify names that number,
        as MAINPIDFDID, on a second line under the process's MAINPID.
        """
        while self.listening.is_set():
            try:
                message, files, _, _ = socket.recv_fds(self.socket, 4096, 8)
            except TimeoutError:
                continue
            for each in files:
                os.close(each)
            self.told.extend(line for line in message.decode().split("\n") if line)

    def close(self) -> None:
        """Stop listening, and take the socket away."""
        self.listening.clear()
        self.hearing.join()
        self.socket.close()
        self.path.unlink(missing_ok=True)


def started_by(shell: Shell, handing: subprocess.Popen[bytes]) -> int:
    """Give the new shell's process, the handover's child running the shell's folder.

    Not one still running the script: each command substitution forks it, folder and all.
    """
    children = Path(f"/proc/{handing.pid}/task/{handing.pid}/children")
    script = os.environ["HANDS_OVER"].encode()
    deadline = time.monotonic() + CHORD_OPENS.total_seconds()
    while time.monotonic() < deadline:
        with contextlib.suppress(FileNotFoundError, ProcessLookupError):
            for child in children.read_text().split():
                said = Path(f"/proc/{child}/cmdline").read_bytes()
                if str(shell.folder).encode() in said and script not in said:
                    return int(child)
        time.sleep(launcher_on_niri.POLL / 10)
    return 0


def chords_through(
    shell: Shell, handing: subprocess.Popen[bytes], shells: tuple[int, int], before: Counter[str]
) -> tuple[list[int | None], list[Counter[str]]]:
    """Say chords until the handover ends, closing each opening, and give what was seen.

    Each chord's presented time, and niri's layers each time they held more than before.
    """
    presented: list[int | None] = []
    doubled: list[Counter[str]] = []
    deadline = time.monotonic() + HANDED_OVER.total_seconds()
    while handing.poll() is None:
        assert time.monotonic() < deadline, f"the handover never ended:\n{shell.tail()}"
        now = layers(shell)
        if any(count > max(before[name], 1) for name, count in now.items()):
            doubled.append(now)
        presented.append(presented_after_chord(shell))
        closed_in(*shells)
        time.sleep(CHORDS_APART.total_seconds())
    return presented, doubled


def shells_ended(shell: Shell, handing: subprocess.Popen[bytes], *pids: int) -> None:
    """End the handover and both shells, and start the fixture's shell again as it was."""
    if handing.poll() is None:
        handing.kill()
    for pid in pids:
        if pid and running(pid):
            os.kill(pid, signal.SIGTERM)
    deadline = time.monotonic() + RESTARTED.total_seconds()
    while any(pid and running(pid) for pid in pids) and time.monotonic() < deadline:
        time.sleep(launcher_on_niri.POLL)
    shell.launch("ab")
    subprocess.run(["wtype", "-k", "F24"], check=True)


def handing_over(
    shell: Shell, old: subprocess.Popen[bytes], systemd: SystemdSocket
) -> subprocess.Popen[bytes]:
    """Start the handover as the unit's reload runs it, told the old shell and systemd's socket."""
    with shell.log.open("ab") as log:
        return subprocess.Popen(
            [os.environ["HANDS_OVER"], "qs", "-p", str(shell.folder)],
            stdout=log,
            stderr=subprocess.STDOUT,
            env={**os.environ, "MAINPID": str(old.pid), "NOTIFY_SOCKET": str(systemd.path)},
            start_new_session=True,
        )


def test_chords_said_through_a_handover_open_it_at_once(shell: Shell) -> None:
    """Chords said all through a handover open the launcher at once, in one shell or the next.

    A switch restarted the shell, leaving no launcher, bar or lock client while the new one
    loaded, and a chord said then was presented 5,517 ms after it (2026-11-13, 18:08). A switch
    hands over instead: the new shell loads held, showing no surface and serving no socket, so
    the old one answers until the new one takes the unit, and niri never holds both shells'
    surfaces. The script is run as the unit's reload runs it, told the old shell's process and
    systemd's socket, which this case holds.
    """
    old = old_shell_alone(shell)
    before = layers(shell)
    systemd = SystemdSocket()
    since = shell.mark()
    handing = handing_over(shell, old, systemd)
    new = started_by(shell, handing)
    try:
        assert new, f"the handover started no shell:\n{shell.tail()}"
        presented, doubled = chords_through(shell, handing, (old.pid, new), before)
        assert not doubled, f"niri held both shells' surfaces, from {before}: {doubled}"
        assert handing.returncode == 0, f"the handover failed:\n{shell.tail()}"
        assert len(presented) >= CHORDS_THROUGH, f"only {len(presented)} chords were said"
        slow = [ms for ms in presented if ms is None or ms > PRESENTED_THROUGH_MS]
        assert not slow, (
            f"chords through the handover were presented in {presented} ms:\n"
            f"{said_of_chords(shell, since)}"
        )
        print(f"chords through the handover were presented in {presented} ms")
        told = systemd.told
        assert f"MAINPID={new}" in told, f"systemd was told {told}, not the new shell {new}"
        assert not running(old.pid), "the old shell outlived the handover"
        after = presented_after_chord(shell)
        assert after is not None, f"the new shell never opened on a chord:\n{shell.tail()}"
        closed_in(new)
    finally:
        systemd.close()
        # Started again as the fixture's shell, so the cases after start where every case does.
        shells_ended(shell, handing, old.pid, new)


def test_a_shell_handed_over_to_serves_only_once_the_old_one_has_gone(shell: Shell) -> None:
    """A shell a switch hands over to says it serves only once the old one has gone.

    What one shell alone must do, as watching the starts Joel gave that are still coming up
    (launcher/StartsLeft.qml's watches), the new shell leaves to the old one for as long as both
    stand, and takes up as it's released: left to a time instead, a handover that outlasted it
    had both shells telling a start as it stood. The old launcher is held open here, which a
    handover waits on, so both stand until it's shut. The new shell says in the journal that
    it watches the starts kept as it takes that up, which is the line read here: never while
    it's held, and once it's released.
    """
    watches = b"launcher: released, this shell watches the starts kept from here"
    old = old_shell_alone(shell)
    began = shell.mark()
    systemd = SystemdSocket()
    toggle = ["qs", "ipc", "--pid", str(old.pid), "call", "launcher", "toggle"]
    subprocess.run(toggle, check=True)
    handing = handing_over(shell, old, systemd)
    new = started_by(shell, handing)
    try:
        assert new, f"the handover started no shell:\n{shell.tail()}"
        deadline = time.monotonic() + HANDED_OVER.total_seconds()
        while (held := shown_by(new)) is None or not held.get("kept"):
            assert time.monotonic() < deadline, f"the new shell never kept home:\n{shell.tail()}"
            time.sleep(launcher_on_niri.POLL)
        before = shown_by(old.pid)
        assert before is not None, f"the old shell didn't outlast its open launcher: {held}"
        assert before["open"] or before["opening"], f"the old launcher wasn't up: {before}"
        assert before["serves"] is True, (
            f"the old shell, still up, said it serves nothing: {before}"
        )
        assert held["serves"] is False, f"a shell still held said it serves: {held}"
        assert watches not in shell.log.read_bytes()[began:], (
            f"a shell still held watches the starts kept:\n{shell.tail()}"
        )
        closed_in(old.pid)
        assert handing.wait(timeout=HANDED_OVER.total_seconds()) == 0, (
            f"the handover failed:\n{shell.tail()}"
        )
        assert not running(old.pid), "the old shell outlived the handover"
        deadline = time.monotonic() + CHORD_OPENS.total_seconds()
        while (after := shown_by(new)) is None or after["serves"] is not True:
            assert time.monotonic() < deadline, f"released, the new shell serves nothing: {after}"
            time.sleep(launcher_on_niri.POLL)
        while (said := shell.log.read_bytes()[began:].count(watches)) != 1:
            assert said == 0, f"the new shell took up the starts kept {said} times"
            assert time.monotonic() < deadline, (
                f"released, the new shell watches no start kept:\n{shell.tail()}"
            )
            time.sleep(launcher_on_niri.POLL)
    finally:
        systemd.close()
        shells_ended(shell, handing, old.pid, new)


def test_an_opening_as_the_shell_starts_puts_off_keeping_its_places(shell: Shell) -> None:
    """An opening before the shell has kept its places puts that off until it's shut again.

    It ended the pass for good instead, as an opening or home kept by its closing came first, so
    Joel's first chord 14 s after a switch made 1,328 rows and was presented 1,024 ms after it
    (2026-11-12, 13:16).
    """
    since = shell.mark()
    shell.restart()
    shell.as_account(shell.ipc("toggle"))
    shell.launcher_ready()
    shell.as_account(shell.ipc("toggle"))
    shell.launcher_closed()
    deadline = time.monotonic() + WARMED.total_seconds()
    while WARMED_SAID not in shell.log.read_bytes()[since:].decode(errors="replace"):
        assert time.monotonic() < deadline, (
            f"opened as the shell started, it never kept its places once shut:\n{shell.tail()}"
        )
        time.sleep(launcher_on_niri.POLL)
    shell.unshared()
    shell.launcher_until(lambda shown: shown.get("kept"))
    timed = latest(openings(shell))
    shell.as_account(shell.ipc("collection", "on"))
    shell.launcher_ready()
    each: list[Json] = []

    def timed_after(_: Json) -> bool:
        each[:] = openings(shell)
        return latest(each) > timed

    shell.launcher_until(timed_after)
    assert each[-1].get("kept"), f"the first chord into On was made whole: {each[-1]}"


def test_a_chord_as_a_place_is_drawn_ahead_opens_from_what_was_kept(shell: Shell) -> None:
    """A chord while a place is drawn ahead ends the drawing and is drawn from what's kept.

    The shut card holds that place's kept rows then, not home, and a chord that found it so
    would be made whole, hundreds of milliseconds to its frame. So home is held again before
    the chord is judged. The drawing is held on its first place here, so the chord finds the
    card on a place however long this case's own calls take; a hold that came after the
    drawing was tried, as on a builder that outran it, starts the shell again.
    """
    deadline = time.monotonic() + RESTARTED.total_seconds()
    since, held = shell.mark(), "late"
    while held != "held":
        assert time.monotonic() < deadline, f"no hold came before the drawing:\n{shell.tail()}"
        since = shell.mark()
        shell.restart()
        held = shell.as_account(shell.ipc("holdPlacesAhead", "true")).strip()
    try:
        shell.unshared()
        # Home's own drawing said, the places' has begun, in the same turn: the warm pass
        # before it leaves the shut card on a place too.
        primed = time.monotonic() + WARMED.total_seconds() + PRIMED.total_seconds()
        while PRIMED_SAID not in shell.log.read_bytes()[since:].decode(errors="replace"):
            assert time.monotonic() < primed, f"home was never drawn ahead:\n{shell.tail()}"
            time.sleep(launcher_on_niri.POLL)
        shell.launcher_until(
            lambda shown: not shown["open"] and shown["held"] and not shown.get("kept")
        )
        into_on = opened_by(shell, "collection", "on")
    finally:
        shell.as_account(shell.ipc("holdPlacesAhead", "false"))
    shell.as_account(shell.ipc("toggle"))
    shell.launcher_closed()
    shell.launcher_until(lambda shown: shown.get("kept"))
    said = places_drawn(shell, since)
    assert into_on.get("kept"), f"a chord as a place was drawn ahead was made whole: {into_on}"
    assert len(said) == 1, f"the places' drawing was said more than once a start: {said}"
    assert PLACES_DRAWN_OPENED.fullmatch(said[0]), (
        f"the drawing held on a place wasn't said as cut short there by the opening: {said}"
    )


def test_a_shell_an_update_hands_over_draws_its_places_once_its_shown(shell: Shell) -> None:
    """A shell a switch hands over to draws its places ahead once it's released and shown.

    It loads held, its windows unshown, until it has kept home and the old shell has gone, so
    no frame is swapped until then. Drawn as the warm pass kept each place, the places waited
    on frames that couldn't come and none was drawn, in the shell after an update, whose
    first chord is the day's slowest (a round's finding on core#12256). They follow home's own
    frames instead, which come once it's shown. No chord is said here, since one ends it.
    """
    old = old_shell_alone(shell)
    systemd = SystemdSocket()
    since = shell.mark()
    handing = handing_over(shell, old, systemd)
    new = started_by(shell, handing)
    try:
        assert new, f"the handover started no shell:\n{shell.tail()}"
        assert handing.wait(timeout=HANDED_OVER.total_seconds()) == 0, (
            f"the handover failed:\n{shell.tail()}"
        )
        said = places_drawn(shell, since, RELEASED_SAID)
        drawn = PLACES_DRAWN.fullmatch(said[0])
        assert drawn, f"the shell handed over to drew no place once shown: {said}"
        assert int(drawn[1]) >= 1, f"the shell handed over to drew none of its places: {said}"
    finally:
        systemd.close()
        shells_ended(shell, handing, old.pid, new)


def test_a_kept_place_opens_afresh_while_niri_hasnt_said_its_casts(shell: Shell) -> None:
    """The first chord into a kept place opens it afresh while niri hasn't said its casts.

    Its rows were kept before any share could begin, so a chord in a call drew them on its first
    frame: Super+V a copy, Super+O a waiting ask. Here a stand-in for the windows daemon holds
    the shell where niri is yet to say its casts, which counts as a share, and home's first
    opens afresh there too; a second of either would draw what the first kept. Each says its
    first frame's drawing apart as a kept opening does, since its frame is told it as it's
    swapped, and says which reason refused its card: kept with nothing sharing.

    The case before it leaves a shell just started (shells_ended), so this one first waits
    until that shell has heard niri's casts and kept home, its places with it. Its chord was
    said into whatever the shell had come to by then: looped with nothing between the two
    cases it found On not yet kept sixteen times of sixteen, and the check passed only while
    the shell took two seconds to reach the stand-in again; twice it found On kept and the
    screen read unshared (16 December 2026, at e18e1efb71e3 and c9788f5b1cf2).
    """
    shell.unshared()
    shell.launcher_until(lambda shown: shown.get("kept"))
    with casts_stood_in(shell, said=False):
        since = shell.mark()
        into_on = opened_by(shell, "collection", "on")
        shell.as_account(shell.ipc("toggle"))
        shell.launcher_closed()
        home = opened_by(shell, "toggle")
        said = shell.log.read_bytes()[since:].decode(errors="replace")
    unsaid_why = (
        "as niri hasn't said its casts yet, its card kept with nothing sharing, or while shut"
    )
    assert not into_on.get("kept"), f"On was drawn from its kept rows under a share: {into_on}"
    # Opened afresh, its working is done as its fill is told, not as its kept frame begins.
    working_spent(into_on)
    assert f"launcher: on opened afresh, {unsaid_why}" in said, f"On's wasn't said:\n{said}"
    assert not home.get("kept"), f"home was drawn from its kept rows under a share: {home}"
    assert f"launcher: home opened afresh, {unsaid_why}" in said, f"home's wasn't said:\n{said}"
    openings = ("on", "home")
    took = [line for line in said.splitlines() if "opening took" in line]
    assert len(took) >= len(openings), f"the two openings didn't say their time:\n{said}"
    for line in took[-len(openings) :]:
        assert DRAWING_SPLIT.search(line), f"a whole opening didn't say its drawing apart: {line}"


def kept_again(shell: Shell, *asked: str) -> Json:
    """Close the launcher, wait for home to be kept, and give the opening `asked` then opens."""
    shell.as_account(shell.ipc("toggle"))
    shell.launcher_closed()
    shell.launcher_until(lambda shown: shown.get("kept"))
    return opened_by(shell, *asked)


def test_a_chord_under_a_share_draws_what_a_chord_under_it_kept(shell: Shell) -> None:
    """Once a chord under a share has opened home or a place afresh, the next draws it as kept.

    Every chord under a share opened whole, the first and each after, though the first had made
    each row with its source hiding and kept it so: Joel's three in a call took 64 to 74 ms to
    their frames, where the seven before it drew in 3 to 17 (2026-12-11). The first of each
    still opens afresh, and so does one after the share has ended and another begun, since what
    was kept between the two may show what the second hides. The shell is started again under
    the share, so its first chords come to what warming kept there, which no opening drew.
    """
    with casts_stood_in(shell, said=False) as stood:
        shell.restart()
        launcher_on_niri.warmed(shell)
        shell.launcher_until(lambda shown: shown.get("kept"))
        on_first = opened_by(shell, "collection", "on")
        home_first = kept_again(shell, "toggle")
        on_again = kept_again(shell, "collection", "on")
        home_again = kept_again(shell, "toggle")
        unshared_and_closed(shell, stood)
        stood.say(said=False)
        read_shared(shell, shared=True)
        shell.launcher_until(lambda shown: shown.get("kept"))
        home_after = opened_by(shell, "toggle")
        on_after = kept_again(shell, "collection", "on")
    firsts = [on_first.get("kept"), home_first.get("kept")]
    assert not any(firsts), f"a first chord under a share was drawn as kept: {firsts}"
    assert on_again.get("kept"), f"On's second chord under the share opened whole: {on_again}"
    assert home_again.get("kept"), f"home's second under the share opened whole: {home_again}"
    afters = [home_after.get("kept"), on_after.get("kept")]
    assert not any(afters), f"a chord under a second share drew what the first kept: {afters}"


def test_a_share_begun_before_a_kept_opening_is_filled_in_fills_it_at_once(
    shell: Shell, capsys: pytest.CaptureFixture[str]
) -> None:
    """A share begun while home or a place is drawn from what was kept fills it in at once.

    A kept opening is filled in once niri has presented its frame, up to half a second after
    it's drawn, so a share begun in between was shown the rows kept from before it, a copy or
    a waiting ask, all that while. Niri is held, so nothing it presents fills it in, and the
    stand-in takes back its word on the casts, as the daemon does when niri's stream drops;
    left to itself, it fills in as the wait for niri gives up, half a second on. The clipboard
    is kept showing a copy, drawn as it opens; once the fill has run, and before niri has
    presented anything of it, the copy's row says it's hidden and its text is gone. The copy
    is forgotten after, so the cases after this one find the history as empty as before. A
    share the shell may have heard only after the wait gave up proves nothing of the fill, so
    it's tried again, up to SHARES_TRIED times.
    """
    copied = "a copy kept before the share"
    hidden = "Text, Hidden While You Share"
    with contextlib.ExitStack() as after:
        after.callback(forget_the_copies)
        # wl-copy stays behind to serve the copy, so it's given nothing to hold open.
        with shell.told(f"heard copy {copied}"):
            shell.as_account(f"printf %s {shlex.quote(copied)} | wl-copy > /dev/null 2>&1")
        shared_after_a_kept_copy(shell, copied, hidden, capsys)


def shared_after_a_kept_copy(
    shell: Shell, copied: str, hidden: str, capsys: pytest.CaptureFixture[str]
) -> None:
    """Share as home, On and the clipboard open kept, the clipboard holding `copied`."""
    with casts_stood_in(shell, said=True) as stood:
        # Each place is opened and closed first, so it's kept whatever ran before this case.
        for place in ("on", "clipboard"):
            kept_unshared(shell, place, copied)
        places = [(("toggle",), "home"), (("collection", "on"), "on")]
        for asked, name in [*places, (("collection", "clipboard"), "clipboard")]:
            late: list[str] = []
            opening, said, drawn, heard = shared_as_kept(shell, stood, asked, copied)
            while heard_too_late(opening, heard):
                fill = opening["fillFrom"]
                late.append(
                    f"heard at most {heard} ms from the chord, filled {fill} ms from the ask"
                )
                # Printed past pytest's capture, so the build's log holds a lost race when a
                # later try passes.
                with capsys.disabled():
                    print(f"{name}'s share was {late[-1]}, on try {len(late)} of {SHARES_TRIED}")
                if len(late) == SHARES_TRIED:
                    break
                unshared_and_closed(shell, stood)
                # The try kept what it drew as it closed, under the share, perhaps hidden, so it's
                # kept again unshared, as the first try found it.
                kept_unshared(shell, name, copied)
                opening, said, drawn, heard = shared_as_kept(shell, stood, asked, copied)
            # Asserted before it's put back, so a failure putting it back hides nothing.
            assert len(late) < SHARES_TRIED, (
                f"{name}'s fill gave up no later than its share could have been heard, on every "
                f"try, as a builder too busy for the case or a fill that ignores shares gives: "
                f"{late}"
            )
            assert opening.get("filledBy") == "share", (
                f"{name} waited out a share heard at most {heard} ms after the chord, after "
                f"{len(late)} lost races {late}: {opening}"
            )
            filled = f"launcher: {name} filled in at once, as niri hasn't said its casts yet"
            assert filled in said, f"{name}'s fill wasn't said:\n{said}"
            if name == "clipboard":
                assert copied not in drawn, f"the kept copy was drawn under the share: {drawn}"
                assert hidden in drawn, f"the fill left the copy's row off the card: {drawn}"
            unshared_and_closed(shell, stood)


def shared_as_kept(
    shell: Shell, stood: CastsStandIn, asked: tuple[str, ...], copied: str
) -> tuple[Json, str, str, int]:
    """Open by the IPC call `asked` as kept, and share while it waits for niri to present it.

    Gives the opening, what the shell said, the texts drawn as the fill left them, and at most
    how many milliseconds after the chord the shell read the screen as shared.
    """
    shell.launcher_until(lambda shown: shown.get("kept"))
    timed = latest(openings(shell))
    since = shell.mark()
    with launcher_on_niri.niri_held():
        # Timed from before the chord, so `heard` bounds how long after the ask the shell heard
        # the share took, and a fill timed later from that ask came after it (heard_too_late).
        chord = time.monotonic()
        shell.as_account(shell.ipc(*asked))
        if asked[-1] == "clipboard":
            # One read, as a wait could outlast the half second the share must beat.
            kept = shell.as_account(shell.ipc("drawnTexts"))
            assert copied in kept, f"the kept clipboard didn't draw the copy: {kept}"
        stood.say(said=False)
        read_shared(shell, shared=True)
        # Timed to the shell reading it shared, so a builder slow enough to lose the race to the
        # fill is told apart from a fill that missed a share heard in time.
        heard = round((time.monotonic() - chord) * 1000)
        shell.launcher_until(lambda shown: shown.get("open") and not shown.get("opening"))
        # Read as the fill leaves it, before niri has presented anything of it.
        drawn = shell.as_account(shell.ipc("drawnTexts"))
    opening = filled_after(shell, timed)
    said = shell.log.read_bytes()[since:].decode(errors="replace")
    return opening, said, drawn, heard


def heard_too_late(opening: Json, heard: int) -> bool:
    """Whether an opening filled as its wait for niri gave up, perhaps before the share was heard.

    Its fill is timed from the ask the shell heard, after the chord, so a share the shell read at
    most `heard` ms after the chord came before the fill when that's the sooner; only otherwise
    could the fill have rightly missed it. No other filler comes of a share heard late.
    """
    fill = opening.get("fillFrom", -1)
    return opening.get("filledBy") == "unpresented" and 0 <= fill <= heard


def test_only_a_fill_that_gave_up_before_its_share_could_be_heard_is_tried_again() -> None:
    """A fill timed after the share was heard, or by anything but the wait, isn't tried again.

    The kept-opening share case retries only what this lets through, and its shell rarely gives
    it a late try to judge, so its bounds are held here.
    """
    # Each opening, with a share heard at most 900 ms after the chord, and whether it's retried.
    wanted: list[tuple[Json, bool]] = [
        ({"filledBy": "unpresented", "fillFrom": 300}, True),
        ({"filledBy": "unpresented", "fillFrom": 900}, True),
        ({"filledBy": "unpresented", "fillFrom": 901}, False),
        ({"filledBy": "unpresented", "fillFrom": -1}, False),
        ({"filledBy": "unpresented"}, False),
        *(
            ({"filledBy": filler, "fillFrom": 300}, False)
            for filler in sorted(FILLERS - {"unpresented"} | {"share", "click"})
        ),
    ]
    judged = [(opening, heard_too_late(opening, 900)) for opening, _ in wanted]
    assert judged == wanted


def kept_unshared(shell: Shell, place: str, copied: str) -> None:
    """Open home or the collection `place` and close it unshared, so it's kept as it stands.

    It waits for home to be kept first, and for a clipboard to draw the copy before it's closed.
    """
    shell.launcher_until(lambda shown: shown.get("kept"))
    shell.as_account(shell.ipc("toggle") if place == "home" else shell.ipc("collection", place))
    shell.launcher_ready()
    if place == "clipboard":
        drawn_until(shell, lambda texts: copied in texts, "drew the copy unshared")
    shell.close_launcher()


def unshared_and_closed(shell: Shell, stood: CastsStandIn) -> None:
    """Close the launcher, then have the stand-in say its casts again, until the shell reads it."""
    shell.as_account(shell.ipc("toggle"))
    shell.launcher_closed()
    stood.say(said=True)
    read_shared(shell, shared=False)


@pytest.mark.parametrize(
    ("way", "keys"),
    # Ids with no space, as a part's `every` is passed as one list split on spaces.
    [
        pytest.param("Ctrl+I", ("ctrl-i",), id="ctrl-i"),
        pytest.param("Space Tab", ("spc", "tab"), id="space-tab"),
        pytest.param("Ctrl+T", ("ctrl-t",), id="ctrl-t"),
    ],
)
def test_a_way_into_a_copy_shown_before_a_share_is_let_go(
    shell: Shell, way: str, keys: tuple[str, ...]
) -> None:
    """Each way into the clipboard left showing a copy goes nowhere once a share begins.

    Copies never says a share began, so the clipboard left before it stays on the way forward
    (Ctrl+I), as the last place (Space Tab) and, once Ctrl+] has left it, on the tags' way back
    (Ctrl+T). Each key lets go of it as it's pressed and says so (Launcher.qml's
    hiddenForgotten, called first by jump, toLastPlace and tagBack), or the copy's place would
    come back on a shared screen as it was left. Its journal line pins the letting go to the
    press: a shell whose share's start emptied the ways back (Asks' untold, not loaded here)
    would say let go too, but forget nothing as the key is pressed. The copy is forgotten
    after, so the cases after this one find the history as empty as before.
    """
    copied = "a copy shown before the share"
    with contextlib.ExitStack() as after:
        after.callback(forget_the_copies)
        # wl-copy stays behind to serve the copy, so it's given nothing to hold open.
        with shell.told(f"heard copy {copied}"):
            shell.as_account(f"printf %s {shlex.quote(copied)} | wl-copy > /dev/null 2>&1")
        stood = after.enter_context(casts_stood_in(shell, said=True))
        shell.launcher_until(lambda shown: not shown["open"])
        shell.as_account(shell.ipc("toggle"))
        shell.launcher_ready()
        shell.type_in("clipboard", selecting="Clipboard")
        shell.step_in()
        drawn_until(shell, lambda texts: copied in texts, "drew the copy unshared")
        home = len(shell.showing()["held"]) - 1
        shell.normal()
        # Into the copy's acts, which leaves the clipboard on the tags' way back, then home by
        # the jumps, which leaves it ahead and as the last place.
        shell.send_key("ctrl-bracketright")
        shell.launcher_until(lambda shown: len(shown["held"]) == home + 2)
        shell.send_key("ctrl-o")
        shell.launcher_until(lambda shown: len(shown["held"]) == home + 1)
        shell.send_key("ctrl-o")
        shell.launcher_until(lambda shown: len(shown["held"]) == home)
        stood.say(said=False)
        read_shared(shell, shared=True)
        shell.normal()
        since = shell.mark()
        for key in keys:
            shell.send_key(key)
        shell.launcher_until(
            lambda shown: (
                len(shown["held"]) != home
                or "let go, as the screen may be shared" in str(shown["saying"])
            )
        )
        shown = shell.showing()
        assert len(shown["held"]) == home, f"{way} went back into {shown['path']} shared"
        forgot_at_the_press(shell, since)
        shell.close_launcher()


def forgot_at_the_press(shell: Shell, since: int) -> None:
    """Wait until the shell's journal says, after the mark, that a key let ways back go."""
    deadline = time.monotonic() + launcher_on_niri.WAITING.total_seconds()
    forgot = re.compile(r"launcher: let go of [1-9][0-9]* ways back, as the screen may be shared")
    while not forgot.search(said := shell.log.read_bytes()[since:].decode(errors="replace")):
        assert time.monotonic() < deadline, f"the press forgot no way back:\n{said[-2000:]}"
        time.sleep(launcher_on_niri.POLL)


def opened_by(shell: Shell, *asked: str) -> Json:
    """Open the launcher by the IPC call `asked`, and give that opening as it was timed."""
    timed = latest(openings(shell))
    shell.as_account(shell.ipc(*asked))
    shell.launcher_ready()
    each: list[Json] = []

    def timed_after(_: Json) -> bool:
        each[:] = openings(shell)
        return latest(each) > timed

    shell.launcher_until(timed_after)
    return each[-1]


def test_a_first_letter_after_a_restart_is_drawn_on_the_rows_it_lets_go(shell: Shell) -> None:
    """The first letter after a restart, listing home afresh, builds no row, as home's are let go.

    A view lets go of the rows a change removed only after it has made those the change put
    in, so a letter listing everything afresh, with no row yet let go, as on a shell's first
    key, built every row it drew: Joel's "m" built 8 in 15 ms of laying (2026-11-11). Home
    draws a card of rows and so does the letter, so the letter can draw on home's.
    """
    shell.restart()
    opened_from_kept(shell)
    before = json.loads(shell.as_account(shell.ipc("made")))
    shell.send_chars("c")
    shell.launcher_until(lambda shown: shown["typed"] == "c")
    settled(shell)
    after = json.loads(shell.as_account(shell.ipc("made")))
    built = int(after["built"]) - int(before["built"])
    drawn = int(after["drawn"]) - int(before["drawn"])
    assert built == 0, f"the letter built {built} of the {drawn} rows it drew"


def test_a_first_search_after_a_restart_makes_no_spots_on_its_key(shell: Shell) -> None:
    """Opened as the shell starts, before its spots are made, no key makes them.

    The first search of three letters made every spot when none were made yet: the first "bat"
    of a shell's life spent 82 ms making them, every later one 0 to 1 (Y2YBTS's lab,
    2026-11-11). Now they're made after the opening's frames, in slices.
    """
    since = shell.mark()
    shell.restart()
    shell.as_account(shell.ipc("toggle"))
    shell.launcher_ready()
    said, _ = shell.said_since(since)
    assert not any(line.startswith(SPOTS_MADE_SHUT[0]) for line in said), (
        f"the spots were made before the launcher opened, so nothing's tried: {said}"
    )
    shell.type_in("bat")
    shell.reported("spots made after frames in ", lambda _: True, since)
    said, _ = shell.said_since(since)
    assert "spots made on a key" not in said, f"a key made the spots: {said}"


def test_a_restart_after_a_switch_starts_from_files_compiled_before_it(shell: Shell) -> None:
    """A switch compiles the shell's files before it restarts the shell, which compiles none.

    A switch changing Launcher.qml threw away what Qt had compiled of nearly every file, so the
    new shell compiled them all before it listened, 1.9 s from the old one's stop (2026-11-12).
    Here everything compiled is forgotten while the shell runs, as such a switch leaves it, and
    the account's own activation step runs beside it before the restart.
    """
    cache = Path.home() / ".cache" / "quickshell" / "qmlcache"
    # Qt names each file's compiled form by its address as Quickshell gives it.
    named = {}
    for path in shell.folder.rglob("*"):
        file = str(path.relative_to(shell.folder))
        address = f"qs:@/qs/{file}".encode()
        named[hashlib.sha1(address, usedforsecurity=False).hexdigest()] = file
    shutil.rmtree(cache, ignore_errors=True)
    step = shlex.split(os.environ["QUICKSHELL_STARTS_WARM"])
    assert step[:1] == ["run"], f"the activation's step runs nothing: {step}"
    subprocess.run(step[1:], check=True, timeout=launcher_on_niri.STARTING.total_seconds())
    held = {path.name: path.stat().st_mtime_ns for path in cache.glob("*")}
    shell.restart()
    shell.launcher_until(lambda shown: shown.get("kept"))
    compiled = sorted(
        named.get(path.stem, path.name)
        for path in cache.glob("*")
        if held.get(path.name) != path.stat().st_mtime_ns
    )
    assert not compiled, (
        f"the restarted shell compiled {len(compiled)} files as it started, with {len(held)}"
        f" compiled before it: {compiled[:20]}"
    )


def made_by_others(shell: Shell, place: str) -> dict[str, int]:
    """Open into the place by its chord, and give the rows each other source made meanwhile.

    A try a closing's spots landed in counts nothing of the opening's rows, so it's closed, its
    own spots and home kept again waited for, and made again, since with home not yet kept the
    chord opens the place whole rather than from what was kept; the rows are the last try's.
    The last try waits for nothing after its closing, since no try follows it.
    """
    for tries in range(1, REOPENINGS_TRIED + 1):
        began = shell.mark()
        before = json.loads(shell.as_account(shell.ipc("made")))["rows"]
        shell.as_account(shell.ipc("collection", place))
        shell.launcher_ready()
        after = json.loads(shell.as_account(shell.ipc("made")))["rows"]
        said, _ = shell.said_since(began)
        if not any(line.startswith(SPOTS_MADE) for line in said):
            break
        closing = shell.mark()
        shell.close_launcher()
        shell.reported(SPOTS_MADE_SHUT[0], lambda _: True, closing)
        if tries < REOPENINGS_TRIED:
            shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
    else:
        pytest.fail(f"a closing's spots were made as each of {REOPENINGS_TRIED} tries opened")
    return {
        name: rows - before.get(name, 0)
        for name, rows in after.items()
        if name != place and rows > before.get(name, 0)
    }


def searched_into(shell: Shell, place: str) -> int:
    """Open into the place by its chord once, and give how many searches it ran."""
    searched = launcher_on_niri.searched(shell)
    shell.as_account(shell.ipc("collection", place))
    shell.launcher_ready()
    return launcher_on_niri.searched(shell) - searched


def working_spent(opening: Json) -> None:
    """Check an opening's record says what its thread and the collector spent of its working.

    So a slow one's asking says whether it ran, waited for a CPU or slept: Joel's into Now asked
    15 to 22 ms, six of 19 over 50 to the frame with nothing said of why (2026-11-21). Its thread
    can't run and wait longer than the working it was read over, as clocks left from another
    opening would.
    """
    thread = cast("Json", opening.get("thread") or {})
    ran = thread.get("ran", 0)
    waited = thread.get("waited")
    unsaid = "its thread's working went unsaid, or the builder's kernel keeps no schedstat"
    assert isinstance(ran, int | float), f"{unsaid}: {opening}"
    assert ran > 0, f"{unsaid}: {opening}"
    assert isinstance(waited, int | float), f"{unsaid}: {opening}"
    assert ran + waited <= cast("float", opening["worked"]) + 1, (
        f"its thread spent more than its working, so not this opening's: {opening}"
    )
    collecting = opening.get("collecting")
    assert isinstance(collecting, int), f"the collector's part went unsaid: {opening}"


def test_a_place_its_chord_opened_is_drawn_as_it_stood(shell: Shell) -> None:
    """Its chord pressed again, a place is drawn from what was kept, there, with nothing made.

    A chord opened its place whole every time, 203 to 597 ms to its frame, while home drew from
    what was kept in 27 to 56 (Joel, 2026-11-10, 20:39 to 20:43).
    """
    shell.as_account(shell.ipc("collection", "on"))
    shell.launcher_ready()
    left = settled(shell)
    there = shell.showing()["path"]
    shell.close_launcher()
    shell.launcher_until(lambda shown: shown.get("kept"))
    timed = latest(openings(shell))
    since = shell.mark()
    shell.as_account(shell.ipc("collection", "on"))
    opening = filled_after(shell, timed)
    assert opening.get("into") == "on", f"the opening didn't say its chord: {opening}"
    working_spent(opening)
    # Its rows, its card and its hold are lapped apart from the ask, since an opening into a
    # place asked 13 to 18 ms where home asked 1 to 3 (Joel's journal, 2026-11-24). The card's
    # changes are lapped one by one, as two openings spent up to 1,153 ms in them unnamed.
    card = {f"kept card's {part}" for part in ("steps", "clearing", "rows", "choice", "height")}
    laps = {"asking", "kept rows", "kept card", "letting go"} | card
    assert laps <= set(cast("dict[str, float]", opening.get("parts", {}))), (
        f"the kept opening's laps went unsaid: {opening.get('parts')}"
    )
    took = [line for line in said_of_chords(shell, since).splitlines() if "opening took" in line]
    assert took, "the opening said nothing of its time"
    assert "; its thread ran " in took[-1], f"the opening's line didn't say its thread: {took[-1]}"
    assert " of its working, waited " in took[-1], f"its thread's working went unsaid: {took[-1]}"
    drew = DRAWING_SPLIT.search(took[-1])
    assert drew, f"the opening's line didn't say its drawing apart: {took[-1]}"
    drawing, syncing, rendering, heard = (int(part) for part in drew.groups())
    assert abs(syncing + rendering + heard - drawing) <= DRAWING_ROUNDED_MS, (
        f"{drawing} ms drawing, said as {syncing} syncing, {rendering} rendering"
        f" and {heard} before the shell heard it"
    )
    assert opening["shown"]["keys"] == left["keys"], f"kept, the rows moved: {left} to {opening}"
    assert opening["rows"] == 0, f"the kept opening made rows before its frame: {opening}"
    # A plain place's fill joins and searches in a slice of its own after its frame, as home's
    # does: inside `open` they ran 4 to 10 ms of the one turn the fill is, a turn that held
    # Joel's thread 13 to 27 ms in 14 openings past 30 ms in one evening (2026-12-11).
    assert opening.get("fillJoined") == 0, f"the place's fill joined inside `open`: {opening}"
    assert opening.get("filledFoundBy") == "slice", f"no slice searched the place: {opening}"
    filled = cast("Json", opening["filled"])
    assert filled["keys"] == left["keys"], f"searched again, the place's rows moved: {opening}"
    # The fill sets the steps its chord drew once. The opening emptied them and the place set
    # them again, so every binding that reads them ran out to home and back: 8 ms of the longest
    # stall in 38 of Joel's 61 openings into a kept place (2026-12-03 to 04).
    stepped = opening.get("fillStepped")
    assert stepped == 1, f"the kept place's fill set its steps {stepped} times: {opening}"
    assert shell.showing()["path"] == there, "filled in, it left the place its chord opened"


def copy_heard(shell: Shell, copied: str) -> None:
    """Copy `copied` and wait until the shell has heard it."""
    # wl-copy stays behind to serve the copy, so it's given nothing to hold open.
    with shell.told(f"heard copy {copied}"):
        shell.as_account(f"printf %s {shlex.quote(copied)} | wl-copy > /dev/null 2>&1")


def kept_before_a_copy(shell: Shell, copied: str) -> int:
    """Keep the clipboard, shut, then copy `copied`, which its kept rows lack; give its opening."""
    shell.as_account(shell.ipc("collection", "clipboard"))
    shell.launcher_ready()
    shell.close_launcher()
    shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
    copy_heard(shell, copied)
    return latest(openings(shell))


def chorded_again(shell: Shell) -> Json:
    """Shut the launcher and chord into the clipboard again, giving that opening, filled in."""
    shell.close_launcher()
    shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
    timed = latest(openings(shell))
    shell.as_account(shell.ipc("collection", "clipboard"))
    opening = filled_after(shell, timed)
    shell.close_launcher()
    return opening


@contextlib.contextmanager
def left_to_a_held_slice(shell: Shell) -> Iterator[None]:
    """Chord into the kept clipboard with the slice that searches it held until this ends.

    What's done inside comes before that slice on any builder, as the launcher's holdFind
    holds it back until it's let go, and no pace of a builder's could be told to.
    """
    answered = shell.as_account(shell.ipc("holdFind", "true")).strip()
    try:
        assert answered == "held", f"the launcher didn't hold its fill's find: {answered}"
        shell.as_account(shell.ipc("collection", "clipboard"))
        shell.launcher_until(lambda shown: shown["open"] and shown["keys"] and shown["finding"])
        yield
    finally:
        shell.as_account(shell.ipc("holdFind", "false"))


def woken_after(shell: Shell, timed: int) -> Json:
    """Give the opening after the one numbered once its sources have all woken."""
    each: list[Json] = []

    def woken(_: Json) -> bool:
        each[:] = openings(shell)
        return latest(each) > timed and "slices" in each[-1]

    shell.launcher_until(woken)
    return each[-1]


def journal_says(shell: Shell, since: int, wanted: str) -> None:
    """Wait until the shell's journal holds `wanted` after the mark."""
    deadline = time.monotonic() + launcher_on_niri.WAITING.total_seconds()
    while wanted not in (said := launcher_on_niri.logged_since(shell, since)):
        assert time.monotonic() < deadline, f"the journal never said {wanted}:\n{said[-2000:]}"
        time.sleep(launcher_on_niri.POLL)


def test_a_place_searched_after_its_frame_is_kept_as_it_was_searched(shell: Shell) -> None:
    """A place's chord draws it as the slice after its last fill's frame searched it.

    The fill keeps the place as its chord drew it, before the slice searches it, so kept only
    then, a copy made while it was shut would be drawn by no later chord's first frame.
    """
    copied = "a copy made while it was shut"
    with contextlib.ExitStack() as after:
        after.callback(forget_the_copies)
        timed = kept_before_a_copy(shell, copied)
        shell.as_account(shell.ipc("collection", "clipboard"))
        found = filled_after(shell, timed)
        drawn_until(shell, lambda texts: copied in texts, "drew the copy made while it was shut")
        left = settled(shell)
        opening = chorded_again(shell)
    assert found.get("filledFoundBy") == "slice", f"no slice found the copy: {found}"
    assert opening["shown"]["keys"] == left["keys"], (
        f"its chord drew the place as kept before its last search: {left} to {opening}"
    )


def test_a_places_slice_held_and_let_go_searches_the_place_then(shell: Shell) -> None:
    """Held and met by nothing, the slice that searches a place searches it once it's let go.

    The three cases after this one lean on the hold. Held, the place stays unsearched, and
    let go, the slice is the one that finds the copy made while the clipboard was shut, with
    the sources woken behind it, so the hold loses no slice.
    """
    copied = "a copy made before a slice was held"
    with contextlib.ExitStack() as after:
        after.callback(forget_the_copies)
        timed = kept_before_a_copy(shell, copied)
        with left_to_a_held_slice(shell):
            held = shell.showing()["finding"]
        found = filled_after(shell, timed)
        woke = woken_after(shell, timed)
        shell.close_launcher()
    assert held, "the place was searched while its slice was held"
    assert found.get("filledFoundBy") == "slice", f"let go, no slice found the copy: {found}"
    assert woke.get("foundBy") == "slice", f"the sources never woke behind the slice: {woke}"


def test_a_key_met_before_a_places_slice_searches_the_place_first(shell: Shell) -> None:
    """A key pressed before the slice that searches a place searches it first, kept so.

    Until that slice the card shows the place as its chord drew it, so a key acting on those
    rows would act on the opening before's. The slice is held, so only the key can have found
    the copy made while it was shut, and Down lands on the copy below it, where a move made
    before the search would have landed among the rows kept. The sources wake behind the
    key's find, and the next chord draws the place as the key found it.
    """
    earlier = "a copy kept before the key's"
    copied = "a copy made before a key"
    with contextlib.ExitStack() as after:
        after.callback(forget_the_copies)
        copy_heard(shell, earlier)
        timed = kept_before_a_copy(shell, copied)
        with left_to_a_held_slice(shell):
            shell.send_key("down")
            found = filled_after(shell, timed)
            drawn = shell.as_account(shell.ipc("drawnTexts"))
            woke = woken_after(shell, timed)
        left = settled(shell)
        opening = chorded_again(shell)
    assert found.get("filledFoundBy") == "key", f"the key didn't search the place: {found}"
    assert woke.get("foundBy") == "key", f"the sources never woke behind the key: {woke}"
    assert copied in drawn, f"the key moved among rows that weren't searched: {drawn}"
    assert left["keys"][left["at"]] == f"copy:{earlier}", (
        f"the key moved before the place was searched: {left}"
    )
    assert opening["shown"]["keys"] == left["keys"], (
        f"its chord drew the place as kept before the key searched it: {left} to {opening}"
    )


def test_a_share_met_before_a_places_slice_hides_its_copy_at_once(shell: Shell) -> None:
    """A share begun before the slice that searches the clipboard takes its kept copy off.

    The card shows the copy as its chord drew it, unshared, until that slice. The slice is
    held, so only the share's own search can have hidden the copy, and it's said in the
    journal as home's is, with the sources woken behind it.
    """
    copied = "a copy kept before a share met late"
    hidden = "Text, Hidden While You Share"
    with contextlib.ExitStack() as after:
        after.callback(forget_the_copies)
        copy_heard(shell, copied)
        with casts_stood_in(shell, said=True) as stood:
            kept_unshared(shell, "clipboard", copied)
            shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
            timed = latest(openings(shell))
            since = shell.mark()
            with left_to_a_held_slice(shell):
                stood.say(said=False)
                read_shared(shell, shared=True)
                found = filled_after(shell, timed)
                drawn = shell.as_account(shell.ipc("drawnTexts"))
                woke = woken_after(shell, timed)
            journal_says(shell, since, "launcher: the place found at once, as")
            unshared_and_closed(shell, stood)
    assert found.get("filledFoundBy") == "share", f"the share didn't search the place: {found}"
    assert woke.get("foundBy") == "share", f"the sources never woke behind the share: {woke}"
    assert copied not in drawn, f"the kept copy stayed drawn under the share: {drawn}"
    assert hidden in drawn, f"the share's search left the copy's row off the card: {drawn}"


def test_a_walk_met_before_a_places_slice_leaves_the_place_as_it_was_kept(shell: Shell) -> None:
    """A walk a source begins before the slice that searches a place searches none of it.

    A walk holds one step, as deep as the place's own, so the slice searched where the walk
    went and kept that under the place's chord. The slice is held, so only the walk can have
    ended the wait, as the opening says once its sources have woken, and the next chord draws
    the clipboard as it was kept.
    """
    shell.as_account(shell.ipc("collection", "clipboard"))
    shell.launcher_ready()
    left = settled(shell)
    shell.close_launcher()
    shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
    timed = latest(openings(shell))
    with left_to_a_held_slice(shell):
        shell.as_account(f"qs -p {shell.folder} ipc call walks-itself walk")
        shell.launcher_until(lambda shown: shown["path"][-1:] == [WALKED])
    # Read once the slice is let go: a walk that didn't end the wait leaves it the slice's.
    woke = woken_after(shell, timed)
    opening = chorded_again(shell)
    assert woke.get("foundBy") == "walk", f"the walk didn't end the wait for the slice: {woke}"
    assert opening["shown"]["keys"] == left["keys"], (
        f"the place was kept as where a walk went: {left} to {opening}"
    )


def test_an_ask_to_open_with_is_drawn_from_what_was_kept_asking_its_own(shell: Shell) -> None:
    """The portal's next ask what to open a file with is drawn as kept, saying what it asks.

    Every ask opened Open With whole, its own rows made again: Joel's three took 51 to 104 ms to
    the screen, 32 to 37 of it settling (2026-11-17, 08:4x). Kept, the place's step holds the
    last ask's words, so the first frame must say the new file's. The second ask offers its
    apps the other way round, the last picked first, so rows kept from the first can't pass.

    The file is asked as a link with a mark and a line's end past it. The ask names it by one
    walk kept apart (modules/open-with/Asked.js), which cuts at the mark; the patterns the ask
    once held itself read a mark only to its line's end, so, put back, they'd name what comes
    last, and a program's run of slashes would again cost the square of its length.
    """
    with choosers_listening(shell) as listening:
        timed = open_with_kept(shell, listening)
        asked_to_open_with(shell, listening[1], GODWIT_MARKED, FOOT_CLIENT_LAST)
        shell.launcher_until(lambda _: latest(openings(shell)) > timed)
        first = openings(shell)[-1]
        assert first.get("kept"), f"the ask opened Open With whole: {first}"
        opening = filled_after(shell, timed)
        assert opening.get("into") == "openWith", f"the opening didn't say its place: {opening}"
        asked = opening["shown"].get("ask")
        assert asked == "open godwit.txt with?", f"its first frame asked {asked!r}: {opening}"
        drawn, filled = opening["shown"]["keys"], opening["filled"]["keys"]
        assert drawn == filled, f"kept, it drew {drawn}, then filled in {filled}"
        assert drawn[0] == "open-with:footclient", f"it drew the last ask's rows: {drawn}"
        shell.close_launcher()
        assert answered(listening[1]) == b"\n", "closing on the ask didn't refuse it"


def test_an_ask_drawn_from_what_was_kept_and_shut_before_its_fill_is_refused(
    shell: Shell,
) -> None:
    """Shut while drawn from what was kept, before its fill, the ask is answered with none.

    A kept opening isn't open until it's filled in, so a chooser that heard only the launcher
    closing was never told, and the program and every later ask waited. Niri is held, so no
    frame comes and nothing fills it in.
    """
    with choosers_listening(shell) as listening:
        open_with_kept(shell, listening)
        with launcher_on_niri.niri_held():
            asked_to_open_with(shell, listening[1], "/home/whimbrel/godwit.txt", FOOT_CLIENT_LAST)
            shell.launcher_until(lambda shown: shown.get("opening"))
            told("toggle")
            shell.launcher_until(lambda shown: not shown.get("opening"))
            assert answered(listening[1]) == b"\n", "the ask shut unfilled wasn't refused"


def test_an_ask_withdrawn_before_its_fill_shuts_what_was_drawn_for_it(shell: Shell) -> None:
    """Withdrawn while drawn from what was kept, before its fill, the ask's opening shuts.

    Shutting it said only that the launcher wasn't open, which a kept opening isn't yet, so it
    stood and was filled in on an ask no one waited on. Niri is held, so nothing fills it in.
    """
    with choosers_listening(shell) as listening:
        open_with_kept(shell, listening)
        with launcher_on_niri.niri_held():
            asked_to_open_with(shell, listening[1], "/home/whimbrel/godwit.txt", FOOT_CLIENT_LAST)
            shell.launcher_until(lambda shown: shown.get("opening"))
            withdrawn(shell, listening[1])
            shell.launcher_until(lambda shown: not shown.get("opening"))
        shell.launcher_until(lambda shown: not shown["open"])


# The apps the chooser offers: foot's two, and the same the other way round with the second
# picked last time, which Open With lists first.
FOOT_FIRST = ("foot;footclient", "")
FOOT_CLIENT_LAST = ("footclient;foot", "footclient")

# A file asked as a link, a mark after its name and a line's end (U+2028) after the mark.
GODWIT_MARKED = "file:///home/whimbrel/godwit.txt#\u2028/whimbrel"


@contextlib.contextmanager
def choosers_listening(shell: Shell) -> Iterator[list[Path]]:
    """Listen on two of the chooser's sockets, as it does, so each answer has somewhere to go.

    Each ask left on them is withdrawn as they close, so none waits ahead of a later case's.
    """
    folder = Path(os.environ["XDG_RUNTIME_DIR"]) / "open-with"
    folder.mkdir(exist_ok=True)
    paths = [folder / f"{number}.sock" for number in (1, 2)]
    listening = [socket.socket(socket.AF_UNIX) for _ in paths]
    try:
        for path, each in zip(paths, listening, strict=True):
            each.bind(str(path))
            each.listen()
            each.settimeout(launcher_on_niri.WAITING.total_seconds())
            CHOOSERS[path] = each
        yield paths
    finally:
        for path, each in zip(paths, listening, strict=True):
            withdrawn(shell, path)
            CHOOSERS.pop(path, None)
            each.close()
            path.unlink(missing_ok=True)


# Each socket listening, by its path, while choosers_listening holds it.
CHOOSERS: dict[Path, socket.socket] = {}


def answered(reply: Path) -> bytes:
    """Give what the launcher said on a chooser's socket: the app picked or none, and a newline."""
    taken, _ = CHOOSERS[reply].accept()
    with taken:
        return taken.recv(256)


def open_with_kept(shell: Shell, listening: list[Path]) -> int:
    """Ask once and close on it, refused, so Open With is kept; give that opening's number."""
    asked_to_open_with(shell, listening[0], "/home/whimbrel/kiln.txt", FOOT_FIRST)
    shell.launcher_ready()
    shell.launcher_until(lambda shown: bool(shown["rows"]))
    shell.close_launcher()
    assert answered(listening[0]) == b"\n", "closing on the first ask didn't refuse it"
    shell.launcher_until(lambda shown: shown.get("kept"))
    return latest(openings(shell))


def withdrawn(shell: Shell, reply: Path) -> None:
    """Withdraw an ask, as the chooser does once the program gives up."""
    words = ["qs", "-p", str(shell.folder), "ipc", "call", "open-with", "withdraw"]
    shell.as_account(shlex.join([*words, str(reply)]))


def asked_to_open_with(shell: Shell, reply: Path, what: str, apps: tuple[str, str]) -> None:
    """Ask what to open a file with, as the portal's chooser does, offering apps and the last."""
    offered, last = apps
    words = ["qs", "-p", str(shell.folder), "ipc", "call", "open-with", "ask"]
    shell.as_account(shlex.join([*words, str(reply), what, "file", last, offered]))


def test_a_place_its_chord_opened_weighs_its_keys_once_before_its_frame(shell: Shell) -> None:
    """Closed by :q and its chord pressed again, a place weighs its rows' keys once, not twice.

    Shut in normal, a reopening weighed Windows' keys for normal as its kept rows landed, then
    again for the find as it took the keys, 5 and 4 ms of its opening over 40 windows on a
    builder (ZINAWZ, 2026-11-11).
    """
    opening = windows_reopened(shell)
    weighings = cast("int | None", opening.get("weighings"))
    assert weighings is not None, f"the opening didn't say how often it weighed: {opening}"
    assert weighings <= 1, f"the kept opening weighed its keys {weighings} times: {opening}"


def windows_reopened(shell: Shell) -> Json:
    """Open Windows by its chord, close it, and give its next opening, from what it kept."""
    opened = [shell.opened(f"Reopened {at}") for at in range(WINDOWS_WEIGHED)]
    try:
        shell.as_account(shell.ipc("collection", "windows"))
        shell.launcher_ready()
        shell.launcher_until(lambda shown: len(shown["rows"]) >= WINDOWS_WEIGHED - 1)
        settled(shell)
        shell.close_launcher()
        shell.launcher_until(lambda shown: shown.get("kept"))
        timed = latest(openings(shell))
        shell.as_account(shell.ipc("collection", "windows"))
        return filled_after(shell, timed)
    finally:
        for window in opened:
            shell.close(window)


def test_a_place_shown_before_draws_no_words_to_measure_its_head(shell: Shell) -> None:
    """A place's head drawn before is measured from what was kept, not drawn again to be.

    Each kept opening drew its head's words in a Text to measure them, three or four, and
    worked out its path six times, about 3 ms of Windows' opening over 40 windows on a builder
    (ZINAWZ, 2026-11-11).
    """
    opening = windows_reopened(shell)
    measured = cast("int | None", opening.get("measured"))
    assert measured == 0, f"the kept opening drew {measured} words to measure: {opening}"


def test_a_kept_opening_tells_only_its_own_rows_where_they_stand(shell: Shell) -> None:
    """A kept opening tells its rows their place once they're drawn, not home's before they go.

    Told as the rows were set, the place reached home's rows still drawn, each saying its
    kind again just before it gave way, about 3 ms of Windows' opening over 40 windows on a
    builder (ZINAWZ, 2026-11-11).
    """
    opening = windows_reopened(shell)
    told = cast("int | None", opening.get("toldEarly"))
    assert told == 0, f"the kept opening told rows about to go {told} times: {opening}"


def test_a_kept_opening_tells_its_rows_their_place_before_laying_them(shell: Shell) -> None:
    """A kept opening's rows are laid out once, already wearing their place.

    Told once laid out, each row said its glyph, hue and kind again, and was laid out a
    second time: offscreen, 11 rows given a new place after laying cost 3.3 ms against 2.5
    told before, and Joel's step into Chrome showed for 24 ms, 12 of them unnamed
    (2026-11-14).
    """
    opening = windows_reopened(shell)
    told = cast("int | None", opening.get("toldLate"))
    assert told == 0, f"the kept opening told rows laid out {told} times: {opening}"


def test_a_kept_opening_says_it_is_open_from_its_first_frame(shell: Shell) -> None:
    """A kept opening's mark reads open from its first frame, written without holding it.

    The mark said open only at the fill, which waits for niri to present the first frame or
    half a second, so for that long a switch waiting on it read closed with the card on the
    screen and could restart the shell under it (Y2YBTS, 2026-11-11). Written blocking at the
    first frame, it held the fill 3 to 121 ms on a loaded builder instead.
    """
    opening = opened_from_kept(shell)
    marked = cast("int", opening.get("marked", -1))
    assert 0 <= marked <= cast("int", opening["took"]), f"not marked open by its frame: {opening}"
    blocked = cast("int", opening.get("blocked", -1))
    assert blocked == 0, f"the opening waited on {blocked} writes of its mark: {opening}"


def test_an_open_mark_it_cannot_write_is_said_once(shell: Shell) -> None:
    """An open mark the shell can't write is said once, though each opening and closing fails.

    Its readers go on reading the last word written, so without it nothing would say why a
    switch waited on the launcher, or didn't (Y2YBTS, 2026-11-11). A folder in its place
    refuses every write.
    """
    mark = Path(os.environ["XDG_RUNTIME_DIR"]) / "quickshell-launcher"
    began = shell.mark()
    mark.unlink(missing_ok=True)
    mark.mkdir()
    try:
        for _ in range(2):
            shell.as_account(shell.ipc("collection", "windows"))
            shell.launcher_ready()
            shell.close_launcher()
    finally:
        mark.rmdir()
    with shell.log.open("rb") as log:
        log.seek(began)
        said = log.read().decode(errors="replace").count(MARK_UNWRITTEN)
    assert said == 1, f"an unwritten mark was said {said} times over two openings"


def weighed_reopening(shell: Shell, shown: Callable[[Json], bool]) -> int:
    """Reopen Windows by its chord from what it kept, and give how many rows its foot weighed."""
    before = cast("int", shell.showing()["weighed"])
    timed = latest(openings(shell))
    shell.as_account(shell.ipc("collection", "windows"))
    filled_after(shell, timed)
    shell.launcher_until(shown)
    settled(shell)
    weighed = cast("int", shell.showing()["weighed"]) - before
    shell.close_launcher()
    shell.launcher_until(lambda now: now.get("kept"))
    return weighed


def test_a_kept_place_shown_again_weighs_only_the_row_that_changed(shell: Shell) -> None:
    """Reopened from what it kept, a place weighs none of its rows' keys but one that changed.

    Going home and back weighed every one of Windows' rows again on each kept opening, 3.5 to
    4.8 ms of it over 40 windows on a builder (ZINAWZ, 2026-11-11). A window retitled while
    the launcher is shut is another row, so its keys are weighed again, and only its.
    """
    retitling = Path(os.environ["XDG_RUNTIME_DIR"]) / "reweighing"
    go = retitling.with_suffix(".go")
    # foot takes its title from what runs in it, once the test says to.
    retitling.write_text(
        f"while [ ! -e {go} ]; do sleep 0.1; done\nprintf '\\033]2;{RETITLED}\\007'\nsleep 3600\n"
    )
    # Opened first, as Windows leaves out the window that has the focus.
    opened = [shell.opened("Gannet", running=f"sh {retitling}")]
    opened.extend(shell.opened(f"Reweighed {at}") for at in range(WINDOWS_WEIGHED))
    try:
        shell.as_account(shell.ipc("collection", "windows"))
        shell.launcher_ready()
        shell.launcher_until(lambda shown: "Gannet" in shown["rows"])
        settled(shell)
        shell.close_launcher()
        shell.launcher_until(lambda shown: shown.get("kept"))
        again = weighed_reopening(shell, lambda shown: "Gannet" in shown["rows"])
        go.touch()
        changed = weighed_reopening(shell, lambda shown: RETITLED in shown["rows"])
    finally:
        for window in opened:
            shell.close(window)
        go.unlink(missing_ok=True)
    assert again == 0, f"Windows shown again weighed {again} rows' keys"
    assert changed == 1, f"Windows with one window retitled weighed {changed} rows' keys"


def test_a_place_kept_over_one_window_is_drawn_as_kept_over_another(shell: Shell) -> None:
    """Kept over one window, a place whose rows follow none is drawn as kept over another's.

    A place was drawn as kept only over a window of the app it was kept over, though only
    Shortcuts' rows follow the window's keys and Windows' the window itself, so a chord pressed
    over any other program's window made its place whole.
    """
    shell.as_account(shell.ipc("collection", "on"))
    shell.launcher_ready()
    left = settled(shell)
    shell.close_launcher()
    window = shell.opened("Plover Notes", app="plover")
    try:
        # The span measured, for the window's focus to reach the shut shell, not a wait for an end.
        time.sleep(SETTLING_S)
        shell.launcher_until(lambda shown: shown.get("kept"))
        timed = latest(openings(shell))
        shell.as_account(shell.ipc("collection", "on"))
        opening = filled_after(shell, timed)
        assert opening["shown"]["keys"] == left["keys"], f"kept, the rows moved: {opening}"
    finally:
        shell.close(window)


def into_shortcuts(shell: Shell) -> tuple[Json, list[str]]:
    """Open into Shortcuts by its chord over the window focused, and give the opening and its path.

    The path says whose keys it opened on, so a focus the shut shell hadn't heard reads as that.
    """
    # The span measured, for the window's focus to reach the shut shell, not a wait for an end.
    time.sleep(SETTLING_S)
    shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
    timed = latest(openings(shell))
    shell.as_account(shell.ipc("collection", "shortcuts"))
    shell.launcher_ready()
    each: list[Json] = []

    def timed_after(_: Json) -> bool:
        each[:] = openings(shell)
        return latest(each) > timed

    shell.launcher_until(timed_after)
    settled(shell)
    path = cast("list[str]", shell.showing()["path"])
    shell.close_launcher()
    return each[-1], path


def test_shortcuts_gone_back_over_a_window_it_was_kept_over_is_drawn_as_kept(shell: Shell) -> None:
    """Shortcuts, kept over a terminal and then over another program, draws as kept over the first.

    Its rows follow the keys of the window under it, and it was kept once, as it last opened: so
    pressed over a terminal, another program and the terminal again it opened whole each time,
    60 ms to its frame on Joel's against 12 drawn as kept (2026-12-09). The window focused is
    the one the launcher opens over, and the path says whose keys it opened on. Over the
    other program, whose keys are the desktop's alone, it may be drawn as kept too, since
    it's kept ahead over the bare desktop as the shell warms; the case that starts a shell
    of its own holds that.
    """
    terminal = shell.opened("Curlew Notes", app="kitty")
    other: Json | None = None
    try:
        _, on_terminal = into_shortcuts(shell)
        other = shell.opened("Whimbrel Notes", app="plover")
        _, on_other = into_shortcuts(shell)
        assert on_other != on_terminal, (
            f"over another program it opened where the terminal's had, {on_other}, so the two"
            " windows' keys aren't told apart and going back shows nothing"
        )
        shell.close(other)
        other = None
        shell.as_account(f"niri msg action focus-window --id {terminal['id']}")
        again, back = into_shortcuts(shell)
        assert back == on_terminal, f"back over the terminal it opened on {back}, not {on_terminal}"
        assert again.get("kept"), (
            f"gone back over the terminal, Shortcuts was made whole: {again}\n{shell.tail()}"
        )
        drawn, filled = kept_as_filled(shell)
        assert drawn == filled, f"gone back over the terminal it drew {drawn}, then {filled}"
    finally:
        if other is not None:
            shell.close(other)
        shell.close(terminal)


def kept_ahead_said(shell: Shell) -> list[str]:
    """Give what the shell running now said it kept ahead as it started, sorted, or nothing.

    Read from where this shell's log began, since the log holds every shell's before it, and
    one that said nothing would be answered for by an earlier one's line. Sorted, since which
    is kept last follows the window in front, which niri may tell the shell either side of
    its warming.
    """
    since = shell.log.read_bytes()[shell.launched :].decode(errors="replace")
    said = [line for line in since.splitlines() if "kept ahead as the shell started: " in line]
    if not said:
        return []
    return sorted(said[-1].split("kept ahead as the shell started: ")[1].split(", "))


def kept_as_filled(shell: Shell) -> tuple[list[str], list[str]]:
    """Give the rows the last opening drew from what was kept, and those it was filled in with."""
    each: list[Json] = []

    def filled(_: Json) -> bool:
        each[:] = openings(shell)
        return "filled" in each[-1]

    shell.launcher_until(filled)
    return each[-1]["shown"]["keys"], each[-1]["filled"]["keys"]


def test_a_shells_first_shortcuts_is_drawn_as_kept_over_what_was_open_as_it_warmed(
    shell: Shell,
) -> None:
    """A shell's first Shortcuts, over a window open as it warmed and over none, draws as kept.

    Shortcuts leads into the keys of the window under it, so it was never kept as the shell
    started, and each shell's first chord into it opened whole, as did the first over each kind
    of window after it: 60 ms to its frame on Joel's against 12 drawn as kept, and his shell
    started seven times on 2026-12-09, once a switch. The path says whose keys it opened on,
    and what it drew as kept is what it was then filled in with.
    """
    terminal = shell.opened("Dunlin Notes", app="kitty")
    shut = False
    try:
        # Only it open as the shell warms: a window the case before closed may still be listed.
        shell.launcher_until(lambda _: len(shell.windows()) == 1)
        shell.restart()
        shell.unshared()
        launcher_on_niri.warmed(shell)
        ahead = kept_ahead_said(shell)
        assert ahead == ['shortcuts over "desktop"', 'shortcuts over "terminal desktop"'], (
            f"over a terminal alone, the shell said it kept ahead {ahead}\n{shell.tail()}"
        )
        first, on_terminal = into_shortcuts(shell)
        assert first.get("kept"), (
            "the shell's first Shortcuts, over a window open as it warmed, was made whole:"
            f" {first}\n{shell.tail()}"
        )
        drawn, filled = kept_as_filled(shell)
        assert drawn == filled, f"kept ahead over the terminal it drew {drawn}, then {filled}"
        shell.close(terminal)
        shut = True
        bare, on_none = into_shortcuts(shell)
        assert on_none != on_terminal, (
            f"over no window it opened where the terminal's had, {on_none}, so the two aren't"
            " told apart and the bare desktop's shows nothing"
        )
        assert bare.get("kept"), (
            "the shell's second opening, its first Shortcuts over no window, was made whole:"
            f" {bare}\n{shell.tail()}"
        )
        drawn, filled = kept_as_filled(shell)
        assert drawn == filled, f"kept ahead over no window it drew {drawn}, then {filled}"
    finally:
        if not shut:
            shell.close(terminal)


def test_shortcuts_over_a_kind_of_window_opened_since_the_shell_warmed_is_whole_once(
    shell: Shell,
) -> None:
    """Shortcuts over a kind of window not open as the shell warmed is made whole, then kept.

    Only the kinds open as the shell warms are kept ahead, with the bare desktop's. So over a
    program whose keys are the desktop's alone the first press draws what was kept ahead; and
    over another kind it makes it whole, as every first press did before, and the next over
    it draws what that one kept.
    """
    # None open as the shell warms: a window the case before closed may still be listed.
    shell.launcher_until(lambda _: not shell.windows())
    shell.restart()
    shell.unshared()
    launcher_on_niri.warmed(shell)
    ahead = kept_ahead_said(shell)
    assert ahead == ['shortcuts over "desktop"'], (
        f"over no window, the shell said it kept ahead {ahead}\n{shell.tail()}"
    )
    plain = shell.opened("Whimbrel Notes", app="plover")
    try:
        over_plain, _ = into_shortcuts(shell)
        assert over_plain.get("kept"), (
            "over a program with the desktop's keys alone, Shortcuts was made whole, though"
            f" kept ahead over the bare desktop: {over_plain}\n{shell.tail()}"
        )
    finally:
        shell.close(plain)
    player = shell.opened("Godwit Notes", app="mpv")
    try:
        first, on_player = into_shortcuts(shell)
        assert not first.get("kept"), (
            f"over a kind of window opened since the shell warmed, on {on_player}, Shortcuts"
            f" was drawn as kept, though nothing had kept it over that kind: {first}"
        )
        again, back = into_shortcuts(shell)
        assert back == on_player, f"pressed again over the player it opened on {back}"
        assert again.get("kept"), (
            f"pressed again over the player, Shortcuts was made whole: {again}\n{shell.tail()}"
        )
    finally:
        shell.close(player)


def test_windows_kept_over_one_window_is_drawn_as_kept_over_another(shell: Shell) -> None:
    """Windows' chord over another window draws it from what was kept, leaving that one out.

    Kept only over the window it was kept over, Windows was made whole on every Super+Tab, since
    it's pressed over the window it last went to: 84 ms to its frame on Joel's (2026-11-11,
    16:23), never drawn from what was kept since Tuesday.
    """
    gull = shell.opened("Gull Notes")
    tern = shell.opened("Tern Notes")
    try:
        shell.as_account(shell.ipc("collection", "windows"))
        shell.launcher_ready()
        shell.launcher_until(lambda shown: "Gull Notes" in shown["rows"])
        settled(shell)
        shell.close_launcher()
        shell.as_account(f"niri msg action focus-window --id {gull['id']}")
        # The span measured, for the window's focus to reach the shut shell, not a wait for an end.
        time.sleep(SETTLING_S)
        shell.launcher_until(lambda shown: shown.get("kept"))
        timed = latest(openings(shell))
        shell.as_account(shell.ipc("collection", "windows"))
        keys = cast("list[str]", filled_after(shell, timed)["shown"]["keys"])
        assert keys, "the kept opening drew no windows"
        assert keys[0] == f"window:{tern['id']}", f"the window used last wasn't first: {keys}"
        assert f"window:{gull['id']}" not in keys, f"it listed the window under it: {keys}"
    finally:
        shell.close(tern)
        shell.close(gull)


def test_a_reopening_puts_off_the_spots_its_closing_left(shell: Shell) -> None:
    """Reopened as the closing's spots come due, the kept opening makes none before its frame.

    A closing makes its places' spots half a second after it, and one reopened then made
    Network's rows between its ask and its first frame (a gate of #2971, 2026-11-10). Niri is
    held from the closing until its spots have come due after the reopening's ask, so its first
    frame can't come before them. The shell holds them from coming due (holdSpotsLater) until
    it says it's opening, then lets them, as their half second passing would, so the case holds
    however slowly its calls run. Rows follow only from a place changed while shut, so the
    closing's making as it reopens is what fails; the opening taking that making up after its
    frame is as it should be. Both toggles are said down the launcher's socket from here, the
    reopening once the shell's log says it's closing.
    """
    first = opened_from_kept(shell)
    began = shell.mark()
    shell.as_account(shell.ipc("holdSpotsLater", "true"))
    try:
        with launcher_on_niri.niri_held():
            told("toggle")
            # Home is kept in the turn after the closing says so, before the next line is read.
            heard_closing(shell, began)
            told("toggle")
            shell.launcher_until(lambda shown: shown["opening"] or shown["open"])
            shell.as_account(shell.ipc("holdSpotsLater", "false"))
    finally:
        shell.as_account(shell.ipc("holdSpotsLater", "false"))
    opening = filled_after(shell, cast("int", first["nth"]))
    said, _ = shell.said_since(began)
    spots = [one for one in said if one.startswith("spots made while closed ")]
    assert not spots, f"the closing's spots were made as the launcher reopened: {spots}"
    assert opening["rows"] == 0, f"the kept opening made rows before its frame: {opening}"


def test_home_kept_with_a_word_typed_fills_in_where_it_stood(shell: Shell) -> None:
    """Left with a word typed, the launcher keeps home, and its rows stand once it has settled."""
    shell.as_account(shell.ipc("toggle"))
    shell.launcher_ready()
    shell.type_in("comp")
    shell.close_launcher()
    opening = opened_from_kept(shell)
    assert shell.showing()["typed"] == "", "the opening kept what was typed before"
    shown, after = opening["shown"], settled(shell)
    assert shown["keys"] == after["keys"], f"filled in, the rows moved: {shown} to {after}"


def test_the_cursor_stays_on_its_row_as_home_fills_in(shell: Shell) -> None:
    """Moved down as the card opens, the cursor stays on that row's key once home has settled."""
    shell.launcher_until(lambda shown: shown.get("kept"))
    shell.as_account(shell.ipc("toggle"))
    shell.launcher_until(lambda shown: shown["keys"])
    shell.send_key("down")
    moved: list[Json] = []

    def down(shown: Json) -> bool:
        moved[:] = [shown["seen"]]
        return cast("int", shown["seen"]["at"]) == 1

    shell.launcher_until(down)
    on = moved[0]["keys"][1]
    after = settled(shell)
    assert after["keys"][after["at"]] == on, f"filled in, the cursor left {on}: {after}"


def test_a_letter_reordering_a_kept_place_lists_it_afresh_from_its_first_row(
    shell: Shell,
) -> None:
    """A first letter in a kept Emoji, ranking a hundred of its rows anew, starts on its first.

    Those rows moved into place one at a time, each move reading the rows in view again, so the
    letter's frame came 2.4 to 7.3 s after it (H6EDLC, 2026-11-11); listed afresh instead, the
    selection stands on the first row found, drawn there rather than gliding, and the list
    starts at its top and holds every row found. Emoji's are found by the clipboard's history,
    so the letter is typed once for its answer and again once that's held, as the key's own
    frame then lists the hundred, where the first is listed only as its answer comes.
    """
    shell.as_account(shell.ipc("collection", "emoji"))
    shell.launcher_ready()
    settled(shell)
    shell.close_launcher()
    shell.launcher_until(lambda shown: shown.get("kept"))
    timed = latest(openings(shell))
    shell.as_account(shell.ipc("collection", "emoji"))
    filled_after(shell, timed)
    settled(shell)
    whole = shell.showing()["count"]
    shell.send_chars("f")
    shell.launcher_until(lambda shown: shown["typed"] == "f" and cast("int", shown["count"]) > 0)
    settled(shell)
    # How many the held answer lists, which the letter typed again lists in its own frame.
    held_count = cast("int", shell.showing()["count"])
    shell.send_key("backspace")
    shell.launcher_until(lambda shown: shown["typed"] == "" and shown["count"] == whole)
    for _ in range(ROWS_DOWN):
        shell.send_key("down")
    shell.launcher_until(lambda shown: cast("int", shown["seen"]["at"]) == ROWS_DOWN)
    # Counted once every key before it is presented, so the letter's is the next: its own first
    # frame is judged, as what's showing is made once a turn and a frame listing the rows
    # before it, or none, could go unsaid, and a letter that let the held answer go passed
    # once its own answer came.
    before = len(launcher_on_niri.keys_presented_settled(shell))
    shell.send_chars("f")
    deadline = time.monotonic() + launcher_on_niri.WAITING.total_seconds()
    presented: list[Json] = []
    while len(presented) <= before and time.monotonic() < deadline:
        presented = json.loads(shell.as_account(shell.ipc("keysPresented")))
        time.sleep(launcher_on_niri.POLL)
    assert len(presented) > before, f"the letter was never presented: {presented}"
    letter = presented[before]
    # One that let the held answer go waits on its own, up to the launcher's bound, so a quick
    # answer could list the same count; waited says it did, and is None where nothing said.
    assert letter["waited"] is not None, f"the letter's search recorded no parts: {letter}"
    assert letter["waited"] is False, f"the letter waited on its answers: {letter}"
    assert letter["listed"] == held_count, (
        f"the letter's first frame listed {letter['listed']}, not the {held_count} held: {letter}"
    )
    laid = json.loads(shell.as_account(shell.ipc("laidOut")))
    selection = laid["selection"]
    assert selection is not None, f"the letter left no selection drawn: {laid['rows']}"
    assert selection["y"] == selection["row"], f"the selection glided to its row: {selection}"
    assert settled(shell)["at"] == 0, f"the letter left the cursor off the first row: {laid}"
    laid = json.loads(shell.as_account(shell.ipc("laidOut")))
    assert laid["firstAt"] == 0, f"the list didn't start at its first row: {laid['firstAt']}"
    found = cast("int", shell.showing()["count"])
    assert laid["listed"] == found, f"it listed {laid['listed']} of the {found} rows found"


def test_a_backspace_to_a_kept_places_whole_list_lists_it_again(shell: Shell) -> None:
    """A backspace back to kept Emoji's whole list is the list it showed, worked out once.

    Each key walked all 1,914 of its rows again to key them, measure their sides and weigh their
    keys, though they were the very rows it listed before the letter (H6EDLC, 2026-11-11).
    """
    shell.as_account(shell.ipc("collection", "emoji"))
    shell.launcher_ready()
    settled(shell)
    shell.close_launcher()
    shell.launcher_until(lambda shown: shown.get("kept"))
    timed = latest(openings(shell))
    shell.as_account(shell.ipc("collection", "emoji"))
    filled_after(shell, timed)
    whole = settled(shell)
    before = cast("int", shell.showing().get("listedAgain", 0))
    shell.send_chars("h")
    shell.launcher_until(lambda shown: shown["typed"] == "h")
    shell.send_key("backspace")
    shell.launcher_until(lambda shown: shown["typed"] == "")
    back = settled(shell)
    assert back["keys"] == whole["keys"], f"the backspace listed {back}, not {whole}"
    again = cast("int", shell.showing().get("listedAgain", 0)) - before
    assert again == 1, f"the backspace listed the whole list again {again} times, not once"


def test_no_frame_flashes_as_home_fills_in(shell: Shell) -> None:
    """From its first frame until it settles, no row is emptied and filled, nor a side put back.

    The launcher reports what it shows after each frame that changed it, so each frame between
    the kept one and the settled one is read.
    """
    since = shell.mark()
    opened_from_kept(shell)
    settled(shell)
    reports, _ = shell.said_since(since)
    frames = [
        cast("Json", json.loads(said[len("showing ") :]))["seen"]
        for said in reports
        if said.startswith("showing ")
    ]
    frames = [seen for seen in frames if seen["keys"]]
    assert frames, "the launcher reported no frame with rows as it opened"
    for key in {key for seen in frames for key in seen["keys"]}:
        present = [key in seen["keys"] for seen in frames]
        first, last = present.index(True), len(present) - present[::-1].index(True)
        assert all(present[first:last]), f"{key} was emptied and filled again: {frames}"
        sides = [seen["sides"][seen["keys"].index(key)] for seen in frames if key in seen["keys"]]
        said = [at for at, side in enumerate(sides) if side not in {"", READING}]
        assert not said or READING not in sides[said[0] :], (
            f"{key} showed a value and then put it back as being read: {sides}"
        )


def test_keys_typed_as_it_opens_land_and_are_found(shell: Shell) -> None:
    """Keys typed the moment an opening holds them all land, and what they spell is found.

    A key that comes before the kept card's first frame is drawn fills it in first (filled),
    so it acts on home as it stands now. Keys typed before niri gives the card the keys reach
    the window that had them, as they would on any opening, so they're typed once it holds them.
    """
    shell.launcher_until(lambda shown: shown.get("kept"))
    timed = latest(openings(shell))
    shell.as_account(shell.ipc("toggle"))
    shell.launcher_until(lambda shown: shown["keys"])
    shell.send_chars("agents")
    # What's found lands a frame after the word it was found for, and the sources woken by the
    # opening may find again as they answer, so the row is waited on as it settles.
    shell.launcher_until(
        lambda shown: (
            shown["typed"] == "agents" and (shown["selected"] or {}).get("name") == "Agents"
        )
    )
    each = openings(shell)
    assert latest(each) > timed, f"the opening was never timed: {each}"
    opening = each[-1]
    assert opening.get("kept"), f"the opening wasn't drawn from what was kept: {opening}"
    assert opening.get("filledBy") in FILLERS, f"none of {sorted(FILLERS)} filled it in: {opening}"


def wanted_as_sources_wake(
    shell: Shell,
    want: Callable[[], None],
    wanted: Callable[[Json], bool],
    waited: re.Pattern[bytes],
) -> None:
    """Want rows at once in a kept opening whose sources still wait, each following first.

    A source waiting its turn to wake follows the launcher's open as it wakes, not in the turn
    the launcher opened in (Provider.qml's followsOpen). Each source charges its slice the whole
    budget (wakeEachAlone), so most still wait as rows are wanted; tried a few times, as an
    opening whose sources had woken by then shows nothing, and the launcher says `waited` only
    where those the rows were wanted of still waited. No source's rows may be wanted before it
    follows, which it warns of, in any of them.
    """
    shell.as_account(shell.ipc("wakeEachAlone", "true"))
    try:
        for _ in range(WAKES_HELD):
            shell.launcher_until(lambda shown: shown.get("kept"))
            since = shell.mark()
            shell.as_account(shell.ipc("toggle"))
            shell.launcher_until(lambda shown: shown["keys"])
            want()
            shell.launcher_until(wanted)
            said = shell.log.read_bytes()[since:]
            assert WANTED_UNFOLLOWED not in said, (
                "a source's rows were wanted before it followed the launcher's open:"
                f" {said.decode(errors='replace').splitlines()[-40:]}"
            )
            shell.close_launcher()
            if waited.search(said):
                return
    finally:
        shell.as_account(shell.ipc("wakeEachAlone", "false"))
    pytest.fail(f"in none of {WAKES_HELD} openings did the launcher say {waited.pattern!r}")


def test_a_word_typed_as_a_kept_openings_sources_wake_has_each_follow_first(shell: Shell) -> None:
    """A word typed while a kept opening's sources still wait has each follow its open first.

    A word typed wants every source's rows at once, so each still waiting follows before its
    rows are wanted, and the word is found.
    """
    wanted_as_sources_wake(
        shell,
        lambda: shell.send_chars("agents"),
        lambda shown: (
            shown["typed"] == "agents" and (shown["selected"] or {}).get("name") == "Agents"
        ),
        FOLLOWED_EARLY,
    )


def test_a_step_into_a_place_whose_source_still_waits_has_it_follow_first(shell: Shell) -> None:
    """Return on a home row whose source still waits to wake has it follow the open first.

    A step reads its row's source before the step is held, so the keys that reach the row have
    every source still waiting follow before they act (Y2YBTS's read of the change and its
    rounds, 2026-12-08). Keyboard's is far down the waking order, and the keys that reach its
    row and step in are sent with the shell held, so it hears them in one turn, before that
    source's slice.
    """

    def stepped_in() -> None:
        down = shell.showing()["rows"].index(STEPPED)
        with shell.frozen():
            subprocess.run(["wtype", *["-k", "Down"] * down, "-k", "Return"], check=True)

    wanted_as_sources_wake(
        shell, stepped_in, lambda shown: shown["path"][-1:] == [STEPPED], STEPPED_WAITING
    )


def test_a_catalogue_asked_as_a_kept_openings_sources_wake_has_each_follow_first(
    shell: Shell,
) -> None:
    """The catalogue asked from outside while sources still wait has each follow its open first.

    No key says it, so what has them follow is the launcher's own hearing that rows are wanted
    at once, which must come before any source hears it is wanted. A word is typed and let go
    in an opening before, since a binding that stopped at the word typed would hear of the
    catalogue anew after that, behind every source (the change's round, 2026-12-08).
    """
    shell.as_account(shell.ipc("toggle"))
    shell.launcher_ready()
    shell.type_in("comp")
    shell.close_launcher()

    def catalogued() -> None:
        shell.as_account(shell.ipc("list"))

    wanted_as_sources_wake(shell, catalogued, lambda shown: bool(shown["open"]), FOLLOWED_UNKEYED)


def test_a_place_entered_as_a_kept_openings_sources_wake_has_each_follow_first(
    shell: Shell,
) -> None:
    """A place entered from outside while sources still wait has each follow its open first.

    Entering asks every source where the name leads before the place is entered, so those
    still waiting follow before that, by the entering's own call.
    """

    def entered() -> None:
        shell.as_account(shell.ipc("collection", "emoji"))

    wanted_as_sources_wake(shell, entered, lambda shown: len(shown["path"]) > 0, FOLLOWED_ENTERING)


def test_a_click_as_a_kept_openings_sources_wake_has_each_follow_first(shell: Shell) -> None:
    """A click on a row while sources still wait to wake has each follow the open first.

    The card's own catching of a click, which fills an opening in before its first frame,
    stays on while sources wake, so the row clicked acts on a source that has followed, and
    lets the press through to the row, which steps into its place. The click is sent with the
    shell held, so it's heard before the slices after it.
    """

    def clicked() -> None:
        shown = shell.showing()
        assert shown["rows"][:1] == [CLICKED], f"home's first row isn't {CLICKED}: {shown['rows']}"
        card = shown["card"]
        down = (card["foot"] - card["top"]) // FIRST_ROW
        with shell.frozen():
            shell.click((card["left"] + card["right"]) // 2, int(card["top"] + down))

    wanted_as_sources_wake(
        shell, clicked, lambda shown: shown["path"][-1:] == [CLICKED], FOLLOWED_CLICKED
    )


def test_a_walk_a_source_begins_as_sources_wake_has_each_follow_first(shell: Shell) -> None:
    """A walk a source begins by itself while sources still wait has each follow the open first.

    Sound walks the launcher to a stream it has moved with no key, click or place entered
    before it, and a walk's first step reads its row's source before anything is held. A
    stand-in source walks to Machine when asked over its own ipc (stand-ins/walks-itself.qml),
    and the walk's own call has every source still waiting follow first.
    """

    def walked() -> None:
        shell.as_account(f"qs -p {shell.folder} ipc call walks-itself walk")

    wanted_as_sources_wake(
        shell, walked, lambda shown: shown["path"][-1:] == [WALKED], FOLLOWED_WALKED
    )


@pytest.mark.parametrize("place", [LEADS, "emoji"])
def test_a_kept_opening_into_a_place_has_only_its_own_source_follow_first(
    shell: Shell, place: str
) -> None:
    """A chord into a place kept has only that place's source follow the open in its turn.

    Two of every three of Joel's openings are a chord into a place, most of them Now (his
    journal, 2026-12-07), and each had every source follow the launcher's open in the turn it
    opened in. Only the place's own source is wanted as it's entered, and only Now is asked
    where a name leads before that, so only those follow before their turn to wake, none of
    them wanted first, and the rest follow as each wakes.
    """
    kept_unshared(shell, place, "")
    shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
    shell.as_account(shell.ipc("wakeEachAlone", "true"))
    try:
        timed = latest(openings(shell))
        since = shell.mark()
        shell.as_account(shell.ipc("collection", place))
        filled_after(shell, timed)
        said = shell.log.read_bytes()[since:]
        shell.close_launcher()
    finally:
        shell.as_account(shell.ipc("wakeEachAlone", "false"))
    assert WANTED_UNFOLLOWED not in said, (
        "a source's rows were wanted before it followed the launcher's open:"
        f" {said.decode(errors='replace').splitlines()[-40:]}"
    )
    early = {name for names in FOLLOWED_NAMED.findall(said) for name in names.decode().split()}
    assert early == {LEADS, place}, (
        f"opening into {place}, these followed its open before their turn to wake: {early}"
    )


@pytest.mark.parametrize("place", [LEADS, "capture"])
def test_a_place_opened_whole_has_only_its_own_source_follow_first(
    shell: Shell, place: str
) -> None:
    """A chord into a place opened whole from shut has only that place's source follow first.

    The first chord under a share opens its place whole, as a place a program asks for does:
    Joel's three chords stopping a recording and the file picker asked for after each were the
    six of sixty openings not drawn from what was kept, and each spent 14 to 20 ms of its
    settling with every source following the open in its turn, reaching the screen 44 to 53 ms
    from its chord (his journal, 2026-12-18). Home is kept, so the place's own source is all
    it draws, as in a kept place's fill: only that one and Now follow before their turn to
    wake, and the rest wake in slices after its frame.
    """
    shell.unshared()
    shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
    with casts_stood_in(shell, said=False):
        since = shell.mark()
        opened = opened_by(shell, "collection", place)
        said = shell.log.read_bytes()[since:]
        early = {name for names in FOLLOWED_NAMED.findall(said) for name in names.decode().split()}
        woke: list[Json] = []

        def woken(_: Json) -> bool:
            woke[:] = [each for each in openings(shell) if each.get("nth") == opened["nth"]]
            return bool(woke) and "slices" in woke[0]

        try:
            if early:
                shell.launcher_until(woken)
        finally:
            shell.close_launcher()
    assert not opened.get("kept"), f"the first chord under a share was drawn as kept: {opened}"
    assert WANTED_UNFOLLOWED not in said, (
        "a source's rows were wanted before it followed the launcher's open:"
        f" {said.decode(errors='replace').splitlines()[-40:]}"
    )
    assert early == {LEADS, place}, (
        f"opening {place} whole, these followed its open before their turn to wake: {early}"
    )
    slices = cast("list[Json]", woke[0]["slices"])
    late = {name for each in slices for name in each["woke"]} - early
    assert late, f"no other source woke after the frame of {place} opened whole: {slices}"


def test_an_opening_begun_while_an_acts_row_is_held_has_only_its_source_follow_first(
    shell: Shell,
) -> None:
    """A kept opening begun while a row is held becoming has only that row's source follow first.

    A quest being carried home holds its session's row as carrying until the node answers,
    minutes on (CarryBack.js), and each opening in those minutes had every source follow the
    launcher's open in the turn it opened in, for one row. Only the source whose row is held is
    wanted before it wakes, so only it follows before its turn, never wanted first, and the
    rest follow as each wakes. A stand-in source holds a row of its own when asked over its
    ipc, and lets it go after.
    """
    shell.as_account(f"qs -p {shell.folder} ipc call holds-a-row hold")
    shell.as_account(shell.ipc("wakeEachAlone", "true"))
    try:
        shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
        timed = latest(openings(shell))
        since = shell.mark()
        shell.as_account(shell.ipc("toggle"))
        filled_after(shell, timed)
        said = shell.log.read_bytes()[since:]
        shell.close_launcher()
    finally:
        shell.as_account(shell.ipc("wakeEachAlone", "false"))
        shell.as_account(f"qs -p {shell.folder} ipc call holds-a-row letGo")
    assert WANTED_UNFOLLOWED not in said, (
        "a source's rows were wanted before it followed the launcher's open:"
        f" {said.decode(errors='replace').splitlines()[-40:]}"
    )
    early = {name for names in FOLLOWED_NAMED.findall(said) for name in names.decode().split()}
    assert early == {HOLDS}, (
        f"with a row of {HOLDS}'s held, these followed the open before their turn to wake: {early}"
    )


def test_a_row_held_as_a_kept_openings_sources_wake_has_its_source_follow_first(
    shell: Shell,
) -> None:
    """A row held becoming while its source still waits to wake has that source follow first.

    An act with no key behind it can hold a row as sources wake, and its source's rows are
    wanted from then, so the hold's own call has it follow the open before the hold is told,
    alone. The stand-in is among the last woken, so it still waits as it's asked to hold, and
    its hold is let go before the next try, which would otherwise open with it held.
    """
    shell.as_account(shell.ipc("wakeEachAlone", "true"))
    try:
        for _ in range(WAKES_HELD):
            shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
            since = shell.mark()
            shell.as_account(shell.ipc("toggle"))
            shell.launcher_until(lambda shown: shown["keys"])
            shell.as_account(f"qs -p {shell.folder} ipc call holds-a-row hold")
            shell.launcher_until(lambda shown: bool(shown["open"]))
            said = shell.log.read_bytes()[since:]
            shell.as_account(f"qs -p {shell.folder} ipc call holds-a-row letGo")
            assert WANTED_UNFOLLOWED not in said, (
                "a source's rows were wanted before it followed the launcher's open:"
                f" {said.decode(errors='replace').splitlines()[-40:]}"
            )
            shell.close_launcher()
            if FOLLOWED_HOLDING.search(said):
                return
    finally:
        shell.as_account(shell.ipc("wakeEachAlone", "false"))
        shell.as_account(f"qs -p {shell.folder} ipc call holds-a-row letGo")
    pytest.fail(
        f"in none of {WAKES_HELD} openings did the launcher say {FOLLOWED_HOLDING.pattern!r}"
    )


def test_a_kept_opening_fills_in_on_its_first_frame(shell: Shell) -> None:
    """Kept at the card's size while closed, an opening moves it and fills on its first frame.

    Grown from a pixel, every opening waited for niri to answer its new size and for a second
    frame at it, 100 to 150 ms past its own work on Joel's laptop (2026-11-10). Closed, it's
    off the screen but for a pixel, and wholly off it, niri answered its frames only once a
    second, so an opening that waited on a frame drawn there took most of a second to its own.
    That a pixel of it stays on the screen is the closed launcher's cases': wholly off it, it
    draws a frame a second as niri answers, which they count.
    """
    opening = opened_from_kept(shell)
    assert opening["frames"] == 1, f"the kept opening waited on niri's size: {opening}"


def test_a_kept_opening_fills_in_once_niri_has_presented_its_frame(shell: Shell) -> None:
    """A kept opening fills in only once niri has presented the frame it was drawn in.

    Filled as soon as that frame was swapped, the fill's work held the frame back from the
    screen: niri presented it a median 132 ms after it was drawn, against 33 ms for a letter's,
    and 20 ms once the fill waited (24 kept openings a side, 2026-11-11). Each of a few openings
    begins its fill no sooner than niri presented it, but one niri never said it presented
    within the launcher's wait, filled anyway.
    """
    waited: list[Json] = []
    seen: list[Json] = []
    for _ in range(PRESENTED_OPENINGS):
        opening = presented_after(shell, opened_from_kept(shell)["nth"])
        seen.append(opening)
        assert opening["presented"] >= 0, f"niri never presented the opening: {opening}"
        if opening["filledBy"] != "unpresented":
            assert opening["fillFrom"] >= opening["presented"], (
                f"the opening filled in before niri presented its frame: {opening}"
            )
            waited.append(opening)
        shell.launcher_left_closed()
    assert waited, f"niri presented no opening within the launcher's wait: {seen}"


def test_the_starts_spots_are_made_in_slices_and_its_texts_after_them(shell: Shell) -> None:
    """Left shut as the shell starts, its spots are made a slice a turn, then its texts.

    Made whole in one turn with its texts begun in it, the start's held the shell 62 to 91 ms
    (XY9H5C's GPU rig, 2026-11-12), every key and frame in that time waiting on it.
    """
    since = shell.mark()
    shell.restart()
    made: list[Json] = []

    def heard(rest: str) -> bool:
        made.append(json.loads(rest))
        return True

    shell.reported(SPOTS_MADE_SHUT[0], heard, since)
    assert made[0].get("slices", 0) >= 1, f"the start's spots weren't made in slices: {made}"
    looked = "launcher: looked through the searched collections"
    deadline = time.monotonic() + launcher_on_niri.WAITING.total_seconds()
    while looked not in (logged := shell.log.read_bytes()[since:].decode(errors="replace")):
        assert time.monotonic() < deadline, f"the start's texts were never looked through: {made}"
        time.sleep(launcher_on_niri.POLL)
    assert logged.index(f"report[{SPOTS_MADE_SHUT[0]}") < logged.index(looked), (
        f"the start's texts were looked through before its spots were made: {made}"
    )


def test_an_opening_the_shell_asks_itself_is_timed(shell: Shell) -> None:
    """Opened from inside the shell, as Super+N opens the notices when none are out, it's timed.

    No chord or IPC asked for the portal's file chooser that Joel opened, so it said no opening
    line, and his four keys in it went unexplained at 100 ms each (2026-11-13, 03:45).
    """
    before = latest(openings(shell))
    shell.take_notices()
    shell.launcher_ready()
    timed: list[Json] = []

    def came(_: Json) -> bool:
        timed[:] = [each for each in openings(shell) if each.get("nth", 0) > before]
        return bool(timed)

    shell.launcher_until(came)
    assert timed[0]["into"] == "notices", f"the opening wasn't into the notices: {timed}"
    shell.close_launcher()


def test_super_n_draws_the_notices_on_screen_from_what_was_kept(shell: Shell) -> None:
    """Super+N with notices on screen draws them from what it kept, as they stand now.

    It opened them whole every time, as no chord's place does: Joel's at 09:14 took 146 ms to
    its frame and was presented 167 ms from the ask (2026-11-15). One come since its last
    opening is listed, and it lands on the one in front, in normal, once it's filled in. With
    the same ones on screen, it builds no row again, as home doesn't.
    """
    for summary in ["Godwit", "Whimbrel"]:
        with shell.told(f"shows card {summary}"):
            shell.as_account(f"notify-send --expire-time=60000 '{summary}' 'on screen'")
    shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
    shell.take_notices()
    shell.launcher_ready()
    shell.launcher_until(lambda shown: shown["rows"] == ["Godwit", "Whimbrel"])
    shell.close_launcher()
    with shell.told("shows card Curlew"):
        shell.as_account("notify-send --expire-time=60000 'Curlew' 'come since'")
    shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
    timed = latest(openings(shell))
    shell.take_notices()
    opening = presented_after(shell, timed + 1)
    assert opening.get("kept"), f"Super+N wasn't drawn from what was kept: {opening}"
    assert opening["into"] == "onScreen", f"the opening wasn't into those on screen: {opening}"
    shell.launcher_ready()
    landed_on_godwit = ["Godwit", "Whimbrel", "Curlew"]
    shell.launcher_until(
        lambda shown: (
            shown["rows"] == landed_on_godwit
            and (shown["selected"] or {}).get("name") == "Godwit"
            and shown["mode"] == "normal"
        )
    )
    shell.close_launcher()
    shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
    timed = latest(openings(shell))
    before = int(json.loads(shell.as_account(shell.ipc("made")))["built"])
    shell.take_notices()
    opening = presented_after(shell, timed + 1)
    built = int(json.loads(shell.as_account(shell.ipc("made")))["built"]) - before
    assert opening.get("kept"), f"Super+N again wasn't drawn from what was kept: {opening}"
    assert built == 0, f"Super+N with the same notices on screen built {built} rows"
    shell.launcher_ready()
    shell.launcher_until(lambda shown: shown["rows"] == landed_on_godwit)
    shell.close_launcher()
    shell.as_account("qs ipc call notices putAway")
    shell.notices_gone()


def test_super_n_first_after_a_restart_draws_the_notices_on_screen_from_what_was_kept(
    shell: Shell,
) -> None:
    """Each first Super+N after a restart draws the notices as the shell kept them, as it started.

    Only the places a chord opens were kept as the shell started, so each shell's first Super+N
    opened them whole: Joel's took 99 ms to the frame after two starts, 121 ms presented from the
    ask, while every later one drew from what was kept in 13 to 30 (2026-11-15 and 16). With
    none on screen it opens the notices, and with some those on screen, each kept apart.
    """
    shell.restart()
    shell.unshared()
    shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
    launcher_on_niri.warmed(shell)
    timed = latest(openings(shell))
    shell.take_notices()
    opening = presented_after(shell, timed + 1)
    assert opening["into"] == "notices", f"the opening wasn't into the notices: {opening}"
    assert opening.get("kept"), f"the first Super+N since the start was made whole: {opening}"
    shell.launcher_ready()
    shell.close_launcher()
    shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
    # Asked for by name, as a chord is, it's listed as it stands too, never drawn as kept.
    shell.as_account(shell.ipc("collection", "notices"))
    opening = presented_after(shell, timed + 2)
    assert opening.get("kept"), f"the notices asked for by name were made whole: {opening}"
    shell.launcher_ready()
    shell.close_launcher()
    shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
    for summary in ["Dunlin", "Sanderling"]:
        with shell.told(f"shows card {summary}"):
            shell.as_account(f"notify-send --expire-time=60000 '{summary}' 'on screen'")
    timed = latest(openings(shell))
    shell.take_notices()
    opening = presented_after(shell, timed + 1)
    assert opening["into"] == "onScreen", f"the opening wasn't into those on screen: {opening}"
    assert opening.get("kept"), f"the first on screen since the start was made whole: {opening}"
    shell.launcher_ready()
    shell.launcher_until(lambda shown: shown["rows"] == ["Dunlin", "Sanderling"])
    shell.close_launcher()
    shell.as_account("qs ipc call notices putAway")
    shell.notices_gone()


def laid_ahead(rest: str) -> dict[str, int]:
    """Read what a laying reported after LAID_AHEAD: each place with the rows the list made."""
    words = rest.split()
    return {place: int(rows) for place, rows in zip(words[::2], words[1::2], strict=False)}


def layings(reports: list[str]) -> list[dict[str, int]]:
    """Give what each try among the reports laid ahead, leaving out those that laid nothing."""
    tries = [said[len(LAID_AHEAD) :] for said in reports if said.startswith(LAID_AHEAD)]
    return [laid for laid in map(laid_ahead, tries) if laid]


def laid_since(shell: Shell, since: int, *places: str) -> dict[str, int]:
    """Wait until the shell has laid each of the places ahead since the mark.

    Over however many tries that takes: the notices' daemon may tell a row after the try its
    coming asked for, and the telling asks for another. Every try since the mark is read each
    time, so one that laid a place before the wait began counts. No place may be laid twice.
    """

    def all_laid(_: str) -> bool:
        seen = {place for laid in layings(shell.said_since(since)[0]) for place in laid}
        return seen.issuperset(places)

    shell.reported(LAID_AHEAD, all_laid, since)
    said = layings(shell.said_since(since)[0])
    twice = [place for place in places if sum(place in laid for laid in said) > 1]
    assert not twice, f"{twice} laid ahead more than once since the shell started: {said}"
    return {place: rows for laid in said for place, rows in laid.items()}


def test_a_notice_come_to_a_shut_launcher_is_laid_before_super_n_opens_it(shell: Shell) -> None:
    """A notice come since a restart has its row laid in the shut card, home left as it was.

    A place a source leads to is kept with no rows as the shell starts, so each shell's first
    Super+N laid rows of a kind the card had never held: two of Joel's laid them in 19 and 13 ms
    and took 36 and 51 to the frame, where later ones laid them in 3 to 7 (2026-12-03 and 04).
    The shell says how many rows the list made or took back for each place as it laid it, which
    is what laying ahead is for: its model holds as many with none made. Both places a notice
    leads to are laid, those on screen and the notices' own. Laid, the card still holds home,
    nothing has opened, and Super+N then draws it from what was kept. The start's own try, with
    none on screen, lays none of those: it may lay the notices' own place on notices past,
    which the cases before this one leave, and then Knot's try owes that place nothing, so
    the tries are read from where this shell's log begins. Once each is laid a notice come
    after owes no try: the shell says each ask for one, and none is said from Ruff's coming
    through an opening and its close, which asks too. Nothing is waited out by the clock, and
    each mark is taken before what it reads is made, since a try comes half a second after a
    notice shows and a held test process marking then could wait for one already made.
    """
    shell.restart()
    started = shell.launched
    shell.unshared()
    shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
    launcher_on_niri.warmed(shell)
    shell.reported(LAID_AHEAD, lambda _: True, started)
    early = {place for laid in layings(shell.said_since(started)[0]) for place in laid}
    assert "onScreen" not in early, f"those on screen were laid ahead with none there: {early}"
    home = shell.showing()["rows"]
    timed = latest(openings(shell))
    since = shell.mark()
    shell.as_account("notify-send --expire-time=60000 'Knot' 'on screen'")
    shell.reported("shows card Knot", lambda rest: rest == "", since)
    laid = laid_since(shell, started, "onScreen", "notices")
    # Knot's coming asked for its try in these words, which Ruff's below must not.
    asked = shell.said_since(since)[0]
    assert "laying ahead asked" in asked, f"Knot's coming asked for no try to lay it: {asked}"
    unmade = [place for place, rows in laid.items() if rows < 1]
    assert not unmade, f"{unmade} said laid ahead with no row made for the notice: {laid}"
    shown = shell.showing()
    assert not shown["open"], f"laying the notice's row ahead opened the launcher: {shown}"
    assert shown.get("kept"), f"home wasn't held once the notice's row was laid: {shown}"
    assert shown["rows"] == home, f"home wasn't put back as it stood: {home} to {shown['rows']}"
    assert latest(openings(shell)) == timed, "laying the notice's row ahead timed an opening"
    shell.take_notices()
    opening = presented_after(shell, timed + 1)
    assert opening["into"] == "onScreen", f"the opening wasn't into those on screen: {opening}"
    assert opening.get("kept"), f"Super+N onto a notice laid ahead was made whole: {opening}"
    shell.launcher_ready()
    shell.launcher_until(lambda shown: shown["rows"] == ["Knot"])
    shell.close_launcher()
    shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
    again = shell.mark()
    shell.as_account("notify-send --expire-time=60000 'Ruff' 'come since'")
    shell.reported_after("shows card Ruff", "laid ahead already", lambda rest: rest == "", again)
    shell.take_notices()
    shell.launcher_ready()
    shell.close_launcher()
    shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
    since_ruff = shell.said_since(again)[0]
    owed = "laying ahead asked" in since_ruff or layings(since_ruff)
    assert not owed, f"a notice come with each place laid ahead still owed a try: {since_ruff}"
    shell.as_account("qs ipc call notices putAway")
    shell.notices_gone()


def test_a_notice_come_to_an_open_launcher_is_laid_once_it_shuts(shell: Shell) -> None:
    """A notice come while the card is up is laid as it falls clear, and one there at a start too.

    Laying takes the card from home for a turn, so a try that finds it up is put off, and asked
    again as the card falls clear: left there, a notice come while Joel had the launcher open
    would be laid by his first Super+N onto it, as before. The card here closes on a copy, which
    leaves it marked as fading until the next opening, so a try that waited on that mark never
    laid one come after a copy. One still on screen as the shell starts comes to it without
    being said to come, so it's laid as the shell's places are kept.
    """
    shell.restart()
    shell.unshared()
    shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
    launcher_on_niri.warmed(shell)
    shell.answer("1000*1000")
    # It stays on screen across the restart below, so it's given longer than that takes. The
    # try waited on is the one after it's said to show, so Godwit's own, not one the opening
    # owed (the case above).
    since = shell.mark()
    shell.as_account("notify-send --expire-time=300000 'Godwit' 'come to an open card'")
    tries = shell.reported_after(
        "shows card Godwit", "laying ahead put off", lambda rest: rest == "", since
    )
    assert not layings(tries), f"a notice's row was laid ahead under an open card: {tries}"
    # Why is in the journal, where a late first laying is looked into: once, so read from the
    # shell's start, as the start's own try may have found this card up too.
    noted = launcher_on_niri.logged_since(shell, shell.launched)
    why = "launcher: laying ahead put off, the card is up"
    assert why in noted, f"the journal never said {why!r}:\n{shell.tail()}"
    with shell.told("parted copied"):
        shell.send_key("ret")
    shell.reported(LAID_AHEAD, lambda rest: laid_ahead(rest).get("onScreen", 0) >= 1, since)
    shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
    started = shell.mark()
    shell.restart()
    shell.unshared()
    launcher_on_niri.warmed(shell)
    shell.reported(LAID_AHEAD, lambda rest: laid_ahead(rest).get("onScreen", 0) >= 1, started)
    shown = shell.showing()
    assert not shown["open"], f"laying a notice there at the start opened the launcher: {shown}"
    assert shown.get("kept"), f"home wasn't held once that notice's row was laid: {shown}"
    shell.as_account("qs ipc call notices putAway")
    shell.notices_gone()


def test_a_kept_opening_wakes_its_sources_a_frame_apart(shell: Shell) -> None:
    """A kept opening's sources wake a few a frame once it's filled in, home's first row's first.

    Woken at once as it filled in, they held Joel's shell 195 to 220 ms past its first frame,
    each key in that time waiting on them (2026-11-10). A slice ends once it's run past its
    budget, so every one but the last says it did, and each source wakes once. A quick builder
    wakes them all in one slice, which would leave no slice but the last to say so, so each
    source here charges its slice the whole budget (wakeEachAlone): a slice held to its budget
    wakes one, and one that isn't wakes more.
    """
    woke: list[Json] = []
    shell.as_account(shell.ipc("wakeEachAlone", "true"))
    try:
        nth = opened_from_kept(shell)["nth"]

        def slept(_: Json) -> bool:
            woke[:] = [each for each in openings(shell) if each.get("nth") == nth]
            return bool(woke) and "slices" in woke[0]

        shell.launcher_until(slept)
    finally:
        shell.as_account(shell.ipc("wakeEachAlone", "false"))
    # No refresh but a key's or an act's own is made between a slice and the frame that draws it.
    beside = json.loads(shell.as_account(shell.ipc("made")))["beside"]
    assert beside == 0, f"{beside} refreshes were made between a slice and its frame: {woke}"
    # A refresh held for home's finding or a slice's sources is a slice of its own, with no budget.
    slices = [each for each in cast("list[Json]", woke[0]["slices"]) if not each.get("refreshed")]
    names = [name for each in slices for name in each["woke"]]
    assert names[:1] == ["on"], f"home's first row's source didn't wake first: {slices}"
    assert len(names) == len(set(names)), f"a source woke twice: {slices}"
    assert all(len(each["woke"]) == 1 for each in slices), f"a slice woke more: {slices}"
    assert len(slices) > 1, f"the sources woke in one slice: {slices}"
    assert all(each["spent"] for each in slices[:-1]), f"a slice ended before its budget: {slices}"
    assert not slices[-1]["spent"], f"the last slice said it ended on its budget: {slices}"
    # Where the waking ends, by the shell's own word: in a turn that wakes none, a wait on.
    assert woke[0]["endedApart"] is True, f"the waking ended in its last slice's turn: {woke}"
    # The fill, its find and each slice take the daemons' lines' share of the thread while the
    # opening is felt, so a line read behind one waits for the thread to rest: the shell names
    # those it charged, in order. The felt watch may end before the last of this many slices,
    # so not each slice is.
    charged = cast("list[str]", woke[0].get("charged", []))
    assert charged[:2] == ["fill", "find"], f"the fill, then its find, weren't charged: {woke}"
    assert "slice" in charged[2:], f"no slice of the waking was charged to the share: {woke}"
    ran = charged.count("slice") + charged.count("refresh")
    assert ran <= len(woke[0]["slices"]), f"more slices were charged than ran: {woke}"


def test_what_waits_on_one_frame_runs_a_turn_apart(shell: Shell) -> None:
    """Three that wait on one frame run in three turns of the loop, and need no frame for it.

    Everything due at a swap ran in the turn that heard it, and one such turn of 22 ms held
    his opening of 22:53:51 on 2026-12-10 from his keys. The shell gives each of three a turn
    of its own and reports the turn each ran in, counted from the ask, so turns are read and
    no time. First with niri held, handed over as a swap's handler hands what it heard: the
    two after the first must come by the loop alone, as niri sends no frame to a surface it
    needn't draw and what waited for one waited 6,962 ms (2026-11-13). Then waiting on a real
    frame, a key drawing it, which shows the swap hands them to the same rule.
    """

    def turns_of(road: str) -> list[int]:
        turns: list[int] = []

        def told(said: str) -> bool:
            turns[:] = [int(turn) for turn in said.split()]
            return True

        since = shell.mark()
        shell.as_account(shell.ipc("frameWorkTried", road))
        if road == "swap":
            shell.type_in("b")
        shell.reported("three that waited on one frame ran in turns ", told, since)
        return turns

    opened_from_kept(shell)
    try:
        with launcher_on_niri.niri_held():
            held = turns_of("turn")
        swapped = turns_of("swap")
    finally:
        shell.close_launcher()
    assert held == [1, 2, 3], f"with no frame coming, the three ran in turns {held}"
    after = [turn - swapped[0] for turn in swapped]
    assert after == [0, 1, 2], f"waiting on one frame, the three ran in turns {swapped}"


def test_an_opening_told_of_its_frame_a_turn_later_says_its_drawing_apart(shell: Shell) -> None:
    """An opening told of its first frame a turn after its swap says its drawing apart still.

    What waits on a frame runs in the turn that hears its swap only while that turn has room,
    and an opening on a loaded builder was told a turn later: its line said no drawing apart,
    and the first chord's case above failed on it once (2026-12-15). The frame here is drawn
    on the shell's own thread, which keeps the swap's time after the shell's handler heard it,
    so read a turn later the time kept made the hearing come before the swap. The shell has
    one wait ahead of the opening's own and gives each a turn of its own, so the opening is
    told a turn later on every run and no load is waited for; that wait holds its turn two
    milliseconds, since a swap kept a fifth of a millisecond after it was heard rounded to
    none and said its split under the old rule too.
    """
    shell.unshared()
    shell.launcher_until(lambda shown: shown.get("kept"))
    since = shell.mark()
    shell.as_account(shell.ipc("frameWorkTried", "opening"))
    try:
        opened_from_kept(shell)
        shell.reported("one waited ahead of an opening's frame", lambda _: True, since)
        said = said_of_chords(shell, since).splitlines()
    finally:
        shell.close_launcher()
    took = [line for line in said if "opening took" in line]
    assert took, "the opening said nothing of its time"
    assert DRAWING_SPLIT.search(took[-1]), (
        f"an opening told of its frame a turn later didn't say its drawing apart: {took[-1]}"
    )


def test_a_kept_opening_finds_home_again_in_a_slice_of_its_own(shell: Shell) -> None:
    """A kept home's fill finds home again, and joins, in a slice of its own after the fill.

    Inside `open` they were a third of the fill's 14 ms on a builder, and the fill's "opening"
    held a median 27 ms of 32 of Joel's 53 longest stalls before he could type (H6EDLC,
    2026-11-18). The card shows home as kept until then, and a key or a click before it finds
    home first, so it acts on home found now; with neither, the slice finds it. A source's
    refresh waits for it, which no change here times into that window, so the storm's retitles
    in desktop-keeps-pace are what reach it.
    """
    nth = opened_from_kept(shell)["nth"]
    woke: list[Json] = []

    def slept(_: Json) -> bool:
        woke[:] = [each for each in openings(shell) if each.get("nth") == nth]
        return bool(woke) and "slices" in woke[0]

    shell.launcher_until(slept)
    assert woke[0].get("fillJoined") == 0, f"the fill joined the choices inside `open`: {woke}"
    assert woke[0].get("foundBy") == "slice", f"home wasn't found in a slice of its own: {woke}"
    assert cast("int", woke[0].get("foundJoined", 0)) >= 1, f"the slice never joined: {woke}"
    # A slice runs once a frame is drawn, or the fallback's 33 ms, so never as the fill ends;
    # one inside `open` shows as fillJoined above, as the fill's own clock starts after it.
    assert cast("int", woke[0]["foundFrom"]) >= 1, f"home was found as the fill ended: {woke}"
    # Searched again, not only joined, as the kept rows it shows till then list keys either way:
    # the fill says its rows once the slice has found home, and says what found them, which the
    # storm's check holds to the first frame's; found with nothing changed, they stand there.
    assert woke[0].get("filledFoundBy") == "slice", f"the slice didn't find home again: {woke}"
    shown, filled = cast("Json", woke[0]["shown"]), cast("Json", woke[0]["filled"])
    assert (filled["keys"], filled["at"]) == (shown["keys"], shown["at"]), (
        f"found again, home's rows or cursor moved: {woke}"
    )
    # Its time is a slice's, and the sources' first slice comes after it, so the finding is never
    # read as their first wait: the longest wait is the finding's own from the fill, or one
    # after it.
    found = cast("int", woke[0]["foundTook"])
    slices = cast("list[Json]", woke[0]["slices"])
    # Each is rounded alike, so the longest is the finding's or a source slice's exactly.
    longest = max([found] + [cast("int", one["took"]) for one in slices])
    assert woke[0]["longestSlice"] == longest, f"the finding went uncounted: {woke}"
    # The sources' first wakes on the frame after, or the fallback's 33 ms, never in the same
    # slice. The shell says so by the frame or fallback each ran behind, not their times, which
    # are rounded and can stand close when the next frame comes soon after a long find.
    assert woke[0]["foundAlone"] is True, f"a source woke in the finding's slice: {woke}"
    befores = [{"from": woke[0]["foundFrom"], "took": found}, *slices]
    waits = [cast("int", woke[0]["foundFrom"])] + [
        cast("int", one["from"]) - cast("int", before["from"]) - cast("int", before["took"])
        for before, one in zip(befores, slices, strict=False)
    ]
    assert abs(cast("int", woke[0]["longestWake"]) - max(waits)) <= WAKE_ROUNDED_MS, (
        f"the sources' waits weren't counted from the finding's end: {woke}"
    )


def test_a_kept_openings_sources_wake_though_no_frame_comes(shell: Shell) -> None:
    """Held from drawing as its sources wake, a kept opening wakes the rest without a frame.

    Each slice waited for the frame drawing the one before, and Joel's at 04:56:30 waited
    6,962 ms for one niri never asked for, until a key drew it (2026-11-13). Niri is held from
    once the opening says it's filled in, so no frame comes while the rest wake; tried a few
    times, as one that woke whole before niri was held shows nothing. Each source charges its
    slice the whole budget (wakeEachAlone), so a quick builder can't wake them all in one slice
    that waits for no frame.
    """

    def woken_held(timed: int) -> Json:
        each: list[Json] = []

        def filled(_: Json) -> bool:
            each[:] = openings(shell)
            return latest(each) > timed and "filled" in each[-1]

        def slept(_: Json) -> bool:
            woke = [one for one in openings(shell) if one.get("nth") == each[-1]["nth"]]
            return bool(woke) and "slices" in woke[0]

        # Every source wakes with niri held, as Joel's niri held its frame: a slice that waited
        # for a frame never ends here, and the wait fails on its guard. Read from the shell's
        # own calls alone, as niri answers nothing till it's let go.
        with launcher_on_niri.niri_held():
            shell.launcher_until(filled)
            shell.launcher_until(slept)
        return each[-1]

    shell.as_account(shell.ipc("wakeEachAlone", "true"))
    try:
        for _ in range(WAKES_HELD):
            shell.launcher_until(lambda shown: shown.get("kept"))
            timed = latest(openings(shell))
            since = shell.mark()
            told("toggle")
            deadline = time.monotonic() + launcher_on_niri.WAITING.total_seconds()
            while FILLED_SAID not in shell.log.read_bytes()[since:]:
                assert time.monotonic() < deadline, "the opening never said it was filled in"
                time.sleep(CLOSING_READ)
            opening = woken_held(timed)
            assert opening.get("kept"), f"the opening wasn't drawn from what was kept: {opening}"
            shell.close_launcher()
    finally:
        shell.as_account(shell.ipc("wakeEachAlone", "false"))


def test_the_closed_launcher_draws_nothing_as_windows_change(shell: Shell) -> None:
    """Closed, the launcher draws no frame as a window opens and closes.

    Kept at the card's size wholly off the screen, it drew a frame a second: niri answered each
    only after a second, and Qt took the surface for hidden until then and drew it again once
    shown, so a pixel of it stays on the screen.
    """
    drawn = frames_once_kept(shell)
    window = shell.opened("Godwit Notes")
    try:
        # The span measured, for the window's events to reach the shell, not a wait for an end.
        time.sleep(SETTLING_S)
    finally:
        shell.close(window)
    # The same span, for its closing.
    time.sleep(SETTLING_S)
    assert shell.frames() == drawn, f"closed, it drew {shell.frames() - drawn} frames"


def test_the_closed_launcher_draws_nothing_as_it_lets_its_closing_go(shell: Shell) -> None:
    """Closed inside a place, the launcher draws no frame as it lets go of what the closing held.

    A closing lets its steps go a quarter of a second after it (leaveSteps), makes its spots
    half a second after it, and their figures a minute after that, each while the card is off
    the screen but for a pixel, where nothing it draws is seen. Counted from once home is
    kept and drawn, since putting it back follows the closing at once.
    """
    shell.as_account(shell.ipc("toggle"))
    shell.launcher_ready()
    shell.type_in("programs", selecting="Programs")
    shell.step_in()
    since = shell.mark()
    shell.close_launcher()
    drawn = frames_once_kept(shell)
    shell.reported("spots made while closed ", lambda _: True, since)
    shell.reported("spots freshened while closed ", lambda _: True, since, FRESHENING)
    assert shell.frames() == drawn, f"closed, it drew {shell.frames() - drawn} frames"


def test_openings_make_only_the_notices_rows_that_came(shell: Shell) -> None:
    """Opened again and searched, the launcher makes only the notice rows of notices come since.

    Joel's first opening after a restart made 942 notices' rows in its settling (2026-11-10).
    That was the first making since the start: each row is kept by the key the notices daemon
    serves it by (ReadyRows.qml), so an opening makes none again and a new notice makes its own.
    Each is counted once its card has rested: a notice that rests is changed, so its row is
    made again, and one resting between openings made the second one 1 (merge-net's run at
    a1be64a0fc77, 2026-11-11).
    """

    def notices_rows() -> int:
        return int(json.loads(shell.as_account(shell.ipc("made")))["rows"].get("notices", 0))

    def searched(word: str) -> int:
        """Open home, search the notices for the word, close, and give the rows that made."""
        shell.launcher_until(lambda shown: shown.get("kept"))
        before = notices_rows()
        shell.as_account(shell.ipc("toggle"))
        shell.launcher_ready()
        settled(shell)
        shell.type_in(word, selecting=word)
        shell.close_launcher()
        return notices_rows() - before

    def sent(summary: str, body: str) -> None:
        """Send a notice, and give it once its card has shown and its time has run out."""
        with shell.told(f"rests {summary}"), shell.told(f"shows card {summary}"):
            shell.as_account(f"notify-send --expire-time=1000 '{summary}' '{body}'")

    for summary in ["Dunlin", "Sanderling"]:
        sent(summary, "a notice kept")
    searched("dunlin")
    again = searched("sanderling")
    sent("Turnstone", "a notice come since")
    came = searched("turnstone")
    assert again == 0, f"opened again with no notice come, it made {again} notices' rows"
    assert came == 1, f"one notice come, an opening made {came} notices' rows"


# Where spend-watch writes what the AI spend piece says (pieces/Spend.qml), which lights it in Now.
SPEND_STATUS = Path(os.environ["XDG_RUNTIME_DIR"]) / "spend-watch" / "status.json"


def spend_lit(*, lit: bool) -> None:
    """Write the AI spend piece's status as the watch does, lit in Now, or take it away."""
    if not lit:
        SPEND_STATUS.unlink(missing_ok=True)
        return
    said = {"value": "$148 today", "badge": "", "hint": "$148 today", "context": ""}
    status = {"v": 1, "heartbeat": time.time(), "active": True, "role": "text"}
    status |= {"wants": False, "title": "AI spend", "open": said, "quiet": said, "actions": []}
    SPEND_STATUS.parent.mkdir(parents=True, exist_ok=True)
    SPEND_STATUS.write_text(json.dumps(status))


@contextlib.contextmanager
def on_ai_spend(shell: Shell) -> Iterator[None]:
    """Light Now's AI spend and select it, the launcher open on Now, then take it away."""
    spend_lit(lit=True)
    try:
        shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
        shell.as_account(shell.ipc("collection", "on"))
        shell.launcher_ready()
        shell.launcher_until(lambda shown: "AI spend" in shown["rows"])
        shell.down_to("AI spend")
        yield
    finally:
        spend_lit(lit=False)
    shell.close_launcher()


def test_return_on_a_piece_steps_into_its_place_with_the_card_up(shell: Shell) -> None:
    """Return on Now's AI spend steps into Spend where the card stands, never shutting it.

    A piece's act into a place of the launcher's own shut the card first, so the place opened
    whole from an ask, its sources' rows made again behind it. Two of Joel's openings into Spend
    from an ask, each as the card had just shut, were presented 73 and 90 ms from it
    (2026-12-02, 20:48 and 20:52). The card's closing is reported as it turns, before the act
    runs, so a step that shut it says so by the time Spend is shown.
    """
    with on_ai_spend(shell):
        since = shell.mark()
        shell.send_key("ret")
        shell.launcher_until(lambda shown: shown["open"] and shown["path"][-1:] == ["AI Spend"])
        said, _ = shell.said_since(since)
    assert "closing" not in said, f"Return on AI spend shut the card to step into Spend: {said}"


def test_tab_on_a_piece_with_one_way_in_opens_no_step(shell: Shell) -> None:
    """Tab on Now's AI spend, whose one act goes into Spend, steps into no list of that one act.

    Marked as a setting, a way into a place held its own act, so Tab stepped into a list of one,
    led by an act that closed the card (#8012's round). A row with nothing under it opens no
    step (Joel, 2026-11-11: "if they have nothing under them, we shouldn't open a submenu for
    them"), so Now is still all that's held. AI spend is Now's last row, where a Tab that opens
    no step has no row to go on to, so Up follows it, and keys are taken in order: once Up has
    moved off AI spend, Tab was taken before it.
    """
    with on_ai_spend(shell):
        shown = shell.showing()
        rows = shown["rows"]
        # Twenty rows are told at most, so the last told is the last only with as many held.
        last = rows[-1:] == ["AI spend"] and shown["count"] == len(rows)
        assert last, f"Tab would go on from AI spend to a row under it: {shown}"
        shell.send_key("tab")
        shell.send_key("up")
        shell.launcher_until(lambda shown: (shown["selected"] or {}).get("name") != "AI spend")
        held = shell.showing()["held"]
    assert held == ["now"], f"Tab on AI spend stepped into it: {held}"


def test_for_you_makes_only_the_rows_whose_source_changed(shell: Shell) -> None:
    """Opened into For You again, and told a notice while open, it makes only what changed.

    Opening into For You again with nothing come made Time's 7 rows, Today's 10 and Location's
    (2026-11-11): each opening placed the time anew, and Location's row was made anew as Now
    was wanted again. Each is kept now while it says the same, so a kept opening makes none of
    them, and a notice heard while it's open makes the one row of the source it came to:
    Desktop's, which holds the notices unread (Y2YBTS, 2026-11-11). Each reopening comes once
    the closing before it has made its spots, as Joel's do: reopened within half a second, one
    made Desktop's two rows inside once, as they're first listed.
    """

    def made() -> dict[str, int]:
        return cast("dict[str, int]", json.loads(shell.as_account(shell.ipc("made")))["rows"])

    def since(before: dict[str, int]) -> dict[str, int]:
        now = made()
        return {
            name: now[name] - before.get(name, 0) for name in now if now[name] > before.get(name, 0)
        }

    def in_for_you() -> None:
        shell.launcher_until(lambda shown: shown.get("kept"))
        shell.as_account(shell.ipc("collection", "on"))
        shell.launcher_ready()
        shell.launcher_until(lambda shown: "For You" in shown["rows"])
        shell.down_to("For You")
        shell.step_in()
        shell.launcher_until(lambda shown: shown["held"][-1:] == ["For You"])
        settled(shell)

    def shut() -> None:
        """Close, and wait for what the closing makes half a second on (spotsLater)."""
        since_closing = shell.mark()
        shell.close_launcher()
        shell.reported("spots made while closed ", lambda _: True, since_closing)

    def within_a_minute(act: Callable[[], dict[str, int]]) -> dict[str, int]:
        """Give the rows the act made, done again once if a minute turned, which remakes some.

        A turn counts if the clock says one came, or if the shell said it heard one, however
        late: a shell that heard the turn after the clock's slack made Time's and Today's rows
        again rightly, and failed the case (Y2YBTS, 2026-11-11, at 0cb9591c). Each try begins
        early in a minute (MINUTE_BEGUN), so one only a turned clock remade is rare.
        """
        for _ in range(2):
            minute_begun()
            began = time.time()
            heard_from = shell.mark()
            made_by_it = act()
            turned = MINUTE_TURNED in shell.said_since(heard_from)[0]
            same = int((began - CLOCK_SLACK) // 60) == int((time.time() + CLOCK_SLACK) // 60)
            if same and not turned:
                break
        return made_by_it

    def reopened() -> dict[str, int]:
        """Open For You and open it again, giving what the second made.

        The minute is read before the first of the two places the time, since one turning
        between them remakes the time rightly, which a minute read only around the second
        missed (Y2YBTS, 2026-11-11, at 1f562159).
        """
        shut()
        in_for_you()
        shut()
        before = made()
        in_for_you()
        return since(before)

    def notified() -> dict[str, int]:
        before = made()
        with shell.told("shows card Whimbrel"):
            shell.as_account("notify-send --expire-time=1000 'Whimbrel' 'a notice heard open'")
        settled(shell)
        return since(before)

    in_for_you()
    again = within_a_minute(reopened)
    heard = within_a_minute(notified)
    shell.close_launcher()
    assert again == {}, f"opened into For You again with nothing come, it made {again}"
    assert heard == {"on": 1}, f"a notice heard in For You made {heard}, not Desktop's row"


CHANGES_SAID = " from the line, the slowest "  # a close's line for each place's timed changes


def test_a_reopening_with_nothing_changed_times_no_change(shell: Shell) -> None:
    """A kept opening times no change when nothing changed (watches' answers were, 2026-11-11)."""
    window = shell.opened("Tern Notes")
    try:
        for _ in range(2):
            opened_from_kept(shell)
            settled(shell)
            since = shell.mark()
            shell.close_launcher()
    finally:
        shell.close(window)
    said = shell.log.read_bytes()[since:].decode(errors="replace").splitlines()
    timed = [line for line in said if CHANGES_SAID in line]
    assert timed == [], f"a reopening timed what its watches caught up on: {timed}"


# How many times the shell is restarted back to back, as five switches in half an hour did
# on 9 November, after which the launcher stopped taking keys.
RESTARTS = 5


def test_the_launcher_takes_keys_after_each_of_five_restarts(shell: Shell) -> None:
    """Restarted five times running, as switches restart it, the launcher opens and takes keys.

    A switch restarts the shell while niri, its daemons and Joel's windows go on, and on 9
    November the launcher stopped taking keys after five switches in half an hour, so switches
    were held 30 minutes apart (update-to-main's follow.rs). Each restart here is followed by an
    opening from the chord's socket, as Joel's chord opens it, and a word typed and found.
    """
    for restart in range(1, RESTARTS + 1):
        shell.restart()
        told(f"toggle @{time.time():.6f}")
        shell.launcher_ready()
        shell.send_chars("agents")
        try:
            shell.launcher_until(
                lambda shown: (
                    shown["typed"] == "agents" and (shown["selected"] or {}).get("name") == "Agents"
                )
            )
        except (AssertionError, launcher_on_niri.ShowingError) as failed:
            message = f"after restart {restart} of {RESTARTS}, typing found nothing: {failed}"
            raise type(failed)(message) from failed
        shell.close_launcher()
