"""Pictures of the margin's puppy on a real niri, for a look at it: a scratch run, never a gate.

modules/quickshell/checks/margin.nix runs this as the cat's own cases run, on a screen of the
laptop's size at its scale, and keeps niri's own screenshots as the check's result: the puppy
at rest by two letters, holding out one somebody waits on, fetching one from its bag, running
after her along the tops and over their gaps, waiting at her end of a column as she goes down a
stack, and lain. Nothing here asserts: a scene that fails says so in notes.txt and the next goes
on, since a check that failed would keep no picture at all.

Each move is pictured as fast as niri writes screenshots, from the key that starts it until the
pile lies again; index.txt says, for each picture, how long after the scene began it was asked
for and what the ledge last reported before and after (its drawing, where, its gesture). The
whole screen is kept for the stills and for the first picture of each drawing in a move; every
picture of a move is kept as a strip cut from the top of the screen down to under her.
"""

from __future__ import annotations

import json
import os
import shutil
import subprocess
import time
import traceback
from datetime import timedelta
from pathlib import Path
from typing import TYPE_CHECKING

import launcher_on_niri
import pytest
from launcher_on_niri import placed

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator

    from launcher_on_niri import Json, Shell

SITS = "sits cat "
OUT = Path(os.environ["out"])  # noqa: SIM112, the check's own result, as Nix names it
# How many times slower the theme plays every animation in this run.
SLOW = float(os.environ.get("PICTURED_SLOWDOWN", "1"))
# The one scene a run plays, by a word of its name; every scene with none.
ONLY = os.environ.get("PICTURED_ONLY", "")
# The screen's scale, the laptop's.
SCALE = 2
# A strip's least height, in the screen's pixels: 120 of the laptop's.
STRIP = int(os.environ.get("PICTURED_STRIP", "400"))
# The bursts a run pictures, by the first word of their names; every one with none.
BURSTS = os.environ.get("PICTURED_BURSTS", "")
# How many pictures a move may take, and how many megabytes the whole result.
MOST = 220
BUDGET = 70 * 1024 * 1024

began = time.monotonic()
notes: list[str] = []
index: list[str] = []
kept: dict[str, Json] = {}
# Each move's pictures, with what the ledge said after each: (scene, name, report or None).
moves: list[tuple[str, str, Json | None]] = []


def note(line: str) -> None:
    """Keep a line of what happened, with when, written at once."""
    notes.append(f"{time.monotonic() - began:7.1f}s {line}")
    OUT.mkdir(exist_ok=True)
    (OUT / "notes.txt").write_text("\n".join(notes) + "\n")
    (OUT / "index.txt").write_text("\n".join(index) + "\n")


@pytest.fixture(scope="module")
def shell() -> Iterator[Shell]:
    """Give the account's whole shell, started once, once its cat has said where it sits."""
    with launcher_on_niri.running() as started:
        try:
            started.reported(SITS, lambda _: True, 0, launcher_on_niri.STARTING)
        except AssertionError:
            note("the cat said nothing as the shell started")
        yield started
        try:
            shutil.copy(started.log, OUT / "shell.log")
        except OSError as failed:
            note(f"the shell's log wasn't kept: {failed}")


class Heard:
    """What the cat last reported, read on from where the last read stopped."""

    def __init__(self, shell: Shell) -> None:
        """Start reading from the log's end."""
        self.shell = shell
        self.mark = shell.mark()
        self.last: Json | None = None

    def now(self) -> Json | None:
        """Give her newest report that places her, reading what was said since the last read."""
        said, self.mark = self.shell.said_since(self.mark)
        for report in said:
            if not report.startswith(SITS):
                continue
            try:
                at = placed(report[len(SITS) :])
            except ValueError, json.JSONDecodeError:
                continue
            if at is not None:
                self.last = at
        return self.last


def out_from_her(at: Json, x: float) -> float:
    """Give how far out from her middle, in her drawing's pixels, a drawing put at x begins."""
    pixel = at["size"] / 32
    middle = at["x"] + at["size"] / 2
    if at["ledge"]["side"] > 0:
        return float((x - middle) / pixel)
    return float((middle - x) / pixel - 32)


def label(at: Json | None) -> str:
    """Say a report in a few words: the puppy's drawing and place, its gesture, the pile."""
    if at is None:
        return "nowhere"
    ledge = at["ledge"]
    puppy = ledge["puppy"]
    dog = "no puppy"
    if puppy is not None:
        dog = f"{puppy['pose']}@{out_from_her(at, puppy['x']):.0f} offers={puppy['offers']}"
    walk = " walking" if at.get("walk") else ""
    move = " moving" if at.get("move") else ""
    return (
        f"{dog} beat={ledge['beat'] or '-'} asked={ledge['asked']} letters={ledge['letters']} "
        f"lie={len(ledge['at'])} window={at.get('window')} y={at['y']}{walk}{move}"
    )


def rests(window: Json, letters: int, offers: bool | None = None) -> Callable[[Json | None], bool]:
    """Test she sits on this window with this many letters his to see and the puppy at rest."""

    def resting(at: Json | None) -> bool:
        if at is None or at.get("window") != window["id"] or at.get("walk") or at.get("move"):
            return False
        ledge = at["ledge"]
        if letters == 0:
            return bool(ledge["asked"] == 0 and ledge["puppy"] is None)
        return bool(
            ledge["asked"] == ledge["letters"] == letters
            and not ledge["beat"]
            and ledge["puppy"] is not None
            and (offers is None or ledge["puppy"]["offers"] == offers)
        )

    return resting


def waited(heard: Heard, test: Callable[[Json | None], bool], seconds: float, what: str) -> bool:
    """Wait until her newest report passes the test, and say whether it did in time."""
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        if test(heard.now()):
            return True
        time.sleep(0.05)
    note(f"NOT REACHED in {seconds:.0f} s: {what}; she last said: {label(heard.last)}")
    return False


def shot(shell: Shell, name: str) -> Path | None:
    """Have niri write its screen, in its own pixels, and give the file once it's written."""
    taken = OUT / f"{name}.png"
    shell.as_account(f"niri msg action screenshot-screen --show-pointer false --path {taken}")
    deadline = time.monotonic() + 15
    size = -1
    while time.monotonic() < deadline:
        if taken.exists() and taken.stat().st_size > 0:
            if taken.stat().st_size == size:
                return taken
            size = taken.stat().st_size
        time.sleep(0.01)
    note(f"niri wrote no screenshot {name}")
    return None


def still(shell: Shell, heard: Heard, name: str) -> None:
    """Keep one whole screen, saying what the ledge last reported."""
    before = label(heard.now())
    asked = time.monotonic() - began
    taken = shot(shell, name)
    size = taken.stat().st_size if taken else 0
    index.append(f"{name} at {asked:.2f}s, {size} bytes: {before} | after: {label(heard.now())}")
    note(f"still {name}")


def burst(
    shell: Shell,
    heard: Heard,
    scene: str,
    done: Callable[[Json | None], bool],
    longest: float,
) -> None:
    """Picture a move as fast as niri writes, until `done` and two more, or its time is up."""
    note(f"SWITCH {scene} begins at {time.monotonic() * 1000:.0f}")
    if BURSTS and scene.split("-")[0] not in BURSTS.split("+"):
        reached = waited(heard, done, longest, f"{scene}, unpictured, is at its rest")
        note(f"SWITCH {scene} ends at {time.monotonic() * 1000:.0f} reached={reached}")
        return
    start = time.monotonic()
    count, after_done = 0, 0
    while count < MOST and time.monotonic() - start < longest:
        name = f"{scene}-{count:03d}"
        before = label(heard.now())
        asked = time.monotonic() - start
        taken = shot(shell, name)
        at = heard.now()
        size = taken.stat().st_size if taken else 0
        index.append(f"{name} at {asked * 1000:.0f}ms, {size} bytes: {before} | after: {label(at)}")
        moves.append((scene, name, at))
        count += 1
        if done(at):
            after_done += 1
            if after_done > 2:
                break
    reached = "to its rest" if after_done else "NOT TO ITS REST"
    note(f"SWITCH {scene} ends at {time.monotonic() * 1000:.0f} reached={bool(after_done)}")
    note(f"burst {scene}: {count} pictures in {time.monotonic() - start:.1f} s, {reached}")


def scene(name: str, play: Callable[[], None]) -> None:
    """Play a scene, and say in the notes how it went rather than fail."""
    wanted = any(part in name for part in ONLY.split("+")) if ONLY else "frame-by-frame" not in name
    if name != "cut" and not wanted:
        return
    note(f"scene {name} begins")
    try:
        play()
    except BaseException:  # noqa: BLE001, a scene that fails must leave the pictures taken
        note(f"scene {name} FAILED:\n{traceback.format_exc()}")
    note(f"scene {name} ends")


def ask_waited(shell: Shell, on: bool) -> None:
    """Say whether somebody waits on the letters, by the scratch branch's own switch."""
    word = "yes" if on else "no"
    shell.as_account(f"qs -p {shell.folder} ipc call pictured waits {word}")


def test_the_screen_is_the_laptops_with_three_columns(shell: Shell) -> None:
    """Set the laptop's scale and open three columns a third of the screen wide each."""

    def play() -> None:
        heard = Heard(shell)
        shell.as_account(f"niri msg output winit scale {SCALE}")
        time.sleep(3)
        note("output: " + shell.as_account("niri msg --json focused-output").strip())
        for title in ("first", "second", "third"):
            kept[title] = shell.opened(f"the {title} top")
            shell.as_account("niri msg action set-column-width '33.333%'")
            time.sleep(1 + SLOW)
        waited(heard, rests(kept["third"], 0), 30 + 10 * SLOW, "she sits on the third top")
        time.sleep(2)
        note("windows: " + shell.as_account("niri msg --json windows").strip())
        still(shell, heard, "0-bare-three-columns")

    scene("setup", play)


def test_a_letter_comes_is_held_out_and_another_is_fetched(shell: Shell) -> None:
    """One letter lies; somebody waits, so it's held out; a second comes and is fetched."""

    def play() -> None:
        heard = Heard(shell)
        third = kept["third"]
        with shell.told("held Pat"):
            shell.as_account("notify-send --expire-time=1000 'Pat' 'call me'")
        waited(heard, rests(third, 1), 60 + 30 * SLOW, "one letter lies beside her")
        still(shell, heard, "a1-one-letter-at-rest")
        ask_waited(shell, True)
        waited(heard, rests(third, 1, offers=True), 30 + 20 * SLOW, "the letter is held out")
        still(shell, heard, "b1-one-letter-held-out")
        with shell.told("held Sam"):
            shell.as_account("notify-send --urgency=critical 'Sam' 'are you there?'")
        burst(shell, heard, "f-fetch", rests(third, 2, offers=True), 20 + 15 * SLOW)
        time.sleep(1)
        still(shell, heard, "b2-held-out-pile-beside")
        time.sleep(2)
        still(shell, heard, "b3-held-out-pile-beside")

    scene("letters", play)


def test_she_goes_two_columns_over_with_a_letter_in_its_jaws(shell: Shell) -> None:
    """She goes to the first top: it packs, runs and jumps after her with the waited letter."""

    def play() -> None:
        heard = Heard(shell)
        first = kept["first"]
        shell.as_account(f"niri msg action focus-window --id {first['id']}")
        burst(
            shell, heard, "d-after-her-letter-in-jaws", rests(first, 2, offers=True), 40 + 40 * SLOW
        )
        still(shell, heard, "b4-held-out-on-the-first-top")
        ask_waited(shell, False)
        waited(heard, rests(first, 2, offers=False), 30 + 20 * SLOW, "both letters lie, none held")
        time.sleep(1)
        still(shell, heard, "a2-two-letters-at-rest")
        time.sleep(3)
        still(shell, heard, "a3-two-letters-at-rest")

    scene("after her with a letter", play)


def test_she_goes_back_two_columns_with_the_pile_packed(shell: Shell) -> None:
    """She goes back to the third top: it packs, runs and jumps after her, its jaws empty."""

    def play() -> None:
        heard = Heard(shell)
        third = kept["third"]
        shell.as_account(f"niri msg action focus-window --id {third['id']}")
        burst(shell, heard, "c-after-her", rests(third, 2), 40 + 40 * SLOW)
        still(shell, heard, "a4-two-letters-on-the-third-top")

    scene("after her", play)


def test_she_climbs_a_stack_and_goes_down_it(shell: Shell) -> None:
    """A row goes under the third top; she climbs to the top and goes down, and it after her."""

    def play() -> None:
        heard = Heard(shell)
        third = kept["third"]
        lower = shell.opened("a row under the third top")
        kept["lower"] = lower
        waited(heard, rests(lower, 2), 60 + 40 * SLOW, "the pile lies on the new column")
        shell.as_account("niri msg action consume-or-expel-window-left")
        waited(heard, rests(lower, 2), 60 + 40 * SLOW, "the pile lies on the lower row")
        time.sleep(1)
        note("windows: " + shell.as_account("niri msg --json windows").strip())
        still(shell, heard, "e0-on-the-lower-row")
        shell.as_account(f"niri msg action focus-window --id {third['id']}")
        burst(shell, heard, "e-up-the-stack", rests(third, 2), 40 + 40 * SLOW)
        still(shell, heard, "e1-on-the-upper-row")
        shell.as_account(f"niri msg action focus-window --id {lower['id']}")
        burst(shell, heard, "e-down-the-stack", rests(lower, 2), 40 + 40 * SLOW)
        still(shell, heard, "e2-on-the-lower-row-again")
        time.sleep(1)
        shell.as_account(f"niri msg action focus-window --id {third['id']}")
        burst(shell, heard, "e-up-from-the-lower-row", rests(third, 2), 40 + 40 * SLOW)
        still(shell, heard, "e3-on-the-upper-row-again")
        time.sleep(1)
        shell.as_account(f"niri msg action focus-window --id {lower['id']}")
        burst(shell, heard, "e-down-the-stack-again", rests(lower, 2), 40 + 40 * SLOW)

    scene("the stack", play)


def keys_to(shell: Shell, window: Json) -> None:
    """Send the keys to a window."""
    shell.as_account(f"niri msg action focus-window --id {window['id']}")


def test_her_window_rides_cut_by_the_glass(shell: Shell) -> None:
    """Her column made too wide to show beside the next: the scroll leaves her window cut."""

    def play() -> None:
        heard = Heard(shell)
        lower, second = kept["lower"], kept["second"]
        shell.as_account("niri msg action set-column-width 80%")
        time.sleep(2)
        waited(heard, rests(lower, 2), 60 + 40 * SLOW, "the pile lies on her widened column")
        time.sleep(1)
        note("windows: " + shell.as_account("niri msg --json windows").strip())
        still(shell, heard, "h0-on-her-widened-column")
        keys_to(shell, second)
        burst(shell, heard, "h-rides-cut-by-the-glass", rests(second, 2), 40 + 40 * SLOW)
        still(shell, heard, "h1-on-the-second-top")

    scene("cut by the glass", play)


def test_two_columns_in_a_row_the_second_scrolling(shell: Shell) -> None:
    """Columns half the glass wide, as his are: two steps in a row, the second scrolls."""

    def play() -> None:
        heard = Heard(shell)
        first, second, third = kept["first"], kept["second"], kept["third"]
        for window in (third, second, first):
            keys_to(shell, window)
            time.sleep(0.5)
            shell.as_account("niri msg action set-column-width 50%")
            time.sleep(1 + SLOW)
        waited(heard, rests(first, 2), 90 + 40 * SLOW, "the pile lies on the first top")
        time.sleep(1)
        note("windows: " + shell.as_account("niri msg --json windows").strip())
        still(shell, heard, "i0-half-columns-on-the-first-top")
        for name, gap, over in (
            ("i-two-steps-he-is-packing", 0.9, (second, third)),
            ("i-two-steps-back-he-is-packing", 0.9, (second, first)),
            ("j-two-steps-he-is-running", 2.6, (second, third)),
            ("j-two-steps-back-he-is-running", 2.6, (second, first)),
            ("k-two-steps-at-a-tap", 0.25, (second, third)),
            ("k-two-steps-back-at-a-tap", 0.25, (second, first)),
        ):
            keys_to(shell, over[0])
            time.sleep(gap)
            keys_to(shell, over[1])
            burst(shell, heard, name, rests(over[1], 2), 40 + 40 * SLOW)
            time.sleep(2)
            still(shell, heard, f"{name}-at-rest")

    scene("two columns in a row", play)


def test_columns_of_mixed_widths_cut_a_top(shell: Shell) -> None:
    """A third, a half, two thirds and a half, his presets: each scroll leaves a top cut."""

    def play() -> None:
        heard = Heard(shell)
        first, second, third = kept["first"], kept["second"], kept["third"]
        lower = kept["lower"]
        keys_to(shell, lower)
        time.sleep(0.5)
        shell.as_account("niri msg action consume-or-expel-window-right")
        time.sleep(1 + SLOW)
        for window, width in (
            (lower, "50%"),
            (third, "66.667%"),
            (second, "50%"),
            (first, "33.333%"),
        ):
            keys_to(shell, window)
            time.sleep(0.5)
            shell.as_account(f"niri msg action set-column-width '{width}'")
            time.sleep(1 + SLOW)
        waited(heard, rests(first, 2), 90 + 40 * SLOW, "the pile lies on the first top")
        time.sleep(1)
        note("windows: " + shell.as_account("niri msg --json windows").strip())
        still(shell, heard, "m0-mixed-widths-on-the-first-top")
        for name, to in (
            ("m1-third-to-half", second),
            ("m2-half-to-two-thirds", third),
            ("m3-two-thirds-to-half", lower),
            ("m4-half-back-to-two-thirds", third),
            ("m5-two-thirds-back-to-half", second),
            ("m6-half-back-to-third", first),
        ):
            keys_to(shell, to)
            burst(shell, heard, name, rests(to, 2), 40 + 40 * SLOW)
            time.sleep(2)
            note(f"{name} windows: " + shell.as_account("niri msg --json windows").strip())
            still(shell, heard, f"{name}-at-rest")

    scene("mixed widths", play)


def say_letters(shell: Shell, count: int | str) -> None:
    """Have the margin say this many letters, by the scratch branch's switch; "held" for what is."""
    shell.as_account(f"qs -p {shell.folder} ipc call pictured letters {count}")


def goes_and_comes(shell: Shell, heard: Heard, window: Json, name: str) -> None:
    """Picture his going with no letter left and his first coming with two, she sat on a window."""
    say_letters(shell, 0)
    burst(shell, heard, f"{name}-going", rests(window, 0), 20 + 20 * SLOW)
    time.sleep(1.5)
    say_letters(shell, 2)
    burst(shell, heard, f"{name}-first-coming", rests(window, 2), 30 + 30 * SLOW)
    time.sleep(1.5)
    note(f"{name} windows: " + shell.as_account("niri msg --json windows").strip())
    still(shell, heard, f"{name}-at-rest")


def test_he_comes_and_goes_by_the_screens_edge(shell: Shell) -> None:
    """His way in and out on a third, two thirds, after a ride off the glass and a lone half."""

    def play() -> None:
        heard = Heard(shell)
        first, third, lower = kept["first"], kept["third"], kept["lower"]
        waited(heard, rests(first, 2), 60 + 40 * SLOW, "the pile lies on the first top")
        goes_and_comes(shell, heard, first, "n1-on-the-third-by-the-left-edge")
        keys_to(shell, third)
        waited(heard, rests(third, 2), 60 + 40 * SLOW, "the pile lies on the two-thirds top")
        time.sleep(1)
        goes_and_comes(shell, heard, third, "n2-on-two-thirds")
        keys_to(shell, first)
        waited(heard, rests(first, 2), 60 + 40 * SLOW, "the pile lies on the first top again")
        time.sleep(1)
        keys_to(shell, lower)
        burst(shell, heard, "n3-back-after-the-row-rode-off", rests(lower, 2), 40 + 40 * SLOW)
        time.sleep(1.5)
        note("n3 windows: " + shell.as_account("niri msg --json windows").strip())
        still(shell, heard, "n3-back-after-the-row-rode-off-at-rest")
        shell.as_account("niri msg action focus-workspace-down")
        time.sleep(1)
        lone = shell.opened("the lone half")
        shell.as_account("niri msg action set-column-width '50%'")
        waited(heard, rests(lone, 2), 60 + 40 * SLOW, "the pile lies on the lone half column")
        time.sleep(1)
        goes_and_comes(shell, heard, lone, "n4-on-a-lone-half")
        shell.as_account("niri msg action set-column-width '66.667%'")
        burst(shell, heard, "p1-her-column-widened-as-she-sits", rests(lone, 2), 30 + 30 * SLOW)
        time.sleep(1.5)
        goes_and_comes(shell, heard, lone, "n5-on-lone-two-thirds")
        shell.as_account("niri msg action set-column-width '33.333%'")
        burst(shell, heard, "p2-her-column-narrowed-as-she-sits", rests(lone, 2), 30 + 30 * SLOW)
        time.sleep(1.5)
        goes_and_comes(shell, heard, lone, "n6-on-a-lone-third")
        say_letters(shell, "held")
        shell.close(lone)
        time.sleep(1)
        shell.as_account("niri msg action focus-workspace-up")
        waited(heard, rests(lower, 2), 60 + 40 * SLOW, "the pile lies on the lower top again")

    scene("the way in and out", play)


def test_he_bounds_frame_by_frame(shell: Shell) -> None:
    """Much slowed only: every drawing of his bound in to a lone half column, and out."""

    def shown(at: Json | None) -> bool:
        return at is not None and at["ledge"]["puppy"] is not None

    def halted(at: Json | None) -> bool:
        return shown(at) and at is not None and at["ledge"]["beat"] not in ("follows", "comes")

    def going(at: Json | None) -> bool:
        return at is not None and at["ledge"]["beat"] == "goes"

    def play() -> None:
        heard = Heard(shell)
        shell.as_account(f"niri msg output winit scale {SCALE}")
        time.sleep(3)
        lone = shell.opened("the lone half")
        shell.as_account("niri msg action set-column-width '50%'")
        say_letters(shell, 0)
        waited(heard, rests(lone, 0), 60 + 40 * SLOW, "she sits on the lone half, no letter")
        time.sleep(2)
        note("q windows: " + shell.as_account("niri msg --json windows").strip())
        say_letters(shell, 1)
        waited(heard, shown, 30 + 2 * SLOW, "he shows")
        burst(shell, heard, "q1-the-bound-in-every-drawing", halted, 5 * SLOW)
        waited(heard, rests(lone, 1), 60 + 20 * SLOW, "the letter lies on the lone half")
        say_letters(shell, 0)
        waited(heard, going, 30 + 6 * SLOW, "he sets off")
        burst(shell, heard, "q2-the-bound-out-every-drawing", rests(lone, 0), 5 * SLOW)
        say_letters(shell, "held")

    scene("the bound frame-by-frame", play)


def test_he_bounds_to_each_lone_width(shell: Shell) -> None:
    """Slowed only: his bound in to a lone half, two thirds and third, and out, several a flight."""

    def shown(at: Json | None) -> bool:
        return at is not None and at["ledge"]["puppy"] is not None

    def going(at: Json | None) -> bool:
        return at is not None and at["ledge"]["beat"] == "goes"

    def play() -> None:
        heard = Heard(shell)
        shell.as_account(f"niri msg output winit scale {SCALE}")
        time.sleep(3)
        lone = shell.opened("the lone column")
        say_letters(shell, 0)
        widths = (("r1-half", "50%"), ("r2-two-thirds", "66.667%"), ("r3-third", "33.333%"))
        for name, wide in widths:
            shell.as_account(f"niri msg action set-column-width '{wide}'")
            waited(heard, rests(lone, 0), 60 + 40 * SLOW, f"she sits on the lone column, {name}")
            time.sleep(2)
            note(f"{name} windows: " + shell.as_account("niri msg --json windows").strip())
            say_letters(shell, 1)
            waited(heard, shown, 30 + 2 * SLOW, "he shows")
            burst(shell, heard, f"{name}-in", rests(lone, 1), 20 + 20 * SLOW)
            time.sleep(1.5)
            say_letters(shell, 0)
            waited(heard, going, 30 + 6 * SLOW, "he sets off")
            burst(shell, heard, f"{name}-out", rests(lone, 0), 10 + 10 * SLOW)
        say_letters(shell, "held")

    scene("each lone width frame-by-frame", play)


def test_he_goes_up_and_down_a_lone_stack(shell: Shell) -> None:
    """Slowed only: a lone column of two rows, the keys to the upper row and back to the lower."""

    def play() -> None:
        heard = Heard(shell)
        shell.as_account(f"niri msg output winit scale {SCALE}")
        time.sleep(3)
        upper = shell.opened("the upper row")
        under = shell.opened("the lower row")
        say_letters(shell, 1)
        shell.as_account("niri msg action consume-or-expel-window-left")
        waited(heard, rests(under, 1), 60 + 60 * SLOW, "the letter lies on the lower row")
        time.sleep(2)
        note("s windows: " + shell.as_account("niri msg --json windows").strip())
        shell.as_account(f"niri msg action focus-window --id {upper['id']}")
        burst(shell, heard, "s1-up-a-lone-stack", rests(upper, 1), 30 + 30 * SLOW)
        time.sleep(2)
        shell.as_account(f"niri msg action focus-window --id {under['id']}")
        burst(shell, heard, "s2-down-a-lone-stack", rests(under, 1), 30 + 30 * SLOW)
        say_letters(shell, "held")

    scene("a lone stack frame-by-frame", play)


def test_he_goes_up_and_down_a_stack_on_his_halves(shell: Shell) -> None:
    """Slowed only, after the lone stack: a half beside it, so the stack is the left half."""

    def play() -> None:
        heard = Heard(shell)
        rows = {one["title"]: one for one in shell.windows()}
        upper, under = rows["the upper row"], rows["the lower row"]
        beside = shell.opened("the half beside")
        time.sleep(2)
        shell.as_account(f"niri msg action focus-window --id {under['id']}")
        say_letters(shell, 1)
        waited(heard, rests(under, 1), 60 + 60 * SLOW, "the letter lies on the lower left row")
        time.sleep(2)
        note("t windows: " + shell.as_account("niri msg --json windows").strip())
        shell.as_account(f"niri msg action focus-window --id {upper['id']}")
        burst(shell, heard, "t1-up-a-stack-on-halves", rests(upper, 1), 30 + 30 * SLOW)
        time.sleep(2)
        shell.as_account(f"niri msg action focus-window --id {under['id']}")
        burst(shell, heard, "t2-down-a-stack-on-halves", rests(under, 1), 30 + 30 * SLOW)
        time.sleep(2)
        shell.as_account(f"niri msg action focus-window --id {beside['id']}")
        burst(shell, heard, "t3-up-to-the-next-top", rests(beside, 1), 30 + 30 * SLOW)
        time.sleep(2)
        shell.as_account(f"niri msg action focus-window --id {under['id']}")
        burst(shell, heard, "t4-down-to-the-next-lower-row", rests(under, 1), 30 + 30 * SLOW)
        say_letters(shell, "held")

    scene("a stack on his halves frame-by-frame", play)


def test_he_goes_up_and_down_a_stack_in_a_middle_third(shell: Shell) -> None:
    """Slowed only, after the halves: three thirds, the stack the middle one."""

    def play() -> None:
        heard = Heard(shell)
        rows = {one["title"]: one for one in shell.windows()}
        upper, under = rows["the upper row"], rows["the lower row"]
        beside = rows["the half beside"]
        third = shell.opened("the third column")
        shell.as_account(f"niri msg action focus-window --id {beside['id']}")
        shell.as_account("niri msg action move-column-to-first")
        for one in (beside, under, third):
            shell.as_account(f"niri msg action focus-window --id {one['id']}")
            shell.as_account("niri msg action set-column-width '33.333%'")
            time.sleep(1)
        shell.as_account(f"niri msg action focus-window --id {under['id']}")
        say_letters(shell, 1)
        waited(heard, rests(under, 1), 60 + 60 * SLOW, "the letter lies on the middle lower row")
        time.sleep(2)
        note("u windows: " + shell.as_account("niri msg --json windows").strip())
        shell.as_account(f"niri msg action focus-window --id {upper['id']}")
        burst(shell, heard, "u1-up-a-middle-stack", rests(upper, 1), 30 + 30 * SLOW)
        time.sleep(2)
        shell.as_account(f"niri msg action focus-window --id {under['id']}")
        burst(shell, heard, "u2-down-a-middle-stack", rests(under, 1), 30 + 30 * SLOW)
        # The strip scrolled to its start, so the stack is the middle of three on the glass
        # and either edge is a column and a half away: his way round is the longer.
        time.sleep(2)
        shell.as_account(
            f"niri msg action focus-window --id {beside['id']}; "
            f"niri msg action focus-window --id {under['id']}"
        )
        time.sleep(4)
        waited(heard, rests(under, 1), 60 + 60 * SLOW, "the letter lies on the centred row")
        time.sleep(2)
        note("u3 windows: " + shell.as_account("niri msg --json windows").strip())
        shell.as_account(f"niri msg action focus-window --id {upper['id']}")
        burst(shell, heard, "u3-up-a-centred-middle-stack", rests(upper, 1), 30 + 30 * SLOW)
        say_letters(shell, "held")

    scene("a stack in a middle third frame-by-frame", play)


def test_her_window_is_taken_as_she_plays(shell: Shell) -> None:
    """Slowed only: her window taken into a column while she is off her seat at a play."""

    def play() -> None:
        heard = Heard(shell)
        shell.as_account(f"niri msg output winit scale {SCALE}")
        time.sleep(3)
        shell.opened("beside the strolled row")
        shell.as_account("niri msg action set-column-width '33.333%'")
        time.sleep(1)
        taken = shell.opened("the strolled row")
        shell.as_account("niri msg action set-column-width '66.667%'")
        time.sleep(1)
        say_letters(shell, 1)
        waited(heard, rests(taken, 1), 60 + 60 * SLOW, "the letter lies on the strolled window")
        seat = heard.now()
        home = seat["x"] if seat else 0
        note(f"p sat at {home}: {label(heard.last)}")

        # Her own stroll as he types, asked of nothing (6W73HG, 2026-12-18): off her seat
        # on her own top, her window still the keys'.
        def strolled(at: Json | None) -> bool:
            return bool(at and at["window"] == taken["id"] and abs(at["x"] - home) >= 40)  # noqa: PLR2004

        deadline = time.monotonic() + 420
        while time.monotonic() < deadline and not strolled(heard.now()):
            shell.send_key("F24")
            time.sleep(0.25)
        note(f"p strolled {strolled(heard.last)}: {label(heard.last)} x={(heard.last or {}).get('x')}")
        shell.as_account("niri msg action consume-or-expel-window-left")
        burst(shell, heard, "p1-taken-as-she-plays", lies(1, 300), 30 + 30 * SLOW)
        time.sleep(2)
        note("p1 windows: " + shell.as_account("niri msg --json windows").strip())
        say_letters(shell, "held")

    scene("her window is taken as she plays frame-by-frame", play)


def lies(letters: int, low: float) -> Callable[[Json | None], bool]:
    """Test she's still at or under `low` with this many letters lying and the puppy at rest."""

    def lying(at: Json | None) -> bool:
        if at is None or at.get("walk") or at.get("move") or at["y"] < low:
            return False
        ledge = at["ledge"]
        return bool(
            ledge["asked"] == ledge["letters"] == letters
            and not ledge["beat"]
            and ledge["puppy"] is not None
        )

    return lying


def test_his_ground_changes_under_him(shell: Shell) -> None:
    """Slowed only: her window taken into a column, a row closed under her, a lone one closed."""

    def play() -> None:
        heard = Heard(shell)
        shell.as_account(f"niri msg output winit scale {SCALE}")
        time.sleep(3)
        for title in ("ground one", "ground two", "ground three"):
            shell.opened(title)
            shell.as_account("niri msg action set-column-width '33.333%'")
            time.sleep(1)
        third = {one["title"]: one for one in shell.windows()}["ground three"]
        taken = shell.opened("the taken row")
        say_letters(shell, 1)
        waited(heard, rests(taken, 1), 60 + 60 * SLOW, "the letter lies on the taken window")
        time.sleep(2)
        note("g windows: " + shell.as_account("niri msg --json windows").strip())
        waited(
            heard,
            lambda at: bool(at and at.get("walk") and at.get("window") == taken["id"]),
            20 * SLOW,
            "she is on a wander along the taken window's top",
        )
        shell.as_account("niri msg action consume-or-expel-window-left")
        burst(shell, heard, "g1-taken-into-a-column", lies(1, 300), 30 + 30 * SLOW)
        time.sleep(2)
        note("g1 windows: " + shell.as_account("niri msg --json windows").strip())
        shell.close(taken)
        burst(shell, heard, "g2-the-lower-row-closed-under-her", rests(third, 1), 30 + 30 * SLOW)
        time.sleep(2)
        if SLOW >= 16:  # noqa: PLR2004
            say_letters(shell, "held")
            return
        again = shell.opened("the taken row again")
        shell.as_account("niri msg action consume-or-expel-window-left")
        waited(heard, lies(1, 300), 60 + 60 * SLOW, "the letter lies on the lower row again")
        keys_to(shell, third)
        waited(heard, rests(third, 1), 60 + 60 * SLOW, "the letter lies on the upper row")
        time.sleep(2)
        shell.close(third)
        burst(shell, heard, "g3-the-upper-row-closed-under-her", rests(again, 1), 30 + 30 * SLOW)
        time.sleep(2)
        shell.as_account("niri msg action focus-workspace-down")
        time.sleep(2)
        lone = shell.opened("the lone one")
        waited(heard, rests(lone, 1), 60 + 60 * SLOW, "the letter lies on the lone window")
        time.sleep(2)
        shell.close(lone)
        burst(shell, heard, "g4-a-lone-window-closed", lies(1, 700), 20 + 20 * SLOW)
        say_letters(shell, "held")

    scene("his ground changes frame-by-frame", play)


def high(window: Json, letters: int) -> Callable[[Json | None], bool]:
    """Test she rests on that window over the stack's lower row with the pile laid."""
    rested = rests(window, letters)

    def up(at: Json | None) -> bool:
        return bool(at and at["y"] < 200 and rested(at))  # noqa: PLR2004

    return up


def test_her_window_rides_out_of_its_stack(shell: Shell) -> None:
    """Slowed only: her window put out of its stack and taken back, the row laid; then closed."""

    def play() -> None:
        heard = Heard(shell)
        shell.as_account(f"niri msg output winit scale {SCALE}")
        time.sleep(3)
        upper = shell.opened("the upper row")
        shell.as_account("niri msg action set-column-width '50%'")
        time.sleep(1)
        lower = shell.opened("the ridden row")
        shell.as_account("niri msg action set-column-width '50%'")
        time.sleep(1)
        shell.as_account("niri msg action consume-or-expel-window-left")
        say_letters(shell, 2)
        waited(heard, lies(2, 300), 60 + 60 * SLOW, "two letters lie on the lower row")
        time.sleep(2)
        note("r windows: " + shell.as_account("niri msg --json windows").strip())
        shell.as_account("niri msg action consume-or-expel-window-right")
        burst(shell, heard, "r1-put-out-of-its-stack", high(lower, 2), 20 + 20 * SLOW)
        time.sleep(2)
        shell.as_account("niri msg action consume-or-expel-window-left")
        burst(shell, heard, "r2-taken-back-into-the-stack", lies(2, 300), 30 + 30 * SLOW)
        time.sleep(2)
        shell.close(upper)
        waited(heard, high(lower, 2), 60 + 60 * SLOW, "two letters lie on her lone window")
        time.sleep(2)
        shaken: list[bool] = []
        landed = lies(2, 700)

        def settled(at: Json | None) -> bool:
            if at and at["ledge"]["beat"] == "shakes":
                shaken.append(True)
            return bool(shaken) and landed(at)

        shell.close(lower)
        burst(shell, heard, "r3-her-lone-window-closed-they-fall-and-shake", settled, 480)
        say_letters(shell, "held")

    scene("her window rides frame-by-frame", play)


def test_his_first_coming_at_his_pace(shell: Shell) -> None:
    """She on the middle third, no letter: his first coming along the tops, and his going."""

    def play() -> None:
        heard = Heard(shell)
        second = kept["second"]
        say_letters(shell, 0)
        keys_to(shell, second)
        waited(heard, rests(second, 0), 60 + 40 * SLOW, "she sits on the middle third, no letter")
        time.sleep(2)
        note("v windows: " + shell.as_account("niri msg --json windows").strip())
        say_letters(shell, 2)
        burst(shell, heard, "v1-first-coming-along-the-tops", rests(second, 2), 30 + 30 * SLOW)
        time.sleep(1.5)
        say_letters(shell, 0)
        burst(shell, heard, "v2-going-along-the-tops", rests(second, 0), 20 + 20 * SLOW)
        for name, window in (("third", kept["third"]), ("first", kept["first"])):
            keys_to(shell, window)
            waited(heard, rests(window, 0), 60 + 40 * SLOW, f"she sits on the {name}, no letter")
            time.sleep(2)
            say_letters(shell, 2)
            burst(shell, heard, f"v3-the-long-run-to-the-{name}", rests(window, 2), 30 + 30 * SLOW)
            time.sleep(1.5)
            say_letters(shell, 0)
            burst(shell, heard, f"v4-the-long-run-from-the-{name}", rests(window, 0), 20 + 20 * SLOW)
        say_letters(shell, "held")

    scene("his pace frame-by-frame", play)


def test_it_lies_down_in_time(shell: Shell) -> None:
    """At the theme's own pace only: she sits on the upper row until it lies down by the pile."""

    def play() -> None:
        if SLOW > 1:
            note("not waited for at a slowed pace: its rests are as much longer")
            return
        heard = Heard(shell)
        third = kept["third"]
        shell.as_account(f"niri msg action focus-window --id {third['id']}")
        waited(heard, rests(third, 2), 90, "the pile lies on the upper row")
        seen: set[str] = set()
        deadline = time.monotonic() + 420
        lain = False
        while time.monotonic() < deadline and not lain:
            at = heard.now()
            puppy = at["ledge"]["puppy"] if at is not None else None
            pose = puppy["pose"] if puppy is not None else ""
            lain = pose == "puppyLying"
            if pose and pose not in seen and len(seen) < 12 and not lain:
                seen.add(pose)
                still(shell, heard, f"g0-at-ease-{len(seen):02d}-{pose}")
            time.sleep(0.03)
        if not lain:
            note(f"it never lay down in 420 s; its drawings meanwhile: {sorted(seen)}")
        for nth, wait in enumerate((0.5, 3, 4, 5, 7)):
            time.sleep(wait)
            still(shell, heard, f"g{nth + 1}-lain" if lain else f"g{nth + 1}-not-lain")

    scene("lain", play)


def test_a_plain_move_on_his_halves(shell: Shell) -> None:
    """Two halves, the keys from one to the other: his whole round with one letter and three."""

    def play() -> None:
        heard = Heard(shell)
        shell.as_account(f"niri msg output winit scale {SCALE}")
        time.sleep(3)
        for leftover in shell.windows():
            shell.close(leftover)
        time.sleep(2)
        left = kept["left"] = shell.opened("the left half")
        right = kept["right"] = shell.opened("the right half")
        say_letters(shell, 1)
        waited(heard, rests(right, 1), 60 + 60 * SLOW, "one letter lies on the right half")
        time.sleep(2)
        note("w windows: " + shell.as_account("niri msg --json windows").strip())
        shell.as_account(f"niri msg action focus-window --id {left['id']}")
        burst(shell, heard, "w1-plain-move-one-letter", rests(left, 1), 30 + 30 * SLOW)
        time.sleep(2)
        say_letters(shell, 3)
        waited(heard, rests(left, 3), 60 + 60 * SLOW, "three letters lie on the left half")
        time.sleep(2)
        shell.as_account(f"niri msg action focus-window --id {right['id']}")
        burst(shell, heard, "w2-plain-move-three-letters", rests(right, 3), 30 + 30 * SLOW)
        time.sleep(2)
        shell.as_account(f"niri msg action focus-window --id {left['id']}")
        burst(shell, heard, "w3-plain-move-back-three-letters", rests(left, 3), 30 + 30 * SLOW)
        time.sleep(2)
        ask_waited(shell, True)
        burst(shell, heard, "w4-he-holds-one-out", rests(left, 3, offers=True), 30 + 30 * SLOW)
        time.sleep(2)
        shell.as_account(f"niri msg action focus-window --id {right['id']}")
        burst(
            shell, heard, "w5-a-move-with-the-one-he-holds", rests(right, 3, offers=True), 30 + 30 * SLOW
        )
        time.sleep(2)
        ask_waited(shell, False)
        burst(shell, heard, "w6-he-lays-it-back", rests(right, 3, offers=False), 30 + 30 * SLOW)
        say_letters(shell, "held")

    scene("a plain move frame-by-frame", play)


def test_a_burst_of_switches(shell: Shell) -> None:
    """After the plain move: four switches in three seconds, three letters lying, then her rest."""

    def play() -> None:
        heard = Heard(shell)
        left, right = kept["left"], kept["right"]
        third = shell.opened("the third half")
        say_letters(shell, 3)
        waited(heard, rests(third, 3), 60 + 60 * SLOW, "three letters lie on the third half")
        time.sleep(2)
        for nth, to in enumerate((left, third, left, right)):
            note(f"SWITCH x{nth}-a-key-of-the-burst begins at {time.monotonic() * 1000:.0f}")
            shell.as_account(f"niri msg action focus-window --id {to['id']}")
            time.sleep(0.75)
        burst(shell, heard, "x-after-a-burst-of-four", rests(right, 3), 40 + 40 * SLOW)
        say_letters(shell, "held")

    scene("a burst of switches frame-by-frame", play)


def test_the_pictures_are_cut_and_weighed(shell: Shell) -> None:
    """Cut each move's pictures to strips, keep whole the first of each drawing, and weigh all."""

    def play() -> None:
        strips = OUT / "strips"
        strips.mkdir(exist_ok=True)
        whole: set[tuple[str, str]] = set()
        lows = {
            name: max(
                (at["y"] for told, _, at in moves if told == name and at is not None), default=0
            )
            for name in {told for told, _, _ in moves}
        }
        for told, name, at in moves:
            taken = OUT / f"{name}.png"
            if not taken.exists():
                continue
            tall = max(STRIP, int((lows[told] + 32 + 64) * SCALE))
            cut = subprocess.run(
                [
                    "magick",
                    str(taken),
                    "-crop",
                    f"0x{tall}+0+0",
                    "+repage",
                    str(strips / taken.name),
                ],
                capture_output=True,
                text=True,
                check=False,
            )
            if cut.returncode != 0:
                note(f"magick cut no strip of {name}: {cut.stderr.strip()[:200]}")
                continue
            puppy = at["ledge"]["puppy"] if at is not None else None
            drawing = (told, puppy["pose"] if puppy is not None else "none")
            whole.add(drawing)
            taken.unlink()
        weight = sum(each.stat().st_size for each in OUT.rglob("*.png"))
        note(
            f"{len(list(OUT.rglob('*.png')))} pictures, {weight} bytes, {len(whole)} of moves kept whole"
        )
        if weight > BUDGET:
            for told, name, _ in moves:
                (OUT / f"{name}.png").unlink(missing_ok=True)
            weight = sum(each.stat().st_size for each in OUT.rglob("*.png"))
            note(f"over {BUDGET} bytes, so no picture of a move is kept whole: {weight} bytes now")
        _ = shell

    scene("cut", play)


def test_the_run_took_this_long() -> None:
    """Say how long the whole run took, and at what pace."""
    note(f"the run took {timedelta(seconds=round(time.monotonic() - began))} at slowdown {SLOW}")
