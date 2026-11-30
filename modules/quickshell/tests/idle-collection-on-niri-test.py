"""An open launcher collects while nobody's at it, so the next key has no collection in it, on niri.

modules/quickshell/checks/shell.nix runs this through pytest inside tests/lib/nested-niri.sh, with
the shell launcher_on_niri.py starts. The room is left as the launcher is asked to open, so a long
opening grows until Qt's collector starts at the room's edge, wherever the next key is: walking 45
drawers twenty times over, six keys had the collector in them, 107 ms of it, the most 33 ms of a
45 ms key (2026-11-28). Launcher.qml's collectIdle collects instead once nobody's pressed, clicked
or scrolled for 700 ms and the chunks have grown 8 MB since the room was left
(launcher/Collector.js's idleCollectionDue, which tests/pacing.qml holds in Qt's engine), in Qt's
own slices, so a key pressed while it runs waits for a slice rather than the whole collection.

Here On is opened and its drawers walked, a rest after every few, until a rest says a collection
came; the walk's keys come closer together than 700 ms, so none comes while it walks, and each
collection must begin 700 ms after the last key heard before it and after the opening's first
frame, as the framed IPC says them. The next key must then give the collector no share, its chunks
short of the 8 MB the next collection waits for. Its share is read from the launcher's framed IPC,
the figure a key's line says, since a line is said only past 8 ms and the keys after a collection
here came quicker (2026-11-28).

Then a chord into On while it's open, a moment after the last key, must hold the next collection
off 700 ms from itself, since the chord reaches niri rather than the shell (#7457's council,
2026-11-28). Last, keys are aimed at a collection's start until a few land while one runs. Each
key heard inside one must be marked as pressed into it, as its line and the closing's count say
(Collector.idleInto), and none may give the collector more than that collection's longest slice.
A key lands between slices only after the first: of twelve aimed into collections of 23-42 ms
over 4 slices, the longest 11-18 ms, five were heard 11-12 ms in and gave them 1.1-11 ms, one
slice at most, and seven weren't heard until theirs ended, as behind gc() (2026-11-28). What each
waited from its sending is said, not held, since wtype's keys carry no press stamp and their
sending is only estimated.
"""

from __future__ import annotations

import json
import re
import statistics
import time
from typing import TYPE_CHECKING

import launcher_on_niri

if TYPE_CHECKING:
    from collections.abc import Callable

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
# What a collection waits for (Collector.js's IDLE_QUIET_MS and IDLE_GROWN_MB), and how often
# collectIdle's timer looks, from when it began looking.
QUIET_MS, GROWN_MB, TICK_MS = 700, 8, 100
# How much sooner than a key's heard a collection's quiet may count from. The shell counts it from
# the key as its event filter hears it (KeyTimes.lastInputHeard), before Qt hands the key on, and
# the framed IPC's heard is stamped later, as the key's handler begins: collections of a right
# shell began 699.55 ms and 699 ms after a key's heard (2026-11-29). A shell missing a key is off
# by the keys' spacing, hundreds of milliseconds, and tests/pacing.qml holds the 700 ms itself.
DISPATCH_MS = 20
# How long after the last key the chord into On comes, well short of the 700 ms a collection
# waits for, so one held off from that key alone comes within 700 ms of the chord.
CHORD_AFTER_MS = 300
# How many keys are aimed at a collection's start, how far into it each is aimed, and how far
# past 8 MB the chunks grow first, so the collection has more to sweep and lasts longer.
AIMS, AIM_MS, AIMED_GROWN_MB, HITS = 24, 8, 16, 4
# How far past a collection's longest slice what a key gave it may read, since the two are timed
# over spans a little apart: a key that carried the longest read 10.93 ms of its 10.9 (2026-11-28).
SLICE_SLACK_MS = 0.5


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


def came_quiet(now: Json, shell: Shell) -> None:
    """Fail unless each collection began 700 ms past the key before it and its first frame."""
    heard = [at for at in now["heard"] if at is not None]
    shown = now["shownFirst"]
    for cycle in now["idle"]:
        began = cycle["began"]
        before = max((at for at in heard if at < began), default=None)
        assert before is None or began - before >= QUIET_MS - DISPATCH_MS, (
            f"a collection began {began - before:.0f} ms after a key:\n{shell.tail()}"
        )
        # One before the opening's first frame was another opening's.
        assert began < shown or began - shown >= QUIET_MS, (
            f"a collection began {began - shown:.0f} ms after the first frame:\n{shell.tail()}"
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


def next_ended(shell: Shell, seen: int) -> Json:
    """Wait until a collection after the first so many has ended, and give the framed IPC then."""
    deadline = time.monotonic() + launcher_on_niri.WAITING.total_seconds()
    while True:
        now = framed(shell)
        if sum(cycle["end"] >= 0 for cycle in now["idle"]) > seen:
            return now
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
    opened_on(shell)
    collected: list[str] = []
    walked = 0
    while not collected and walked < MOST:
        drawers_walked(shell, BATCH)
        walked += BATCH
        came_quiet(framed(shell), shell)
        time.sleep(REST)
        collected = IDLE.findall(launcher_on_niri.logged_since(shell, mark))
    assert collected, f"no collection came while idle in {walked} drawers:\n{shell.tail()}"
    came_quiet(framed(shell), shell)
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
    """Chord into On while it's open and grown 8 MB, and see no collection within 700 ms."""
    opened_on(shell)
    now = grown(shell)
    seen = sum(cycle["end"] >= 0 for cycle in now["idle"])
    time.sleep(max(0.0, last_heard(now) + CHORD_AFTER_MS - now_ms()) / 1000)
    asked = now_ms()
    shell.as_account(shell.ipc("collection", "on"))
    after = next_ended(shell, seen)
    came_quiet(after, shell)
    began = after["idle"][seen]["began"]
    with capsys.disabled():
        print(f"after the chord: a collection {began - asked:.0f} ms after it", flush=True)
    assert began - asked >= QUIET_MS, (
        f"a collection began {began - asked:.0f} ms after a chord into On:\n{shell.tail()}"
    )


def test_a_key_pressed_into_a_collection_is_marked(
    shell: Shell, capsys: pytest.CaptureFixture[str]
) -> None:
    """Aim keys at collections' starts, and see each heard inside one marked and kept to a slice."""
    opened_on(shell)
    keys = ("down", "up")
    sent_to_heard = []
    for key in keys + keys:
        sent = now_ms()
        sent_to_heard.append(last_heard(key_framed(shell, key)) - sent)
    latency = statistics.median(sent_to_heard)
    tries: list[str] = []
    hits: list[tuple[Json, Json, float]] = []
    for aim in range(AIMS):
        now = grown(shell, AIMED_GROWN_MB)
        # The timer looks every 100 ms from its last look, and the launcher's showing counts as
        # heard (Collector.idleQuietFrom).
        ticked, due = now["ticked"], max(last_heard(now), now["shown"]) + QUIET_MS
        due = ticked + TICK_MS * -((ticked - due) // TICK_MS)
        time.sleep(max(0.0, due + AIM_MS - latency - now_ms()) / 1000)
        sent = now_ms()
        after = key_framed(shell, keys[aim % len(keys)])
        came_quiet(after, shell)
        heard, arrived = last_heard(after), sent + latency
        inside = running_at(after["idle"], heard) is not None
        marked = after["marked"] - now["marked"]
        assert marked == int(inside), (
            f"a key heard {'inside' if inside else 'outside'} a collection was marked {marked}"
            f" times: {after['idle'][-1]}"
        )
        cycle = running_at(after["idle"], heard) or running_at(after["idle"], arrived)
        tries.append(f"{heard - due:+.1f}")
        if cycle is not None:
            hits.append((cycle, after, arrived))
        if len(hits) == HITS:
            break
    said = [
        f"heard {last_heard(after) - cycle['began']:.1f} ms into"
        + (
            f" {cycle['end'] - cycle['began']:.1f} ms of {cycle['slices']} slices, the longest"
            f" {cycle['longest']:.1f},"
            if cycle["end"] >= 0
            else " one still running,"
        )
        + f" after {max(0.0, last_heard(after) - arrived):.1f} ms waiting by its sending,"
        f" {after['collecting']} ms of the collector once heard"
        for cycle, after, arrived in hits
    ]
    with capsys.disabled():
        print(
            f"keys pressed into a collection: {'; '.join(said)}; sending to hearing"
            f" {[round(ms, 1) for ms in sent_to_heard]} ms; heard from the look aimed at:"
            f" {', '.join(tries)} ms",
            flush=True,
        )
    assert hits, f"no key was pressed into a collection in {AIMS} tries"
    for cycle, after, _ in hits:
        if cycle["end"] >= 0:
            assert after["collecting"] <= cycle["longest"] + SLICE_SLACK_MS, (
                f"a key pressed into a collection gave it {after['collecting']} ms once heard,"
                f" past its longest slice of {cycle['longest']:.1f} ms"
            )
