"""An open launcher collects while nobody's at it, so the next key has no collection in it, on niri.

modules/quickshell/checks/shell.nix runs this through pytest inside tests/lib/nested-niri.sh, with
the shell launcher_on_niri.py starts. The room is left as the launcher is asked to open, so a long
opening grows until Qt's collector starts at the room's edge, wherever the next key is: walking 45
drawers twenty times over, six keys had the collector in them, 107 ms of it, the most 33 ms of a
45 ms key (2026-11-28). Launcher.qml's collectIdle collects instead once nobody's pressed, clicked
or scrolled for 700 ms and the chunks have grown 8 MB since the room was left
(launcher/Collector.js's idleCollectionDue, which tests/pacing.qml holds in Qt's engine), in Qt's
own slices, so a key pressed while it runs waits for a slice rather than the whole collection.

No case here judges a time, by its own clock or the shell's: whether 700 ms is quiet enough is
tests/pacing.qml's, in Qt's engine, and each case here holds only what the stamps' order and the
shell's counts say, since a loaded builder stretches any time (Joel, 2026-11-29: "test should
never be coupled with timing"). Here On is opened and its drawers walked, a rest after every few,
until a rest says a collection came. Each collection must have counted its quiet from the last
key the shell heard before it, which its event filter hears before the key's handler stamps it,
so no sooner than the key before that one's stamp. The next key must then give the collector no
share, its chunks short of the 8 MB the next collection waits for. Its share is read from the
launcher's framed IPC, the figure a key's line says, since a line is said only past 8 ms and the
keys after a collection here came quicker (2026-11-28).

Then a chord into On while it's open must count as heard, so the next collection counts its
quiet from no sooner than the chord, since the chord reaches niri rather than the shell (#7457's
council, 2026-11-28). Both cases after the first hold the idle timer's collections off while
they grow the chunks (holdIdle), since on a loaded builder their keys and calls came slower
than 700 ms apart, so collections nobody asked for left the room between them and the chunks
never grew (2026-11-30). Last, the launcher is asked to begin a collection on the next input it
hears (collectOnNextInput), before Qt hands that input on, and a key is pressed: heard inside
the collection, it must be marked as pressed into it, as its line and the closing's count say
(Collector.idleInto), and keys heard outside one must not be. Keys aimed by the clock at the
timer's start missed all 24 tries on a loaded builder, heard 44 to 86 ms before it (2026-11-29).
What each such key gave the collector is said, not held, since it's a speed: of twelve pressed
into collections of 23-42 ms over 4 slices, the longest 11-18 ms, five gave them 1.1-11 ms, one
slice at most (2026-11-28).
"""

from __future__ import annotations

import contextlib
import json
import re
import time
from typing import TYPE_CHECKING

import launcher_on_niri

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator

    import pytest
    from launcher_on_niri import Json, Shell

shell = launcher_on_niri.shell

# Into a row's drawer and back out, as Joel's chords go (Ctrl+W then l or h).
INTO = "wtype -M ctrl -k w -m ctrl -k l"
OUT = "wtype -M ctrl -k w -m ctrl -k h"
# On's rows that draw no drawer, which the walk leaves, and those that do.
UNDRAWN = ("For You", "Location")
DRAWN = ("Time", "Date")
# How many drawers are walked between rests, and at most in all: 45 drawers made 25 to 30 MB of
# chunks in the nested shell, so the 8 MB a collection waits for comes in some 15.
BATCH, MOST = 5, 40
# How long each rest is, past the 700 ms a collection waits for, with the 100 ms its timer ticks.
REST = 1.2
# The line a collection while nobody's at it says (Collector.idleCollectedSaid).
IDLE = re.compile(r"launcher: collected idle in an opening in .*")
# How far the chunks must grow past where the room was left before a collection is due
# (Collector.js's IDLE_GROWN_MB).
GROWN_MB = 8
# How far past 8 MB the chunks grow before a collection is begun on a key, so it has more to
# sweep and runs over several slices, and how many keys are pressed for keys heard inside one: a
# collection small enough to end in its first slice ends before the key is heard.
ASKED_GROWN_MB, ASKED_KEYS = 16, 4


def drawer_of(shown: Json) -> Json:
    """Give what the launcher shows of its drawer, empty where it shows none."""
    return shown["drawer"] or {}


def drawer_titled(name: str) -> Callable[[Json], bool]:
    """Give a test passing once the drawer shown is the named row's."""
    return lambda shown: bool(drawer_of(shown).get("shown")) and drawer_of(shown)["title"] == name


def drawers_walked(shell: Shell, count: int) -> None:
    """Go into and back out of so many drawers, from the row the selection isn't on."""
    shown = shell.showing()
    drawn = tuple(row for row in shown["rows"] if row not in UNDRAWN)
    assert drawn == DRAWN, f"On's rows drawing drawers aren't {DRAWN}: {shown['rows']}"
    start = 1 if drawn[0] == (shown["selected"] or {}).get("name") else 0
    for at in range(start, start + count):
        name = drawn[at % len(drawn)]
        shell.down_to(name)
        shell.launcher_until(drawer_titled(name))
        shell.as_account(INTO)
        shell.launcher_until(lambda shown: drawer_of(shown).get("keys"))
        shell.as_account(OUT)
        shell.launcher_until(lambda shown: not drawer_of(shown).get("keys"))


def opened_on(shell: Shell) -> None:
    """Open On, as its chord does, and wait until its keys are drawn, in normal mode."""
    shell.as_account(shell.ipc("collection", "on"))
    shell.launcher_until(
        lambda shown: bool(shown["open"] and shown["keys"] and shown["held"][-1:] == ["now"])
    )
    shell.normal()


def framed(shell: Shell) -> Json:
    """Give the launcher's last keys' times, as its framed IPC says them."""
    said: Json = json.loads(shell.as_account(shell.ipc("framed")))
    return said


def now_ms() -> float:
    """Give the monotonic clock now in milliseconds, the clock the framed IPC says times on."""
    return time.monotonic() * 1000


def key_framed(shell: Shell, key: str) -> Json:
    """Press the key, and give what the framed IPC says once its frame alone is drawn."""
    before = int(framed(shell)["timed"])
    shell.send_key(key)
    deadline = time.monotonic() + launcher_on_niri.WAITING.total_seconds()
    while (now := framed(shell))["timed"] == before:
        assert time.monotonic() < deadline, f"the {key} key was never framed:\n{shell.tail()}"
        time.sleep(launcher_on_niri.POLL)
    assert now["timed"] == before + 1, f"{now['timed'] - before} keys framed for one"
    return now


def last_heard(now: Json) -> float:
    """Give when the launcher heard its last key, on the monotonic clock."""
    heard: float = now["heard"][-1]
    return heard


def quiet_from(cycle: Json) -> float:
    """Give when a collection counted its quiet from, as the shell did, on the monotonic clock."""
    began: float = cycle["began"]
    quiet: float = cycle["quiet"]
    return began - quiet


def came_quiet(now: Json, shell: Shell, since: float) -> None:
    """Fail unless each collection since the case began counted its quiet from its last key.

    The shell counts it from the last input its event filter heard (Collector.idleQuietFrom),
    before the key's handler stamps it heard, so it's no sooner than the stamp of the key before
    that one. A shell counting from its showing alone, or an older key, counts from before it.
    """
    heard = sorted(at for at in now["heard"] if at is not None)
    for cycle in now["idle"]:
        # One before the opening's first frame was another opening's, and one before the case
        # began an earlier case's, which that case judged.
        if cycle["began"] < max(now["shownFirst"], since):
            continue
        before = [at for at in heard if at < cycle["began"]]
        ahead = before[-2:-1]
        assert not ahead or quiet_from(cycle) > ahead[0], (
            "a collection counted its quiet from before the key ahead of its last:"
            f" {cycle}, keys heard {before[-2:]}:\n{shell.tail()}"
        )


def grown(shell: Shell, megabytes: float = GROWN_MB) -> Json:
    """Walk a drawer at a time until the chunks have grown so far since the room was left."""
    for _ in range(MOST):
        now = framed(shell)
        if now["chunks"] - now["chunksFrom"] >= megabytes:
            return now
        drawers_walked(shell, 1)
    message = f"the chunks never grew {megabytes} MB in {MOST} drawers:\n{shell.tail()}"
    raise AssertionError(message)


@contextlib.contextmanager
def idle_held(shell: Shell) -> Iterator[None]:
    """Hold the idle timer's collections off until the block ends (Launcher.qml's holdIdle)."""
    shell.as_account(shell.ipc("holdIdle", "true"))
    try:
        yield
    finally:
        shell.as_account(shell.ipc("holdIdle", "false"))


def ended_after(shell: Shell, after: float) -> tuple[Json, Json]:
    """Wait until a collection begun after the time has ended, and give it and the framed IPC."""
    deadline = time.monotonic() + launcher_on_niri.WAITING.total_seconds()
    while True:
        now = framed(shell)
        ended = [cycle for cycle in now["idle"] if cycle["began"] > after and cycle["end"] >= 0]
        if ended:
            return ended[0], now
        assert time.monotonic() < deadline, f"no collection came:\n{shell.tail()}"
        time.sleep(launcher_on_niri.POLL)


def running_at(cycles: list[Json], at: float) -> Json | None:
    """Give the collection running at the time, if one was."""
    for cycle in cycles:
        if cycle["began"] <= at and (cycle["end"] < 0 or at <= cycle["end"]):
            return cycle
    return None


def test_an_idle_opening_collects_between_keys(
    shell: Shell, capsys: pytest.CaptureFixture[str]
) -> None:
    """Walk On's drawers until a rest collects, then see the next key give the collector none."""
    mark = shell.mark()
    since = now_ms()
    opened_on(shell)
    collected: list[str] = []
    walked = 0
    while not collected and walked < MOST:
        drawers_walked(shell, BATCH)
        walked += BATCH
        came_quiet(framed(shell), shell, since)
        time.sleep(REST)
        collected = IDLE.findall(launcher_on_niri.logged_since(shell, mark))
    assert collected, f"no collection came while idle in {walked} drawers:\n{shell.tail()}"
    came_quiet(framed(shell), shell, since)
    with capsys.disabled():
        print(f"after {walked} drawers: {collected[-1]}", flush=True)
    now = key_framed(shell, "up")
    took = now["frames"][-1] - now["heard"][-1]
    collecting = now["collecting"]
    with capsys.disabled():
        print(f"the next key: {took:.1f} ms to its frame, {collecting} ms collecting", flush=True)
    assert collecting == 0, (
        f"the key after an idle collection gave the collector {collecting} ms of its {took:.1f}:"
        f"\n{shell.tail()}"
    )


def test_a_chord_into_a_place_holds_a_collection_off(
    shell: Shell, capsys: pytest.CaptureFixture[str]
) -> None:
    """Chord into On while it's open and grown 8 MB, and see the next collection count from it.

    The idle timer's collections are held off from before the opening until the chord's IPC call
    has returned, so the first the timer begins after the chord is the one that judges it, and it
    must count its quiet from no sooner than the call was made.
    """
    since = now_ms()
    with idle_held(shell):
        opened_on(shell)
        grown(shell)
        asked = now_ms()
        shell.as_account(shell.ipc("collection", "on"))
    cycle, after = ended_after(shell, asked)
    came_quiet(after, shell, since)
    with capsys.disabled():
        print(f"after the chord: {cycle}", flush=True)
    assert quiet_from(cycle) >= asked, (
        f"a collection after a chord into On counted its quiet from before it: {cycle},"
        f" the chord at {asked}:\n{shell.tail()}"
    )


def test_a_key_pressed_into_a_collection_is_marked(
    shell: Shell, capsys: pytest.CaptureFixture[str]
) -> None:
    """Begin a collection on a key's arrival, and see the key heard inside it marked into it.

    The launcher, asked, begins it as its event filter hears the key, before Qt hands the key
    on, so the key's handler hears it inside one unless the collection ended in its first
    slice, and then the key must go unmarked and another is tried after the next 16 MB. The idle
    timer's collections are held off throughout, so only the one asked for begins.
    """
    since = now_ms()
    keys = ("down", "up")
    hits: list[tuple[Json, Json]] = []
    with idle_held(shell):
        opened_on(shell)
        for at in range(ASKED_KEYS):
            now = grown(shell, ASKED_GROWN_MB)
            shell.as_account(shell.ipc("collectOnNextInput"))
            after = key_framed(shell, keys[at % len(keys)])
            came_quiet(after, shell, since)
            cycle = running_at(after["idle"], last_heard(after))
            marked = after["marked"] - now["marked"]
            assert marked == int(cycle is not None), (
                f"a key heard {'inside' if cycle else 'outside'} a collection was marked {marked}"
                f" times: {after['idle'][-1]}"
            )
            if cycle is not None:
                hits.append((cycle, after))
                break
    # What a key heard inside one gave the collector is a speed, said and not held.
    said = [
        f"heard {last_heard(after) - cycle['began']:.1f} ms into"
        + (
            f" {cycle['end'] - cycle['began']:.1f} ms of {cycle['slices']} slices, the longest"
            f" {cycle['longest']:.1f},"
            if cycle["end"] >= 0
            else " one still running,"
        )
        + f" {after['collecting']} ms of the collector once heard"
        for cycle, after in hits
    ]
    with capsys.disabled():
        print(f"keys pressed into a collection: {'; '.join(said)}", flush=True)
    assert hits, (
        f"no key was heard inside the collection begun on it in {ASKED_KEYS} tries:"
        f" {framed(shell)['idle']}\n{shell.tail()}"
    )
