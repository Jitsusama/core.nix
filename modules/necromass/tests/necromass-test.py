"""Run necromass over a machine's sessions as the harness leaves them, for checks.nix.

Each case builds the folders a sweep reads, pi's logs, the harness's records, the mesh's
presences, a pi host's roster and the kernel's processes, shaped as they are on a machine, runs
the program as its timer does, and reads the humus it wrote.

usage: necromass-test.py NECROMASS.PY
"""

from __future__ import annotations

import json
import os
import subprocess
import sys
import tempfile
import time
from dataclasses import dataclass
from datetime import UTC, datetime
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Mapping

BOOT = "808eb15e-d5f9-4ca0-89cb-2f84a8f98bbb"
QUEST = "QEST-20261129-SJ9KW9"
USAGE = 64
NOT_FOUND = 66
# How wide a help's lines may run, in cells, for a program that isn't on the terminal kit.
WIDEST = 60
# When every settled log was last written: two hours before the run.
SETTLED = time.time() - 7200
DAY = datetime.fromtimestamp(SETTLED, UTC).date().isoformat()
# When a log nothing vouches for was last written, to have ended: two days before the run.
LONG_QUIET = time.time() - 2 * 86400
MACHINE = "--machine=a-machine"
# A record that says nothing of how its session closed, as one that died leaves.
KNOWN = {"quest": QUEST}
PARENT = "/home/joel/.pi/agent/sessions/--home-joel-src--/2026-11-29T19-00-00-000Z_parent.jsonl"


def entry(kind: str, at: str, **rest: object) -> dict[str, object]:
    """One entry of a log, as pi writes it."""
    return {"type": kind, "id": at[-6:], "parentId": None, "timestamp": at, **rest}


def assistant(at: str, cost: float, *content: dict[str, object]) -> dict[str, object]:
    """Make a turn, with what it cost."""
    message = {"role": "assistant", "content": list(content), "usage": {"cost": {"total": cost}}}
    return entry("message", at, message=message)


def call(call_id: str, tool: str, **arguments: object) -> dict[str, object]:
    """Make a tool's call, as a turn carries it."""
    return {"type": "toolCall", "id": call_id, "name": tool, "arguments": arguments}


def result(at: str, call_id: str, text: str, **details: object) -> dict[str, object]:
    """Make a tool's result, which is no error even when the tool refused."""
    message = {
        "role": "toolResult",
        "toolCallId": call_id,
        "content": [{"type": "text", "text": text}],
        "details": details,
        "isError": False,
    }
    return entry("message", at, message=message)


@dataclass
class Machine:
    """A machine's folders, and the program run over them."""

    program: str
    root: Path

    def log(
        self,
        session: str,
        *entries: dict[str, object] | str,
        written: float = SETTLED,
        parent: str | None = None,
    ) -> Path:
        """Write a session's log, last written when `written` says; text is a line as it is.

        One with a `parent` is a fork, whose header pi stamps when it was forked.
        """
        folder = self.root / "sessions/--home-joel-src--"
        folder.mkdir(parents=True, exist_ok=True)
        path = folder / f"2026-11-29T19-50-00-000Z_{session}.jsonl"
        header: dict[str, object] = {
            "type": "session",
            "version": 3,
            "id": session,
            "timestamp": "2026-11-29T19:50:00.000Z",
            "cwd": "/home/joel/src",
        }
        lines = [header | ({"parentSession": parent} if parent else {}), *entries]
        path.write_text(
            "".join(
                (line if isinstance(line, str) else json.dumps(line, separators=(",", ":"))) + "\n"
                for line in lines
            )
        )
        os.utime(path, (written, written))
        return path

    def keep(self, folder: str, name: str, held: Mapping[str, object]) -> None:
        """Write one of the harness's files under its state."""
        path = self.root / "state" / folder / f"{name}.json"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(held))

    def process(self, pid: int, comm: bytes, script: str = "other.ts") -> None:
        """Have a process run in this boot, under a name the kernel may have cut anywhere."""
        (self.root / f"proc/{pid}").mkdir(parents=True, exist_ok=True)
        (self.root / f"proc/{pid}/comm").write_bytes(comm + b"\n")
        (self.root / f"proc/{pid}/cmdline").write_bytes(f"node\0/x/scripts/{script}\0".encode())
        boot = self.root / "proc/sys/kernel/random/boot_id"
        boot.parent.mkdir(parents=True, exist_ok=True)
        boot.write_text(BOOT + "\n")

    def run(self, *asked: str) -> subprocess.CompletedProcess[str]:
        """Run the program over the machine, in a zone that's the same everywhere."""
        places = [f"--{name}={self.root / name}" for name in ("sessions", "state", "humus", "proc")]
        # The command as built runs by its own first line; the file alone, by this Python.
        built = os.access(self.program, os.X_OK)
        return subprocess.run(
            [*([] if built else [sys.executable]), self.program, *asked, *places, MACHINE],
            capture_output=True,
            text=True,
            check=False,
            env={"TZ": "UTC", "HOME": str(self.root)},
        )

    def sweep(self) -> dict[str, object]:
        """Sweep, and give the count it answers with."""
        swept = self.run("sweep", "--json", f"--day={DAY}")
        assert swept.returncode == 0, swept.stderr
        counted: dict[str, object] = json.loads(swept.stdout)
        return counted

    def humus(self) -> list[dict[str, object]]:
        """Every line in the humus, oldest day first."""
        days = sorted((self.root / "humus/a-machine").glob("*.jsonl"))
        return [json.loads(line) for day in days for line in day.read_text().splitlines()]

    def kept(self, *names: str) -> dict[str, object]:
        """Give these fields of the one line in the humus."""
        [line] = self.humus()
        return {name: line[name] for name in names}


def a_landed_cell_leaves_everything(machine: Machine) -> None:
    session = "01a229ec-3991-7232-8001-69610712d2f9"
    spore = "SPORE. You are one cell. WHAT ENDS YOU: your part merged, or $60 eaten."
    own = 'Done.\nnecromass: {"learnt": ["a", "b", "c", "d", "e", "f"], "undone": ["x"]}'
    log = machine.log(
        session,
        entry(
            "custom",
            "2026-11-29T19:50:01.000Z",
            customType="quest-workflow",
            data={"questId": QUEST},
        ),
        entry("session_info", "2026-11-29T19:50:02.000Z", name="Necromass"),
        # A model call an extension made off the agent's loop.
        entry(
            "custom",
            "2026-11-29T19:50:02.500Z",
            customType="side",
            data={"usage": {"cost": {"total": 0.5}}},
        ),
        entry("message", "2026-11-29T19:50:03.000Z", message={"role": "user", "content": spore}),
        assistant(
            "2026-11-29T19:51:00.000Z", 1.25, call("c1", "work", action="record", tree="wt-a")
        ),
        result(
            "2026-11-29T19:51:01.000Z",
            "c1",
            "▫ Recorded 2 paths in wt-a at ba351c8fa269.",
            ok=True,
            commit="ba351c8fa26908003dfe275f5adb815830e69581",
        ),
        assistant(
            "2026-11-29T19:52:00.000Z",
            2.5,
            call("c2", "review_offer", action="merge"),
            call("c4", "work", action="branch", tree="wt-b", name="jitsusama/refused"),
        ),
        result(
            "2026-11-29T19:52:01.000Z",
            "c2",
            "⊘ Its checks haven't passed.",
            error="Its checks haven't passed.",
        ),
        # A branch the work tool refused to make is no tip.
        result("2026-11-29T19:52:02.000Z", "c4", "⊘ wt-b isn't held.", error="wt-b isn't held."),
        assistant("2026-11-29T19:53:00.000Z", 0.5, call("c3", "review_offer", action="merge")),
        result(
            "2026-11-29T19:53:01.000Z", "c3", "✔ merged", ok=True, change="Jitsusama/core.nix#7620"
        ),
        entry(
            "compaction", "2026-11-29T19:54:00.000Z", summary="s", usage={"cost": {"total": 0.75}}
        ),
        assistant("2026-11-29T21:10:00.000Z", 1.0, {"type": "text", "text": own}),
    )
    machine.keep(
        "quest-workflow/sessions",
        session,
        {
            "sessionId": session,
            "quest": QUEST,
            "closedAt": "2026-11-29T21:10:05.000Z",
            "endReason": "quit",
        },
    )
    machine.keep(
        "mesh-workflow/presence",
        session,
        {
            "session": session,
            "addresses": ["SJ9KW9", "0712D2F9"],
            "ended": "2026-11-29T21:10:06.000Z",
            "landings": [
                {"ref": "core.nix#7601", "url": "https://github.com/Jitsusama/core.nix/pull/7601"},
                {"ref": "PLAN-20261129-27TE15#4", "what": "Merged."},
            ],
            "trees": [{"key": "wt-a", "branch": "jitsusama/necromass"}],
        },
    )
    counted = machine.sweep()
    assert counted["ended"] == counted["written"] == counted["wrote"] == 1, counted
    [line] = machine.humus()
    assert line == {
        "v": 1,
        "cell": "SJ9KW9",
        "session": session,
        "machine": "a-machine",
        "hypha": QUEST,
        "before": None,
        "born": "2026-11-29T19:50:00+00:00",
        "ended": "2026-11-29T21:10:05+00:00",
        "how": "landed",
        "end_reason": "quit",
        "turns": 4,
        "eaten_usd": 6.5,
        "expected_usd": 60.0,
        "landings": ["core.nix#7601", "core.nix#7620"],
        "ticked": ["PLAN-20261129-27TE15#4"],
        "tip": {
            "tree": "wt-a",
            "branch": "jitsusama/necromass",
            "commit": "ba351c8fa26908003dfe275f5adb815830e69581",
        },
        "learnt": ["a", "b", "c", "d", "e"],
        "undone": ["x"],
        "title": "Necromass",
        "log": str(log),
        "log_bytes": log.stat().st_size,
    }, line


def a_cell_that_died_with_no_last_act_is_lost(machine: Machine) -> None:
    session = "01a17524-2348-7657-89f1-5d0587b80263"
    machine.log(
        session,
        assistant("2026-11-29T20:00:00.000Z", 0.1, call("b1", "bash", command="true")),
        # The last it wrote is a result nothing of a necromass waits on, and still its end.
        result("2026-11-29T20:05:00.000Z", "b1", 'said "role":"toolResult" and "timestamp":"x"'),
        '{"type":"message","id":"cut sho',
    )
    # Its record's close is from before it was resumed, so it says nothing of this end.
    record = {"quest": QUEST, "closedAt": "2026-11-29T19:00:00.000Z", "endReason": "quit"}
    machine.keep("quest-workflow/sessions", session, record)
    machine.sweep()
    kept = machine.kept("cell", "how", "end_reason", "ended", "learnt", "tip")
    assert kept == {
        "cell": "SJ9KW9",
        "how": "lost",
        "end_reason": None,
        "ended": "2026-11-29T20:05:00+00:00",
        "learnt": [],
        "tip": {"tree": "/home/joel/src", "branch": None, "commit": None},
    }, kept


def a_cell_the_harness_saw_die_is_lost(machine: Machine) -> None:
    machine.log("died", assistant("2026-11-29T20:00:00.000Z", 0.1))
    closed = datetime.fromtimestamp(SETTLED + 1, UTC).isoformat()
    record = {"closedAt": closed, "endReason": "died", "process": {"pid": 41, "bootToken": BOOT}}
    # The pid it ran as is another pi's by now, and its record's close still ends it.
    machine.process(41, b"pi")
    machine.keep("quest-workflow/sessions", "died", record)
    machine.sweep()
    kept = machine.kept("how", "end_reason")
    assert kept == {"how": "lost", "end_reason": "died"}, kept


def a_cell_that_quit_having_landed_nothing_isnt_known(machine: Machine) -> None:
    machine.log("quit", assistant("2026-11-29T20:00:00.000Z", 0.1))
    closed = datetime.fromtimestamp(SETTLED + 1, UTC).isoformat()
    machine.keep("quest-workflow/sessions", "quit", {"closedAt": closed, "endReason": "quit"})
    machine.sweep()
    kept = machine.kept("how", "end_reason")
    assert kept == {"how": "unknown", "end_reason": "quit"}, kept


def a_cell_the_harness_never_knew_isnt_known(machine: Machine) -> None:
    turn = assistant("2026-11-29T20:00:00.000Z", 0.1)
    machine.log("01a1ecbf-f3f7-76e8-8e98-0c290fec91ef", turn, written=LONG_QUIET)
    # Nothing vouches for this one either, and two hours' quiet isn't an end.
    machine.log("pausing", turn)
    machine.sweep()
    kept = machine.kept("cell", "how", "hypha")
    assert kept == {"cell": "0FEC91EF", "how": "unknown", "hypha": None}, kept


def a_tip_is_of_one_tree(machine: Machine) -> None:
    machine.log(
        "moved",
        assistant("2026-11-29T20:00:00.000Z", 0.1, call("w1", "work", action="record", tree="a")),
        result("2026-11-29T20:00:01.000Z", "w1", "▫ Recorded 1 path in a at 1111111.", commit="1"),
        assistant("2026-11-29T20:01:00.000Z", 0.1, call("w2", "work", action="status", tree="b")),
        result("2026-11-29T20:01:01.000Z", "w2", "▫ b is clean, on a branch of its own."),
    )
    held = {"session": "moved", "trees": [{"key": "a", "branch": "of-a", "commit": "1"}]}
    machine.keep("mesh-workflow/presence", "moved", held)
    machine.sweep()
    kept = machine.kept("tip")
    assert kept == {"tip": {"tree": "b", "branch": None, "commit": None}}, kept


def a_forked_cell_counts_only_its_own(machine: Machine) -> None:
    machine.log(
        "fork",
        # What the parent did, copied in at the times it did it, before the fork's header's.
        assistant("2026-11-29T19:40:00.000Z", 5.0, call("p1", "review_offer", action="merge")),
        result("2026-11-29T19:40:01.000Z", "p1", "merged", ok=True, change="Jitsusama/x#1"),
        entry("session_info", "2026-11-29T19:41:00.000Z", name="The Parent's"),
        assistant("2026-11-29T19:55:00.000Z", 0.25),
        parent=PARENT,
    )
    machine.keep("quest-workflow/sessions", "fork", KNOWN)
    machine.sweep()
    kept = machine.kept("before", "turns", "eaten_usd", "landings", "title", "ended")
    assert kept == {
        "before": "parent",
        "turns": 1,
        "eaten_usd": 0.25,
        "landings": [],
        "title": None,
        "ended": "2026-11-29T19:55:00+00:00",
    }, kept


def only_an_ended_cell_leaves_one(machine: Machine) -> None:
    turn = assistant("2026-11-29T20:00:00.000Z", 0.1)
    machine.process(41, b"pi")
    machine.process(42, b"zsh")
    machine.process(43, b"node", "pi-host.ts")
    # A name cut mid-character, as the kernel cuts one at fifteen bytes.
    machine.process(44, b"caf\xc3")
    running = {"pid": 41, "bootToken": BOOT}
    machine.keep("mesh-workflow/presence", "parked", {"session": "parked", "state": "parked"})
    closed = datetime.fromtimestamp(SETTLED + 1, UTC).isoformat()
    stale = datetime.fromtimestamp(SETTLED - 3600, UTC).isoformat()
    machine.keep("quest-workflow/sessions", "asleep", {"closedAt": closed, "endReason": "parked"})
    # A swap closes a record and leaves its pi running the session.
    swapped = {"closedAt": closed, "endReason": "swapped", "process": running}
    machine.keep("quest-workflow/sessions", "swapped", swapped)
    # A close from before its last write says nothing of a session whose pi runs.
    resumed = {"closedAt": stale, "endReason": "quit", "process": running}
    machine.keep("quest-workflow/sessions", "resumed", resumed)
    # Each of these two has a record, so only its roster or its fresh log leaves it alone.
    machine.keep("quest-workflow/sessions", "hosted", KNOWN)
    machine.keep("quest-workflow/sessions", "writing", KNOWN)
    # Two files speak for one session: this machine's, whose pi runs, and a mirrored one.
    machine.keep(
        "mesh-workflow/presence", "both", {"session": "both", "owner": {"pid": 41, "bootId": BOOT}}
    )
    machine.keep(
        "mesh-workflow/presence",
        "both-mirrored",
        {"session": "both", "machine": "another", "ended": "2026-11-29T20:00:01.000Z"},
    )
    # One whose presence says it ended by its state, though its pid is a pi's by now.
    machine.keep(
        "mesh-workflow/presence",
        "said",
        {"session": "said", "state": "ended", "owner": {"pid": 41, "bootId": BOOT}},
    )
    machine.keep(
        "mesh-workflow/presence", "odd", {"session": "odd", "owner": {"pid": 44, "bootId": BOOT}}
    )
    # One whose presence was stamped ended since its last write, and one stamped before it,
    # which a pi has resumed since.
    owned: dict[str, object] = {"owner": {"pid": 41, "bootId": BOOT}}
    machine.keep(
        "mesh-workflow/presence", "stamped", {**owned, "session": "stamped", "ended": closed}
    )
    machine.keep(
        "mesh-workflow/presence", "restamped", {**owned, "session": "restamped", "ended": stale}
    )
    # A further realm keeps its presences, records and rosters in a folder of its own.
    machine.keep("realms/other/mesh-workflow/presence", "far", {**owned, "session": "far"})
    machine.keep("realms/other/quest-workflow/sessions", "far-held", KNOWN)
    machine.keep("realms/other/host-rosters", "attended", {"sessions": [{"sessionId": "far-held"}]})
    machine.keep("quest-workflow/sessions", "marked", KNOWN)
    machine.keep("park-workflow/parked", "marked", {"session": "marked"})
    machine.keep("host-rosters", "work-background", {"sessions": [{"sessionId": "hosted"}]})
    # A host that runs, and whose roster doesn't hold the session it once owned.
    machine.keep(
        "mesh-workflow/presence",
        "unhosted",
        {"session": "unhosted", "owner": {"pid": 43, "bootId": BOOT}},
    )
    # One the mesh mirrored from another machine, whose pid and boot are that machine's.
    machine.keep(
        "mesh-workflow/presence",
        "elsewhere",
        {"session": "elsewhere", "machine": "another", "owner": {"pid": 9, "bootId": "y"}},
    )
    # One the mesh doesn't know, whose record names the pi that runs it.
    machine.keep("quest-workflow/sessions", "recorded", {"process": {"pid": 41, "bootToken": BOOT}})
    machine.keep(
        "mesh-workflow/presence", "live", {"session": "live", "owner": {"pid": 41, "bootId": BOOT}}
    )
    machine.keep(
        "mesh-workflow/presence",
        "reused",
        {"session": "reused", "owner": {"pid": 42, "bootId": BOOT}},
    )
    machine.keep(
        "mesh-workflow/presence",
        "rebooted",
        {"session": "rebooted", "owner": {"pid": 41, "bootId": "x"}},
    )
    left_alone = ("parked", "asleep", "marked", "hosted", "live", "elsewhere", "recorded")
    ended = ("odd", "rebooted", "reused", "said", "stamped", "unhosted")
    carried_on = ("swapped", "resumed", "restamped", "both", "far", "far-held")
    for session in (*left_alone, *carried_on, *ended):
        machine.log(session, turn)
    machine.log("writing", turn, written=time.time())
    counted = machine.sweep()
    wrote = sorted(str(line["session"]) for line in machine.humus())
    assert wrote == list(ended), wrote
    assert (counted["ended"], counted["written"]) == (6, 6), counted


def a_torn_roster_ends_nothing_a_host_owns(machine: Machine) -> None:
    machine.process(43, b"node", "pi-host.ts")
    machine.log("held", assistant("2026-11-29T20:00:00.000Z", 0.1))
    machine.keep(
        "mesh-workflow/presence", "held", {"session": "held", "owner": {"pid": 43, "bootId": BOOT}}
    )
    roster = machine.root / "state/host-rosters/work-background.json"
    roster.parent.mkdir(parents=True)
    roster.write_text('{"sessions": [{"sessionId": "he')
    assert machine.sweep()["wrote"] == 0, "a roster caught mid-write ended what its host holds"
    machine.keep("host-rosters", "work-background", {"sessions": []})
    assert machine.sweep()["wrote"] == 1, "a host's roster let go of a session, and it lives"


def what_cant_be_read_costs_only_itself(machine: Machine) -> None:
    turn = assistant("2026-11-29T20:00:00.000Z", 0.1)
    # A title holding half a character, as a cut string leaves, which no UTF-8 can say.
    halved = '{"type":"session_info","timestamp":"2026-11-29T20:01:00.000Z","name":"a \\ud83d"}'
    machine.log("halved", turn, halved)
    machine.log("whole", turn)
    # A log that can't be opened at all: a folder by a log's name.
    folder = machine.root / "sessions/--home-joel-src--/2026-11-29T19-50-00-000Z_folder.jsonl"
    folder.mkdir()
    os.utime(folder, (SETTLED, SETTLED))
    for session in ("halved", "whole", "folder"):
        machine.keep("quest-workflow/sessions", session, KNOWN)
    # The day of the humus they ended on, whose last line a crash cut short, mid-character.
    day = machine.root / "humus/a-machine/2026-11-29.jsonl"
    day.parent.mkdir(parents=True)
    day.write_bytes(b'{"log":"/gone","log_bytes":1}\n{"log":"/cut","title":"\xc3')
    swept = machine.run("sweep", "--json", f"--day={DAY}")
    assert swept.returncode == 0, swept.stderr
    assert swept.stderr.startswith(f"unread  {folder}: "), swept.stderr
    counted = json.loads(swept.stdout)
    assert (counted["ended"], counted["written"], counted["wrote"]) == (3, 2, 2), counted
    assert [cell["session"] for cell in counted["without"]] == ["folder"], counted
    lines = day.read_bytes().splitlines()[2:]
    assert sorted(json.loads(line)["session"] for line in lines) == ["halved", "whole"], lines
    assert machine.sweep()["wrote"] == 0, "a line written after a cut one isn't read back"


def a_cell_resumed_and_ended_again_leaves_a_newer_one(machine: Machine) -> None:
    turn = assistant("2026-11-29T20:00:00.000Z", 0.1)
    machine.log("again", turn)
    machine.keep("quest-workflow/sessions", "again", KNOWN)
    before = machine.run("count", "--json", f"--day={DAY}")
    without = json.loads(before.stdout)
    assert (without["ended"], without["written"]) == (1, 0), without
    assert [cell["session"] for cell in without["without"]] == ["again"], without
    assert machine.sweep()["wrote"] == 1
    assert machine.sweep()["wrote"] == 0, "a log read at its size is read again"
    machine.log("again", turn, assistant("2026-11-29T20:30:00.000Z", 0.1))
    counted = machine.sweep()
    assert (counted["wrote"], counted["ended"], counted["written"]) == (1, 1, 1), counted
    assert [line["turns"] for line in machine.humus()] == [1, 2]
    # A log back at a size it was read at, as one rewritten shorter is, isn't read again.
    machine.log("again", turn)
    assert machine.sweep()["wrote"] == 0, "a log at a size already read is read every sweep"


def it_answers_as_a_command_does(machine: Machine) -> None:
    helped = machine.run("--help")
    assert (helped.returncode, helped.stderr) == (0, ""), helped
    assert helped.stdout.startswith("necromass  "), helped.stdout
    assert all(len(line) <= WIDEST for line in helped.stdout.splitlines()), helped.stdout
    assert machine.run("--version").stdout == "necromass 1\n"
    wrong = machine.run("--sideways")
    assert wrong.returncode == USAGE, wrong
    assert wrong.stderr.startswith("x necromass was asked wrongly\n"), wrong.stderr
    assert machine.run("count").returncode == NOT_FOUND, "no session logs, and it counted"
    machine.log("one", assistant("2026-11-29T20:00:00.000Z", 0.1))
    machine.keep("quest-workflow/sessions", "one", KNOWN)
    said = machine.run("sweep", f"--day={DAY}").stdout.splitlines()
    assert said == [
        f"{DAY} on a-machine: 1 cell ended, 1 left a necromass",
        "wrote  1, 0 logs unread",
    ], said


def main() -> None:
    """Run each case over a machine of its own."""
    cases = [
        a_landed_cell_leaves_everything,
        a_cell_that_died_with_no_last_act_is_lost,
        a_cell_the_harness_saw_die_is_lost,
        a_cell_that_quit_having_landed_nothing_isnt_known,
        a_cell_the_harness_never_knew_isnt_known,
        a_tip_is_of_one_tree,
        a_forked_cell_counts_only_its_own,
        only_an_ended_cell_leaves_one,
        a_torn_roster_ends_nothing_a_host_owns,
        what_cant_be_read_costs_only_itself,
        a_cell_resumed_and_ended_again_leaves_a_newer_one,
        it_answers_as_a_command_does,
    ]
    for case in cases:
        with tempfile.TemporaryDirectory() as root:
            case(Machine(sys.argv[1], Path(root)))
        print(f"ok  {case.__name__}")


if __name__ == "__main__":
    main()
