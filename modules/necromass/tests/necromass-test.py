"""Run necromass over a machine's sessions as the harness leaves them, for checks.nix.

Each case builds the folders a sweep reads, pi's logs, the harness's records, the mesh's
presences, a pi host's roster and the kernel's processes, shaped as they are on a machine, runs
the program as its timer does, and reads the humus it wrote. Long because every case shares the
one made-up machine and the makers of its entries, which a split would copy into each part.

usage: necromass-test.py NECROMASS.PY
"""

from __future__ import annotations

import json
import os
import resource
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
# When a log the rule has dropped was last written, to the second, and one it hasn't yet.
DROPPED = float(int(time.time()) - 31 * 86400)
NOT_YET = float(int(time.time()) - 29 * 86400)
# A change, by where it is hosted.
HOSTED = "https://github.com/Jitsusama/core.nix"
# When a log began that carries on one last written at eight: after it, and well before.
AFTER = "2026-11-29T20:00:30.000Z"
BEFORE = "2026-11-29T19:55:00.000Z"
# How much memory a sweep may hold at its peak, in kilobytes as the kernel counts a
# process's: well under the one long line it is given, and well over what Python starts at.
HELD_AT_MOST = 64 * 1024
LONG_LINE = 96
# How long a turn's line runs that is read in more than one piece, in characters.
LONG_TURN = 3 * 1024 * 1024
MEGABYTE = "x" * 1024 * 1024
MACHINE = "a-machine"
# The ask the harness sends a session it is about to end, as a peer's word carries it.
END_ASK = (
    "Mesh message [784fa5fe] (pivot) from WCJQSG to @SJ9KW9 at 21:00:\n\n"
    "This session is being ended (mesh_end from WCJQSG). Before it ends, leave your necromass"
)
# JSON nested deeper than Python follows.
TOO_DEEP = "[" * 100_000 + "]" * 100_000
# A time nothing can be added to.
LAST_MOMENT = "9999-12-31T23:59:59.999999+00:00"
# A record that says nothing of how its session closed, as one that died leaves.
KNOWN = {"quest": QUEST}
# The most a line of the harness's record of readings takes with its break, and how much
# of a day of it is read from its end.
READING_AT_MOST = 1024
READINGS_AT_MOST = 4 * 1024 * 1024
PARENT = "/home/joel/.pi/agent/sessions/--home-joel-src--/2026-11-29T19-00-00-000Z_parent.jsonl"


def entry(kind: str, at: str, **rest: object) -> dict[str, object]:
    """One entry of a log, as pi writes it."""
    return {"type": kind, "id": at[-6:], "parentId": None, "timestamp": at, **rest}


def assistant(at: str, cost: float, *content: dict[str, object]) -> dict[str, object]:
    """Make a turn, with what it cost, which stops to use a tool when it calls one."""
    calls = any(block["type"] == "toolCall" for block in content)
    message = {
        "role": "assistant",
        "content": list(content),
        "usage": {"cost": {"total": cost}},
        "stopReason": "toolUse" if calls else "stop",
    }
    return entry("message", at, message=message)


def typed(at: str, text: str) -> dict[str, object]:
    """Make a word typed to the session."""
    return entry("message", at, message={"role": "user", "content": text})


def brought(at: str, text: str, kind: str = "mesh") -> dict[str, object]:
    """Make a peer's word, as the mesh brings it, or another kind of work brought."""
    return entry("custom_message", at, customType=kind, content=text, display=True)


def reading(session: str, at: str, **rest: object) -> dict[str, object]:
    """Make one saying of a session's reading of its own record, as the harness keeps it."""
    said = {"kind": "reading", "session": session, "cell": "SJ9KW9", "at": at, "when": "idle"}
    counts = {"undelivered": 1, "open": 3, "landings": 0, "reached": 0, "merged_only": 0}
    return said | counts | {"mission": "stated", "unanswered": 0} | rest


def own_end(session: str, at: str, **rest: object) -> dict[str, object]:
    """Make the line of an end a session made of itself, as the harness's fallow record keeps it."""
    said = {"kind": "end", "session": session, "cell": "SJ9KW9", "at": at, "by": "itself"}
    left = {"quest": QUEST, "asker": "cell", "open": 2, "remains": "1796155170000-abcd1234"}
    put = {"put_to": ["HARBOR", "SKIFF1"], "put_by": "web", "taken_by": "HARBOR", "his_say": 0}
    return said | left | put | rest


def as_long_as(line: dict[str, object], length: int) -> bytes:
    """Write a line of the record that runs to `length` bytes with its break."""
    bare = len(json.dumps(line | {"pad": ""})) + 1
    return json.dumps(line | {"pad": "x" * (length - bare)}).encode() + b"\n"


def closed_as(reason: object, **rest: object) -> dict[str, object]:
    """Make a record closed a second after a settled log's last write, for a reason."""
    closed = datetime.fromtimestamp(SETTLED + 1, UTC).isoformat()
    return {"closedAt": closed, "endReason": reason, **rest}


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


@dataclass(frozen=True)
class Long:
    """A tool's result that runs to megabytes on one line, nothing of a necromass in it.

    It is written a megabyte at a time, so the test never holds it: a process's peak is
    counted from what the one that started it held.
    """

    megabytes: int
    at: str = "2026-11-29T20:00:01.000Z"

    @property
    def opening(self) -> str:
        """Give how the line opens, as pi writes a result: its time before its content."""
        return (
            f'{{"type":"message","id":"r1","parentId":null,"timestamp":"{self.at}",'
            '"message":{"role":"toolResult","toolCallId":"b1","content":"'
        )


@dataclass
class Machine:
    """A machine's folders, and the program run over them."""

    program: str
    root: Path

    def log(
        self,
        session: str,
        *entries: dict[str, object] | str | Long,
        written: float = SETTLED,
        parent: str | None = None,
        began: str = "2026-11-29T19:50:00.000Z",
    ) -> Path:
        """Write a session's log, last written when `written` says; text is a line as it is.

        One with a `parent` is a fork or a rebuild, whose header pi stamps when it `began`.
        """
        folder = self.root / "sessions/--home-joel-src--"
        folder.mkdir(parents=True, exist_ok=True)
        path = folder / f"2026-11-29T19-50-00-000Z_{session}.jsonl"
        header: dict[str, object] = {
            "type": "session",
            "version": 3,
            "id": session,
            "timestamp": began,
            "cwd": "/home/joel/src",
        }
        lines = [header | ({"parentSession": parent} if parent else {}), *entries]
        with path.open("w") as log:
            for line in lines:
                if isinstance(line, Long):
                    log.write(line.opening)
                    for _ in range(line.megabytes):
                        log.write(MEGABYTE)
                    log.write('"}}\n')
                elif isinstance(line, str):
                    log.write(line + "\n")
                else:
                    log.write(json.dumps(line, separators=(",", ":")) + "\n")
        os.utime(path, (written, written))
        return path

    def keep(self, folder: str, name: str, held: Mapping[str, object]) -> None:
        """Write one of the harness's files under its state."""
        path = self.root / "state" / folder / f"{name}.json"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(held))

    def told(
        self,
        day: str,
        *lines: Mapping[str, object] | bytes,
        realm: str | None = None,
        kept_in: str = "readings",
    ) -> None:
        """Add lines to a day of the harness's record of readings; bytes go in as they are.

        Its fallow record is kept the same way, in a folder of its own.
        """
        state = self.root / "state" / (f"realms/{realm}" if realm else "")
        (state / kept_in).mkdir(parents=True, exist_ok=True)
        with (state / kept_in / f"{day}.jsonl").open("ab") as record:
            for line in lines:
                said = line if isinstance(line, bytes) else json.dumps(line).encode() + b"\n"
                record.write(said)

    def readings(self) -> dict[str, object]:
        """Give the last reading each session's one line carries."""
        return {str(line["session"]): line["last_reading"] for line in self.humus()}

    def process(
        self, pid: int, comm: bytes, script: str = "other.ts", line: bytes | None = None
    ) -> None:
        """Have a process run in this boot, under a name the kernel may have cut anywhere.

        It runs node on `script`, unless `line` gives its whole command line.
        """
        (self.root / f"proc/{pid}").mkdir(parents=True, exist_ok=True)
        (self.root / f"proc/{pid}/comm").write_bytes(comm + b"\n")
        cmdline = line if line is not None else f"node\0/x/scripts/{script}\0".encode()
        (self.root / f"proc/{pid}/cmdline").write_bytes(cmdline)
        boot = self.root / "proc/sys/kernel/random/boot_id"
        boot.parent.mkdir(parents=True, exist_ok=True)
        boot.write_text(BOOT + "\n")

    def run(
        self, *asked: str, machine: str | None = MACHINE, unsaid: tuple[str, ...] = ()
    ) -> subprocess.CompletedProcess[str]:
        """Run the program over the machine, in a zone that's the same everywhere.

        Each place `unsaid` is left for the program to find as it does when nobody says.
        """
        named = [name for name in ("sessions", "state", "humus", "proc") if name not in unsaid]
        places = [f"--{name}={self.root / name}" for name in named]
        places += [f"--machine={machine}"] if machine is not None else []
        # The command as built runs by its own first line; the file alone, by this Python.
        built = os.access(self.program, os.X_OK)
        return subprocess.run(
            [*([] if built else [sys.executable]), self.program, *asked, *places],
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

    def humus(self, machine: str = MACHINE) -> list[dict[str, object]]:
        """Every line in a machine's part of the humus, oldest day first."""
        days = sorted((self.root / "humus" / machine).glob("*.jsonl"))
        return [json.loads(line) for day in days for line in day.read_text().splitlines()]

    def kept(self, *names: str) -> dict[str, object]:
        """Give these fields of the one line in the humus."""
        [line] = self.humus()
        return {name: line[name] for name in names}

    def ended(self, session: str, record: Mapping[str, object]) -> None:
        """Have a session whose log stops between turns, with this record of it."""
        self.log(session, assistant("2026-11-29T20:00:00.000Z", 0.1))
        self.keep("quest-workflow/sessions", session, record)

    def how(self) -> dict[str, tuple[object, object]]:
        """Give how each session's one line says it ended, and the reason given."""
        lines = self.humus()
        said = {str(line["session"]): (line["how"], line["end_reason"]) for line in lines}
        assert len(said) == len(lines), "a session has two lines"
        return said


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
        assistant(
            "2026-11-29T19:53:00.000Z",
            0.5,
            call("c3", "review_offer", action="merge"),
            call("c5", "review_offer", action="merge", change="quay/wharf#9"),
            call("c6", "review_offer", action="merge", change=f"{HOSTED}/pull/7621"),
        ),
        # A merge that went through, as the tool says one: what it merged is in its words.
        result(
            "2026-11-29T19:53:01.000Z",
            "c3",
            "✔ Jitsusama/core.nix#7620 merged at 4837b1804263.",
            ok=True,
            merged=True,
            detached=False,
            commit="4837b180426332ef206b2cfde7e6015a06ff1f32",
        ),
        # One a queue took hasn't landed.
        result(
            "2026-11-29T19:53:02.000Z",
            "c5",
            "▷ quay/wharf#9 enqueued: it lands when the queue reaches it.",
            ok=True,
            merged=False,
            enqueued=True,
        ),
        # One whose words don't name it is named by what was asked for.
        result("2026-11-29T19:53:03.000Z", "c6", "✔ Merged.", ok=True, merged=True),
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
        "v": 3,
        "cell": "SJ9KW9",
        "session": session,
        "machine": "a-machine",
        "hypha": QUEST,
        "before": None,
        "born": "2026-11-29T19:50:00+00:00",
        "ended": "2026-11-29T21:10:05+00:00",
        "how": "landed",
        "end_reason": "quit",
        "ended_by": None,
        "last_reading": None,
        "own_end": None,
        "earlier": None,
        "turns": 4,
        "eaten_usd": 6.5,
        "expected_usd": 60.0,
        "landings": ["core.nix#7601", "core.nix#7620", "core.nix#7621"],
        "ticked": ["PLAN-20261129-27TE15#4"],
        "tip": {
            "tree": "wt-a",
            "branch": "jitsusama/necromass",
            "commit": "ba351c8fa26908003dfe275f5adb815830e69581",
        },
        # The tree whose branch the work tool refused to make was never worked in.
        "trees": [
            {
                "tree": "wt-a",
                "branch": "jitsusama/necromass",
                "commit": "ba351c8fa26908003dfe275f5adb815830e69581",
                "machine": "a-machine",
                "path": None,
                "repo": None,
            }
        ],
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
        "end_reason": "no close",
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


def a_cell_closed_on_a_word_was_ended_by_tending(machine: Machine) -> None:
    turn = assistant("2026-11-29T20:00:00.000Z", 0.1)
    said = assistant("2026-11-29T21:01:00.000Z", 0.1, {"type": "text", "text": "Nothing left."})
    machine.ended("quit", closed_as("quit"))
    # A peer's end of a plain pi is a signal, and the ask it sent first says who ended it.
    machine.log("asked", turn, brought("2026-11-29T21:00:00.000Z", END_ASK), said)
    # The quest's own end asks in the session's prompt, and nothing may answer.
    by_quest = "quest-workflow, its quest QEST-20261129-SJ9KW9 being concluded"
    asking = f"This session is being ended ({by_quest}). Before it ends, leave your necromass"
    machine.log("sealed", turn, typed("2026-11-29T21:00:00.000Z", asking))
    # A session that sealed its own quest is asked the same way, and the ask says so.
    by_itself = "itself, having concluded its quest QEST-20261129-SJ9KW9"
    asking = f"This session is being ended ({by_itself}). Before it ends, leave your necromass"
    machine.log("sealed-itself", turn, typed("2026-11-29T21:00:00.000Z", asking))
    # An ask taken back, by the word that the session carries on, ended nothing.
    carry_on = "Disregard the ask to end: mesh_end from WCJQSG did not end this session."
    machine.log(
        "kept-on",
        turn,
        brought("2026-11-29T21:00:00.000Z", END_ASK),
        brought("2026-11-29T21:00:30.000Z", carry_on),
        said,
    )
    # An ask the session only quotes, mid-line, is nobody's.
    quoted = f"It said: {END_ASK.splitlines()[-1]}"
    machine.log("quoted", turn, brought("2026-11-29T21:00:00.000Z", quoted), said)
    # A background command's result landing after the ask takes nothing back.
    done = brought("2026-11-29T21:00:30.000Z", "j4 exited 0 after 2 minutes.", "job-results")
    machine.log("reported", turn, brought("2026-11-29T21:00:00.000Z", END_ASK), done, said)
    # Nor does a digest of peers' words, and a word typed after the ask does.
    digest = brought("2026-11-29T21:00:30.000Z", "Two peers said nothing of this.", "mesh-glances")
    # The ask itself may come in a digest, which the one after doesn't take back.
    machine.log(
        "digested", turn, brought("2026-11-29T21:00:00.000Z", END_ASK, "mesh-glances"), digest, said
    )
    on = typed("2026-11-29T21:00:30.000Z", "Carry on with the plan.")
    machine.log("typed-on", turn, brought("2026-11-29T21:00:00.000Z", END_ASK), on, said)
    sessions = (
        "asked",
        "sealed",
        "sealed-itself",
        "kept-on",
        "quoted",
        "reported",
        "digested",
        "typed-on",
    )
    for session in sessions:
        machine.keep("quest-workflow/sessions", session, closed_as("signalled"))
    machine.sweep()
    by = {str(line["session"]): (line["how"], line["ended_by"]) for line in machine.humus()}
    assert by == {
        "quit": ("ended by tending", None),
        "asked": ("ended by tending", "mesh_end from WCJQSG"),
        "sealed": ("ended by tending", by_quest),
        "sealed-itself": ("ended by tending", by_itself),
        "kept-on": (None, None),
        "quoted": (None, None),
        "reported": ("ended by tending", "mesh_end from WCJQSG"),
        "digested": ("ended by tending", "mesh_end from WCJQSG"),
        "typed-on": (None, None),
    }, by


def a_cell_that_left_the_next_its_start_laid_a_septum(machine: Machine) -> None:
    turn = assistant("2026-11-29T20:00:00.000Z", 0.1)
    own = 'necromass: {"learnt": [], "undone": ["the rest"]}'
    words = assistant("2026-11-29T20:00:00.000Z", 0.1, {"type": "text", "text": own})
    machine.log("own-words", words)
    machine.keep("quest-workflow/sessions", "own-words", closed_as("quit"))
    # A rebuild carries on in a log that names the one it left, begun once that one stopped,
    # and what it merged before is the hypha's, which grows on.
    machine.log(
        "rebuilt",
        assistant("2026-11-29T19:59:00.000Z", 0.1, call("m1", "review_offer", action="merge")),
        result("2026-11-29T19:59:01.000Z", "m1", "✔ a/b#1 merged.", ok=True, merged=True),
        turn,
    )
    machine.keep("quest-workflow/sessions", "rebuilt", closed_as("swapped"))
    machine.log("next", turn, parent="/a/2026-11-29T19-50-00-000Z_rebuilt.jsonl", began=AFTER)
    # A fork left behind wrote on after its fork began, and its window then went elsewhere.
    machine.ended("forked", closed_as("swapped"))
    machine.log("fork", turn, parent="/a/2026-11-29T19-50-00-000Z_forked.jsonl", began=BEFORE)
    machine.ended("switched", closed_as("swapped"))
    machine.sweep()
    how = machine.how()
    assert {session: said[0] for session, said in how.items()} == {
        "own-words": "septum",
        "rebuilt": "septum",
        "forked": None,
        "switched": None,
    }, how
    assert how["rebuilt"][1] == "swapped", how
    assert str(how["switched"][1]).startswith("swapped: its window went on"), how


def a_cell_taken_mid_turn_is_lost(machine: Machine) -> None:
    asks = assistant("2026-11-29T20:00:00.000Z", 0.1, call("b1", "bash", command="true"))
    answer = result("2026-11-29T20:00:01.000Z", "b1", "done")
    machine.log("unanswered-call", asks)
    machine.log("unread-result", asks, answer)
    # A result the sweep reads in full, as a merge's is, is as much the middle of a turn.
    merge = assistant("2026-11-29T20:00:00.000Z", 0.1, call("m1", "review_offer", action="merge"))
    refused = result("2026-11-29T20:00:01.000Z", "m1", "⊘ Refused.", error="Refused.")
    machine.log("unread-refusal", merge, refused)
    machine.log("unanswered-word", typed("2026-11-29T20:00:00.000Z", "Carry on."))
    machine.log("between-turns", asks, answer, assistant("2026-11-29T20:00:02.000Z", 0.1))
    # A window swapped to another conversation mid-turn went on a person's word.
    machine.log("swapped-away", asks)
    machine.keep("quest-workflow/sessions", "swapped-away", closed_as("swapped"))
    sessions = (
        "unanswered-call",
        "unread-result",
        "unread-refusal",
        "unanswered-word",
        "between-turns",
    )
    for session in sessions:
        machine.keep("quest-workflow/sessions", session, closed_as("signalled"))
    # One the harness kept no record of ends once a day has gone quiet.
    machine.log("01a1ecbf-f3f7-76e8-8e98-0c290fec91ef", asks, written=LONG_QUIET)
    machine.sweep()
    how = machine.how()
    between = how.pop("between-turns")
    assert how.pop("swapped-away")[0] is None, "a turn a swap cut off was lost"
    assert how == {
        "unanswered-call": ("lost", "signalled, mid-turn"),
        "unread-result": ("lost", "signalled, mid-turn"),
        "unread-refusal": ("lost", "signalled, mid-turn"),
        "unanswered-word": ("lost", "signalled, mid-turn"),
        "01a1ecbf-f3f7-76e8-8e98-0c290fec91ef": ("lost", "no record, mid-turn"),
    }, how
    assert between[0] is None, between
    assert str(between[1]).startswith("signalled: a signal took its pi between turns"), between


def a_cell_the_harness_never_knew_says_why_it_cant_tell(machine: Machine) -> None:
    turn = assistant("2026-11-29T20:00:00.000Z", 0.1)
    machine.log("01a1ecbf-f3f7-76e8-8e98-0c290fec91ef", turn, written=LONG_QUIET)
    # Nothing vouches for this one either, and two hours' quiet isn't an end.
    machine.log("pausing", turn)
    # One the harness took up already running and found gone saw nothing close it.
    machine.ended("adopted", closed_as("vanished"))
    # A reason a later harness may close a record for says so, and no more.
    machine.ended("novel", closed_as("retired"))
    machine.sweep()
    how = machine.how()
    assert sorted(how) == ["01a1ecbf-f3f7-76e8-8e98-0c290fec91ef", "adopted", "novel"], how
    assert all(said[0] is None for said in how.values()), how
    never = str(how["01a1ecbf-f3f7-76e8-8e98-0c290fec91ef"][1])
    assert never.startswith("no record: the harness kept none of it"), how
    assert str(how["adopted"][1]).startswith("vanished: the harness took it up"), how
    assert how["novel"][1] == "retired: not a reason this program knows a cell to end for", how
    [unknown] = [line for line in machine.humus() if len(str(line["session"])) > len("adopted")]
    assert (unknown["cell"], unknown["hypha"]) == ("0FEC91EF", None), unknown


def a_cell_thirty_days_unwritten_dies_back(machine: Machine) -> None:
    turn = assistant("2026-11-29T20:00:00.000Z", 0.1)
    parked = {"state": "parked"}
    for session, written in (("dormant", DROPPED), ("held", DROPPED), ("dozing", NOT_YET)):
        machine.log(session, turn, written=written)
    machine.keep("mesh-workflow/presence", "dormant", {"session": "dormant", **parked})
    machine.keep("mesh-workflow/presence", "dozing", {"session": "dozing", **parked})
    machine.keep("host-rosters", "work-background", {"sessions": [{"sessionId": "held"}]})
    dropped = datetime.fromtimestamp(DROPPED + 30 * 86400, UTC)
    swept = machine.run("sweep", "--json", f"--day={dropped.date().isoformat()}")
    counted = json.loads(swept.stdout)
    # Each is counted on the day the rule dropped it, not the day it last wrote.
    assert (counted["wrote"], counted["ended"], counted["written"]) == (2, 2, 2), counted
    how = machine.how()
    assert how == {
        "dormant": ("dieback", "dormant, its log unwritten for thirty days"),
        "held": ("dieback", "live, its log unwritten for thirty days"),
    }, how
    first = {line["session"]: line["ended"] for line in machine.humus()}["dormant"]
    assert first == dropped.isoformat(timespec="seconds"), first
    wrote_last = datetime.fromtimestamp(DROPPED, UTC).date().isoformat()
    then = json.loads(machine.run("count", "--json", f"--day={wrote_last}").stdout)
    assert then["ended"] == 0, f"a cell the rule dropped ended on its last write's day: {then}"
    assert machine.sweep()["wrote"] == 0, "a cell the rule dropped is dropped every sweep"
    # Reopened, it writes on and then ends for real: a second line, naming the first.
    machine.log("dormant", turn, assistant("2026-11-29T20:30:00.000Z", 0.1))
    machine.keep("mesh-workflow/presence", "dormant", {"session": "dormant"})
    machine.keep("quest-workflow/sessions", "dormant", closed_as("quit"))
    assert machine.sweep()["wrote"] == 1, "a cell reopened after dieback left no second line"
    second = [line for line in machine.humus() if line["session"] == "dormant"][-1]
    assert (second["how"], second["earlier"]) == (
        "ended by tending",
        {"ended": first, "how": "dieback"},
    ), second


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


def every_tree_a_cell_worked_in_or_held_is_named(machine: Machine) -> None:
    log = machine.log(
        "ranged",
        assistant("2026-11-29T20:00:00.000Z", 0.1, call("w1", "work", action="record", tree="a")),
        result("2026-11-29T20:00:01.000Z", "w1", "▫ Recorded 1 path in a at 1111111.", commit="1"),
        assistant("2026-11-29T20:01:00.000Z", 0.1, call("w2", "work", action="status", tree="b")),
        result("2026-11-29T20:01:01.000Z", "w2", "▫ b is clean, on a branch of its own."),
        # Back in the first, a later call that names no commit leaves the one it made.
        assistant(
            "2026-11-29T20:02:00.000Z",
            0.1,
            call("w3", "work", action="branch", tree="a", name="of-the-log"),
        ),
        result("2026-11-29T20:02:01.000Z", "w3", "▫ a is on of-the-log."),
    )
    # Its presence holds the first, of which the log's word outranks it, and one the cell
    # never worked in.
    held = [{"key": "a", "branch": "of-the-presence", "commit": "9"}, {"key": "c"}]
    machine.keep("mesh-workflow/presence", "ranged", {"session": "ranged", "trees": held})
    machine.keep("quest-workflow/sessions", "ranged", {})
    # An older line of this end names one the presence has since let go, on another
    # machine, and says of the second what nothing newer does.
    older = [
        {"tree": "b", "branch": "of-the-older", "commit": None, "machine": "a-room"},
        {"tree": "d", "branch": None, "commit": "4", "machine": "a-room"},
        {"branch": "of-no-tree"},
    ]
    before = {"v": 1, "session": "ranged", "log": str(log), "log_bytes": log.stat().st_size}
    day = machine.root / f"humus/a-machine/{DAY}.jsonl"
    day.parent.mkdir(parents=True, exist_ok=True)
    day.write_text(json.dumps(before | {"trees": older}) + "\n")
    assert machine.sweep()["wrote"] == 1, "a line an older version wrote wasn't written anew"
    [newest] = [line for line in machine.humus() if line["v"] != before["v"]]
    nowhere = {"path": None, "repo": None}
    assert newest["trees"] == [
        nowhere | {"tree": "a", "branch": "of-the-log", "commit": "1", "machine": "a-machine"},
        nowhere | {"tree": "b", "branch": "of-the-older", "commit": None, "machine": "a-room"},
        nowhere | {"tree": "c", "branch": None, "commit": None, "machine": "a-machine"},
        nowhere | {"tree": "d", "branch": None, "commit": "4", "machine": "a-room"},
    ], newest
    # The tip came back to the first tree, and is at the commit it made there.
    assert newest["tip"] == {"tree": "a", "branch": "of-the-log", "commit": "1"}, newest


def a_tree_asked_for_by_a_path_is_one_tree_and_says_where_it_is(machine: Machine) -> None:
    keyed, world = "/trees/keyed", "/wharf/trees/quest"
    machine.log(
        "pathed",
        # Cut by a call that names its repository and branch, and answered by its key, with
        # its path beside the answer's words as the work tool gives it.
        assistant(
            "2026-11-29T20:00:00.000Z",
            0.1,
            call("w1", "work", action="tree", repo="a:keyed", branch="of-the-ask"),
        ),
        result(
            "2026-11-29T20:00:01.000Z",
            "w1",
            "■ keyed\n   ~/trees/keyed · git · at 1111111aaaaa",
            ok=True,
            path=keyed,
            key="keyed",
        ),
        # An answer that names no tree leaves it under the path asked by,
        assistant(
            "2026-11-29T20:01:00.000Z",
            0.1,
            call("w2", "work", action="rebase", tree=f"{world}/src", onto="origin/main"),
        ),
        result("2026-11-29T20:01:01.000Z", "w2", "■ of-world replayed onto origin/main."),
        # until one names it by its root, which is then the one tree, at that root.
        assistant(
            "2026-11-29T20:02:00.000Z",
            0.1,
            call("w3", "work", action="record", tree=f"{world}/src"),
        ),
        result(
            "2026-11-29T20:02:01.000Z",
            "w3",
            f"▫ Recorded 1 path in {world} at 2222222.",
            commit="2",
        ),
        # Asked for by a path inside it and answered by its key, the first is one tree
        # still, at the path it was cut at, on the branch the call made.
        assistant(
            "2026-11-29T20:03:00.000Z",
            0.1,
            call("w4", "work", action="branch", tree=f"{keyed}/modules", name="of-the-call"),
        ),
        result(
            "2026-11-29T20:03:01.000Z",
            "w4",
            "■ keyed is on of-the-call, at 3333333 from origin/main.",
        ),
    )
    # Its presence names each by its folder's last part: the one tree asked for by a path
    # that ends so is that tree, and of a branch the log's word outranks the presence's.
    held = [
        {"key": "src", "branch": "of-world", "repo": "a:world"},
        {"key": "keyed", "branch": "of-the-presence"},
    ]
    machine.keep("mesh-workflow/presence", "pathed", {"session": "pathed", "trees": held})
    machine.keep("quest-workflow/sessions", "pathed", {})
    assert machine.sweep()["wrote"] == 1, "an ended cell left no line"
    [line] = machine.humus()
    here = {"machine": "a-machine"}
    assert line["trees"] == [
        here
        | {"tree": "keyed", "branch": "of-the-call", "commit": None}
        | {"path": keyed, "repo": "a:keyed"},
        here
        | {"tree": world, "branch": "of-world", "commit": "2"}
        | {"path": world, "repo": "a:world"},
    ], line
    assert line["tip"] == {"tree": "keyed", "branch": "of-the-call", "commit": None}, line


def a_trees_path_is_said_only_where_the_answer_says_it(machine: Machine) -> None:
    twice, unsaid = "/home/x/wharf/trees/wharf/src", "/trees/unsaid/inner"
    machine.log(
        "guessed",
        # Answered by a key that is a part of the path asked by twice: the first is a
        # folder above the tree, so the path is cut at neither.
        assistant(
            "2026-11-29T20:00:00.000Z",
            0.1,
            call("w1", "work", action="branch", tree=twice, name="of-a"),
        ),
        result(
            "2026-11-29T20:00:01.000Z",
            "w1",
            "■ wharf is on of-a, at 1111111 from origin/main.",
        ),
        # Answered by a key that is no part of the path asked by, which may be a folder
        # inside the tree as well as its root.
        assistant(
            "2026-11-29T20:01:00.000Z",
            0.1,
            call("w2", "work", action="record", tree="/trees/elsewhere/inner"),
        ),
        result(
            "2026-11-29T20:01:01.000Z",
            "w2",
            "▫ Recorded 1 path in keyless at 2222222.",
            commit="2",
        ),
        # An answer that names no tree leaves it under the path asked by, at no path, and
        # what it quotes below its first line names none either.
        assistant(
            "2026-11-29T20:02:00.000Z",
            0.1,
            call("w3", "work", action="rebase", tree=unsaid, onto="origin/main"),
        ),
        result(
            "2026-11-29T20:02:01.000Z",
            "w3",
            "■ of-b replayed onto origin/main.\n   What it left is in stray at 3333333.",
        ),
        # A cut says where its tree is, beside its words,
        assistant(
            "2026-11-29T20:03:00.000Z",
            0.1,
            call("w4", "work", action="tree", repo="a:cut", branch="of-the-cut"),
        ),
        result(
            "2026-11-29T20:03:01.000Z",
            "w4",
            "■ cut\n   ~/trees/cut · git · at 4444444aaaaa",
            ok=True,
            path="/trees/cut",
            key="cut",
        ),
        # and that stands when a later call asks for it by a path its key is no part of.
        assistant(
            "2026-11-29T20:04:00.000Z",
            0.1,
            call("w5", "work", action="record", tree="/links/to-it/inner"),
        ),
        result(
            "2026-11-29T20:04:01.000Z",
            "w5",
            "▫ Recorded 1 path in cut at 5555555.",
            commit="5",
        ),
    )
    # A presence names a tree by its folder's last part, which may be another tree's, so a
    # path it holds is no tree's here: the harness writes none there.
    held = [{"key": "keyless", "path": "/trees/elsewhere"}]
    machine.keep("mesh-workflow/presence", "guessed", {"session": "guessed", "trees": held})
    machine.keep("quest-workflow/sessions", "guessed", {})
    assert machine.sweep()["wrote"] == 1, "an ended cell left no line"
    [line] = machine.humus()
    nowhere = {"machine": "a-machine", "path": None, "repo": None}
    assert line["trees"] == [
        nowhere | {"tree": "wharf", "branch": "of-a", "commit": None},
        nowhere | {"tree": "keyless", "branch": None, "commit": "2"},
        nowhere | {"tree": unsaid, "branch": None, "commit": None},
        nowhere
        | {"tree": "cut", "branch": "of-the-cut", "commit": "5"}
        | {"path": "/trees/cut", "repo": "a:cut"},
    ], line
    assert line["tip"] == {"tree": "cut", "branch": "of-the-cut", "commit": "5"}, line


def only_a_cut_or_a_tree_named_by_a_path_says_where_it_is(machine: Machine) -> None:
    world = "/wharf/trees/quest"
    machine.log(
        "said",
        # A branch answer with no commit names its tree too, and a key that is one part of
        # the path asked by, once, still cuts no path from it: the key may name a folder
        # above the tree or inside it.
        assistant(
            "2026-11-29T20:00:00.000Z",
            0.1,
            call("w1", "work", action="branch", tree="/trees/once/inner", name="of-once"),
        ),
        result("2026-11-29T20:00:01.000Z", "w1", "■ once is on of-once."),
        # A cut's key beside its words names the tree, whatever its first line reads, and
        # its path beside that says where it is.
        assistant(
            "2026-11-29T20:01:00.000Z",
            0.1,
            call("w2", "work", action="tree", repo="a:late", branch="of-late"),
        ),
        result(
            "2026-11-29T20:01:01.000Z",
            "w2",
            "■ Cut for a:late.\n   ~/trees/late",
            ok=True,
            path="/trees/late",
            key="late",
        ),
        # Another action's path is no tree's, though the tree's key is beside it,
        assistant("2026-11-29T20:02:00.000Z", 0.1, call("w3", "work", action="carry", tree="late")),
        result(
            "2026-11-29T20:02:01.000Z",
            "w3",
            "▫ Carried what late holds to a bundle.",
            ok=True,
            path="/handover/late.bundle",
            key="late",
        ),
        # and another action's key renames none.
        assistant(
            "2026-11-29T20:03:00.000Z", 0.1, call("w4", "work", action="release", tree="late")
        ),
        result("2026-11-29T20:03:01.000Z", "w4", "▫ Released elsewhere.", ok=True, key="elsewhere"),
        # A cut whose path isn't whole is its own tree still, by its key, at no path: its
        # branch and repository aren't the tree's before it.
        assistant(
            "2026-11-29T20:03:30.000Z",
            0.1,
            call("w4b", "work", action="snapshot", repo="a:tilde", branch="of-tilde"),
        ),
        result(
            "2026-11-29T20:03:31.000Z",
            "w4b",
            "■ Pinned for a:tilde.",
            ok=True,
            path="~/trees/tilde",
            key="tilde",
        ),
        # A tree the answer names by a path is at that path, not at the one asked by.
        assistant(
            "2026-11-29T20:04:00.000Z",
            0.1,
            call("w5", "work", action="record", tree=f"{world}/src"),
        ),
        result(
            "2026-11-29T20:04:01.000Z",
            "w5",
            f"▫ Recorded 2 paths in {world} at 6666666.",
            commit="6",
        ),
    )
    machine.keep("mesh-workflow/presence", "said", {"session": "said", "trees": []})
    machine.keep("quest-workflow/sessions", "said", {})
    assert machine.sweep()["wrote"] == 1, "an ended cell left no line"
    [line] = machine.humus()
    here = {"machine": "a-machine"}
    assert line["trees"] == [
        here | {"tree": "once", "branch": "of-once", "commit": None} | {"path": None, "repo": None},
        here
        | {"tree": "late", "branch": "of-late", "commit": None}
        | {"path": "/trees/late", "repo": "a:late"},
        here
        | {"tree": "tilde", "branch": "of-tilde", "commit": None}
        | {"path": None, "repo": "a:tilde"},
        here | {"tree": world, "branch": None, "commit": "6"} | {"path": world, "repo": None},
    ], line
    assert line["tip"] == {"tree": world, "branch": None, "commit": "6"}, line


def a_forked_cell_counts_only_its_own(machine: Machine) -> None:
    machine.log(
        "fork",
        # What the parent did, copied in at the times it did it, before the fork's header's.
        assistant("2026-11-29T19:40:00.000Z", 5.0, call("p1", "review_offer", action="merge")),
        result("2026-11-29T19:40:01.000Z", "p1", "✔ Jitsusama/x#1 merged.", ok=True, merged=True),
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
    torn_roster_ends_nothing(machine, "pi-host.ts")


def a_torn_roster_ends_nothing_a_host_on_the_mjs_owns(machine: Machine) -> None:
    torn_roster_ends_nothing(machine, "pi-host.mjs")


def a_torn_roster_keeps_nothing_for_one_merely_naming_a_host(machine: Machine) -> None:
    """Keep nothing for a process naming a host's entry other than as the program node runs."""
    lines = (
        b"vim\0/x/scripts/pi-host.mjs\0",
        b"/nix/store/n-node/bin/node\0/x/other.ts\0/x/scripts/pi-host.mjs\0",
    )
    roster = machine.root / "state/host-rosters/work-background.json"
    roster.parent.mkdir(parents=True)
    roster.write_text('{"sessions": [{"sessionId": "he')
    for pid, line in enumerate(lines, start=44):
        machine.process(pid, line.split(b"\0")[0].rsplit(b"/")[-1], line=line)
        session = f"named-{pid}"
        machine.log(session, assistant("2026-11-29T20:00:00.000Z", 0.1))
        machine.keep(
            "mesh-workflow/presence",
            session,
            {"session": session, "owner": {"pid": pid, "bootId": BOOT}},
        )
    assert machine.sweep()["wrote"] == len(lines), "a process naming a host's entry kept"


def a_torn_roster_ends_nothing_a_host_with_node_flags_owns(machine: Machine) -> None:
    """Keep what a host holds whose unit put node's own flags, with values, before its entry."""
    machine.process(
        43,
        b"node",
        line=b"/nix/store/n-node/bin/node\0--max-old-space-size=4096\0--expose-gc\0"
        b"/x/scripts/pi-host.mjs\0background\0",
    )
    torn_roster_ends_nothing(machine, None)


def a_torn_roster_ends_nothing_a_host_on_a_versioned_node_owns(machine: Machine) -> None:
    """Keep what a host holds whose node is named for its version, as node22."""
    machine.process(43, b"node22", line=b"/opt/bin/node22\0/x/scripts/pi-host.mjs\0background\0")
    torn_roster_ends_nothing(machine, None)


def torn_roster_ends_nothing(machine: Machine, entry: str | None) -> None:
    """While a roster is torn, a host started on `entry` keeps what it holds.

    With no `entry`, the host the case already started holds it.
    """
    if entry is not None:
        machine.process(43, b"node", entry)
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
    first, second = machine.humus()
    assert (first["turns"], second["turns"]) == (1, 2), (first, second)
    # The newer names the one before it, which named none.
    assert (first["earlier"], second["earlier"]) == (
        None,
        {"ended": first["ended"], "how": "lost"},
    ), (first, second)
    # A log back at a size it was read at, as one rewritten shorter is, isn't read again.
    machine.log("again", turn)
    assert machine.sweep()["wrote"] == 0, "a log at a size already read is read every sweep"


def it_answers_as_a_command_does(machine: Machine) -> None:
    helped = machine.run("--help")
    assert (helped.returncode, helped.stderr) == (0, ""), helped
    assert helped.stdout.startswith("necromass  "), helped.stdout
    assert all(len(line) <= WIDEST for line in helped.stdout.splitlines()), helped.stdout
    assert machine.run("--version").stdout == "necromass 3\n"
    wrong = machine.run("--sideways")
    assert wrong.returncode == USAGE, wrong
    assert wrong.stderr.startswith("x necromass was asked wrongly\n"), wrong.stderr
    assert machine.run("count").returncode == NOT_FOUND, "no session logs, and it counted"
    machine.log("one", assistant("2026-11-29T20:00:00.000Z", 0.1))
    machine.keep("quest-workflow/sessions", "one", KNOWN)
    said = machine.run("sweep", f"--day={DAY}").stdout.splitlines()
    assert said == [
        f"{DAY} on a-machine: 1 cell ended, 0 left their own words",
        "wrote  1, 0 logs unread",
    ], said


def a_line_an_older_version_wrote_is_written_anew(machine: Machine) -> None:
    machine.ended("old", closed_as("quit", quest=QUEST))
    log = machine.root / "sessions/--home-joel-src--/2026-11-29T19-50-00-000Z_old.jsonl"
    # What the first version said of a cell that quit having landed nothing, before its
    # record named its hypha: an address worked out from its id.
    first = {"v": 1, "session": "old", "how": "unknown", "end_reason": "quit", "log": str(log)}
    first |= {"ended": "2026-11-29T20:00:00+00:00", "log_bytes": log.stat().st_size}
    first |= {"cell": "OLD", "hypha": None}
    day = machine.root / f"humus/a-machine/{DAY}.jsonl"
    day.parent.mkdir(parents=True)
    day.write_text(json.dumps(first) + "\n")
    counted = machine.sweep()
    assert (counted["wrote"], counted["ended"], counted["written"]) == (1, 1, 1), counted
    newest = machine.humus()[-1]
    # It is of the same end, so it names no line before it.
    assert (newest["v"], newest["how"], newest["earlier"]) == (3, "ended by tending", None), newest
    # An address the older line only worked out gives way to the hypha's.
    assert newest["cell"] == "SJ9KW9", newest
    assert machine.sweep()["wrote"] == 0, "a line this version wrote is written again"


def a_line_written_anew_keeps_what_the_older_held(machine: Machine) -> None:
    log = machine.log("faded", assistant("2026-11-29T20:00:00.000Z", 0.1))
    machine.keep("quest-workflow/sessions", "faded", {})
    # What the first version said of it at two ends before this one, and then of this end
    # while its presence still held when it ended, its address, its landing, its tick, its
    # tree and its title, all of which the presence has since let go.
    of_it = {"v": 1, "session": "faded", "how": "unknown", "log": str(log)}
    soonest = of_it | {"ended": "2026-11-27T09:00:00+00:00", "log_bytes": 5, "how": "lost"}
    sooner = of_it | {"ended": "2026-11-28T09:00:00+00:00", "log_bytes": 7}
    tree = {"tree": "a-tree", "branch": "a-branch", "commit": "4444444"}
    held: dict[str, object] = {"cell": "ADDR01", "hypha": QUEST, "landings": ["x#7"]}
    held |= {"ticked": ["PLAN-1#2"], "tip": tree, "title": "What It Was Called"}
    held |= {"trees": [tree | {"machine": "a-room", "path": "/trees/a-tree", "repo": "a:repo"}]}
    # It was seen to have ended a day after its log's last entry.
    held |= {"ended": "2026-11-30T20:00:00+00:00"}
    # And what it was last told of its record, from a day the harness no longer keeps.
    held |= {"last_reading": {"at": "2026-11-29T19:59:00.000Z", "undelivered": 1, "open": 2}}
    later = of_it | held | {"log_bytes": log.stat().st_size}
    days = (("2026-11-27", soonest), ("2026-11-28", sooner), ("2026-11-30", later))
    for name, line in days:
        day = machine.root / f"humus/a-machine/{name}.jsonl"
        day.parent.mkdir(parents=True, exist_ok=True)
        day.write_text(json.dumps(line) + "\n")
    assert machine.sweep()["wrote"] == 1
    # Filed under the day the older was, it is the newest of the two.
    newest = machine.humus()[-1]
    # All of it but where its tree was: a version before the third may have guessed that,
    # so it is left unsaid rather than carried on.
    unsaid = [tree | {"machine": "a-room", "path": None, "repo": "a:repo"}]
    assert {name: newest[name] for name in held} == held | {"trees": unsaid}, newest
    # What it landed says how it ended, and the end before this one is named, in this
    # version's words: the first's word for what it couldn't tell is left unsaid.
    assert (newest["v"], newest["how"]) == (3, "landed"), newest
    assert newest["earlier"] == {"ended": "2026-11-28T09:00:00+00:00", "how": None}, newest


def a_line_carries_the_last_its_session_was_told_of_its_record(machine: Machine) -> None:
    for session in ("told", "untold", "a-week-on", "too-late", "in-a-realm"):
        machine.ended(session, closed_as("quit"))
    last = reading("told", "2026-11-29T19:30:00.000Z", undelivered=0, open=1)
    machine.told("2026-11-28", reading("told", "2026-11-28T10:00:00.000Z", open=9))
    machine.told(
        "2026-11-29",
        last,
        # The harness's copy of a carried session's last, said when the first was.
        last,
        # One said before it that the file holds after it: the last is told by its time.
        reading("told", "2026-11-29T19:10:00.000Z", open=4),
        reading("untold-of-here", "2026-11-29T19:45:00.000Z", open=7),
        reading("in-a-realm", "2026-11-29T19:00:00.000Z", open=8),
    )
    # A further realm's own record holds what was said after.
    machine.told("2026-11-29", reading("in-a-realm", "2026-11-29T19:05:00Z", open=5), realm="work")
    # It is looked for a week before the session's last write, and no further.
    machine.told("2026-11-22", reading("a-week-on", "2026-11-22T00:00:00.000Z", open=2))
    machine.told("2026-11-21", reading("too-late", "2026-11-21T23:59:59.000Z", open=2))
    machine.sweep()
    assert machine.readings() == {
        "told": {"at": "2026-11-29T19:30:00.000Z", "undelivered": 0, "open": 1},
        "untold": None,
        "a-week-on": {"at": "2026-11-22T00:00:00.000Z", "undelivered": 1, "open": 2},
        "too-late": None,
        "in-a-realm": {"at": "2026-11-29T19:05:00Z", "undelivered": 1, "open": 5},
    }, machine.readings()
    # A log read where it lies, as a cloud machine's is, is given that machine's record.
    log = machine.root / "sessions/--home-joel-src--/2026-11-29T19-50-00-000Z_told.jsonl"
    asked = machine.run("write", str(log), "--json", machine="a-cloud-machine")
    assert asked.returncode == 0, asked.stderr
    assert json.loads(asked.stdout)["line"]["last_reading"] == machine.readings()["told"]


def a_reading_that_isnt_one_says_nothing(machine: Machine) -> None:
    machine.ended("plain", closed_as("quit"))
    later = iter(f"2026-11-29T19:{minute}:00.000Z" for minute in range(31, 60))
    longest = reading("plain", "2026-11-29T19:30:00.000Z", open=2)
    machine.told(
        "2026-11-29",
        reading("plain", "2026-11-29T19:00:00.000Z", open=6),
        # As long as the harness writes one, and one byte longer, which it never does.
        as_long_as(longest, READING_AT_MOST),
        as_long_as(reading("plain", next(later)), READING_AT_MOST + 1),
        as_long_as(reading("plain", next(later)), 3 * READING_AT_MOST),
        json.dumps([reading("plain", next(later))]).encode() + b"\n",
        reading("plain", next(later), kind="landing"),
        reading("plain", next(later), open=-1),
        reading("plain", next(later), open=True),
        reading("plain", next(later), undelivered=0.5),
        reading("plain", "soon"),
        reading("plain", LAST_MOMENT),
        {name: said for name, said in reading("plain", next(later)).items() if name != "open"},
        TOO_DEEP.encode() + b"\n",
        b'{"kind":"reading","session":"plain","at":"2026-11-29T19:5\n',
        b"\xff\xfe\n",
        # The last a crash cut short of its break, whole as it otherwise is.
        json.dumps(reading("plain", next(later))).encode(),
    )
    machine.sweep()
    kept = {"at": "2026-11-29T19:30:00.000Z", "undelivered": 1, "open": 2}
    assert machine.readings() == {"plain": kept}, machine.readings()


def a_cell_that_ended_itself_unfinished_ended_by_autolysis(machine: Machine) -> None:
    unworded = ("itself", "to-a-need", "carried-on-past-it", "told-only", "by-another")
    for session in (*unworded, "took-it-back"):
        machine.ended(session, closed_as("quit"))
    # One that left its own words and merged a change still ended itself unfinished.
    own = 'Stopping.\nnecromass: {"learnt": ["a"], "undone": ["x"]}'
    machine.log(
        "with-words",
        assistant("2026-11-29T19:58:00.000Z", 0.1, call("m1", "review_offer", action="merge")),
        result(
            "2026-11-29T19:58:01.000Z",
            "m1",
            "✔ Jitsusama/core.nix#7601 merged at 4837b1804263.",
            ok=True,
            merged=True,
        ),
        assistant("2026-11-29T20:00:00.000Z", 0.1, {"type": "text", "text": own}),
    )
    machine.keep("quest-workflow/sessions", "with-words", closed_as("quit"))
    told_only = {"kind": "fallow", "session": "told-only", "cell": "SJ9KW9", "told": 0}
    machine.told(
        "2026-11-29",
        # What a session was told of its flow ends nothing.
        told_only | {"at": "2026-11-29T19:59:00.000Z", "quiet_hours": 26, "stretch_hours": 24},
        own_end("itself", "2026-11-29T19:59:30.000Z"),
        own_end("with-words", "2026-11-29T19:59:30.000Z"),
        # An end it wrote an hour before its last write: it carried on, and ended otherwise.
        own_end("carried-on-past-it", "2026-11-29T19:00:00.000Z"),
        # A line saying another ended it is no end of its own.
        own_end("by-another", "2026-11-29T19:59:30.000Z", by="HARBOR"),
        # An end it took back, saying after it that it carried on, is no end.
        own_end("took-it-back", "2026-11-29T19:59:30.000Z"),
        own_end("took-it-back", "2026-11-29T19:59:40.000Z", kind="carried-on", why="words came"),
        kept_in="fallow",
    )
    # A further realm keeps its own, and no cell was live to take what this one held.
    to_a_need: dict[str, object] = {"put_to": [], "put_by": "need", "taken_by": None}
    to_a_need |= {"his_say": 1, "remains": None}
    at = "2026-11-29T19:59:30.000Z"
    machine.told(
        "2026-11-29", own_end("to-a-need", at, **to_a_need), realm="work", kept_in="fallow"
    )
    machine.sweep()
    assert machine.how() == {
        "itself": ("autolysis", "quit"),
        "with-words": ("autolysis", "quit"),
        "to-a-need": ("autolysis", "quit"),
        "carried-on-past-it": ("ended by tending", "quit"),
        "told-only": ("ended by tending", "quit"),
        "by-another": ("ended by tending", "quit"),
        "took-it-back": ("ended by tending", "quit"),
    }, machine.how()
    ends = {str(line["session"]): (line["ended_by"], line["own_end"]) for line in machine.humus()}
    to_its_web = {"put_to": 2, "put_by": "web", "taken_by": "HARBOR", "his_say": 0}
    assert ends["itself"] == ("SJ9KW9", {"at": at, "cell": "SJ9KW9"} | to_its_web), ends
    to_the_network = {"put_to": 0, "put_by": "need", "taken_by": None, "his_say": 1}
    assert ends["to-a-need"] == ("SJ9KW9", {"at": at, "cell": "SJ9KW9"} | to_the_network), ends
    assert ends["told-only"] == (None, None), ends
    assert ends["carried-on-past-it"] == (None, None), ends
    assert ends["took-it-back"] == (None, None), ends


def a_day_too_long_to_read_whole_gives_no_older_reading(machine: Machine) -> None:
    for session in ("early", "late"):
        machine.ended(session, closed_as("quit"))
    machine.told("2026-11-28", reading("early", "2026-11-28T10:00:00.000Z", open=9))
    other = as_long_as(reading("another", "2026-11-29T19:20:00.000Z"), READING_AT_MOST)
    machine.told(
        "2026-11-29",
        reading("early", "2026-11-29T19:10:00.000Z", open=4),
        reading("late", "2026-11-29T19:10:00.000Z", open=4),
        *([other] * (READINGS_AT_MOST // READING_AT_MOST)),
        reading("late", "2026-11-29T19:40:00.000Z", open=1),
    )
    machine.sweep()
    # What the day's unread start said of one may be later than a day before says, so it
    # is told nothing rather than the older; one the day's end names is told that.
    assert machine.readings() == {
        "early": None,
        "late": {"at": "2026-11-29T19:40:00.000Z", "undelivered": 1, "open": 1},
    }, machine.readings()


def an_older_lines_path_is_kept_only_from_this_version(machine: Machine) -> None:
    tree = {"tree": "a-tree", "branch": "a-branch", "commit": "4444444"}
    placed = tree | {"machine": MACHINE, "path": "/trees/a-tree", "repo": "a:repo"}
    paths: dict[int, object] = {}
    # Of each session the humus holds a line of this end that says where its tree was: one
    # the second version wrote, which may have guessed it, and one this version wrote.
    for version in (2, 3):
        session = f"aged{version}"
        log = machine.log(session, assistant("2026-11-29T20:00:00.000Z", 0.1))
        machine.keep("quest-workflow/sessions", session, {})
        # Its presence holds the tree at another path, which is never taken.
        held = [{"key": "a-tree", "path": "/a/guess"}]
        machine.keep("mesh-workflow/presence", session, {"session": session, "trees": held})
        older: dict[str, object] = {"v": version, "session": session, "how": None}
        older |= {"log": str(log), "log_bytes": log.stat().st_size}
        older |= {"ended": "2026-11-29T20:00:00+00:00", "tip": tree, "trees": [placed]}
        day = machine.root / f"humus/{MACHINE}/2026-11-29.jsonl"
        day.parent.mkdir(parents=True, exist_ok=True)
        with day.open("a") as humus:
            humus.write(json.dumps(older) + "\n")
        # Written over whatever the humus holds, as a sweep writes an older version's.
        wrote = machine.run("write", str(log), "--json")
        assert wrote.returncode == 0, wrote.stderr
        [named] = json.loads(wrote.stdout)["line"]["trees"]
        paths[version] = named["path"]
    assert paths == {2: None, 3: "/trees/a-tree"}, paths


def a_days_count_is_of_cells_that_left_their_own_words(machine: Machine) -> None:
    own = 'necromass: {"learnt": ["what the code doesn\'t say"], "undone": []}'
    machine.log("spoke", assistant("2026-11-29T20:00:00.000Z", 0.1, {"type": "text", "text": own}))
    machine.log("silent", assistant("2026-11-29T20:00:00.000Z", 0.1))
    # One that left only an empty line of its own left nothing.
    empty = 'necromass: {"learnt": [], "undone": []}'
    machine.log(
        "empty", assistant("2026-11-29T20:00:00.000Z", 0.1, {"type": "text", "text": empty})
    )
    for session in ("spoke", "silent", "empty"):
        machine.keep("quest-workflow/sessions", session, closed_as("quit"))
    before = json.loads(machine.run("count", "--json", f"--day={DAY}").stdout)
    # Until a sweep has read them, nothing says what they left.
    assert (before["ended"], before["own"], before["written"]) == (3, 0, 0), before
    counted = machine.sweep()
    assert (counted["ended"], counted["own"], counted["written"]) == (3, 1, 3), counted
    said = machine.run("count", f"--day={DAY}").stdout
    assert said == f"{DAY} on a-machine: 3 cells ended, 1 left its own words\n", said
    # A line an older version wrote of the same end, filed under a later day, isn't the
    # newer of the two: the words this version read still count.
    [spoke] = [line for line in machine.humus() if line["session"] == "spoke"]
    older = {"v": 1, "session": "spoke", "log": spoke["log"], "log_bytes": spoke["log_bytes"]}
    later = machine.root / "humus/a-machine/2100-01-01.jsonl"
    later.write_text(json.dumps(older | {"learnt": [], "undone": []}) + "\n")
    again = json.loads(machine.run("count", "--json", f"--day={DAY}").stdout)
    assert again["own"] == 1, f"an older version's line outranked a newer's: {again}"


def a_log_from_elsewhere_gets_its_line_when_asked(machine: Machine) -> None:
    elsewhere = "a-cloud-machine"
    turn = assistant("2026-11-29T20:00:00.000Z", 0.1)
    log = machine.log("far", turn, written=time.time())
    # What this machine's own state says of a session by that name is of another session:
    # asked with no state, write reads none, and says so.
    own = machine.root / ".local/state/pi/agentic-harness.pi/quest-workflow/sessions/far.json"
    own.parent.mkdir(parents=True)
    own.write_text(json.dumps(closed_as("quit", quest=QUEST)))
    alone = machine.run(
        "write", str(log), "--json", machine=elsewhere, unsaid=("sessions", "state")
    )
    assert alone.returncode == 0, alone.stderr
    unkept = json.loads(alone.stdout)["line"]
    assert (unkept["hypha"], unkept["how"]) == (None, None), unkept
    assert unkept["end_reason"].startswith("no state: "), unkept
    # Given the state brought with the log, it reads that. Its session runs here by every
    # sign in it, which is nothing to its line: whoever asks says it has ended.
    machine.process(41, b"pi")
    machine.keep("quest-workflow/sessions", "far", {"process": {"pid": 41, "bootToken": BOOT}})
    bare = machine.run("write", str(log), "--json", machine=elsewhere)
    assert bare.returncode == 0, bare.stderr
    answered = json.loads(bare.stdout)
    day = machine.root / "humus" / elsewhere / "2026-11-29.jsonl"
    assert (answered["schema"], answered["into"]) == ("necromass.written/1", str(day)), answered
    line = machine.humus(elsewhere)[-1]
    assert line == answered["line"], (line, answered)
    told = (line["machine"], line["cell"], line["hypha"], line["how"], line["ended_by"])
    assert told == (elsewhere, "FAR", None, "lost", None), line
    # The state it is given holds no reading of the session, and its line says none.
    assert (unkept["last_reading"], line["last_reading"]) == (None, None), line
    assert (line["ended"], line["end_reason"]) == ("2026-11-29T20:00:00+00:00", "no close"), line
    # Told the cell, its hypha, who ended it and when, the line says each.
    known = ("--cell=B8F3A2E4", f"--hypha={QUEST}", "--ended-by=its owner")
    again = machine.run(
        "write", str(log), *known, "--ended=2026-11-30T07:17:03Z", machine=elsewhere
    )
    assert again.returncode == 0, again.stderr
    into = machine.root / "humus" / elsewhere / "2026-11-30.jsonl"
    assert again.stdout == f"wrote  far  ended by tending  {into}\n", again.stdout
    newest = machine.humus(elsewhere)[-1]
    assert {name: newest[name] for name in ("cell", "hypha", "how", "ended_by", "ended")} == {
        "cell": "B8F3A2E4",
        "hypha": QUEST,
        "how": "ended by tending",
        "ended_by": "its owner",
        "ended": "2026-11-30T07:17:03+00:00",
    }, newest
    # Asked again and told nothing, it keeps what the humus holds of this end.
    assert machine.run("write", str(log), machine=elsewhere).returncode == 0
    untold = machine.humus(elsewhere)[-1]
    assert untold == newest, (untold, newest)
    assert len(into.read_text().splitlines()) == len(("told", "untold")), into.read_text()
    # Brought again once its session has gone on, its line names the one before.
    machine.log("far", turn, assistant("2026-11-29T20:30:00.000Z", 0.1), written=time.time())
    assert machine.run("write", str(log), machine=elsewhere).returncode == 0
    longer = json.loads(day.read_text().splitlines()[-1])
    assert longer["earlier"] == {"ended": newest["ended"], "how": "ended by tending"}, longer
    assert machine.humus() == [], "a log from elsewhere left a line under this machine's name"


def a_log_from_elsewhere_is_carried_on_by_one_beside_it(machine: Machine) -> None:
    log = machine.log("far", assistant("2026-11-29T20:00:00.000Z", 0.1))
    # Told no folder of logs, write looks where the log was brought to, two folders up.
    machine.log("next", assistant("2026-11-29T20:05:00.000Z", 0.1), parent=str(log), began=AFTER)
    wrote = machine.run(
        "write", str(log), "--json", machine="a-cloud-machine", unsaid=("sessions",)
    )
    assert wrote.returncode == 0, wrote.stderr
    line = json.loads(wrote.stdout)["line"]
    assert line["how"] == "septum", line


def a_log_fetched_to_be_read_says_where_it_lies(machine: Machine) -> None:
    elsewhere = "a-cloud-machine"
    lies = "/home/far/.pi/agent/sessions/2026-11-29T19-50-00-000Z_far.jsonl"
    turn = assistant("2026-11-29T20:00:00.000Z", 0.1)
    log = machine.log("far", turn)
    wrote = machine.run("write", str(log), f"--lies={lies}", "--json", machine=elsewhere)
    assert wrote.returncode == 0, wrote.stderr
    line = json.loads(wrote.stdout)["line"]
    assert (line["log"], line["log_bytes"]) == (lies, log.stat().st_size), line
    # Fetched again to somewhere else once its session has gone on, it is the same log by
    # where it lies, so its line names the one before.
    machine.log("far", turn, assistant("2026-11-29T20:30:00.000Z", 0.1))
    again = log.rename(log.with_name("2026-11-29T19-50-00-000Z_far-again.jsonl"))
    assert machine.run("write", str(again), f"--lies={lies}", machine=elsewhere).returncode == 0
    longer = machine.humus(elsewhere)[-1]
    assert (longer["log"], longer["earlier"]) == (lies, {"ended": line["ended"], "how": None})
    # Where it lies is a whole path, and only a log from elsewhere lies anywhere else.
    for wrong in (
        machine.run("write", str(again), "--lies=sessions/far.jsonl", machine=elsewhere),
        machine.run("write", str(again), "--lies=/a\nb", machine=elsewhere),
        machine.run("sweep", f"--lies={lies}"),
    ):
        assert wrong.returncode == USAGE, wrong


def a_log_holding_what_it_shouldnt_still_gets_its_line(machine: Machine) -> None:
    # A spore whose figure is too long to be a number of dollars, and work brought as a
    # kind that isn't a word.
    spore = typed("2026-11-29T19:59:00.000Z", f"SPORE: this part may eat ${'9' * 400}.")
    odd = entry("custom_message", "2026-11-29T19:59:30.000Z", customType=["mesh"], content="x")
    machine.log("odd", spore, odd, assistant("2026-11-29T20:00:00.000Z", 0.1))
    machine.keep("quest-workflow/sessions", "odd", closed_as("quit"))
    # A log beside it with nothing in it names no parent, and stops no other's line.
    machine.log("blank").write_text("")
    counted = machine.sweep()
    assert (counted["wrote"], counted["unread"]) == (1, []), counted
    kept = machine.kept("session", "expected_usd", "how")
    assert kept == {"session": "odd", "expected_usd": None, "how": "ended by tending"}, kept


def a_wrong_ask_for_a_log_from_elsewhere_writes_nothing(machine: Machine) -> None:
    elsewhere = "a-cloud-machine"
    log = machine.log("far", assistant("2026-11-29T20:00:00.000Z", 0.1))
    # A machine is a folder of the humus, and each way to ask wrongly is said as one.
    for wrong in (
        machine.run("write", str(log), machine=None),
        machine.run("write", machine=elsewhere),
        machine.run("write", str(log), machine="../a-machine"),
        machine.run("write", str(log), "--ended=tomorrow", machine=elsewhere),
        machine.run("count", "--cell=B8F3A2E4"),
        machine.run("sweep", str(log)),
    ):
        assert wrong.returncode == USAGE, wrong
        assert wrong.stderr.startswith("x necromass was asked wrongly\n"), wrong.stderr
    gone = machine.run("write", str(log.with_name("gone.jsonl")), machine=elsewhere)
    assert gone.returncode == NOT_FOUND, gone
    # A log that can't be read is said as that, with nothing written and no traceback.
    folder = machine.root / "sessions/--home-joel-src--/a-folder.jsonl"
    folder.mkdir()
    unread = machine.run("write", str(folder), machine=elsewhere)
    assert unread.returncode == 1, unread
    assert unread.stderr.startswith("x the log couldn't be read\n"), unread.stderr
    wrote = machine.humus(elsewhere) + machine.humus()
    assert wrote == [], f"a wrong ask wrote a line: {wrote}"


def a_state_file_nothing_can_read_costs_no_other_its_line(machine: Machine) -> None:
    turn = assistant("2026-11-29T20:00:00.000Z", 0.1)
    state = machine.root / "state"
    # A record nested deeper than Python follows is no record, and a day's quiet ends it.
    machine.log("nested", turn, written=LONG_QUIET)
    machine.keep("quest-workflow/sessions", "nested", KNOWN)
    (state / "quest-workflow/sessions/nested.json").write_text(TOO_DEEP)
    # A close at the calendar's edge is no close, and nor is one for a reason that isn't a
    # word.
    machine.ended("edge", {"closedAt": LAST_MOMENT, "endReason": "quit"})
    machine.ended("wordless", closed_as(["quit"]))
    # A line of a log nested as deep says nothing, and the rest of the log still does.
    machine.log("deep-line", TOO_DEEP, turn)
    machine.keep("quest-workflow/sessions", "deep-line", closed_as("quit"))
    # So does a line of the humus.
    day = machine.root / f"humus/a-machine/{DAY}.jsonl"
    day.parent.mkdir(parents=True)
    day.write_text(TOO_DEEP + "\n")
    # A presence that ended at the calendar's edge says nothing of when.
    machine.ended("stamped", closed_as("quit"))
    machine.keep("mesh-workflow/presence", "stamped", {"session": "stamped", "ended": LAST_MOMENT})
    # A cell's own line nested as deep is no line of its own, and the rest of its log stands.
    own = f'necromass: {{"learnt": {TOO_DEEP}}}'
    machine.log(
        "deep-words", assistant("2026-11-29T20:00:00.000Z", 0.1, {"type": "text", "text": own})
    )
    machine.keep("quest-workflow/sessions", "deep-words", closed_as("quit"))
    machine.ended("whole", closed_as("quit"))
    swept = machine.run("sweep", "--json", f"--day={DAY}")
    assert (swept.returncode, swept.stderr) == (0, ""), swept
    counted = json.loads(swept.stdout)
    assert (counted["wrote"], counted["ended"], counted["unread"]) == (7, 6, []), counted
    written = [line for file in sorted(day.parent.glob("*.jsonl")) for line in file.open()]
    lines = [json.loads(line) for line in written if line != TOO_DEEP + "\n"]
    how = {str(line["session"]): (line["how"], line["end_reason"]) for line in lines}
    turns = {line["session"]: line["turns"] for line in lines}
    assert (turns["deep-line"], turns["deep-words"]) == (1, 1), turns
    nested = how.pop("nested")
    assert nested[0] is None, nested
    assert str(nested[1]).startswith("no record: "), nested
    assert how == {
        "edge": ("lost", "no close"),
        "wordless": ("lost", "no close"),
        "deep-line": ("ended by tending", "quit"),
        "stamped": ("ended by tending", "quit"),
        "deep-words": ("ended by tending", "quit"),
        "whole": ("ended by tending", "quit"),
    }, how


def a_sweep_holds_little_however_long_a_line_runs(machine: Machine) -> None:
    # A tool's result nothing of a necromass waits on, as long as the longest a real log
    # holds, between a call and the turn that read it.
    machine.log(
        "long",
        assistant("2026-11-29T20:00:00.000Z", 0.1, call("b1", "bash", command="true")),
        Long(LONG_LINE),
        assistant("2026-11-29T20:00:02.000Z", 0.2),
    )
    machine.keep("quest-workflow/sessions", "long", closed_as("quit"))
    assert machine.sweep()["wrote"] == 1
    held = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
    assert held < HELD_AT_MOST, f"a sweep held {held} kB reading one long line"
    # What follows the long line is still read, and it still marks no end of its own.
    kept = machine.kept("turns", "eaten_usd", "ended", "how")
    assert kept == {
        "turns": 2,
        "eaten_usd": 0.3,
        "ended": datetime.fromtimestamp(SETTLED + 1, UTC).isoformat(timespec="seconds"),
        "how": "ended by tending",
    }, kept
    # Ending on the long line, the log ends mid-turn.
    asks = assistant("2026-11-29T20:00:00.000Z", 0.1, call("b1", "bash", command="true"))
    machine.log("cut", asks, Long(2))
    machine.keep("quest-workflow/sessions", "cut", closed_as("signalled"))
    # The long line's own time is the log's last: a close from well before it is from
    # before the session went on, and says nothing of this end.
    machine.log("late", asks, Long(2, at="2026-11-29T20:05:00.000Z"))
    sooner = {"closedAt": "2026-11-29T20:00:00.500Z", "endReason": "quit"}
    machine.keep("quest-workflow/sessions", "late", sooner)
    # A long line that is a turn is read whole, since what it cost is at its end.
    wordy: dict[str, object] = {"type": "text", "text": "word " * (LONG_TURN // len("word "))}
    machine.log("wordy", assistant("2026-11-29T20:00:00.000Z", 0.4, wordy))
    machine.keep("quest-workflow/sessions", "wordy", closed_as("quit"))
    machine.sweep()
    said = {line["session"]: line for line in machine.humus()}
    cut, late, long_turn = said["cut"], said["late"], said["wordy"]
    assert (cut["how"], cut["end_reason"]) == ("lost", "signalled, mid-turn"), cut
    assert (late["how"], late["end_reason"], late["ended"]) == (
        "lost",
        "no close",
        "2026-11-29T20:05:00+00:00",
    ), late
    assert (long_turn["turns"], long_turn["eaten_usd"]) == (1, 0.4), long_turn


def main() -> None:
    """Run each case over a machine of its own."""
    cases = [
        a_landed_cell_leaves_everything,
        a_cell_that_died_with_no_last_act_is_lost,
        a_cell_the_harness_saw_die_is_lost,
        a_cell_closed_on_a_word_was_ended_by_tending,
        a_cell_that_left_the_next_its_start_laid_a_septum,
        a_cell_taken_mid_turn_is_lost,
        a_cell_the_harness_never_knew_says_why_it_cant_tell,
        a_cell_thirty_days_unwritten_dies_back,
        a_tip_is_of_one_tree,
        every_tree_a_cell_worked_in_or_held_is_named,
        a_tree_asked_for_by_a_path_is_one_tree_and_says_where_it_is,
        a_trees_path_is_said_only_where_the_answer_says_it,
        only_a_cut_or_a_tree_named_by_a_path_says_where_it_is,
        a_forked_cell_counts_only_its_own,
        only_an_ended_cell_leaves_one,
        a_torn_roster_ends_nothing_a_host_owns,
        a_torn_roster_ends_nothing_a_host_on_the_mjs_owns,
        a_torn_roster_ends_nothing_a_host_with_node_flags_owns,
        a_torn_roster_ends_nothing_a_host_on_a_versioned_node_owns,
        a_torn_roster_keeps_nothing_for_one_merely_naming_a_host,
        what_cant_be_read_costs_only_itself,
        a_cell_resumed_and_ended_again_leaves_a_newer_one,
        a_line_an_older_version_wrote_is_written_anew,
        a_line_written_anew_keeps_what_the_older_held,
        an_older_lines_path_is_kept_only_from_this_version,
        a_line_carries_the_last_its_session_was_told_of_its_record,
        a_reading_that_isnt_one_says_nothing,
        a_cell_that_ended_itself_unfinished_ended_by_autolysis,
        a_day_too_long_to_read_whole_gives_no_older_reading,
        a_days_count_is_of_cells_that_left_their_own_words,
        a_log_from_elsewhere_gets_its_line_when_asked,
        a_log_from_elsewhere_is_carried_on_by_one_beside_it,
        a_log_fetched_to_be_read_says_where_it_lies,
        a_log_holding_what_it_shouldnt_still_gets_its_line,
        a_wrong_ask_for_a_log_from_elsewhere_writes_nothing,
        a_state_file_nothing_can_read_costs_no_other_its_line,
        it_answers_as_a_command_does,
        # Last, since it reads the peak of every run before it.
        a_sweep_holds_little_however_long_a_line_runs,
    ]
    for case in cases:
        with tempfile.TemporaryDirectory() as root:
            case(Machine(sys.argv[1], Path(root)))
        print(f"ok  {case.__name__}")


if __name__ == "__main__":
    main()
