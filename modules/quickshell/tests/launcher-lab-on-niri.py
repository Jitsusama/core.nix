"""Time each chord's opening the one way every launcher change quotes, on niri.

A lab, not a check: modules/quickshell/checks/core.nix builds it as the `lab` of
the-launcher-opens-on-what-it-kept-on-niri, which no gate runs, and docs/testing.md's Timing the
Launcher says how its runs are taken a side at a time and read. Two labs gave chords 43 to 73 ms
and 173 to 225 ms presented (2026-11-11), for they opened different places, kept and whole, with
one shell or two sharing a builder, so neither said where chords stood. This one opens every
chord's place in turn, a round at a time, each from shut as its chord does, and prints each
opening's presented time from the ask with whether it was kept, so a run's places and rounds are
the same on both sides. Each place's line also splits its time at the shell's swap: what the
shell took to its frame, and what niri took after it to present it, since the VM's niri draws on
the CPU and once held about half its frames some 150 ms past the swap, which read as the
launcher's when only the whole was said (RTOIMQ, 2026-11-11). It fails only when an opening
never says it was presented, or the windows it opened never close. Beside it, a second test
times each step into a place from home, as Joel takes them, since a step is navigation and held
to the same 50 ms. A third holds a place open while its daemon's changes come, and prints the
line the shell says of them as it closes, since an update is held to it too: 6 of Machine's 20
on Joel's shell took longer (2026-11-11). A fourth times going into a long drawer by Ctrl+W l,
whose frame lays only the lines that show and the rest after it, and a fifth a j typed a set time
after going in, which waited on the rest of a long run while it was laid in one go.

Long because every timing shares the one shell, its walk of windows and its reading of what the
shell said, so a run's figures on both sides come from the same place, rounds and builder.
"""

from __future__ import annotations

import functools
import json
import os
import re
import statistics
import subprocess
import threading
import time
from pathlib import Path
from typing import TYPE_CHECKING, cast

import launcher_on_niri
import pytest

if TYPE_CHECKING:
    from collections.abc import Iterator

    from launcher_on_niri import Json, Shell

# Each chord's place as niri's binds ask for it (modules/niri/binds.nix), and home as the
# launcher's own chord toggles it.
PLACES = (
    "home",
    "on",
    "windows",
    "clipboard",
    "emoji",
    "spend",
    "shortcuts",
    "displays",
    "capture",
)

# How many times each place is opened in a run, unless the run says otherwise.
ROUNDS = 10

# How many windows are open as it runs, so Windows has rows to make.
WINDOWS = 4

# How long the first opening waits for the shell to say it drew the card ahead, in seconds:
# two frames or three seconds at most once home is kept, with room for a loaded builder.
PRIMED_S = 6

# How long a presented opening waits to say it's usable, in seconds: its sources wake a few a
# frame after it fills in, well inside this on a loaded builder.
USABLE_S = 3
# The lines an opening says once a key could act on it, or that none could in time.
USABLE_SAID = ("launcher: opening usable", "launcher: opening not usable")
# Said by an opening shut before it was usable, on its next tick, which can come after the next
# opening's mark, so it never answers for that one.
SHUT_FIRST = ", closed first"

# How many notices are on screen as it runs, when it times Super+N's opening ("notices").
NOTICES = 3

# The places stepped into from home, by the name home lists each by: Capture, whose step
# showed in 138 ms on Joel's shell (2026-11-11), and the two with most rows beside it.
STEPS = ("Capture", "Windows", "Emoji")

# The places held open while their daemons change, by the name home lists each by: Machine,
# whose figures change each second.
WATCHED = ("Machine",)

# How long each is held open a round, in seconds, for some twenty of Machine's changes.
WATCHING = 20.0

# How many programs are installed besides this niri's own, unless the run says otherwise as
# LAB_PROGRAMS. Here Programs' step made 3 rows new, where on Joel's shell it made 21 and showing
# them was its largest part, 18 to 48 ms (2026-11-13 and 14), so a run that times Programs
# gives it as many as his.
PROGRAMS = 0


@pytest.fixture(scope="module")
def shell() -> Iterator[Shell]:
    """Give the shell once it has kept home by itself, started once a run and never opened."""
    launcher_on_niri.installed(int(os.environ.get("LAB_PROGRAMS", str(PROGRAMS))))
    with launcher_on_niri.running() as started:
        started.unshared()
        started.launcher_until(lambda shown: shown.get("kept"))
        yield started


def openings(shell: Shell) -> list[Json]:
    """Give the last openings the launcher timed, each from its ask to its first frame."""
    return cast("list[Json]", json.loads(shell.as_account(shell.ipc("openings"))))


def latest(timed: list[Json]) -> int:
    """Give the number of the last opening timed, as only the last 20 are kept."""
    return cast("int", timed[-1].get("nth", len(timed))) if timed else 0


def opened(shell: Shell, place: str, mark: int | None = None) -> Json:
    """Open a place from shut as its chord asks, and give that opening once niri presented it.

    It's asked once the shut launcher has kept home, as Joel's openings come seconds apart.
    Given the log's mark from before the ask, it asks the shell nothing until the opening says
    whether it was usable, as the shell answers on the thread whose stall the lab times. One
    still unusable when the wait gives up is asked about while its stall is timed, so it's
    marked as such, and its stall is left out.
    """
    shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
    before = latest(openings(shell))
    if place == "notices":
        shell.take_notices()
    else:
        words = ("toggle",) if place == "home" else ("collection", place)
        shell.as_account(shell.ipc(*words))
    asked_early = False
    if mark is not None:
        giving_up = time.monotonic() + USABLE_S
        while not usable_said(shell, mark) and time.monotonic() < giving_up:
            time.sleep(launcher_on_niri.POLL)
        asked_early = not usable_said(shell, mark)
    each: list[Json] = []

    def presented(_: Json) -> bool:
        each[:] = openings(shell)
        return latest(each) > before and "presented" in each[-1]

    shell.launcher_until(presented)
    return {**each[-1], "askedEarly": True} if asked_early else each[-1]


def usable_after(shell: Shell, nth: int, mark: int) -> tuple[Json, list[str]]:
    """Give the opening numbered once it has said when it was usable, with its line.

    An opening says it once a key could act on it, which can come after it's presented; one
    shut first never says it, so the wait gives up and gives the opening as it stands. It waits
    on the shell's log, not on asking the shell, whose answering would run on the thread whose
    stall it times.
    """
    giving_up = time.monotonic() + USABLE_S
    said = usable_said(shell, mark)
    while not said and time.monotonic() < giving_up:
        time.sleep(launcher_on_niri.POLL)
        said = usable_said(shell, mark)
    each = [one for one in openings(shell) if one.get("nth") == nth]
    return (each[0] if each else {}), said[:1]


def p90(spans: list[int]) -> int:
    """Give the span nine in ten openings came within."""
    ordered = sorted(spans)
    return ordered[min(len(ordered) - 1, round(0.9 * (len(ordered) - 1)))]


def said_of(
    place: str, presented: list[int], took: list[int], stalled: list[int], left_out: int
) -> str:
    """Say a place's openings: presented, split at the shell's swap, and the longest stall.

    The longest stall is the longest the shell's thread held a key back, from the ask until
    the opening's watch ended: 800 ms from its first frame with the thread calm, or the first
    key or the closing once it was usable (launcher/Felt.js). So a fill that moves its work
    after its frame shows here, where its presented time doesn't, and a figure from before
    the watch, which ended as the opening was usable, isn't one to hold against these. Those
    left out, as still unusable when the lab asked, are the slowest, so how many is said
    beside it, lest a side losing more look the faster.
    """
    niri = [whole - shell for whole, shell in zip(presented, took, strict=True)]
    # Of how many, as one not usable in time says none and would leave the rest's median.
    stalls = (
        f"; its longest stall a median {round(statistics.median(stalled))} ms, p90 {p90(stalled)}"
        f", of {len(stalled)}"
        if stalled
        else ""
    )
    if left_out:
        stalls += f"; {left_out} left out, unusable past {USABLE_S} s"
    return (
        f"lab-place {place}: {len(presented)} presented a median "
        f"{round(statistics.median(presented))} ms, p90 {p90(presented)}; the shell's frame a "
        f"median {round(statistics.median(took))} ms, niri's after it a median "
        f"{round(statistics.median(niri))} ms, p90 {p90(niri)}{stalls}"
    )


def test_each_chord_opening_is_timed(
    shell: Shell, capsys: pytest.CaptureFixture[str], request: pytest.FixtureRequest
) -> None:
    """Open each chord's place from shut, round after round, and print each one's times.

    They're printed past pytest's capture, so the build's log holds them when it passes.
    """
    places = os.environ.get("LAB_PLACES", " ".join(PLACES)).split()
    rounds = int(os.environ.get("LAB_ROUNDS", str(ROUNDS)))
    windows = closing(shell, request)
    for nth in range(WINDOWS):
        windows.append(shell.opened(f"Lab {nth}", app="foot"))
    # Super+N opens the notices on screen, so a run timing it has some there all along.
    if "notices" in places:
        for nth in range(NOTICES):
            shell.as_account(f"notify-send --expire-time=3600000 'Lab notice {nth}' 'to open on'")
    # Opened once untimed first: a fresh niri blurs behind its first surface only as that
    # shows, which held the first opening of every run 368 to 902 ms from its ask though it was
    # drawn in 11, against 38 and 42 with the blur off (H6EDLC, 2026-11-11). Joel's niri has
    # blurred since he logged in, so his openings never pay it. Its shell's own part is his,
    # though: the first opening since the shell started took 47 and 58 ms on his laptop, 19
    # and 24 of it drawing, where later ones drew in 1 to 4 (2026-11-16 and 17). So it's
    # printed with the shell's line for it, the first's drawing beside the second's, once the
    # shell has drawn the card ahead, or after a few seconds where it doesn't, with how it did.
    primed = "unsaid"
    giving_up = time.monotonic() + PRIMED_S
    while primed == "unsaid" and time.monotonic() < giving_up:
        primed = next(
            (
                line.split("qml: ", 1)[-1]
                for line in shell.log.read_bytes().decode(errors="replace").splitlines()
                if "launcher: drawing the card ahead ended" in line
            ),
            "unsaid",
        )
        time.sleep(launcher_on_niri.POLL)
    # And once it has drawn each chord's place after home, which an opening before would cut
    # short (launcher_on_niri.warmed), so the first chord into a place is timed as he meets it.
    launcher_on_niri.warmed(shell)
    placed = next(
        line.split("qml: ", 1)[-1]
        for line in shell.log.read_bytes().decode(errors="replace").splitlines()
        if launcher_on_niri.PLACES_DRAWN_SAID in line
    )
    with capsys.disabled():
        print(f"lab-first {os.environ.get('LAB_RUN', '')} primed: {primed}; {placed}", flush=True)
    first = shell.mark()
    opening = opened(shell, "home")
    shell.close_launcher()
    shell.launcher_until(lambda shown: not shown["open"])
    second = shell.mark()
    again = opened(shell, "home")
    shell.close_launcher()
    with capsys.disabled():
        for nth, (mark, each) in enumerate(((first, opening), (second, again)), start=1):
            line = said_after(shell, mark, "opening took")[:1]
            print(
                f"lab-first {os.environ.get('LAB_RUN', '')} opening {nth}: took "
                f"{each.get('took')} ms; {line[0].split('qml: ', 1)[-1] if line else 'unsaid'}",
                flush=True,
            )
    timed: dict[str, list[int]] = {place: [] for place in places}
    # From the ask to the shell's swap of the frame at the card's size, which `presented` runs
    # on from to niri's presented frame.
    took: dict[str, list[int]] = {place: [] for place in places}
    stalled: dict[str, list[int]] = {place: [] for place in places}
    left_out = dict.fromkeys(places, 0)
    for round_ in range(rounds):
        # Each round starts one place further on, so no place always follows the same one.
        for place in places[round_ % len(places) :] + places[: round_ % len(places)]:
            mark = shell.mark()
            opening = opened(shell, place, mark)
            said = {
                "place": place,
                "round": round_,
                "presented": opening["presented"],
                "kept": bool(opening.get("kept")),
                "took": opening.get("took"),
                "niri": opening["presented"] - cast("int", opening["took"]),
                "rows": opening.get("rows"),
                "filling": opening.get("filling"),
            }
            with capsys.disabled():
                print(f"lab-opening {os.environ.get('LAB_RUN', '')} {json.dumps(said)}", flush=True)
            if opening["presented"] < 0:
                pytest.fail(f"{place}'s opening closed unpresented: {opening}")
            timed[place].append(opening["presented"])
            took[place].append(cast("int", opening["took"]))
            stalled[place].extend(stall_of(shell, opening, mark, place, capsys))
            left_out[place] += 1 if opening.get("askedEarly") else 0
            shell.close_launcher()
            shell.launcher_until(lambda shown: not shown["open"])
    for place, spans in timed.items():
        with capsys.disabled():
            print(
                os.environ.get("LAB_RUN", ""),
                said_of(place, spans, took[place], stalled[place], left_out[place]),
                flush=True,
            )


def stall_of(
    shell: Shell, opening: Json, mark: int, place: str, capsys: pytest.CaptureFixture[str]
) -> list[int]:
    """Give an opening's longest stall once it's usable, printing the line that names its parts.

    It's said once the opening is usable, which presented alone doesn't wait for, and given as
    a list of one, or none where the opening's record never said it or the shell was asked
    about it before it was usable.
    """
    usable, said = usable_after(shell, cast("int", opening["nth"]), mark)
    early = "; asked before usable, so left out" if opening.get("askedEarly") else ""
    with capsys.disabled():
        print(
            f"lab-usable {os.environ.get('LAB_RUN', '')} {place}: "
            f"{said[0].split('launcher: ', 1)[-1] if said else f'unsaid in {USABLE_S} s'}{early}",
            flush=True,
        )
    stalled = usable.get("stalled")
    return [stalled] if isinstance(stalled, int) and not early else []


def usable_said(shell: Shell, mark: int) -> list[str]:
    """Give the lines since the mark saying whether an opening still open was usable."""
    return [line for line in said_after(shell, mark, *USABLE_SAID) if SHUT_FIRST not in line]


def said_after(shell: Shell, mark: int, *wanted: str) -> list[str]:
    """Give the shell's whole log lines since the mark that hold any of the words wanted."""
    with shell.log.open("rb") as log:
        log.seek(mark)
        written = log.read().decode(errors="replace")
    # Only lines ended, as the last may be read while it's still being written.
    whole = written[: written.rfind("\n") + 1]
    return [line for line in whole.splitlines() if any(word in line for word in wanted)]


def stepped(shell: Shell, name: str) -> tuple[Json, list[str]]:
    """Open home, find the place by its name, step in, and give the step's key and lines."""
    shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
    shell.as_account(shell.ipc("toggle"))
    shell.launcher_ready()
    shell.type_in(name.lower(), selecting=name)
    before = len(json.loads(shell.as_account(shell.ipc("keysPresented"))))
    mark = shell.mark()
    shell.step_in()
    keys: list[Json] = []

    def presented(_: Json) -> bool:
        keys[:] = json.loads(shell.as_account(shell.ipc("keysPresented")))
        return len(keys) > before

    shell.launcher_until(presented)
    # The step's own line is written as its frame is drawn, before it's presented, and only
    # for a step Joel could feel (launcher/Trials.js's felt).
    return keys[-1], said_after(shell, mark, '"→ ')


def test_each_places_changes_are_timed(shell: Shell, capsys: pytest.CaptureFixture[str]) -> None:
    """Hold each watched place open a while, round after round, and print its changes' lines."""
    places = os.environ.get("LAB_WATCHED", " ".join(WATCHED)).split()
    rounds = int(os.environ.get("LAB_ROUNDS", str(ROUNDS)))
    watching = float(os.environ.get("LAB_WATCHING", str(WATCHING)))
    opened(shell, "home")
    shell.close_launcher()
    for round_ in range(rounds):
        for name in places:
            stepped(shell, name)
            mark = shell.mark()
            # Held open for the changes the place's daemon makes by itself, which nothing
            # here can hurry: the time is the lab's measure, not a wait for a state.
            time.sleep(watching)
            shell.close_launcher()
            shell.launcher_until(lambda shown: not shown["open"])
            # The shell says them as it closes (Launcher.qml's keysPresentedSaid).
            with capsys.disabled():
                for line in said_after(shell, mark, " changes in "):
                    said = line.split("qml: ", 1)[-1]
                    print(f"lab-changes {name} round {round_}: {said}", flush=True)


def test_each_step_is_timed(
    shell: Shell, capsys: pytest.CaptureFixture[str], request: pytest.FixtureRequest
) -> None:
    """Step into each place from home, round after round, and print each step's times."""
    steps = os.environ.get("LAB_STEPS", " ".join(STEPS)).split()
    rounds = int(os.environ.get("LAB_ROUNDS", str(ROUNDS)))
    windows = closing(shell, request)
    for nth in range(int(os.environ.get("LAB_WINDOWS", str(WINDOWS)))):
        windows.append(shell.opened(f"Lab {nth}", app="foot"))
    opened(shell, "home")
    shell.close_launcher()
    timed: dict[str, list[int]] = {name: [] for name in steps}
    for round_ in range(rounds):
        for name in steps[round_ % len(steps) :] + steps[: round_ % len(steps)]:
            key, lines = stepped(shell, name)
            span = round(cast("float", key["at"]) - cast("float", key["from"]))
            timed[name].append(span)
            with capsys.disabled():
                print(f"lab-step {name} round {round_}: presented {span} ms", flush=True)
                for line in lines:
                    print(f"lab-step-line {name}: {line.split('qml: ', 1)[-1]}", flush=True)
            shell.close_launcher()
            shell.launcher_until(lambda shown: not shown["open"])
    for name, spans in timed.items():
        with capsys.disabled():
            print(
                f"lab-step {name}: {len(spans)} presented a median "
                f"{round(statistics.median(spans))} ms, p90 {p90(spans)}",
                flush=True,
            )


# The row of Machine whose rows the drawer walk steps between, by its name, unless the run says
# otherwise: Memory's parts, whose drawers say kernel counts that move on every read.
DRAWN = "Memory"

# The place stepped into from home for the drawer walk, by its name, unless the run says
# otherwise (LAB_DRAWN_IN). With LAB_DRAWN empty, the walk steps between the place's own rows,
# as Programs' (with LAB_PROGRAMS), whose drawers Joel's downs waited on (2026-11-13).
DRAWN_IN = "Machine"

# A drawer's line as the shell says it once niri presented it (launcher/Presented.js), how it
# came last but for the screen it was shown on.
DRAWER_PRESENTED = re.compile(
    r'launcher: drawer for "((?:[^"\\]|\\.)*)" presented (\d+) ms from the key: (.*), ([^,;]+)'
    r"(?:; on .*)?$"
)


def closing(shell: Shell, request: pytest.FixtureRequest) -> list[Json]:
    """Give a list whose windows are closed as the test ends, however it ends.

    It's handed out before any opens, so a test that fails partway through opening still
    closes those it opened, since the shell and its niri outlive the test.
    """
    windows: list[Json] = []
    request.addfinalizer(functools.partial(closed, shell, windows))
    return windows


def closed(shell: Shell, windows: list[Json]) -> None:
    """Close the windows a test opened, once niri lists none of them, so the next hasn't them."""
    # A close niri refuses doesn't stop the others: the wait says whether its window stayed.
    refused: list[str] = []
    for window in windows:
        try:
            shell.close(window)
        except AssertionError as error:
            refused.append(str(error))
    ids = {window["id"] for window in windows}
    deadline = time.monotonic() + launcher_on_niri.WAITING.total_seconds()
    # Niri lets a window go once its foot has gone, so it's asked again a poll's length apart.
    while left := [listed for listed in shell.windows() if listed["id"] in ids]:
        if time.monotonic() >= deadline:
            failed = (
                f"{len(left)} windows never closed: {[w['title'] for w in left]!r}, "
                f"closes refused: {refused!r}"
            )
            raise AssertionError(failed)
        time.sleep(launcher_on_niri.POLL)


def walked_in(shell: Shell, place: str, within: str, request: pytest.FixtureRequest) -> list[Json]:
    """Open the launcher on the place the drawers are walked in, and give its rows with one.

    Windows open first, none unless the run says (LAB_DRAWN_WINDOWS), each titled at the
    length LAB_TITLED gives it, so Desktop's Windows names as many, as long, as Joel's Runs
    do. They're closed as the test ends, however it ends (closing).
    """
    titled = os.environ.get("LAB_TITLED", "")
    # The window's title goes to niri's spawn in single quotes (Shell.opened).
    if "'" in titled:
        refused = f"LAB_TITLED can't hold an apostrophe: {titled!r}"
        raise ValueError(refused)
    windows = closing(shell, request)
    for nth in range(int(os.environ.get("LAB_DRAWN_WINDOWS", "0"))):
        # Named apart from the other tests' Lab windows, should one outlive its test.
        windows.append(shell.opened(f"Drawn {nth} {titled}".strip(), app="foot"))
    opened(shell, "home")
    shell.close_launcher()
    stepped(shell, place)
    if within != place:
        shell.down_to(within)
        shell.step_in()
    shell.normal()
    # Its own rows, each with a drawer, not the acts that follow them, as Copy, which have none.
    things = cast("list[Json]", shell.showing()["things"])
    drawn = [thing for thing in things if not str(thing["is"]).startswith("return:")]
    # This Window, which leads Desktop while a window is open, has no drawer, so the walk
    # starts on the row below it.
    if drawn and str(drawn[0]["is"]).startswith("windows:this"):
        shell.send_chars("j")
        shell.launcher_until(lambda shown: bool((shown["drawer"] or {}).get("shown")))
        return drawn[1:]
    return drawn


def drawer_said(shell: Shell, mark: int) -> re.Match[str] | None:
    """Give the first drawer said presented since the mark, waiting a while for niri's frame."""
    deadline = time.monotonic() + 5
    while time.monotonic() < deadline:
        for line in said_after(shell, mark, "drawer for "):
            found = DRAWER_PRESENTED.search(line)
            if found:
                return found
        time.sleep(launcher_on_niri.POLL)
    return None


def test_each_drawer_is_timed(
    shell: Shell, capsys: pytest.CaptureFixture[str], request: pytest.FixtureRequest
) -> None:
    """Walk a place's rows by letter, down and up, and print each drawer's line.

    The place is a row of Machine's unless the run names another (LAB_DRAWN_IN, LAB_DRAWN), and
    each line splits the drawer's time as the shell said it.

    A drawer served apart once came a round trip after its row, the row before's out meanwhile
    and never timed (VKCF3Z, 2026-11-12, bcbe9a24). So each key's drawer is said from the key,
    with how it came, and whether the drawer seen first once the selection moved was another
    row's: on both sides, as the frame before a drawer follows shows the last one on either.
    """
    place = os.environ.get("LAB_DRAWN_IN", DRAWN_IN)
    within = os.environ.get("LAB_DRAWN", DRAWN) or place
    rounds = int(os.environ.get("LAB_ROUNDS", str(ROUNDS)))
    drawn = walked_in(shell, place, within, request)
    walk = "j" * (len(drawn) - 1) + "k" * (len(drawn) - 1)
    timed: list[int] = []
    others = unsaid = 0
    came: dict[str, int] = {}
    for round_ in range(rounds):
        for letter in walk:
            was = (shell.showing()["selected"] or {}).get("name")
            mark = shell.mark()
            shell.send_chars(letter)
            first: list[object] = []

            def reached(shown: Json, was: object = was, first: list[object] = first) -> bool:
                selected = (shown["selected"] or {}).get("name")
                drawer = shown["drawer"] or {}
                if selected != was and not first:
                    first.append(drawer.get("title") if drawer.get("shown") else None)
                return (
                    selected != was
                    and bool(drawer.get("shown"))
                    and (drawer.get("title") == selected)
                )

            shell.launcher_until(reached)
            name = (shell.showing()["selected"] or {}).get("name")
            other = first[0] not in {None, name}
            others += other
            found = drawer_said(shell, mark)
            if found is None:
                unsaid += 1
                # What the shell said of the drawer since the key, so one never said is read.
                with capsys.disabled():
                    for line in said_after(shell, mark, "drawer"):
                        print(f"lab-drawer-unsaid {line.split('qml: ', 1)[-1]}", flush=True)
            else:
                timed.append(int(found.group(2)))
                came[found.group(4)] = came.get(found.group(4), 0) + 1
            # Its time with where it went, as the shell split it, and how it came.
            spent = f"{found.group(2)} ms ({found.group(3)}), {found.group(4)}" if found else ""
            with capsys.disabled():
                # What its making spent, as the shell split it: the drawer's own line, not
                # the key's, which says "j" took as a slow key.
                for line in said_after(shell, mark, '" took '):
                    if "launcher: drawer for " not in line:
                        continue
                    print(f"lab-drawer-took {line.split('qml: ', 1)[-1]}", flush=True)
                print(
                    f"lab-drawer {within} round {round_}: {name}, "
                    f"{spent or 'never said'}"
                    f"{', first showing ' + repr(first[0]) if other else ''}",
                    flush=True,
                )
    shell.close_launcher()
    shell.launcher_until(lambda shown: not shown["open"])
    with capsys.disabled():
        print(
            f"lab-drawer {within}: {len(timed)} presented a median "
            f"{round(statistics.median(timed)) if timed else 0} ms, "
            f"p90 {p90(timed) if timed else 0}; {unsaid} never said; {others} showed another "
            f"row's drawer first; came {json.dumps(came)}",
            flush=True,
        )


# The place and row whose drawer the keys go into, unless the run says otherwise (LAB_INTO_IN,
# LAB_INTO): Desktop's Emoji, whose 1,833 lines laid first took a median 558 ms (2026-11-19).
INTO_IN = "Desktop"
INTO = "Emoji"

# The keys going into a drawer as the shell says them once niri presented their frame, with the
# page they went into (launcher/Presented.js's intoSaid).
INTO_PRESENTED = re.compile(
    r'launcher: into the drawer for "(?:[^"\\]|\\.)*"(?: on "(?:[^"\\]|\\.)*")? presented (\d+) ms'
    r" from the key"
    r"(?:, (\d+) to the shell's swap)?, (\d+) lines? laid"
)


def test_going_into_a_drawer_is_timed(
    shell: Shell, capsys: pytest.CaptureFixture[str], request: pytest.FixtureRequest
) -> None:
    """Go into a row's drawer by Ctrl+W l and out by Ctrl+W h, and print each going in's time.

    The row is Desktop's Emoji unless the run names another place and row (LAB_INTO_IN,
    LAB_INTO), with LAB_DRAWN_WINDOWS windows open first, and each line says how many of the
    drawer's lines its frame laid.
    """
    place = os.environ.get("LAB_INTO_IN", INTO_IN)
    into = os.environ.get("LAB_INTO", INTO)
    rounds = int(os.environ.get("LAB_ROUNDS", str(ROUNDS)))
    walked_in(shell, place, place, request)
    shell.down_to(into)
    shell.launcher_until(lambda shown: (shown["drawer"] or {}).get("title") == into)
    timed: list[int] = []
    swapped: list[int] = []
    for round_ in range(rounds):
        mark = shell.mark()
        # Ctrl+W then l in one batch, as he types it, so the chord never waits on its second.
        shell.as_account("wtype -M ctrl -k w -m ctrl -k l")
        found = None
        deadline = time.monotonic() + launcher_on_niri.WAITING.total_seconds()
        # The line is written once niri presents the frame, so it's read again a poll apart.
        while found is None and time.monotonic() < deadline:
            found = next(
                (
                    match
                    for line in said_after(shell, mark, "into the drawer for ")
                    if (match := INTO_PRESENTED.search(line))
                ),
                None,
            )
            time.sleep(launcher_on_niri.POLL)
        if found is None:
            failed = f"going into {into}'s drawer was never said presented, round {round_}"
            raise AssertionError(failed)
        timed.append(int(found.group(1)))
        if found.group(2) is not None:
            swapped.append(int(found.group(2)))
        swap = f"{found.group(2)} to the shell's swap" if found.group(2) else "no swap kept"
        with capsys.disabled():
            print(
                f"lab-into {into} round {round_}: {found.group(1)} ms, "
                f"{swap}, {found.group(3)} lines laid first",
                flush=True,
            )
        shell.as_account("wtype -M ctrl -k w -m ctrl -k h")
        shell.launcher_until(lambda shown: not (shown["drawer"] or {}).get("keys"))
    shell.close_launcher()
    shell.launcher_until(lambda shown: not shown["open"])
    with capsys.disabled():
        print(
            f"lab-into {into}: {len(timed)} presented a median "
            f"{round(statistics.median(timed)) if timed else '?'} ms, "
            f"p90 {p90(timed) if timed else '?'}; the shell's to its swap, "
            f"of the {len(swapped)} that kept one, a median "
            f"{round(statistics.median(swapped)) if swapped else '?'} ms, "
            f"p90 {p90(swapped) if swapped else '?'}",
            flush=True,
        )


# How long after Ctrl+W l each round types j, in ms, unless the run says otherwise (LAB_INTO_AFTER),
# a round each in turn: from with the chord, ahead of the drawer's first frame, to well past it,
# where the rest of a long run was laid in one go of a few hundred ms (2026-11-19).
INTO_AFTER = (0, 40, 80, 120, 160, 240, 320, 480)

# A key in a drawer as the shell says it once niri presented its frame (launcher/Presented.js's
# keyInSaid), j being `next`.
KEY_IN_PRESENTED = re.compile(
    r'launcher: next in the drawer for "(?:[^"\\]|\\.)*" presented (\d+) ms from the key'
    r"(?:, (\d+) to the shell's swap)?, (\d+) from going in"
)


def key_in_presented(shell: Shell, mark: int) -> re.Match[str] | None:
    """Give the line the shell said of j in the drawer since the mark, once it's said."""
    found = None
    deadline = time.monotonic() + launcher_on_niri.WAITING.total_seconds()
    # The line is written once niri presents the frame, so it's read again a poll apart.
    while found is None and time.monotonic() < deadline:
        found = next(
            (
                match
                for line in said_after(shell, mark, " in the drawer for ")
                if (match := KEY_IN_PRESENTED.search(line))
            ),
            None,
        )
        time.sleep(launcher_on_niri.POLL)
    return found


def test_a_key_after_going_into_a_drawer_is_timed(
    shell: Shell, capsys: pytest.CaptureFixture[str], request: pytest.FixtureRequest
) -> None:
    """Go into a row's drawer by Ctrl+W l, type j a set time after, and print j's time.

    The row and windows are the going-in case's. j is typed in the chord's own wtype, a sleep
    after it (LAB_INTO_AFTER), since a typed key has no press time and one queued behind the
    drawer's lay is heard only after it: its time to its frame is the shell's from going in,
    less the sleep, which is how long the rest of a long run's lay kept it waiting.
    """
    place = os.environ.get("LAB_INTO_IN", INTO_IN)
    into = os.environ.get("LAB_INTO", INTO)
    afters = [int(ms) for ms in os.environ.get("LAB_INTO_AFTER", "").split(",") if ms] or list(
        INTO_AFTER
    )
    rounds = int(os.environ.get("LAB_ROUNDS", str(ROUNDS)))
    walked_in(shell, place, place, request)
    shell.down_to(into)
    shell.launcher_until(lambda shown: (shown["drawer"] or {}).get("title") == into)
    timed: list[int] = []
    swapped: list[int] = []
    for round_ in range(rounds):
        after = afters[round_ % len(afters)]
        mark = shell.mark()
        # wtype refuses a sleep of none, so j then follows the chord bare.
        sleep = f"-s {after} " if after > 0 else ""
        shell.as_account(f"wtype -M ctrl -k w -m ctrl -k l {sleep}-k j")
        found = key_in_presented(shell, mark)
        if found is None:
            failed = f"j {after} ms into {into}'s drawer was never said presented, round {round_}"
            raise AssertionError(failed)
        took = int(found.group(3)) - after
        timed.append(took)
        # The shell's own share, from when it heard j to its swap, apart from niri's.
        swap = f", {found.group(2)} to the shell's swap" if found.group(2) else ""
        if found.group(2):
            swapped.append(int(found.group(2)))
        with capsys.disabled():
            print(
                f"lab-key-in {into} round {round_}: j {after} ms after going in took {took} ms "
                f"to its frame, {found.group(3)} from going in; from j heard, "
                f"{found.group(1)} to its frame{swap}",
                flush=True,
            )
        shell.as_account("wtype -M ctrl -k w -m ctrl -k h")
        shell.launcher_until(lambda shown: not (shown["drawer"] or {}).get("keys"))
    shell.close_launcher()
    shell.launcher_until(lambda shown: not shown["open"])
    with capsys.disabled():
        print(
            f"lab-key-in {into}: {len(timed)} keys took a median "
            f"{round(statistics.median(timed)) if timed else '?'} ms to their frames, "
            f"p90 {p90(timed) if timed else '?'}, the slowest {max(timed) if timed else '?'}; "
            f"the shell's from j heard to its swap, of the {len(swapped)} that kept one, a "
            f"median {round(statistics.median(swapped)) if swapped else '?'} ms, "
            f"p90 {p90(swapped) if swapped else '?'}",
            flush=True,
        )


def test_a_chord_through_a_restart(shell: Shell, capsys: pytest.CaptureFixture[str]) -> None:
    """Restart the shell as a switch does, say a toggle a while after its stop, and print it.

    Each round's chord is said by launcher-say the given seconds after the old shell is told
    to stop, as Joel's Super+Space may come at any moment of a switch, and the round says how
    launcher-say ended, whether the launcher opened for the chord and how long after it, and
    when the new shell answered. The socket goes first, as the unit's ExecStop takes it
    (modules/quickshell/home.nix), unless LAB_UNLINK is 0, as before it did.
    """
    spaced = os.environ.get("LAB_OFFSETS", "0 0.1 0.2 0.4 0.8 1.2 1.6 2 3 5")
    unlinks = os.environ.get("LAB_UNLINK", "1") == "1"
    # How long a round waits once the new shell has kept home for the chord's
    # opening, before it says the chord was lost.
    kept_long_enough = 3
    for offset in [float(each) for each in spaced.split()]:
        shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
        if shell.process is None:
            pytest.fail("the lab's shell isn't running")
        heard: dict[str, object] = {}
        stopping = time.monotonic()

        def chorded(heard: dict[str, object] = heard) -> None:
            heard["at"] = time.monotonic()
            said = subprocess.run(
                [os.environ["LAUNCHER_SAY"], "toggle"], capture_output=True, check=False
            )
            heard["path"] = f"launcher-say exited {said.returncode}"

        chord = threading.Timer(offset, chorded)
        chord.start()
        if unlinks:
            (Path(os.environ["XDG_RUNTIME_DIR"]) / "launcher.sock").unlink(missing_ok=True)
        shell.process.terminate()
        shell.process.wait(timeout=10)
        stopped = time.monotonic()
        given = os.environ.get("QS_GIVEN", "").split()
        with shell.log.open("ab") as log:
            shell.process = subprocess.Popen(
                ["qs", "-p", str(shell.folder), *given],
                stdout=log,
                stderr=subprocess.STDOUT,
            )
        answering = opened_at = kept = None
        deadline = time.monotonic() + 30
        while time.monotonic() < deadline:
            status, said = shell.execute(shell.ipc("showing"))
            now = time.monotonic()
            if status == 0:
                shown = json.loads(said)
                answering = answering or now
                opened_at = opened_at or (now if shown["open"] else None)
                kept = kept or (now if shown.get("kept") else None)
            if opened_at is not None or (kept is not None and now - kept > kept_long_enough):
                break
            time.sleep(launcher_on_niri.POLL)
        chord.join()

        def since(moment: float | None, start: float) -> str:
            return "never" if moment is None else f"{round((moment - start) * 1000)} ms"

        chord_at = cast("float", heard["at"])
        timed = openings(shell) if opened_at is not None else []
        with capsys.disabled():
            print(
                f"lab-restart chord {offset} s after the stop began: {heard['path']}; "
                f"stopped in {since(stopped, stopping)}; answering {since(answering, stopped)} "
                f"and kept {since(kept, stopped)} after; opened {since(opened_at, chord_at)} "
                f"after the chord, presented {timed[-1].get('presented') if timed else 'never'}",
                flush=True,
            )
        if opened_at is not None:
            shell.close_launcher()
            shell.launcher_until(lambda shown: not shown["open"])
