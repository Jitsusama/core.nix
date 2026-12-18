"""The margin's cat grows livelier the less Joel types, on niri, as its scale says.

modules/quickshell/checks/margin.nix runs this through pytest in tests/lib/nested-niri.sh, with the
account's whole shell, its cat counting Joel paused after 3 s with no keys and away after 8 s,
and its scenes coming fifteen times sooner than its own rests, so each is seen in seconds.
Which play comes at each level, how long each pose holds and where a wander goes are held in
Qt's engine (modules/margin-cat/tests/margin-cat-scenes.qml); here, only that niri's idle
timers and real columns reach it (its strolls while he types turned off, so a cat that keeps
its seat as keys come can be counted on): a single pose held a moment while the keys come,
which moves it none and draws a frame each way (a quiet play may come between, in poses no glance
is), plays in place once they stop, and once they've been gone a while
a hop that rises and lands where it sat, a wander along the margin that a key doesn't
end, the cat walking back by itself, a trip over the gap onto the top of the window beside
its own and back, and a ball of yarn batted off and a pounce on
nothing, each gone through whole and each walking it back after, and the puppy's visit, the cat
hopping where it sits, and riding its window as a column moved past it after the keys' going
ended the visit. How a hop, the yarn, a
pounce and the puppy move is held in Qt's engine too (modules/margin-cat/tests/margin-cat-games.qml
and margin-cat-puppy.qml). Each case asks the shell for the play it watches, so none waits on
chance.

Long because every case shares the one shell, started with the cat's quick pauses and scenes,
and the readers of what it reports and of the cat's story; the case of a carried visit could
go to a check of its own, which would start a second shell and carry those readers twice.
"""

from __future__ import annotations

import json
import time
import warnings
from datetime import timedelta
from typing import TYPE_CHECKING

import launcher_on_niri
import pytest
from launcher_on_niri import layout_now, placed

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator

    from launcher_on_niri import Json, Shell

# What the cat says each time it's placed or posed (modules/margin-cat/MarginCatScreen.qml).
SITS = "sits cat "
# The small moves it makes while he types, and the poses of its plays in place, the quiet
# ones among them holding no pose a glance is (modules/margin-cat/MarginCatPlays.js).
GLANCES = {"earFlick", "tailSwish", "blinking"}
# A stretch, and the one after a yawn, is bowed into and risen out of (BOWS and RISES
# there): half turned she stands, her paws step out and her chest sinks, each a drawing of
# its own. A bat, a lick and a wash each lift her fore paw first and set it down last, and a
# scratch her hind leg (RAISED and HIND there), a bat going down through the middle and a
# wash from her ear.
IN_PLACE = {
    "tailSwish",
    "batting",
    "battingMid",
    "battingLeft",
    "pawRaised",
    "hindRaised",
    "halfTurned",
    "standing",
    "stretchingA",
    "stretchingB",
    "stretching",
    "stretchingDeep",
    "lookingAbout",
    "grooming",
    "blinking",
    "licking",
    "washing",
    "washingUp",
    "scratchingA",
    "scratchingB",
    "yawning",
}
SITTING = {"sitting", ""}
# How long a key is pressed apart while he types, and how long typing goes on for a move to
# land (a rest of 1.3 to 2.7 s here, and a quiet play of a second and a half may come first,
# never two of them running).
TYPING, TYPED = 0.4, 12.0
# The frames a small move draws: one for its pose, one for sitting again.
GLANCED = 2
# How long Joel is gone before a move asked for comes: 8 s here, the rest before it and the
# play under way as it's asked, with room to spare.
STROLLS = timedelta(seconds=60)
# How far a wander goes, in the cat's cells, and the cell and a half its walk overshoots.
WANDERS = (24, 128)
# How long to wait on the walk back over its column: a gentle long walk, at most about 8 s,
# and some for a loaded builder.
HOME = timedelta(seconds=15)
# How long a trip next door may take each way: from the middle of its column, over the gap
# and up to three of its lengths onto the top beside, some 400 cells of a pixel here at an
# amble of 24 a second, and some for a loaded builder.
TRIP = timedelta(seconds=60)
# What the cat says as a play that moves it is done (MarginCatScreen.qml's tell), each
# play's beats in order (modules/margin-cat/MarginCatGames.js), each of which every run
# must go through, the drawings of a hop, and how long a play may take: about 6 s, and some
# for a loaded builder. Which it went through is read from the walk's own word, the tell's
# `passed` (MarginCatShown.js's entered): the names of the plan that ran, to where its clock
# got, which a play cut short or another play's plan doesn't match, and no word on what the
# screen drew. That is the frames' to say (SEEN), and a loaded nested screen can draw
# nothing for half a second, longer than a hop and its landing: the beats between two frames
# were then said never to have come (2026-12-14), so a play drawn too little is asked for
# again (drawn_out) rather than failed.
PLAYED = "played cat "
# A play a case asked for, turned down by a cat, with why (MarginCatScreen.qml's turnedDown).
TURNED = "turned cat "
# A play a case asked for, let go after its refusals outlasted MarginCatPlays.js's
# REFUSED_FOR, so a story of refusals that stop says the ask was dropped, not met.
LET_GO = "let go cat "
HOP = ["crouches", "hops", "lands"]
YARN = [
    "waits",
    "notices",
    "eyes",
    "bats",
    "watches",
    "crouches",
    "wiggles",
    "leaps",
    "lands",
    "pins",
    "pays",
    "sends",
]
POUNCE = ["notices", "eyes", "crouches", "wiggles", "leaps", "lands", "looks"]
# The puppy's visit (modules/margin-cat/MarginCatPuppy.js), on the cat's beats, and how long
# it may take: it trots in and off at the cat's walking pace, at most 80 cells a second,
# which over a nested column of a cell a pixel is up to about 10 s each way.
PUPPY = ["waits", "notices", "eyes", "crouches", "hops", "lands", "looks", "watches"]
VISITS = timedelta(seconds=45)
# How long the shell may take to hear a key, through niri's word that he's no longer idle.
HEARS = timedelta(seconds=10)
HOPPING = {"pouncing", "leaping", "tucked", "falling"}
# Each play as its case asks to see it: its beats, and those of them every run must draw,
# which only a screen stalled draws no frame of. Of each play that leaves the ground, the
# beat it's in the air in, and in how many frames its case asks to see it there. And how
# many times a play is asked for where the screen drew too little of it to judge it by
# (drawn_out).
SEEN: dict[str, tuple[list[str], set[str]]] = {
    "hop": (HOP, set()),
    "yarn": (YARN, {"waits", "watches", "sends"}),
    "pounce": (POUNCE, {"eyes", "leaps", "looks"}),
    "puppy": (PUPPY, {"waits", "eyes", "hops", "watches"}),
}
ALOFT = {"hop": ("hops", 2), "pounce": ("leaps", 1), "puppy": ("hops", 2)}
TRIED = 3
PLAYS = timedelta(seconds=20)
POLL = 0.05
# How the cat's report dates the motion that carries its window: when on the shell's clock it
# began, how long before the report, and what to call it in a failure and the run's warning.
COLUMN = ("columnBegan", "columnMoved", "niri's move of its column")


@pytest.fixture(scope="module")
def shell() -> Iterator[Shell]:
    """Give the account's whole shell once its cat has said where it sits, started once."""
    with launcher_on_niri.running() as started:
        started.reported(SITS, lambda _: True, 0)
        yield started


def walking(at: Json) -> bool:
    """Say whether a place is a step of a walk, as MarginCatScreen.qml says each one."""
    return bool(at.get("walk"))


def story(said: list[str]) -> str:
    """Give what the cat did over the reports, once each time it changed, to say why a wait failed.

    A failed wait's tail holds only the last second of reports, and the yarn's wait for its
    play to begin has failed twice that way (2026-11-23 and 2026-11-24) with nothing to say
    what came between the ask and the strolling the tail shows. It runs only on a failed wait,
    and a fault of its own still fails the check, with the wait's failure as its cause.
    """
    told: list[str] = []
    was: dict[str, object] | None = None
    repeats = 1
    for line in said:
        # A cat turns an asked play down again with each scene drawn for it, two to five a
        # second for up to 20 s, so a refusal said again with nothing changed between is
        # counted on its first line, not told again.
        if line.startswith(TURNED) and told and told[-1].startswith(line):
            repeats += 1
            told[-1] = f"{line} ({repeats} times)"
            continue
        if line.startswith((PLAYED, TURNED, LET_GO)):
            told.append(line)
            repeats = 1
        # A refusal leaves the place as it was, so a cat still where it was refused tells no
        # line between, and the refusal after is counted on the first; a play or a let-go
        # tells the place after it afresh.
        if line.startswith((PLAYED, LET_GO)):
            was = None
        if not line.startswith(SITS):
            continue
        at = placed(line[len(SITS) :]) or {}
        walk = at.get("walk") or {}
        move = at.get("move") or {}
        # A walk's pose turns with each stride, which would tell a line each step and part a
        # refusal said again mid-walk from the one before, so a walk is told by its beats.
        keys = ("window", "strolling", "stilled", "held", "departing", "asleep")
        now: dict[str, object] = {key: at.get(key) for key in keys} | {
            "pose": None if walk else at.get("pose"),
            "restBegun": at.get("restBegun"),
            "beats": walk.get("beats"),
            "play": walk.get("play"),
            "to": walk.get("to"),
            "move": move.get("beats"),
            "way": move.get("way"),
        }
        if now != was:
            told.append(f"x {at.get('x')}: {json.dumps(now)}")
            was = now
    return "\n".join(told)


def test_a_story_counts_a_refusal_said_again_mid_walk() -> None:
    """A refusal said again as the cat strides on is counted, not told again (#6968's round).

    The story runs only on a failed wait, so its counting is held here on lines of its own.
    """

    def step(pose: str, x: int) -> str:
        walk = {"beats": ["goes"], "to": 318, "play": None}
        # As MarginCatScreen.qml's say has it: its screen, where it is, and the column under it.
        return f"{SITS}winit {json.dumps({'x': x, 'pose': pose, 'walk': walk})} over {{}}"

    refused = f"{TURNED}yarn walking"
    said = [step("walkingA", 900), refused, step("walkingB", 897), refused]
    said.append(step("walkingC", 894))
    told = story(said).splitlines()
    assert told[1:] == [f"{refused} (2 times)"], told


def reported_since_ask(
    shell: Shell, found: Callable[[str], bool], since: int, timeout: timedelta
) -> None:
    """Wait for a place said since a play was asked for, or fail with the cat's story since.

    A play or visit that never came said nothing of why (2026-11-23, 2026-11-24 and
    2026-11-26), so a failed wait names each time a cat turned it down, and what held it.
    """
    try:
        shell.reported(SITS, found, since, timeout)
    except AssertionError as failed:
        said, _ = shell.said_since(since)
        # The wait's own failure, its log tail with it, is printed once as this one's cause.
        told = f"what the cat did since the ask:\n{story(said)}"
        raise AssertionError(told) from failed


def reports(shell: Shell, since: int) -> tuple[list[Json], int]:
    """Give each place the cat has said it's at since the mark, and the mark they end at."""
    said, since = shell.said_since(since)
    found = [placed(report[len(SITS) :]) for report in said if report.startswith(SITS)]
    return [at for at in found if at is not None], since


def cat_frames(shell: Shell) -> int:
    """Give the frames the cat's windows drew since the count started (Frames.qml)."""
    drawn = json.loads(shell.as_account(f"qs -p {shell.folder} ipc call frames said"))
    return sum(count for name, count in drawn.items() if name.startswith("cat "))


def ask(shell: Shell, play: str) -> None:
    """Ask that the cat's next play be the one named, once its level has it (MarginCat.qml)."""
    shell.as_account(f"qs -p {shell.folder} ipc call cat next {play}")


def leaves_then_asks(shell: Shell, play: str) -> int:
    """Press a key, and once the shell has heard it, ask for `play`, giving the mark before.

    The ask waits until the shell's level is typing, which only a key heard makes it: idle or
    paused, the cat draws plays the key would cut short, and typing it draws none. Asked before
    the key was heard, the scene the ask draws could come up first, spending the ask on a play
    the key then cut short, and the yarn and the puppy rest for minutes once begun: on a lender
    running 12 builds, no yarn came in 20 s (2026-11-26).

    The key is pressed again before each read, since typing lasts only the 3 s pause, which a
    slow read on a busy lender could pass between one key and the read after it; a key more
    only keeps the level typing. A level left typing by an earlier key passes at once, which is
    as safe, since typing draws no play for the key to cut. A level held still fails at once,
    since the ask would be refused, as does an empty one, from a shell that doesn't report.
    """
    level = f"qs -p {shell.folder} ipc call cat level"
    deadline = time.monotonic() + HEARS.total_seconds()
    while True:
        shell.press_as_him("F24")
        now = shell.as_account(level).strip()
        if now == "typing":
            break
        assert now != "still", f"the cat is held still, so it would refuse:\n{shell.tail()}"
        assert now, (
            "the shell doesn't report (Options.reports is off), so its cat refuses next"
            f" and hides its level:\n{shell.tail()}"
        )
        assert time.monotonic() < deadline, (
            f"the shell never heard a key in {HEARS}, its cat left {now}:\n{shell.tail()}"
        )
        # niri says he's no longer idle on its own time, with no word the test could wait on.
        time.sleep(POLL)
    since = shell.mark()
    ask(shell, play)
    return since


def sitting_over(shell: Shell, title: str) -> tuple[Json, Json]:
    """Open a column, wait until the cat sits over it, still, and give both."""
    since = shell.mark()
    window = shell.opened(title)
    seats: list[Json] = []

    def sits(said: str) -> bool:
        at = placed(said)
        if at is None or at.get("window") != window["id"] or walking(at):
            return False
        seats.append(at)
        return True

    shell.reported(SITS, sits, since)
    return window, seats[-1]


def playing(at: Json | None) -> Json | None:
    """Give the step of a play a place is, as MarginCatScreen.qml says each, or None."""
    walk = (at or {}).get("walk") or {}
    return walk if walk.get("play") else None


def puppy_in_sight(said: str) -> bool:
    """Say whether a place is a step of the puppy's visit with the puppy by the cat in sight.

    Its first beat has it still behind the room's edge and its last trotting back there, so a
    case cutting a visit he can see waits for a beat between.
    """
    step = playing(placed(said)) or {}
    return step.get("play") == "puppy" and step.get("beat") in PUPPY[1:-1]


def visiting(said: str) -> bool:
    """Say whether a place is a step of the puppy's visit."""
    return (playing(placed(said)) or {}).get("play") == "puppy"


def came_in_sight(said: list[str]) -> bool | None:
    """Say whether the lines since an ask show the puppy by the cat in sight, or None till they can.

    False is a visit told as played with no step of it said in sight. Only a tell after the
    visit's first step counts, since the play the ask's key ended can tell after the ask.
    """
    visit = [
        (at, line[len(SITS) :])
        for at, line in enumerate(said)
        if line.startswith(SITS) and visiting(line[len(SITS) :])
    ]
    if any(puppy_in_sight(step) for _, step in visit):
        return True
    told = bool(visit) and any(line.startswith(PLAYED) for line in said[visit[0][0] :])
    return False if told else None


def test_a_visit_told_with_no_step_in_sight_is_known_from_one_yet_to_come() -> None:
    """A visit drawn in one frame says its first beat alone, and is told from one still coming.

    The wait on a visit in sight runs only on a real shell, so how it reads the lines is held
    here on lines of its own.
    """

    def step(beat: str | None) -> str:
        walk = {"beats": PUPPY, "beat": beat, "play": "puppy"} if beat else None
        return f"{SITS}winit {json.dumps({'x': 933, 'walk': walk})} over {{}}"

    told = f"{PLAYED}winit {json.dumps({'frames': 1, 'passed': PUPPY})}"
    # The play the ask's key ended tells before the visit comes.
    assert came_in_sight([step(None), told]) is None
    assert came_in_sight([step(None), told, step("waits")]) is None
    assert came_in_sight([step("waits"), told, step(None)]) is False
    assert came_in_sight([step("watches"), told]) is False
    assert came_in_sight([step("waits"), step("hops"), told]) is True


def visited_in_sight(shell: Shell) -> int:
    """Leave the keys and ask for a visit till the puppy stands by the cat in sight; its mark.

    A stalled screen can draw a whole visit in one frame, which says its first beat alone: on
    a builder at load 24 a visit of 22 s was, and the case waiting on a beat in sight waited
    its 45 s out (2026-12-18). Such a visit left nothing he could see to cut, so it's asked
    for again, as a thin play is, and a screen that drew none of them in sight fails as that.
    """
    for left in reversed(range(TRIED)):
        asked = leaves_then_asks(shell, "puppy")
        deadline = time.monotonic() + VISITS.total_seconds()
        while (seen := came_in_sight(said := shell.said_since(asked)[0])) is None:
            assert time.monotonic() < deadline, (
                f"no visit came in sight nor ended in {VISITS}; what the cat did since the ask:"
                f"\n{story(said)}\n{shell.tail()}"
            )
            time.sleep(POLL)
        if seen:
            return asked
        if left:
            warnings.warn(
                f"the screen drew no step of a visit in sight, so it's asked for again: {said[-1]}",
                stacklevel=1,
            )
    pytest.fail(
        f"the screen drew no step of a visit with the puppy in sight in each of {TRIED} visits:"
        f"\n{shell.tail()}"
    )


def in_order(seen: list[str], beats: list[str]) -> bool:
    """Say whether the beats seen, each once however many frames it held, come in order."""
    at = 0
    for beat in seen:
        if beat not in beats[at:]:
            return False
        at = beats.index(beat, at) + 1
    return True


def home(at: Json | None, sat: Json, seat: Json) -> bool:
    """Say whether the cat sits still over its column, where it sat before it played."""
    return (
        at is not None
        and not walking(at)
        and at.get("window") == sat["id"]
        and abs(at["x"] - seat["x"]) <= 1
    )


def played_over(
    shell: Shell, kind: str, over: tuple[Json, Json], lasts: timedelta
) -> tuple[list[Json], Json]:
    """Leave the keys, ask for a play over the column the cat sits `over`, and give it done.

    It gives each place said while it played and how niri showed it, and it waits for the
    cat to sit still over the column again, where it sat, so a play may be asked for over
    the same column again. The key ends a play already under way, and it reads from the
    asked play's first step, and only that play's steps (2026-11-15: a hop's beats were read
    as a pounce's).
    """
    sat, seat = over
    since = leaves_then_asks(shell, kind)

    def asked(said: str) -> bool:
        return (playing(placed(said)) or {}).get("play") == kind

    reported_since_ask(shell, asked, since, STROLLS)
    # Its tell is looked for in the log from the asked play's first step, not from a mark
    # taken once that step was read: a hop is over in half a second, and a test process held
    # that long would then wait `lasts` out for a tell already made.
    deadline = time.monotonic() + lasts.total_seconds()
    while True:
        said, read = shell.said_since(since)
        steps = [line[len(SITS) :] if line.startswith(SITS) else None for line in said]
        start = next(at for at, step in enumerate(steps) if step is not None and asked(step))
        told_at = [at for at in range(start, len(said)) if said[at].startswith(PLAYED)]
        if told_at:
            break
        assert time.monotonic() < deadline, f"the {kind} never told how it played:\n{shell.tail()}"
        time.sleep(POLL)
    done = told_at[0]
    told = json.loads(said[done][len(PLAYED) :].split(" ", 1)[1])
    during = [placed(step) for step in steps[start:done] if step is not None]
    frames = [at for at in during if at is not None and (playing(at) or {}).get("play") == kind]
    # A play is told once niri has answered for its last frames, which can be after it sits
    # again, so its seat is looked for from its last step on, not from the telling.
    ended = max(
        at
        for at, step in enumerate(steps[:done])
        if at >= start and step is not None and asked(step)
    )
    after = [placed(line[len(SITS) :]) for line in said[ended + 1 :] if line.startswith(SITS)]
    # Waited for from where that read ended, not from a mark taken after it, behind which it
    # could have sat already, and sitting it says no more.
    if not any(home(at, sat, seat) for at in after):
        shell.reported(SITS, lambda said: home(placed(said), sat, seat), read, HOME)
    return frames, told


def beats_of(frames: list[Json]) -> list[str]:
    """Give a play's beats as its frames came, each once however many frames it held."""
    beats = [at["walk"]["beat"] for at in frames]
    return [beat for at, beat in enumerate(beats) if at == 0 or beat != beats[at - 1]]


def thin(kind: str, frames: list[Json], seat: Json) -> str:
    """Say what the screen drew too little of to judge a play by, or "" where it drew enough.

    That a beat was drawn, and that the cat is in the air in a frame or two, are claims about
    what the screen drew, which a play it drew too little of can't answer: the visit of
    2026-12-14 drew none of its hop, half a second between two frames on a loaded builder. A
    hop's arc keeps a whole cell's height wherever it's off the ground at all
    (MarginCatWays.js's onCells), which is everywhere but its first instant, so a play drawn
    in more frames of that beat than its case asks for in the air is drawn enough, in the air
    in them or not, as is one in the air in enough: its case judges it, and fails a hop drawn
    flat.
    """
    whole, seen = SEEN[kind]
    drawn = [at["walk"]["beat"] for at in frames]
    missed = [beat for beat in whole if beat in seen and beat not in drawn]
    if missed:
        return f"no frame of it as it {' or '.join(missed)}"
    if kind not in ALOFT:
        return ""
    beat, needs = ALOFT[kind]
    held = drawn.count(beat)
    if held > needs or sum(at["y"] < seat["y"] for at in frames) >= needs:
        return ""
    return f"{held} frames of it as it {beat}, too few to say whether it left the ground"


def asked_until_drawn(
    kind: str, seat: Json, play: Callable[[], tuple[list[Json], Json]], tail: Callable[[], str]
) -> list[tuple[list[Json], Json]]:
    """Ask for a play, again while the screen drew too little of it, and give each asked for.

    `play` plays it once and gives the places said while it played and how niri showed it;
    the last given is the one drawn enough to judge by. Each must go through its every beat,
    by the walk's own word. One drawn too little (thin) is said in the run's warnings and
    asked for again, and given too, so its case holds it to all a stall doesn't hide; a
    screen that drew too little of every one fails as that, with the log's `tail`, not as a
    beat that never came.
    """
    whole = SEEN[kind][0]
    plays: list[tuple[list[Json], Json]] = []
    short: list[str] = []
    for left in reversed(range(TRIED)):
        frames, shown = play()
        assert shown["passed"] == whole, f"the {kind} went through {shown['passed']}"
        plays.append((frames, shown))
        short.append(thin(kind, frames, seat))
        if not short[-1]:
            return plays
        if left:
            warnings.warn(
                f"the screen drew {short[-1]}, so the {kind} is asked for again: {shown}",
                stacklevel=1,
            )
    pytest.fail(
        f"the screen drew too little of the {kind} in each of {TRIED} plays to judge it by,"
        f" {short}:\n{tail()}"
    )


def drawn_out(
    shell: Shell, kind: str, lasts: timedelta = PLAYS
) -> tuple[list[tuple[list[Json], Json]], Json]:
    """Sit over a column and play a play out till it's drawn enough, each over that column.

    It gives each play asked for (asked_until_drawn) and where the cat sat before.
    """
    over = sitting_over(shell, f"a column played beside, {kind}")
    plays = asked_until_drawn(
        kind, over[1], lambda: played_over(shell, kind, over, lasts), shell.tail
    )
    return plays, over[1]


def left_the_ground(kind: str, frames: list[Json], seat: Json) -> None:
    """Fail where a play drawn enough to say was in the air in fewer frames than its case asks.

    A hop is five cells high, and a nested cell is a pixel, so its arc's shape is the Qt
    case's; here, only that niri draws it in the air, a hop over more than a frame.
    """
    _, needs = ALOFT[kind]
    aloft = sum(at["y"] < seat["y"] for at in frames)
    assert aloft >= needs, f"the {kind} was in the air for {aloft} frames: {frames}"


def drew(*beats: tuple[str, float]) -> list[Json]:
    """Make up a play's frames, each a beat and how high the cat is drawn, for the cases below."""
    return [{"y": y, "walk": {"beat": beat}} for beat, y in beats]


def test_a_play_the_screen_drew_too_little_of_is_thin() -> None:
    """A play missing a beat its case must see, or drawn too little to say it flew, is thin.

    Every ordinary run draws each play enough, so what's asked for again is held here, on
    frames made up: a stall is no case's to bring about.
    """
    seat: Json = {"y": 10.0}
    flat = thin("hop", drew(("crouches", 10), ("lands", 10)), seat)
    assert flat, "a hop with no frame of its hop was given to be judged"
    once = thin("hop", drew(("crouches", 10), ("hops", 9), ("lands", 10)), seat)
    assert once, "a hop in the air in one frame, and drawn in no more, was given to be judged"
    twice = thin("hop", drew(("hops", 9), ("hops", 9)), seat)
    assert not twice, f"a hop in the air in two frames was asked for again: {twice}"
    grounded = thin("hop", drew(("hops", 10), ("hops", 10), ("hops", 10)), seat)
    assert not grounded, f"a hop drawn flat in three frames was asked for again: {grounded}"
    # Given to be judged, its case then fails it: it was drawn enough to say it never flew.
    with pytest.raises(AssertionError, match="in the air for 0 frames"):
        left_the_ground("hop", drew(("hops", 10), ("hops", 10), ("hops", 10)), seat)
    leapt = thin("pounce", drew(("eyes", 10), ("leaps", 9), ("looks", 10)), seat)
    assert not leapt, f"a pounce in the air in a frame was asked for again: {leapt}"
    crept = thin("pounce", drew(("eyes", 10), ("leaps", 10), ("looks", 10)), seat)
    assert crept, "a pounce drawn in one frame of its leap, on the ground, was given to be judged"
    rolled = thin("yarn", drew(*((beat, 10) for beat in YARN if beat != "sends")), seat)
    assert "sends" in rolled, f"a yarn never drawn going was given to be judged: {rolled!r}"
    whole = thin("yarn", drew(("waits", 10), ("watches", 10), ("sends", 10)), seat)
    assert not whole, f"a yarn drawn in each beat its case must see was asked for again: {whole}"
    unhopped = thin("puppy", drew(*((beat, 10) for beat in PUPPY if beat != "hops")), seat)
    assert "hops" in unhopped, f"a visit with no frame of its hop was judged: {unhopped!r}"


def test_a_thin_play_is_asked_for_again_and_three_thin_fail_as_that() -> None:
    """A play drawn too little is asked for again and given with the next; three fail in words.

    Held on plays made up, as what's thin is: only a forced trial has asked a real one twice.
    """
    seat: Json = {"y": 10.0}
    flat = (drew(("crouches", 10), ("lands", 10)), {"passed": HOP})
    flown = (drew(("hops", 9), ("hops", 9)), {"passed": HOP})
    turns = iter([flat, flown])
    with pytest.warns(UserWarning, match="the hop is asked for again"):
        asked = asked_until_drawn("hop", seat, lambda: next(turns), lambda: "")
    assert asked == [flat, flown], f"a thin hop and the next were given as {asked}"
    asks: list[Json] = []

    def flat_again() -> tuple[list[Json], Json]:
        asks.append(flat[1])
        return flat

    with (
        pytest.warns(UserWarning, match="the hop is asked for again") as told,
        pytest.raises(pytest.fail.Exception, match=f"in each of {TRIED} plays"),
    ):
        asked_until_drawn("hop", seat, flat_again, lambda: "")
    # One warning for each play asked again: the last thin one fails, and is asked no more.
    assert (len(asks), len(told)) == (3, 2), f"{len(asks)} thin hops, {len(told)} warnings"
    cut = (flown[0], {"passed": HOP[:2]})
    with pytest.raises(AssertionError, match="the hop went through"):
        asked_until_drawn("hop", seat, lambda: cut, lambda: "")


def quiet(shell: Shell) -> int:
    """Type until the cat has said and drawn nothing for a whole key's gap; give its mark.

    Sitting down can outlast a pause, so a pause's pose may be up, and the column just opened
    may still be settling: on a loaded builder either can draw after the first key, so the
    count starts only once neither has more to draw. A settling column redraws the cat's
    window without the cat saying anything, so its frames are counted as well as its words.
    """
    since = shell.mark()
    began = time.monotonic()
    while time.monotonic() - began < TYPED:
        shell.as_account(f"qs -p {shell.folder} ipc call frames start")
        shell.press_as_him("F24")
        time.sleep(TYPING)
        found, since = reports(shell, since)
        if not found and not cat_frames(shell):
            return since
    pytest.fail(f"the cat never sat quiet in {TYPED:.0f} s of typing")


def test_while_he_types_it_makes_one_small_move_in_place(shell: Shell) -> None:
    """A key every 0.4 s, and within the rest a single pose comes, holds a moment, and goes.

    It moves none while it does, and draws a frame for the pose and one for sitting again. Its
    frames are counted from the key's gap the pose came in, as a settling column can redraw
    its window between keys on a loaded builder, the cat saying nothing (RCTRF8, 15 Nov).
    """
    sitting_over(shell, "a column typed in")
    quiet(shell)
    since = shell.mark()
    began, posed, sat, still = time.monotonic(), False, False, None
    seen: list[Json] = []
    while time.monotonic() - began < TYPED and not sat:
        if not posed:
            shell.as_account(f"qs -p {shell.folder} ipc call frames start")
        shell.press_as_him("F24")
        time.sleep(TYPING)
        found, since = reports(shell, since)
        for at in found:
            seen.append(at)
            if not posed and at.get("pose") in GLANCES:
                posed, still = True, (at["x"], at["y"])
            elif posed and at.get("pose") == "":
                sat = True
                assert (at["x"], at["y"]) == still, f"a move while typing shifted it: {seen}"
    assert posed, f"no small move came in {TYPED:.0f} s of typing: {seen}"
    # How long it holds is a promise for a measure, not this gate (tests/README.md).
    assert sat, f"its pose never went: {seen}"
    drawn = cat_frames(shell)
    assert drawn <= GLANCED, f"a small move drew {drawn} frames: {seen}"


def test_paused_it_plays_a_little_in_place(shell: Shell) -> None:
    """Once the keys stop, a play comes: the sitting cat's own moves, briefly, in place."""
    sitting_over(shell, "a column paused over")
    shell.press_as_him("F24")
    since = shell.mark()
    shell.reported(SITS, lambda said: (placed(said) or {}).get("pose") in IN_PLACE, since)
    # How briefly is a promise for a measure, not this gate (tests/README.md).
    shell.reported(SITS, lambda said: (placed(said) or {}).get("pose") == "", since)
    found, _ = reports(shell, since)
    # The key that starts the pause is typing too, so a glance may come before the pause
    # does; the play is judged from its first pose on.
    first = next(i for i, at in enumerate(found) if at.get("pose") in IN_PLACE)
    found = found[first:]
    poses = {at.get("pose") for at in found}
    assert poses <= IN_PLACE | SITTING, f"a pause's play posed {poses}"
    assert not any(walking(at) for at in found), f"a pause moved: {found}"


def test_away_it_hops_and_lands_where_it_sat(shell: Shell) -> None:
    """Gone from the keys, it hops: rising from a crouch and landing, never moving along."""
    plays, seat = drawn_out(shell, "hop")
    for frames, shown in plays:
        beats = beats_of(frames)
        assert in_order(beats, HOP), f"the hop's beats came as {beats}"
        poses = {at["walk"]["pose"] for at in frames}
        assert poses <= HOPPING, f"it hopped as {poses}"
        assert all(abs(at["x"] - seat["x"]) <= 1 for at in frames), f"a hop moved along: {frames}"
        assert shown["unseen"] == 0, f"niri never showed {shown['unseen']} of its frames: {shown}"
    left_the_ground("hop", plays[-1][0], seat)


def test_away_it_wanders_and_walks_back_though_a_key_comes(shell: Shell) -> None:
    """Gone from the keys, it wanders along the margin, and walks back over its column.

    A key as it sits there no longer cuts it short: the wander runs on, its sit and its walk
    back at its own pace (Joel, 2026-12-14: "she should feel free to move around even while i
    am typing"), so the key here only says it comes home with the keys back too.

    A play already under way when it asks plays out first, and a play's walk rests away from
    the column too before it walks back, so it reads the wander by its own walk, one that is
    no play's and goes somewhere other than the seat, and waits for the cat to sit where that
    walk was going (2026-11-16: a yarn's rest, 7 cells off, was read as the wander's end).
    """
    sat, seat = sitting_over(shell, "a column wandered from")
    ask(shell, "wander")
    since = shell.mark()
    goes: list[float] = []

    def wanders(said: str) -> bool:
        at = placed(said)
        if at is None or not at.get("strolling") or not walking(at) or at["walk"].get("play"):
            return False
        if abs(at["walk"]["to"] - seat["x"]) <= 1:
            return False
        goes.append(at["walk"]["to"])
        return True

    shell.reported(SITS, wanders, since, STROLLS)
    cells = abs(goes[0] - seat["x"]) / seat["step"]
    fewest, most = WANDERS
    assert fewest - 0.5 <= cells <= most + 0.5, f"it set off to wander {cells:.1f} cells"
    shell.reported(
        SITS,
        lambda said: (
            (at := placed(said)) is not None and not walking(at) and abs(at["x"] - goes[0]) <= 1
        ),
        since,
        STROLLS,
    )
    since = shell.mark()
    shell.press_as_him("F24")
    # How soon is a promise for a measure, not this gate (tests/README.md).
    shell.reported(SITS, lambda said: not (placed(said) or {}).get("strolling"), since, HOME)
    shell.reported(
        SITS,
        lambda said: (
            (at := placed(said)) is not None
            and not walking(at)
            and at.get("window") == sat["id"]
            and abs(at["x"] - seat["x"]) <= 1
        ),
        since,
        HOME,
    )
    found, _ = reports(shell, since)
    assert any(walking(at) for at in found), f"it came back over {sat} unwalked"


def behind_its_edge(it: Json, size: float) -> bool:
    """Whether some of the yarn or the puppy, `size` across, is past the edge it's drawn within.

    The puppy's is its room's, and the yarn's the screen's (MarginCatYarn.js).
    """
    return bool(it["x"] < it["within"]["left"] or it["x"] + size > it["within"]["right"])


def came_behind(frames: list[Json], size: float) -> Json | None:
    """Give where the puppy was as it came, or None where it came from behind its edge.

    It trots in on the cat's clock, so a frame drawn late finds it a few pixels on: a loaded
    builder's 50 ms frame showed the yarn, which rolled in so then, first 5 px out from its
    edge, though it rolled from behind it (2026-11-16, at d6345e9). So where its first frame
    isn't behind the edge, it trots it back at its own pace to the frame before it, or to the
    play's start where it shows from the play's first frame, and only one that wasn't behind
    the edge then came in open space. Trotted back at its first two frames' pace, one easing
    in lands short of its true start, so one that started in open space stays there.
    """
    shown = [at for at, frame in enumerate(frames) if frame["walk"]["puppy"]]
    edge = shown[0]
    puppy: Json = frames[edge]["walk"]["puppy"]
    if behind_its_edge(puppy, size):
        return None
    after = edge + 1
    if after not in shown:
        return puppy
    then = frames[edge - 1]["walk"]["t"] if edge > 0 else 0
    now, later = frames[edge]["walk"]["t"], frames[after]["walk"]["t"]
    if later == now:
        return puppy
    pace = (frames[after]["walk"]["puppy"]["x"] - puppy["x"]) / (later - now)
    there = {**puppy, "x": puppy["x"] + pace * (then - now)}
    return None if behind_its_edge(there, size) else puppy


def went_behind(frames: list[Json], size: float) -> Json | None:
    """Give where the puppy was as it went, or None where it went behind its edge.

    It trots off to the play's end, behind its edge only for its last few cells, which a
    loaded builder can leave undrawn: so where its last frame isn't behind the edge, it trots
    it on at its last two frames' pace to the play's end (`walk`'s `ends`), and only a puppy
    that wasn't behind the edge then went in open space.
    """
    shown = [frame["walk"] for frame in frames if frame["walk"]["puppy"]]
    last = shown[-1]
    puppy: Json = last["puppy"]
    if behind_its_edge(puppy, size):
        return None
    before = shown[-2] if len(shown) > 1 else last
    if last["t"] == before["t"]:
        return puppy
    pace = (puppy["x"] - before["puppy"]["x"]) / (last["t"] - before["t"])
    there = {**puppy, "x": puppy["x"] + pace * (last["ends"] - last["t"])}
    return None if behind_its_edge(there, size) else puppy


def test_away_it_bats_a_ball_of_yarn_off_and_walks_back(shell: Shell) -> None:
    """Away, a ball of yarn drops in, is batted and pounced on, and goes; it walks back.

    Its beats come in order, the yarn dropping in from over where it comes to lie and going
    off the screen's side or under its bottom (Joel, 2026-12-16: "the ball of yarn should drop
    down from above", and "disappearing at a window edge instead of a screen edge"), never
    going in open space, and niri shows every frame of it. How it falls, bounces, tips over
    its window's side and unwinds is the Qt case's (margin-cat-games.qml); here, only that
    niri draws it in the air as it comes and gone from the screen as it goes.
    """
    plays, _ = drawn_out(shell, "yarn")
    for frames, shown in plays:
        beats = beats_of(frames)
        assert in_order(beats, YARN), f"the yarn's beats came as {beats}"
        assert any(at["walk"]["yarn"] for at in frames), f"the yarn was never shown: {frames}"
        assert shown["unseen"] == 0, f"niri never showed {shown['unseen']} of its frames: {shown}"
    frames, _ = plays[-1]
    walks = [at["walk"] for at in frames if at["walk"]["yarn"]]
    lies = max(at["yarn"]["y"] for at in walks if at["beat"] not in {"pays", "sends"})
    coming = [at["yarn"] for at in walks if at["beat"] == "waits"]
    assert any(yarn["y"] < lies for yarn in coming), f"the yarn never dropped in: {coming}"
    last: Json = walks[-1]["yarn"]
    high = json.loads(shell.as_account("niri msg --json focused-output"))["logical"]["height"]
    gone = behind_its_edge(last, frames[0]["size"]) or last["y"] >= high
    assert gone, f"the yarn went in open space: {last}"


def test_away_it_pounces_on_nothing_and_walks_back(shell: Shell) -> None:
    """Away, it eyes, wiggles and leaps on nothing, lands, and walks back."""
    plays, seat = drawn_out(shell, "pounce")
    for frames, shown in plays:
        beats = beats_of(frames)
        assert in_order(beats, POUNCE), f"the pounce's beats came as {beats}"
        assert not any(at["walk"]["yarn"] for at in frames), f"a pounce brought yarn: {frames}"
        assert shown["unseen"] == 0, f"niri never showed {shown['unseen']} of its frames: {shown}"
    left_the_ground("pounce", plays[-1][0], seat)


def test_away_a_puppy_visits_and_the_cat_hops_where_it_sits(shell: Shell) -> None:
    """Away, the puppy trots in from behind its room's edge, and off again; the cat hops.

    Its beats come in order, the puppy never appearing or going in open space, the cat never
    leaving its seat but to hop a cell up and land, and niri shows every frame of it.
    """
    plays, seat = drawn_out(shell, "puppy", VISITS)
    for frames, shown in plays:
        beats = beats_of(frames)
        assert in_order(beats, PUPPY), f"the visit's beats came as {beats}"
        assert all(abs(at["x"] - seat["x"]) <= 1 for at in frames), f"the cat moved off: {frames}"
        assert not any(at["walk"]["yarn"] for at in frames), f"a visit brought yarn: {frames}"
        assert any(at["walk"]["puppy"] for at in frames), f"the puppy was never shown: {frames}"
        assert shown["unseen"] == 0, f"niri never showed {shown['unseen']} of its frames: {shown}"
    frames, _ = plays[-1]
    lit = max(at.get("puppyLit", 0) for at in frames)
    assert lit > 0, f"the puppy was placed but drawn in no cell: {frames}"
    size = frames[0]["size"]
    came = came_behind(frames, size)
    assert came is None, f"the puppy came from nowhere: {came}"
    went = went_behind(frames, size)
    assert went is None, f"the puppy went in open space: {went}"
    left_the_ground("puppy", frames, seat)


def test_a_key_ends_the_puppys_visit(shell: Shell) -> None:
    """The puppy visits only while he's away, so a key mid-visit ends it: it goes, the cat sits.

    A visit lasts up to about 25 s, and played on it would have the cat hopping as he types and
    asking niri for every tile (#6573's council, 2026-11-25).
    """
    sat, seat = sitting_over(shell, "a column a visit is cut short over")
    # Pressed once the puppy stands by the cat in plain sight, so it ends a visit he can see,
    # not one still behind the room's edge, where the puppy is drawn nowhere either way.
    asked = visited_in_sight(shell)
    since = shell.mark()
    shell.press_as_him("F24")
    # How soon is a promise for a measure, not this gate (tests/README.md).
    shell.reported(SITS, lambda said: not visiting(said), since)
    # `walk` says no puppy once the cat sits, so only the report's own `puppy` shows it gone.
    shell.reported(
        SITS,
        lambda said: (
            (at := placed(said)) is not None
            and not walking(at)
            and at.get("window") == sat["id"]
            and abs(at["x"] - seat["x"]) <= 1
            and not at.get("puppy")
        ),
        since,
        HOME,
    )
    # Cut short, it tells the beats it had gone through by then: the visit's first ones, and
    # no fewer than its frames showed. How far past its last frame its clock had got is the
    # Qt case's to hold (margin-cat-shown.qml), since a key can be heard late and a stall
    # draw nothing of the beats before it.
    shell.reported(PLAYED, lambda said: said.split(" ", 1)[1].startswith("{"), since, HOME)
    said, _ = shell.said_since(asked)
    # Read from the visit's first step, since the play the ask's key ended can tell after it.
    came = next(
        at for at, line in enumerate(said) if line.startswith(SITS) and visiting(line[len(SITS) :])
    )
    cut = next(at for at in range(came, len(said)) if said[at].startswith(PLAYED))
    passed = json.loads(said[cut][len(PLAYED) :].split(" ", 1)[1])["passed"]
    steps = [placed(line[len(SITS) :]) for line in said[came:cut] if line.startswith(SITS)]
    drawn = beats_of(
        [at for at in steps if at is not None and (playing(at) or {}).get("play") == "puppy"]
    )
    assert passed == PUPPY[: len(passed)], f"a visit cut short went through {passed}"
    assert set(drawn) <= set(passed), f"a visit cut short drew {drawn} and told only {passed}"


def moved_from(shell: Shell, window: Json, left: float) -> Json:
    """Give the window's layout once niri says its tile is no longer at `left`.

    niri says where a move will bring a tile as the move sets off, but its list of windows is
    refreshed with its loop, so the read just after the action is asked again till it shows it.
    """
    deadline = time.monotonic() + launcher_on_niri.WAITING.total_seconds()
    while True:
        now = layout_now(shell, window)
        if abs(now["tile_pos_in_workspace_view"][0] - left) >= 1:
            return now
        assert time.monotonic() < deadline, f"niri never moved its column: {now}: the case's own"
        time.sleep(POLL)


CUT_VISITS = ("a column a cut visit rides with", "a column moved past a cut visit")


def side_by_side(
    shell: Shell, titles: tuple[str, str] = CUT_VISITS
) -> tuple[Json, Json, Json, Json]:
    """Open two columns of half the screen, side by side, the keys and the cat on the left one.

    It gives both windows, where the cat sits, and how niri lays the left one out. Neither
    column is centred and both are wholly on the screen, so neither a focus nor a move between
    them scrolls the strip. Each case that opens a pair gives it `titles` of its own, since the
    shell is started once and a window is found by its title: a second pair under the first's
    titles gave the first pair's windows, over which the cat never sat (2026-12-14).
    """
    first = shell.opened(titles[0])
    second, _ = sitting_over(shell, titles[1])
    since = shell.mark()
    shell.as_account(f"niri msg action focus-window --id {first['id']}")
    across = json.loads(shell.as_account("niri msg --json focused-output"))["logical"]["width"]
    # A column opened before the one beside it took its half can scroll the strip, and niri's
    # list of windows is refreshed with its loop, so where both rest is read till both are
    # wholly on the screen.
    deadline = time.monotonic() + launcher_on_niri.WAITING.total_seconds()
    while True:
        before, beside = layout_now(shell, first), layout_now(shell, second)
        left, width = before["tile_pos_in_workspace_view"][0], before["tile_size"][0]
        other, wide = beside["tile_pos_in_workspace_view"][0], beside["tile_size"][0]
        if left >= 0 and other + wide <= across:
            break
        assert time.monotonic() < deadline, (
            f"niri never laid both columns out on a screen {across} wide, the first at {left},"
            f" the second at {other}, {wide} wide: the case's own"
        )
        time.sleep(POLL)
    seats: list[Json] = []

    def sits(said: str) -> bool:
        at = placed(said)
        if at is None or at.get("window") != first["id"] or walking(at):
            return False
        # Only over its column where niri rests it: a loaded shell said its seat before it
        # heard the strip scroll back, a screen's width to the left at -311, and the column's
        # move was then judged from a seat the cat never kept (2026-12-18).
        if not left <= at["x"] < left + width:
            return False
        seats.append(at)
        return True

    shell.reported(SITS, sits, since)
    column = before["pos_in_scrolling_layout"][0]
    assert beside["pos_in_scrolling_layout"][0] == column + 1, (
        f"niri put the second column at {beside['pos_in_scrolling_layout']}, not right of the"
        f" first at {before['pos_in_scrolling_layout']}: the case's own"
    )
    assert abs(wide - width) < 1, f"niri made the columns {width} and {wide} wide: the case's own"
    return first, second, seats[-1], before


def test_a_column_moved_past_its_window_after_a_focus_ended_the_visit_is_ridden(
    shell: Shell,
) -> None:
    """The keys gone to the column beside it end a visit; moved past its window, it rides.

    niri says a focus and a move of the focused column as two words, the focus first. The keys
    gone to another column end the visit in the turn the shell hears them go, before a move
    heard in that turn is taken (MarginCatScreen.qml's follow, through visitEnds), so the move
    finds no visit to cut, and the cat rides that window as niri slides it aside (carried), or
    its walk home from the visit is caught and walks on to its seat where niri moved it. The
    two words come over two of the daemon's connections, so a loaded shell may take the move
    first, while the keys are still on that window as it heard them, which walks the visit on
    to the moved seat and cuts nothing; only a cut after the keys' going fails.

    niri says that slide as the column's move (modules/niri/tiled-positions.patch's
    ColumnMove), which move-column-left gives the column it swaps past. Qt's engine holds
    which word is heard and where the cat goes; here, that niri's word of the move reached the
    shell and that the cat comes to rest on its seat where the move put it, or walks there.
    The shell may hear of the move only once niri's spring is done, as a loaded builder's can,
    and then sits the cat there at once, which its report says; the run says which it took, as
    a warning, so a builder that only ever sits late is seen.

    Both columns are half the screen and niri centres no column, so neither the focus nor
    the move scrolls the strip: only the column's move carries the cat's window.
    """
    first, second, seat, before = side_by_side(shell)
    visited_in_sight(shell)
    # The keys must have moved the column before they rest on it, or the cat walks there, so the
    # rest is held: the case waits on niri's move and the cat's ride, never on time.
    with launcher_on_niri.cat_rests_held(shell):
        cut_by_the_move(shell, (first, second), seat, before)


def cut_by_the_move(shell: Shell, windows: tuple[Json, Json], seat: Json, before: Json) -> None:
    """Move the column the keys go to past the cat's window, and see it ride or walk there.

    `windows` are the cat's and the one beside it, `seat` where it sat before the visit, and
    `before` how niri laid its window out then. Each date the cat gives is judged against the
    one it gave as it sat, on the shell's own clock, so no clock of the case's is compared.
    """
    first, second = windows
    left = before["tile_pos_in_workspace_view"][0]
    since = shell.mark()
    # In one command, so the keys are on the second column for as short a time as can be before
    # it moves.
    shell.as_account(
        f"niri msg action focus-window --id {second['id']} && niri msg action move-column-left"
    )
    after = moved_from(shell, first, left)
    put = layout_now(shell, second)["tile_pos_in_workspace_view"][0]
    move = after["tile_pos_in_workspace_view"][0] - left
    # Where the view comes to rest is where niri says each tile goes, so a moved column put
    # anywhere but where the first was says niri scrolled the strip too.
    assert abs(put - left) < 1, (
        f"niri put the moved column at {put}, not at {left} where the first was, so it scrolled"
        " the strip: the case's own"
    )
    assert move > 0, f"niri moved the first column {move}, not right: the case's own"
    # Its seat moves as far as its window then, which only a window that kept its width and
    # top gives.
    kept = (after["tile_size"][0], after["tile_pos_in_workspace_view"][1])
    was = (before["tile_size"][0], before["tile_pos_in_workspace_view"][1])
    assert kept == pytest.approx(was, abs=1), (
        f"niri made the first column {kept[0]} wide at {kept[1]}, not {was[0]} at {was[1]}:"
        " the case's own"
    )
    assert after.get("tile_animation") == "ColumnMove", (
        f"niri said {after.get('tile_animation')} of the column moved past, not ColumnMove:"
        " the case's own"
    )
    there = seat["x"] + move
    carried = carried_or_walked(shell, first, (seat["x"], there), since)
    cut = carried.get("cutVisit")
    # Cut by the move after the shell heard the keys go, the visit would have outlasted their
    # going, which ends it, so only a cut it knew as it sat may stand.
    assert cut is None or cut == seat.get("cutVisit"), (
        f"the column's move cut a visit the keys going before it should have ended: {carried}"
    )
    if walking(carried):
        # Walked on from where it's drawn, the walk bound for its moved seat is what shows it.
        took_the_way = walked_or_dated(carried, seat, COLUMN)
    else:
        rested = first_off_its_seat(shell, first, seat, since)
        took_the_way = rode_or_sat((carried, rested), seat, COLUMN)
        rest = rested["x"]
        assert abs(rest - there) <= 1, (
            f"the cat came to rest at {rest}, not on its seat at {there}, where the column's"
            f" move of {move} put it from {seat['x']}"
        )
    # A loaded builder may hear of every move late, which passes, so the run says which way it
    # took, where the summary of a passing run shows it.
    warnings.warn(f"the column moved past {took_the_way}", stacklevel=1)


def carried_or_walked(shell: Shell, window: Json, seats: tuple[float, float], since: int) -> Json:
    """Give the cat's first place on `window` as its column's move takes it, since the mark.

    `seats` are its seat before the move and the one the move put it on. That place is the
    first off its old seat that is no step of a walk, as a ride or a seat at once says, or the
    first step of a walk bound for its moved seat, whichever is said first. A report as the
    visit is cut, the cat not yet carried, keeps the seat it sat on, so that one is passed over.

    The visit ended mid-hop, the cat walks back to its seat (MarginCatScreen.qml's visitEnds),
    and a column's move catching that walk walks it on to the seat where niri moved it
    (Carried.caught), which no ride or seat at once says. Only a walk bound for the moved
    seat counts: a walk home over before the move, which a ride follows, is bound for the
    seat it left, and the walk the keys' rest sends to the second column, said on `window`
    until it ends, is bound for that column, so neither passes a ride off as a walk. The
    keys' rest may send the cat on before its walk ends, so no rest on `window` is waited for.
    """
    was, moved = seats
    found: list[Json] = []

    def taken(said: str) -> bool:
        at = placed(said)
        if at is None or at.get("window") != window["id"]:
            return False
        bound: bool
        if walking(at):
            bound = at["walk"].get("play") != "puppy" and abs(at["walk"]["to"] - moved) <= 1
        else:
            bound = abs(at["x"] - was) >= 1
        if bound:
            found.append(at)
        return bound

    reported_since_ask(shell, taken, since, launcher_on_niri.WAITING)
    return found[0]


def walked_or_dated(walk: Json, seat: Json, motion: tuple[str, str, str]) -> str:
    """Fail unless the cat's walk to its moved seat dates `motion` after the one `seat` did.

    The shell sends that walk as it takes the motion's word (MarginCatScreen.qml's
    takeMoved, through walkOnTo), so every step of it dates the motion.
    """
    began, _, called = motion
    dated, known = walk[began], seat.get(began)
    assert dated is not None, f"the cat walked to its moved seat, dating no {called}: {walk}"
    assert known is None or dated > known, (
        f"the cat walked to its seat, the last of {called} it heard of begun at {dated}, no later"
        f" than the one it knew as it sat, at {known}"
    )
    return f"walked to its seat as the visit ended, {called} catching its walk"


def first_off_its_seat(shell: Shell, window: Json, seat: Json, since: int) -> Json:
    """Give the cat's first place on `window` off `seat` said at rest since the mark.

    Never a step of a walk. At rest, it's drawn at its place: at once where it was put there
    at once, or as its ride ends, when it says so.
    """
    found: list[Json] = []

    def off_it(said: str) -> bool:
        at = placed(said)
        if at is None or walking(at) or at.get("window") != window["id"]:
            return False
        if abs(at["x"] - seat["x"]) < 1 or at["drawn"]["x"] != at["x"]:
            return False
        found.append(at)
        return True

    reported_since_ask(shell, off_it, since, launcher_on_niri.WAITING)
    return found[0]


def rode_or_sat(reports: tuple[Json, Json], seat: Json, motion: tuple[str, str, str]) -> str:
    """Fail unless the cat rode `motion` from its seat, or sat at once as it heard it late.

    `reports` are its first place off its seat, as it's carried, and its first at rest.
    Drawn short of its place, it rides: by a part of the way from its seat, never set off
    from elsewhere nor ahead of its window. Drawn at its place, it was put there at once,
    which only a shell that heard the motion once niri's spring was done should do. Either
    way it must date the motion later than it did as it sat, on the shell's own clock, so a
    cat that heard none, or only an older one, fails; read at rest, since the report as a ride
    sets off can come before the shell has read the rest of the layout that set it off: riding
    on niri's scroll, it dates no column's move yet (MarginCatScreen.qml's rideTo asks
    scrolling() first, and the column's word is read with each revision after). It gives
    which it took, for the run.
    """
    carried, rested = reports
    began, ago, called = motion
    rode = carried["drawn"]["x"] != carried["x"]
    went = "rode to its seat" if rode else "was put on its seat at once"
    dated, known = rested[began], seat.get(began)
    assert dated is not None, f"the cat {went}, dating no {called} at rest: {rested}"
    assert known is None or dated > known, (
        f"the cat {went}, the last of {called} it heard of begun at {dated}, no later than the"
        f" one it knew as it sat, at {known}"
    )
    if rode:
        short = (carried["x"] - carried["drawn"]["x"]) / (carried["x"] - seat["x"])
        assert 0 < short <= 1, f"drawn {short:.2f} of the way from its seat short of its place"
        return f"rode {called}, heard as it slid"
    # How far into the motion dated at rest the cat was put there, from when the report as it
    # was carried was said: a report said before the shell read the motion's word dates none,
    # or an older motion, so its own age of the motion would judge the wrong one.
    assert carried[began] is not None, (
        f"{called} carried its window and the cat was put on its seat at once, dating no"
        f" motion as it was carried: {carried}"
    )
    into = carried[began] + carried[ago] - dated
    assert into >= carried["slides"], (
        f"{called} carried its window and the cat was put on its seat at once,"
        f" {into} ms into a motion of {carried['slides']}: {carried}"
    )
    return f"sat at once, {called} heard once its spring was done"


def test_away_it_goes_over_the_gap_onto_the_top_next_door_and_walks_back(shell: Shell) -> None:
    """Gone from the keys, it leaps the gap onto the window beside its own, sits, and comes home.

    Joel, 2026-12-14: "she needs to jump over window bridges". Where the trip goes and which
    top it takes are held in Qt's engine (modules/margin-cat/tests/margin-cat-scenes.qml);
    here, that the shell hears the tile beside its own once the trip asks for every tile, since
    at rest it hears only the one it sits on, and that its walk there is planned over both
    columns: a walk to a place wholly on the other window's top, leaping on the way, never one
    over the air, and the same home again by itself, with no key.

    It's the last case, so the columns its two windows open as are the only thing it leaves.
    """
    titles = ("a column it sets off from", "a column next door")
    first, second, seat, _ = side_by_side(shell, titles)
    beside = layout_now(shell, second)
    left, wide = beside["tile_pos_in_workspace_view"][0], beside["tile_size"][0]
    ask(shell, "across")
    since = shell.mark()
    trips: list[Json] = []

    def sets_off(said: str) -> bool:
        at = placed(said)
        if at is None or not at.get("strolling") or not walking(at) or at["walk"].get("play"):
            return False
        to = at["walk"]["to"]
        if not left - 0.5 <= to <= left + wide - at["size"] + 0.5:
            return False
        trips.append(at)
        return True

    shell.reported(SITS, sets_off, since, STROLLS)
    walk = trips[0]["walk"]
    assert "leaps" in walk["beats"], f"it set off next door with no leap over the gap: {walk}"
    shell.reported(
        SITS,
        lambda said: (
            (at := placed(said)) is not None and not walking(at) and abs(at["x"] - walk["to"]) <= 1
        ),
        since,
        TRIP,
    )
    since = shell.mark()
    shell.reported(SITS, lambda said: home(placed(said), first, seat), since, TRIP)
    found, _ = reports(shell, since)
    back = [at["walk"] for at in found if walking(at)]
    assert back, f"it came back over {first} unwalked"
    assert any("leaps" in one["beats"] for one in back), (
        f"it came home from next door with no leap over the gap: {back[0]}"
    )
