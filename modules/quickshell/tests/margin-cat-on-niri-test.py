"""The margin's cat sits over the column the keys are in, on niri, and follows them.

modules/quickshell/checks/margin.nix runs this through pytest in tests/lib/nested-niri.sh, with the
shell launcher_on_niri.py starts once a run, as the graphical account has it with the cat's
module (modules/margin-cat). Where over a column it sits, beside the margin's marks or nowhere,
is held in Qt's engine (modules/margin-cat/tests/margin-cat.qml), as are a walk's beats; here,
only that niri's real layout reaches it, that it rests two seconds before walking over a step
every frame with none dropped, and never for a tap along the columns, each walk's steps kept as
the check's result, that its seat is said all the while the keys go to another column, that a
walk holds where it got to while the launcher is up, drawing nothing,
and one set off under it waits for it to close, that its layer is one taking no keys, that it
goes in fullscreen, where the gap it sits in is gone, that it dozes off after a minute with no
keys and stretches as the screen unlocks, that niri draws it in whole pixels at 1.5 and at 2,
each screen kept as the check's result, and that a move between workspaces has it ride the one
it leaves off the screen and come in beyond, a second move cutting it short holding on from
where the first got to, that on a workspace with no windows it sits on the floor until one opens
there, that a row of a column closed under it has it fall at once, and that a pointer moved onto
it leans it in while one it came to under doesn't, a click beside it reaching the window, and
that with a letter lying the puppy lays it beside her again after a walk, a climb and a move.

Long because every case shares the one shell, started with the cat's own doze and scenes, and
the readers of what it reports; the moves between workspaces could go to a check of their own,
which would start a second shell and carry those readers twice.
"""

from __future__ import annotations

import itertools
import json
import math
import os
import struct
import time
import zlib
from collections import Counter
from datetime import timedelta
from pathlib import Path
from typing import TYPE_CHECKING, TypeGuard

import launcher_on_niri
import pytest
from launcher_on_niri import RESTS, layout_now, placed

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator

    from launcher_on_niri import Json, Shell

# What the cat says each time it's placed (modules/margin-cat/MarginCatScreen.qml).
SITS = "sits cat "
# What it says as the workspace changes under it: whether it moves, or what kept it still.
MOVES = "moves cat "
# How long the cat's last frame may take to land.
LANDS = 2.0
# How long with no keys draws none of its frames, how long after the last key it may take to
# be heard asleep, its 45 s doze here (modules/quickshell/checks/margin.nix) and some, and the
# frames that curling up may draw.
IDLE, DOZES, POSED = 30.0, 60, 2
# The shortest of a walk's beats, its crouch, in ms: a frame of the nested niri's longer than
# it may hide it.
SHORTEST_BEAT = 110
WALKED = "walked cat "
# The farthest, in the cat's own size, a step of a move may take it between two frames
# the shell says close together.
STEPS_ON = 2
# A walk's place follows its clock, so a frame a loaded builder holds carries the cat as far as
# its fastest leg goes in that time. Across, the fastest any leg takes it, in its heights a
# second, each as many cells as it's drawn in: 54, a fall at its fastest (MarginCatWays.js's
# FALLS_AT_MOST), past a leap across, up to 48 cells in 120 ms, and far past a walk's hurry of
# 80. Down, a leap falls with no such cap, at its gravity, 400 cells a second each second
# (GRAVITY), so from as high as the screen it lands faster than a fall. And the longest stride,
# in cells, a walk's place is stepped by (MarginCat.js's LONGEST_STRIDE). A cell of its ways is
# FINE of its drawing's pixels, which are what its report counts it in (MarginCat.js's FINE).
FASTEST = 54
GRAVITY = 400
LONGEST_STRIDE = 3
FINE = 2
# How long, in seconds, the launcher is held open over a walk, which steps none of it then.
HELD = 2.0
# The shell's windows that sit, like the cat, on the launcher's screen and in view whatever the
# columns are, by the names Frames.qml counts them under: a frame both drew is the whole
# scene's, not the cat's. Either may draw for itself, as a notice comes, so the floor is the
# fewer. The wallpaper is left out: in one such redraw it drew none while the rest drew 6.
STILL_WINDOWS = ("notices", "talk-line")
# How long, in seconds, the cat may take to tell of its walk once it sits: it waits up to 2 s
# for niri's answers on the frames still on their way (MarginCatShown.js's ANSWERS).
TOLD = 5.0
# How long niri may take to say its layers have changed.
LAYERED = 10.0
# How long a pointer's move or click may take to move niri's focus.
FOCUSES_BY = 10.0
# How long a window's layout must hold for it to have stopped sliding to its place.
STILL_FOR = 0.5
# How far inside a window's corner, in logical pixels, the pointer goes, past its border.
INSIDE = 24
# How far from that point, down and right in logical pixels, a float is put out of its way.
CLEAR = 96
POLL = 0.05
# Looks running at a sitting cat, each begun well after it last said anything, that find it
# drawn otherwise than it said: a cat that sat still that long and is still wrong is a fault.
JUDGING_LOOKS = 2
# The longest a wait for the cat to sit and be judged may last, for a cat that never sits.
SETTLES_BY = 90.0
# How far, in logical pixels, the cat's feet may be from a window's top for it to sit flush.
FLUSH = 0.5
# How far each channel may be from the cat's hue for a pixel to be called near it, when
# looking for a cat drawn somewhere other than where it said.
NEAR = 24
# How far up and left the pointer is sent to put it in the screen's corner, from which a move
# is to a point on the screen.
TO_THE_CORNER = -10000
# How long a pointer resting on the cat takes to pet it, and how long its lean holds after the
# pointer goes (modules/margin-cat/MarginCat.js), in seconds.
PETS, PETTED = 0.3, 0.6
# How long the cat must have rested before a pointer coming onto it can pet it
# (MarginCat.SETTLED, 200 ms), with a frame's margin on a loaded builder, in seconds, from
# when it says its rest began, which niri's answer for its sitting frame decides.
PETTED_FROM = 0.3
# What a PNG's header says of niri's screenshot: eight bits a channel, in red, green and
# blue, with alpha or without.
BYTE, RGB, RGBA = 8, 2, 6
# How far out from her middle, in her drawing's pixels, the top letter of the pile begins, and
# the nearest and furthest the puppy's drawing begins as it sits or lies at rest beside it
# (modules/margin-cat/MarginCatLetters.js's FIRST and SEAT, MarginCatMail.js's LIES), and how
# many of those pixels her drawing is across; and how much further out each letter under the
# top one begins (MarginCatLetters.js's FAN).
FIRST, SEAT, LAIN, SQUARE = 14, 74, 78, 32
FAN = 5
# The nearest her middle, in those pixels, the puppy's drawing may begin as it follows her walk
# along a top: where it halts once she has sat, and two more (MarginCatMail.js's OVER; the
# rule plans it no nearer than 60, MarginCatFollows.js's lacks).
HEEL = 46
# How long the puppy may take to bring a letter or lay it out again where she now sits: the
# keys' rest, her way there, its own after her and its unpacking, on a loaded builder.
LAYS = timedelta(seconds=90)
# The nearest the screen's edge, in logical pixels, a top's end may be for the puppy to
# have no way over that edge but a bound: past its jump between two tops and a letter's
# width (MarginCatRounds.js's LEAPS, of 48).
BOUNDS_FROM = 100


@pytest.fixture(scope="module")
def shell() -> Iterator[Shell]:
    """Give the account's whole shell once its cat has said where it sits, started once.

    Every case reads the cat's reports, so none starts before the cat's surface is loaded.
    Once they're done, nothing the cat did in any of them may have looped a binding or read
    a place left unworked: Joel's shell logged loops on `column` five times from 16:52 to
    16:59 on 2026-11-12, as a walk's handlers set where it sat while its column was said.
    """
    with launcher_on_niri.running() as started:
        heard(started, lambda _: True, 0)
        yield started
        faults = [
            line
            for line in started.log.read_text(errors="replace").splitlines()
            if any(fault in line for fault in ("Binding loop", "TypeError", "ReferenceError"))
            and "MarginCat" in line
        ]
        assert not faults, f"the cat looped or read nothing: {faults}"


@pytest.fixture(autouse=True)
def awake(request: pytest.FixtureRequest) -> Iterator[None]:
    """Wake the cat before each case and close the launcher after it.

    Nobody types here, so the cat dozes off without a key. A case that fails
    with the launcher up would leave the cat held for the next, so each
    closes it, to fail alone. The cat is held from the card's first frame,
    while it's still opening, when the launcher doesn't yet say it's open,
    which launcher_left_closed waits out first. A case that asks for no
    shell judges logic alone, so it neither starts one nor waits on one.
    """
    if "shell" not in request.fixturenames:
        yield
        return
    shell: Shell = request.getfixturevalue("shell")
    wake(shell)
    yield
    shell.launcher_left_closed()


def wake(shell: Shell) -> None:
    """Wake the cat with a key nobody hears, and wait until it says it's awake.

    Asleep, it keeps its place as a workspace goes, so a case that runs past
    its 45 s doze on a loaded builder wakes it again before each move it
    watches (2026-11-20, cat-niri10). Two go without: a case's first move,
    made only to reach a workspace a window then opens on, seconds after
    the case's own wake; and one made straight after another, since a wake
    between them would let the first finish. The doze is niri's idle
    timer, so the moves themselves don't keep the cat awake.
    """
    since = shell.mark()
    shell.press_as_him("F24")
    if dozing(shell):
        heard(shell, lambda said: not asleep(said), since)


def dozing(shell: Shell) -> bool:
    """Say whether the cat's newest report has it asleep."""
    said, _ = shell.said_since(0)
    last = next((report for report in reversed(said) if report.startswith(SITS)), None)
    return last is not None and asleep(last[len(SITS) :])


def asleep(said: str) -> bool:
    """Say whether a report has the cat asleep where it sits."""
    at = placed(said)
    return at is not None and bool(at.get("asleep"))


def sits_over(
    shell: Shell, window: Json, since: int, timeout: timedelta = launcher_on_niri.WAITING
) -> None:
    """Wait until the cat says it sits on this window's column, over its middle.

    It sits a cell of air above the column's top, so its feet stand clear of the border. Each
    report is held to the window and column it names itself, never to where the windows are
    by the time it's read, since niri lays them out again as others open and close.
    """

    def over(said: str) -> bool:
        at = placed(said)
        if at is None or at.get("window") != window["id"]:
            return False
        column = json.loads(said.split(" over ", 1)[1])
        if column is None:
            return False
        left, top, width = column["left"], column["top"], column["width"]
        middle = at["x"] + at["size"] / 2
        return bool(left <= middle <= left + width and at["y"] + at["size"] + at["air"] == top)

    heard(shell, over, since, timeout)


def heard(
    shell: Shell,
    test: Callable[[str], bool],
    since: int,
    timeout: timedelta = launcher_on_niri.WAITING,
) -> None:
    """Wait for the cat to report what passes the test, or fail saying all it reported."""
    try:
        shell.reported(SITS, test, since, timeout)
    except AssertionError:
        said, _ = shell.said_since(0)
        told = (SITS, MOVES)
        sat = "\n".join(report for report in said if report.startswith(told)) or "nothing"
        failed = f"the cat never sat as wanted; it said, since the shell started:\n{sat}"
        raise AssertionError(failed) from None


def cat_layers(shell: Shell) -> list[Json]:
    """Give each layer surface niri lists as the cat's."""
    layers = json.loads(shell.as_account("niri msg --json layers"))
    return [layer for layer in layers if layer["namespace"] == "cat"]


def layered(shell: Shell, wanted: int) -> list[Json]:
    """Wait until niri lists this many of the cat's layers, and give them."""
    deadline = time.monotonic() + LAYERED
    shown = cat_layers(shell)
    while len(shown) != wanted:
        assert time.monotonic() < deadline, f"niri lists {len(shown)} of the cat, not {wanted}"
        time.sleep(POLL)
        shown = cat_layers(shell)
    return shown


def steps(shell: Shell, since: int) -> list[Json]:
    """Give each step of a walk the cat said since the mark, in the order it took them.

    A hold under the card opening or ending says the walk too, but it's no step, so it's
    passed over (MarginCatScreen.qml's holdSaid).
    """
    said, _ = shell.said_since(since)
    reports = [placed(report[len(SITS) :]) for report in said if report.startswith(SITS)]
    return [at for at in reports if at is not None and at.get("walk") and not at.get("holdSaid")]


def jumps(walked: list[Json], high: float) -> list[str]:
    """Give each pair of a walk's steps farther apart than its pace takes it between them.

    A step may go `STEPS_ON` of its size, or as far across and down as its fastest leg goes
    each way in the walk's time between the two and a stride more, where a held frame makes
    that farther, on a screen `high` logical pixels tall. One of four runs on a loaded builder
    (2026-11-28) had two steps 26 px apart, more than two of its size. The walk's clock begins
    again with each walk, so a pair across two is held to two of its size.
    """
    wrong: list[str] = []
    for before, after in itertools.pairwise(walked):
        size, cells = before["size"], before["cells"] / FINE
        cell = size / cells
        across, down = abs(after["x"] - before["x"]), abs(after["y"] - before["y"])
        went = math.hypot(across, down)
        apart = max(0.0, after["walk"]["t"] - before["walk"]["t"]) / 1000
        fastest = FASTEST * cells
        landing = max(fastest, math.sqrt(2 * GRAVITY * high / cell))
        paced = across <= (fastest * apart + LONGEST_STRIDE) * cell and (
            down <= (landing * apart + LONGEST_STRIDE) * cell
        )
        if went > STEPS_ON * size and not paced:
            wrong.append(
                f"{went:.0f} px from {before['x']}, {before['y']} at {before['walk']['t']} ms"
                f" to {after['x']}, {after['y']} at {after['walk']['t']} ms,"
                f" its size {before['size']}"
            )
    return wrong


def unseen_only_between_frames(walked: list[Json], beats: list[str]) -> list[str]:
    """Give the beats a walk missed of its own, out of order or with no frame to hide them.

    The nested niri draws in software, and one frame in a walk can take longer than a short
    beat lasts: the crouch's 110 ms fell between two frames 121 ms apart (2026-11-12), so a
    beat may go unseen only where the steps either side of it are farther apart than that.
    """
    took: list[tuple[str, float, float]] = []
    for step in walked:
        beat, t = step["walk"]["beat"], step["walk"]["t"]
        if took and took[-1][0] == beat:
            took[-1] = (beat, took[-1][1], t)
        else:
            took.append((beat, t, t))
    wrong: list[str] = []
    at = 0
    for seen, (beat, starts, _) in enumerate(took):
        if beat not in beats[at:]:
            return [f"{beat} out of order"]
        skipped = beats[at : beats.index(beat, at)]
        gap = starts - took[seen - 1][2] if seen else 0
        wrong += [f"{missed} unseen in {gap:.0f} ms" for missed in skipped if gap < SHORTEST_BEAT]
        at = beats.index(beat, at) + 1
    return wrong + [f"{missed} never" for missed in beats[at:]]


def walking(said: str) -> bool:
    """Say whether a report is a step of a walk."""
    at = placed(said)
    return at is not None and bool(at.get("walk"))


def flush_on_a_lower_row(window: Json) -> Callable[[str], bool]:
    """Say whether a report has the cat sat still, flush on the top of `window` below a row."""

    def flush(said: str) -> bool:
        at = placed(said)
        column = json.loads(said.split(" over ", 1)[1])
        return bool(
            at is not None
            and not at.get("walk")
            and at.get("window") == window["id"]
            and column is not None
            and column["top"] > at["size"] * 4
            and abs(at["y"] + at["size"] + at["air"] - column["top"]) < FLUSH
        )

    return flush


def test_the_cat_walks_over_a_frame_at_a_time_once_the_keys_rest(shell: Shell) -> None:
    """Two seconds after the keys move to another column, it walks there, a step each frame.

    It steps at the screen's rate, and its own work never costs a frame: each takes the shell
    a quarter of one to draw, and niri shows every one (Joel, 2026-11-12: "we need proper
    smooth animations with character to them"). How far apart niri shows them is the nested
    screen's, drawn in software under a second compositor, so it's kept, not judged; Joel's
    journal says it of his own screen. Its beats come in the order its way has them, the gap
    between the two columns leapt (Joel, 2026-11-13: "when crossing across gaps between
    windows, the kitty should jump"), and it goes in both its strides, never stepping back.
    Its steps and how niri showed them are kept as the check's result, for a strip of the walk.
    """
    since = shell.mark()
    first = shell.opened("a column to walk to")
    second = shell.opened("a column to walk from")
    sits_over(shell, second, since)
    since = shell.mark()
    shell.as_account("niri msg action focus-column-left")
    heard(shell, walking, since)
    # The walk that brought it here tells of itself once niri has answered for its last frames,
    # which can be after the key, though always before this walk's first step; so this walk's
    # tellings are read only from its first step on.
    setoff = shell.mark()
    sits_over(shell, first, since)
    shell.reported(WALKED, lambda _: True, setoff, timedelta(seconds=TOLD))
    walked = steps(shell, since)
    said, _ = shell.said_since(setoff)
    told = [
        json.loads(line[len(WALKED) :].split(" ", 1)[1]) for line in said if line.startswith(WALKED)
    ]
    kept = Path(os.environ["out"])  # noqa: SIM112, the check's own result, as Nix names it
    kept.mkdir(exist_ok=True)
    (kept / "walk.json").write_text(json.dumps({"steps": walked, "presented": told}))
    # Set off by the keys' rest running out, as the shell says, not hurried there at once: how
    # long the rest is, is MarginCat.js's RESTS, the Timer's interval.
    unrested = [step for step in walked if not step["walk"]["rested"]]
    assert not unrested, f"the cat set off before the keys rested: {unrested[:3]}"
    beats = [step["walk"]["beat"] for step in walked]
    way = walked[0]["walk"]["beats"]
    assert "leaps" in way, f"the cat's way leapt no gap: {way}"
    assert unseen_only_between_frames(walked, way) == [], f"the cat's beats came as {beats}"
    # How often it steps, and what a frame costs the shell, are promises for a measure, not this
    # gate (tests/README.md); walk.json keeps both for a reader.
    assert len(told) == 1, f"the cat said how its walk was shown {len(told)} times: {told}"
    (shown,) = told
    assert shown["frames"] > 0, f"niri showed none of the walk's frames: {shown}"
    assert shown["unseen"] == 0, f"niri never showed {shown['unseen']} of its frames: {shown}"
    # It tells each beat its clock went through, legs of one name on end once
    # (MarginCatShown.js's entered): gone to its end, those of the way it last planned.
    last = walked[-1]["walk"]["beats"]
    gone = [beat for at, beat in enumerate(last) if at == 0 or beat != last[at - 1]]
    assert shown["passed"] == gone, f"the walk went through {shown['passed']} of {last}"
    # Each frame it draws asks niri when it's shown, so a frame asked after the next had begun
    # can't halve what the journal says of Joel's screen; it tells of the walk once niri has
    # answered for the frames still on their way as it sat, so every one it began is heard of.
    answered = shown["frames"] + shown["unseen"]
    assert answered >= shown["begun"], (
        f"niri was asked of {answered} of the {shown['begun']} frames it drew: {shown}"
    )
    # Each stride stepped by its ground is MarginCat.js's, proven frame by frame in Qt's engine
    # (margin-cat.qml); here a frame can come late enough to skip a stride, so this asks only
    # that it goes only in its strides, more than one of them reaching the screen, the way it
    # faces. After the keys it walks however far, and never in a gallop's drawings, which are
    # only for what it chases (Joel, 2026-12-14: "i don't want her running at an insane pace
    # unless she is chasing somethiyng").
    going = [step for step in walked if step["walk"]["beat"] == "goes"]
    poses = {step["walk"]["pose"] for step in going}
    walks = {"walkingA", "walkingB", "walkingC", "walkingD"}
    assert poses <= walks, f"the cat went in the poses {poses}"
    assert len(poses) > 1, f"the cat went in one stride only: {poses}"
    ahead = [
        (after["x"] - before["x"]) * after["walk"]["facing"]
        for before, after in itertools.pairwise(going)
    ]
    assert min(ahead) >= 0, f"the cat stepped back as it went: {[s['x'] for s in going]}"


def test_tapping_along_the_columns_never_sets_it_walking(shell: Shell) -> None:
    """Tapping h then l, back within the rest, leaves the cat sitting where it was."""
    since = shell.mark()
    shell.opened("a column tapped past")
    sat = shell.opened("a column the cat stays on")
    sits_over(shell, sat, since)
    since = shell.mark()
    shell.as_account("niri msg action focus-column-left")
    time.sleep(RESTS / 4)
    shell.as_account("niri msg action focus-column-right")
    time.sleep(RESTS + 1)
    walked = steps(shell, since)
    assert not walked, f"tapping set the cat walking: {walked[:3]}"


def test_its_seat_is_said_all_the_while_the_keys_go_to_another_column(shell: Shell) -> None:
    """The keys gone to another column, each report it makes on its window still says its seat.

    The shell hears a window's tile only while something wants it. The one the keys are in was
    wanted alone, so as they left the cat's window its seat read as no tile, until its rest
    wanted every tile: what lay beside it took its ground as gone, and her puppy came back by
    a drop from the screen's top (a real niri, 2026-12-17, nine of eleven window changes).
    """
    since = shell.mark()
    other = shell.opened("a column the keys go to")
    sat = shell.opened("a column the cat keeps its seat on")
    sits_over(shell, sat, since)
    since = shell.mark()
    shell.as_account("niri msg action focus-column-left")
    sits_over(shell, other, since)
    said, _ = shell.said_since(since)
    reports = [placed(report[len(SITS) :]) for report in said if report.startswith(SITS)]
    on_it = [at for at in reports if at is not None and at.get("window") == sat["id"]]
    assert on_it, "the cat said nothing on its window as the keys left it"
    unseated = [at for at in on_it if at.get("seat") is None]
    assert not unseated, (
        f"{len(unseated)} of its {len(on_it)} reports on its window said no seat: "
        f"{[(at['x'], at.get('departing')) for at in unseated[:3]]}"
    )


def test_a_walk_holds_where_it_got_to_while_the_launcher_is_up(shell: Shell) -> None:
    """The launcher opened mid-walk holds the cat where it got to, and it goes on as it closes.

    Joel's keys are in the launcher then, and each frame the cat draws is one the shell draws
    beside theirs: on his laptop it drew 10 to 19 minutes an hour as he worked (2026-11-19).
    It's held rather than cut short or skipped ahead, so it's never put anywhere it didn't get
    to (WCJQSG 2bd7c7c6): its first step once the launcher closes is a step from its last.
    """
    first = three_columns(shell, "a held walk")
    since = shell.mark()
    # Two columns over, its walk lasts well past the launcher's opening.
    shell.as_account("niri msg action focus-column-left")
    shell.as_account("niri msg action focus-column-left")
    heard(shell, walking, since)
    toggled = shell.mark()
    shell.as_account(shell.ipc("toggle"))
    shell.launcher_ready()
    # The card holds it from its first frame, which comes before the launcher says it's ready,
    # so it steps and draws nothing from here: at most the one frame already on its way.
    held = shell.mark()
    shell.as_account(f"{counting(shell)} start")
    time.sleep(HELD)
    drew, drawn = cat_frames_of_its_own(shell)
    under, _ = shell.said_since(held)
    before = steps(shell, since)
    said, _ = shell.said_since(since)
    # A walk run on under the card is the cat's fault, said before the case's timing is, since
    # such a walk ends under the card as one done before it would; a step it says it took held
    # is too, from the card's rise, before the launcher said it was ready.
    held_steps = [step for step in steps(shell, toggled) if step.get("stilled")]
    assert not held_steps, f"the cat stepped while held under the launcher: {held_steps[:3]}"
    sat = [
        report
        for report in under
        if report.startswith(SITS) and not (placed(report[len(SITS) :]) or {}).get("holdSaid")
    ]
    assert not sat, f"the cat walked on under the launcher: {sat[:3]}"
    sat_last = [placed(report[len(SITS) :]) for report in said if report.startswith(SITS)][-1:]
    # A walk done before the card rose has nothing to go on with, so the case says so here
    # rather than as a sit never seen once the launcher closes.
    assert not sat_last or (sat_last[0] or {}).get("walk"), (
        f"the walk was done before the launcher opened, the case's timing: {sat_last}"
    )
    shell.close_launcher()
    shell.launcher_closed()
    sits_over(shell, first, held)
    after = steps(shell, held)
    # The walk that brought it to the third column tells of itself before this one's first
    # step, so this one's telling is read from its walking on.
    told = walked_report(shell, toggled)
    assert drew <= 1, f"the cat drew {drew} frames of its own under the launcher: {drawn}"
    assert before, "the cat took no step before the launcher opened"
    last = before[-1]
    assert after, "the cat took no step once the launcher closed, its walk done before it opened"
    # Its walk's clock goes on from where it was held, rather than the walk set off again or
    # its clock run on under the launcher: the clock stood where it was held until the card
    # went, by its own reading, and its first step after is from no sooner than that.
    hold = clock_held_once(after[0])
    assert last["walk"]["t"] <= hold["held"] <= after[0]["walk"]["t"], (
        f"the cat's walk went on at {after[0]['walk']['t']} ms from {last['walk']['t']},"
        f" held at {hold}"
    )
    # Held to its fastest leg over the clock it went on by, so a frame a loaded builder holds
    # is no jump.
    high = json.loads(shell.as_account("niri msg --json focused-output"))["logical"]["height"]
    jumped = jumps([last, after[0]], high)
    assert not jumped, f"the cat went on from where its walk was held: {jumped}"
    held_once(told)


def test_a_walk_set_off_under_the_launcher_waits_for_it_to_close(shell: Shell) -> None:
    """A walk whose rest ends under the launcher's card takes no step until the card goes.

    The keys that set it off came just before the launcher opened, so its walk begins while the
    card is up and is held from its first step, which it takes once the card goes. The keys
    move niri's focus, which goes to the launcher as it opens, so they come first, with the
    toggle in the same command to keep the card's rise well inside the rest.
    """
    first = three_columns(shell, "a walk set off under the launcher")
    since = shell.mark()
    left = "niri msg action focus-column-left"
    # The rest held till the card is up, so the walk sets off under it a whole rest after it's
    # let go, never racing the card's rise.
    with launcher_on_niri.cat_rests_held(shell):
        shell.as_account(f"{left} && {left} && {shell.ipc('toggle')}")
        shell.launcher_ready()
        shell.as_account(f"{counting(shell)} start")
        early = steps(shell, since)
    assert not early, f"the cat stepped with its rest held under the launcher: {early[:3]}"
    # Let go, the rest runs whole and sets the walk off under the card, held from its start,
    # which the cat says before any step; closing before then would see a walk set off after.
    heard(shell, lambda report: bool((placed(report) or {}).get("walkHeld")), since)
    drew, drawn = cat_frames_of_its_own(shell)
    under = steps(shell, since)
    # The walk before tells of itself as this one sets off, under the card, so this one's
    # telling is read from here.
    closing = shell.mark()
    shell.close_launcher()
    shell.launcher_closed()
    sits_over(shell, first, since)
    after = steps(shell, since)
    told = walked_report(shell, closing)
    assert not under, f"the cat walked under the launcher: {under[:3]}"
    # Its walk set off under the card is started and held at once, asking niri of nothing. One
    # frame is still allowed, as when its start asked for the one niri drew it at its seat
    # (2026-11-19, round 6's run); whether a start that asks nothing draws it isn't yet read.
    assert drew <= 1, f"the cat drew {drew} frames of its own under the launcher: {drawn}"
    assert after, "the cat took no step once the launcher closed"
    # Held from its start: its clock stood at its start under the card, by its own reading.
    hold = clock_held_once(after[0])
    assert hold["held"] <= after[0]["walk"]["t"], (
        f"the cat's first step came {after[0]['walk']['t']} ms into its walk, held at {hold}"
    )
    # Held once says its walk was set off under the card, not after it went.
    held_once(told)


def test_a_column_off_the_screen_is_walked_to_along_the_strip(shell: Shell) -> None:
    """Focusing a column off the screen's edge, it keeps to its own window as niri scrolls.

    Joel, 2026-11-14 17:24: "is the kitty supposed to be climbing down the sides of windows
    yet? ... focusing to a window off the left or right edge". niri lays a workspace's columns
    out on one strip and scrolls it, so through the rest it stands on the window it sat on
    wherever the scroll has it, never left in the air where that window was or put down on
    another it never walked to, and once the keys rest it comes back in at that edge and walks
    to the column they went to, a step at a time and never nowhere. How it's carried and comes
    in is MarginCat.js's and MarginCatStacked.js's, held in Qt's engine
    (margin-cat-one-screen.qml); here, only that niri's scroll reaches it.
    """
    first = three_columns(shell, "a walk off the edge")
    windows = {window["title"]: window for window in shell.windows()}
    third = windows["a column a walk off the edge sets off from"]
    screen = json.loads(shell.as_account("niri msg --json focused-output"))["logical"]
    across, high = screen["width"], screen["height"]
    off = laid_out(shell, first)["tile_pos_in_workspace_view"][0]
    assert off < 0, f"the first column was on the screen, at {off} of {across}: the case's own"
    sat_at = laid_out(shell, third)["tile_pos_in_workspace_view"][0]
    wake(shell)
    since = shell.mark()
    # By its id, since the cases before leave windows of their own on the strip ahead of it.
    shell.as_account(f"niri msg action focus-window --id {first['id']}")
    # Once niri's scroll is still, and before the keys rest, it stands where niri has the
    # window it sat on: over it, or off the screen beyond the edge with it.
    gone = laid_out(shell, third)
    left, top = gone["tile_pos_in_workspace_view"]
    width = gone["tile_size"][0]

    def carried(report: str) -> bool:
        at = placed(report)
        if at is None or at.get("walk"):
            return False
        middle = at["x"] + at["size"] / 2
        stands = at["y"] + at["size"] + at["air"]
        # Past the edge with its window, over that window, wherever niri has its top, and
        # drawn there, its ride done: its place is set as the ride sets off, so a ride whose
        # lag never cleared would pass on its place alone.
        on = left <= middle <= left + width and abs(at["x"] - at["drawn"]["x"]) < FLUSH
        return bool(on and (left >= across or abs(stands - top) < FLUSH))

    try:
        shell.reported(SITS, carried, since, timedelta(seconds=RESTS))
    except AssertionError:
        said, _ = shell.said_since(since)
        sat = [report for report in said if report.startswith(SITS)]
        # The first reports after the keys went say what it was doing as niri scrolled, a
        # walk under way or nothing, which the last, a walk to the keys, never do.
        pytest.fail(
            f"niri scrolled its window to {left}, {top}, {width} wide, on a screen {across}"
            f" wide, and the cat never stood with it before the keys rested: first"
            f" {sat[:3]}, last {sat[-2:]}"
        )
    sits_over(shell, first, since)
    said, _ = shell.said_since(since)
    reports = [report[len(SITS) :] for report in said if report.startswith(SITS)]
    nowhere = [report for report in reports if placed(report) is None]
    assert not nowhere, f"the cat went from the screen: {nowhere[:2]}"
    # As niri's scroll sets off, it's drawn short of its new place by what's left of the scroll,
    # as its window is, never at that place at once or past it.
    scroll = left - sat_at
    behind = [
        (at["x"] - at["drawn"]["x"]) / scroll
        for at in map(placed, reports)
        if at is not None and not at.get("walk") and at["drawn"]["x"] != at["x"]
    ]
    assert behind, f"niri scrolled its window {scroll} and the cat was never drawn behind it"
    assert 0 < behind[0] <= 1, f"drawn {behind[0]:.2f} of the scroll behind its place"
    walked = steps(shell, since)
    assert walked, "the cat took no step to the column off the edge"
    # Carried off one edge with its window, it comes back in at that edge, never the other, nor
    # from where its window went.
    assert left >= across or left + width <= 0, f"niri left its window on the screen at {left}"
    first_x, size = walked[0]["x"], walked[0]["size"]
    if left >= across:
        assert across / 2 < first_x <= across + size, (
            f"carried off the right edge, it came back in at {first_x} of {across}"
        )
    else:
        assert -size <= first_x < across / 2, (
            f"carried off the left edge, it came back in at {first_x} of {across}"
        )
    jumped = jumps(walked, high)
    assert not jumped, f"the cat jumped along the strip: {jumped[:3]}"


def test_a_step_may_go_as_far_as_its_pace_in_a_held_frame_and_no_farther() -> None:
    """A walk's step is held to two of its size, or to its fastest leg over a frame held longer.

    At 12 px across 8 cells, 16 pixels of its drawing, its fastest leg across goes 648 px a
    second, and a stride is 4.5 px:
    a frame held 200 ms on the walk's clock may carry it 134 px across, and no more. Down, a
    leap from the top of a screen 851 px tall lands at about 1011 px a second, so the same frame
    may carry it 206 px down, and no more. 26 px in 16 ms, under 15 px by its pace, is a jump,
    and 24 px, two of its size, never is.
    """

    def at(x: float, t: float, y: float = 40) -> Json:
        return {"x": x, "y": y, "size": 12, "cells": 16, "walk": {"t": t}}

    high = 851
    assert jumps([at(1066, 1000), at(1040, 1217)], high) == []
    assert jumps([at(1066, 1000), at(932, 1200)], high) == []
    assert jumps([at(1066, 1000), at(930, 1200)], high) == [
        "136 px from 1066, 40 at 1000 ms to 930, 40 at 1200 ms, its size 12"
    ]
    assert jumps([at(1066, 1000), at(1066, 1200, 246)], high) == []
    assert jumps([at(1066, 1000), at(1066, 1200, 248)], high) == [
        "208 px from 1066, 40 at 1000 ms to 1066, 248 at 1200 ms, its size 12"
    ]
    assert jumps([at(1066, 1000), at(1042, 1016)], high) == []
    assert jumps([at(1066, 1000), at(1040, 1016)], high) == [
        "26 px from 1066, 40 at 1000 ms to 1040, 40 at 1016 ms, its size 12"
    ]


def test_keys_back_on_its_column_ride_it_back_with_its_window(shell: Shell) -> None:
    """Keys back on its own column once niri's scroll away has settled, it rides back.

    niri's spring settles in about a quarter of a second and the keys rest only after two,
    so the cat can be still, carried off with its window, when the keys come back to its own
    column and niri scrolls the strip back. It comes back drawn with its window, never put
    down on its seat at once ahead of it (#6483's council, 2026-11-25), unless the shell heard
    of the scroll back only once niri's spring was done, its window already at rest.

    Its own column is wide and the other's left of it, so niri scrolls its window along but
    keeps its middle, where the cat sits, on the screen: carried off the screen, the cat comes
    in from its edge to the keys at once, which is no ride back (2026-11-25, gates-6483b).
    """
    first = shell.opened("a column a ride back goes to")
    since = shell.mark()
    third = shell.opened("a column a ride back sets off from")
    shell.as_account("niri msg action set-column-width 80%")
    sits_over(shell, third, since)
    time.sleep(LANDS)
    sat_at = laid_out(shell, third)["tile_pos_in_workspace_view"][0]
    wake(shell)
    with launcher_on_niri.cat_rests_held(shell):
        ride_back_held(shell, first, third, sat_at)


def ride_back_held(shell: Shell, first: Json, third: Json, sat_at: float) -> None:
    """Send the keys away and back with the cat's rest held, and see it ride back or sit.

    The keys must come back before they rest on the other column, or the cat walks there, so
    the rest is held: the case waits on niri's scroll and the cat's ride, never on time.
    """
    since = shell.mark()
    shell.as_account(f"niri msg action focus-window --id {first['id']}")
    # niri says where its scroll will bring the window as it sets off, so one read is enough,
    # and none of the keys' rest goes on waiting for it to stand still.
    away = layout_now(shell, third)
    gone, width = away["tile_pos_in_workspace_view"][0], away["tile_size"][0]
    across = json.loads(shell.as_account("niri msg --json focused-output"))["logical"]["width"]
    assert gone != sat_at, f"niri left its window at {sat_at}: the case's own"
    assert gone + width / 2 < across, f"niri scrolled its middle off at {gone}: the case's own"

    # Still over its window where niri scrolled it, drawn at its place, its ride done: a
    # report after the ride's own, never one from before niri carried it.
    ride: list[Json] = []
    still: list[Json] = []

    def settled(report: str) -> bool:
        at = placed(report)
        if at is None or at.get("walk"):
            return False
        if abs(at["x"] - at["drawn"]["x"]) >= 1:
            ride.append(at)
            return False
        if (
            ride
            and at.get("window") == third["id"]
            and abs(at["x"] - at["drawn"]["x"]) < FLUSH
            and gone <= at["x"] + at["size"] / 2 <= gone + width
        ):
            still.append(at)
        return bool(still)

    heard(shell, settled, since)
    held = still[0]["x"]
    # The scroll it heard of last before the keys came back, the scroll away, as the shell
    # dated it, so one it hears after can be told from it on the shell's own clock.
    away_began: float | None = still[-1].get("scrollBegan")
    back = shell.mark()
    shell.as_account(f"niri msg action focus-window --id {third['id']}")

    def left_where_held(report: str) -> bool:
        at = placed(report)
        return at is not None and (bool(at.get("walk")) or abs(at["x"] - held) >= 1)

    # The shell can hear niri's word of the keys before its word of the scroll back, and says
    # the cat again where it was held, over its own column now, as it waits for the second
    # (MarginCatCarried.js's backOn): a report sits_over takes for its seat. So the case waits
    # first for the cat to leave where it was held, by a ride, a seat at once or a walk.
    heard(shell, left_where_held, back)
    sits_over(shell, third, back)
    said, _ = shell.said_since(back)
    places = [placed(report[len(SITS) :]) for report in said if report.startswith(SITS)]
    # It rides back or sits there at once, never walks: its column is neither grown nor was it
    # held short of its seat (MarginCatCarried.js's backOn). Its rest held, no walk to the
    # other column sets off, so any walk is one.
    walked = [at for at in places if at is not None and at.get("walk")]
    assert not walked, f"the cat walked back to its seat rather than riding: {walked[:1]}"
    back_on = [
        at
        for at in places
        if at is not None and not at.get("walk") and at.get("window") == third["id"]
    ]
    rode = [at for at in back_on if abs(at["drawn"]["x"] - at["x"]) >= 1]
    if not rode:
        seated_as_heard_late(back_on, held, away_began)
        return
    # A ride on a scroll it never heard is a guess at one, not niri's scroll back carrying it.
    heard_the_scroll_back(rode[0], away_began)
    # Drawn short of its seat by what's left of the scroll back, as its window is, from where
    # it was held: never set off from elsewhere, nor ahead of its window.
    scroll = rode[0]["x"] - held
    short = (rode[0]["x"] - rode[0]["drawn"]["x"]) / scroll if scroll else 0
    assert 0 < short <= 1, f"drawn {short:.2f} of the scroll back short of its place"


def heard_the_scroll_back(back: Json, away: float | None) -> None:
    """Fail unless the cat, back on its seat or riding there, dated a scroll after the one away.

    Its report says when the last scroll it heard of began, on the shell's own clock, so a shell
    that never heard the scroll back, dating only the scroll away or none, fails whether it rode
    or sat at once.
    """
    began = back["scrollBegan"]
    assert began is not None, f"the cat came back to its seat dating no scroll it heard: {back}"
    assert away is None or began > away, (
        f"the cat came back to its seat, the last scroll it heard of begun at {began},"
        f" no later than the scroll away at {away}, both as the shell dated them"
    )


def seated_as_heard_late(back_on: list[Json], held: float, away: float | None) -> None:
    """Fail unless the cat, put back on its seat at once, heard of niri's scroll back late.

    A shell that hears of niri's scroll back only once niri's spring is done, as a loaded
    builder's can, finds its window at rest and sits on it at once, as it should. Its first
    report off where it was held says how long before the scroll began, so one that missed a
    scroll still under way fails (C1BD3E07, 2026-11-26); and when, so one that never heard the
    scroll back, dating only the scroll away, fails too.
    """
    seated = next((at for at in back_on if abs(at["x"] - held) >= 1), None)
    assert seated is not None, f"the cat never left {held} for its seat: {back_on[-2:]}"
    heard_the_scroll_back(seated, away)
    heard_late = seated["scrolled"] >= seated["slides"]
    assert heard_late, (
        "niri scrolled its window back and the cat was put on its seat at once, "
        f"{seated['scrolled']} ms into a scroll of {seated['slides']}"
    )


def walked_report(shell: Shell, since: int) -> Json:
    """Wait for the cat to tell of a walk since the mark, and give the one it told of."""
    shell.reported(WALKED, lambda _: True, since, timedelta(seconds=TOLD))
    said, _ = shell.said_since(since)
    told: list[Json] = [
        json.loads(line[len(WALKED) :].split(" ", 1)[1]) for line in said if line.startswith(WALKED)
    ]
    assert len(told) == 1, f"the cat told of {len(told)} walks: {told}"
    return told[0]


def held_once(told: Json) -> None:
    """Check a walk told of was held once, with the hold left out of its frames and gaps."""
    assert told["held"] == 1, f"the cat said its walk was held {told['held']} times: {told}"
    answered = told["frames"] + told["unseen"]
    # Every frame it presented was begun, bar the one on its way as the card rose, whose
    # beginning falls in the hold, so a walk that left out more than its hold says fewer.
    assert told["frames"] <= told["begun"] + 1, (
        f"the walk presented {told['frames']} frames, but said it began {told['begun']}: {told}"
    )
    assert answered >= told["begun"], (
        f"niri was asked of {answered} of the {told['begun']} frames it drew: {told}"
    )
    # The gap it left out is the one across the hold's end, on the one clock both are read on:
    # its frame before is no later than the hold's end, and the one after no sooner.
    across = told["across"]
    assert len(across) == 1, f"the walk left out {len(across)} gaps for one hold: {told}"
    gap = across[0]
    assert gap["released"] is not None, f"the walk said no end to its hold: {told}"
    assert gap["before"] is None or gap["before"] <= gap["released"], (
        f"the walk left out a gap after its hold ended: {gap}"
    )
    assert gap["after"] is None or gap["after"] >= gap["released"], (
        f"the walk left out a gap before its hold ended: {gap}"
    )


def clock_held_once(step: Json) -> Json:
    """Give a walk's one hold under the card, failing unless its clock stood still through it.

    The walk says where its clock stood as the card rose over it and as the card went, so a
    clock run on under the card reads more at its end than at its start, whatever the time.
    """
    holds = step["walk"]["holds"]
    assert len(holds) == 1, f"the cat's walk was held {len(holds)} times: {holds}"
    hold: Json = holds[0]
    assert hold["released"] == hold["held"], f"the cat's walk clock ran on under the card: {hold}"
    return hold


def three_columns(shell: Shell, named: str) -> Json:
    """Open three columns with the launcher warm and closed, the cat over the last of them.

    A cold launcher's first opening can take longer than a walk lasts, so the shell is left to
    warm and the launcher opened once first, and a walk is held by the launcher's card, not its
    first load. Gives the first column.
    """
    launcher_on_niri.warmed(shell)
    shell.as_account(shell.ipc("toggle"))
    shell.launcher_ready()
    shell.close_launcher()
    shell.launcher_closed()
    since = shell.mark()
    first = shell.opened(f"a column {named} goes to")
    shell.opened(f"a column {named} goes by")
    third = shell.opened(f"a column {named} sets off from")
    sits_over(shell, third, since)
    # Its last frame over the new column lands a moment after it says it sits there.
    time.sleep(LANDS)
    return first


def test_the_cat_takes_no_keys_on_a_layer_of_its_own(shell: Shell) -> None:
    """It's under the windows, taking no keys, so typing goes where it went before.

    The margin, the launcher and notices stay over it, on the overlay layer, so a mark's ink
    lies over its paws as it perches there, and it never hides one (VKCF3Z, 3d799798).
    """
    shell.opened("a column under the cat")
    on_layer(shell, "Bottom")
    (layer,) = layered(shell, 1)
    over = json.loads(shell.as_account("niri msg --json layers"))
    under = [
        (one["namespace"], one["layer"])
        for one in over
        if one["namespace"] in {"margin", "launcher", "notifications"} and one["layer"] != "Overlay"
    ]
    assert not under, f"these are under the overlay layer, beside the cat: {under}"
    assert layer["keyboard_interactivity"] == "None", (
        f"the cat takes keys: {layer['keyboard_interactivity']}"
    )


def on_layer(shell: Shell, wanted: str) -> None:
    """Wait until niri lists the cat's one layer surface on this layer.

    A failure gives the cat's last report, which says whether the shell asked for it over
    the windows, and niri's word on the window it sits on, so the cat's rule and the
    surface niri took tell themselves apart.
    """
    deadline = time.monotonic() + LAYERED
    (layer,) = layered(shell, 1)
    while layer["layer"] != wanted:
        if time.monotonic() >= deadline:
            said, _ = shell.said_since(0)
            last = next((one for one in reversed(said) if one.startswith(SITS)), "")
            at = placed(last[len(SITS) :]) if last else None
            seat = [one for one in shell.windows() if at and one["id"] == at.get("window")]
            assert layer["layer"] == wanted, f"on {layer['layer']}: {last}; its seat {seat}"
        time.sleep(POLL)
        (layer,) = layered(shell, 1)


def seated(shell: Shell, since: int) -> tuple[Json, Json]:
    """Give where the cat's newest report since the mark has it sit, and the column under it."""
    said, _ = shell.said_since(since)
    last = next(report for report in reversed(said) if report.startswith(SITS))
    at = placed(last[len(SITS) :])
    assert at is not None, f"the cat said it's nowhere: {last}"
    return at, json.loads(last.split(" over ", 1)[1])


def inks(shell: Shell, at: Json, wanted: Callable[[int], bool]) -> int:
    """Wait until the cat's box holds as much of its ink as wanted, and give how much."""
    scale = json.loads(shell.as_account("niri msg --json outputs"))["winit"]["logical"]["scale"]
    deadline = time.monotonic() + LAYERED
    drawn = inked(boxed(shell, at, scale), at["hue"])
    while not wanted(drawn) and time.monotonic() < deadline:
        time.sleep(POLL)
        drawn = inked(boxed(shell, at, scale), at["hue"])
    return drawn


def shows_whole(shell: Shell, since: int, window: Json) -> tuple[int, int]:
    """Wait until the cat's box holds all the ink its newest drawing has, and give both.

    Each look is held to the report newest at the time, since a cat that has just sat can
    settle into a drawing a pixel different from the one it sat down in (2026-11-16: 36 of
    37 showed, the 37 read from a report before its pose changed). Only a report with it sat
    on `window` is judged, so a cat that left it is never judged where it went.
    """
    scale = json.loads(shell.as_account("niri msg --json outputs"))["winit"]["logical"]["scale"]
    deadline = time.monotonic() + LAYERED
    while True:
        at, _ = seated(shell, since)
        on = at.get("window") == window["id"]
        whole = at["lit"] * at["cell"] ** 2
        drawn = inked(boxed(shell, at, scale), at["hue"]) if on else 0
        if (on and drawn == whole) or time.monotonic() >= deadline:
            assert on, f"the cat left its window as it was judged: {at}"
            return drawn, whole
        time.sleep(POLL)


def test_windows_cover_it_but_a_floating_one_holds_it_over_them(shell: Shell) -> None:
    """Under the windows, one passing in front of it covers it, never wearing it on its face.

    That holds however late the shell hears niri, where on top a loaded machine showed it on
    a sliding window's face (VKCF3Z, 3fe38ef5). Standing on a floating window, which sits in
    front of the tiled ones, it's over them, or the tiled window behind would hide it (Joel,
    2026-11-13 18:59), and back under them once it leaves.
    """
    # The lower of two rows, so it sits in the gap between them, with room above it for a
    # floating window to cover it.
    upper = shell.opened("a row over the one a floating window goes in front of")
    since = shell.mark()
    tiled = shell.opened("a row a floating window goes in front of")
    shell.as_account("niri msg action consume-or-expel-window-left")
    sits_over(shell, tiled, since)
    on_layer(shell, "Bottom")
    _, column = seated(shell, since)
    shown, whole = shows_whole(shell, since, tiled)
    assert shown == whole, f"in a gap under the windows, {shown} of its {whole} pixels show"
    since = shell.mark()
    floated = shell.opened("a floating window in front of a tiled one")
    shell.as_account(f"niri msg action toggle-window-floating --id {floated['id']}")
    asked = (round(column["left"] + column["width"] / 4), round(column["top"] + 120))
    shell.as_account(
        f"niri msg action move-floating-window --id {floated['id']} -x {asked[0]} -y {asked[1]}"
    )
    sits_over(shell, floated, since)
    on_layer(shell, "Top")
    _, floating = seated(shell, since)
    shown, whole = shows_whole(shell, since, floated)
    assert shown == whole, f"on a floating window over a tiled one, {shown} of {whole} show"
    # Where niri put it against where it was asked to, since a floating window's place is
    # the working area's, which the margin's layer may take some of.
    off = (floating["left"] - asked[0], floating["top"] - asked[1])
    since = shell.mark()
    shell.as_account(f"niri msg action focus-window --id {tiled['id']}")
    sits_over(shell, tiled, since)
    on_layer(shell, "Bottom")
    at, _ = seated(shell, since)
    over = (round(at["x"] - 40 - off[0]), round(at["y"] - 40 - off[1]))
    shell.as_account(
        f"niri msg action move-floating-window --id {floated['id']} -x {over[0]} -y {over[1]}"
    )
    shown = inks(shell, at, lambda drawn: drawn == 0)
    assert shown == 0, f"a floating window moved in front of it, {shown} of its pixels show"
    for window in (floated, tiled, upper):
        shell.close(window)


def counting(shell: Shell) -> str:
    """Give the command that counts the shell's frames by window (Frames.qml)."""
    return f"qs -p {shell.folder} ipc call frames"


def sitting(at: Json | None, scale: float) -> TypeGuard[Json]:
    """Say whether the cat's report has it sitting, sized for the scale, so its box is known.

    Its first report at a new scale can still be sized for the old one, and a walking cat's
    report runs ahead of the screen, so neither says what a look should find.
    """
    return (
        at is not None
        and at.get("walk") is None
        and round(at["size"] * scale) == at["cell"] * at["cells"]
    )


def cat_frames(shell: Shell) -> tuple[int, Json]:
    """Give the frames the cat's windows drew since the count started, and every window's."""
    drawn = json.loads(shell.as_account(f"{counting(shell)} said"))
    return sum(count for name, count in drawn.items() if name.startswith("cat ")), drawn


def cat_frames_of_its_own(shell: Shell) -> tuple[int, Json]:
    """Give the frames the cat drew beyond those its still neighbours drew, and every window's.

    A loaded builder once had the whole shell draw again under the launcher, the notices, the
    talk line and the cat 6 frames each (2026-11-20, cat-niri8), with nothing of the cat's
    own moving. A frame every still window drew too is the scene's, so the fewest any drew is
    the floor, a window that drew none counted as none, and only what the cat drew past it is
    its own.
    """
    drew, drawn = cat_frames(shell)
    floor = min(drawn.get(name, 0) for name in STILL_WINDOWS)
    return max(0, drew - floor), drawn


def test_the_cat_dozes_off_with_no_keys_drawing_nothing_more(shell: Shell) -> None:
    """With no keys it draws nothing, then curls up asleep in a frame, and a key wakes it.

    Thirty seconds with nothing typed draw none of its frames (VKCF3Z, 2026-11-12: "30 s idle
    draws 0 frames"), its doze has it asleep, and asleep it draws nothing new.
    """
    since = shell.mark()
    sits_over(shell, shell.opened("a column to doze over"), since)
    # Its last frame over the new column lands a moment after it says it sits there.
    time.sleep(LANDS)
    since = shell.mark()
    shell.press_as_him("F24")
    shell.as_account(f"{counting(shell)} start")
    time.sleep(IDLE)
    still, drawn = cat_frames(shell)
    said, _ = shell.said_since(since)
    sat = [report for report in said if report.startswith(SITS)]
    assert still == 0, (
        f"the cat drew {still} frames in {IDLE:.0f} s with no keys: {drawn}; it said {sat}"
    )
    shell.reported(SITS, asleep, since, timedelta(seconds=DOZES))
    time.sleep(LANDS)
    dozed, drawn = cat_frames(shell)
    assert dozed <= POSED, f"the cat drew {dozed} frames dozing off: {drawn}"
    since = shell.mark()
    shell.press_as_him("F24")
    heard(shell, lambda said: not asleep(said), since)


def stretching(said: str) -> bool:
    """Say whether a report has the cat stretching where it sits."""
    at = placed(said)
    return at is not None and bool(at.get("stretching"))


def test_the_cat_stretches_as_the_screen_unlocks(shell: Shell) -> None:
    """As the lock lets the screens go it stretches for a moment, in one pose, then sits.

    The lock's word is written where Lock.qml writes it, so no lock covers the nested screen,
    and a shell that starts unlocked never stretches, since nothing was let go. Lock.qml swaps
    the file whole, as Quickshell's FileView writes unless told otherwise, and the unlock here
    is swapped in so too. The lock is written in place and the file emptied after it, as a
    reader finds one written in place between its emptying and its writing, which this case
    once did by its own writes: the cat holds the lock through that read, and stretches all
    the same.
    """
    since = shell.mark()
    sits_over(shell, shell.opened("a column to stretch over"), since)
    marker = Path(os.environ["XDG_RUNTIME_DIR"]) / "quickshell-locked"
    said, _ = shell.said_since(0)
    started = [report for report in said if report.startswith(SITS)]
    assert not any(stretching(report[len(SITS) :]) for report in started), (
        f"the cat stretched with nothing unlocked: {started}"
    )
    # The cat hears the lock's word by watching its file, a moment after it's written, and is
    # held still once it has. It's asked what it holds of the lock and what the file last read,
    # never its level alone: that's still for other causes too, and says nothing of which
    # words the cat read.
    level = f"qs -p {shell.folder} ipc call cat level"
    lock = f"qs -p {shell.folder} ipc call cat lockHeld"

    def held() -> dict[str, str | None]:
        answer = shell.as_account(lock).strip()
        words: dict[str, str | None] = json.loads(answer) if answer else {}
        return words

    def swapped(word: str) -> None:
        # Whole, as Lock.qml's FileView writes it: a reader finds the old word or the new.
        whole = marker.with_name(f"{marker.name}.new")
        whole.write_text(word)
        whole.replace(marker)

    # A shell that doesn't report says nothing of its lock, and the waits below would read that
    # as a lock never heard. Still before the lock, the level after it would say nothing of it.
    assert held(), "the shell says nothing of its lock: does it report (Options.reports)?"
    before = shell.as_account(level).strip()
    assert before not in {"", "still"}, f"the cat was {before or 'unsaid'} before the lock"
    marker.write_text("locked\n")
    # The shell lasts the whole module, so a lock left written would hold every later cat still.
    try:
        deadline = time.monotonic() + launcher_on_niri.WAITING.total_seconds()
        while held().get("said") != "locked":
            assert time.monotonic() < deadline, f"the cat never heard the lock:\n{shell.tail()}"
            time.sleep(POLL)
        stilled = shell.as_account(level).strip()
        assert stilled == "still", f"the cat was {stilled or 'unsaid'} with the lock heard"
        # Emptied, and read so: what was read till now was the lock's word, so an empty read
        # is of this emptying. The cat forgot the lock at such a read, and the unlock written
        # after it stretched nothing.
        marker.write_text("")
        deadline = time.monotonic() + launcher_on_niri.WAITING.total_seconds()
        while (emptied := held()).get("read") != "":
            assert time.monotonic() < deadline, (
                f"the cat never read the lock's file emptied: {emptied}\n{shell.tail()}"
            )
            time.sleep(POLL)
        assert emptied.get("said") == "locked", (
            f"the cat let the lock go at a file read empty: {emptied}"
        )
        since = shell.mark()
    finally:
        swapped("unlocked\n")
    stretched = False

    def sat_after_stretching(said: str) -> bool:
        # Each report is read once, in the order said, so a sit passes only after a stretch.
        nonlocal stretched
        if stretching(said):
            stretched = True
            return False
        at = placed(said)
        return stretched and at is not None and at.get("walk") is None

    try:
        heard(shell, sat_after_stretching, since)
    except AssertionError as never:
        # Which words the cat read, which a red of this wait couldn't say before.
        failed = f"{never}\nof the lock, the cat holds: {held()}"
        raise AssertionError(failed) from None


def test_the_cat_goes_in_fullscreen(shell: Shell) -> None:
    """A window in fullscreen leaves no gap above it, so the cat goes, and comes back after."""
    since = shell.mark()
    filling = shell.opened("a column to fill the screen")
    sits_over(shell, filling, since)
    layered(shell, 1)
    since = shell.mark()
    shell.as_account("niri msg action fullscreen-window")
    heard(shell, lambda said: placed(said) is None, since)
    layered(shell, 0)
    shell.as_account("niri msg action fullscreen-window")
    layered(shell, 1)


def test_leaving_and_coming_back_at_1_5_works_its_place_out_once(shell: Shell) -> None:
    """At 1.5 the cat goes and comes back without its place depending on itself.

    Its window's scale and the screen's differ at a fractional scale, so showing or hiding the
    window moved the scale its place is worked out from: Joel's shell logged a binding loop on
    `place` 327 times from 15:12 to 15:57 on 2026-11-12, three around each launcher opening,
    and read a place left undefined meanwhile ("Cannot read property 'x' of undefined").
    """
    since = shell.mark()
    filling = shell.opened("a column to leave at 1.5")
    sits_over(shell, filling, since)
    began = shell.mark()
    shell.as_account("niri msg output winit scale 1.5")
    try:
        for _ in range(2):
            since = shell.mark()
            shell.as_account("niri msg action fullscreen-window")
            heard(shell, lambda said: placed(said) is None, since)
            since = shell.mark()
            shell.as_account("niri msg action fullscreen-window")
            heard(shell, lambda said: placed(said) is not None, since)
        with shell.log.open("rb") as log:
            log.seek(began)
            looped = [
                line
                for line in log.read().decode(errors="replace").splitlines()
                if ("Binding loop" in line or "TypeError" in line) and "MarginCat" in line
            ]
        assert not looped, f"the cat's place depended on itself, or went unread: {looped}"
    finally:
        shell.as_account("niri msg output winit scale 1")


def screen() -> Path:
    """Give where a screenshot taken only to be read goes."""
    return Path(os.environ["TMPDIR"]) / "screen.png"


def picture(shell: Shell, taken: Path, rows: int | None = None) -> tuple[int, bytes]:
    """Take the screen as niri draws it, in its own pixels, and give its width and its pixels.

    Only its first `rows` where given: unfiltering a whole screen in Python takes seconds on a
    loaded builder, which left a wait for the cat two looks at it (2026-11-12, 2 of 6 runs).

    niri's own screenshot rather than grim's: grim scales its picture by the output's pixels
    over its logical size, which niri rounds at 1.5 (1276 over 851), so it filters every
    edge by a hair and smears pixels the screen has whole.
    """
    taken.unlink(missing_ok=True)
    shell.as_account(f"niri msg action screenshot-screen --show-pointer false --path {taken}")
    deadline = time.monotonic() + LAYERED
    while not taken.exists() or taken.stat().st_size == 0:
        assert time.monotonic() < deadline, f"niri wrote no screenshot to {taken}"
        time.sleep(POLL)
    return decoded(taken.read_bytes(), rows)


def decoded(png: bytes, upto: int | None = None) -> tuple[int, bytes]:
    """Give a PNG's width and its pixels as red, green and blue bytes, as niri writes one."""
    assert png.startswith(b"\x89PNG\r\n\x1a\n"), "niri's screenshot isn't a PNG"
    at, width, height, channels, packed = 8, 0, 0, 0, b""
    while at < len(png):
        (length,) = struct.unpack(">I", png[at : at + 4])
        kind, data = png[at + 4 : at + 8], png[at + 8 : at + 8 + length]
        if kind == b"IHDR":
            width, height, depth, colour = struct.unpack(">IIBB", data[:10])
            assert depth == BYTE, f"niri's screenshot has {depth} bits a channel"
            channels = {RGB: 3, RGBA: 4}[colour]
        elif kind == b"IDAT":
            packed += data
        at += 12 + length
    raw, stride = zlib.decompress(packed), width * channels
    rows: list[bytearray] = []
    for row in range(height if upto is None else min(upto, height)):
        start = row * (stride + 1)
        line = bytearray(raw[start + 1 : start + 1 + stride])
        unfilter(raw[start], line, rows[-1] if rows else bytearray(stride), channels)
        rows.append(line)
    pixels = b"".join(rows)
    if channels == RGB:
        return width, pixels
    return width, b"".join(pixels[spot : spot + 3] for spot in range(0, len(pixels), 4))


def unfilter(kind: int, line: bytearray, above: bytearray, channels: int) -> None:
    """Undo a PNG row's filter in place, from the row above it (the PNG standard, 9.2)."""
    for spot, value in enumerate(line):
        left = line[spot - channels] if spot >= channels else 0
        up = above[spot]
        corner = above[spot - channels] if spot >= channels else 0
        guess = [0, left, up, (left + up) // 2, paeth(left, up, corner)][kind]
        line[spot] = (value + guess) & 0xFF


def paeth(left: int, up: int, corner: int) -> int:
    """Give whichever neighbour is nearest left + up - corner, as PNG's Paeth filter does."""
    guess = left + up - corner
    near = min((abs(guess - left), 0), (abs(guess - up), 1), (abs(guess - corner), 2))
    return (left, up, corner)[near[1]]


def anywhere(shell: Shell, hue: str) -> str:
    """Say where on the whole screen pixels near `hue` are, for a cat not found in its box."""
    width, pixels = picture(shell, screen())
    spots = [
        (spot % width, spot // width)
        for spot in range(len(pixels) // 3)
        if near(pixels[spot * 3 : spot * 3 + 3].hex(), hue)
    ]
    if not spots:
        return f"no pixel near it on the {width} pixels wide screen"
    columns, rows = [x for x, _ in spots], [y for _, y in spots]
    return (
        f"{len(spots)} pixels near it on the {width} pixels wide screen, from "
        f"({min(columns)}, {min(rows)}) to ({max(columns)}, {max(rows)})"
    )


def near(colour: str, hue: str) -> bool:
    """Say whether each of a colour's channels is within NEAR of the hue's."""
    pairs = zip(bytes.fromhex(colour[-6:]), bytes.fromhex(hue[-6:]), strict=True)
    return all(abs(a - b) <= NEAR for a, b in pairs)


def inked(colours: Counter[str], hue: str) -> int:
    """Count the pixels of the ink the cat's hue comes out as, its box's commonest near it.

    The software renderer gives a theme's colour back a step or two off in its channels, so the
    ink is the colour it drew rather than the hue it was asked for. A cell split across a
    pixel mixes with the gap behind it into colours the count leaves out.
    """
    ink = [count for colour, count in colours.most_common() if near(colour, hue)]
    return ink[0] if ink else 0


def drawn_as(shell: Shell, at: Json, scale: float) -> str:
    """Draw the cat's box as the screen has it: # its exact hue, ~ near it, . anything else."""
    width, pixels = picture(shell, screen())
    left, top = round(at["x"] * scale) - 1, max(0, round(at["y"] * scale) - 1)
    across = round(at["size"] * scale) + 2
    hue = at["hue"][-6:].lower()

    def mark(spot: int) -> str:
        colour = pixels[spot * 3 : spot * 3 + 3].hex()
        return "#" if colour == hue else "~" if near(colour, hue) else "."

    # A box past the screen's edge, the cat on its floor, is drawn only as far as the screen.
    height = len(pixels) // (width * 3)
    columns = range(max(0, left), min(width, left + across))
    return "\n".join(
        "".join(mark(row * width + column) for column in columns)
        for row in range(top, min(height, top + across))
    )


def boxed(shell: Shell, at: Json, scale: float) -> Counter[str]:
    """Count each colour of the screen's pixels in the cat's box and a pixel around it.

    Only those on the screen: the cat's first report at a new scale can still give its place
    at the old one, past the screen's edge at the new, until niri lays the columns out again.
    """
    left, top = round(at["x"] * scale) - 1, max(0, round(at["y"] * scale) - 1)
    across = round(at["size"] * scale) + 2
    width, pixels = picture(shell, screen(), top + across)
    tall = len(pixels) // (width * 3)
    return Counter(
        "#" + pixels[(row * width + column) * 3 : (row * width + column) * 3 + 3].hex()
        for row in range(top, min(top + across, tall))
        for column in range(max(0, left), min(left + across, width))
    )


@pytest.mark.parametrize("scale", [2, 1.5])
def test_the_cat_is_drawn_in_whole_pixels(shell: Shell, scale: float) -> None:
    """At 1.5 as at 2, every lit cell is whole device pixels of its hue, none blurred.

    Each lit cell drawn whole gives the cell's pixels squared of exactly the hue, and a cell
    blurred or split across a pixel gives fewer, so the count says it's sharp. The screen is
    kept as the check's result, for a look at it (WCJQSG, 2026-11-12: "Send VKCF3Z a scale-2
    shot of each before it reaches Joel").
    """
    since = shell.mark()
    sits_over(shell, shell.opened(f"a column at {scale}"), since)
    since = shell.mark()
    shell.as_account(f"{counting(shell)} start")
    shell.as_account(f"niri msg output winit scale {scale}")
    began = time.monotonic()
    heard: list[str] = []
    seen = 0
    try:
        # niri lays the columns out again at the new scale a moment after it takes it, so the
        # cat's first report there may still be over the old ones: each try takes its newest.
        # It may walk to a seat there, and on a loaded builder a look can take longer than any
        # fixed wait, so the wait goes by the cat rather than the clock: only a look begun
        # LANDS after its newest report, with it sitting and saying nothing new meanwhile,
        # judges it (FEH1HE and Y2YBTS's gates, 2026-11-14: one look in a 10 s wait, taken
        # before the cat was drawn, and a look taking 32 s while it walked).
        at: Json | None = None
        drawn, wanted, colours = 0, -1, Counter[str]()
        heard_at, judged = began, 0
        while drawn != wanted and judged < JUDGING_LOOKS and time.monotonic() - began < SETTLES_BY:
            said, _ = shell.said_since(since)
            if len(said) > seen:
                heard_at = time.monotonic()
            heard += [
                f"{time.monotonic() - began:.1f}s {report}"
                for report in said[seen:]
                if report.startswith(SITS)
            ]
            seen = len(said)
            sits = [placed(report[len(SITS) :]) for report in said if report.startswith(SITS)]
            at = sits[-1] if sits else None
            looked = time.monotonic()
            if sitting(at, scale):
                wanted = at["lit"] * at["cell"] ** 2
                colours = boxed(shell, at, scale)
                drawn = inked(colours, at["hue"])
                still = len(shell.said_since(since)[0]) == seen and looked - heard_at >= LANDS
                judged = judged + 1 if still else 0
                heard.append(
                    f"{time.monotonic() - began:.1f}s look from {looked - began:.1f}s: "
                    f"{drawn} in its box, {'judged' if still else 'not judged'}"
                )
            if drawn != wanted:
                time.sleep(POLL)
        assert at is not None, f"the cat said nowhere at {scale}"
        # Whether the shell drew the cat's window at all meanwhile, so a cat missing from the
        # screen says which side of the socket kept it.
        frames = cat_frames(shell) if drawn != wanted else (0, {})
        assert drawn == wanted, (
            f"the shell drew {frames[0]} of the cat's frames in the wait, of {frames[1]}; "
            f"at {scale}, {drawn} pixels are the cat's ink, not {at['lit']} cells of "
            f"{at['cell']} squared: {at}; its box holds {colours.most_common(6)}, and "
            f"there are {anywhere(shell, at['hue'])}; drawn:\n{drawn_as(shell, at, scale)}\n"
            f"heard:\n"
            + "\n".join(heard)
            + "\nniri's windows: "
            + shell.as_account("niri msg --json windows")
        )
        kept = Path(os.environ["out"])  # noqa: SIM112, the check's own result, as Nix names it
        kept.mkdir(exist_ok=True)
        picture(shell, kept / f"cat-at-{scale}.png")
    finally:
        shell.as_account("niri msg output winit scale 1")


def moved(shell: Shell, since: int) -> list[Json]:
    """Give each step of a move between workspaces the cat said since the mark, in order."""
    said, _ = shell.said_since(since)
    reports = [placed(report[len(SITS) :]) for report in said if report.startswith(SITS)]
    return [at for at in reports if at is not None and at.get("move")]


def moving(said: str) -> bool:
    """Say whether a report is a step of a move between workspaces."""
    at = placed(said)
    return at is not None and bool(at.get("move"))


def moving_back(said: str) -> bool:
    """Say whether a report is a step of a move up a workspace, the way back from below."""
    at = placed(said)
    return at is not None and bool(at.get("move")) and at["move"]["way"] < 0


def crossed(shell: Shell, since: int, way: int) -> list[Json]:
    """Give a move's steps once it sits, walked as if the workspaces were one screen.

    Down (`way` 1) it goes off the top with the workspace it leaves, never off the bottom, and
    its way drops across the gap to grab a top's corner below (Joel, 2026-11-14 17:30, "drop
    down and grab with its claws on the top of the window below"), or lands on a top with no
    corner in its reach, never on the floor through a window; niri centres a window alone on
    its workspace, so no corner below is in reach and it lands (2026-11-15). Up (-1) it goes
    off the bottom, never the top, and leaps up the gap to hang on a side's foot above, never
    its underside (VKCF3Z fcd95edd). Which it takes is MarginCatStacked.js's, held in Qt's
    engine.
    """
    took = moved(shell, since)
    assert took, "the cat never said a step of its move"
    beats = took[-1]["move"]["beats"]
    leaps = "drops" if way > 0 else "springs"
    caught = {"grabs", "lands"} if way > 0 else {"grabs"}
    assert leaps in beats, f"its way was {beats}"
    assert beats[beats.index(leaps) + 1] in caught, f"its way was {beats}"
    above = [step for step in took if step["y"] + step["size"] <= 0]
    under = [step for step in took if step["y"] + step["size"] >= step["reach"]]
    gone, kept = (above, under) if way > 0 else (under, above)
    assert gone, f"it never went off the screen with its workspace: {took[:3]}"
    assert not kept, f"it went to the screen's other edge: {kept[:3]}"
    assert {step["move"]["way"] for step in took} == {way}, f"it moved {took[:3]}"
    return took


def test_the_cat_walks_between_workspaces_as_if_on_one_screen(shell: Shell) -> None:
    """Up and down a workspace, it rides the one it leaves off the screen and comes in beyond.

    Its ways are MarginCatStacked.js's, frame by frame in Qt's engine; here, only that niri's
    workspaces and their windows reach it, up one and down one: up, it rides the old workspace
    off the bottom and leaps in from below; down, off the top and drops in from above (VKCF3Z
    fcd95edd). Each move's steps are kept as the check's result, for a strip.
    """
    since = shell.mark()
    upper = shell.opened("a workspace to go up to")
    sits_over(shell, upper, since)
    shell.as_account("niri msg action focus-workspace-down")
    since = shell.mark()
    lower = shell.opened("a workspace to go down to")
    sits_over(shell, lower, since)
    wake(shell)
    since = shell.mark()
    shell.as_account("niri msg action focus-workspace-up")
    heard(shell, moving, since)
    sits_over(shell, upper, since)
    up = crossed(shell, since, -1)
    wake(shell)
    since = shell.mark()
    shell.as_account("niri msg action focus-workspace-down")
    heard(shell, moving, since)
    sits_over(shell, lower, since)
    down = crossed(shell, since, 1)
    kept = Path(os.environ["out"])  # noqa: SIM112, the check's own result, as Nix names it
    kept.mkdir(exist_ok=True)
    (kept / "moves.json").write_text(json.dumps({"up": up, "down": down}))


def place_of(shell: Shell, window: Json) -> int:
    """Give the place of a window's workspace among its screen's, as niri counts them."""
    listed = next(one for one in shell.windows() if one["id"] == window["id"])
    spaces = json.loads(shell.as_account("niri msg --json workspaces"))
    return int(next(space["idx"] for space in spaces if space["id"] == listed["workspace_id"]))


def test_a_jump_of_two_workspaces_by_number_moves_it_as_far_as_niri_slides(shell: Shell) -> None:
    """Taken two workspaces off in one slide, it moves that many, off with the one it leaves.

    Joel goes to a workspace by its number and by the launcher's sessions, which take niri
    past the workspaces between in one slide (2026-12-16 06:19Z, "the cat still stays fixed
    on the screen when moving workspaces instead of staying fixed on the window it is perched
    on"). How far it's lifted is MarginCatStacked.js's, frame by frame in Qt's engine; here,
    only that niri's word of such a jump reaches it as the count it is, up and down, and that
    it goes off the screen's edge with its workspace both times and sits where it went.
    """
    since = shell.mark()
    top = shell.opened("a workspace two up")
    sits_over(shell, top, since)
    shell.as_account("niri msg action focus-workspace-down")
    since = shell.mark()
    between = shell.opened("a workspace passed over")
    sits_over(shell, between, since)
    shell.as_account("niri msg action focus-workspace-down")
    since = shell.mark()
    foot = shell.opened("a workspace two down")
    sits_over(shell, foot, since)
    upper, lower = place_of(shell, top), place_of(shell, foot)
    off = lower - upper
    assert off > 1, f"niri has them at {upper} and {lower}, with no workspace between"
    wake(shell)
    since = shell.mark()
    shell.as_account(f"niri msg action focus-workspace {upper}")
    heard(shell, moving, since)
    sits_over(shell, top, since)
    crossed(shell, since, -off)
    wake(shell)
    since = shell.mark()
    shell.as_account(f"niri msg action focus-workspace {lower}")
    heard(shell, moving, since)
    sits_over(shell, foot, since)
    crossed(shell, since, off)


def on_the_floor(said: str) -> bool:
    """Say whether a report has the cat sitting on the screen's floor, still."""
    at = placed(said)
    return at is not None and not at.get("walk") and at["y"] + at["size"] == at["reach"]


def test_an_empty_workspace_has_it_fall_to_the_floor_and_climb_back(shell: Shell) -> None:
    """On a workspace with no windows it sits on the floor, and climbs to one opened there.

    Its fall and climb are MarginCatPaths.js's, frame by frame in Qt's engine; here, only that
    niri's empty workspace reaches it: it's never nowhere from the move on, and sits still at
    the screen's foot until a window comes (VKCF3Z, e5a3ee44).
    """
    since = shell.mark()
    above = shell.opened("a workspace to leave for an empty one")
    sits_over(shell, above, since)
    holding = {window["workspace_id"] for window in shell.windows()}
    spaces = json.loads(shell.as_account("niri msg --json workspaces"))
    empty = next(space for space in spaces if space["id"] not in holding)
    wake(shell)
    since = shell.mark()
    shell.as_account(f"niri msg action focus-workspace {empty['idx']}")
    heard(shell, on_the_floor, since)
    said, _ = shell.said_since(since)
    reports = [report[len(SITS) :] for report in said if report.startswith(SITS)]
    nowhere = [report for report in reports if placed(report) is None]
    assert not nowhere, f"the cat went from the screen: {nowhere[:2]}"
    since = shell.mark()
    there = shell.opened("a window come to an empty workspace")
    sits_over(shell, there, since)


def the_turn(places: list[Json | None]) -> tuple[int, Json, Json | None]:
    """Find where a move down turned back up, in the places the cat said.

    It gives the second move's first place, by its index, and the place said just before it,
    which that is held to. Past any step of the first said after the mark, a report between
    the two that says a place but no move is passed over, so taking it for the second doesn't
    hold the second move to itself: halted, the cat still sits where the first left it, and
    cut short, it walks on from there (MarginCatScreen.qml's cut()). A cat put on its seat
    between the two (arrive()) says neither a move nor a walk, since halt() drops both, so
    each report saying neither is held a step from the place said before it and the jump
    fails here. A walk's reports aren't held to a step: a cut's walk may fall, and a fall
    across one slow frame of a loaded builder passes a step's bound. Nor is the walk's own
    end, which the walker says after halt() too, at the route's end; the walk report before
    it names that end's x, so a report there saying neither is taken as the walk's. A
    seat jump at the very x a walk was going to passes that way, unseen. A report that says
    nowhere is never passed over, so a cat gone from the screen between the two is the
    second move's first place, which fails its case.
    """
    ways = [((one or {}).get("move") or {}).get("way") for one in places]
    down = [way is not None and way > 0 for way in ways]
    assert any(down), "the first move never said where the cat was"
    first = down.index(True)
    turns = (
        i
        for i, way in enumerate(ways)
        if i > first and (places[i] is None or (way is not None and way <= 0))
    )
    turned = next(turns, None)
    assert turned is not None, "the second move never said where the cat was"
    # None of these is nowhere, since a place said nowhere is the turn; this only says so.
    said = [one for one in places[first:turned] if one is not None]
    for before, one in itertools.pairwise(said):
        # A walk to the screen's left edge goes to x 0, which is an end like any other.
        to = (before.get("walk") or {}).get("to")
        ended = to is not None and abs(one["x"] - to) < 1
        if one.get("move") is None and not one.get("walk") and not ended:
            gone = math.hypot(one["x"] - before["x"], one["y"] - before["y"])
            assert gone <= STEPS_ON * one["size"], (
                f"between the two moves it was put at {one}, from {before}, saying no move"
            )
    return turned, said[-1], places[turned]


def test_the_turn_passes_over_a_place_said_with_no_move_but_never_nowhere() -> None:
    """A halt or a cut's walk between two moves is passed over, and the cat gone isn't.

    The second move is held to the place said just before it, where a cut's walk or a late
    step of the first got to; a walk that falls far in one report passes; a halt is held to
    where the walk before it got to, not to where the first move left off; a walk's end,
    said with no walk, passes where its fall ends far below, at the screen's left edge too; a
    cat put on its seat between the two fails, after a walk going elsewhere too; and a cat
    said nowhere between the two is the second move's first place, which fails its case.
    """
    down: Json = {"x": 0, "y": 10, "size": 30, "move": {"way": 1}}
    halted: Json = {"x": 0, "y": 10, "size": 30, "move": None}
    walked: Json = {"x": 30, "y": 10, "size": 30, "move": None, "walk": {"t": 8, "to": 30}}
    fell: Json = {"x": 30, "y": 100, "size": 30, "move": None, "walk": {"t": 95, "to": 30}}
    stopped: Json = {"x": 30, "y": 100, "size": 30, "move": None, "walk": None}
    dropped: Json = {"x": 30, "y": 100, "size": 30, "move": None, "walk": {"t": 95, "to": 9}}
    landed: Json = {"x": 30, "y": 300, "size": 30, "move": None, "walk": None}
    leftward: Json = {"x": 0, "y": 100, "size": 30, "move": None, "walk": {"t": 95, "to": 0}}
    edge: Json = {"x": 0, "y": 300, "size": 30, "move": None, "walk": None}
    going: Json = {"x": 30, "y": 10, "size": 30, "move": None, "walk": {"t": 8, "to": 500}}
    later: Json = {"x": 0, "y": 40, "size": 30, "move": {"way": 1}}
    seated: Json = {"x": 0, "y": 700, "size": 30, "move": None}
    up: Json = {"x": 30, "y": 890, "size": 30, "move": {"way": -1}}
    assert the_turn([halted, down, halted, walked, up]) == (4, walked, up)
    assert the_turn([down, later, up]) == (2, later, up)
    assert the_turn([down, walked, dropped, stopped, up]) == (4, stopped, up)
    assert the_turn([down, walked, fell, landed, up]) == (4, landed, up)
    assert the_turn([down, leftward, edge, up]) == (3, edge, up)
    # The caller fails on a second move whose first place is nowhere.
    assert the_turn([down, halted, None, up]) == (2, halted, None)
    with pytest.raises(AssertionError, match="between the two moves it was put at"):
        the_turn([down, seated, up])
    with pytest.raises(AssertionError, match="between the two moves it was put at"):
        the_turn([down, going, seated, up])
    with pytest.raises(AssertionError, match="the second move never said"):
        the_turn([down, halted, walked])
    with pytest.raises(AssertionError, match="the first move never said"):
        the_turn([halted, up])


def rides_back(place: Json | None) -> TypeGuard[Json]:
    """Say whether a place the cat said is on a ride back up, with nowhere yet to sit."""
    move = (place or {}).get("move") or {}
    return move.get("way") == -1 and move.get("beats") == ["rides"]


def back_from_where_it_got_to(was: Json, after: Json, apart: float) -> bool:
    """Say whether the second move's first place is where the first got to, a gap below.

    Turned back up, the workspace it was on lies a gap below the one sliding back, so where it
    got to is drawn `apart` lower, off by as far as niri's slide still has its ground
    (`carried`). That holds for the ride, with nowhere yet to sit, and for the way across to a
    seat, which sets off from that same place (MarginCatStacked.js's moves() and crosses()):
    a builder's run at 56b7a7b8 began its way across with a fall, laid 2 px off the gap. It
    reads no beats, since both ways set off alike; only the way and the place say it.
    """
    move = after.get("move") or {}
    near = STEPS_ON * was["size"]
    laid = after["y"] - move.get("carried", 0) - was["y"]
    return (
        move.get("way") == -1 and abs(after["x"] - was["x"]) <= near and abs(laid - apart) <= near
    )


def test_the_way_back_sets_off_from_where_it_got_to_a_gap_below() -> None:
    """A ride or a way across, laid a gap below where the cat got to, sets off from there."""
    was = {"x": 636, "y": -5, "size": 8}

    def back(x: float, y: float, way: int = -1, carried: float = -1.6) -> Json:
        return {"x": x, "y": y, "move": {"way": way, "carried": carried}}

    # Its ground taken off, 847.4 lies on the gap and 849.38, the builder's, 2 px off it.
    assert back_from_where_it_got_to(was, back(636, 847.4), 854), (
        "a move back up that set off where it got to was refused"
    )
    assert back_from_where_it_got_to(was, back(636, 849.38), 854), (
        "a move back up that set off a pixel or two off where it got to was refused"
    )
    # Two of its sizes is the reach: 15 px off the gap is within it, and 17 px past it.
    assert back_from_where_it_got_to(was, back(636, 862.4), 854), (
        "a move back up 15 px off where it got to, within two of its sizes, was refused"
    )
    assert not back_from_where_it_got_to(was, back(636, 864.4), 854), (
        "a move back up 17 px off where it got to, past two of its sizes, was taken"
    )
    # Said at 816 against a gap at about 849 (the net, 2026-11-22), its ground 33 px off:
    # only that ground taken off brings it within reach, so a helper that dropped `carried`,
    # or added it, would refuse it; with no ground to carry it there, the same place is refused.
    assert back_from_where_it_got_to(was, back(636, 816, carried=-33), 854), (
        "a move back up whose ground was carried 33 px off was refused"
    )
    assert not back_from_where_it_got_to(was, back(636, 816, carried=0), 854), (
        "a move said 33 px short of the gap was taken with no ground to carry it there"
    )
    assert not back_from_where_it_got_to(was, back(636, 700), 854), (
        "a move set off well short of the gap was taken"
    )
    assert not back_from_where_it_got_to(was, back(400, 849.38), 854), (
        "a move set off from elsewhere along was taken"
    )
    assert not back_from_where_it_got_to(was, back(636, 849.38, way=1), 854), (
        "a move down was taken as the way back up"
    )


def test_a_second_move_holds_on_from_where_the_first_got_to(shell: Shell) -> None:
    """A move between workspaces as the last still holds moves it on from where it got to.

    It's never put anywhere it didn't get to (WCJQSG, 2bd7c7c6): its first place said after
    the second move is made is a step from its last before, carried there by its ground sliding
    back, or both are off the screen, where neither is seen, and the second move is one of its
    own, back the other way. A step of the first move said as the second is made may come after
    the mark, and is a step on too. Under load the first may not yet have left its seat, and the
    cat says it sits there before the second's first step (2026-11-14), so the second is waited
    for by its own steps rather than by where it sits.
    """
    since = shell.mark()
    upper = shell.opened("a workspace moved back to")
    sits_over(shell, upper, since)
    shell.as_account("niri msg action focus-workspace-down")
    since = shell.mark()
    lower = shell.opened("a workspace moved back from")
    sits_over(shell, lower, since)
    wake(shell)
    since = shell.mark()
    shell.as_account("niri msg action focus-workspace-up")
    sits_over(shell, upper, since)
    wake(shell)
    first = shell.mark()
    shell.as_account("niri msg action focus-workspace-down")
    heard(shell, moving, first)
    before, since = shell.said_since(first)
    shell.as_account("niri msg action focus-workspace-up")
    heard(shell, moving_back, since)
    sits_over(shell, upper, since)
    said, _ = shell.said_since(since)
    places = [placed(report[len(SITS) :]) for report in before + said if report.startswith(SITS)]
    turned, was, after = the_turn(places)
    assert after is not None, "the cat was nowhere as the second move began"
    # A reach of 0, said as its screen goes, would count every place as off it.
    assert was["reach"] > 0, f"the cat said no screen under it before the second: {was}"
    assert after["reach"] > 0, f"the cat said no screen under it as it began: {after}"
    # Caught off the screen between workspaces, waiting to drop in, it
    # may ride back in from anywhere else off it, since neither place is
    # seen (the net, 2026-11-16: from y -849 in its unseen beat to -131).
    off = [one["y"] + one["size"] <= 0 or one["y"] >= one["reach"] for one in (was, after)]
    near = STEPS_ON * was["size"]
    gone = math.hypot(after["x"] - was["x"], after["y"] - was["y"])
    # Turned back up before it had a seat, its second move is the ride that takes its window
    # off the screen's foot (MarginCatStacked.js's moves() with nowhere to go), laid a whole
    # gap between workspaces below where it got to, a tenth of the screen past its height
    # (apart()), on the workspace sliding back down, `carried` as far off that as niri's
    # slide still has its ground. Peeking 3 of its 8 rows down from the gap at y -5, it was
    # next said at 816 and 845 a millisecond into that ride (the net, 2026-11-22). So on the
    # ride, a place a step from the gap below where it got to, off by its ground, is where it
    # got to too, and so on a way across to a seat, which sets off from there. The second move
    # is always up here, so only that way is held to it. `carried` is the cat's own word, so
    # this holds only where the move began; that the rest of a ride keeps to its way is held
    # below, and how far its ground is off over niri's slide is proven frame by frame in Qt's
    # engine (margin-cat-one-screen.qml). A way across is held only where it sets off.
    scale = json.loads(shell.as_account("niri msg --json outputs"))["winit"]["logical"]["scale"]
    apart = was["reach"] + max(1, round(was["reach"] * 0.1 * scale)) / scale
    back = back_from_where_it_got_to(was, after, apart)
    assert all(off) or gone <= near or back, f"the second move put it at {after}, from {was}"
    # The ride back, from its first place said after the turn, past any report between the
    # two moves that says no move, to its last. Each place it says lies on the way it was laid,
    # off it by its ground alone, within a pixel of where the place is drawn; and its ground
    # only ever follows niri's slide home, so none has it carried farther off than the one
    # before, which the report's rounding keeps. A ride put off its way, stepped on a clock
    # run back or laid again from the slide's start fails here. That holds for the theme's
    # spring, which settles without overshooting (damping 1); a looser one, which the theme
    # allows, would carry its ground past the way and back, and this would need to know it.
    # A second move taken as a way across to a seat says no ride, so these read nothing of it:
    # it is held where it sets off, above, and to moving on at all, below.
    begins = next((i for i in range(turned, len(places)) if rides_back(places[i])), len(places))
    ends = next((i for i in range(begins, len(places)) if not rides_back(places[i])), len(places))
    riding = [one for one in places[begins:ends] if rides_back(one)]
    laid_at = [one["y"] - one["move"].get("carried", 0) for one in riding]
    assert all(abs(y - laid_at[0]) <= 1 for y in laid_at), (
        f"the ride back left the way it was laid: {laid_at}"
    )
    ground = [abs(one["move"].get("carried", 0)) for one in riding]
    assert all(later <= earlier for earlier, later in itertools.pairwise(ground)), (
        f"the ride back carried its ground farther off as it went: {ground}"
    )
    again = [step for step in moved(shell, since) if step["move"]["way"] < 0]
    assert again, "the second move set it on its seat, moving it no more"


def test_its_window_taken_into_a_column_never_takes_it_to_the_floor(shell: Shell) -> None:
    """Its window taken into a column as a lower row, it goes to that row's top, never the floor.

    niri first tells that window's tile under the row it joins, at the screen's foot, the row
    above not resized yet, and lays the column out again once it has. The cat rode that first
    word to the floor, 856 px in three frames, walked the floor and climbed the column's side
    from its foot (a pictured run, 2026-12-17; Joel, 2026-12-16 06:19Z: "i still see the cat
    climbing up the side of the screen instead of the window often"). Held through that
    word, it then took it for where its window had been, knew no top under it and fell to
    what lay below (a real niri, 2026-12-18): it rides its window to its row, as it does
    put out of a column (the same words: "instead of staying fixed on the window it is
    perched on").
    """
    since = shell.mark()
    shell.opened("a row its window joins from beside")
    joins = shell.opened("a window taken into a column under the cat")
    sits_over(shell, joins, since)
    since = shell.mark()
    shell.as_account("niri msg action consume-or-expel-window-left")
    heard(shell, flush_on_a_lower_row(joins), since)
    said, _ = shell.said_since(since)
    places = [placed(report[len(SITS) :]) for report in said if report.startswith(SITS)]
    told = told_briefly(said)
    # Held where it sat through niri's first word, never gone and put on its seat at the next.
    assert None not in places, f"the cat went from the screen: {told}"
    seen = [at for at in places if at is not None]
    floored = [at for at in seen if at["y"] + at["size"] >= at["reach"]]
    assert not floored, f"the cat went to the screen's floor: {told}"
    assert any(at.get("walk") for at in seen), f"the cat was put there, never walking: {told}"
    beats = [at["walk"]["beat"] for at in seen if at.get("walk")]
    assert beats[0] == "rides", f"the cat set off after its window, never riding it: {told}"
    assert "falls" not in beats, f"the cat fell on its way to its window's row: {told}"


def test_a_row_closed_under_it_has_it_fall_at_once(shell: Shell) -> None:
    """A row of its column closed under it, it falls at once, never waiting for the keys to rest.

    Its fall in front of the window grown down over it, and its climb from there, are
    MarginCatFalls.js's, frame by frame in Qt's engine; here, only that niri's own close reaches
    it: it sets off in the turn niri says the close, falling first, never shoved, and sits on the
    window left (Joel, 2026-11-14 17:24: "it seems to hang out in the middle then walk across,
    that is not believable").
    """
    since = shell.mark()
    left = shell.opened("a row left in its column")
    closed = shell.opened("a row closed under the cat")
    sits_over(shell, closed, since)
    since = shell.mark()
    shell.as_account("niri msg action consume-or-expel-window-left")

    # Sat flush on the lower row's top, so the move into the column has settled before the
    # close is asked for (a loaded builder, 2026-11-14: a ride of the move's last pixel came
    # first). A walk may be said before the close's all the same: from_the_close says which.
    heard(shell, flush_on_a_lower_row(closed), since)
    since = shell.mark()
    shell.close(closed)
    heard(shell, walking, since)
    sits_over(shell, left, since)
    said, _ = shell.said_since(since)
    told = told_briefly(said)
    # Set off by the close in the turn niri said it, as the shell says, not by the keys resting
    # after it nor by a later change of its column.
    walk = from_the_close(steps(shell, since), told)[0]["walk"]
    way = walk["beats"]
    assert not walk["rested"], f"the cat waited for the keys to rest, then went: {way}: {told}"
    assert way[:3] == ["falls", "lands", "shakes"], f"the cat's way off was {way}: {told}"
    assert "shoved" not in way, f"the cat was shoved across a window: {way}: {told}"


def test_a_middle_row_closed_under_it_has_it_fall_onto_the_row_below(shell: Shell) -> None:
    """The middle of three rows closed under it, it falls onto the row below, never riding it.

    niri first puts the row below in the closed row's place, its windows not resized yet, and
    lays the column out again only once they have: the cat waits for that, then falls in the
    falling drawing, lands and shakes it off, rather than riding the row below down sitting (the
    GPU rig, 2026-11-15: a jump of 105 px).
    """
    since = shell.mark()
    shell.opened("a row left over the middle")
    closed = shell.opened("a middle row closed under the cat")
    shell.as_account("niri msg action consume-or-expel-window-left")
    below = shell.opened("a row left under the middle")
    shell.as_account("niri msg action consume-or-expel-window-left")
    # Sat flush on the middle row once the keys come back to it, so the first walk after the
    # close is taken for the close's. Still open here: a walk said before the close's, as
    # from_the_close reads for the lower row, would fail this case by its place alone. The
    # shell doesn't call this fall the close's, since the column laid out again sets it going,
    # so nothing it says yet tells the two apart.
    since = shell.mark()
    shell.as_account(f"niri msg action focus-window --id {closed['id']}")
    heard(shell, flush_on_a_lower_row(closed), since)
    since = shell.mark()
    shell.close(closed)
    heard(shell, walking, since)
    sits_over(shell, below, since)
    walked = steps(shell, since)
    way = walked[0]["walk"]["beats"]
    said, _ = shell.said_since(since)
    told = told_briefly(said)
    assert way[:3] == ["falls", "lands", "shakes"], f"the cat's way off was {way}: {told}"
    # Onto the row below, never through its face to the floor and back up (the GPU rig,
    # 2026-11-15).
    assert "climbs" not in way, f"the cat fell past the row below, its way {way}: {told}"
    # And so every walk set again as niri lays the column out, which the shell plans whether or
    # not a frame of it is drawn: never riding the row below down and walking on (a builder,
    # 2026-11-17: rides, turns, lands), nor climbing back from the floor.
    ways = {tuple(step["walk"]["beats"]) for step in walked}
    rode = [one for one in ways if "climbs" in one or ("rides", "turns") in itertools.pairwise(one)]
    assert not rode, f"a walk after the close rode or climbed, its ways {rode}: {told}"
    # Falling wherever a frame of its fall is drawn. The slow software niri may draw none (a
    # builder, 2026-11-17: from y 258 straight to its landing), so the drawing every frame of
    # it shows is margin-cat-rides.qml's to prove, at 120 Hz.
    falling = {step["walk"]["pose"] for step in walked if step["walk"]["beat"] == "falls"}
    assert falling <= {"falling"}, f"the cat fell as {falling}: {told}"


def from_the_close(walked: list[Json], told: list[str]) -> list[Json]:
    """Give a walk's steps from the first one the shell says the close set going.

    A walk can be said before the close's. The net's round of 2026-12-13, its load 43, said
    one first: a step of a walk the shell didn't call the close's, its beats a ride, a turn
    and a landing, and the close's own fall after it. What set that walk going its log didn't
    keep: niri moving the closing window's tile before it says the window gone, as
    MarginCatScreen.qml says where it hears a close, or the last of the move into the column.
    Either is the machine's timing, so the close's walk is known by what the shell says of
    it, never by its place among the steps. A step before it is held to be such a ride: begun
    riding, never shoved, and never set off by the keys' rest. Not held any more: how many
    such steps come first, so a shell that took the close only once the walk before it had
    ended would pass here.
    """
    ways = list(dict.fromkeys(tuple(step["walk"]["beats"]) for step in walked))
    first = next((at for at, step in enumerate(walked) if step["walk"]["closed"]), None)
    assert first is not None, f"the cat hung where its row was, then went: {ways}: {told}"
    for step in walked[:first]:
        walk = step["walk"]
        went = f"before the close reached it the cat went {walk['beats']}: {told}"
        assert walk["beats"][:1] == ["rides"], went
        assert "shoved" not in walk["beats"], f"the cat was shoved across a window: {went}"
        assert not walk["rested"], f"the keys' rest set it off: {went}"
    return walked[first:]


def stepped(beats: list[str], *said: str) -> Json:
    """Give a step as the shell reports one, its walk saying each of the words named."""
    return {"walk": {"beats": beats, "closed": "closed" in said, "rested": "rested" in said}}


def test_the_closes_walk_is_known_by_the_shells_word_wherever_it_falls() -> None:
    """The close's walk is the steps from the first the shell calls the close's, or none is.

    The net's round of 2026-12-13 as it was said: a step of a ride, turn and landing the shell
    didn't call the close's, then the close's fall, gives the fall's steps, after two such
    steps too; the close's step said first gives them all, a later step that says nothing of
    the close among them; and no step called the close's, no step at all, and a step before
    the close's that began another way, was shoved or was set off by the keys' rest each fail.
    """
    rode = stepped(["rides", "turns", "lands"])
    fell = stepped(["falls", "lands", "shakes"], "closed")
    climbed = stepped(["falls", "lands", "shakes", "turns", "goes"], "closed")
    assert from_the_close([rode, fell, climbed], []) == [fell, climbed]
    assert from_the_close([rode, rode, fell], []) == [fell]
    assert from_the_close([fell, climbed], []) == [fell, climbed]
    assert from_the_close([fell, rode], []) == [fell, rode]
    with pytest.raises(AssertionError, match=r"^the cat hung where its row was"):
        from_the_close([rode, rode], [])
    with pytest.raises(AssertionError, match=r"^the cat hung where its row was"):
        from_the_close([], [])
    with pytest.raises(AssertionError, match=r"^before the close reached it the cat went"):
        from_the_close([stepped(["turns", "walks"]), fell], [])
    with pytest.raises(AssertionError, match=r"^the cat was shoved across a window"):
        from_the_close([stepped(["rides", "shoved", "lands"]), fell], [])
    with pytest.raises(AssertionError, match=r"^the keys' rest set it off"):
        from_the_close([stepped(["rides", "turns", "lands"], "rested"), fell], [])


def told_briefly(said: list[str]) -> list[str]:
    """Give each report briefly: where it sat, on what, over what, and its walk's beat and pose.

    So a failure shows the order the shell heard niri's changes in, the windows' tops and the
    walk each set going, rather than the first few reports cut short. A walk the shell says a
    close or the keys' rest set going says so after its beats.
    """
    told: list[str] = []
    for report in said:
        at = placed(report[len(SITS) :]) if report.startswith(SITS) else None
        if at is None:
            continue
        over = report[report.rindex(" over ") + len(" over ") :]
        top = (json.loads(over) or {}).get("top")
        walk = at.get("walk") or {}
        line = (
            f"y {at['y']:.0f} on {at.get('window')} seat {(at.get('seat') or {}).get('top')}"
            f" over {top}: {walk.get('beat')} {walk.get('pose')} {walk.get('beats', [])[:4]}"
        ) + "".join(f" {word}" for word in ("closed", "rested") if walk.get(word))
        if not told or told[-1] != line:
            told.append(line)
    return told[:40]


def point(shell: Shell, x: float, y: float) -> None:
    """Put the pointer at a point on the screen, through a virtual pointer from its corner."""
    wlrctl = os.environ["WLRCTL"]
    shell.as_account(f"{wlrctl} pointer move {TO_THE_CORNER} {TO_THE_CORNER}")
    shell.as_account(f"{wlrctl} pointer move {round(x)} {round(y)}")


def leaning(said: str) -> int:
    """Give the way a report has the cat leaning into the pointer, 0 for none."""
    at = placed(said)
    return 0 if at is None else int(at.get("leaning") or 0)


def leaning_to(way: int) -> Callable[[str], bool]:
    """Give a test of a report having the cat lean this way."""
    return lambda said: leaning(said) == way


def seat(shell: Shell, window: Json, since: int) -> Json:
    """Wait until the cat sits still on this window's column, and give where it sits.

    Still, its walk done, since it says it's over the middle from its walk's last beats on,
    and a pointer it comes to under as it walks never pets it (a builder, 2026-11-15). Its
    way there may climb from the floor to a top, which a builder drawing slowly took past
    the shell's usual wait to finish (2026-11-16: it sat a moment after the wait gave up), so
    its two waits share as long as a cat is given to settle. Rested, too, since its rest begins
    only once niri answers for its sitting frame, which a loaded builder holds up (#6382).
    """

    def still_on(said: str) -> bool:
        at = placed(said)
        return bool(
            at is not None
            and at.get("window") == window["id"]
            and at.get("walk") is None
            and at.get("move") is None
            and at.get("restBegun")
        )

    deadline = time.monotonic() + SETTLES_BY
    sits_over(shell, window, since, timedelta(seconds=SETTLES_BY))
    heard(shell, still_on, since, timedelta(seconds=max(deadline - time.monotonic(), 1)))
    said, _ = shell.said_since(since)
    sat = next(report[len(SITS) :] for report in reversed(said) if report.startswith(SITS))
    assert still_on(sat), f"the cat sat still over its window and went on: {sat}"
    at = placed(sat)
    assert at is not None
    return at


def settled(shell: Shell, window: Json, away_from: float, since: int) -> Json:
    """Wait until the cat rests on this window but not at `away_from` across; give where."""

    def still_elsewhere(said: str) -> bool:
        at = placed(said)
        return bool(
            at is not None
            and at.get("window") == window["id"]
            and at["x"] != away_from
            and at.get("walk") is None
            and at.get("move") is None
            and at.get("restBegun")
        )

    heard(shell, still_elsewhere, since)
    said, _ = shell.said_since(since)
    sat = next(report for report in reversed(said) if report.startswith(SITS))[len(SITS) :]
    assert still_elsewhere(sat), f"the cat sat still and went on: {sat}"
    at = placed(sat)
    assert at is not None
    return at


def test_a_pointer_resting_on_the_cat_leans_it_in(shell: Shell) -> None:
    """A pointer moved onto the cat leans it in toward its side, and the lean ends as it goes.

    Joel, 2026-11-12: "i want to be able to also use my mouse to engage with my animals". The
    times and the drawing are held in Qt's engine (margin-cat.qml); here, that niri's pointer
    reaches its cells on its layer, on either side. A pet takes the cat at rest a moment
    (MarginCat.strokes), and a pointer that comes sooner never pets it, as one it came to
    under, so the pointer comes once it has rested that long. Coming sooner is the likeliest
    reason it missed its lean in 29 of 100 gate runs (2026-11-16).
    """
    since = shell.mark()
    petted = shell.opened("a column the cat is petted on")
    at = seat(shell, petted, since)
    time.sleep(PETTED_FROM)
    middle = at["y"] + at["size"] / 2
    for across, way in ((1, -1), (at["size"] - 2, 1)):
        shell.press_as_him("F24")
        since = shell.mark()
        point(shell, at["x"] + across, middle)
        heard(shell, leaning_to(way), since)
        since = shell.mark()
        point(shell, TO_THE_CORNER, TO_THE_CORNER)
        heard(shell, lambda said: leaning(said) == 0, since)


def test_a_click_beside_the_cat_reaches_the_window(shell: Shell) -> None:
    """The cat's layer spans the screen, yet only its cells take the pointer.

    So a click on the window beside it focuses that window: the cat never takes a click Joel
    meant for his work. It sits on a floating window, where its layer is over the windows: on
    a tiled one it's under them, where the window would take the pointer with no mask at all.
    With the mask, niri's focus following the pointer focuses the window on the pointer's move,
    before the click; with none, the layer takes the move and the click alike, and focus stays.
    """
    beside = shell.opened("a column clicked into past the cat")
    since = shell.mark()
    floated = shell.opened("a floating window the cat sits on as the pointer passes")
    try:
        shell.as_account(f"niri msg action toggle-window-floating --id {floated['id']}")
        # The column left alone is centred again, so its corner is read once it's still.
        place = laid_out(shell, beside)["tile_pos_in_workspace_view"]
        corner = (place[0] + INSIDE, place[1] + INSIDE)
        shell.as_account(
            f"niri msg action move-floating-window --id {floated['id']}"
            f" -x {round(corner[0] + CLEAR)} -y {round(corner[1] + CLEAR)}"
        )
        layout = laid_out(shell, floated)
        left, top = layout["tile_pos_in_workspace_view"]
        assert corner[0] < left or corner[1] < top, f"the float covers the click: {layout}"
        # A report on the window while it was still tiled passes this, so the Top layer,
        # which only a floating seat gives, is what says it sits over the windows.
        sits_over(shell, floated, since, timedelta(seconds=SETTLES_BY))
        on_layer(shell, "Top")
        focused = json.loads(shell.as_account("niri msg --json focused-window"))
        assert focused["id"] == floated["id"], f"the column had the keys first: {focused}"
        click(shell, *corner)
        deadline = time.monotonic() + FOCUSES_BY
        while focused["id"] != beside["id"]:
            if time.monotonic() >= deadline:
                said, _ = shell.said_since(since)
                last = next((one for one in reversed(said) if one.startswith(SITS)), "")
                layers = [layer["layer"] for layer in cat_layers(shell)]
                stayed = f"focus stayed on {focused['title']!r}, the cat on {layers}: {last}"
                failed = f"a click beside the cat never reached the window; {stayed}"
                raise AssertionError(failed)
            time.sleep(POLL)
            focused = json.loads(shell.as_account("niri msg --json focused-window"))
    finally:
        # Closed even on a failure, so the cases after start with no float over the columns.
        for window in (floated, beside):
            shell.close(window)


def laid_out(shell: Shell, window: Json) -> Json:
    """Give where niri lays this window out, once it has stopped moving there.

    niri slides a window to its place, so its layout is read until it holds still.
    """
    deadline = time.monotonic() + LAYERED
    held = 0.0
    last: Json = {}
    while held < STILL_FOR:
        assert time.monotonic() < deadline, f"the window never held still: {last}"
        time.sleep(POLL)
        now = next(one for one in shell.windows() if one["id"] == window["id"])["layout"]
        held = held + POLL if now == last else 0.0
        last = dict(now)
    return last


def lying(said: str) -> Json | None:
    """Give where a report has the cat's yarn lying after a click, or None."""
    at = placed(said)
    return None if at is None else at.get("yarn")


def click(shell: Shell, x: float, y: float) -> None:
    """Click the pointer's left button at a point on the screen."""
    point(shell, x, y)
    shell.as_account(f"{os.environ['WLRCTL']} pointer click left")


def test_a_click_on_the_cat_drops_its_yarn_in_and_one_on_the_yarn_sends_it_on(
    shell: Shell,
) -> None:
    """A click on the cat drops its yarn in to lie by it, and a click on the yarn rolls it on.

    Joel, 2026-11-12: "i want to be able to also use my mouse to engage with my animals". The
    plays are held in Qt's engine (margin-cat-games.qml); here, that niri's clicks reach the
    cat's cells and the yarn's, whose cells take the pointer while it lies there. A click on
    its left rolls it away to the right.
    """
    since = shell.mark()
    played = shell.opened("a column the cat plays with its yarn on")
    at = seat(shell, played, since)
    shell.press_as_him("F24")
    since = shell.mark()
    click(shell, at["x"] + at["size"] / 2, at["y"] + at["size"] / 2)
    heard(shell, lambda said: lying(said) is not None, since)
    said, _ = shell.said_since(since)
    yarn = next(lying(report[len(SITS) :]) for report in reversed(said) if report.startswith(SITS))
    assert yarn is not None, "the cat's yarn came to lie by it and then went"
    since = shell.mark()
    click(shell, yarn["x"] + 1, yarn["y"] + at["size"] / 2)
    heard(shell, lambda said: (now := lying(said)) is not None and now["x"] > yarn["x"], since)
    point(shell, TO_THE_CORNER, TO_THE_CORNER)


def test_the_cat_never_leans_on_a_pointer_it_came_to_under(shell: Shell) -> None:
    """A pointer at rest where the cat sits down leaves it sitting, until the pointer moves.

    Only a pointer that moved onto it pets it (VKCF3Z, b8fc852e). Its column narrows, so it
    sits over its new middle, and widens again; the pointer waits at that middle, and the
    column narrows once more. Never a focus change, which would warp the pointer to the
    window's middle (warp-mouse-to-focus). Under it, the cat sits a pet's time and its hold's,
    unleaning, and a step of the pointer then leans it, so the pointer was over it all along.
    """
    since = shell.mark()
    under = shell.opened("a column the cat comes to sit under the pointer on")
    wide = seat(shell, under, since)
    since = shell.mark()
    shell.as_account("niri msg action set-column-width -10%")
    there = settled(shell, under, wide["x"], since)
    since = shell.mark()
    shell.as_account("niri msg action set-column-width +10%")
    settled(shell, under, there["x"], since)
    point(shell, there["x"] + there["size"] / 2, there["y"] + there["size"] / 2)
    since = shell.mark()
    shell.as_account("niri msg action set-column-width -10%")
    back = settled(shell, under, wide["x"], since)
    assert (back["x"], back["y"]) == (there["x"], there["y"]), (
        f"the cat came back to sit at {back}, not under the pointer at {there}"
    )
    # A pet would have leaned it by now, and a lean begun as it sat would still hold.
    time.sleep(PETS + PETTED)
    said, _ = shell.said_since(since)
    leant = [report for report in said if report.startswith(SITS) and leaning(report[len(SITS) :])]
    felt = [report for report in said if report.startswith("feels cat ")]
    assert not leant, f"the cat leaned on a pointer it came to under: {leant[:2]}, felt: {felt}"
    shell.press_as_him("F24")
    since = shell.mark()
    shell.as_account(f"{os.environ['WLRCTL']} pointer move 1 0")
    heard(shell, lambda said: leaning(said) != 0, since)
    point(shell, TO_THE_CORNER, TO_THE_CORNER)


def out_from_her(at: Json, x: float) -> float:
    """Give how far out from her middle, in her drawing's pixels, a drawing put at x begins.

    As the ledge puts it (MarginCatLetters.js's put): on her right from her middle on, and on
    her left mirrored, so its far edge is a drawing's width further.
    """
    pixel = at["size"] / SQUARE
    middle = at["x"] + at["size"] / 2
    if at["ledge"]["side"] > 0:
        return float((x - middle) / pixel)
    return float((middle - x) / pixel - SQUARE)


def laid_beside(shell: Shell, window: Json, since: int, letters: int = 1) -> None:
    """Wait until she sits on this window, the pile laid beside her and the puppy at rest by it.

    Read from her own report (MarginCatLetters.js's said): the margin asks for this many
    letters and as many lie, no gesture of the puppy's is under way, and it's there. The
    letters then begin where the pile does, each a sliver further out than the one over it,
    and the puppy where it sits or lies, each within half of one of her drawing's pixels.
    """

    def rests(said: str) -> bool:
        at = placed(said)
        if at is None or at.get("window") != window["id"] or at.get("walk") or at.get("move"):
            return False
        ledge = at["ledge"]
        return bool(
            ledge["asked"] == ledge["letters"] == len(ledge["at"]) == letters
            and not ledge["beat"]
            and ledge["puppy"] is not None
        )

    heard(shell, rests, since, LAYS)
    said, _ = shell.said_since(since)
    sat = [report[len(SITS) :] for report in said if report.startswith(SITS)]
    at = placed(next(report for report in reversed(sat) if rests(report)))
    assert at is not None
    lie = [out_from_her(at, x) for x in at["ledge"]["at"]]
    pile = [FIRST + FAN * under for under in range(letters)]
    sits = out_from_her(at, at["ledge"]["puppy"]["x"])
    assert all(abs(lies - place) <= FLUSH for lies, place in zip(lie, pile, strict=True)), (
        f"the letters lie {lie} out from her, not {pile}: {at}"
    )
    assert SEAT - FLUSH <= sits <= LAIN + FLUSH, (
        f"the puppy rests {sits} out from her, not {SEAT} to {LAIN}: {at}"
    )


def asked_as_she_walks(letters: int) -> Callable[[str], bool]:
    """Say whether a report is a step of a walk with the margin asking for this many letters."""

    def asked(said: str) -> bool:
        at = placed(said)
        return at is not None and bool(at.get("walk")) and at["ledge"]["asked"] == letters

    return asked


def gone_with_no_going(shell: Shell, since: int) -> list[str]:
    """Give each report since then where the puppy was gone from the glass with no going drawn.

    The margin asks for letters yet and the report before had the puppy there: it may be gone
    only by a way it's drawn leaving by, its spring off her top into the air (the ledge's
    `goes`), with the workspace she moves from, which takes the whole row, or wholly off the
    glass already, where her window took the row with her sat by it, a scroll's doing or a
    column's opened beside hers, and nobody saw it go. Anything else is
    the pile and the puppy vanishing, to be brought again from the screen's top: her screen
    says no seat for her for a report as the keys go to another window, and the ledge took
    the ground for gone (Joel, 2026-12-16 19:24Z: "the puppy is not racing across the screen,
    he jumps up and down from the top"; nine of eleven window changes on a real niri,
    2026-12-17).
    """
    said, _ = shell.said_since(since)
    sat = [placed(report[len(SITS) :]) for report in said if report.startswith(SITS)]
    seen = [at for at in sat if at is not None]
    across = json.loads(shell.as_account("niri msg --json focused-output"))["logical"]["width"]

    def in_sight(at: Json) -> bool:
        """Say whether any of the puppy's drawing in this report is on the glass."""
        left = at["ledge"]["puppy"]["x"]
        return bool(left < across and left + at["size"] > 0)

    return [
        f"after {before['ledge']}: {after}"
        for before, after in itertools.pairwise(seen)
        if before["ledge"]["puppy"] is not None
        and after["ledge"]["puppy"] is None
        and after["ledge"]["asked"] > 0
        and before["ledge"]["beat"] != "goes"
        and not (before.get("move") or after.get("move"))
        and in_sight(before)
    ]


def at_her_heel(shell: Shell, since: int) -> list[str]:
    """Give each report since then where the puppy, following her walk, was too near her.

    It runs after her along the tops and never catches her up: while her report tells a walk
    and its own gesture is the following, its drawing begins no nearer her middle than HEEL,
    on either side of her. Nearer is the puppy at her side or under her before she has sat
    (Joel, 2026-12-16 19:24Z: "the puppy is not racing across the screen"; brought to her
    heel on 2026-12-18, it follows 125 to 138 behind her on a real niri). For a walk both
    make along tops at one level: on a way round by the floor it runs under her.
    """
    said, _ = shell.said_since(since)
    near = []
    for report in said:
        at = placed(report[len(SITS) :]) if report.startswith(SITS) else None
        if at is None or not at.get("walk") or at["ledge"]["beat"] != "follows":
            continue
        puppy = at["ledge"]["puppy"]
        if puppy is None:
            continue
        out = abs(puppy["x"] - at["x"]) * SQUARE / at["size"] - SQUARE / 2
        if out < HEEL:
            near.append(f"{out:.0f} out from her: {report}")
    return near


def scrolled_with_her_sat_on_it(shell: Shell, hers: Json, other: Json, since: int) -> None:
    """Send the keys to the other window so niri scrolls hers along with her sat on it.

    A change of window that scrolls the strip, as most are on a screen two columns wide with
    a third open: her column is made too wide for the other to show beside it, the keys go to
    that one, and niri scrolls her window along under her. The pile and the puppy ride it
    with her, a piece with her window (Joel, 2026-12-16 06:19Z: "staying fixed on the window
    it is perched on, same with the dog & mail &etc"), and are laid beside her again once she
    has walked over.
    """
    sat = seat(shell, hers, since)
    wake(shell)
    since = shell.mark()
    shell.as_account("niri msg action set-column-width 80%")
    settled(shell, hers, sat["x"], since)
    since = shell.mark()
    laid_beside(shell, hers, since, letters=2)
    wake(shell)
    was_at = layout_now(shell, hers)["tile_pos_in_workspace_view"][0]
    since = shell.mark()
    shell.as_account(f"niri msg action focus-window --id {other['id']}")
    now_at = layout_now(shell, hers)["tile_pos_in_workspace_view"][0]
    assert now_at != was_at, f"niri left her window at {was_at}, no scroll: the case's own"
    laid_beside(shell, other, since, letters=2)


def gone_with_none_asked(said: str) -> bool:
    """Say whether a report has the margin asking for no letter and the puppy gone."""
    at = placed(said)
    return at is not None and at["ledge"]["asked"] == 0 and at["ledge"]["puppy"] is None


def comes_and_goes_by_an_edge(shell: Shell, window: Json, since: int) -> list[str]:
    """Have the puppy come with a letter, go with none left and come again; say each drop or spring.

    She sits on the last window opened, its column made a third wide, so both ends of her
    top are out in the screen and the only way to the screen's edge is over the top of the
    window beside it: the puppy comes in over that edge and along that top and, every missed
    notice counted as seen, goes out the same way, never down from over the screen's top or
    up to it (Joel, 2026-12-16 19:24Z: "the puppy is not racing across the screen, he jumps
    up and down from the top"). Her screen has to say that window's tile for it, which at
    rest it doesn't hear, the keys being in her own: the ledge asks for every tile as the
    puppy means to come or go (its `scouts`). It said the tiles of the moment she came to
    her workspace, this window opened since, and the first real pictures had a drop and a
    spring beside such a top (2026-12-17). It gives each report
    that has the puppy drawn dropping or springing; and, the column a half again, where her
    own top ends beside the screen's edge, leaves one letter lying, brought in over that.
    """
    wide = seat(shell, window, since)
    narrowed = shell.mark()
    shell.as_account("niri msg action set-column-width 33%")
    narrow = settled(shell, window, wide["x"], narrowed)
    # A notice unread is one thing for Joel, so one letter beside her: held from the screen
    # as it comes, as his machine holds every one (the check's `notices.reach`).
    for words in ("call me", "call me again"):
        came = shell.mark()
        with shell.told("held Pat"):
            shell.as_account(f"notify-send --expire-time=1000 'Pat' '{words}'")
        laid_beside(shell, window, came)
        went = shell.mark()
        shell.as_account(f"qs -p {shell.folder} ipc call notices seen")
        heard(shell, gone_with_none_asked, went)
    said, _ = shell.said_since(narrowed)
    seen = [placed(report[len(SITS) :]) for report in said if report.startswith(SITS)]
    wake(shell)
    widened = shell.mark()
    shell.as_account("niri msg action set-column-width 50%")
    settled(shell, window, narrow["x"], widened)
    with shell.told("held Pat"):
        shell.as_account("notify-send --expire-time=1000 'Pat' 'call me yet'")
    laid_beside(shell, window, widened)
    return by_the_top(seen)


def bounds_to_a_lone_window(shell: Shell, window: Json, since: int) -> list[str]:
    """Have the puppy come to a window alone mid-glass and go; say each drop or spring.

    Joel's niri sets a window alone on its workspace mid-glass (`always-center-single-column`),
    so no top reaches either edge of the screen, and there the puppy dropped in and sprang
    out every time (2026-12-17, the first real pictures). This niri sets it so too: the
    puppy comes in one bound from past the screen's edge onto her top's end and, its notice
    counted as seen, goes out by one, never by the screen's top. It gives each report that
    has the puppy drawn dropping or springing.
    """
    lone = seat(shell, window, since)["seat"]
    assert lone["left"] > BOUNDS_FROM, f"a window alone on its workspace isn't mid-glass: {lone}"
    came = shell.mark()
    with shell.told("held Pat"):
        shell.as_account("notify-send --expire-time=1000 'Pat' 'are you in?'")
    laid_beside(shell, window, came)
    went = shell.mark()
    shell.as_account(f"qs -p {shell.folder} ipc call notices seen")
    heard(shell, gone_with_none_asked, went)
    said, _ = shell.said_since(came)
    return by_the_top([placed(report[len(SITS) :]) for report in said if report.startswith(SITS)])


def rounds_a_stack(shell: Shell, upper: Json, lower: Json) -> list[str]:
    """Have her climb the stack by the screen's edge and come down; say each hop of the puppy's.

    Up a stack the puppy sprang a window's height straight up beside its side, one drawing
    all the way, a thing hoisted on a wire, and fell as far the same (2026-12-17, real
    pictures; Joel, 2026-12-16 19:24Z: "the puppy is not racing across the screen"). This
    stack's column is by the screen's edge, so its own top and hers both reach that edge: it
    goes round by it, out at its level and in at hers, the pile laid beside her on each row.
    It gives each report that has the puppy drawn dropping or springing.
    """
    wake(shell)
    since = shell.mark()
    shell.as_account(f"niri msg action focus-window --id {upper['id']}")
    laid_beside(shell, upper, since, letters=2)
    wake(shell)
    down = shell.mark()
    shell.as_account(f"niri msg action focus-window --id {lower['id']}")
    heard(shell, flush_on_a_lower_row(lower), down)
    laid_beside(shell, lower, down, letters=2)
    said, _ = shell.said_since(since)
    return by_the_top([placed(report[len(SITS) :]) for report in said if report.startswith(SITS)])


def lands_on_her_row(across: float) -> Callable[[str], bool]:
    """Give a test for the puppy whole on the glass again, in over the screen's edge on her top.

    It runs in over the edge in its stride, no landing drawn to know it by (2026-12-18: a
    gap at its way's start is taken as any gap is), so it's known by having been wholly off
    a glass so far `across` on its way after her, and whole on it in a report since. She
    has sat by then: her window moved in the last of her walk along its top is no ride, she
    falls to the floor and the row with her (a real niri, 2026-12-18: the puppy in a quarter
    of a second sooner, she was a pixel short of her seat as her window was put out).
    """
    gone = False

    def landed(said: str) -> bool:
        nonlocal gone
        at = placed(said)
        if at is None or at["ledge"]["puppy"] is None or at["ledge"]["beat"] != "follows":
            return False
        left = at["ledge"]["puppy"]["x"]
        gone = gone or left + at["size"] <= 0 or left >= across
        sat = not (at["departing"] or at.get("walk") or at.get("move"))
        return bool(gone and sat and 0 <= left <= across - at["size"])

    return landed


def takes_her_window_back(shell: Shell, lower: Json, letters: int) -> None:
    """Take her window back into the column on its left, and wait for the pile laid by her.

    The pile is waited for from her sitting there on, since it lay at rest before the move too.
    """
    back = shell.mark()
    shell.as_account("niri msg action consume-or-expel-window-left")
    heard(shell, flush_on_a_lower_row(lower), back)
    laid_beside(shell, lower, shell.mark(), letters=letters)


def rides_her_window(shell: Shell, upper: Json, lower: Json, letters: int = 2) -> list[str]:
    """Move her own window with her on it; say each report with the row fallen, packed or gone.

    She climbs to the upper row and comes down again, and the puppy goes round by the screen's
    edge after her. As it lands on the lower row's top, in over the edge on the last of its
    way to her, that window is put out of the column, and she rides it up and across to its
    place: a real niri showed pile, bag and puppy fall to the floor there, and the puppy
    afoot moved across the screen in its fall (2026-12-18). The row is on her window and goes
    where it goes. Taken back into the column she isn't borne: niri parks her tile as it lays
    the column out, she drops to the floor and walks to her seat, and the puppy packs and
    goes after her by the ways there are. Then, the pile laid and all at rest, the window is
    put out once more, which is the fault that was on Joel's own screen: nothing is taken up
    for it. It gives each report with the row falling, and each of that last move with the
    puppy gone, dropping in or springing out, or a letter taken up; the window is in its
    column at the end. Afoot and set down on her top before she has sat, the puppy goes to
    its place by the air yet, which is known wrong and not held here.
    """
    wake(shell)
    since = shell.mark()
    shell.as_account(f"niri msg action focus-window --id {upper['id']}")
    laid_beside(shell, upper, since, letters=letters)
    wake(shell)
    since = shell.mark()
    shell.as_account(f"niri msg action focus-window --id {lower['id']}")
    across = json.loads(shell.as_account("niri msg --json focused-output"))["logical"]["width"]
    heard(shell, lands_on_her_row(across), since)
    out = shell.mark()
    shell.as_account("niri msg action consume-or-expel-window-right")
    laid_beside(shell, lower, out, letters=letters)
    takes_her_window_back(shell, lower, letters)
    again = shell.mark()
    shell.as_account("niri msg action consume-or-expel-window-right")
    # Off the lower row first, so the pile at rest before the move isn't taken for the end.
    heard(shell, lambda said: not flush_on_a_lower_row(lower)(said), again)
    laid_beside(shell, lower, shell.mark(), letters=letters)
    laid, _ = shell.said_since(again)
    takes_her_window_back(shell, lower, letters)
    said, _ = shell.said_since(out)
    fell = [
        f"{at['ledge']}"
        for at in (placed(report[len(SITS) :]) for report in said if report.startswith(SITS))
        if at is not None and at["ledge"]["beat"] == "falls"
    ]
    seen = [placed(report[len(SITS) :]) for report in laid if report.startswith(SITS)]
    packed = [
        f"{at['ledge']}"
        for at in seen
        if at is not None and (at["ledge"]["puppy"] is None or len(at["ledge"]["at"]) < letters)
    ]
    return fell + by_the_top(seen) + packed


def laid_on_the_floor(letters: int) -> Callable[[str], bool]:
    """Say whether a report has her sat on the floor, this many letters laid, the puppy by."""

    def rests(said: str) -> bool:
        at = placed(said)
        if at is None or not on_the_floor(said) or at.get("move"):
            return False
        ledge = at["ledge"]
        return bool(
            ledge["asked"] == ledge["letters"] == len(ledge["at"]) == letters
            and not ledge["beat"]
            and ledge["puppy"] is not None
        )

    return rests


def keeps_its_ground(shell: Shell, upper: Json, lower: Json, alone: Json) -> list[str]:
    """Close the windows under her and say each report with the row gone or by the screen's top.

    A window closed under a laid pile left pile and puppy hanging in the air where it was, or
    behind the window niri grew into the place; the puppy packed there and sprang off the
    screen's top (2026-12-17, real pictures; Joel, 2026-12-14: "I want to make sure that things
    don't ever just pop into view"). The row goes down with her as one piece. First the lower
    row of a stack, the upper left: she rides to the floor and climbs to the upper's top, and
    the puppy goes round by the screen's edge from the floor. Then a window alone on its
    workspace: she sits on the floor, and the pile lies there beside her as it lay. It gives
    each report that has the puppy gone, or dropping or springing but in the row's own fall,
    and says so where the row never fell.
    """
    wake(shell)
    since = shell.mark()
    shell.as_account(f"niri msg action focus-window --id {lower['id']}")
    laid_beside(shell, lower, since, letters=2)
    since = shell.mark()
    shell.as_account(f"niri msg action close-window --id {lower['id']}")
    laid_beside(shell, upper, since, letters=2)
    said, _ = shell.said_since(since)
    wake(shell)
    since = shell.mark()
    shell.as_account(f"niri msg action focus-window --id {alone['id']}")
    laid_beside(shell, alone, since, letters=2)
    since = shell.mark()
    shell.as_account(f"niri msg action close-window --id {alone['id']}")
    heard(shell, laid_on_the_floor(2), since, LAYS)
    said += shell.said_since(since)[0]
    seen = [placed(report[len(SITS) :]) for report in said if report.startswith(SITS)]
    fell = [at for at in seen if at is not None and at["ledge"]["beat"] == "falls"]
    gone = [f"{at['ledge']}" for at in seen if at is not None and at["ledge"]["puppy"] is None]
    flown = by_the_top([at for at in seen if at is None or at["ledge"]["beat"] != "falls"])
    return gone + flown + ([] if fell else ["the row never fell with her"])


def by_the_top(seen: list[Json | None]) -> list[str]:
    """Give each of these reports that has the puppy drawn dropping in or springing out."""
    return [
        f"{at['ledge']}"
        for at in seen
        if at is not None
        and at["ledge"]["puppy"] is not None
        and any(part in at["ledge"]["puppy"]["pose"] for part in ("Dropping", "Springing"))
    ]


def running_after_her(said: str) -> bool:
    """Say whether a report has the puppy packed and running after her along the tops."""
    at = placed(said)
    return at is not None and at["ledge"]["puppy"] is not None and at["ledge"]["beat"] == "follows"


def scrolled_as_it_runs(shell: Shell, first: Json, second: Json) -> list[str]:
    """Step through two columns, the second step scrolling the strip as the puppy runs.

    Three columns half the screen wide, as Joel's are, she sat on the first: the keys go to the
    one beside it, which scrolls nothing, and once the puppy has packed and is running after
    her they go on to the third, off the glass, so niri scrolls every column under it. Its run
    stands against the tops, moved with them, and it comes on along them: it gives each report
    from the first step on that has the puppy gone from the glass or sprung off into the air
    (Joel, 2026-12-16 19:24Z: "the puppy is not racing across the screen, he jumps up and down
    from the top").
    """
    wake(shell)
    shell.as_account("niri msg action set-column-width 50%")
    shell.as_account(f"niri msg action focus-window --id {first['id']}")
    shell.as_account("niri msg action set-column-width 50%")
    since = shell.mark()
    middle = shell.opened("a top the puppy is running to as the strip scrolls")
    shell.as_account("niri msg action set-column-width 50%")
    laid_beside(shell, middle, since, letters=2)
    wake(shell)
    since = shell.mark()
    shell.as_account(f"niri msg action focus-window --id {first['id']}")
    laid_beside(shell, first, since, letters=2)
    wake(shell)
    since = shell.mark()
    shell.as_account(f"niri msg action focus-window --id {middle['id']}")
    heard(shell, running_after_her, since)
    was_at = layout_now(shell, middle)["tile_pos_in_workspace_view"][0]
    shell.as_account(f"niri msg action focus-window --id {second['id']}")
    now_at = layout_now(shell, middle)["tile_pos_in_workspace_view"][0]
    assert now_at != was_at, f"niri left the middle window at {was_at}, no scroll: the case's own"
    laid_beside(shell, second, since, letters=2)
    said, _ = shell.said_since(since)
    seen = [placed(report[len(SITS) :]) for report in said if report.startswith(SITS)]
    return [
        f"{at['ledge']}"
        for at in seen
        if at is not None and (at["ledge"]["puppy"] is None or at["ledge"]["beat"] == "goes")
    ]


def test_the_puppy_keeps_beside_her_with_a_letter_lying(shell: Shell) -> None:
    """With a letter lying, the puppy lays it beside her again wherever her own screen takes her.

    The ledge's rule is held frame by frame in Qt's engine, over a stand-in for her screen
    (modules/margin-cat/tests/margin-cat-ledge-view.qml); here, only that what her real screen
    hands it on a real niri plays without a throw: its first coming, a walk between two tops,
    a ride down as her window joins a column, her climb up that stack and down it, which it
    goes round by the screen's edge for and never hops (rounds_a_stack), and a move
    down a workspace and back, each ending with the pile where it begins and the puppy at
    rest at its seat. A second letter comes while she walks between the two tops, the pile
    packed and the puppy on its way after her, never nearer her than its halt till she has
    sat (at_her_heel), and both lie at every seat from there on. A
    TypeError on her seat gone null mid-run reached Joel's laptop on 2026-12-16 (its shell's
    journal, 23:52Z), which no stand-in for her screen made; the shell fixture fails this
    part on any such line. And from the first letter lying to the end, a change of window
    that scrolls the strip among them, the puppy is never gone from the glass but by a way
    it's drawn leaving by (gone_with_no_going); nor off the tops at all where the strip
    scrolls as it runs after her (scrolled_as_it_runs). Its first coming, and its going with
    no letter left, are over the screen's edge, never by its top (comes_and_goes_by_an_edge),
    to a window alone mid-glass too (bounds_to_a_lone_window). Her own window moved with her
    on it, out of its stack and back, the row rides it: nothing falls and nothing is packed
    (rides_her_window). At the end the windows under her are closed, and the row goes
    down with her (keeps_its_ground).
    """
    since = shell.mark()
    first = shell.opened("a top the puppy follows her to")
    over = bounds_to_a_lone_window(shell, first, since)
    second = shell.opened("a top the puppy first comes to")
    sits_over(shell, second, since)
    over += comes_and_goes_by_an_edge(shell, second, since)
    lain = shell.mark()
    wake(shell)
    since = shell.mark()
    shell.as_account("niri msg action focus-column-left")
    heard(shell, walking, since)
    # One more thing for him as she walks: a critical notice no card says is For You's to
    # keep, a second letter, which the margin asks for while her walk is still under way.
    with shell.told("held Sam"):
        shell.as_account("notify-send --urgency=critical 'Sam' 'are you there?'")
    heard(shell, asked_as_she_walks(2), since)
    laid_beside(shell, first, since, letters=2)
    near = at_her_heel(shell, since)
    assert not near, "the puppy following her walk came nearer her than its halt:\n" + "\n".join(
        near
    )
    # A row put under that top: her seat on it is a ride down with her window, so her own
    # climb is up to the row left above, and down again.
    since = shell.mark()
    lower = shell.opened("a row the puppy follows her down to")
    sits_over(shell, lower, since)
    since = shell.mark()
    shell.as_account("niri msg action consume-or-expel-window-left")
    heard(shell, flush_on_a_lower_row(lower), since)
    laid_beside(shell, lower, since, letters=2)
    over += rounds_a_stack(shell, first, lower)
    assert not over, "the puppy came or went by the screen's top, not its edge:\n" + "\n".join(over)
    off = rides_her_window(shell, first, lower)
    assert not off, "her window moved with her on it and the row left it:\n" + "\n".join(off)
    wake(shell)
    shell.as_account("niri msg action focus-workspace-down")
    since = shell.mark()
    below = shell.opened("a workspace the puppy follows her down to")
    laid_beside(shell, below, since, letters=2)
    wake(shell)
    since = shell.mark()
    shell.as_account("niri msg action focus-workspace-up")
    heard(shell, moving, since)
    laid_beside(shell, lower, since, letters=2)
    scrolled_with_her_sat_on_it(shell, lower, second, since)
    aloft = scrolled_as_it_runs(shell, first, second)
    assert not aloft, "the strip scrolled as the puppy ran, and it left the tops:\n" + "\n".join(
        aloft
    )
    gone = gone_with_no_going(shell, lain)
    assert not gone, "the puppy was gone from beside her, never drawn going:\n" + "\n".join(gone)
    fell = keeps_its_ground(shell, first, lower, below)
    assert not fell, "a window closed under the row, and it didn't go down with her:\n" + "\n".join(
        fell
    )
