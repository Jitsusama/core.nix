"""The desktop test's launcher keeps up area.

Here an arrow is held down in the launcher at 30 a second, at Joel's two scales, while about as
many sessions and people as his machine knows keep changing: 300 stand-in sessions, a few
changing each beat, and 2,000 people said anew every 0.3 s. Joel felt it (2026-11-08 19:58):
"weird lag can happen, and it just feels hacky and without polish", and one opening on his shell
made 6,933 rows, most for places nobody looked at. In each place a source nobody sees makes no
rows and the list refreshes at most four times a second; and an arrow composes the list no more
often than it refreshes, and draws no row afresh with the changes frozen. Those are counts, since
this machine draws in software on a shared builder, far slower than Joel's, so the keys' times
are said rather than held. Why a source's rows are wanted is proven in Qt's own engine, in
modules/quickshell/tests/pacing.qml. First, with the launcher shut, Joel's 113 sessions moving
their steps and turning between working and listening cost the shell no sorting until it opens;
which changes those are is proven in modules/quickshell/tests/pi-source.qml.
tests/desktop/desktop.nix runs this through pytest inside the driver (tests/lib/vm_pytest.py), and
its opening comment says what the test proves. Every test asks for the desktop, started once a run
(desktop_session.py), and leaves it as it found it.
"""

from __future__ import annotations

import json
import math
import time
from datetime import timedelta
from typing import TYPE_CHECKING, cast

import pytest
import vm_helpers
from desktop_session import LAUNCHER_OPEN, PI_PRESENCE, retry

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator

    from desktop_session import Desktop, Json

# Joel's scales.
JOELS_SCALES = ("2", "1.5")
# Where the stand-in keyboard is told what to press, and says when it did
# (tests/desktop/stand-ins/keyboard.py).
KEYBOARD = "/run/keyboard"
SAID = "/run/keyboard.log"
# An arrow held down, as niri repeats it: 30 a second.
REPEAT = 1 / 30
# How many keys a turn presses, about three seconds' worth, and how many turns, the changes
# running and frozen in turn. The VM draws in software on a builder shared with other checks,
# which slows a key to its frame by whatever else it runs; it slows both kinds of turn alike, so
# what the changes cost the keys is what's left between them.
KEYS = 90
TURNS = 4
# What a telling may make while the stand-ins are frozen: the agents daemon reads what its
# cells take of the machine each five seconds while a place shows it (holds.rs's PACE), and
# says the footprint's row and the machines' anew, two rows. A bound, not a measure: three
# places at two scales made none in a run on 14 December 2026, and the rows left out of a
# key's count as a telling's had no bound at all, so an arrow that made a row at each drawer
# it brought would have passed as told (a council, 2026-12-14).
TOLD_ROWS = 2
TOLD_EVERY = 5.0
# What the stand-ins wrote just before they froze reached the shell up to 2.5 s after, so a
# frozen turn's arrows were blamed for the rows it made: 40 of Agents' at 2 and 220 at 1.5 (a
# whole run and a diagnostic one, 2026-11-09), while the node told a watch every quarter second.
# Now it may tell a steady change up to two seconds after it was made (mycelium's PROTOCOL.md),
# so a frozen turn begins once the shell has sorted pi's sessions no more for the two together,
# 2.5 s and 2 s: a bound, not a measure, as the 2.5 s held some of the old pace. It is stretched
# on a loaded host as every wait is (vm_helpers.pace), and gives up after so many looks.
UNHEARD = 4.5
LOOKS = 10
# As many sessions as a busy day of Joel's, a few changing each beat as his do (2026-11-08: his
# openings heard Agents change 27 to 75 times in their first three seconds), and as many people
# as his People knows, said anew each round as Slack's answers say them. The node tells the
# shell of the sessions' changes no sooner than a second after its last telling (mycelium's
# PROTOCOL.md), so a turn hears a few large changes of them rather than one each beat.
SESSIONS = 300
# The most rows the agents daemon lists in one place, the rest behind a row to step into.
LISTED = 50
CHANGING = 10
BEAT = 0.3
PEOPLE = 2000
# As many sessions as Joel's on 2026-11-09, one moving its step each beat as it keeps working or
# listening, and how many such moves the node makes before a case says the shell took none.
WORKING = 113
STEPS = 20
CROWD = "/run/user/1000/crowd"
# Design.md holds a key's own work within 4 ms, and its frame within one frame of its press. Here
# the VM drawing 2880 by 1800 in software took 6.8 ms a handler at home and 35 ms in Agents at
# the median, and 0.8 to 1.8 s a key to its frame (2026-11-09), and held to twice their frozen
# times it failed on the builder alone: in Programs at 2 the middle key took 2,246 ms to its frame
# changing against 1,032 frozen, with one refresh and no row made in the turn and handlers alike
# (112.6 against 105.1 ms), and at home at 2 a stalled frozen turn's frames took 8.8 s (net and
# #2602, 2026-11-09). So the times are said, nineteen in twenty and the middle, and what the
# changes cost the keys is held by what the launcher did instead.
TAIL = 0.95
# The longest a refresh's cost lets the next wait, in ms: its pace (launcher/Pacing.js), so a
# list dear to make is made at most four times a second. This and taking no change on a key's
# path held on main too once #2495 landed, so they guard against a return rather than prove
# this change.
PACE = 250.0
# Each place an arrow is held in, and the sources it doesn't show: home names People but says
# how the sessions stand itself, Agents shows only its own, and Programs neither.
PLACES = {"home": ["agents"], "Agents": ["people"], "Programs": ["agents", "people"]}
# The rows the arrow goes down and up, as many as the launcher shows at once, so it never
# scrolls, and a row coming or going below them never leaves a key that moves nothing.
BAND = 8
# How long the last key may take to reach its frame before the test says it never did.
REACHING = timedelta(seconds=30)
# How long freezing or thawing the changes may take before the test says it couldn't.
FREEZING = timedelta(minutes=3)


@pytest.fixture(scope="module")
def keyboard(desktop: Desktop) -> Iterator[None]:
    """Start the stand-in keyboard and its repeat, and wait until the desktop reads it."""
    machine = desktop.machine
    machine.succeed(f"systemd-run --unit=keyboard {desktop.values['keyboard']}")
    machine.wait_for_file(KEYBOARD, timeout=timedelta(seconds=30))
    # Cage, which holds niri here, reads the machine's input devices and hands their keys on, so
    # it's Cage that opens the keyboard; a press before then would be lost.
    node = machine.succeed("cat /run/keyboard.device").strip()
    held = f"find /proc/$(pgrep -o -f bin/cage)/fd -lname {node} | grep -q ."
    machine.wait_until_succeeds(held, timeout=timedelta(seconds=30))
    # A held key, pressed again each repeat, from inside the machine, since the driver's own
    # commands take longer than a repeat each.
    machine.succeed(
        "cat > /tmp/hold.sh <<'EOF'\n"
        f'while read -r key; do echo "$key" > {KEYBOARD}; sleep {REPEAT:.3f}; done < /tmp/keys\n'
        "EOF"
    )
    try:
        yield
    finally:
        machine.succeed("systemctl stop keyboard")


@pytest.fixture(scope="module")
def changing(desktop: Desktop) -> Iterator[None]:
    """Keep the stand-in sessions and people changing, as user units a turn can freeze."""
    machine = desktop.machine
    machine.succeed(
        "cat > /tmp/crowd-load.sh <<'EOF'\n"
        f"i=0; while [ -e {CROWD}-going ]; do i=$((i + 1));"
        f' echo "{PEOPLE} $i" > {CROWD}.new && mv {CROWD}.new {CROWD}; sleep {BEAT}; done\n'
        "EOF"
    )
    since = desktop.mark()
    sessions = f"{desktop.values['stand_in_sessions']} {PI_PRESENCE} {SESSIONS} {CHANGING} {BEAT}"
    desktop.as_account(f"systemd-run --user --collect --quiet --unit=stand-in-sessions {sessions}")
    # As a unit of the account's own, since a loop started from su's session ends with it.
    desktop.as_account(
        f"touch {CROWD}-going && systemd-run --user --collect --quiet --unit=crowd-load"
        " sh /tmp/crowd-load.sh"
    )
    try:
        desktop.reported("crowd ", lambda rest: rest.startswith(f"{PEOPLE} "), since)
        yield
    finally:
        desktop.as_account("systemctl --user stop stand-in-sessions")
        # Quiet again, and known no more, so no later test finds the crowd.
        desktop.as_account(f"rm -f {CROWD}-going")
        desktop.as_account(f"echo '0 0' > {CROWD}.new && mv {CROWD}.new {CROWD}")


def framed(desktop: Desktop) -> Json:
    """Give how many keys the launcher has timed, and when each of the last was done and drawn."""
    return cast("Json", json.loads(desktop.as_account("qs ipc call launcher framed")))


def made(desktop: Desktop) -> tuple[Json, float, float]:
    """Give how many rows each source has made and how often the open launcher refreshed.

    With them come the machine's uptime in seconds just before it was asked and just after it
    answered, so a span between two of them holds every refresh counted between them.
    """
    said = desktop.as_account("cat /proc/uptime; qs ipc call launcher made; cat /proc/uptime")
    asked, answer, answered = said.strip().splitlines()
    return (
        cast("Json", json.loads(answer)),
        float(asked.split()[0]),
        float(answered.split()[0]),
    )


def ranked(times: list[float], share: float) -> float:
    """Give the time the share of them falls within."""
    ordered = sorted(times)
    return ordered[max(0, math.ceil(share * len(ordered)) - 1)]


def told(before: Json, after: Json, name: str) -> int:
    """Give the rows a source made between two counts with no key asking for them.

    Those are the rows made as a telling of its daemon was taken, and a cell's acts made
    ahead for it (Provider.qml's `told`): the agents daemon says the machine's footprint and
    its machines on a clock of its own, the stand-ins frozen or not, and a frozen turn in a
    fold of Agents' cells made those two rows again with no key asking (2026-12-14). They
    are left out only of what a key made: a place nobody sees making rows as it's told is
    what the unseen are held to.
    """
    return int(after["told"].get(name, 0) - before["told"].get(name, 0))


class Turns:
    """Turns of a held arrow in one place, the changes running and frozen in turn."""

    def __init__(self, desktop: Desktop, unseen: list[str]) -> None:
        """Begin with nothing timed, the changes running as the fixture started them."""
        self.desktop = desktop
        self.unseen = unseen
        self.frozen = False
        self.at = 0
        self.step = 1
        # Rows the unseen sources made while they changed, and rows the changing sources made
        # while frozen, which only the keys could have asked for, by source.
        self.unseen_made: dict[str, int] = {}
        self.keys_made: dict[str, int] = {}
        # And the rows they made while frozen as a telling was taken, which no key asked for
        # but an arrow can bring: the drawers of the rows beside it come as it asks for them.
        self.told_frozen: dict[str, int] = {}
        # The frozen turns and the seconds they took, which bound what the tellings may make.
        self.frozen_turns = 0
        self.frozen_for = 0.0
        # The last rows a source had made as the last frozen turn ended, by key, so a count
        # that should be none says which rows they were.
        self.keys_made_last: dict[str, list[str]] = {}
        self.agents_made: list[int] = []
        self.walked: dict[str, int] = {}
        # Refreshes while things changed, counted from before a turn's keys until its last key's
        # frame, and the seconds and turns they were counted over. Divided by the keys' span
        # alone, the frames still coming after it counted at home at 2 as 4.5 a second, though no
        # two refreshes began within the pace's quarter second (net, a99645168, 2026-11-09).
        self.refreshes = 0
        # The wait each refresh earned by its cost, summed (Launcher.qml's refreshesPaced).
        self.paced = 0.0
        self.window = 0.0
        self.turns = 0
        # The keys' own span, said beside it to show how far the frames run past it.
        self.pressing = 0.0
        self.keyed = 0
        self.handled: dict[bool, list[float]] = {True: [], False: []}
        self.drawn: dict[bool, list[float]] = {True: [], False: []}
        # How often the list was composed, refreshed and drew a row afresh, frozen and not.
        self.composed: dict[bool, int] = {True: 0, False: 0}
        self.refreshed: dict[bool, int] = {True: 0, False: 0}
        self.afresh: dict[bool, int] = {True: 0, False: 0}
        # How each turn went, said with a frozen turn's rows drawn afresh (went).
        self.turned: list[str] = []
        # How long each freeze took to be heard out, in seconds.
        self.settled: list[float] = []

    def freeze(self, *, frozen: bool) -> None:
        """Freeze the stand-ins where they stand, or let them change again."""
        verb = "freeze" if frozen else "thaw"
        wait = f"SYSTEMD_BUS_TIMEOUT={round(FREEZING.total_seconds())}"
        self.desktop.as_account(
            f"{wait} systemctl --user {verb} stand-in-sessions crowd-load", timeout=2 * FREEZING
        )
        self.frozen = frozen
        if frozen:
            self.settle()

    def settle(self) -> None:
        """Wait until the shell has heard the last of what the stand-ins wrote before freezing."""

        # The agents daemon hears the node on a watch of its own and serves its place a round
        # trip after, so the rows it makes are waited for beside the shell's own sortings: a
        # frozen turn in Agents made 58 rows at 2 and 42 at 1.5 in refreshes no key asked for,
        # the shell's sortings still by then (2026-12-14).
        def heard() -> tuple[int, int]:
            rows = made(self.desktop)[0]["rows"]
            return int(sorts(self.desktop)["heard"]), int(rows.get("agents", 0))

        was = heard()
        began = time.monotonic()
        for _ in range(LOOKS):
            time.sleep(UNHEARD * vm_helpers.pace(vm_helpers.busyness()))
            now = heard()
            if now == was:
                self.settled.append(round(time.monotonic() - began, 1))
                return
            was = now
        waited = round(time.monotonic() - began)
        pytest.fail(
            f"the shell went on sorting pi's sessions or making Agents' rows {waited} s after"
            " a freeze"
        )

    def keys(self, rows: int) -> list[str]:
        """Give a turn's keys, down and up the band, turning before an end a key couldn't pass."""
        rows = min(rows, BAND)
        down, up = self.desktop.row_keys()
        pressed = []
        for _ in range(KEYS):
            if not 0 <= self.at + self.step < rows:
                self.step = -self.step
            pressed.append(down if self.step > 0 else up)
            self.at += self.step
        return pressed

    # With nothing changing a row is drawn afresh only as the list scrolls to it, so why one was
    # is in where the selection stood against the band the keys keep to, and in how many rows
    # stood whole in view. Agents at 1.5 drew 12 in a frozen turn with the list composed 0 times
    # in 0 refreshes (net, c35db312, 2026-12-07), and the run said neither.
    def went(self, began: Json, afresh: int) -> str:
        """Say where a turn's selection began and ended, and which rows the list then held."""
        ended = self.desktop.showing()
        laid = cast("Json", json.loads(self.desktop.as_account("qs ipc call launcher laidOut")))
        # A pixel's leeway each end, the rounding of where Qt lays a row.
        top, foot = laid["inside"]["y"] - 1, laid["inside"]["y"] + laid["inside"]["height"] + 1
        built = [row["at"] for row in laid["rows"]]
        whole = [r["at"] for r in laid["rows"] if top <= r["band"] <= foot - laid["rowTall"]]
        spans = [f"{min(rows)} to {max(rows)}" if rows else "none" for rows in (whole, built)]
        return (
            f"{'frozen' if self.frozen else 'changing'} from row {began['current']} of "
            f"{began['count']} to row {ended['current']} of {ended['count']}, {afresh} drawn "
            f"afresh, leaving rows {spans[0]} whole in view of {spans[1]} built"
        )

    def turn(self) -> None:
        """Hold the arrow through one turn, and keep what it made and how soon it drew."""
        desktop, machine = self.desktop, self.desktop.machine
        shown = desktop.showing()
        rows, self.at = shown["count"], min(max(0, shown["current"]), BAND - 1)
        assert rows > 1, f"{shown['path']} shows {rows} rows, too few to move through"
        pressed = self.keys(rows)
        said = int(machine.succeed(f"wc -l < {SAID}").strip())
        timed = framed(desktop)["timed"]
        before, since, _ = made(desktop)
        machine.succeed(f"printf '%s\\n' {' '.join(pressed)} > /tmp/keys && sh /tmp/hold.sh")
        noted: Json = {}

        def drawn(_: bool) -> bool:
            noted.update(framed(desktop))
            return bool(noted["timed"] >= timed + KEYS)

        try:
            retry(drawn, timeout=REACHING)
        except AssertionError:
            pytest.fail(f"{timed + KEYS - noted['timed']} of {KEYS} keys never reached a frame")
        after, _, until = made(desktop)
        assert noted["timed"] == timed + KEYS, (
            f"the launcher timed {noted['timed'] - timed} keys of {KEYS} pressed"
        )
        machine.wait_until_succeeds(
            f"[ $(wc -l < {SAID}) -ge {said + KEYS} ]", timeout=timedelta(seconds=10)
        )
        downs = [
            float(line.split()[1])
            for line in machine.succeed(f"tail -n +{said + 1} {SAID}").splitlines()[:KEYS]
        ]
        times = zip(
            downs,
            noted["heard"][-KEYS:],
            noted["done"][-KEYS:],
            noted["frames"][-KEYS:],
            strict=True,
        )
        for down, heard, done, frame in times:
            self.handled[self.frozen].append(done - heard)
            self.drawn[self.frozen].append(frame - down)

        # Rows a source made in the turn, those Ctrl+]'s looks for where a row lives made aside
        # (Launcher.qml's livesMade), kept apart to say: no arrow presses Ctrl+], so a look's row
        # is one made with nobody asking.
        def walked_of(name: str) -> int:
            return int(after["walked"].get(name, 0) - before["walked"].get(name, 0))

        def rows_of(name: str) -> int:
            made_in = after["rows"].get(name, 0) - before["rows"].get(name, 0)
            return int(made_in) - walked_of(name)

        for name in ("agents", "people"):
            self.walked[name] = self.walked.get(name, 0) + walked_of(name)

        # An arrow only moves, so none of it is a key's own change to refresh at once, nor a
        # composing of the list but a refresh's, nor a row drawn afresh but for one that came.
        self.keyed += after["keyed"] - before["keyed"]
        self.composed[self.frozen] += after["composed"] - before["composed"]
        self.refreshed[self.frozen] += after["refreshes"] - before["refreshes"]
        self.afresh[self.frozen] += after["drawn"] - before["drawn"]
        self.turned.append(self.went(shown, after["drawn"] - before["drawn"]))
        if self.frozen:
            for name in ("agents", "people"):
                telling = told(before, after, name)
                self.keys_made[name] = self.keys_made.get(name, 0) + rows_of(name) - telling
                self.told_frozen[name] = self.told_frozen.get(name, 0) + telling
                self.keys_made_last[name] = list(after["lately"].get(name, []))
            self.frozen_turns += 1
            self.frozen_for += until - since
            return
        for name in self.unseen:
            self.unseen_made[name] = self.unseen_made.get(name, 0) + rows_of(name)
        self.agents_made.append(rows_of("agents"))
        self.refreshes += after["refreshes"] - before["refreshes"]
        self.paced += after["paced"] - before["paced"]
        self.window += until - since
        self.turns += 1
        self.pressing += (downs[-1] - downs[0]) / 1000 + REPEAT

    def held(self, where: str, scale: str) -> None:
        """Say how the turns went, and fail a launcher that didn't keep up."""
        at = f"in {where} at {scale}"
        rate = self.refreshes / self.window
        handled = {frozen: ranked(times, TAIL) for frozen, times in self.handled.items()}
        middle = {frozen: ranked(times, 0.5) for frozen, times in self.drawn.items()}
        print(
            f"{at}: while things changed the unseen made {self.unseen_made} rows and Agents "
            f"{self.agents_made} a turn, and while frozen the keys made {self.keys_made} and "
            f"tellings {self.told_frozen}, "
            f"and the look for where rows live {self.walked}; "
            f"{self.refreshes} refreshes in {self.window:.1f} s, {rate:.1f} a second, the keys "
            f"pressed over {self.pressing:.1f} s of it, "
            f"{self.keyed} taken on a key's path; handlers 95% within {handled[False]:.1f} ms "
            f"changing against {handled[True]:.1f} ms frozen, the slowest "
            f"{max(self.handled[False]):.1f} against {max(self.handled[True]):.1f} ms; keys to "
            f"their frames half within {middle[False]:.0f} ms changing against "
            f"{middle[True]:.0f} ms frozen, 95% within {ranked(self.drawn[False], TAIL):.0f} "
            f"against {ranked(self.drawn[True], TAIL):.0f} ms; the list composed "
            f"{self.composed[False]} times in {self.refreshed[False]} refreshes changing and "
            f"{self.composed[True]} in {self.refreshed[True]} frozen, drawing "
            f"{self.afresh[False]} and {self.afresh[True]} rows afresh; the freezes were heard "
            f"out in {self.settled} s; the turns went "
            f"{'; '.join(self.turned)}"
        )
        assert not any(self.unseen_made.values()), f"{at}, unseen, {self.unseen_made} rows made"
        assert not any(self.keys_made.values()), (
            f"{at}, arrows that only move made {self.keys_made} rows, the last of them "
            f"{self.keys_made_last}"
        )
        # One telling may be under way as a turn begins, and one more comes each TOLD_EVERY.
        told_most = TOLD_ROWS * (self.frozen_turns + math.ceil(self.frozen_for / TOLD_EVERY))
        assert all(rows <= told_most for rows in self.told_frozen.values()), (
            f"{at}, {self.frozen_turns} frozen turns of {self.frozen_for:.1f} s made "
            f"{self.told_frozen} rows as tellings were taken, past the {told_most} the "
            f"daemon's clock could bring, the last of them {self.keys_made_last}"
        )
        # Where a row lives is looked for only on Ctrl+]'s press, which no turn makes, so none
        # is: the walk that kept it for every row was made again on most openings and after each
        # change, 18,693 of People's 19,461 rows at home in Joel's morning (2026-11-09).
        assert not any(self.walked.values()), (
            f"{at}, with no Ctrl+] pressed the look for where rows live made {self.walked} rows"
        )
        assert self.keyed == 0, f"{at}, {self.keyed} refreshes were taken on a key's path"
        # The pace lets one refresh at once and each after it once the last one's wait is out,
        # three times the median of the last three costs and a quarter second at most, so a
        # turn's span holds every wait
        # but its last. A coarse timer, Qt's own, may ring up to 5% early.
        most = 1000 * self.window / 0.95 + PACE * self.turns
        assert self.paced <= most, (
            f"{at}, the list refreshed {self.refreshes} times in {self.window:.1f} s over "
            f"{self.turns} turns, earning waits of {self.paced:.0f} ms, past the {most:.0f} ms"
        )
        # A key that composed the list, or drew rows afresh with nothing changing, did the work a
        # change costs on its own path, which the times a loaded builder stretches can't tell.
        for frozen in (False, True):
            assert self.composed[frozen] <= self.refreshed[frozen], (
                f"{at}, the list was composed {self.composed[frozen]} times in "
                f"{self.refreshed[frozen]} refreshes, {'frozen' if frozen else 'changing'}"
            )
        assert self.afresh[True] == 0, (
            f"{at}, arrows with nothing changing drew {self.afresh[True]} rows afresh: the keys "
            f"keep to the first {BAND} rows, and the turns went {'; '.join(self.turned)}"
        )


def sorts(desktop: Desktop) -> Json:
    """Give how many sortings of pi's sessions the shell has made, and how many it took."""
    return cast("Json", json.loads(desktop.as_account("qs ipc call pi sorts")))


def stepped(desktop: Desktop) -> int:
    """Give the furthest step of the stand-in sessions the node holds, as their usage says it."""
    said = json.loads(desktop.as_account("mycelium --realm harbour sessions"))
    usage = "gen_ai.usage.input_tokens"
    return max(
        [
            int(one["presence"].get("usage", {}).get("last", {}).get(usage, 0))
            for one in said["Ok"]["Sessions"]
            if str(one["address"]).startswith("LD")
        ],
        default=0,
    )


def unheard(desktop: Desktop, where: str, before: dict[str, int]) -> None:
    """Hold the shell's sortings of pi's sessions at `before` as the node moves their steps on."""
    at = stepped(desktop)
    retry(lambda _: stepped(desktop) >= at + STEPS, REACHING)
    after = sorts(desktop)
    assert after == before, f"{where}, only steps moved and the shell sorted: {before} then {after}"


def test_the_shell_takes_no_change_moving_only_a_sessions_step(desktop: Desktop) -> None:
    """Sessions moving only their steps wake the shell not at all, the launcher shut or open.

    Joel's 113 sessions changed 26 times in 30 s, 21 of them only in step and usage, each
    costing his shut shell's main thread 20 to 370 ms (2026-11-09), so the shell asks the node
    for a change only as what it reads moves. Opened into Agents it once asked for all the node
    held back, 15 to 53 ms of his openings (2026-12-07), so the opening is inside what's held. It
    runs before the arrows, whose sessions turn between working and listening, which it takes.
    """
    machine = desktop.machine
    machine.wait_until_fails(desktop.in_session(LAUNCHER_OPEN), timeout=timedelta(seconds=10))
    working = f"{desktop.values['stand_in_sessions']} {PI_PRESENCE} {WORKING} 1 {BEAT} still"
    came = sorts(desktop)
    desktop.as_account(f"systemd-run --user --collect --quiet --unit=working-sessions {working}")
    try:
        # Every session is taken as it comes, before counting: all are written before the first
        # step, and the node tells of them within a second or two (mycelium's PROTOCOL.md).
        retry(lambda _: stepped(desktop) >= STEPS, REACHING)
        before = sorts(desktop)
        assert before["taken"] > came["taken"], f"the shell took no session as they came: {came}"
        unheard(desktop, "shut", before)
        desktop.as_account("qs ipc call launcher toggle")
        try:
            desktop.launcher_ready()
            desktop.down_to("Agents")
            desktop.step_in()
            desktop.launcher_until(lambda shown: len(shown["held"]) == 1)
            unheard(desktop, "opened into Agents", before)
        finally:
            desktop.close_launcher()
    finally:
        desktop.as_account("systemctl --user stop working-sessions")


# How a lens's fold is named, after how many it holds, and how many steps hold it open:
# Agents, Cells, the lens and the fold.
# A lens shows twelve cells above its fold, so a walk of twice that has passed it.
MORE = " More"
FOLD_DEPTH = 4
WALK = 24


def folded(shown: Json) -> int:
    """Give where the fold of a lens's rest stands among the rows shown, or -1 for none."""
    return next((at for at, row in enumerate(shown["rows"]) if str(row).endswith(MORE)), -1)


def onto_the_fold(desktop: Desktop) -> None:
    """Walk down a lens until its fold is selected, a row at a time.

    Each key places the lens's rows afresh, the cells moving by then, so the fold is
    walked to and never counted to: how far it stands is only known a row at a time.
    """

    def named(shown: Json) -> str:
        return str((shown["selected"] or {}).get("name", ""))

    def left(before: str) -> Callable[[Json], bool]:
        return lambda shown: named(shown) != before

    for _ in range(WALK):
        selected = named(desktop.showing())
        if selected.endswith(MORE):
            return
        desktop.next_row()
        desktop.launcher_until(left(selected))
    never = f"no fold was reached in {WALK} rows: {desktop.showing()['rows']}"
    raise AssertionError(never)


@pytest.mark.usefixtures("keyboard", "changing")
@pytest.mark.parametrize("scale", JOELS_SCALES)
@pytest.mark.parametrize("where", list(PLACES))
def test_a_held_arrow_keeps_up_while_sessions_and_people_change(
    desktop: Desktop, where: str, scale: str
) -> None:
    """An arrow held in a place keeps up while sessions and people change, the unseen unmade."""
    machine = desktop.machine
    machine.wait_until_fails(desktop.in_session(LAUNCHER_OPEN), timeout=timedelta(seconds=10))
    desktop.as_account(f"niri msg output winit scale {scale}")
    turns = Turns(desktop, PLACES[where])
    desktop.as_account("qs ipc call launcher toggle")
    try:
        desktop.launcher_ready()
        # Home draws Agents from the one summary its daemon serves, so an opening makes no row
        # of a session ahead of a step and the turns begin as soon as home stands.
        if where != "home":
            desktop.down_to(where)
            desktop.step_in()
            desktop.launcher_until(lambda shown: len(shown["held"]) == 1)
        if where == "Agents":
            # The sessions stand under Cells by how they stand, and these are moving: the
            # list that changes most. A lens shows twelve and folds the rest under one row
            # saying how many more, which steps in to the fifty rows any list holds.
            for step in ("Cells", "Moving"):
                desktop.down_to(step)
                desktop.step_in()
            # Its rows come a round trip after the step, so they're waited for, not read at
            # the frame the step lands. The fold is reached by its place, never its name,
            # which counts the cells under it and so changes as they do.
            desktop.launcher_until(
                lambda shown: shown["held"] == ["agents", "Cells", "Moving"] and folded(shown) >= 0
            )
            onto_the_fold(desktop)
            desktop.step_in()
            desktop.launcher_until(
                lambda shown: (
                    shown["held"][:3] == ["agents", "Cells", "Moving"]
                    and len(shown["held"]) == FOLD_DEPTH
                    and shown["count"] >= LISTED
                )
            )
        for at in range(TURNS):
            turns.freeze(frozen=at % 2 == 1)
            turns.turn()
    finally:
        if turns.frozen:
            turns.freeze(frozen=False)
        desktop.close_launcher()
        desktop.as_account("niri msg output winit scale 1")
    if where == "Agents":
        assert all(made > 0 for made in turns.agents_made), (
            f"Agents made {turns.agents_made} rows a turn, as if no session changed"
        )
    turns.held(where, scale)
