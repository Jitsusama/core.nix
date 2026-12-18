"""Run necromass-gather over machines made up as the harness leaves them, for checks.nix.

Each case makes the folders a machine another made keeps, pi's logs and the harness's
records, presences and park marks, has node-stand-in.sh answer for the node and run what a
machine is asked in that machine's folder, where necromass is the program its login finds
by that name, runs the gatherer as built, and reads the humus it filed each machine's
lines in, the humus each machine's own necromass wrote, and what the gatherer answered.
Long because every case
shares the one made-up realm and the makers of its machines, which a split would copy into
each part.

usage: gather-test.py NECROMASS-GATHER NECROMASS NODE-STAND-IN.SH
"""

from __future__ import annotations

import base64
import contextlib
import json
import os
import re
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
from dataclasses import dataclass
from datetime import UTC, datetime
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Iterator, Mapping
    from typing import Any

USAGE = 64
# How the watch ends where it ended itself, and the bytes of one machine's answers in a
# pass past which it does.
OVER = 70
STOPS_PAST = 1 << 20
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
# The most logs the gatherer takes of one machine's listing, and of a run's last
# complaint said whole.
LISTED_AT_MOST = 5_000
LAST_AT_MOST = 1200
# The most one answer of a machine's may hold, in bytes and in lines, the longest line of
# one, and the longest line taken into the humus.
ANSWER_AT_MOST = 2 << 20
LINES_AT_MOST = 20_000
LINE_AT_MOST = 128 << 10
TAKEN_AT_MOST = 64 << 10
# How many sessions one ask is about, and how long a machine's necromass is given a log.
ABOUT_AT_MOST = 8
READ_WITHIN = 120
# More than a listing of one log comes to, and than the script a machine is sent does.
LISTING = 1024
SCRIPT = 4096
# How a machine ends an ask it can't answer for want of a program, how its necromass ends
# when stopped for running past its time, and how much is said of what that complained of.
LACKS = 69
STOPPED = 124
COMPLAINT = 4096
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
# What a machine says whose fence lets a run read none of its session logs, and what one
# is out of reach for whose image lays no necromass.
HIDDEN = "it lets this run read none of its session logs"
UNSHOWN = "it lists no log, though one is known of there"
ELSEWHERE = "it lists no log of the run's own account, and another's home there holds one"
BARE = "it has no necromass to read its logs with"
UNLISTED = "the node named no such machine as its pass began"
# A pause long enough to tell from none, and short enough to sit out several of.
PAUSE = 0.4


def session(number: int) -> str:
    """Name a session as pi does, by a number of the test's."""
    return f"01a24279-75d8-7289-8f1f-{number:012x}"


def named(number: int) -> str:
    """Name a session's log as pi does: when it began, then its id."""
    return f"2026-11-29T19-50-00-000Z_{session(number)}.jsonl"


def stamp(at: float) -> str:
    """Write a moment as the harness does."""
    return datetime.fromtimestamp(at, UTC).isoformat().replace("+00:00", "Z")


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
    """A machine another made: its login's home, as the stand-in runs things in it.

    The folder that home lies in holds every account's on that machine.
    """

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

    def told(self, number: int, at: float, left: int) -> dict[str, object]:
        """Have the harness's record of readings here hold what a session was told, and give it.

        As its line carries it: when it was said, and what was undelivered and left open.
        """
        kept: dict[str, object] = {"at": stamp(at), "undelivered": 1, "open": left}
        said = {"kind": "reading", "session": session(number), "cell": "A-CELL", "when": "idle"}
        day = self.home / ".local/state/pi/agentic-harness.pi/readings" / f"{stamp(at)[:10]}.jsonl"
        day.parent.mkdir(parents=True, exist_ok=True)
        with day.open("a") as record:
            record.write(json.dumps(said | kept) + "\n")
        return kept

    def ended_itself(self, number: int, at: float) -> dict[str, object]:
        """Have the harness's fallow record here hold a session's own end, and give it.

        As its line carries it: when, by which cell, and where what it held went.
        """
        kept: dict[str, object] = {"at": stamp(at), "cell": "A-CELL", "put_by": "web"}
        kept |= {"taken_by": "B-CELL", "his_say": 0}
        said = {"kind": "end", "session": session(number), "by": "itself", "quest": QUEST}
        day = self.home / ".local/state/pi/agentic-harness.pi/fallow" / f"{stamp(at)[:10]}.jsonl"
        day.parent.mkdir(parents=True, exist_ok=True)
        with day.open("a") as record:
            record.write(json.dumps(said | kept | {"put_to": ["B-CELL"]}) + "\n")
        return kept | {"put_to": 1}

    def stands(self, said: Mapping[str, object] | str) -> None:
        """Have the node say how sessions stand here: these, or words that are none."""
        answer = said if isinstance(said, str) else json.dumps(said)
        (self.home / "stands.says").write_text(f"{answer}\n")
        (self.home / "stands.refuses").unlink(missing_ok=True)

    def refuses(self, why: str) -> None:
        """Have the node refuse to say how sessions stand here, in these words."""
        (self.home / "stands.refuses").write_text(f"{why}\n")

    def stood(self) -> list[str]:
        """Give each ask the node got of how sessions stand here, as it was worded."""
        asked = self.home / "stands.asked"
        return asked.read_text().splitlines() if asked.exists() else []

    def summed(self, named: str, held: Mapping[str, object] | bytes) -> Path:
        """Have the harness here hold a file among its days' sums of idle cells, and give it."""
        path = self.home / ".local/state/pi/agentic-harness.pi/idle-day" / named
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(held if isinstance(held, bytes) else json.dumps(held).encode())
        return path

    def says(self, what: str, *lines: str, once: bool = False) -> None:
        """Have this machine answer `what` with these lines, whatever it is asked.

        Said `once`, it answers so the next time alone, and as itself after.
        """
        answer = self.home / f"{what}.{'once' if once else 'says'}"
        answer.write_text("".join(line + "\n" for line in lines))

    def lists(self, *logs: str) -> list[str]:
        """Give what this machine lists before its logs, then these lines for them."""
        placed = ["reader /a/necromass", f"home {self.sessions}", f"now {int(time.time())}"]
        return [*placed, *logs]

    def humus(self) -> dict[str, str]:
        """Give each file of this machine's own humus as it reads, by its place there."""
        return days_of(self.home / ".local/state/humus")


@dataclass
class Answered:
    """What a pass answered of one machine: whether it was reached, and each log's fate."""

    reached: bool
    why: str | None
    logs: list[dict[str, str]]
    # How many asks the pass made of it, how many bytes they answered, and their seconds.
    asks: int = 0
    took: int = 0
    seconds: float = 0.0


@dataclass
class Realm:
    """The machines a node knows, the sessions it lists, and the gatherer run over them."""

    gatherer: str
    # The necromass every machine's login finds, as built.
    necromass: str
    node: str
    root: Path
    # Where a machine's login finds its programs: necromass first, then where the test does.
    path: str = ""

    def __post_init__(self) -> None:
        """Start with no machine and no session running, and necromass where a login looks."""
        self.path = f"{self.root / 'bin'}:{os.environ['PATH']}"
        (self.root / "bin").mkdir()
        self.reads_with(self.necromass)
        (self.root / "machines.json").write_text(json.dumps({"Ok": {"Machines": []}}))
        self.running()

    def reads_with(self, program: str | None) -> None:
        """Have every machine's login find this program as necromass, or none."""
        found = self.root / "bin/necromass"
        beside = found.with_name("necromass-next")
        beside.unlink(missing_ok=True)
        if program is None:
            found.unlink(missing_ok=True)
            return
        # Put in place whole, since a watch may be running the one before it.
        beside.symlink_to(program)
        beside.replace(found)

    def machine(
        self, name: str, made_by: str = MAKER, *, reached: bool = True, state: str = "ready"
    ) -> Far:
        """Add a machine to those the node knows, made by this one unless said otherwise.

        Listed as taking work, unless another state is said.
        """
        known = json.loads((self.root / "machines.json").read_text())
        known["Ok"]["Machines"].append({"name": name, "made_by": made_by, "state": state})
        (self.root / "machines.json").write_text(json.dumps(known))
        far = Far(name, self.root / "far" / name / "login")
        if reached:
            far.sessions.mkdir(parents=True)
        return far

    def lists_in_turn(
        self, *lists: Mapping[str, str], booted: Mapping[str, str] | None = None
    ) -> None:
        """Have the node list its machines so, each in its state, one list at each ask from now.

        The last stands for every ask after it, and says of each machine named as booted
        when it was. They are put in place together, since a watch may be asking as they
        are laid.
        """
        staged = self.root / "machines.staged"
        staged.mkdir()
        for turn, states in enumerate(lists):
            says = (booted or {}) if turn == len(lists) - 1 else {}
            rows = [
                {"name": name, "made_by": MAKER, "state": state}
                | ({"booted": {"at": says[name]}} if name in says else {})
                for name, state in states.items()
            ]
            (staged / f"{turn:03}").write_text(json.dumps({"Ok": {"Machines": rows}}))
        then = self.root / "machines.then"
        if then.exists():
            then.rmdir()
        staged.rename(then)

    def passed(self, machine: str) -> dict[str, Any]:
        """Give what is kept of a machine's last pass, without when it was."""
        kept: dict[str, Any] = json.loads(
            (self.root / "kept/passes" / f"{machine}.json").read_text()
        )
        at = kept.pop("at")
        assert re.fullmatch(r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ", at), f"its pass was kept as at {at}"
        return kept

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
        script = ["#!/bin/sh", 'case "$2" in', *arms, "esac", f'exec {self.necromass} "$@"']
        # Put in place whole, since a watch may be running the one before it.
        beside = failing.with_name("necromass-failing-next")
        beside.write_text("".join(line + "\n" for line in script))
        beside.chmod(beside.stat().st_mode | stat.S_IXUSR)
        beside.replace(failing)
        self.reads_with(str(failing))

    def asked(self, *words: str) -> list[str]:
        """Give the gatherer's command line, with every place the test's own.

        And no pause between machines, unless these words say one.
        """
        places = {"humus": "humus", "state": "kept", "sessions": "own-sessions"}
        told = [f"--{name}={self.root / folder}" for name, folder in places.items()]
        told += [f"--made-by={MAKER}", f"--mycelium={self.node}"]
        told += [] if any(word.startswith("--pause") for word in words) else ["--pause=0"]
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
            one["machine"]: Answered(
                one["reached"], one["why"], one["logs"], one["asks"], one["bytes"], one["seconds"]
            )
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

    def stands_in(self, line: Mapping[str, object] | None, day: str | None) -> None:
        """Have a stand-in answer this line for every log, in place of a machine's necromass.

        It answers as necromass does of a line it filed under that day, and writes nothing,
        so a case can hold a machine's answer to what the real one would never say.
        """
        written = {"schema": "necromass.written/1", "into": f"/a/humus/{day}", "line": line}
        if day is None:
            del written["into"]
        (self.root / "written").write_text(json.dumps(written, ensure_ascii=True) + "\n")
        script = self.root / "necromass-stand-in"
        said = [f"#!{shutil.which('sh')}", f"cat {self.root}/written"]
        script.write_text("".join(f"{one}\n" for one in said))
        script.chmod(0o755)
        self.reads_with(str(script))

    def counts_pains(self, ends: str = "exit 0") -> tuple[str, str, str]:
        """Stand a program in for what runs the machine's count of pains, and give how it's named.

        It keeps each pain it is told as a line, and then ends as these words say.
        """
        runs, count = self.root / "bin/runs-the-count", self.root / "the-count"
        kept = f'echo "$*" >> "{self.root}/pains"'
        runs.write_text(f"#!{shutil.which('sh')}\n{kept}\n{ends}\n")
        runs.chmod(0o755)
        count.touch()
        return "--says-pain", str(runs), str(count)

    def pained(self) -> list[str]:
        """Give each pain the count was told, in order, held to how the harness's takes one."""
        kept = self.root / "pains"
        opens = f"--disable-warning=MODULE_TYPELESS_PACKAGE_JSON {self.root / 'the-count'} "
        opens += "met failed necromass-gather "
        told = kept.read_text().splitlines() if kept.exists() else []
        assert all(line.startswith(opens) for line in told), told
        return [line.removeprefix(opens) for line in told]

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
    became = realm.became()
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
        # Where it lies on its own machine, which is where it was read.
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
    # Nothing of a log is kept here, only what each machine's pass came to, and nothing is
    # filed under this machine's own name.
    left = sorted(path.name for path in (realm.root / "kept").iterdir())
    assert left == ["passes"], f"a pass left {left} behind it"
    assert realm.humus(MAKER) == []
    # The machine's own necromass wrote each line where its cell ended, as it stands here,
    # where the next cell on its quest there reads it.
    assert far.humus() == days_of(realm.root / "humus")
    # Asked again, it has nothing read: the humus has both lines.
    assert set(realm.became().values()) == {"held"}
    asked = ["lists", "about", "reads", "reads", "lists"]
    assert realm.asked_of("far-one") == asked, realm.asked_of("far-one")
    assert len(realm.humus("far-one")) == len(lines)


def no_log_crosses_and_what_a_pass_took_is_said(realm: Realm) -> None:
    far = realm.machine("far-one")
    # A log of megabytes, as a long session leaves.
    log = far.log(1, turns=20_000, written=LONG_QUIET)
    assert log.stat().st_size > 4 << 20, log.stat().st_size
    one = realm.gather()["far-one"]
    assert [log["did"] for log in one.logs] == ["wrote"], one
    # What was listed, what the machine kept of its session and its line: three asks, and
    # no more of the log than its line.
    assert realm.asked_of("far-one") == ["lists", "about", "reads"]
    assert (one.asks, 0 < one.took < TAKEN_AT_MOST) == (3, True), one
    # It is said with the machine's count, and a pass that reads nothing says that too.
    [count] = realm.run().stdout.splitlines()
    start, _, took = count.partition(" written, ")
    assert start == "far-one  1 logs, 0 lines", count
    bytes_taken, _, asks = took.partition(" bytes taken in ")
    asks, _, seconds = asks.partition(" and ")
    assert (asks, 0 < int(bytes_taken) < LISTING) == ("1 asks", True), count
    assert re.fullmatch(r"\d+\.\d seconds", seconds), count
    assert 0 < one.seconds < LONG, one
    # The script is a word of every run, and holds nothing that packs or sends a log.
    sent = (realm.root / "sent").read_text()
    carriers = [word for word in ("zstd", "cat ", "bytes", "lay") if word in sent]
    assert carriers == [], f"the script a machine is sent still holds {carriers}"
    assert len(sent) < SCRIPT, len(sent)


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
    other.says("lists", *other.lists(claim), "end")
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


def a_cell_a_later_log_beside_it_carries_on_laid_a_septum(realm: Realm) -> None:
    far = realm.machine("far-one")
    far.log(1)
    far.closed(1, "signalled")
    # The log that carries it on lies beside it, and its session still runs.
    far.log(2, carries_on=1, written=time.time() - 60)
    # One carried on by a log on another machine is read without that log beside it, and
    # ended as its own machine's record says.
    far.log(3)
    far.closed(3, "signalled")
    realm.machine("far-two").log(4, carries_on=3, written=time.time() - 60)
    realm.running((2, "far-one"), (4, "far-two"))
    became = realm.became()
    assert (became["far-one", session(1)], became["far-one", session(3)]) == ("wrote", "wrote")
    how = {line["session"]: line["how"] for line in realm.humus("far-one")}
    assert (how[session(1)], how[session(3)] != "septum") == ("septum", True), how


def a_machine_that_minds_work_is_asked_again_as_tolerating_it(realm: Realm) -> None:
    # One being emptied takes only work that tolerates what it minds, by each key.
    far = realm.machine("far-one")
    far.log(1, written=LONG_QUIET)
    (far.home / "minds").write_text("stepping\nleaving-soon\n")
    # The gatherer only reads there: refused once, it asks again saying it tolerates
    # both, and says so in every ask of that machine after, each made once.
    assert realm.became("far-one") == {("far-one", session(1)): "wrote"}
    assert realm.asked_of("far-one") == ["lists", "lists", "about", "reads"]
    assert [line["session"] for line in realm.humus("far-one")] == [session(1)]
    # One that minds more than its refusal names a flag for stays out of reach, asked
    # twice and no more, and the node's words are said whole: what they rest on, and the
    # cause last.
    (far.home / "minds").write_text("stepping\nNEVER LIFTED\n")
    (realm.root / "ran").unlink()
    out = realm.gather()["far-one"]
    cause = "being emptied: ask again with --tolerate NEVER LIFTED"
    begins = "mycelium: the person's run naming a room made for agents is sent there"
    told = (out.reached, str(out.why).startswith(begins), str(out.why).endswith(cause))
    assert told == (False, True, True), out
    assert realm.asked_of("far-one") == ["lists", "lists"], realm.asked_of("far-one")
    # One kept for trials of a node's build is refused by its own node, in the words of a
    # run refused and of what it minds at once: the watch asks it again as tolerating
    # that, and where it minds more than it names a flag for says it out of reach. It ends
    # itself for neither, as it does for a run refused that names nothing to tolerate.
    (far.home / "minds.there").touch()
    far.log(2, written=LONG_QUIET)
    there = "mycelium: far-one refused the run: nowhere: far-one takes only work"
    with watched(realm, "--json") as watching:
        [unlifted] = watching.passed()
        why = str(unlifted["why"])
        assert (unlifted["reached"], why.startswith(there)) == (False, True), unlifted
        assert why.endswith("ask again with --tolerate NEVER LIFTED"), unlifted
        assert watching.process.poll() is None, "the watch ended on a machine that minds work"
    (far.home / "minds").write_text("stepping\n")
    with watched(realm, "--json") as watching:
        [read] = watching.passed()
        assert fates(read) == {session(1): "held", session(2): "wrote"}, read
        assert watching.process.poll() is None, "the watch ended on a machine that minds work"


def a_machine_being_emptied_is_read_though_its_refusal_names_no_flag(realm: Realm) -> None:
    # One being emptied refuses work by a key its refusal tells no flag for, and is the
    # machine let go next: every ask says it tolerates that unasked, so none is refused.
    far = realm.machine("far-one")
    far.log(1, written=LONG_QUIET)
    (far.home / "minds").write_text("cordoned\n")
    assert realm.became("far-one") == {("far-one", session(1)): "wrote"}
    assert realm.asked_of("far-one") == ["lists", "about", "reads"], realm.asked_of("far-one")
    assert [line["session"] for line in realm.humus("far-one")] == [session(1)]
    # So does one whose work disk is too full to take new work, which a keeper would let
    # go: it is read all the same, and with it what else it minds, by the flag it names.
    full = realm.machine("far-full")
    full.log(2, written=LONG_QUIET)
    full.log(3, written=LONG_QUIET - 5)
    (full.home / "minds").write_text("disk-full\nstepping\n")
    # A log whose line that machine's own humus has no room for is that log's, unwritten,
    # and the log beside it is read all the same.
    realm.fails_on({3: "x its necromass couldn\\047t be written\\n  no room"})
    read = realm.gather("far-full")["far-full"]
    logs = {log["session"]: (log["did"], log["why"]) for log in read.logs}
    assert (read.reached, logs[session(3)]) == (True, ("unwritten", "no room")), read
    assert logs[session(2)][0] == "wrote", logs
    assert [line["session"] for line in realm.humus("far-full")] == [session(2)]
    # Its first ask is refused for what it names a flag for, and asked again saying so.
    asked = realm.asked_of("far-full")
    assert asked[:3] == ["lists", "lists", "about"], asked


def a_machine_out_of_reach_costs_no_other_its_lines(realm: Realm) -> None:
    realm.machine("far-gone", reached=False)
    realm.machine("far-one").log(1, written=LONG_QUIET)
    # One that lists two ended logs and is lost as it answers for the first.
    lost = realm.machine("far-lost")
    sizes = {lost.log(number, written=LONG_QUIET).stat().st_size for number in (2, 3)}
    lost.says("reads", *(f"log {size} {int(LONG_QUIET)}" for size in sizes))
    machines = realm.gather()
    unreached = "mycelium: no machine far-gone is in reach"
    gone = machines["far-gone"]
    assert (gone.reached, gone.why, gone.logs, gone.asks) == (False, unreached, [], 1), gone
    fates = {(log["did"], log["why"]) for log in machines["far-lost"].logs}
    # The first it didn't answer for is that log's alone, and the second running is the
    # machine's.
    unended = "its answer ended before it said so"
    unsent = {f"the machine didn't answer for it: {unended}"}
    unsent.add(f"the machine went out of reach: {unended}")
    assert fates == {("unsent", why) for why in unsent}, fates
    assert realm.asked_of("far-lost") == ["lists", "about", "reads", "reads"]
    assert [line["session"] for line in realm.humus("far-one")] == [session(1)]
    said = realm.run().stdout.splitlines()
    assert said[0] == f"unreached  far-gone  {unreached}", said
    assert said[-1].startswith("far-one  1 logs, 0 lines written, "), said
    # What each machine's last pass came to is kept for whoever would let it go: whether
    # it was reached and how many logs became what, and no word any machine said.
    kept = {"schema": "necromass.pass/1", "bare": False, "leaving": False, "unnamed": 0}
    kept |= {"untaken": 0}
    none = {"machine": "far-gone", "reached": False, "logs": 0, "became": {}, "owed": 0}
    assert realm.passed("far-gone") == kept | none, realm.passed("far-gone")
    lost_to = {"machine": "far-lost", "reached": True, "logs": 2, "became": {"unsent": 2}}
    assert realm.passed("far-lost") == kept | lost_to | {"owed": 2}, realm.passed("far-lost")
    held = {"machine": "far-one", "reached": True, "logs": 1, "became": {"held": 1}, "owed": 0}
    assert realm.passed("far-one") == kept | held, realm.passed("far-one")
    # One whose fence lets its maker's run list none of its logs says so, and is no machine
    # with none.
    fenced = realm.machine("far-fenced")
    fenced.log(6, written=LONG_QUIET)
    fenced.sessions.chmod(0)
    try:
        hidden = realm.gather("far-fenced")["far-fenced"]
        assert (hidden.reached, hidden.why, hidden.logs) == (False, HIDDEN, []), hidden
    finally:
        fenced.sessions.chmod(0o700)
    # One log a machine fails to answer for costs the log after it nothing.
    slow = realm.machine("far-slow")
    sizes = {slow.log(number, written=LONG_QUIET + number).stat().st_size for number in (4, 5)}
    slow.says("reads", *(f"log {size} {int(LONG_QUIET + 5)}" for size in sizes), once=True)
    slowly = realm.became("far-slow")
    assert slowly == {("far-slow", session(5)): "unsent", ("far-slow", session(4)): "wrote"}


def a_machine_that_shows_no_log_where_one_is_known_is_out_of_reach(realm: Realm) -> None:
    # A node that runs the ask under an account of its own answers whole, and lists
    # another folder than the sessions': a pass that called that reached would keep that
    # every log there was read.
    far = realm.machine("far-one")
    far.log(1, written=LONG_QUIET)
    assert realm.became("far-one") == {("far-one", session(1)): "wrote"}
    for log in far.sessions.iterdir():
        log.unlink()
    # The humus holds a line of it, so one is known of there.
    shown = realm.gather("far-one")["far-one"]
    assert (shown.reached, shown.why, shown.logs) == (False, UNSHOWN, []), shown
    kept = {"schema": "necromass.pass/1", "machine": "far-one", "reached": False}
    kept |= {"bare": False, "leaving": False, "logs": 0, "became": {}, "owed": 0}
    kept |= {"unnamed": 0, "untaken": 0}
    assert realm.passed("far-one") == kept, realm.passed("far-one")
    said = realm.run("once", "far-one").stdout
    assert said == f"unreached  far-one  {UNSHOWN}\n", said
    # So is one the node lists a session on, and one nothing is known of holds none.
    realm.machine("far-new")
    realm.running((2, "far-new"))
    listed = realm.gather("far-new")["far-new"]
    assert (listed.reached, listed.why) == (False, UNSHOWN), listed
    realm.running()
    fresh = realm.gather("far-new")["far-new"]
    assert (fresh.reached, fresh.why, fresh.logs) == (True, None, []), fresh
    # Once it shows its logs again it is read as any is.
    far.log(3, written=LONG_QUIET)
    assert realm.became("far-one") == {("far-one", session(3)): "wrote"}


def a_machine_whose_logs_lie_in_another_accounts_home_is_out_of_reach(realm: Realm) -> None:
    # Nothing is known here of this machine, and its node ran the ask as an account of its
    # own, whose home holds no log: the sessions' home beside it holds one.
    far = realm.machine("far-one")
    theirs = Far("far-one", far.home.parent / "sessions-account")
    theirs.log(1, written=LONG_QUIET)
    shown = realm.gather("far-one")["far-one"]
    assert (shown.reached, shown.why, shown.logs) == (False, ELSEWHERE, []), shown
    assert realm.passed("far-one")["reached"] is False, realm.passed("far-one")
    assert realm.asked_of("far-one") == ["lists"], realm.asked_of("far-one")
    # A machine being let go so owes its lines, and no line of that log came here.
    left = realm.run("once", "--leaving", "--by=a-tender", "far-one")
    owed = "far-one wasn't reached\n"
    assert (left.returncode, left.stderr.endswith(owed)) == (OWED, True), left
    assert realm.humus("far-one") == []
    # A home beside it that holds no log says nothing of it, and neither does one that
    # holds logs once the run's own account lists one.
    (theirs.sessions / named(1)).unlink()
    none = realm.gather("far-one")["far-one"]
    assert (none.reached, none.why, none.logs) == (True, None, []), none
    theirs.log(2, written=LONG_QUIET)
    far.log(3, written=LONG_QUIET)
    assert realm.became("far-one") == {("far-one", session(3)): "wrote"}


def a_pass_reads_only_so_many_and_the_next_the_rest(realm: Realm) -> None:
    far = realm.machine("far-one")
    for number in (1, 2, 3):
        far.log(number, written=LONG_QUIET + number)
    first = {name[1]: did for name, did in realm.became("--at-most=2").items()}
    # The newest come first, as the ends a tender most wants.
    assert first == {session(1): "later", session(2): "wrote", session(3): "wrote"}
    second = {name[1]: did for name, did in realm.became("--at-most=2").items()}
    assert second == {session(1): "wrote", session(2): "held", session(3): "held"}
    # Only a log read counts: one left alone, though newer, takes no ended log's place.
    far.log(4, written=LONG_QUIET + 4)
    far.keep("park-workflow/parked", 4)
    far.log(5, written=LONG_QUIET)
    third = {name[1]: did for name, did in realm.became("--at-most=1").items()}
    assert (third[session(4)], third[session(5)]) == ("dormant", "wrote"), third
    # Unless told, a pass reads eight on a machine, and says why the rest wait.
    for number in range(6, 16):
        far.log(number, written=LONG_QUIET - number)
    logs = realm.gather()["far-one"].logs
    fates = sorted((log["did"], log["why"]) for log in logs if log["did"] not in {"held", "wrote"})
    assert fates == [("dormant", fates[0][1]), *[("later", "a pass reads 8 on a machine")] * 2]
    assert realm.asked_of("far-one").count("reads") == 4 + 8, realm.asked_of("far-one")


def what_is_asked_about_many_sessions_goes_a_few_at_a_time(realm: Realm) -> None:
    far = realm.machine("far-one")
    # More sessions than one ask is about, none said to have ended but the last, which
    # the third ask is about.
    many = range(1, 2 * ABOUT_AT_MOST + 2)
    for number in many:
        far.log(number, turns=0, written=ENDED + number)
    far.closed(1, at=ENDED + 5)
    became = {name[1]: did for name, did in realm.became("--at-most=0").items()}
    assert realm.asked_of("far-one") == ["lists", "about", "about", "about", "reads"]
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
    # Nothing is kept of it, so a pass given a longer bound has it read.
    assert realm.became() == {("far-one", session(1)): "wrote"}


def what_a_machine_says_is_read_as_a_strangers(realm: Realm) -> None:
    far = realm.machine("far-one")
    quiet = int(LONG_QUIET)
    listed = far.lists()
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
    # What its necromass is said to have ended as, in no shape that is one, and what it
    # complained of in what is no base64: each is that log's, and none is taken for a line.
    for ended, why in (("ended x", "didn't say how its necromass ended"), ("ended 1", "ended 1")):
        far.says("reads", f"log 30 {quiet}", '{"line": {}}', ended, "said !!", "end")
        [one] = realm.gather()["far-one"].logs
        assert (one["session"], why in one["why"]) == (session(1), True), one
    # One it says was written since it was listed, one it says is gone, and nothing at all.
    unsaid = "the machine said nothing of the log"
    for first, why in (
        ([f"log 31 {quiet}"], "it has been written since it was listed"),
        (["gone"], "it is gone from there"),
        ([], unsaid),
        (["log one two"], unsaid),
    ):
        far.says("reads", *first, "end")
        [one] = realm.gather()["far-one"].logs
        assert (one["did"], one["why"]) == ("unsent", why), one
    # An answer that never says it ended is of a machine out of reach.
    counted = realm.run().stdout.splitlines()[-1]
    files = "far-one  1 logs, 0 lines written, 6 files not named as a log is, "
    assert counted.startswith(files), counted
    far.says("lists", *listed)
    assert realm.gather()["far-one"].reached is False, "an answer with no end was taken whole"
    # One that says its logs lie somewhere longer than any path is has said nowhere, and one
    # that names no necromass, or one by no path, has said none.
    unplaced = "it didn't say where its logs lie, its clock or its necromass"
    for at, said in ((1, f"home /{'a' * 5000}"), (0, "reader necromass"), (0, "reader /a b")):
        wrong = [*listed[:at], said, *listed[at + 1 : 3]]
        far.says("lists", *wrong, f"log 30 {quiet} {named(1)}", "end")
        nowhere = realm.gather()["far-one"]
        assert (nowhere.reached, nowhere.why) == (False, unplaced), nowhere
    assert realm.humus("far-one") == []


def an_answer_past_what_one_may_hold_is_left_unread(realm: Realm) -> None:
    far = realm.machine("far-one")
    quiet = int(LONG_QUIET)
    listed = far.lists()
    # One that lists more logs than any machine holds is of a machine out of reach.
    many = [f"log 1 {quiet} {named(number)}" for number in range(LISTED_AT_MOST + 1)]
    far.says("lists", *listed, *many, "end")
    over = realm.gather()["far-one"]
    assert (over.reached, over.why) == (False, f"it listed more than {LISTED_AT_MOST} logs")
    # A line longer than any it is asked for is never read whole.
    far.says("lists", "x" * (3 << 20))
    cut = realm.gather()["far-one"]
    assert cut.why == "it answered a line too long, or one cut short", cut.why
    # Nor is an answer of more bytes than one may hold, or of more lines: the rest is left
    # unread, and how much was taken is said.
    line = "x" * (LINE_AT_MOST - 2)
    for lines in ([line] * (ANSWER_AT_MOST // LINE_AT_MOST + 8), ["x"] * (LINES_AT_MOST + 8)):
        far.says("lists", *lines, "end")
        past = realm.gather()["far-one"]
        most = f"it answered more than the {ANSWER_AT_MOST} bytes and {LINES_AT_MOST} lines"
        assert (past.reached, str(past.why).startswith(most)) == (False, True), past
        assert str(past.why).endswith("were taken and the rest left unread"), past
        size = sum(len(one) + 1 for one in lines)
        assert 0 < past.took < min(size, ANSWER_AT_MOST + LINE_AT_MOST), past
    # One cut short by a run that died is said by that run's own complaint.
    (far.home / "lists.says").write_text(f"{listed[0]}\nlog 30")
    (far.home / "lists.dies").write_text("mycelium: the machine dropped the run\n")
    died = realm.gather()["far-one"]
    assert died.why == "mycelium: the machine dropped the run", died.why
    (far.home / "lists.dies").unlink()
    # What it chose of a failed run's last words is said with nothing a terminal acts on,
    # and however much it complained before them fills no file here.
    # A last line is said whole.
    whole = "mycelium: " + "x" * (LAST_AT_MOST - 40) + ", and nowhere: the cause"
    (far.home / "complaint").write_text(f"it goes on\n{whole}\n")
    assert realm.gather()["far-one"].why == whole
    # Of one too long its end is said, from where a clause of it begins, and said to be
    # the end: the node says the cause last.
    last = "x" * LAST_AT_MOST + " its head, and nowhere: the cause \x1b[31mred\x07"
    (far.home / "complaint").write_text("it goes on\n" * (4 * SMALL // 11) + last + "\n")
    words = "the end of what it said: and nowhere: the cause ?[31mred?"
    assert limited(realm, SMALL, resource.RLIMIT_FSIZE).why == words
    said = realm.run().stdout
    assert said == f"unreached  far-one  {words}\n", said
    assert realm.humus("far-one") == []
    strays = sorted(path.name for path in realm.root.iterdir())
    kept = ["bin", "far", "kept", "machines.json", "ran", "sent", "sessions.json"]
    assert strays == kept, strays


def a_line_is_taken_only_as_the_line_it_was_asked_for(realm: Realm) -> None:
    far = realm.machine("far-one")
    log = far.log(1, written=LONG_QUIET)
    size, day = log.stat().st_size, "2026-11-29.jsonl"
    whole: dict[str, object] = {"session": session(1), "log": str(log), "log_bytes": size}

    def answered(line: Mapping[str, object] | None, into: str | None = day) -> dict[str, str]:
        """Have the machine's necromass answer this line, gather, and give what became."""
        realm.stands_in(line, into)
        [one] = realm.gather()["far-one"].logs
        return one

    # A line of another session, of another log, or of that log at another size is none of
    # the log asked of, and neither is one a list or a word stands in for.
    other = "its necromass answered for another log"
    for wrong, why in (
        ({"session": session(2)}, other),
        ({"log": f"/elsewhere/{named(2)}"}, other),
        ({"log": None}, other),
        ({"log_bytes": size + 1}, "its necromass answered for a log of another size"),
        ({"log_bytes": str(size)}, "its necromass answered for a log of another size"),
        ({"title": float("nan")}, "its line holds what no line may"),
    ):
        one = answered(whole | wrong)
        assert (one["did"], one["why"]) == ("unread", why), one
        # Kept for as long as that necromass is the one the machine has, so the pass after
        # asks nothing of the log; here each is another answer of the one stand-in.
        (realm.root / "kept/far-one.json").unlink()
    # One longer than a line may be is that log's too, and said by its length.
    long = answered(whole | {"title": "x" * TAKEN_AT_MOST})
    assert long["did"] == "unread", long
    assert long["why"].endswith(f" bytes, past the {TAKEN_AT_MOST} one may be"), long
    (realm.root / "kept/far-one.json").unlink()
    # An answer that names no line, or no day's file for it, says nothing it wrote: tried
    # so many times, and then left for as long as that necromass is the one there.
    unsaid = "its necromass didn't say what it wrote"
    for line, into in ((None, day), (whole, "notes.jsonl"), (whole, "../../a-day"), (whole, None)):
        before = realm.asked_of("far-one").count("reads")
        for _ in range(TRIES + 1):
            one = answered(line, into)
            assert (one["did"], one["why"]) == ("unwritten", unsaid), one
        tried = realm.asked_of("far-one").count("reads") - before
        assert tried == TRIES, f"a log its necromass said nothing of was read {tried} times"
        (realm.root / "kept/far-one.json").unlink()
    assert realm.humus("far-one") == []
    assert days_of(realm.root / "humus") == {}
    # What is taken is the line's known fields alone, under the machine the node's run
    # reached, whatever machine the line names and whatever else it holds; and what is
    # said of it holds no line of the machine's choosing, and nothing a terminal acts on.
    chosen = {"how": "quit\nwrote  a-line\x1b[31m", "ended": "then\x07"}
    forged = whole | chosen | {"machine": MAKER, "smuggled": {"a": ["b"]}, "v": 3}
    one = answered(forged)
    assert (one["did"], one["why"]) == ("wrote", "quit?wrote  a-line?[31m, ended then?"), one
    kept = {"session": session(1), "log": str(log), "log_bytes": size, "machine": "far-one"}
    assert realm.humus("far-one") == [kept | chosen | {"v": 3}]
    assert list(days_of(realm.root / "humus")) == [f"far-one/{day}"]
    # And a machine the node names as this one is named is never asked: its lines would
    # stand among this machine's own cells'.
    here = socket.gethostname().split(".", 1)[0]
    realm.machine(here).log(3, written=LONG_QUIET)
    assert list(realm.gather()) == ["far-one"]
    assert realm.asked_of(here) == []
    assert realm.humus(here) == []


def a_machine_with_no_necromass_is_asked_nothing_more(realm: Realm) -> None:
    far = realm.machine("far-one")
    far.log(1, written=LONG_QUIET)
    realm.reads_with(None)
    bare = realm.gather()["far-one"]
    assert (bare.reached, bare.why, bare.logs, bare.asks) == (False, BARE, [], 1), bare
    assert bare.took == len("bare\n"), bare
    assert realm.run().stdout == f"unreached  far-one  {BARE}\n"
    # No log of it is brought here in its place, and none is asked for.
    assert set(realm.asked_of("far-one")) == {"lists"}, realm.asked_of("far-one")
    assert realm.humus("far-one") == []
    # Being let go, it owes every line it holds, and says so.
    left = realm.run("once", "--leaving", "--by=a-tender", "far-one")
    owes = "  far-one has no necromass, so no log there has its line\n"
    assert (left.returncode, left.stderr.endswith(owes)) == (OWED, True), left
    # The watch names it once while it has none, tries it no more as it does a machine out
    # of reach, asks nothing of it for an end there, and reads it once it has one. Another
    # machine, which has one, tells when each pass is past.
    realm.reads_with(realm.necromass)
    far.says("lists", "bare", "end")
    realm.machine("far-two").log(2)
    asked = len(realm.asked_of("far-one"))
    paces = (f"--settled={SETTLE}", f"--daily-after={3 * SETTLED}")
    with watched(realm, *paces) as watching:
        assert watching.answered.line_with("far-one") == f"unreached  far-one  {BARE}"
        ended = [
            {"key": f"session:{session(number)}", "machine": machine, "state": "ended"}
            for number, machine in ((1, "far-one"), (2, "far-two"))
        ]
        with watching.hears({"records": ended}):
            watching.said.line_with("the node is watched")
            # Past the settle both ends are tried at, the other machine's is read.
            wrote = watching.answered.line_with("wrote")
            assert wrote.startswith(f"wrote  {session(2)}  far-two  "), wrote
            # A day on it has none still and isn't named again, and what that pass took of
            # the other machine is that pass's alone.
            daily = watching.answered.line_with("far-one", "0 lines written")
            assert daily.startswith("far-two  1 logs, 0 lines written, "), daily
            assert " bytes taken in 1 asks and " in daily, daily
            (far.home / "lists.says").unlink()
            wrote = watching.answered.line_with("far-one")
        assert wrote.startswith(f"wrote  {session(1)}  far-one  "), wrote
        counted = watching.answered.line_with("far-one")
        assert counted.startswith("far-one  1 logs, 1 lines written, "), counted
        # Left with none again, it is named again, the once.
        watching.answered.line_with("far-two")
        far.says("lists", "bare", "end")
        again = watching.answered.line_with("far-one", "far-two")
        assert again == f"unreached  far-one  {BARE}", again
    # Each pass of every machine asked it the once, and nothing did between them.
    passes = realm.asked_of("far-one")[asked:]
    assert passes == ["lists", "lists", "lists", "about", "reads", "lists"], passes
    assert "is left to the daily pass" not in watching.said.rest(), "one with none was tried"


def a_log_necromass_fails_on_is_passed_over_and_costs_no_other(realm: Realm) -> None:
    far = realm.machine("far-one")
    for number in (1, 2, 3):
        far.log(number, written=LONG_QUIET + number)
    # One its necromass says it couldn't read, one it dies of, and one it writes.
    realm.fails_on({3: "x the log couldn\\047t be read\\n  it is torn", 2: "killed"})
    for _ in range(TRIES + 1):
        logs = {log["session"]: (log["did"], log["why"]) for log in realm.gather()["far-one"].logs}
        assert logs[session(3)] == ("unread", "it is torn"), logs
        assert logs[session(2)] == ("unwritten", "necromass ended 137"), logs
    # One it couldn't read was read once, and one it died of, which what else ran there
    # may have been why, so many times: the passes after knew each by what was kept.
    read = realm.asked_of("far-one").count("reads")
    assert read == 1 + 1 + TRIES, realm.asked_of("far-one")
    assert [line["session"] for line in realm.humus("far-one")] == [session(1)]
    # What is kept of either stands only while that necromass is the one the machine has.
    realm.reads_with(realm.necromass)
    assert set(realm.became().values()) == {"held", "wrote"}
    # Where the machine's own humus fails its necromass, that is that log's, tried so many
    # times, and costs the log beside it nothing.
    far.log(4, written=LONG_QUIET)
    far.log(5, written=LONG_QUIET - 5)
    realm.fails_on({4: "x its necromass couldn\\047t be written\\n  no room"})
    logs = {log["session"]: (log["did"], log["why"]) for log in realm.gather()["far-one"].logs}
    assert (logs[session(4)], logs[session(5)][0]) == (("unwritten", "no room"), "wrote"), logs
    # One it runs past its time on is stopped there, and said so.
    (realm.root / "necromass-failing").write_text(f"#!{shutil.which('sh')}\nexit 124\n")
    [late] = [log for log in realm.gather()["far-one"].logs if log["session"] == session(4)]
    longer = f"its necromass took longer than {READ_WITHIN} seconds there"
    assert (late["did"], late["why"]) == ("unwritten", longer), late
    # Where this machine's own humus can't take the line, that is this machine's to mend:
    # it fails the pass, and nothing is kept of the log.
    realm.reads_with(realm.necromass)
    far.log(6, written=LONG_QUIET)
    under = realm.root / "humus/far-one"
    under.rename(realm.root / "humus/far-kept")
    under.write_text("no folder")
    failed = realm.run()
    assert failed.returncode == 1, failed
    assert failed.stderr.startswith("x the humus couldn't be written\n"), failed.stderr
    assert named(6) not in (realm.root / "kept/far-one.json").read_text()


@dataclass
class Watched:
    """A gatherer watching a node the test stands in for, and what it says of itself."""

    listener: socket.socket
    process: subprocess.Popen[str]
    said: Said
    answered: Said
    # What the pass last answered said began it.
    began: str | None = None

    def passed(self) -> list[dict[str, Any]]:
        """Give each machine of the next pass the watch answers, and keep what began it."""
        answer = json.loads(self.answered.line_with("necromass.gathered/1"))
        self.began = answer.get("began")
        machines: list[dict[str, Any]] = answer["machines"]
        return machines

    def hears(self, *answers: Mapping[str, object]) -> socket.socket:
        """Take the watch's call as the node, check what it asks, and answer it with these.

        As a node does, which speaks the interface a watch is asked in only on a connection
        that opens with `hello`, and answers that first.
        """
        node, _ = self.listener.accept()
        with node.makefile("rw") as told:
            greeting = json.loads(told.readline())
            assert greeting == {"id": 0, "ask": "hello"}, f"the watch opened with {greeting}"
            kinds = {"session": {"live": ["state", "machine"]}}
            hello = {"id": 0, "version": 1, "domain": "node", "state": "answering", "kinds": kinds}
            ask = json.loads(told.readline())
            asks = ("watch", "session", ["state", "machine"])
            assert (ask["ask"], ask["kind"], ask["when"]) == asks, ask
            answered = [hello, *({"id": ask["id"], **answer} for answer in answers)]
            told.write("".join(json.dumps(answer) + "\n" for answer in answered))
            told.flush()
        return node

    def hears_as_another_ask(self, *said: str) -> socket.socket:
        """Take the watch's call as a node that takes it for no watch, and say only these.

        The line stays open after, as a node's does that refused an ask in its own words.
        """
        node, _ = self.listener.accept()
        node.sendall("".join(f"{line}\n" for line in said).encode())
        return node


@contextlib.contextmanager
def watched(realm: Realm, *words: str) -> Iterator[Watched]:
    """Run the gatherer's watch against a node's socket the test listens on, then end it.

    Held to no fewer seconds of a machine than a step here may take, unless these words
    say how many, so a busy builder ends no watch that isn't meant to end.
    """
    path = realm.root / "node.sock"
    path.unlink(missing_ok=True)
    if not any(word.startswith("--stops-after") for word in words):
        words = (*words, f"--stops-after={LONG}")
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


def the_watch_goes_on_past_a_pass_that_fails(realm: Realm) -> None:
    realm.machine("far-one").log(1, written=LONG_QUIET)
    # Where the machine's lines go there is a file, so none can be taken.
    (realm.root / "humus").mkdir()
    (realm.root / "humus/far-one").write_text("no folder")
    paces = (f"--again-after={SOON}", f"--dials-again={LONG}")
    with watched(realm, "--json", *paces) as watching:
        # A pass that fails is said, and made again, by its own pace and not the dial's.
        for _ in ("as it starts", "again"):
            watching.said.line_with("x the humus couldn't be written")
        # It watches the node all the same.
        with watching.hears({"records": []}):
            watching.said.line_with("the node is watched")
        assert watching.process.poll() is None, "the watch ended on a pass that failed"
        # Once what failed it is mended the pass is made whole.
        (realm.root / "humus/far-one").unlink()
        [whole] = watching.passed()
        assert fates(whole) == {session(1): "wrote"}, whole
        assert watching.began == "a pass of every machine, again after one that failed"


def the_watch_ends_itself_at_what_it_is_held_to(realm: Realm) -> None:
    far = realm.machine("far-one")
    far.log(1, written=LONG_QUIET)
    ended = "x the watch ends itself, and gathers no more until it is started again"

    def ends(watching: Watched, why: str) -> re.Match[str]:
        """Hold a watch to having ended itself as its unit reads it, and give why it said."""
        assert watching.said.line_with("x the watch") == ended
        said = watching.said.line_with("")
        found = re.fullmatch(why, said)
        assert found, said
        assert watching.process.wait(LONG) == OVER, watching.process.returncode
        return found

    # A machine whose asks took longer than a machine's may in one pass is asked no more,
    # though it had a log to read: what it listed and what it kept were the two asks.
    with watched(realm, "--stops-after=0", *realm.counts_pains()) as watching:
        seconds = r"took \d+\.\d seconds in 2 asks, past the 0 it may"
        ends(watching, rf"  far-one's part of a pass {seconds}")
    # It says so into the machine's count of its own pains, in words that are always these.
    assert realm.pained() == ["The gatherer ended itself at what it is held to"], realm.pained()
    assert realm.asked_of("far-one") == ["lists", "about"], realm.asked_of("far-one")
    assert realm.humus("far-one") == []
    # One whose answers came to more than a machine's may has its part said, and then why.
    junk = ["x" * 400] * (STOPS_PAST // 400 + 8)
    far.says("lists", *junk, *far.lists(), "end")
    with watched(realm) as watching:
        part = watching.answered.line_with("far-one")
        assert part.startswith("far-one  0 logs, 0 lines written, "), part
        answered = rf"answered (\d+) bytes in 1 asks, past the {STOPS_PAST} it may"
        took = ends(watching, rf"  far-one's part of a pass {answered}")
        assert f" {took.group(1)} bytes taken in 1 asks and " in part, part
        assert int(took.group(1)) > STOPS_PAST, took.group(1)
    (far.home / "lists.says").unlink()
    # A run a machine's node refused ends it too, in the node's words; a pass asked for
    # says that machine out of reach for it, and is done.
    refused = "mycelium: far-one refused the run: its disk is full"
    (far.home / "complaint").write_text(f"{refused}\n")
    once = realm.gather()["far-one"]
    assert (once.reached, once.why) == (False, refused), once
    with watched(realm) as watching:
        ends(watching, re.escape(f"  a run asked of far-one was refused: {refused}"))
    (far.home / "complaint").unlink()
    # And so does a node that refuses the watch, after the pass it began with.
    with watched(realm, "--json") as watching:
        [whole] = watching.passed()
        assert fates(whole) == {session(1): "wrote"}, whole
        refusal = {"code": "unknown-ask", "message": "no such ask"}
        with watching.hears({"error": refusal}):
            ends(watching, re.escape("  the node refused the watch: unknown-ask"))


def a_node_that_hears_no_watch_is_said_and_dialled_again(realm: Realm) -> None:
    realm.machine("far-one").log(1, written=LONG_QUIET)
    unwatched = "the node isn't watched: "
    unheard = "The gatherer's watch isn't heard by the node"
    with watched(realm, "--json", f"--dials-again={PAUSE}", *realm.counts_pains()) as watching:
        watching.passed()
        # A node that takes the ask for one of its own protocol's refuses it in a line that
        # bears no id, and hangs up on nothing.
        refusal = '{"Err":"not a request: unknown variant `id`, expected one of `Sessions`"}'
        with watching.hears_as_another_ask(refusal):
            other = f"{unwatched}the node took the watch for another ask: {refusal}"
            assert watching.said.line_with(unwatched) == other
            # Which is a pain of the watch's own, said into the machine's count of them.
            assert realm.pained() == [unheard], realm.pained()
            # One that says nothing at all is given its time, and no longer.
            with watching.hears_as_another_ask():
                nothing = f"{unwatched}the node answered the watch nothing in {2 * PAUSE:g} seconds"
                assert watching.said.line_with(unwatched) == nothing
                assert realm.pained() == [unheard, unheard], realm.pained()
                # And each time it is dialled again, until it answers as a node watched does.
                with watching.hears({"records": []}):
                    watching.said.line_with("the node is watched")
                # A node that hangs up, as one does each time it is started again, is dialled
                # again too, and is no pain of the watch's.
                assert watching.said.line_with(unwatched) == f"{unwatched}the node hung up"
                with watching.hears({"records": []}):
                    watching.said.line_with("the node is watched")
                    assert realm.pained() == [unheard, unheard], realm.pained()


def a_machine_slow_to_read_costs_the_watch_that_log_and_never_its_end(realm: Realm) -> None:
    far = realm.machine("far-one")
    far.log(1, written=LONG_QUIET)
    # Its necromass reads no log in any time a pass has: a long log on a busy machine.
    slow = realm.root / "necromass-slow"
    slow.write_text(f"#!{shutil.which('sh')}\nexec sleep {LONG:.0f}\n")
    slow.chmod(0o755)
    realm.reads_with(str(slow))
    # The watch gives the read what is left of the machine's seconds, the least an ask is
    # given here, and stops it there a little sooner; the log waits for a later pass.
    paces = ("--gives-a-machine=4", "--stops-after=30")
    with watched(realm, "--json", *paces) as watching:
        [whole] = watching.passed()
        [log] = whole["logs"]
        short = "its necromass was given 2 seconds there, of the 120 a read may take"
        assert (log["did"], log["why"]) == ("later", f"{short}, and wasn't done"), log
        # It watches on, having ended on nothing.
        with watching.hears({"records": []}):
            watching.said.line_with("the node is watched")
        assert watching.process.poll() is None, "the watch ended on a machine slow to read"
    assert realm.asked_of("far-one") == ["lists", "about", "reads"], realm.asked_of("far-one")
    # It is no failure counted against the log, so a pass asked for reads it afresh.
    kept = realm.root / "kept/far-one.json"
    assert not kept.exists() or named(1) not in kept.read_text(), kept.read_text()
    realm.reads_with(realm.necromass)
    assert realm.became("far-one") == {("far-one", session(1)): "wrote"}


def a_run_that_answered_is_left_to_end_by_itself(realm: Realm) -> None:
    far = realm.machine("far-one")
    far.log(1)
    far.closed(1)
    # A node's command that is a moment ending once its run has answered, as one that
    # hears of the run's end from another machine is, and keeps each run it saw end.
    node, ended = realm.root / "node-ends-slowly", realm.root / "ended"
    keeps = f'[ "$1" != run ] || {{ sleep {PAUSE}; echo "$ended" >> {ended}; }}'
    lines = [f"#!{shutil.which('sh')}", f'{realm.node} "$@"', "ended=$?", keeps, "exit $ended"]
    node.write_text("".join(f"{line}\n" for line in lines))
    node.chmod(0o755)
    realm.node = str(node)
    assert realm.became() == {("far-one", session(1)): "wrote"}
    # Each of its asks ended as its run did, none stopped as it said its last word.
    assert realm.asked_of("far-one") == ["lists", "about", "reads"]
    kept = ended.read_text().split() if ended.exists() else []
    assert kept == ["0", "0", "0"], f"of three runs that answered, {kept} ended by themselves"


def an_answer_held_open_past_its_run_costs_the_watch_that_machines_pass_alone(
    realm: Realm,
) -> None:
    realm.machine("far-one").log(1)
    # A node's command whose run never answers, and starts what holds its answer open in
    # a session of its own, where stopping the run doesn't reach, for as long as the
    # case's realm stands.
    node = realm.root / "node-holds-open"
    holds = [
        f"#!{sys.executable}",
        "import os, sys, time",
        "if sys.argv[1] != 'run':",
        f"    os.execv({realm.node!r}, sys.argv)",
        "if os.fork() == 0:",
        "    os.setsid()",
        f"    while os.path.exists({str(realm.root)!r}):",
        f"        time.sleep({PAUSE})",
        "    os._exit(0)",
        f"time.sleep({LONG})",
    ]
    node.write_text("".join(f"{line}\n" for line in holds))
    node.chmod(0o755)
    realm.node = str(node)
    # The watch says the machine out of reach for its time, and watches on.
    with watched(realm, "--json", "--gives-a-machine=4", "--stops-after=30") as watching:
        [whole] = watching.passed()
        assert (whole["reached"], whole["why"]) == (False, "it took longer than 5 seconds"), whole
        with watching.hears({"records": []}):
            watching.said.line_with("the node is watched")
        assert watching.process.poll() is None, "the watch ended on an answer held open"


def a_pass_of_every_machine_that_reaches_none_is_said_once(realm: Realm) -> None:
    # One machine out of reach is said as itself, and is no pass that reached none.
    realm.machine("far-one", reached=False)
    with watched(realm, "--json", f"--daily-after={SOON}") as watching:
        assert [one["reached"] for one in watching.passed()] == [False]
    assert "x none of the" not in watching.said.rest(), "one machine was said as a pass of none"
    realm.machine("far-two", reached=False)
    none = "x none of the 2 machines this one made was reached"
    reached_none = "A gatherer's pass of every machine reached none"
    # A count of the machine's pains that fails, and one that never ends, cost it nothing.
    for ends in ("exit 1", f"exec sleep {LONG:.0f}"):
        with watched(realm, "--json", *realm.counts_pains(ends)) as watching:
            assert watching.said.line_with(none) == none
            assert [one["reached"] for one in watching.passed()] == [False, False]
    assert realm.pained() == [reached_none, reached_none], realm.pained()
    (realm.root / "pains").unlink()
    # Nor one that isn't there, which is asked nothing.
    told = realm.counts_pains()
    (realm.root / "the-count").unlink()
    with watched(realm, "--json", *told) as watching:
        assert watching.said.line_with(none) == none
    assert realm.pained() == [], realm.pained()
    with watched(realm, "--json", f"--daily-after={SOON}", *realm.counts_pains()) as watching:
        # Said as a failure is, with the first machine's own why, and the watch goes on.
        assert watching.said.line_with(none) == none
        # And said into the machine's count of its own pains, once while it stands.
        assert realm.pained() == [reached_none], realm.pained()
        why = watching.said.line_with("far-one")
        assert why == "  far-one: mycelium: no machine far-one is in reach", why
        for _ in ("as it starts", "a day on", "and another"):
            assert [one["reached"] for one in watching.passed()] == [False, False]
        # Once one is reached it stands no longer, and is said anew when it does again.
        (realm.root / "far/far-two/login/.pi/agent/sessions").mkdir(parents=True)
        while [one["reached"] for one in watching.passed()] != [False, True]:
            pass
        shutil.rmtree(realm.root / "far/far-two")
        assert watching.said.line_with(none) == none
        assert realm.pained() == [reached_none, reached_none], realm.pained()
    assert none not in watching.said.rest(), "a pass that reached none was said while it stood"


def a_start_before_the_node_answers_gathers_once_it_does(realm: Realm) -> None:
    realm.machine("far-one").log(1, written=LONG_QUIET)
    (realm.root / "machines.fails").write_text(f"{TRIES}\n")
    with watched(realm, "--json", f"--dials-again={SOON}", f"--daily-after={SOON}") as watching:
        # No machine was asked anything, so it doesn't wait as after a pass that failed.
        unanswered = "x the node didn't answer `machines`"
        watching.said.line_with(unanswered)
        # The pass it then answers for is the one that began as the watch started, and the
        # next comes a day after a pass that didn't fail, each said by what began it.
        began = "a pass of every machine, "
        for cause, fate in (("as the watch starts", "wrote"), ("a day after the last", "held")):
            assert [fates(machine) for machine in watching.passed()] == [{session(1): fate}]
            assert watching.began == began + cause, watching.began
        # A failure that stood while the node was gone was said the once, and that the node
        # answers again is said with how many tries it left unanswered: those since it
        # last answered, when it is gone again.
        either = (unanswered, "the node answers again")
        answers = "the node answers again, after {} tries it didn't answer"
        assert watching.said.line_with(*either) == answers.format(TRIES)
        (realm.root / "machines.fails").write_text("1\n")
        assert watching.said.line_with(*either) == unanswered
        assert watching.said.line_with(*either) == answers.format(1)
    assert unanswered not in watching.said.rest(), "a failure that stood was said again"


def what_the_watch_cant_finish_is_tried_so_often_and_said(realm: Realm) -> None:
    far = realm.machine("far-one")
    far.log(1)
    far.closed(1)
    # A log that is never there to read, of a session that runs as the watch starts, a
    # machine never in reach, one that drops once it has listed, and one let go.
    far.says("reads", "gone", "end")
    realm.running((1, "far-one"))
    realm.machine("far-gone", reached=False)
    realm.machine("far-cut").log(3, written=LONG_QUIET)
    (realm.root / "far/far-cut/login/about.says").write_text("")
    realm.machine("far-fled")
    # And one with more ended logs than a pass reads, which is done with in its turn.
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
    assert realm.asked_of("far-one").count("reads") == TRIES, realm.asked_of("far-one")
    assert len(realm.humus("far-many")) == TRIES, realm.humus("far-many")
    # And each pass said which of them it was: an end's from its first, and a machine's
    # from its second, the pass of every machine having been its first.
    passes = watching.answered.rest()
    for what, first in (("machines a pass wasn't done with", 2), ("ends the node told of", 1)):
        turns = sorted(set(re.findall(rf"{what}, pass (\d+) of {TRIES}", passes)))
        said_of = [str(turn) for turn in range(first, TRIES + 1)]
        assert turns == said_of, f"{what} had passes {turns} said, in {passes}"


def a_gatherer_asked_to_stop_ends_as_its_unit_expects(realm: Realm) -> None:
    far = realm.machine("far-one")
    far.log(1, written=LONG_QUIET)
    # A log the machine never finishes answering for, and each ask of it told as it is
    # made: both held open here, so neither end of either waits on the other.
    for pipe in (far.home / "reads.says", realm.root / "ran"):
        os.mkfifo(pipe)
    sending = os.open(far.home / "reads.says", os.O_RDWR)
    asks = os.open(realm.root / "ran", os.O_RDWR)
    stopping = subprocess.Popen(realm.asked("once"), env=realm.around, cwd=realm.root)
    try:
        Said(asks).line_with("far-one reads")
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


def machines_are_asked_one_at_a_time_a_pause_apart(realm: Realm) -> None:
    for name, number in (("far-one", 1), ("far-two", 2), ("far-three", 3)):
        realm.machine(name).log(number, written=LONG_QUIET)
    began = time.monotonic()
    passed = realm.gather(f"--pause={PAUSE}")
    took = time.monotonic() - began
    became = {log["did"] for one in passed.values() for log in one.logs}
    assert became == {"wrote"}, passed
    # Each is asked what it holds, and then each has its logs read: never two together,
    # and a pause between one machine and the next, five in all.
    ran = (realm.root / "ran").read_text().splitlines()
    order = [line.split(" ", 1)[0] for line in ran]
    turns = [name for at, name in enumerate(order) if not at or order[at - 1] != name]
    machines = ["far-one", "far-three", "far-two"]
    assert turns == [*machines, *machines], ran
    assert took >= 5 * PAUSE, f"three machines were asked twice each in {took} seconds"
    # What each machine's asks took is counted, and no pause among it.
    asking = sum(one.seconds for one in passed.values())
    assert 0 < asking <= took - 5 * PAUSE, f"{asking} seconds of asks in a pass of {took}"
    # One machine alone waits on nothing: a pause twice as long as a run here may take
    # would end this one unanswered. And a pause is never less than none.
    alone = realm.gather(f"--pause={2 * LONG}", "far-one")
    assert list(alone) == ["far-one"], alone
    assert realm.run("--pause=-1").returncode == USAGE


def the_watch_says_each_machine_as_it_is_done(realm: Realm) -> None:
    for name, number in (("far-one", 1), ("far-two", 2)):
        realm.machine(name).log(number, written=LONG_QUIET)
    # The last machine never says what it holds until the first, out of reach, was said.
    last = Far("far-two", realm.root / "far/far-two/login")
    os.mkfifo(last.home / "lists.says")
    realm.machine("far-gone", reached=False)
    with watched(realm) as watching:
        # What begins the pass is said before any machine of it.
        began = watching.answered.line_with("")
        assert began == "a pass of every machine, as the watch starts", began
        gone = watching.answered.line_with("far-gone")
        assert gone == "unreached  far-gone  mycelium: no machine far-gone is in reach", gone
        holding = os.open(last.home / "lists.says", os.O_WRONLY)
        try:
            os.write(holding, "".join(f"{line}\n" for line in [*last.lists(), "end"]).encode())
        finally:
            os.close(holding)
        wrote = watching.answered.line_with("far-one")
        assert wrote.startswith(f"wrote  {session(1)}  far-one  "), wrote
        counted = watching.answered.line_with("far-one")
        start, _, took = counted.partition(" written, ")
        assert start == "far-one  1 logs, 1 lines", counted
        assert " bytes taken in 3 asks and " in took, counted
        second = watching.answered.line_with("far-two")
    assert second.startswith("far-two  0 logs, 0 lines"), second


def the_watch_says_a_log_left_alone_again_only_once_its_fate_changes(realm: Realm) -> None:
    far = realm.machine("far-one")
    far.log(2, written=LONG_QUIET)
    far.keep("park-workflow/parked", 2)
    parked = f"dormant  {session(2)}  far-one  it is parked, which is no end"
    with watched(realm, f"--daily-after={SOON}") as watching:
        # The first pass says the parked log and the machine; the next two the machine alone.
        said = [watching.answered.line_with("far-one") for _ in range(4)]
        assert said[0] == parked, said
        assert all(line.startswith("far-one  1 logs, 0 lines") for line in said[1:]), said
        # Its park gone and its log long quiet, it has ended, which is said.
        state = far.home / ".local/state/pi/agentic-harness.pi"
        (state / "park-workflow/parked" / f"{session(2)}.json").unlink()
        wrote = watching.answered.line_with(session(2))
        assert wrote.startswith(f"wrote  {session(2)}  far-one  "), wrote
        # A line written again, of a log grown since, is said again though it reads the same.
        far.log(2, written=LONG_QUIET, turns=2)
        again = watching.answered.line_with(session(2))
        assert again == wrote, again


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
    far.says("reads", "gone", "end", once=True)
    with watched(realm, "--json", f"--settled={SETTLE}") as watching:
        # It gathers as it starts, when the session still runs.
        [first, _] = watching.passed()
        assert fates(first) == {session(1): "lives", session(4): "unsettled"}
        assert watching.began == "a pass of every machine, as the watch starts", watching.began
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
            ends = "a pass of far-one, for {} ends the node told of, pass {} of 3"
            assert watching.began == ends.format(2, 1), watching.began
            # That end is tried again, and its line written.
            [third] = watching.passed()
            assert watching.began == ends.format(1, 2), watching.began
            turned = {"unsent": "wrote", "wrote": "held"}
            again = {name: turned[did] for name, did in fates(second).items()}
            assert fates(third) == again, third
        opened = watching.said.line_with("the node is watched")
        assert opened == "the node is watched, and lists 5 sessions with a machine", opened
    asked = ["lists", "about", "lists", "about", "reads", "reads"]
    asked += ["lists", "about", "reads"]
    assert realm.asked_of("far-one") == asked, realm.asked_of("far-one")
    # One that stood ended as the watch opened, with its line in the humus, brought no ask.
    assert realm.asked_of("far-two") == ["lists", "about", "reads"]
    assert {line["session"] for line in realm.humus("far-one")} == {session(1), session(4)}


def a_machine_owed_a_pass_that_the_node_names_to_none_is_tried_again(realm: Realm) -> None:
    # Two machines the watch's starting pass can't read: each node ran the ask as an account
    # of its own, and the sessions' home beside it holds the log.
    back = realm.machine("far-back")
    for number, far in enumerate((back, realm.machine("far-lost")), start=1):
        Far(far.name, far.home.parent / "sessions-account").log(number, written=LONG_QUIET)
    with watched(realm, "--json", f"--settled={SETTLE}") as watching:
        unread = {one["machine"]: one["why"] for one in watching.passed()}
        assert unread == dict.fromkeys(("far-back", "far-lost"), ELSEWHERE), unread
        # Each is owed a pass more. As it begins the node names neither: one's node is down
        # while it takes a build, and the other is let go. As the next begins the node names
        # the first again, whose run now looks where its sessions' logs lie.
        back.log(3, written=LONG_QUIET)
        realm.lists_in_turn({}, {"far-back": "ready"})
        came = watching.passed()
        assert [one["machine"] for one in came] == ["far-back"], came
        assert fates(came[0]) == {session(3): "wrote"}, came
        undone = f"a pass of far-back, for 1 machines a pass wasn't done with, pass 3 of {TRIES}"
        assert watching.began == undone, watching.began
        left = watching.said.line_with("is left to the daily pass: ")
    unnamed = f"is left to the daily pass: far-lost, {UNLISTED}"
    assert left == f"a machine a pass wasn't done with {unnamed}", left
    # The pass the node named neither to asked neither anything.
    asked = {name: realm.asked_of(name).count("lists") for name in ("far-back", "far-lost")}
    assert asked == {"far-back": 2, "far-lost": 1}, asked


def a_machine_come_back_into_reach_is_gathered_once_by_the_watchs_own_look(realm: Realm) -> None:
    back = realm.machine("far-back")
    back.log(1, written=LONG_QUIET)
    realm.machine("far-blip").log(3, written=LONG_QUIET)
    realm.machine("far-next").log(4, written=LONG_QUIET)
    # One the node lists as stopped as the watch starts, which answers the test all the same.
    realm.machine("far-down", state="stopped").log(6, written=LONG_QUIET)
    # One a line of which is kept here, and which the node lists no more as the watch
    # starts: a node lists no machine it finds stopped.
    kept = realm.machine("far-kept")
    kept.log(8, written=LONG_QUIET)
    realm.gather("far-kept")
    ready = dict.fromkeys(("far-back", "far-blip", "far-next", "far-down"), "ready")
    returns = "a pass of {}, for 1 machines come back into reach, pass 1 of 3"
    # One out of reach at the watch's first look, which follows the pass it starts with, is
    # gathered once it takes work.
    down = ready | {"far-down": "stopped"}
    realm.lists_in_turn(down, down, ready)
    with watched(realm, "--json", f"--looks-every={SOON}", f"--settled={SETTLE}") as watching:
        assert len(watching.passed()) == len(ready), "the watch didn't start on every machine"
        assert [one["machine"] for one in watching.passed()] == ["far-down"]
        assert watching.began == returns.format("far-down"), watching.began
        # One stopped, which no pass can read, has a session's log end on it meanwhile;
        # another is out of reach for one look, as one whose link went a moment is. Started
        # again, the first is gathered by the watch's own look, and never the one a look
        # found out once. With it go the one kept here that the node lists again, as come
        # back, and one nothing is kept of, as first met.
        back.log(2, written=LONG_QUIET)
        kept.log(9, written=LONG_QUIET)
        new = realm.machine("far-new")
        for number in range(10, 22):
            new.log(number, written=LONG_QUIET + number)
        stopped = ready | {"far-back": "stopped"}
        again = ready | {"far-kept": "ready", "far-new": "ready"}
        realm.lists_in_turn(stopped, stopped | {"far-blip": "unreachable"}, again)
        came = watching.passed()
        assert [one["machine"] for one in came] == ["far-back", "far-kept", "far-new"], came
        assert fates(came[0]) == {session(1): "held", session(2): "wrote"}, came
        found = "2 machines come back into reach, pass 1 of 3; 1 machines first met, pass 1 of 3"
        assert watching.began == f"a pass of far-back, far-kept, far-new, for {found}"
        # The one first met holds more logs than a pass reads, and is met the once: its
        # next pass is of a machine a pass wasn't done with.
        assert [one["machine"] for one in watching.passed()] == ["far-new"]
        undone = "a pass of far-new, for 1 machines a pass wasn't done with, pass 2 of 3"
        assert watching.began == undone, watching.began
        # One that goes and comes back again soon after is asked no oftener, and another
        # the node lists no more and then again is gathered in its turn.
        gone = {name: state for name, state in again.items() if name != "far-next"}
        gone |= {"far-back": "stopped"}
        realm.lists_in_turn(gone, gone, again)
        assert [one["machine"] for one in watching.passed()] == ["far-next"]
        assert watching.began == returns.format("far-next"), watching.began
    asked = {machine: realm.asked_of(machine).count("lists") for machine in again}
    asked_once = {"far-blip": 1}
    twice = dict.fromkeys(("far-back", "far-next", "far-down", "far-kept", "far-new"), 2)
    assert asked == twice | asked_once, asked
    came_to = realm.passed("far-back")
    counts = (came_to["logs"], came_to["became"], came_to["owed"])
    assert counts == (2, {"held": 1, "wrote": 1}, 0), came_to


def a_machine_started_as_the_watch_starts_is_gathered_by_its_first_look(realm: Realm) -> None:
    realm.machine("far-there").log(1, written=LONG_QUIET)
    # One a line of which is kept here, and one nothing is kept of, each holding a log
    # ended since.
    late = realm.machine("far-late")
    late.log(2, written=LONG_QUIET)
    realm.gather("far-late")
    late.log(3, written=LONG_QUIET)
    realm.machine("far-fresh").log(4, written=LONG_QUIET)
    # Both are started while the watch's starting pass runs: the node lists them only once
    # that pass has its list, so the pass reads neither and no look finds either out.
    there = {"far-there": "ready"}
    realm.lists_in_turn(there, there | {"far-late": "ready", "far-fresh": "ready"})
    with watched(realm, "--json", f"--looks-every={SOON}", f"--settled={SETTLE}") as watching:
        assert [one["machine"] for one in watching.passed()] == ["far-there"]
        came = watching.passed()
        assert [one["machine"] for one in came] == ["far-fresh", "far-late"], came
        back, met = "1 machines come back into reach, pass 1 of 3", "1 machines first met"
        found = f"a pass of far-fresh, far-late, for {back}; {met}, pass 1 of 3"
        assert watching.began == found, watching.began
        assert fates(came[1]) == {session(2): "held", session(3): "wrote"}, came
    asked = {
        machine: realm.asked_of(machine).count("lists") for machine in ("far-there", "far-late")
    }
    assert asked == {"far-there": 1, "far-late": 2}, asked


def a_machine_booted_since_its_pass_is_gathered_though_no_look_found_it_out(
    realm: Realm,
) -> None:
    quick = realm.machine("far-quick")
    quick.log(1, written=LONG_QUIET)
    realm.machine("far-still").log(2, written=LONG_QUIET)
    realm.machine("far-odd").log(3, written=LONG_QUIET)
    ready = dict.fromkeys(("far-odd", "far-quick", "far-still"), "ready")
    with watched(realm, "--json", f"--looks-every={SOON}", f"--settled={SETTLE}") as watching:
        assert len(watching.passed()) == len(ready), "the watch didn't start on every machine"
        # One is stopped and started again between two looks, a session's log ending on it
        # meanwhile: every look lists it as taking work, and the node says it booted since
        # its pass. Another booted long before its pass, and a third's boot is no time.
        quick.log(4, written=LONG_QUIET)
        since = datetime.fromtimestamp(ENDED + 86400, UTC).strftime("%Y-%m-%dT%H:%M:%SZ")
        before = datetime.fromtimestamp(LONG_QUIET, UTC).strftime("%Y-%m-%dT%H:%M:%SZ")
        said = {"far-quick": since, "far-still": before, "far-odd": "lately"}
        realm.lists_in_turn(ready, ready, booted=said)
        came = watching.passed()
        assert [one["machine"] for one in came] == ["far-quick"], came
        assert fates(came[0]) == {session(1): "held", session(4): "wrote"}, came
        returns = "a pass of far-quick, for 1 machines come back into reach, pass 1 of 3"
        assert watching.began == returns, watching.began
    asked = {machine: realm.asked_of(machine).count("lists") for machine in ready}
    assert asked == {"far-odd": 1, "far-quick": 2, "far-still": 1}, asked


def a_look_that_is_due_comes_before_the_ends_that_are(realm: Realm) -> None:
    many, more, other = (realm.machine(f"far-{name}") for name in ("many", "more", "other"))
    for number, far in enumerate((many, more, other), start=1):
        far.log(number, written=LONG_QUIET)
    out = {"far-many": "stopped", "far-more": "stopped", "far-other": "ready"}
    ready = dict.fromkeys(out, "ready")
    # A pass of two machines takes longer than a look waits, and one that wrote a line of a
    # machine come back is followed at once: an end is due whenever a pass is over.
    paces = f"--pause={4 * SOON}", f"--looks-every={SOON}", "--on-after=0", "--at-most=1"
    with watched(realm, "--json", f"--settled={LONG / 30}", *paces) as watching:
        assert len(watching.passed()) == len(out), "the watch didn't start on every machine"
        # Two come back holding more ended logs than many passes read, so pass follows
        # pass. A third is stopped and started meanwhile, which the node says only once
        # those passes have begun: the look that finds it comes between two of them.
        for number in range(4, 16):
            (many if number % 2 else more).log(number, written=LONG_QUIET + number)
        other.log(16, written=LONG_QUIET)
        since = datetime.fromtimestamp(ENDED + 86400, UTC).strftime("%Y-%m-%dT%H:%M:%SZ")
        realm.lists_in_turn(out, out, ready, ready, ready, booted={"far-other": since})
        among: list[str] = []
        while "far-other" not in among:
            among = [one["machine"] for one in watching.passed()]
        assert among == ["far-many", "far-more", "far-other"], among


def a_machine_come_back_is_passed_again_while_each_pass_writes_a_line(realm: Realm) -> None:
    many, mute = realm.machine("far-many"), realm.machine("far-mute")
    many.log(1, written=LONG_QUIET)
    out = {"far-many": "stopped", "far-mute": "unreachable"}
    back = out, out, dict.fromkeys(out, "ready")
    # A settle of twice the longest wait here, in minutes, so a pass that comes didn't wait it.
    paces = f"--settled={LONG / 30}", "--at-most=1", f"--looks-every={SOON}", f"--on-after={SOON}"
    with watched(realm, "--json", *paces) as watching:
        watching.passed()
        # One comes back holding more ended logs than three passes read: each pass that
        # wrote a line of it is followed soon by the next, until it is done with.
        for number in range(2, 7):
            many.log(number, written=LONG_QUIET + number)
        realm.lists_in_turn(*back)
        returns = "a pass of {}, for {} machines come back into reach, pass {}"
        assert len(watching.passed()) == len(out), "the first pass wasn't of both come back"
        assert watching.began == returns.format("far-many, far-mute", 2, f"1 of {TRIES}")
        nth = [f"{turn} of {TRIES}" for turn in range(2, TRIES + 1)]
        nth += [f"{turn}, as the one before wrote a line" for turn in (TRIES + 1, TRIES + 2)]
        for turn in nth:
            assert [one["machine"] for one in watching.passed()] == ["far-many"]
            assert watching.began == returns.format("far-many", 1, turn), watching.began
    assert len(realm.humus("far-many")) == TRIES + 3, realm.humus("far-many")
    # One come back holding a log that is never there to read is left as any end is.
    with watched(realm, "--json", f"--settled={SETTLE / 4}", paces[2]) as watching:
        watching.passed()
        mute.log(7, written=LONG_QUIET)
        mute.says("reads", "gone", "end")
        realm.lists_in_turn(*back)
        left = watching.said.line_with("is left to the daily pass: ")
    unread = "is left to the daily pass: far-mute, it is gone from there"
    assert left == f"a machine come back into reach {unread}", left
    asked = {machine: realm.asked_of(machine).count("lists") for machine in out}
    assert asked == {"far-many": TRIES + 5, "far-mute": TRIES + 3}, asked


def asked_as_a_machine_is(
    realm: Realm, far: Far, *asked: str, around: Mapping[str, str] | None = None
) -> subprocess.CompletedProcess[str]:
    """Ask a machine as the gatherer last did, with the script it sent, whoever asks.

    With what is `around` it added to what its login finds.
    """
    sent, sh = (realm.root / "sent").read_text(), str(shutil.which("sh"))
    return subprocess.run(
        [sh, "-c", sent, "far", *asked],
        capture_output=True,
        text=True,
        check=False,
        env=realm.around | {"HOME": str(far.home)} | dict(around or {}),
        timeout=LONG,
    )


def a_line_is_written_where_its_cell_ended_by_that_machines_own_necromass(realm: Realm) -> None:
    far = realm.machine("far-one")
    far.log(1, turns=2)
    far.closed(1)
    told = far.told(1, ENDED - 120, 4)
    ended_itself = far.ended_itself(1, ENDED - 30)
    other = realm.machine("far-two")
    other.log(2, written=LONG_QUIET)
    assert set(realm.became().values()) == {"wrote"}
    # What a session was last told of its own record is read where its log lies, and
    # comes with its line; a session told nothing says none.
    machines = ("far-one", "far-two")
    said = {name: [line["last_reading"] for line in realm.humus(name)] for name in machines}
    assert said == {"far-one": [told], "far-two": [None]}, said
    # An end a session made of itself, which the harness keeps beside its state there,
    # comes with its line the same way, and says how it ended.
    ends = {name: [line["own_end"] for line in realm.humus(name)] for name in machines}
    assert ends == {"far-one": [ended_itself], "far-two": [None]}, ends
    assert [line["how"] for line in realm.humus("far-one")] == ["autolysis"]
    # Each machine holds its own cell's line as this one's humus has it, and no other's.
    kept = days_of(realm.root / "humus")
    assert sorted(day.split("/")[0] for day in kept) == ["far-one", "far-two"], kept
    for one in (far, other):
        own = {day: text for day, text in kept.items() if day.startswith(f"{one.name}/")}
        assert one.humus() == own
    # This machine's humus lost, the log is read again and its line taken again; the
    # machine then holds two of it, of which a reader takes the newest.
    shutil.rmtree(realm.root / "humus")
    [again] = realm.gather("far-one")["far-one"].logs
    assert again["did"] == "wrote", again
    [here] = days_of(realm.root / "humus").values()
    [there] = far.humus().values()
    assert there.splitlines()[1:] == here.splitlines(), there


def an_end_its_node_says_was_asked_names_who_asked_it(realm: Realm) -> None:
    far = realm.machine("far-one")
    for number in range(1, 7):
        far.log(number)
        far.closed(number, "signalled")
    # The machine's node says how each stands: an end a cell asked and one the person did,
    # one the session asked of itself, one killed, one whose asker it didn't keep, and one
    # asked by what is no address a node writes.
    asked = {"is": "ended", "since": stamp(ENDED), "by": ["seat"], "how": "asked"}
    far.stands(
        {
            session(1): {**asked, "asked_by": "AB12CD"},
            session(2): {**asked, "asked_by": "person"},
            session(3): {**asked, "asked_by": "itself"},
            session(4): {"is": "ended", "how": "killed", "asked_by": "AB12CD"},
            session(5): asked,
            session(6): {**asked, "asked_by": "--machine"},
        }
    )
    assert set(realm.became().values()) == {"wrote"}
    # The node here is asked once, naming the machine and the sessions whose logs are read
    # there, in the form a program reads; the machine's own login is asked nothing of it.
    sessions = " ".join(session(number) for number in range(1, 7))
    assert far.stood() == [f"stands --on far-one {sessions} -o json"], far.stood()
    assert "mycelium" not in (realm.root / "sent").read_text()
    # Only an end asked, by a cell or the person, is said to be whose it was: the line
    # then says it was ended by tending, where its log alone says only that a signal came.
    lines = {line["session"]: line for line in realm.humus("far-one")}
    ended = {n: (lines[session(n)]["ended_by"], lines[session(n)]["how"]) for n in range(1, 7)}
    tended, unsaid = "ended by tending", (None, None)
    said = {1: ("AB12CD", tended), 2: ("person", tended)}
    assert ended == said | dict.fromkeys(range(3, 7), unsaid), ended
    # A node that says something else, or nothing, costs no line: each is as its log makes it.
    for number, answer in ((7, "mycelium: say which realm"), (8, '["ended"]')):
        far.log(number)
        far.closed(number, "signalled")
        far.stands(answer)
        assert realm.became()["far-one", session(number)] == "wrote"
    lines = {line["session"]: line for line in realm.humus("far-one")}
    assert [lines[session(number)]["ended_by"] for number in (7, 8)] == [None, None]
    # Nothing is asked of a session whose log isn't read.
    far.log(9, written=time.time())
    asks = len(far.stood())
    assert realm.became()["far-one", session(9)] == "unsettled"
    assert len(far.stood()) == asks, far.stood()


def a_node_that_refuses_to_say_who_asked_costs_no_line_and_one_ask_a_pass(realm: Realm) -> None:
    far = realm.machine("far-one")
    # More ended logs than one ask is about, so a pass would ask twice.
    for number in range(1, 11):
        far.log(number)
        far.closed(number, "signalled")
    asked = {"is": "ended", "since": stamp(ENDED), "how": "asked", "asked_by": "AB12CD"}
    far.stands({session(number): asked for number in range(1, 11)})
    far.refuses("far-one is reached by no link here now, and this ask dials none")
    assert set(realm.became("--at-most=10").values()) == {"wrote"}
    # Each line is as its log makes it, and the machine was asked of once in the pass.
    assert [line["ended_by"] for line in realm.humus("far-one")] == [None] * 10
    assert len(far.stood()) == 1, far.stood()
    # A node that answers is asked of each few: the next pass's logs name who asked.
    for number in range(11, 21):
        far.log(number)
        far.closed(number, "signalled")
    far.stands({session(number): asked for number in range(11, 21)})
    became = realm.became("--at-most=10")
    assert {became["far-one", session(number)] for number in range(11, 21)} == {"wrote"}
    lines = {line["session"]: line["ended_by"] for line in realm.humus("far-one")}
    assert [lines[session(number)] for number in range(11, 21)] == ["AB12CD"] * 10, lines
    # Past the machine's name and before the form: the sessions each ask after the first named.
    again = [ask.split()[3:-2] for ask in far.stood()[1:]]
    assert sorted(len(named) for named in again) == [2, 8], far.stood()
    assert {one for named in again for one in named} == {session(n) for n in range(11, 21)}


def a_machine_reads_the_one_log_it_is_asked_as_it_is_asked(realm: Realm) -> None:
    far = realm.machine("far-one")
    log = far.log(1, turns=2)
    far.closed(1)
    assert set(realm.became().values()) == {"wrote"}
    # What a machine is asked to read is one log beneath its own sessions, by a size and
    # a time that are numbers, under a name that reaches nowhere, whoever asks it.
    size = str(log.stat().st_size)
    whole = [named(1), size, "exact", str(READ_WITHIN), "far-one"]
    wrong = [(1, ""), (1, "1.5"), (1, "-1"), (3, ""), (3, "soon")]
    wrong += [(4, name) for name in ("../elsewhere", "..", ".", "-n", "", "a/b")]
    before = days_of(far.home)
    for at, word in wrong:
        words = [*whole[:at], word, *whole[at + 1 :]]
        past = asked_as_a_machine_is(realm, far, "reads", *words)
        assert (past.returncode, past.stdout) == (USAGE, ""), past
    # A log that isn't there is gone, and one of another size than was said is left unread,
    # unless it grew and that was allowed for.
    gone = asked_as_a_machine_is(realm, far, "reads", named(9), *whole[1:])
    assert (gone.returncode, gone.stdout) == (0, "gone\nend\n"), gone
    found = f"log {size} {int(ENDED)}\n"
    for listed, how in (
        (int(size) + 1, "exact"),
        (int(size) - 1, "exact"),
        (int(size) + 1, "grown"),
    ):
        words = [named(1), str(listed), how, *whole[3:]]
        unread = asked_as_a_machine_is(realm, far, "reads", *words)
        assert (unread.returncode, unread.stdout) == (0, f"{found}end\n"), unread
    assert days_of(far.home) == before
    grown = asked_as_a_machine_is(
        realm, far, "reads", named(1), str(int(size) - 1), "grown", *whole[3:]
    )
    said = grown.stdout.splitlines()
    assert (said[0], said[2:]) == (found.strip(), ["ended 0", "said ", "end"]), grown
    assert json.loads(said[1])["line"]["session"] == session(1), grown
    # It lies where the machine's login keeps its state, where that says, and a machine
    # with no necromass refuses the ask.
    kept_in = far.home / "kept"
    elsewhere = asked_as_a_machine_is(
        realm, far, "reads", *whole, around={"XDG_STATE_HOME": str(kept_in)}
    )
    assert elsewhere.returncode == 0, elsewhere
    assert [day.split("/")[:2] for day in days_of(kept_in)] == [["humus", "far-one"]]
    # Its necromass runs at the lowest priority there and is stopped at the seconds given,
    # and only the last of what it complained of is said.
    slow = realm.root / "necromass-slow"
    complains = "head -c 9000 /dev/zero | tr '\\0' x >&2"
    slow.write_text(f"#!{shutil.which('sh')}\n{complains}\nnice >&2\nexec sleep 30\n")
    slow.chmod(0o755)
    realm.reads_with(str(slow))
    stopped = asked_as_a_machine_is(realm, far, "reads", *whole[:3], "1", "far-one")
    said = stopped.stdout.splitlines()
    assert said[:2] == [found.strip(), f"ended {STOPPED}"], stopped
    complained = base64.b64decode(said[2].removeprefix("said ")).decode()
    assert (len(complained), complained[-4:]) == (COMPLAINT, "x19\n"), complained[-40:]
    realm.reads_with(None)
    bare = asked_as_a_machine_is(realm, far, "reads", *whole)
    assert (bare.returncode, bare.stdout) == (LACKS, ""), bare
    assert bare.stderr == "it has no necromass to read a log with\n", bare


def a_line_taken_after_one_cut_short_starts_on_a_line_of_its_own(realm: Realm) -> None:
    far = realm.machine("far-one")
    far.log(1, written=LONG_QUIET)
    assert realm.became() == {("far-one", session(1)): "wrote"}
    [day] = days_of(realm.root / "humus")
    # A line a crash cut short, here, and then the next cell's.
    with (realm.root / "humus" / day).open("a") as cut:
        cut.write('{"cut')
    far.log(2, written=LONG_QUIET)
    assert realm.became()["far-one", session(2)] == "wrote"
    lines = (realm.root / "humus" / day).read_text().splitlines()
    assert (lines[1], json.loads(lines[2])["session"]) == ('{"cut', session(2)), lines
    assert (realm.root / "humus" / day).read_text().endswith("\n"), lines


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
    # Who lets it go ended what still ran there, and nothing else.
    lines = {line["session"]: line for line in realm.humus("far-one")}
    ended = {number: lines[session(number)]["ended_by"] for number in (1, 2, 3, 4)}
    assert ended == {1: None, 2: None, 3: None, 4: "a-tender"}, ended
    assert lines[session(4)]["how"] == "ended by tending", lines[session(4)]
    # A log grown since it was listed, as one still running writes, is read as it stands.
    shutil.rmtree(realm.root / "humus")
    for number in (1, 2, 3, 5):
        (far.sessions / named(number)).unlink()
    listed = f"log {running.stat().st_size - 10} {int(time.time())} {named(4)}"
    far.says("lists", *far.lists(listed), "end")
    again = realm.became("--leaving", "--by=a-tender", "far-one")
    assert again == {("far-one", session(4)): "wrote"}
    [line] = realm.humus("far-one")
    assert line["log_bytes"] == running.stat().st_size, line
    # And one grown on a machine that stays is left for the pass after.
    shutil.rmtree(realm.root / "humus")
    realm.running()
    listed = f"log {running.stat().st_size - 10} {int(LONG_QUIET)} {named(4)}"
    far.says("lists", *far.lists(listed), "end")
    stays = realm.gather("far-one")["far-one"].logs
    since = ("unsent", "it has been written since it was listed")
    assert [(log["did"], log["why"]) for log in stays] == [since], stays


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
    assert "\nfar-one  2 logs, 1 lines written, " in left.stdout, left.stdout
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


def a_machines_day_summed_comes_home_whole_and_only_as_one(realm: Realm) -> None:
    far = realm.machine("far-one")
    far.log(1)
    far.closed(1)
    now = datetime.now(UTC).date().toordinal()
    ago = [datetime.fromordinal(now - days).date().isoformat() for days in (-1, *range(1, 20))]
    still_open, closed, too_long, unnamed, of_another, no_object, *older = ago

    def a_sum(day: str, **more: object) -> dict[str, object]:
        return {"schema": "idle-day.v1", "day": day, "machine": "another", "cells": 3} | more

    # One of a closed day, as the harness writes it, and each way one isn't a sum to keep:
    # longer than one may be, naming itself otherwise, of another day than its file's, and
    # no object. One of a day not yet closed, and a file not named as a day is.
    kept = far.summed(f"{closed}.json", a_sum(closed))
    far.summed(f"{too_long}.json", a_sum(too_long, pad="x" * 2048))
    far.summed(f"{unnamed}.json", a_sum(unnamed) | {"schema": "idle-day.v0"})
    far.summed(f"{of_another}.json", a_sum(closed))
    far.summed(f"{no_object}.json", b"[1, 2\n")
    opened = far.summed(f"{still_open}.json", a_sum(still_open))
    far.summed("notes.json", a_sum(closed))
    said = realm.run().stdout.splitlines()
    days = {line.split("  ")[1]: line for line in said if "summed  " in line}
    assert (
        days[closed] == f"summed  {closed}  far-one  its idle-day.v1, {kept.stat().st_size} bytes"
    )
    unkept = {day: line.split("  ", 3) for day, line in days.items() if day != closed}
    assert {day: (line[0], line[2]) for day, line in unkept.items()} == dict.fromkeys(
        (too_long, unnamed, of_another, no_object), ("unsummed", "far-one")
    ), said
    assert "past the 2048 bytes" in unkept[too_long][3], said
    assert unkept[unnamed][3] == unkept[of_another][3], said
    assert unkept[no_object][3] == "it isn't one JSON object", said
    # It is kept whole as written, under the machine the run reached and not the one it
    # names, beside that machine's lines; and nothing else of the folder is.
    at_home = days_of(realm.root / "humus/far-one")
    assert at_home[f"{closed}.idle.json"] == kept.read_text(), at_home
    assert [name for name in at_home if not name.endswith(".jsonl")] == [f"{closed}.idle.json"]
    assert realm.asked_of("far-one") == ["lists", "about", "reads", "sums"]
    # The next pass asks again for those it didn't keep, and never for the one it did; a
    # machine holding none it lacks is asked for none.
    realm.gather()
    assert realm.asked_of("far-one")[4:] == ["lists", "sums"]
    for day in (too_long, unnamed, of_another, no_object):
        far.summed(f"{day}.json", a_sum(day)).unlink()
    realm.gather()
    assert realm.asked_of("far-one")[6:] == ["lists"]
    # Of more, the machine names only its newest eight, and a pass asks for the newest seven.
    kept.unlink()
    opened.unlink()
    for day in older:
        far.summed(f"{day}.json", b"{}")
    far.summed(f"{older[0]}.json", a_sum(older[0]))
    one = realm.run("once", "--json")
    [machine] = json.loads(one.stdout)["machines"]
    became = {day["day"]: day["did"] for day in machine["sums"]}
    assert sorted(became) == sorted(older[:7]), became
    assert sorted(became.values()) == ["summed", *["unsummed"] * 6], became
    assert became[older[0]] == "summed", became
    # None that isn't kept holds a machine being let go: only a line owed does.
    leaving = realm.run("once", "--leaving", "--by=a-tender", "far-one")
    assert leaving.returncode == 0, leaving.stderr
    assert "unsummed  " in leaving.stdout, leaving.stdout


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
        realm.run("--pause=never"),
        realm.run("--necromass=necromass"),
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
        no_log_crosses_and_what_a_pass_took_is_said,
        a_cell_a_later_log_beside_it_carries_on_laid_a_septum,
        a_machine_that_minds_work_is_asked_again_as_tolerating_it,
        a_machine_being_emptied_is_read_though_its_refusal_names_no_flag,
        a_machine_out_of_reach_costs_no_other_its_lines,
        a_machine_that_shows_no_log_where_one_is_known_is_out_of_reach,
        a_pass_reads_only_so_many_and_the_next_the_rest,
        what_is_asked_about_many_sessions_goes_a_few_at_a_time,
        a_log_too_long_is_passed_over_until_the_bound_moves,
        what_a_machine_says_is_read_as_a_strangers,
        an_answer_past_what_one_may_hold_is_left_unread,
        a_line_is_taken_only_as_the_line_it_was_asked_for,
        a_machine_with_no_necromass_is_asked_nothing_more,
        a_machine_whose_logs_lie_in_another_accounts_home_is_out_of_reach,
        a_log_necromass_fails_on_is_passed_over_and_costs_no_other,
        the_watch_goes_on_past_a_pass_that_fails,
        the_watch_ends_itself_at_what_it_is_held_to,
        a_node_that_hears_no_watch_is_said_and_dialled_again,
        a_machine_slow_to_read_costs_the_watch_that_log_and_never_its_end,
        a_run_that_answered_is_left_to_end_by_itself,
        an_answer_held_open_past_its_run_costs_the_watch_that_machines_pass_alone,
        a_pass_of_every_machine_that_reaches_none_is_said_once,
        a_start_before_the_node_answers_gathers_once_it_does,
        what_the_watch_cant_finish_is_tried_so_often_and_said,
        a_gatherer_asked_to_stop_ends_as_its_unit_expects,
        machines_are_asked_one_at_a_time_a_pause_apart,
        the_watch_says_each_machine_as_it_is_done,
        the_watch_says_a_log_left_alone_again_only_once_its_fate_changes,
        it_gathers_when_the_node_says_a_session_elsewhere_ended,
        a_machine_owed_a_pass_that_the_node_names_to_none_is_tried_again,
        a_machine_come_back_into_reach_is_gathered_once_by_the_watchs_own_look,
        a_machine_started_as_the_watch_starts_is_gathered_by_its_first_look,
        a_machine_booted_since_its_pass_is_gathered_though_no_look_found_it_out,
        a_look_that_is_due_comes_before_the_ends_that_are,
        a_machine_come_back_is_passed_again_while_each_pass_writes_a_line,
        a_line_is_written_where_its_cell_ended_by_that_machines_own_necromass,
        an_end_its_node_says_was_asked_names_who_asked_it,
        a_node_that_refuses_to_say_who_asked_costs_no_line_and_one_ask_a_pass,
        a_machine_reads_the_one_log_it_is_asked_as_it_is_asked,
        a_line_taken_after_one_cut_short_starts_on_a_line_of_its_own,
        a_machine_being_let_go_leaves_every_line,
        a_machine_let_go_owing_a_line_is_said_by_how_it_ends,
        a_machines_day_summed_comes_home_whole_and_only_as_one,
        the_gatherer_answers_as_a_command_does,
    ]
    for case in cases:
        with tempfile.TemporaryDirectory() as root:
            case(Realm(sys.argv[1], sys.argv[2], sys.argv[3], Path(root)))
        print(f"ok  {case.__name__}")


if __name__ == "__main__":
    main()
