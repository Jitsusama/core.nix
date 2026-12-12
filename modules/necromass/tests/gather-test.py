"""Run necromass-gather over machines made up as the harness leaves them, for checks.nix.

Each case makes the folders a machine another made keeps, pi's logs and the harness's
records, presences and park marks, has node-stand-in.sh answer for the node and run what a
machine is asked in that machine's folder, runs the gatherer as built, and reads the humus
`necromass write` filed for it and what the gatherer answered. Long because every case
shares the one made-up realm and the makers of its machines, which a split would copy into
each part.

usage: gather-test.py NECROMASS-GATHER NECROMASS NODE-STAND-IN.SH
"""

from __future__ import annotations

import base64
import contextlib
import fcntl
import hashlib
import json
import os
import resource
import select
import shutil
import signal
import socket
import stat
import subprocess
import sys
import tempfile
import time
from compression import zstd
from dataclasses import dataclass
from datetime import UTC, datetime
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Iterator, Mapping
    from typing import Any

USAGE = 64
# How a pass that lets a machine go ends where it would take a line with it.
OWED = 75
# How wide a help's lines may run, in cells, for a program that isn't on the terminal kit.
WIDEST = 60
# The machine that made the others, and gathers from them.
MAKER = "a-maker"
QUEST = "QEST-20261212-UY6BTB"
# When an ended log was last written: two hours before the run, past the ten minutes a log
# takes to settle and within the day one nothing vouches for must be quiet.
ENDED = float(int(time.time()) - 7200)
# When a log nothing vouches for was last written, to have ended: two days before the run.
LONG_QUIET = ENDED - 2 * 86400
# How long a step that waits on the gatherer may take, on a host as busy as a builder gets.
LONG = 300.0
# The most logs the gatherer takes of one machine's listing, and of its words on one line.
LISTED_AT_MOST = 20_000
SAID_AT_MOST = 400
# What the gatherer is given to run in while a machine sends it a line that would swell,
# and what that line would swell to: twice it.
ROOM = 1 << 30
# A log a machine lists that is larger than what the gatherer is then given to run in, so
# one line holding it whole couldn't be held.
LARGE = 600 << 20
TIGHT = 512 << 20
# A settle short enough to wait out, in the minutes the gatherer takes one in, and how long
# the watch then waits before its pass: the settle, and as much again for the two clocks.
SETTLE = 0.02
SETTLED = 2 * SETTLE * 60
# How much a gatherer may write to one file while a machine's run complains at length, and
# how long that complaint is: four times it.
SMALL = 256 << 10
# How many passes an end, or a log necromass dies of, is given.
TRIES = 3
# A wait short enough to sit out, for the watch's own paces.
SOON = 0.05
# The most bytes the node carries as one run's command, its words joined by spaces, and how
# hard the gatherer packs a line it lays back.
RUN_AT_MOST = 8192
PACKED = 19
# What a machine says whose fence lets a run read none of its session logs.
HIDDEN = "it lets this run read none of its session logs"
# A line as it is laid back, packed: the smallest there is, `{}`.
BARE = "KLUv/SACEQAAe30="
# And one that unpacks whole, to nothing at all.
EMPTY = "KLUv/SAAAQAA"
# What has a shell run a command with no room to write a file in, and told so rather than
# ended by it, as a full disk tells a write.
FULL = 'trap "" XFSZ; ulimit -f 0; exec "$@"'


def session(number: int) -> str:
    """Name a session as pi does, by a number of the test's."""
    return f"01a24279-75d8-7289-8f1f-{number:012x}"


def named(number: int) -> str:
    """Name a session's log as pi does: when it began, then its id."""
    return f"2026-11-29T19-50-00-000Z_{session(number)}.jsonl"


def stamp(at: float) -> str:
    """Write a moment as the harness does."""
    return datetime.fromtimestamp(at, UTC).isoformat().replace("+00:00", "Z")


def swelling(to: int) -> str:
    """Give one line a machine might send that swells to so many bytes of nothing."""
    packer = zstd.ZstdCompressor()
    packed = [packer.compress(bytes(1 << 20)) for _ in range(to >> 20)]
    return base64.b64encode(b"".join([*packed, packer.flush()])).decode()


def days_of(humus: Path) -> dict[str, str]:
    """Give each file a humus holds as it reads, by its place there."""
    files = sorted(path for path in humus.rglob("*") if path.is_file())
    return {str(path.relative_to(humus)): path.read_text() for path in files}


def limited(realm: Realm, room: int, of: int = resource.RLIMIT_AS) -> Answered:
    """Gather once from far-one with only so much of something, and give what was done.

    Of room to run in, unless it is of another of the limits a process is held to.
    """
    soft, hard = resource.getrlimit(of)
    resource.setrlimit(of, (room, hard))
    try:
        return realm.gather()["far-one"]
    finally:
        resource.setrlimit(of, (soft, hard))


@dataclass
class Said:
    """What a watch says, read as it comes and never waited on past `LONG`.

    Read from the pipe itself, by its number, so a line that came with the one before is
    never left in a buffer nothing waits on.
    """

    pipe: int
    unread: bytes = b""

    def line_with(self, *words: str) -> str:
        """Read on until a line holds any of these words, and give that line."""
        until = time.monotonic() + LONG
        while True:
            line, ended, rest = self.unread.partition(b"\n")
            if ended:
                self.unread = rest
                if any(some in line.decode() for some in words):
                    return line.decode()
                continue
            left = max(until - time.monotonic(), 0.0)
            ready, _, _ = select.select([self.pipe], [], [], left)
            more = os.read(self.pipe, 1 << 16) if ready else b""
            assert more, f"nothing was said of `{words}` before it stopped, or in time"
            self.unread += more

    def rest(self) -> str:
        """Give all that is left to read once whatever said it has ended."""
        while more := os.read(self.pipe, 1 << 16):
            self.unread += more
        return self.unread.decode()


def spoken(at: float, text: str) -> str:
    """Make a turn that ended on its own words, as a log holds one."""
    usage = {"cost": {"total": 0.25}}
    said = {"role": "assistant", "content": [{"type": "text", "text": text}], "usage": usage}
    turn = {"type": "message", "id": "a1", "parentId": None, "timestamp": stamp(at)}
    return json.dumps(turn | {"message": said | {"stopReason": "stop"}})


@dataclass
class Far:
    """A machine another made: its login's folder, as the stand-in runs things in it."""

    name: str
    home: Path

    @property
    def sessions(self) -> Path:
        """Give where its pi keeps its logs."""
        return self.home / ".pi/agent/sessions"

    def log(
        self,
        number: int,
        *,
        written: float = ENDED,
        turns: int = 1,
        carries_on: int | None = None,
        folder: str = "",
    ) -> Path:
        """Write a session's log of so many turns, last written when `written` says.

        One that `carries_on` another names it as its parent, and began a minute after the
        other's last write, as a rebuild's does.
        """
        path = self.sessions / folder / named(number)
        path.parent.mkdir(parents=True, exist_ok=True)
        header = {"type": "session", "version": 3, "id": session(number), "cwd": "/a/tree"}
        header["timestamp"] = stamp(written - 600)
        if carries_on is not None:
            header["timestamp"] = stamp(written + 60)
            header["parentSession"] = f"/elsewhere/sessions/{named(carries_on)}"
        # pi writes each entry with no space in it but a value's own.
        opening = json.dumps(header, separators=(",", ":"))
        lines = [opening, *(spoken(written - 60, f"turn {n}") for n in range(turns))]
        path.write_text("".join(line + "\n" for line in lines))
        os.utime(path, (written, written))
        return path

    def keep(self, folder: str, number: int, held: Mapping[str, object] | None = None) -> None:
        """Write one of the harness's files about a session under this machine's state.

        Under a further realm's part of it where the folder is named beneath one.
        """
        path = self.home / ".local/state/pi/agentic-harness.pi" / folder / f"{session(number)}.json"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(held or {}))

    def closed(
        self, number: int, reason: str = "quit", at: float = ENDED + 5, under: str = ""
    ) -> None:
        """Have the harness's record say a session closed, for this reason, since its log."""
        closing = {"quest": QUEST, "closedAt": stamp(at), "endReason": reason}
        self.keep(f"{under}quest-workflow/sessions", number, closing)

    def says(self, what: str, *lines: str, once: bool = False) -> None:
        """Have this machine answer `what` with these lines, whatever it is asked.

        Said `once`, it answers so the next time alone, and as itself after.
        """
        answer = self.home / f"{what}.{'once' if once else 'says'}"
        answer.write_text("".join(line + "\n" for line in lines))

    def humus(self) -> dict[str, str]:
        """Give each file of this machine's own humus as it reads, by its place there."""
        return days_of(self.home / ".local/state/humus")


@dataclass
class Answered:
    """What a pass answered of one machine: whether it was reached, and each log's fate."""

    reached: bool
    why: str | None
    logs: list[dict[str, str]]


@dataclass
class Realm:
    """The machines a node knows, the sessions it lists, and the gatherer run over them."""

    gatherer: str
    necromass: str
    node: str
    root: Path
    # What writes a line whatever the gatherer is given to run for it.
    writes: str = ""
    # Where a machine's login finds its programs, which is where the test does unless said.
    path: str = os.environ["PATH"]

    def __post_init__(self) -> None:
        """Start with no machine and no session running."""
        self.writes = self.necromass
        (self.root / "machines.json").write_text(json.dumps({"Ok": {"Machines": []}}))
        self.running()

    def machine(self, name: str, made_by: str = MAKER, *, reached: bool = True) -> Far:
        """Add a machine to those the node knows, made by this one unless said otherwise."""
        known = json.loads((self.root / "machines.json").read_text())
        known["Ok"]["Machines"].append({"name": name, "made_by": made_by, "state": "ready"})
        (self.root / "machines.json").write_text(json.dumps(known))
        far = Far(name, self.root / "far" / name)
        if reached:
            far.sessions.mkdir(parents=True)
        return far

    def running(self, *on: tuple[int, str]) -> None:
        """Have the node list these sessions as running, each on its machine, and no others."""
        rows = [{"id": session(number), "machine": where, "state": "idle"} for number, where in on]
        # One the node has seen end is listed still, and runs nowhere.
        rows.append({"id": session(0xE), "machine": MAKER, "state": "ended"})
        (self.root / "sessions.json").write_text(json.dumps({"Ok": {"Sessions": rows}}))

    def lets_go(self, name: str) -> None:
        """Have the node name a machine no longer."""
        known = json.loads((self.root / "machines.json").read_text())
        known["Ok"]["Machines"] = [one for one in known["Ok"]["Machines"] if one["name"] != name]
        (self.root / "machines.json").write_text(json.dumps(known))

    def fails_on(self, said: Mapping[int, str]) -> None:
        """Have necromass fail on the log of each session numbered here, saying its words.

        One whose words are `killed` dies of a signal instead, saying nothing.
        """
        arms = [
            f"*{session(number)}*) "
            + ("kill -9 $$" if words == "killed" else f"printf '{words}\\n' >&2; exit 1")
            + " ;;"
            for number, words in said.items()
        ]
        failing = self.root / "necromass-failing"
        script = ["#!/bin/sh", 'case "$2" in', *arms, "esac", f'exec {self.writes} "$@"']
        # Put in place whole, since a watch may be running the one before it.
        beside = failing.with_name("necromass-failing-next")
        beside.write_text("".join(line + "\n" for line in script))
        beside.chmod(beside.stat().st_mode | stat.S_IXUSR)
        beside.replace(failing)
        self.necromass = str(failing)

    def asked(self, *words: str) -> list[str]:
        """Give the gatherer's command line, with every place the test's own."""
        places = {"humus": "humus", "state": "kept", "sessions": "own-sessions"}
        told = [f"--{name}={self.root / folder}" for name, folder in places.items()]
        told += [f"--made-by={MAKER}", f"--mycelium={self.node}", f"--necromass={self.necromass}"]
        return [self.gatherer, *words, *told]

    @property
    def around(self) -> dict[str, str]:
        """Give what the gatherer and the stand-in find around them."""
        return {
            "TZ": "UTC",
            "HOME": str(self.root),
            "STAND_IN": str(self.root),
            "PATH": self.path,
        }

    def run(self, *words: str) -> subprocess.CompletedProcess[str]:
        """Run the gatherer once."""
        return subprocess.run(
            self.asked(*words),
            capture_output=True,
            text=True,
            check=False,
            env=self.around,
            cwd=self.root,
            timeout=LONG,
        )

    def gather(self, *words: str) -> dict[str, Answered]:
        """Gather once, and give what was done with each machine, by its name."""
        ran = self.run("once", "--json", *words)
        assert ran.returncode == 0, ran.stderr
        answer = json.loads(ran.stdout)
        assert answer["schema"] == "necromass.gathered/1", answer
        return {
            one["machine"]: Answered(one["reached"], one["why"], one["logs"])
            for one in answer["machines"]
        }

    def became(self, *words: str) -> dict[tuple[str, str], str]:
        """Gather once, and give what became of each log, by its machine and session."""
        machines = self.gather(*words)
        return {
            (name, log["session"]): log["did"] for name, one in machines.items() for log in one.logs
        }

    def humus(self, machine: str) -> list[dict[str, object]]:
        """Every line in a machine's part of the humus, oldest day first."""
        days = days_of(self.root / "humus" / machine)
        return [json.loads(line) for day in days.values() for line in day.splitlines()]

    def stands_in(self, line: Mapping[str, object], day: str) -> None:
        """Have a stand-in write this line for every log, in place of necromass.

        It files the line under the machine it names, as necromass does, and answers as it
        does, so a case can hold a line to a length the real one would never write.
        """
        into = self.root / "humus" / str(line["machine"]) / day
        written = {"schema": "necromass.written/1", "into": str(into), "line": line}
        (self.root / "line").write_text(json.dumps(line, ensure_ascii=True) + "\n")
        (self.root / "written").write_text(json.dumps(written, ensure_ascii=True) + "\n")
        script = self.root / "necromass-stand-in"
        files = [f"mkdir -p {into.parent}", f"cat {self.root}/line >> {into}"]
        files += [f"cat {self.root}/written"]
        script.write_text("".join(f"{said}\n" for said in [f"#!{shutil.which('sh')}", *files]))
        script.chmod(0o755)
        self.necromass = str(script)

    def asked_of(self, machine: str) -> list[str]:
        """Give what was asked of a machine, in order."""
        ran = self.root / "ran"
        lines = ran.read_text().splitlines() if ran.exists() else []
        return [line.split(" ", 1)[1] for line in lines if line.startswith(f"{machine} ")]


def an_ended_cell_leaves_its_line_under_its_machines_name(realm: Realm) -> None:
    far = realm.machine("far-one")
    log = far.log(1, turns=3)
    far.closed(1)
    far.keep("mesh-workflow/presence", 1, {"session": session(1), "addresses": ["B8F3A2"]})
    # A log pi kept a folder down is a log too.
    far.log(2, written=LONG_QUIET, folder="--a-tree--")
    # What a gatherer that was stopped mid-pass left of a log it fetched, what one still
    # going has, held under its lock, and what one made this moment and has yet to lock.
    for whose in ("left", "held", "made"):
        scratch = realm.root / f"kept/necromass-gather-{whose}"
        (scratch / "sessions/brought").mkdir(parents=True)
        if whose != "made":
            os.utime(scratch, (ENDED, ENDED))
    going = os.open(realm.root / "kept/necromass-gather-held", os.O_RDONLY)
    fcntl.flock(going, fcntl.LOCK_EX)
    became = realm.became()
    os.close(going)
    assert became == {("far-one", session(1)): "wrote", ("far-one", session(2)): "wrote"}
    lines = {line["session"]: line for line in realm.humus("far-one")}
    line = lines[session(1)]
    told = {name: line[name] for name in ("machine", "cell", "hypha", "how", "turns", "log")}
    assert told == {
        "machine": "far-one",
        "cell": "B8F3A2",
        "hypha": QUEST,
        "how": "ended by tending",
        "turns": 3,
        # Where it lies on its own machine, since it was fetched only to be read.
        "log": str(log),
    }
    assert (line["log_bytes"], line["ended"]) == (
        log.stat().st_size,
        stamp(ENDED + 5)[:19] + "+00:00",
    )
    # One nothing of the harness's vouches for ended once its log was quiet a day.
    unkept = lines[session(2)]
    assert str(unkept["end_reason"]).startswith("no record: "), unkept
    assert str(unkept["log"]).endswith(f"/--a-tree--/{named(2)}"), unkept
    # Nothing fetched is kept, what the stopped gatherer left is gone with it, and nothing is
    # filed under this machine's own name.
    left = sorted(path.name for path in (realm.root / "kept").iterdir())
    going_on = ["necromass-gather-held", "necromass-gather-made"]
    assert left == going_on, f"a pass left {left} behind it"
    assert realm.humus(MAKER) == []
    # Asked again, it fetches nothing: the humus has both lines.
    assert set(realm.became().values()) == {"held"}
    asked = ["lists", "about", "bytes", "lay", "bytes", "lay", "lists"]
    assert realm.asked_of("far-one") == asked, realm.asked_of("far-one")
    assert len(realm.humus("far-one")) == len(lines)


def only_a_machine_this_one_made_is_asked(realm: Realm) -> None:
    realm.machine("far-one").log(1, written=LONG_QUIET)
    realm.machine("another-s", made_by="another").log(2, written=LONG_QUIET)
    # One named as no machine is, which would be a way out of the humus.
    realm.machine("../far-out", reached=False)
    assert list(realm.gather()) == ["far-one"]
    assert realm.asked_of("../far-out") == []
    # Named, a machine another made is still none of this one's.
    assert list(realm.gather("another-s")) == []
    assert realm.asked_of("another-s") == []
    assert realm.humus("another-s") == []


def only_an_ended_session_leaves_one(realm: Realm) -> None:
    far = realm.machine("far-one")
    # One the node lists as running, though its record closed.
    far.log(1)
    far.closed(1)
    # One a park marked, and one whose record closed on a park: dormant, which is no end.
    far.log(2)
    far.closed(2)
    far.keep("park-workflow/parked", 2)
    far.log(3)
    far.closed(3, "parked")
    # One written a minute ago, and one nothing says ended whose log is quiet under a day.
    far.log(4, written=time.time() - 60)
    far.closed(4, at=time.time())
    far.log(5)
    # One whose record closed before its log's last write, so before a resume.
    far.log(6)
    far.closed(6, at=ENDED - 3600)
    # One that ended: its record closed since on a signal, kept as a further realm's is.
    far.log(7)
    far.closed(7, "signalled", under="realms/strand/")
    # One only its presence says is parked, quiet for days as a parked one is.
    far.log(8, written=LONG_QUIET)
    far.keep("mesh-workflow/presence", 8, {"session": session(8), "state": "parked"})
    realm.running((1, "far-one"))
    became = {name[1]: did for name, did in realm.became().items()}
    assert became == {
        session(1): "lives",
        session(2): "dormant",
        session(3): "dormant",
        session(4): "unsettled",
        session(5): "unsettled",
        session(6): "unsettled",
        session(7): "wrote",
        session(8): "dormant",
    }
    assert [line["session"] for line in realm.humus("far-one")] == [session(7)]


def a_session_that_moved_leaves_no_line_where_it_left(realm: Realm) -> None:
    left = realm.machine("far-left")
    left.log(1, turns=1)
    left.closed(1)
    went = realm.machine("far-went")
    went.log(1, turns=4)
    went.closed(1, "signalled")
    # One that moved to this machine, which holds its log as long, and whose own sweep
    # writes its line.
    own = realm.root / "own-sessions/--a-tree--" / named(2)
    own.parent.mkdir(parents=True)
    own.write_bytes(left.log(2).read_bytes())
    left.closed(2)
    # One carried from this machine, which left a shorter log here and ended where it went.
    went.log(3, turns=4)
    went.closed(3)
    own.with_name(named(3)).write_text("{}\n")
    became = realm.became()
    assert became == {
        ("far-left", session(1)): "moved",
        ("far-left", session(2)): "moved",
        ("far-went", session(1)): "wrote",
        ("far-went", session(3)): "wrote",
    }
    assert realm.humus("far-left") == []
    # Where it went is out of reach the next time, and where it left still writes none.
    (realm.root / "far/far-went").rename(realm.root / "far/far-gone")
    own.unlink()
    again = realm.gather()
    assert again["far-went"].reached is False, again
    assert {log["did"] for log in again["far-left"].logs} == {"moved"}
    assert realm.humus("far-left") == []


def another_machines_word_of_a_move_is_judged_each_pass(realm: Realm) -> None:
    left = realm.machine("far-left")
    left.log(1)
    left.closed(1)
    # A machine that lists a longer log under that session, which nothing there vouches for.
    other = realm.machine("far-other")
    claim = f"log 999999 {int(ENDED)} {named(1)}"
    other.says("lists", f"home {other.sessions}", f"now {int(time.time())}", claim, "end")
    became = realm.became()
    assert became == {("far-left", session(1)): "moved", ("far-other", session(1)): "unsettled"}
    # It lists it no longer, and the line is written where the cell ended.
    (other.home / "lists.says").unlink()
    assert realm.became() == {("far-left", session(1)): "wrote"}
    # One the humus has a line for under another machine, as long or longer, moved there,
    # though that machine is not read this pass.
    went = realm.machine("far-went")
    went.log(2, turns=4)
    went.closed(2)
    left.log(2)
    left.closed(2)
    assert realm.became("far-went") == {("far-went", session(2)): "wrote"}
    assert realm.became("far-left")["far-left", session(2)] == "moved"
    assert realm.asked_of("far-went").count("lists") == 1, realm.asked_of("far-went")
    assert [line["session"] for line in realm.humus("far-left")] == [session(1)]


def a_cell_a_later_log_carries_on_laid_a_septum(realm: Realm) -> None:
    far = realm.machine("far-one")
    far.log(1)
    far.closed(1, "signalled")
    # The log that carries it on lies on another machine, and its session still runs.
    realm.machine("far-two").log(2, carries_on=1, written=time.time() - 60)
    realm.running((2, "far-two"))
    assert realm.became()["far-one", session(1)] == "wrote"
    [line] = realm.humus("far-one")
    assert line["how"] == "septum", line


def a_machine_out_of_reach_costs_no_other_its_lines(realm: Realm) -> None:
    realm.machine("far-gone", reached=False)
    realm.machine("far-one").log(1, written=LONG_QUIET)
    # One that lists two ended logs and is lost as it sends the first.
    lost = realm.machine("far-lost")
    sizes = {lost.log(number, written=LONG_QUIET).stat().st_size for number in (2, 3)}
    lost.says("bytes", *(f"log {size} {int(LONG_QUIET)}" for size in sizes))
    machines = realm.gather()
    gone = Answered(reached=False, why="mycelium: no machine far-gone is in reach", logs=[])
    assert machines["far-gone"] == gone
    fates = {(log["did"], log["why"]) for log in machines["far-lost"].logs}
    # The first it didn't send is that log's alone, and the second running is the machine's.
    unended = "its answer ended before it said so"
    unsent = {f"the machine didn't send it: {unended}", f"the machine went out of reach: {unended}"}
    assert fates == {("unsent", why) for why in unsent}, fates
    assert realm.asked_of("far-lost") == ["lists", "about", "bytes", "bytes"]
    assert [line["session"] for line in realm.humus("far-one")] == [session(1)]
    said = realm.run().stdout.splitlines()
    assert said[0] == "unreached  far-gone  mycelium: no machine far-gone is in reach", said
    assert said[-1] == "far-one  1 logs, 0 lines written", said
    # One whose fence lets its maker's run list none of its logs says so, and is no machine
    # with none.
    fenced = realm.machine("far-fenced")
    fenced.log(6, written=LONG_QUIET)
    fenced.sessions.chmod(0)
    hidden = Answered(reached=False, why=HIDDEN, logs=[])
    try:
        assert realm.gather("far-fenced")["far-fenced"] == hidden
    finally:
        fenced.sessions.chmod(0o700)
    # One log a machine fails to send costs the log after it nothing.
    slow = realm.machine("far-slow")
    sizes = {slow.log(number, written=LONG_QUIET + number).stat().st_size for number in (4, 5)}
    slow.says("bytes", *(f"log {size} {int(LONG_QUIET + 5)}" for size in sizes), once=True)
    slowly = realm.became("far-slow")
    assert slowly == {("far-slow", session(5)): "unsent", ("far-slow", session(4)): "wrote"}


def a_pass_fetches_only_so_many_and_the_next_the_rest(realm: Realm) -> None:
    far = realm.machine("far-one")
    for number in (1, 2, 3):
        far.log(number, written=LONG_QUIET + number)
    first = {name[1]: did for name, did in realm.became("--at-most=2").items()}
    # The newest come first, as the ends a tender most wants.
    assert first == {session(1): "later", session(2): "wrote", session(3): "wrote"}
    second = {name[1]: did for name, did in realm.became("--at-most=2").items()}
    assert second == {session(1): "wrote", session(2): "held", session(3): "held"}
    # Only a log fetched counts: one left alone, though newer, takes no ended log's place.
    far.log(4, written=LONG_QUIET + 4)
    far.keep("park-workflow/parked", 4)
    far.log(5, written=LONG_QUIET)
    third = {name[1]: did for name, did in realm.became("--at-most=1").items()}
    assert (third[session(4)], third[session(5)]) == ("dormant", "wrote"), third


def what_is_asked_about_many_sessions_goes_in_runs_that_fit(realm: Realm) -> None:
    far = realm.machine("far-one")
    # More sessions than one run's command carries the names of, none said to have ended
    # but the last, which the second run asks about.
    many = range(1, 251)
    for number in many:
        far.log(number, turns=0, written=ENDED + number)
    far.closed(1, at=ENDED + 5)
    became = {name[1]: did for name, did in realm.became("--at-most=0").items()}
    assert realm.asked_of("far-one") == ["lists", "about", "about", "bytes", "lay"]
    assert became == {session(number): "unsettled" for number in many} | {session(1): "wrote"}
    # The script goes as a word of every run, so it carries nothing a machine needn't read.
    sent = (realm.root / "sent").read_text().splitlines()
    idle = [line for line in sent if not line.strip() or line.lstrip().startswith("#")]
    assert sent, "no script was sent"
    assert not idle, idle


def a_log_too_long_is_passed_over_until_the_bound_moves(realm: Realm) -> None:
    far = realm.machine("far-one")
    far.log(1, written=LONG_QUIET)
    [one] = realm.gather("--longest=0")["far-one"].logs
    assert one["did"] == "too long", one
    # It was known by its size as listed, and nothing more was asked of it.
    assert realm.asked_of("far-one") == ["lists"]
    assert realm.humus("far-one") == []
    # Nothing is kept of it, so a pass given a longer bound fetches it.
    assert realm.became() == {("far-one", session(1)): "wrote"}


def what_a_machine_says_is_read_as_a_strangers(realm: Realm) -> None:
    far = realm.machine("far-one")
    quiet = int(LONG_QUIET)
    listed = [f"home {far.sessions}", f"now {int(time.time())}"]
    # Names that are no log's: a way out of the folder, a command, and a line of no shape.
    listed += [f"log 10 {quiet} ../../../../etc/passwd", "log x y z", "what is this"]
    listed += [f"log 10 {quiet} 2026-11-29T19-50-00-000Z_$(touch${{IFS}}reached).jsonl"]
    # A name under a folder longer than any is, a time no clock says, and a size no log has.
    listed += [f"log 10 {quiet} {'a' * 9000}/{named(2)}", f"log 10 999999999999 {named(3)}"]
    listed += [f"log {'9' * 16} {quiet} {named(4)}"]
    far.says("lists", *listed, f"log 30 {quiet} {named(1)}", "end")
    # A record that is no base64 by its marks, and one that is none by its length.
    kept = ["sessions !!not base64!!", "sessions A"]
    far.says("about", f"about {session(1)}", *kept, "end")
    # More than the thirty bytes it listed, then what is no base64, by a mark and by a byte
    # past ASCII, then less.
    more = base64.b64encode(zstd.compress(b"x" * 100)).decode()
    less = base64.b64encode(zstd.compress(b"x" * 10)).decode()
    for sent, why in (
        (more, "sent more than"),
        ("!!", "couldn't be read"),
        ("\u00e9", "couldn't be read"),
        (less, "sent less than"),
    ):
        far.says("bytes", f"log 30 {quiet}", sent, "end")
        [one] = realm.gather()["far-one"].logs
        assert (one["session"], one["did"]) == (session(1), "unsent"), one
        assert why in one["why"], one
    # A line that would swell to twice what the gatherer has to run in is refused unheld.
    far.says("bytes", f"log 30 {quiet}", swelling(2 * ROOM), "end")
    [one] = limited(realm, ROOM).logs
    assert "sent more than" in one["why"], one
    # One it says was written since it was listed, and one it says is gone.
    for first, why in ((f"log 31 {quiet}", "written since"), ("gone", "gone from there")):
        far.says("bytes", first, "end")
        [one] = realm.gather()["far-one"].logs
        assert why in one["why"], one
    # An answer that never says it ended is of a machine out of reach, and so is one that
    # lists more logs than any machine holds.
    counted = realm.run().stdout.splitlines()[-1]
    assert counted == "far-one  1 logs, 0 lines written, 6 files not named as a log is", counted
    far.says("lists", *listed)
    assert realm.gather()["far-one"].reached is False, "an answer with no end was taken whole"
    # One that says its logs lie somewhere longer than any path is has said nowhere.
    far.says("lists", f"home /{'a' * 5000}", listed[1], f"log 30 {quiet} {named(1)}", "end")
    nowhere = realm.gather()["far-one"]
    assert nowhere.why == "it didn't say where its logs lie, or its clock", nowhere
    many = [f"log 1 {quiet} {named(number)}" for number in range(LISTED_AT_MOST + 1)]
    far.says("lists", *listed, *many, "end")
    over = realm.gather()["far-one"]
    assert (over.reached, over.why) == (False, f"it listed more than {LISTED_AT_MOST} logs")
    # A line longer than any it is asked for is never read whole.
    far.says("lists", "x" * (3 << 20))
    cut = realm.gather()["far-one"]
    assert cut.why == "it answered a line too long, or one cut short", cut.why
    # One cut short by a run that died is said by that run's own complaint.
    (far.home / "lists.says").write_text(f"{listed[0]}\nlog 30")
    (far.home / "lists.dies").write_text("mycelium: the machine dropped the run\n")
    died = realm.gather()["far-one"]
    assert died.why == "mycelium: the machine dropped the run", died.why
    (far.home / "lists.dies").unlink()
    # What it chose of a failed run's last words is said with nothing a terminal acts on,
    # and however much it complained before them fills no file here.
    last = "\x1b[31mred\x07 " + "x" * 500
    (far.home / "complaint").write_text("it goes on\n" * (4 * SMALL // 11) + last + "\n")
    words = "?[31mred? " + "x" * (SAID_AT_MOST - len("?[31mred? "))
    assert limited(realm, SMALL, resource.RLIMIT_FSIZE).why == words
    said = realm.run().stdout
    assert said == f"unreached  far-one  {words}\n", said
    assert realm.humus("far-one") == []
    strays = sorted(path.name for path in realm.root.iterdir())
    assert strays == ["far", "kept", "machines.json", "ran", "sent", "sessions.json"], strays


def a_line_that_swells_is_unpacked_a_piece_at_a_time(realm: Realm) -> None:
    far = realm.machine("far-one")
    quiet = int(LONG_QUIET)
    # A log listed larger than the gatherer has room to hold, sent as one line that swells
    # to a little more: refused for its size, which only what is unpacked in pieces learns.
    listed = [f"home {far.sessions}", f"now {int(time.time())}"]
    far.says("lists", *listed, f"log {LARGE} {quiet} {named(1)}", "end")
    far.says("about", "end")
    far.says("bytes", f"log {LARGE} {quiet}", swelling(LARGE + (2 << 20)), "end")
    [one] = limited(realm, TIGHT).logs
    assert (one["did"], one["why"]) == ("unsent", "the machine sent more than the log it listed")


def a_machine_that_lacks_what_sends_a_log_says_so(realm: Realm) -> None:
    realm.machine("far-one").log(1, written=LONG_QUIET)
    # A login with all a machine is asked with but zstd.
    bare = realm.root / "bare"
    bare.mkdir()
    for program in ("sh", "cat", "rm", "ls", "stat", "head", "grep", "base64", "date"):
        found = shutil.which(program)
        assert found, f"the test itself has no {program}"
        (bare / program).symlink_to(found)
    realm.path = str(bare)
    [one] = realm.gather()["far-one"].logs
    lacks = "the machine didn't send it: it has no zstd to send a log or take a line with"
    assert (one["did"], one["why"]) == ("unsent", lacks), one
    # And one with that and no flock sends its log, and says why it takes no line.
    (bare / "zstd").symlink_to(str(shutil.which("zstd")))
    [one] = realm.gather()["far-one"].logs
    assert (one["did"], one["laid"]) == ("wrote", "unlaid"), one
    assert one["why"].endswith(", it has no flock to take a line under"), one


def a_header_after_a_file_that_is_no_log_is_of_no_log(realm: Realm) -> None:
    far = realm.machine("far-one")
    quiet = int(LONG_QUIET)
    sizes = [far.log(number, written=LONG_QUIET).stat().st_size for number in (1, 2)]
    far.closed(1)
    # After its two logs it lists a file that is none, whose header names the first as the
    # log it carries on: of the second log, that would make the first's end a septum.
    listed = [f"home {far.sessions}", f"now {int(time.time())}"]
    listed += [f"log {size} {quiet} {named(n)}" for n, size in zip((1, 2), sizes, strict=True)]
    stray = [f'"timestamp":"{stamp(LONG_QUIET + 60)}"', f'"parentSession":"/a/{named(1)}"']
    far.says("lists", *listed, f"log 10 {quiet} a-stray.jsonl", *stray, "end")
    assert set(realm.became().values()) == {"wrote"}
    how = {line["session"]: line["how"] for line in realm.humus("far-one")}
    assert how[session(1)] == "ended by tending", how


def a_log_necromass_fails_on_is_passed_over_and_costs_no_other(realm: Realm) -> None:
    far = realm.machine("far-one")
    for number in (1, 2, 3):
        far.log(number, written=LONG_QUIET + number)
    # One necromass says it couldn't read, one it dies of, and one it writes.
    realm.fails_on({3: "x the log couldn\\047t be read\\n  it is torn", 2: "killed"})
    for _ in range(TRIES + 1):
        logs = {log["session"]: (log["did"], log["why"]) for log in realm.gather()["far-one"].logs}
        assert logs[session(3)] == ("unread", "it is torn"), logs
        assert logs[session(2)] == ("unwritten", "necromass ended -9"), logs
    # One it couldn't read was fetched once, and one it died of, which this machine may
    # have been why, so many times: the passes after knew each by what was kept.
    fetched = realm.asked_of("far-one").count("bytes")
    assert fetched == 1 + 1 + TRIES, realm.asked_of("far-one")
    assert [line["session"] for line in realm.humus("far-one")] == [session(1)]
    # Named by a word its login finds it by, it is the same necromass, and fetches none.
    by_path, by_word = realm.necromass, Path(realm.necromass).name
    realm.necromass, realm.path = by_word, f"{realm.root}:{realm.path}"
    realm.gather()
    assert realm.asked_of("far-one").count("bytes") == fetched, realm.asked_of("far-one")
    realm.necromass = by_path
    # What is kept of either stands only while that necromass is the one run.
    realm.necromass = realm.writes
    assert set(realm.became().values()) == {"held", "wrote"}
    # Where the humus fails necromass itself, that is this machine's own to mend: it fails
    # the pass, and nothing is kept of the log.
    far.log(4, written=LONG_QUIET)
    under = realm.root / "humus/far-one"
    under.rename(realm.root / "humus/far-kept")
    under.write_text("no folder")
    failed = realm.run()
    assert failed.returncode == 1, failed
    mend = "x necromass couldn't write a line\n  x its necromass couldn't be written\n"
    assert failed.stderr.startswith(mend), failed.stderr
    assert named(4) not in (realm.root / "kept/far-one.json").read_text()


@dataclass
class Watched:
    """A gatherer watching a node the test stands in for, and what it says of itself."""

    listener: socket.socket
    process: subprocess.Popen[str]
    said: Said
    answered: Said

    def passed(self) -> list[dict[str, Any]]:
        """Give each machine of the next pass the watch answers."""
        answer = json.loads(self.answered.line_with("necromass.gathered/1"))
        machines: list[dict[str, Any]] = answer["machines"]
        return machines

    def hears(self, *answers: Mapping[str, object]) -> socket.socket:
        """Take the watch's call as the node, check what it asks, and answer it with these."""
        node, _ = self.listener.accept()
        with node.makefile("rw") as told:
            ask = json.loads(told.readline())
            asks = ("watch", "session", ["state", "machine"])
            assert (ask["ask"], ask["kind"], ask["when"]) == asks, ask
            answered = [{"id": ask["id"], **answer} for answer in answers]
            told.write("".join(json.dumps(answer) + "\n" for answer in answered))
            told.flush()
        return node


@contextlib.contextmanager
def watched(realm: Realm, *words: str) -> Iterator[Watched]:
    """Run the gatherer's watch against a node's socket the test listens on, then end it."""
    path = realm.root / "node.sock"
    with socket.socket(socket.AF_UNIX) as listener:
        listener.bind(str(path))
        listener.listen()
        listener.settimeout(LONG)
        process = subprocess.Popen(
            realm.asked("watch", f"--node={path}", *words),
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            env=realm.around,
            cwd=realm.root,
        )
        try:
            assert process.stderr is not None, "the watch has nothing to say of itself on"
            assert process.stdout is not None, "the watch has nothing to say its passes on"
            said, answered = Said(process.stderr.fileno()), Said(process.stdout.fileno())
            yield Watched(listener, process, said, answered)
        finally:
            process.kill()
            process.wait()


def fates(machine: Mapping[str, Any]) -> dict[str, str]:
    """Give what became of each log a pass answered of one machine, by its session."""
    return {log["session"]: log["did"] for log in machine["logs"]}


def ends_told() -> list[dict[str, object]]:
    """Give what a node answers a watch: each session as it stands, then those that end."""
    own, others = f"session:{session(2)}", f"session:{session(3)}"
    died = f"session:{session(4)}"
    records = [{"key": f"session:{session(1)}", "machine": "far-one", "state": "busy"}]
    records += [{"key": died, "machine": "far-one", "state": "idle"}]
    records += [{"key": own, "machine": MAKER}, {"key": others, "machine": "another-s"}]
    # One that stood ended as the watch opened, whose line the first pass wrote.
    records += [{"key": f"session:{session(5)}", "machine": "far-two", "state": "ended"}]
    # One of a session keyed as none is, and one on a machine named as none is, which
    # are no session's and nowhere.
    records += [{"key": "session:\x1b[31m", "machine": "far-one", "state": "ended"}]
    records += [{"key": f"session:{session(6)}", "machine": "far\none", "state": "ended"}]
    # An end on this machine, and one on a machine another made, bring no pass.
    heard: list[dict[str, object]] = [{"records": records}]
    heard += [{"changed": [], "gone": [own]}]
    heard += [{"changed": [{"key": others, "state": "ended"}], "gone": []}]
    ended = {"key": f"session:{session(1)}", "state": "ended"}
    return [*heard, {"changed": [ended], "gone": [died]}]


def the_watch_goes_on_past_a_pass_that_fails_and_a_node_that_refuses(realm: Realm) -> None:
    realm.machine("far-one").log(1, written=LONG_QUIET)
    realm.fails_on({1: "x its necromass couldn\\047t be written\\n  no room"})
    paces = (f"--again-after={SOON}", f"--dials-again={LONG}")
    with watched(realm, "--json", *paces) as watching:
        # A pass that fails is said, and made again, by its own pace and not the dial's.
        for _ in ("as it starts", "again"):
            watching.said.line_with("x necromass couldn't write a line")
        # It watches the node all the same, and a node that refuses the watch is said.
        refusal = {"code": "unknown-ask", "message": "no such ask"}
        with watching.hears({"error": refusal}):
            refused = watching.said.line_with("the node isn't watched")
        assert refused == "the node isn't watched: the node refused the watch: unknown-ask"
        assert watching.process.poll() is None, "the watch ended on a pass that failed"
        # Once what failed it is mended the pass is made whole.
        realm.fails_on({})
        [whole] = watching.passed()
        assert fates(whole) == {session(1): "wrote"}, whole


def a_pass_of_every_machine_that_reaches_none_is_said_once(realm: Realm) -> None:
    # One machine out of reach is said as itself, and is no pass that reached none.
    realm.machine("far-one", reached=False)
    with watched(realm, "--json", f"--daily-after={SOON}") as watching:
        assert [one["reached"] for one in watching.passed()] == [False]
    assert "x none of the" not in watching.said.rest(), "one machine was said as a pass of none"
    (realm.root / "node.sock").unlink()
    realm.machine("far-two", reached=False)
    none = "x none of the 2 machines this one made was reached"
    with watched(realm, "--json", f"--daily-after={SOON}") as watching:
        # Said as a failure is, with the first machine's own why, and the watch goes on.
        assert watching.said.line_with(none) == none
        why = watching.said.line_with("far-one")
        assert why == "  far-one: mycelium: no machine far-one is in reach", why
        for _ in ("as it starts", "a day on", "and another"):
            assert [one["reached"] for one in watching.passed()] == [False, False]
        # Once one is reached it stands no longer, and is said anew when it does again.
        (realm.root / "far/far-two/.pi/agent/sessions").mkdir(parents=True)
        while [one["reached"] for one in watching.passed()] != [False, True]:
            pass
        shutil.rmtree(realm.root / "far/far-two")
        assert watching.said.line_with(none) == none
    assert none not in watching.said.rest(), "a pass that reached none was said while it stood"


def a_start_before_the_node_answers_gathers_once_it_does(realm: Realm) -> None:
    realm.machine("far-one").log(1, written=LONG_QUIET)
    (realm.root / "machines.fails").write_text(f"{TRIES}\n")
    with watched(realm, "--json", f"--dials-again={SOON}", f"--daily-after={SOON}") as watching:
        # No machine was asked anything, so it doesn't wait as after a pass that failed.
        unanswered = "x the node didn't answer `machines`"
        watching.said.line_with(unanswered)
        # And it gathers again a day after a pass that didn't fail.
        whole = [fates(machine) for _ in ("once", "a day on") for machine in watching.passed()]
        assert whole == [{session(1): "wrote"}, {session(1): "held"}], whole
    # A failure that stood while the node was gone was said the once.
    assert unanswered not in watching.said.rest(), "a failure that stood was said again"


def what_the_watch_cant_finish_is_tried_so_often_and_said(realm: Realm) -> None:
    far = realm.machine("far-one")
    far.log(1)
    far.closed(1)
    # A log that is never there to fetch, of a session that runs as the watch starts, a
    # machine never in reach, one that drops once it has listed, and one let go.
    far.says("bytes", "gone", "end")
    realm.running((1, "far-one"))
    realm.machine("far-gone", reached=False)
    realm.machine("far-cut").log(3, written=LONG_QUIET)
    (realm.root / "far/far-cut/about.says").write_text("")
    realm.machine("far-fled")
    # And one with more ended logs than a pass fetches, which is done with in its turn.
    many = realm.machine("far-many")
    for number in (4, 5, 6):
        many.log(number, written=LONG_QUIET + number)
    with watched(realm, "--json", f"--settled={SETTLE}", "--at-most=1") as watching:
        watching.passed()
        realm.lets_go("far-fled")
        realm.running()
        # An end that stood as the watch opened and has no line brings a pass.
        stood = {"key": f"session:{session(1)}", "machine": "far-one", "state": "ended"}
        fled = {"key": f"session:{session(2)}", "machine": "far-fled", "state": "ended"}
        with watching.hears({"records": [stood, fled]}):
            left = "is left to the daily pass: "
            said = sorted(watching.said.line_with(left, "let go") for _ in range(4))
    unsent = "it is gone from there"
    unreached = "its machine wasn't reached: mycelium: no machine far-gone is in reach"
    cut = "the machine went out of reach: its answer ended before it said so"
    assert said == [
        f"a machine a pass wasn't done with {left}far-cut, {cut}",
        f"a machine a pass wasn't done with {left}far-gone, {unreached}",
        f"an end the node told of found its machine let go: {session(2)} on far-fled",
        f"an end the node told of {left}{session(1)} on far-one, {unsent}",
    ], said
    # Each had so many passes, the one as the watch started among them, and no more.
    for machine in ("far-gone", "far-cut", "far-many"):
        asked = realm.asked_of(machine).count("lists")
        assert asked == TRIES, f"{machine} was asked for its logs {asked} times"
    assert realm.asked_of("far-one").count("bytes") == TRIES, realm.asked_of("far-one")
    assert len(realm.humus("far-many")) == TRIES, realm.humus("far-many")


def a_gatherer_asked_to_stop_lets_go_what_it_fetched(realm: Realm) -> None:
    far = realm.machine("far-one")
    far.log(1, written=LONG_QUIET)
    # A log the machine never finishes sending, and each ask of it told as it is made: both
    # held open here, so neither end of either waits on the other.
    for pipe in (far.home / "bytes.says", realm.root / "ran"):
        os.mkfifo(pipe)
    sending = os.open(far.home / "bytes.says", os.O_RDWR)
    asks = os.open(realm.root / "ran", os.O_RDWR)
    stopping = subprocess.Popen(realm.asked("once"), env=realm.around, cwd=realm.root)
    try:
        Said(asks).line_with("far-one bytes")
        stopping.send_signal(signal.SIGTERM)
        # Which its unit takes for no failure.
        assert stopping.wait(LONG) == 128 + signal.SIGTERM, stopping.returncode
    finally:
        stopping.kill()
        stopping.wait()
        os.close(sending)
        os.close(asks)
    left = sorted(path.name for path in (realm.root / "kept").iterdir())
    assert left == [], f"a gatherer asked to stop left {left} behind it"


def it_gathers_when_the_node_says_a_session_elsewhere_ended(realm: Realm) -> None:
    far = realm.machine("far-one")
    far.log(1)
    far.closed(1, "signalled")
    # One nothing it kept says ended, as one that died before it could write.
    far.log(4)
    # A machine nothing ends on, which is asked only as the watch starts.
    realm.machine("far-two").log(5, written=LONG_QUIET)
    realm.machine("another-s", made_by="another")
    realm.running((1, "far-one"))
    # The first log asked for once the node tells of ends is gone for that one ask, as one
    # written while it was read is, and is there for the next.
    far.says("bytes", "gone", "end", once=True)
    with watched(realm, "--json", f"--settled={SETTLE}") as watching:
        # It gathers as it starts, when the session still runs.
        [first, _] = watching.passed()
        assert fates(first) == {session(1): "lives", session(4): "unsettled"}
        realm.running()
        sent = time.monotonic()
        with watching.hears(*ends_told()):
            # Once their logs have settled, from the machine they ended on alone, the one
            # on the node's word alone; the log that was gone is left unsent.
            [second] = watching.passed()
            waited = time.monotonic() - sent
            assert waited >= SETTLED, f"the watch gathered {waited} seconds after an end"
            assert second["machine"] == "far-one", second
            assert sorted(fates(second).values()) == ["unsent", "wrote"], second
            # That end is tried again, and its line written.
            [third] = watching.passed()
            turned = {"unsent": "wrote", "wrote": "held"}
            again = {name: turned[did] for name, did in fates(second).items()}
            assert fates(third) == again, third
        opened = watching.said.line_with("the node is watched")
        assert opened == "the node is watched, and lists 5 sessions with a machine", opened
    asked = ["lists", "about", "lists", "about", "bytes", "bytes", "lay"]
    asked += ["lists", "about", "bytes", "lay"]
    assert realm.asked_of("far-one") == asked, realm.asked_of("far-one")
    # One that stood ended as the watch opened, with its line in the humus, brought no ask.
    assert realm.asked_of("far-two") == ["lists", "about", "bytes", "lay"]
    assert {line["session"] for line in realm.humus("far-one")} == {session(1), session(4)}


def asking_as_a_machine_is(
    realm: Realm, far: Far, *asked: str, around: Mapping[str, str] | None = None, full: bool = False
) -> subprocess.Popen[str]:
    """Start asking a machine as the gatherer last did, with the script it sent.

    With what is `around` it added to what its login finds, and with no room to write a
    file in where its disk is `full`.
    """
    sent, sh = (realm.root / "sent").read_text(), str(shutil.which("sh"))
    return subprocess.Popen(
        [*([sh, "-c", FULL, "full"] if full else []), sh, "-c", sent, "far", *asked],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        env=realm.around | {"HOME": str(far.home)} | dict(around or {}),
    )


def asked_as_a_machine_is(
    realm: Realm, far: Far, *asked: str, around: Mapping[str, str] | None = None, full: bool = False
) -> subprocess.CompletedProcess[str]:
    """Ask a machine as the gatherer last did, with the script it sent, whoever asks."""
    asking = asking_as_a_machine_is(realm, far, *asked, around=around, full=full)
    said, complained = asking.communicate(timeout=LONG)
    return subprocess.CompletedProcess(asking.args, asking.returncode, said, complained)


def laid_in(realm: Realm) -> tuple[Far, Path]:
    """Gather one ended cell's line from far-one, and give that machine and the day it lies in."""
    far = realm.machine("far-one")
    far.log(1, written=LONG_QUIET)
    [one] = realm.gather()["far-one"].logs
    assert one["laid"] == "laid", one
    [day] = far.humus()
    return far, far.home / ".local/state/humus" / day


def a_line_written_is_laid_back_where_its_cell_ended(realm: Realm) -> None:
    far = realm.machine("far-one")
    log = far.log(1, turns=2)
    far.closed(1)
    other = realm.machine("far-two")
    other.log(2, written=LONG_QUIET)
    machines = realm.gather()
    laid = {name: [log["laid"] for log in one.logs] for name, one in machines.items()}
    assert laid == {"far-one": ["laid"], "far-two": ["laid"]}
    # Each machine holds its own cell's line as this one's humus has it, and no other's.
    kept = days_of(realm.root / "humus")
    assert len(kept) == len(laid), kept
    for one in (far, other):
        own = {day: text for day, text in kept.items() if day.startswith(f"{one.name}/")}
        assert one.humus() == own
    # This machine's humus lost, the line is written again, and where it lies it isn't laid.
    shutil.rmtree(realm.root / "humus")
    [again] = realm.gather("far-one")["far-one"].logs
    assert (again["did"], again["laid"]) == ("wrote", "held"), again
    assert far.humus() == days_of(realm.root / "humus")
    # It is held there however the line that names its log at that size is spelt, and one
    # of that log at another size isn't it.
    day = far.home / ".local/state/humus" / next(iter(far.humus()))
    size = log.stat().st_size
    day.write_text(json.dumps({"log_bytes": size, "log": str(log)}) + "\n")
    lay = ["lay", "far-one", day.name, named(1)]
    held = asked_as_a_machine_is(realm, far, *lay, str(size), BARE)
    assert (held.returncode, held.stdout) == (0, "held\nend\n"), held
    shorter = asked_as_a_machine_is(realm, far, *lay, str(size)[:-1], BARE)
    assert (shorter.returncode, shorter.stdout) == (0, "laid\nend\n"), shorter
    # Whether it is held and its append are one step: a line waits on whoever lays one in
    # that folder, and is held where they laid it meanwhile. That it gives up after its
    # minute, saying so, no case here waits out.
    folder = os.open(day.parent, os.O_RDONLY)
    try:
        fcntl.flock(folder, fcntl.LOCK_EX)
        waits = asking_as_a_machine_is(realm, far, *lay, "7", BARE)
        # A second is long for a line that waits on nobody, and one slow to start has
        # waited too, so a busy host fails nothing here.
        with contextlib.suppress(subprocess.TimeoutExpired):
            waits.wait(timeout=1)
        assert waits.returncode is None, "a line was laid while another held its folder"
        with day.open("a") as laying:
            laying.write(json.dumps({"log": str(log), "log_bytes": 7}) + "\n")
    finally:
        os.close(folder)
    assert waits.communicate(timeout=LONG)[0] == "held\nend\n"
    assert day.read_text().count('"log_bytes": 7') == 1, day.read_text()


def what_is_laid_goes_only_into_a_day_of_the_machines_own_humus(realm: Realm) -> None:
    far, day = laid_in(realm)
    aside = far.home / "aside"
    aside.mkdir()
    before = days_of(far.home)
    # What a machine is sent lays nothing under a name that reaches past its own folder,
    # or that a command would take for a flag, whichever of its words the name is, in a
    # file that is no day's, or at a size that is no number, whoever asks it.
    whole = ["far-one", day.name, named(1), "1"]
    wrong = [(at, name) for at in range(3) for name in ("../elsewhere", "..", ".", "-n", "")]
    wrong += [(1, "notes.jsonl"), (1, day.name.removesuffix("l")), (3, "1.5"), (3, "")]
    for at, name in wrong:
        words = [*whole[:at], name, *whole[at + 1 :]]
        past = asked_as_a_machine_is(realm, far, "lay", *words, BARE)
        assert (past.returncode, past.stdout) == (USAGE, ""), past
    # A line that doesn't unpack, or unpacks to nothing, lays nothing, makes no day for
    # itself, and says why, as each refusal here does.
    for word in ("e30K", EMPTY):
        torn = asked_as_a_machine_is(
            realm, far, "lay", "far-one", "2000-01-01.jsonl", *whole[2:], word
        )
        assert (torn.returncode, torn.stdout) == (1, ""), torn
        assert torn.stderr.endswith("the line came unpacked to nothing\n"), torn
    assert days_of(far.home) == before
    # One held under another day is held, and laid in no day anew.
    held = int(json.loads(day.read_text())["log_bytes"])
    other = asked_as_a_machine_is(
        realm, far, "lay", "far-one", "2000-01-03.jsonl", named(1), str(held), BARE
    )
    assert (other.returncode, other.stdout) == (0, "held\nend\n"), other
    # Nor does one go where a link leads, in place of the day, of the folder or of the
    # humus, and nothing is made past the link.
    linked = day.with_name("2000-01-02.jsonl")
    linked.symlink_to(aside / "a-day")
    led = asked_as_a_machine_is(realm, far, "lay", "far-one", linked.name, *whole[2:], BARE)
    assert (led.returncode, led.stdout) == (1, ""), led
    assert led.stderr == "its file for that day is a link\n", led
    linked.unlink()
    day.parent.with_name("far-led").symlink_to(aside)
    led = asked_as_a_machine_is(realm, far, "lay", "far-led", *whole[1:], BARE)
    assert (led.returncode, led.stdout) == (1, ""), led
    assert led.stderr == "its folder of the humus is a link\n", led
    kept = far.home / "kept"
    kept.mkdir()
    (kept / "humus").symlink_to(aside)
    around = {"XDG_STATE_HOME": str(kept)}
    led = asked_as_a_machine_is(realm, far, "lay", "far-one", *whole[1:], BARE, around=around)
    assert (led.returncode, led.stdout) == (1, ""), led
    assert led.stderr == "its humus is a link\n", led
    assert list(aside.iterdir()) == []


def a_line_is_laid_whole_or_not_said_to_be(realm: Realm) -> None:
    far, day = laid_in(realm)
    lay = ["lay", "far-one", day.name, named(1)]
    # One laid after a line a crash cut short starts on a line of its own.
    with day.open("a") as cut:
        cut.write('{"cut')
    after = asked_as_a_machine_is(realm, far, *lay, "2", BARE)
    assert (after.returncode, after.stdout) == (0, "laid\nend\n"), after
    assert day.read_text().endswith('{"cut\n{}\n'), day.read_text()
    # One the disk has no room for isn't said to be laid.
    before = day.read_text()
    full = asked_as_a_machine_is(realm, far, *lay, "3", BARE, full=True)
    assert (full.returncode, full.stdout) == (1, ""), full
    assert day.read_text() == before
    # It lies where the machine's login keeps its state, where that says.
    kept = far.home / "kept"
    elsewhere = asked_as_a_machine_is(
        realm, far, *lay, "4", BARE, around={"XDG_STATE_HOME": str(kept)}
    )
    assert (elsewhere.returncode, elsewhere.stdout) == (0, "laid\nend\n"), elsewhere
    assert days_of(kept) == {f"humus/far-one/{day.name}": "{}\n"}


def a_line_that_cant_be_laid_back_is_said_once(realm: Realm) -> None:
    # A machine that drops as its line is laid gets none, then or after, and neither does
    # one that answers anything but the one word that it took it.
    gone = realm.machine("far-gone")
    gone.log(3, written=LONG_QUIET)
    gone.says("lay", "laid")
    [wrote, count] = realm.run("once", "far-gone").stdout.splitlines()
    assert f": the machine didn't say it took the line of {named(3)}, " in wrote, wrote
    assert count == "far-gone  1 logs, 1 lines written, 1 not laid back there"
    assert realm.run("once", "far-gone").stdout == "far-gone  1 logs, 0 lines written\n"
    assert realm.asked_of("far-gone") == ["lists", "about", "bytes", "lay", "lists"]
    assert gone.humus() == {}
    glib = realm.machine("far-glib")
    glib.log(4, written=LONG_QUIET)
    glib.says("lay", "laid", "laid", "end")
    [said] = realm.gather("far-glib")["far-glib"].logs
    assert said["laid"] == "unlaid", said
    assert said["why"].endswith(f": the machine didn't say it took the line of {named(4)}"), said
    # A line goes back packed, as one word of one run, and has what that run's other words
    # leave of what the node carries.
    script, day = (realm.root / "sent").read_text(), "2026-11-29.jsonl"
    far = realm.machine("far-one")
    noise = "".join(hashlib.sha256(bytes([salt])).hexdigest() for salt in range(250))

    def lays(line: Mapping[str, object]) -> int:
        packed = zstd.compress(json.dumps(line, ensure_ascii=True).encode(), PACKED)
        log, size = Path(str(line["log"])).name, str(line["log_bytes"])
        words = ["sh", "-c", script, "far", "lay", "far-one", day, log, size]
        return len(" ".join([*words, base64.b64encode(packed).decode()]))

    def filling(number: int) -> tuple[dict[str, object], dict[str, object]]:
        """Give a session's line that just fits a run, and one a character longer."""
        log = far.log(number, written=LONG_QUIET)
        line: dict[str, object] = {"session": session(number), "machine": "far-one"}
        line |= {"log": str(log), "log_bytes": log.stat().st_size}
        fits, over = 0, len(noise)
        while over - fits > 1:
            middle = (fits + over) // 2
            if lays(line | {"title": noise[:middle]}) > RUN_AT_MOST:
                over = middle
            else:
                fits = middle
        return line | {"title": noise[:fits]}, line | {"title": noise[:over]}

    # One a character past what its run has room for: written here, said, and not laid.
    _, long = filling(1)
    assert lays(long) > RUN_AT_MOST, lays(long)
    realm.stands_in(long, day)
    [wrote, count] = realm.run("once", "far-one").stdout.splitlines()
    assert wrote.startswith(f"wrote  {session(1)}  far-one  "), wrote
    past = f"makes a run {lays(long) - RUN_AT_MOST} bytes past the {RUN_AT_MOST} one carries"
    assert f"not laid back there: the line of {named(1)} {past}" in wrote, wrote
    assert count == "far-one  1 logs, 1 lines written, 1 not laid back there"
    assert far.humus() == {}
    # One that just fits makes a run the node carries, and is laid whole; the one before is
    # never tried again.
    whole, _ = filling(2)
    assert lays(whole) <= RUN_AT_MOST, lays(whole)
    realm.stands_in(whole, day)
    answered = realm.gather("far-one")["far-one"].logs
    logs = {log["session"]: (log["did"], log["laid"]) for log in answered}
    assert logs == {session(1): ("held", None), session(2): ("wrote", "laid")}
    assert far.humus() == {f"far-one/{day}": json.dumps(whole, ensure_ascii=True) + "\n"}


def a_line_a_machine_refuses_is_said_with_its_why(realm: Realm) -> None:
    # A line is laid once, so what a machine says as it refuses one is all that is ever
    # said of it: here, a humus that is a link, past which nothing is made.
    led = realm.machine("far-led")
    led.log(5, written=LONG_QUIET)
    (led.home / "aside").mkdir()
    (led.home / ".local/state").mkdir(parents=True, exist_ok=True)
    (led.home / ".local/state/humus").symlink_to(led.home / "aside")
    [said] = realm.gather("far-led")["far-led"].logs
    refused = f": the machine didn't say it took the line of {named(5)}, its humus is a link"
    assert (said["laid"], said["why"].endswith(refused)) == ("unlaid", True), said
    assert list((led.home / "aside").iterdir()) == []


def a_line_necromass_doesnt_say_it_wrote_is_said_not_laid(realm: Realm) -> None:
    # What necromass answers of a line it wrote is what is laid back, so one it answers
    # nothing of, or names no day's file for, is written, said and not laid.
    astray, a_day = "/a/humus/notes.jsonl", "/a/humus/2026-11-29.jsonl"
    for name, number, into in (
        ("far-mute", 1, None),
        ("far-astray", 2, astray),
        ("far-bare", 3, a_day),
    ):
        log = realm.machine(name).log(number, written=LONG_QUIET)
        line: dict[str, object] = {"session": session(number), "machine": name}
        line |= {"log": str(log), "log_bytes": log.stat().st_size}
        realm.stands_in(line, "2026-11-29.jsonl")
        # The last names a day and no line with it.
        answer = {"into": into, "line": line if into == astray else None} if into else {}
        (realm.root / "written").write_text(json.dumps(answer) + "\n")
        [wrote, count] = realm.run("once", name).stdout.splitlines()
        unsaid = f"not laid back there: necromass didn't say what it wrote of {named(number)}"
        assert wrote.endswith(unsaid), wrote
        assert count == f"{name}  1 logs, 1 lines written, 1 not laid back there"
        assert "lay" not in realm.asked_of(name), realm.asked_of(name)


def a_machine_being_let_go_leaves_every_line(realm: Realm) -> None:
    far = realm.machine("far-one")
    # One that ended as any does, one a park marked, and one nothing says has ended.
    far.log(1)
    far.closed(1, "signalled")
    far.log(2)
    far.closed(2, "parked")
    far.keep("park-workflow/parked", 2)
    far.log(3)
    # One still running there, written since the machine read its clock, and one the node
    # lists on a machine that stays.
    running = far.log(4, written=time.time() + 30)
    far.log(5, written=time.time() - 60)
    realm.machine("far-two")
    realm.running((4, "far-one"), (5, "far-two"))
    # Every one is read in the one pass, whatever a pass is told to stop at.
    leaving = realm.became("--leaving", "--by=a-tender", "--at-most=1", "far-one")
    became = {name[1]: did for name, did in leaving.items()}
    assert became == {
        session(1): "wrote",
        session(2): "wrote",
        session(3): "wrote",
        session(4): "wrote",
        session(5): "lives",
    }
    # Nothing is laid back on a machine that takes its humus with it.
    assert "lay" not in realm.asked_of("far-one"), realm.asked_of("far-one")
    assert far.humus() == {}
    # Who lets it go ended what still ran there, and nothing else.
    lines = {line["session"]: line for line in realm.humus("far-one")}
    ended = {number: lines[session(number)]["ended_by"] for number in (1, 2, 3, 4)}
    assert ended == {1: None, 2: None, 3: None, 4: "a-tender"}, ended
    assert lines[session(4)]["how"] == "ended by tending", lines[session(4)]
    # A log grown since it was listed, as one still running writes, is taken as listed.
    shutil.rmtree(realm.root / "humus")
    grown = base64.b64encode(zstd.compress(running.read_bytes())).decode()
    far.says("bytes", f"log {running.stat().st_size + 10} {int(time.time())}", grown, "end")
    for number in (1, 2, 3, 5):
        (far.sessions / named(number)).unlink()
    again = realm.became("--leaving", "--by=a-tender", "far-one")
    assert again == {("far-one", session(4)): "wrote"}
    # And one grown on a machine that stays is left for the pass after.
    shutil.rmtree(realm.root / "humus")
    realm.running()
    os.utime(running, (LONG_QUIET, LONG_QUIET))
    assert realm.became("far-one") == {("far-one", session(4)): "unsent"}


def a_machine_let_go_owing_a_line_is_said_by_how_it_ends(realm: Realm) -> None:
    # Whoever lets a machine go reads how this ends: a machine that isn't this one's, one
    # out of reach and one a log's line couldn't be written for each still owe a line.
    far = realm.machine("far-one")
    far.log(1)
    far.log(2)
    realm.machine("far-dark", reached=False)
    realm.machine("far-others", made_by="another-maker")
    realm.fails_on({2: "killed"})
    leaving = ("once", "--leaving", "--by=a-tender")
    left = realm.run(*leaving, "far-one", "far-dark", "far-others")
    owed = ["far-dark wasn't reached", "far-one holds 1 logs with no line here"]
    owed.append("far-others is no machine this one made")
    said = "x a machine being let go would take a line with it\n  " + "\n  ".join(owed) + "\n"
    assert (left.returncode, left.stderr) == (OWED, said), left
    # What could be written was, and said first.
    assert left.stdout.endswith("far-one  2 logs, 1 lines written\n"), left.stdout
    assert [line["session"] for line in realm.humus("far-one")] == [session(1)]
    # It ends so though nobody reads its answer: what is owed is worked out first.
    reads, writes = os.pipe()
    os.close(reads)
    try:
        deaf = subprocess.run(
            realm.asked(*leaving, "far-one", "far-dark"),
            stdout=writes,
            stderr=subprocess.PIPE,
            text=True,
            check=False,
            env=realm.around,
            cwd=realm.root,
            timeout=LONG,
        )
    finally:
        os.close(writes)
    said = "far-dark wasn't reached\n  far-one holds 1 logs with no line here\n"
    assert (deaf.returncode, deaf.stderr.endswith(said)) == (OWED, True), deaf
    # With nothing owed it ends as any pass does.
    (far.sessions / named(2)).unlink()
    assert realm.run(*leaving, "far-one").returncode == 0
    # A session the node lists as running, on no machine it names, may run on this one.
    far.log(3)
    realm.running((3, ""))
    unnamed = realm.run(*leaving, "far-one")
    said = "far-one holds 1 logs the node lists on no machine it names\n"
    assert (unnamed.returncode, unnamed.stderr.endswith(said)) == (OWED, True), unnamed
    # And a machine that lists no log, though the humus holds its lines, wasn't shown them.
    realm.running()
    for log in far.sessions.iterdir():
        log.unlink()
    bare = realm.run(*leaving, "far-one")
    said = "far-one lists no log, though one is known of there\n"
    assert (bare.returncode, bare.stderr.endswith(said)) == (OWED, True), bare
    # So does one the node lists a session on; one that never held any owes none.
    realm.machine("far-new")
    realm.running((4, "far-new"))
    assert realm.run(*leaving, "far-new").returncode == OWED
    realm.running()
    assert realm.run(*leaving, "far-new").returncode == 0


def the_gatherer_answers_as_a_command_does(realm: Realm) -> None:
    helped = realm.run("--help")
    assert helped.returncode == 0, helped.stderr
    wide = [line for line in helped.stdout.splitlines() if len(line) > WIDEST]
    assert wide == [], f"help runs past {WIDEST} cells: {wide}"
    assert realm.run("--version").stdout == "necromass-gather 1\n"
    for wrong in (
        realm.run("sweep"),
        realm.run("once", "../a-machine"),
        realm.run("watch"),
        realm.run("watch", "far-one", "--node=/nowhere"),
        realm.run("--at-most=-1"),
        realm.run("--leaving"),
        realm.run("once", "--leaving", "--by=a-tender"),
        realm.run("once", "far-one", "--leaving"),
        realm.run("watch", "--leaving", "--by=a-tender", "--node=/nowhere"),
        realm.run("once", "far-one", "--by=a-tender"),
        realm.run("once", "far-one", "--leaving", "--by=-x"),
    ):
        assert wrong.returncode == USAGE, wrong
        assert wrong.stderr.startswith("x necromass-gather was asked wrongly\n"), wrong.stderr
    # With no machine this one made, it says so and is done.
    assert realm.run().stdout == "no machine this one made\n"


def main() -> None:
    """Run each case over a realm of its own."""
    cases = [
        an_ended_cell_leaves_its_line_under_its_machines_name,
        only_a_machine_this_one_made_is_asked,
        only_an_ended_session_leaves_one,
        a_session_that_moved_leaves_no_line_where_it_left,
        another_machines_word_of_a_move_is_judged_each_pass,
        a_cell_a_later_log_carries_on_laid_a_septum,
        a_machine_out_of_reach_costs_no_other_its_lines,
        a_pass_fetches_only_so_many_and_the_next_the_rest,
        what_is_asked_about_many_sessions_goes_in_runs_that_fit,
        a_log_too_long_is_passed_over_until_the_bound_moves,
        what_a_machine_says_is_read_as_a_strangers,
        a_line_that_swells_is_unpacked_a_piece_at_a_time,
        a_machine_that_lacks_what_sends_a_log_says_so,
        a_header_after_a_file_that_is_no_log_is_of_no_log,
        a_log_necromass_fails_on_is_passed_over_and_costs_no_other,
        the_watch_goes_on_past_a_pass_that_fails_and_a_node_that_refuses,
        a_pass_of_every_machine_that_reaches_none_is_said_once,
        a_start_before_the_node_answers_gathers_once_it_does,
        what_the_watch_cant_finish_is_tried_so_often_and_said,
        a_gatherer_asked_to_stop_lets_go_what_it_fetched,
        it_gathers_when_the_node_says_a_session_elsewhere_ended,
        a_line_written_is_laid_back_where_its_cell_ended,
        what_is_laid_goes_only_into_a_day_of_the_machines_own_humus,
        a_line_is_laid_whole_or_not_said_to_be,
        a_line_that_cant_be_laid_back_is_said_once,
        a_line_a_machine_refuses_is_said_with_its_why,
        a_line_necromass_doesnt_say_it_wrote_is_said_not_laid,
        a_machine_being_let_go_leaves_every_line,
        a_machine_let_go_owing_a_line_is_said_by_how_it_ends,
        the_gatherer_answers_as_a_command_does,
    ]
    for case in cases:
        with tempfile.TemporaryDirectory() as root:
            case(Realm(sys.argv[1], sys.argv[2], sys.argv[3], Path(root)))
        print(f"ok  {case.__name__}")


if __name__ == "__main__":
    main()
