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
        self, session: str, *entries: dict[str, object] | str, written: float = SETTLED
    ) -> Path:
        """Write a session's log, last written when `written` says; text is a line as it is."""
        folder = self.root / "sessions/--home-joel-src--"
        folder.mkdir(parents=True, exist_ok=True)
        path = folder / f"2026-11-29T19-50-00-000Z_{session}.jsonl"
        header = {"type": "session", "version": 3, "id": session, "cwd": "/home/joel/src"}
        lines = [header | {"timestamp": "2026-11-29T19:50:00.000Z"}, *entries]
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

    def process(self, pid: int, comm: str) -> None:
        """Have a process run in this boot."""
        (self.root / f"proc/{pid}").mkdir(parents=True, exist_ok=True)
        (self.root / f"proc/{pid}/comm").write_text(comm + "\n")
        (self.root / f"proc/{pid}/cmdline").write_bytes(b"node\0/x/scripts/other.ts\0")
        boot = self.root / "proc/sys/kernel/random/boot_id"
        boot.parent.mkdir(parents=True, exist_ok=True)
        boot.write_text(BOOT + "\n")

    def run(self, *asked: str) -> subprocess.CompletedProcess[str]:
        """Run the program over the machine, in a zone that's the same everywhere."""
        places = [f"--{name}={self.root / name}" for name in ("sessions", "state", "humus", "proc")]
        return subprocess.run(
            [sys.executable, self.program, *asked, *places, "--machine=optimus"],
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
        days = sorted((self.root / "humus/optimus").glob("*.jsonl"))
        return [json.loads(line) for day in days for line in day.read_text().splitlines()]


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
        assistant("2026-11-29T19:52:00.000Z", 2.5, call("c2", "review_offer", action="merge")),
        result(
            "2026-11-29T19:52:01.000Z",
            "c2",
            "⊘ Its checks haven't passed.",
            error="Its checks haven't passed.",
        ),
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
        "machine": "optimus",
        "hypha": QUEST,
        "before": None,
        "born": "2026-11-29T19:50:00+00:00",
        "ended": "2026-11-29T21:10:05+00:00",
        "how": "landed",
        "end_reason": "quit",
        "turns": 4,
        "eaten_usd": 6.0,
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
        session, assistant("2026-11-29T20:00:00.000Z", 0.1), '{"type":"message","id":"cut sho'
    )
    # Its record's close is from before it was resumed, so it says nothing of this end.
    record = {"quest": QUEST, "closedAt": "2026-11-29T19:00:00.000Z", "endReason": "quit"}
    machine.keep("quest-workflow/sessions", session, record)
    machine.sweep()
    [line] = machine.humus()
    kept = {name: line[name] for name in ("cell", "how", "end_reason", "ended", "learnt", "tip")}
    assert kept == {
        "cell": "SJ9KW9",
        "how": "lost",
        "end_reason": None,
        "ended": "2026-11-29T20:00:00+00:00",
        "learnt": [],
        "tip": {"tree": "/home/joel/src", "branch": None, "commit": None},
    }, kept


def a_cell_the_harness_never_knew_isnt_known(machine: Machine) -> None:
    machine.log("01a1ecbf-f3f7-76e8-8e98-0c290fec91ef", assistant("2026-11-29T20:00:00.000Z", 0.1))
    machine.sweep()
    [line] = machine.humus()
    assert (line["cell"], line["how"], line["hypha"]) == ("0FEC91EF", "unknown", None), line


def only_an_ended_cell_leaves_one(machine: Machine) -> None:
    turn = assistant("2026-11-29T20:00:00.000Z", 0.1)
    machine.process(41, "pi")
    machine.process(42, "zsh")
    machine.keep("mesh-workflow/presence", "parked", {"session": "parked", "state": "parked"})
    closed = datetime.fromtimestamp(SETTLED + 1, UTC).isoformat()
    machine.keep("quest-workflow/sessions", "asleep", {"closedAt": closed, "endReason": "parked"})
    machine.keep("host-rosters", "work-background", {"sessions": [{"sessionId": "hosted"}]})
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
    for session in ("parked", "asleep", "hosted", "live", "reused", "rebooted"):
        machine.log(session, turn)
    machine.log("writing", turn, written=time.time())
    counted = machine.sweep()
    assert sorted(str(line["session"]) for line in machine.humus()) == ["rebooted", "reused"]
    assert (counted["ended"], counted["written"]) == (2, 2), counted


def a_cell_resumed_and_ended_again_leaves_a_newer_one(machine: Machine) -> None:
    turn = assistant("2026-11-29T20:00:00.000Z", 0.1)
    machine.log("again", turn)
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
    said = machine.run("sweep", f"--day={DAY}").stdout.splitlines()
    assert said == [
        f"{DAY} on optimus: 1 cell ended, 1 left a necromass",
        "wrote  1, 0 logs unread",
    ], said


def main() -> None:
    """Run each case over a machine of its own."""
    cases = [
        a_landed_cell_leaves_everything,
        a_cell_that_died_with_no_last_act_is_lost,
        a_cell_the_harness_never_knew_isnt_known,
        only_an_ended_cell_leaves_one,
        a_cell_resumed_and_ended_again_leaves_a_newer_one,
        it_answers_as_a_command_does,
    ]
    for case in cases:
        with tempfile.TemporaryDirectory() as root:
            case(Machine(sys.argv[1], Path(root)))
        print(f"ok  {case.__name__}")


if __name__ == "__main__":
    main()
