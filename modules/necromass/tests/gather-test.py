"""Run necromass-gather over machines made up as the harness leaves them, for checks.nix.

Each case makes the folders a machine another made keeps, pi's logs and the harness's
records, presences and park marks, has node-stand-in.sh answer for the node and run what a
machine is asked in that machine's folder, runs the gatherer as built, and reads the humus
`necromass write` filed for it and what the gatherer answered.

usage: gather-test.py NECROMASS-GATHER NECROMASS NODE-STAND-IN.SH
"""

from __future__ import annotations

import base64
import json
import os
import resource
import select
import shutil
import socket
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
    from collections.abc import Mapping

USAGE = 64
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
SAID_AT_MOST = 200
# What the gatherer is given to run in while a machine sends it a line that would swell,
# and what that line would swell to: twice it.
ROOM = 1 << 30
# The most bytes the node carries as one run's command, its words joined by spaces.
RUN_AT_MOST = 8192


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
        """Write one of the harness's files about a session under this machine's state."""
        path = self.home / ".local/state/pi/agentic-harness.pi" / folder / f"{session(number)}.json"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(held or {}))

    def closed(self, number: int, reason: str = "quit", at: float = ENDED + 5) -> None:
        """Have the harness's record say a session closed, for this reason, since its log."""
        closing = {"quest": QUEST, "closedAt": stamp(at), "endReason": reason}
        self.keep("quest-workflow/sessions", number, closing)

    def says(self, what: str, *lines: str) -> None:
        """Have this machine answer `what` with these lines, whatever it is asked."""
        (self.home / f"{what}.says").write_text("".join(line + "\n" for line in lines))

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

    def __post_init__(self) -> None:
        """Start with no machine and no session running."""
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
            "PATH": os.environ["PATH"],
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
    # Nothing fetched is kept, and nothing is filed under this machine's own name.
    left = sorted(path.name for path in (realm.root / "kept").iterdir())
    assert left == [], f"a pass left {left} behind it"
    assert realm.humus(MAKER) == []
    # Asked again, it fetches nothing: the humus has both lines.
    assert set(realm.became().values()) == {"held"}
    asked = ["lists", "about", "bytes", "lay", "bytes", "lay", "lists"]
    assert realm.asked_of("far-one") == asked
    assert len(realm.humus("far-one")) == len(lines)


def only_a_machine_this_one_made_is_asked(realm: Realm) -> None:
    realm.machine("far-one").log(1, written=LONG_QUIET)
    realm.machine("another-s", made_by="another").log(2, written=LONG_QUIET)
    assert list(realm.gather()) == ["far-one"]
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
    # One that ended: its record closed since on a signal.
    far.log(7)
    far.closed(7, "signalled")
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
    }
    assert [line["session"] for line in realm.humus("far-one")] == [session(7)]


def a_session_that_moved_leaves_no_line_where_it_left(realm: Realm) -> None:
    left = realm.machine("far-left")
    left.log(1, turns=1)
    left.closed(1)
    went = realm.machine("far-went")
    went.log(1, turns=4)
    went.closed(1, "signalled")
    # One that moved to this machine, whose own sweep writes its line.
    left.log(2)
    left.closed(2)
    own = realm.root / "own-sessions/--a-tree--" / named(2)
    own.parent.mkdir(parents=True)
    own.write_text("")
    became = realm.became()
    assert became == {
        ("far-left", session(1)): "moved",
        ("far-left", session(2)): "moved",
        ("far-went", session(1)): "wrote",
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
    machines = realm.gather()
    gone = Answered(reached=False, why="mycelium: no machine far-gone is in reach", logs=[])
    assert machines["far-gone"] == gone
    assert [line["session"] for line in realm.humus("far-one")] == [session(1)]
    said = realm.run().stdout.splitlines()
    assert said[0] == "unreached  far-gone  mycelium: no machine far-gone is in reach", said
    assert said[-1] == "far-one  1 logs, 0 lines written", said


def a_pass_fetches_only_so_many_and_the_next_the_rest(realm: Realm) -> None:
    far = realm.machine("far-one")
    for number in (1, 2, 3):
        far.log(number, written=LONG_QUIET + number)
    first = {name[1]: did for name, did in realm.became("--at-most=2").items()}
    # The newest come first, as the ends a tender most wants.
    assert first == {session(1): "later", session(2): "wrote", session(3): "wrote"}
    second = {name[1]: did for name, did in realm.became("--at-most=2").items()}
    assert second == {session(1): "wrote", session(2): "held", session(3): "held"}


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


def a_log_too_long_is_passed_over_once_and_said(realm: Realm) -> None:
    far = realm.machine("far-one")
    far.log(1, written=LONG_QUIET)
    for _ in ("judged", "kept"):
        [one] = realm.gather("--longest=0")["far-one"].logs
        assert one["did"] == "too long", one
    # The second pass knew it by what the first kept, and asked nothing of it.
    assert realm.asked_of("far-one") == ["lists", "about", "lists"]
    assert realm.humus("far-one") == []


def what_a_machine_says_is_read_as_a_strangers(realm: Realm) -> None:
    far = realm.machine("far-one")
    quiet = int(LONG_QUIET)
    listed = [f"home {far.sessions}", f"now {int(time.time())}"]
    # Names that are no log's: a way out of the folder, a command, and a line of no shape.
    listed += [f"log 10 {quiet} ../../../../etc/passwd", "log x y z", "what is this"]
    listed += [f"log 10 {quiet} 2026-11-29T19-50-00-000Z_$(touch${{IFS}}reached).jsonl"]
    far.says("lists", *listed, f"log 30 {quiet} {named(1)}", "end")
    far.says("about", f"about {session(1)}", "sessions !!not base64!!", "end")
    # More than the thirty bytes it listed, then what is no base64, then less.
    more = base64.b64encode(zstd.compress(b"x" * 100)).decode()
    less = base64.b64encode(zstd.compress(b"x" * 10)).decode()
    for sent, why in (
        (more, "sent more than"),
        ("!!", "couldn't be read"),
        (less, "sent less than"),
    ):
        far.says("bytes", f"log 30 {quiet}", sent, "end")
        [one] = realm.gather()["far-one"].logs
        assert (one["session"], one["did"]) == (session(1), "unsent"), one
        assert why in one["why"], one
    # A line that would swell to twice what the gatherer has to run in is refused unheld.
    far.says("bytes", f"log 30 {quiet}", swelling(2 * ROOM), "end")
    soft, hard = resource.getrlimit(resource.RLIMIT_AS)
    resource.setrlimit(resource.RLIMIT_AS, (ROOM, hard))
    try:
        [one] = realm.gather()["far-one"].logs
    finally:
        resource.setrlimit(resource.RLIMIT_AS, (soft, hard))
    assert "sent more than" in one["why"], one
    # One it says was written since it was listed, and one it says is gone.
    for first, why in ((f"log 31 {quiet}", "written since"), ("gone", "gone from there")):
        far.says("bytes", first, "end")
        [one] = realm.gather()["far-one"].logs
        assert why in one["why"], one
    # An answer that never says it ended is of a machine out of reach, and so is one that
    # lists more logs than any machine holds.
    far.says("lists", *listed)
    assert realm.gather()["far-one"].reached is False, "an answer with no end was taken whole"
    many = [f"log 1 {quiet} {named(number)}" for number in range(LISTED_AT_MOST + 1)]
    far.says("lists", *listed, *many, "end")
    over = realm.gather()["far-one"]
    assert (over.reached, over.why) == (False, f"it listed more than {LISTED_AT_MOST} logs")
    # What it chose of a failed run's last words is said with nothing a terminal acts on.
    (far.home / "complaint").write_text("\x1b[31mred\x07 " + "x" * 500 + "\n")
    said = realm.run().stdout
    words = "?[31mred? " + "x" * (SAID_AT_MOST - len("?[31mred? "))
    assert said == f"unreached  far-one  {words}\n", said
    assert realm.humus("far-one") == []
    strays = sorted(path.name for path in realm.root.iterdir())
    assert strays == ["far", "kept", "machines.json", "ran", "sent", "sessions.json"], strays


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
    path = realm.root / "node.sock"
    with socket.socket(socket.AF_UNIX) as listener:
        listener.bind(str(path))
        listener.listen()
        listener.settimeout(LONG)
        watching = subprocess.Popen(
            realm.asked("watch", "--json", "--settled=0", f"--node={path}"),
            stdout=subprocess.PIPE,
            text=True,
            env=realm.around,
            cwd=realm.root,
        )
        try:
            assert watching.stdout is not None, "the watch has nothing to say its passes on"
            # It gathers as it starts, when the session still runs.
            ready, _, _ = select.select([watching.stdout], [], [], LONG)
            assert ready, "the watch made no pass as it started"
            first = json.loads(watching.stdout.readline())["machines"][0]["logs"]
            fates = {log["session"]: log["did"] for log in first}
            assert fates == {session(1): "lives", session(4): "unsettled"}
            node, _ = listener.accept()
            with node, node.makefile("rw") as told:
                ask = json.loads(told.readline())
                assert (ask["ask"], ask["kind"], ask["when"]) == (
                    "watch",
                    "session",
                    ["state", "machine"],
                )
                own, others = f"session:{session(2)}", f"session:{session(3)}"
                died = f"session:{session(4)}"
                records = [{"key": f"session:{session(1)}", "machine": "far-one", "state": "busy"}]
                records += [{"key": died, "machine": "far-one", "state": "idle"}]
                records += [{"key": own, "machine": MAKER}, {"key": others, "machine": "another-s"}]
                # An end on this machine, and one on a machine another made, bring no pass.
                heard = [{"id": 1, "records": records}, {"id": 1, "changed": [], "gone": [own]}]
                heard += [{"id": 1, "changed": [{"key": others, "state": "ended"}], "gone": []}]
                realm.running()
                ended = {"key": f"session:{session(1)}", "state": "ended"}
                heard += [{"id": 1, "changed": [ended], "gone": [died]}]
                told.write("".join(json.dumps(answer) + "\n" for answer in heard))
                told.flush()
                ready, _, _ = select.select([watching.stdout], [], [], LONG)
                assert ready, "the watch made no pass once the node said a session ended"
                # From the machine they ended on alone, the one on the node's word alone.
                [second] = json.loads(watching.stdout.readline())["machines"]
                fates = {log["session"]: log["did"] for log in second["logs"]}
                assert second["machine"] == "far-one", second
                assert fates == {session(1): "wrote", session(4): "wrote"}
        finally:
            watching.kill()
            watching.wait()
    asked = ["lists", "about", "lists", "about", "bytes", "lay", "bytes", "lay"]
    assert realm.asked_of("far-one") == asked
    assert realm.asked_of("far-two") == ["lists", "about", "bytes", "lay"]
    assert {line["session"] for line in realm.humus("far-one")} == {session(1), session(4)}


def a_line_written_is_laid_back_where_its_cell_ended(realm: Realm) -> None:
    far = realm.machine("far-one")
    far.log(1, turns=2)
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
    # What a machine is sent lays nothing under a name that reaches past its own folder,
    # or that a command would take for a flag, whoever asks it.
    sent = (realm.root / "sent").read_text()
    before = days_of(far.home / ".local/state")
    for name in ("../elsewhere", "..", ".", "-n", ""):
        past = [sent, "far", "lay", name, "2026-11-29.jsonl", named(1), "1", "e30K"]
        refused = subprocess.run(
            [str(shutil.which("sh")), "-c", *past],
            capture_output=True,
            text=True,
            check=False,
            env=realm.around | {"HOME": str(far.home)},
            timeout=LONG,
        )
        assert (refused.returncode, refused.stdout) == (USAGE, ""), refused
    assert days_of(far.home / ".local/state") == before


def a_line_that_cant_be_laid_back_is_said_once(realm: Realm) -> None:
    # A machine gone out of reach as its line is laid gets none, then or after.
    gone = realm.machine("far-gone")
    gone.log(3, written=LONG_QUIET)
    gone.says("lay", "laid")
    [wrote, count] = realm.run("once", "far-gone").stdout.splitlines()
    assert f"the line of {named(3)}, the machine out of reach: " in wrote, wrote
    assert count == "far-gone  1 logs, 1 lines written, 1 not laid back there"
    assert realm.run("once", "far-gone").stdout == "far-gone  1 logs, 0 lines written\n"
    assert realm.asked_of("far-gone") == ["lists", "about", "bytes", "lay", "lists"]
    assert gone.humus() == {}
    # A line goes back as one word of one run, as base64, and has what that run's other
    # words leave of what the node carries. The machine here is named as long as makes
    # that a whole number of base64's fours, so a line can fill its run to the byte.
    script, day = (realm.root / "sent").read_text(), "2026-11-29.jsonl"
    size = (gone.sessions / named(3)).stat().st_size

    def lays(name: str, line: str) -> int:
        sent = base64.b64encode(line.encode()).decode()
        words = ["sh", "-c", script, "far", "lay", name, day, named(1), str(size), sent]
        return len(" ".join(words))

    name = "far-one" + "e" * ((RUN_AT_MOST - lays("far-one", "")) % 4)
    room = (RUN_AT_MOST - lays(name, "")) // 4 * 3
    far = realm.machine(name)
    log = far.log(1, written=LONG_QUIET)
    line: dict[str, object] = {"session": session(1), "machine": name, "title": ""}
    line |= {"log": str(log), "log_bytes": log.stat().st_size}
    # One byte longer than its run has room for: written here, said, and not laid.
    line["title"] = "x" * (room + 1 - len(json.dumps(line, ensure_ascii=True)))
    realm.stands_in(line, day)
    [wrote, count] = realm.run("once", name).stdout.splitlines()
    assert wrote.startswith(f"wrote  {session(1)}  {name}  "), wrote
    past = f"the line of {named(1)} being {room + 1} bytes, past the {room} its run has room for"
    assert f"not laid back there, {past}" in wrote, wrote
    assert count == f"{name}  1 logs, 1 lines written, 1 not laid back there"
    assert far.humus() == {}
    # A byte shorter makes a run of exactly what the node carries, and is laid whole; the
    # one before is never tried again.
    second = far.log(2, written=LONG_QUIET)
    line |= {"session": session(2), "log": str(second), "log_bytes": second.stat().st_size}
    line["title"] = ""
    line["title"] = "x" * (room - len(json.dumps(line, ensure_ascii=True)))
    whole = json.dumps(line, ensure_ascii=True)
    assert lays(name, whole) == RUN_AT_MOST, lays(name, whole)
    realm.stands_in(line, day)
    answered = realm.gather(name)[name].logs
    logs = {log["session"]: (log["did"], log["laid"]) for log in answered}
    assert logs == {session(1): ("held", None), session(2): ("wrote", "laid")}
    assert far.humus() == {f"{name}/{day}": whole + "\n"}


def a_machine_being_let_go_leaves_every_line(realm: Realm) -> None:
    far = realm.machine("far-one")
    # One that ended as any does, one a park marked, and one nothing says has ended.
    far.log(1)
    far.closed(1, "signalled")
    far.log(2)
    far.closed(2, "parked")
    far.keep("park-workflow/parked", 2)
    far.log(3)
    # One still running there, whose log has grown since it was listed, and one the node
    # lists on a machine that stays.
    running = far.log(4, written=time.time() - 60)
    far.log(5, written=time.time() - 60)
    realm.machine("far-two")
    realm.running((4, "far-one"), (5, "far-two"))
    # Every one is read in the one pass, whatever a pass is told to stop at.
    leaving = realm.became("--leaving", "--at-most=1", "far-one")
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
    shutil.rmtree(realm.root / "humus")
    grown = base64.b64encode(zstd.compress(running.read_bytes())).decode()
    far.says("bytes", f"log {running.stat().st_size + 10} {int(time.time())}", grown, "end")
    for number in (1, 2, 3, 5):
        (far.sessions / named(number)).unlink()
    by = realm.became("--leaving", "--by=a-tender", "far-one")
    assert by == {("far-one", session(4)): "wrote"}
    [line] = realm.humus("far-one")
    assert (line["ended_by"], line["how"]) == ("a-tender", "ended by tending"), line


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
        realm.run("watch", "--leaving", "--node=/nowhere"),
        realm.run("once", "far-one", "--by=a-tender"),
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
        a_log_too_long_is_passed_over_once_and_said,
        what_a_machine_says_is_read_as_a_strangers,
        it_gathers_when_the_node_says_a_session_elsewhere_ended,
        a_line_written_is_laid_back_where_its_cell_ended,
        a_line_that_cant_be_laid_back_is_said_once,
        a_machine_being_let_go_leaves_every_line,
        the_gatherer_answers_as_a_command_does,
    ]
    for case in cases:
        with tempfile.TemporaryDirectory() as root:
            case(Realm(sys.argv[1], sys.argv[2], sys.argv[3], Path(root)))
        print(f"ok  {case.__name__}")


if __name__ == "__main__":
    main()
