"""A piece made by a whole headless session in a fresh tree, and the scoring of what it left.

An arm whose way is a session is given an item's tree, made fresh by the item's own script,
and the person's line; the arm's start script runs the session there and prints its events,
one JSON object a line, as pi's print mode does. The session is stopped at its cap of turns,
dollars or minutes and kept as capped, which isn't finished. What it changed is kept as a
patch against the tree as it was made, so the tree can go once it is scored and be made again
if it is ever scored anew. Dollars are the turns' token counts at the trial's prices and model
time the turns' own durations, never the clock. Scoring runs the item's own script over the
tree: which tests passed, held against the ones a finished change must pass.
"""

from __future__ import annotations

import contextlib
import json
import os
import shutil
import signal
import subprocess
import threading
import time
from dataclasses import dataclass, field
from typing import TYPE_CHECKING

import trial_records as records
from trial_makes import Made

if TYPE_CHECKING:
    from pathlib import Path

    from trial_folder import Item, Measure, Model, Trial
    from trial_makes import Of

# Set when the run is told to stop: every session under way is ended and set aside, not kept.
STOP = threading.Event()
STOPPED = "stopped"
# How long an item's script has to make its tree.
PREPARE_MINUTES = 30.0
# How much of what a script said is kept to say why it failed.
TAIL = 600
# How much of one shell command is kept, which is enough to tell a habit by.
COMMAND_CHARS = 400
# pi's names for a turn's token counts, by the names a record keeps.
COUNTS = {
    "input": "input",
    "output": "output",
    "cache_read": "cacheRead",
    "cache_write": "cacheWrite",
}


def base(trial: Trial, of: Of) -> Path:
    """Give the folder one session's tree and state lie in while it is worked on."""
    return trial.heavy.work / of.item / of.arm / str(of.repeat)


def _ran(
    words: list[str], cwd: Path, minutes: float, env: dict[str, str] | None = None
) -> tuple[int, str]:
    """Run one of the trial's own scripts, or git, giving its exit code and what it said."""
    try:
        # The words are the trial's own scripts and git, with paths the tool made: no shell.
        ran = subprocess.run(  # noqa: S603
            words,
            cwd=cwd,
            env=env,
            capture_output=True,
            text=True,
            timeout=minutes * 60,
            check=False,
        )
    except subprocess.TimeoutExpired:
        return 124, f"it ran past {minutes:.0f} minutes"
    return ran.returncode, ran.stdout + ran.stderr


def _fresh(trial: Trial, item: Item, tree: Path) -> tuple[str, str]:
    """Make an item's tree anew, giving the id of the tree as made, or why it couldn't be."""
    if not item.tree:
        return "", "the item names no tree"
    shutil.rmtree(tree.parent, ignore_errors=True)
    tree.mkdir(parents=True)
    folder = trial.folder / "items" / item.name
    code, said = _ran([str(item.tree.prepare), str(tree)], folder, PREPARE_MINUTES)
    if code:
        return "", f"its tree couldn't be made: {said[-TAIL:]}"
    if not (tree / ".git").exists():
        _ran(["git", "init", "-q"], tree, 1)
    _ran(["git", "add", "-A"], tree, 10)
    code, said = _ran(["git", "write-tree"], tree, 10)
    return (said.strip(), "") if code == 0 else ("", f"git couldn't read its tree: {said[-TAIL:]}")


@dataclass
class _Watch:
    """What a session's events have come to so far."""

    turns: int = 0
    usage: dict[str, int] = field(default_factory=lambda: dict.fromkeys((*COUNTS, "reasoning"), 0))
    usd_said: float = 0.0
    model_ms: float = 0.0
    per_turn: list[dict[str, object]] = field(default_factory=list)
    tools: dict[str, int] = field(default_factory=dict)
    tool_errors: int = 0
    shell: list[str] = field(default_factory=list)
    final: str = ""
    last_stop: str = ""
    capped: str | None = None


def _words(message: dict[str, object]) -> str:
    """Give the text of a message, its other parts left out."""
    parts = message.get("content")
    if isinstance(parts, str):
        return parts
    texts = [
        str(part.get("text", ""))
        for part in (parts if isinstance(parts, list) else [])
        if isinstance(part, dict) and part.get("type") == "text"
    ]
    return "\n".join(texts)


def _turn_ended(watch: _Watch, message: dict[str, object], model: Model) -> None:
    """Count one turn's tokens, dollars and duration, and keep its words as the last."""
    usage = records.table_in(message, "usage")
    counts = {ours: int(records.number_in(usage, theirs) or 0) for ours, theirs in COUNTS.items()}
    for name, count in counts.items():
        watch.usage[name] += count
    watch.usage["reasoning"] += int(records.number_in(usage, "reasoning") or 0)
    watch.usd_said += records.number_in(records.table_in(usage, "cost"), "total") or 0.0
    took = records.number_in(message, "durationMs") or 0.0
    watch.model_ms += took
    watch.turns += 1
    watch.last_stop = records.text_in(message, "stopReason")
    watch.per_turn.append(
        {**counts, "usd": round(model.usd(counts), 5), "ms": took, "stop": watch.last_stop}
    )
    watch.final = _words(message) or watch.final


def _seen(watch: _Watch, event: dict[str, object], model: Model) -> None:
    """Take one event of a session's stream into what is counted of it."""
    kind = event.get("type")
    if kind == "turn_end":
        _turn_ended(watch, records.table_in(event, "message"), model)
    elif kind == "tool_execution_start":
        name = records.text_in(event, "toolName") or "?"
        watch.tools[name] = watch.tools.get(name, 0) + 1
        command = records.text_in(records.table_in(event, "args"), "command")
        if name == "bash" and command:
            watch.shell.append(command[:COMMAND_CHARS])
    elif kind == "tool_execution_end" and event.get("isError"):
        watch.tool_errors += 1


def _over(watch: _Watch, trial: Trial, of: Of) -> str | None:
    """Say which cap a session has reached, none while it is under each."""
    arm = trial.arms[of.arm]
    caps = arm.session
    if caps is None:
        return None
    # A session is stopped at its turns only as it asks for another, so its last words stand.
    if watch.turns >= caps.turns and watch.last_stop == "toolUse":
        return "turns"
    if trial.models[arm.model].usd(watch.usage) >= caps.usd:
        return "usd"
    return None


def _signalled(group: int, sent: signal.Signals) -> None:
    """Signal a session's whole group, which may have ended by itself and left nothing to end."""
    with contextlib.suppress(ProcessLookupError):
        os.killpg(group, sent)


def _event(line: str) -> dict[str, object] | None:
    """Give the event a line of a session's output holds, or nothing where it holds none."""
    try:
        event = json.loads(line)
    except json.JSONDecodeError:
        # A line that isn't an event is the script's own chatter: kept, not counted.
        return None
    return event if isinstance(event, dict) else None


def _session(trial: Trial, of: Of, where: Path, env: dict[str, str]) -> tuple[_Watch, int, str]:
    """Run an arm's session in its tree to its end or its cap: what it came to, its exit, why."""
    arm = trial.arms[of.arm]
    caps, model = arm.session, trial.models[arm.model]
    watch = _Watch()
    if caps is None:
        return watch, 1, "the arm is no session"
    events = records.events(trial.records, of.item, of.arm, of.repeat)
    events.parent.mkdir(parents=True, exist_ok=True)
    with events.open("w") as kept, (where / "stderr.txt").open("w") as errors:
        # The start script is the trial's own, given the folder and prompt the tool made.
        cell = subprocess.Popen(  # noqa: S603
            [str(caps.start), str(where / "state"), str(where / "prompt.md")],
            cwd=where / "tree",
            env=env,
            stdin=subprocess.DEVNULL,
            stdout=subprocess.PIPE,
            stderr=errors,
            text=True,
            start_new_session=True,
        )

        def stop(why: str) -> None:
            watch.capped = watch.capped or why
            # Its whole group goes, so what the session started stops with it.
            _signalled(cell.pid, signal.SIGTERM)

        def stopped() -> None:
            STOP.wait()
            if cell.poll() is None:
                stop(STOPPED)

        clock = threading.Timer(caps.minutes * 60, stop, ["minutes"])
        clock.start()
        threading.Thread(target=stopped, daemon=True).start()
        for line in cell.stdout or ():
            kept.write(line)
            event = _event(line)
            if event is not None:
                _seen(watch, event, model)
                over = None if watch.capped else _over(watch, trial, of)
                if over:
                    stop(over)
        code = cell.wait()
        clock.cancel()
    # Anything the session left running goes with it.
    _signalled(cell.pid, signal.SIGKILL)
    said = (where / "stderr.txt").read_text(errors="replace")[-TAIL:]
    return watch, code, said


def _line(trial: Trial, item: Item, of: Of, tree: Path) -> str:
    """Give the line a session is sent: what its arm adds, then the person's, naming the tree."""
    added = [path.read_text() for path in trial.arms[of.arm].ask_add]
    return "\n\n".join([*added, item.ask]).replace("{{TREE}}", str(tree))


def _spent(watch: _Watch, model: Model, began: float) -> dict[str, object]:
    """Give what a session cost: its tokens at the trial's prices and its turns' own time."""
    calls = sum(watch.tools.values())
    return {
        "asked": [model.ident],
        "usage": watch.usage,
        "usd": round(model.usd(watch.usage), 5),
        # What the harness itself said the turns cost, kept beside the trial's own pricing.
        "usd_said": round(watch.usd_said, 5),
        "model_seconds": round(watch.model_ms / 1000, 2),
        "wall_seconds": round(time.monotonic() - began, 1),
        "turns": watch.turns,
        "per_turn": watch.per_turn,
        "tools": watch.tools,
        "tool_calls_a_turn": round(calls / watch.turns, 2) if watch.turns else 0.0,
        "tool_errors": watch.tool_errors,
        "shell": watch.shell,
        "at": records.now(),
    }


def piece(trial: Trial, of: Of) -> Made:
    """Make an arm's piece of an item by a whole session in a fresh tree."""
    item, arm = trial.items[of.item], trial.arms[of.arm]
    model = trial.models[arm.model]
    where = base(trial, of)
    tree = where / "tree"
    began = time.monotonic()
    record: dict[str, object] = {
        "schema": "trial.piece/1",
        "item": of.item,
        "arm": of.arm,
        "repeat": of.repeat,
        "model": model.name,
        "maker": model.maker,
        "effort": arm.effort,
        "way": arm.way,
        "from": None,
    }
    made_as, why = _fresh(trial, item, tree)
    if why or arm.session is None:
        return Made(record, why or "the arm is no session")
    (where / "state").mkdir()
    line = _line(trial, item, of, tree)
    (where / "prompt.md").write_text(line)
    system = "\n\n".join(path.read_text() for path in arm.system_add)
    (where / "system-add.md").write_text(system)
    env = {
        **os.environ,
        "TRIAL_MODEL": model.ident,
        "TRIAL_EFFORT": arm.effort,
        "TRIAL_TREE": str(tree),
        "TRIAL_SYSTEM_ADD": str(where / "system-add.md") if system else "",
    }
    watch, code, said = _session(trial, of, where, env)
    _ran(["git", "add", "-A"], tree, 10)
    _, patch = _ran(["git", "diff", "--cached", "--binary", made_as], tree, 10)
    caps = arm.session
    record |= {
        "given": {
            "ask_sha256": records.sha(line),
            "system_add_sha256": records.sha(system),
            "start_sha256": records.sha(caps.start.read_text()),
            "added": [
                str(path.relative_to(trial.folder)) for path in (*arm.system_add, *arm.ask_add)
            ],
            "caps": {"turns": caps.turns, "usd": caps.usd, "minutes": caps.minutes},
        },
        "text": watch.final,
        "capped": watch.capped,
        "exit": code,
        "tree_as_made": made_as,
        "patch": patch,
        "events": str(
            records.events(trial.records, of.item, of.arm, of.repeat).relative_to(trial.records)
        ),
        **_spent(watch, model, began),
    }
    if watch.capped == STOPPED:
        return Made(record, "the run was stopped while the session worked")
    if watch.turns == 0:
        return Made(record, f"the session took no turn: {said}")
    if code and not watch.capped:
        return Made(record, f"the session ended with code {code}: {said}")
    return Made(record)


def _remade(trial: Trial, item: Item, piece_of: dict[str, object], tree: Path) -> str:
    """Make a piece's tree again from the item's and its patch, saying why where it can't be."""
    _, why = _fresh(trial, item, tree)
    if why:
        return why
    patch = tree.parent / "change.patch"
    patch.write_text(records.text_in(piece_of, "patch"))
    if not patch.read_text().strip():
        return ""
    code, said = _ran(["git", "apply", "--index", "--binary", str(patch)], tree, 10)
    return f"its change no longer lies on the item's tree: {said[-TAIL:]}" if code else ""


def _names(held: dict[str, object], name: str) -> list[str]:
    """Give a list of test names from a table, none where it holds none."""
    return [str(one) for one in records.list_in(held, name)]


def score(trial: Trial, measure: Measure, of: Of) -> Made:
    """Score what a session left by the item's hidden tests: what it solved and what it broke."""
    item = trial.items[of.item]
    held = records.read(records.piece(trial.records, of.item, of.arm, of.repeat)) or {}
    where = base(trial, of)
    tree = where / "tree"
    record: dict[str, object] = {
        "schema": "trial.tests-reading/1",
        "measure": measure.name,
        "item": of.item,
        "arm": of.arm,
        "repeat": of.repeat,
        "capped": held.get("capped"),
        "usd": 0.0,
    }
    if item.tests is None:
        return Made(record, "the item has no tests")
    why = "" if tree.is_dir() else _remade(trial, item, held, tree)
    if why:
        return Made(record, why)
    out = where / "score.json"
    out.unlink(missing_ok=True)
    (where / "tmp").mkdir(exist_ok=True)
    began = time.monotonic()
    code, said = _ran(
        [str(item.tests.score), str(tree), str(out)],
        trial.folder / "items" / item.name,
        item.tests.minutes,
        {**os.environ, "TMPDIR": str(where / "tmp")},
    )
    scored = records.read(out)
    if scored is None:
        return Made(record, f"its tests gave no score (code {code}): {said[-TAIL:]}")
    expect = records.read(item.tests.expect) or {}
    passed = {name for name, how in records.table_in(scored, "tests").items() if how == "passed"}
    own, rest = _names(expect, "fail_to_pass"), _names(expect, "pass_to_pass")
    missed = [name for name in own if name not in passed]
    broken = [name for name in rest if name not in passed]
    compiled = scored.get("compiled", True) is True
    record |= {
        "compiled": compiled,
        "own_tests": len(own),
        "own_passed": len(own) - len(missed),
        "own_missed": missed,
        "rest_tests": len(rest),
        "rest_broken": broken,
        "solved": compiled and bool(own) and not missed,
        "broke_nothing": compiled and not broken,
        "seconds": round(time.monotonic() - began, 1),
        "at": records.now(),
    }
    return Made(record)


def clear(trial: Trial, scored: list[tuple[Of, list[Path]]]) -> int:
    """Remove each tree whose piece is made and scored by every measure of tests: how many."""
    gone = 0
    for of, readings in scored:
        where = base(trial, of)
        piece_made = records.piece(trial.records, of.item, of.arm, of.repeat).is_file()
        if where.is_dir() and piece_made and all(path.is_file() for path in readings):
            shutil.rmtree(where, ignore_errors=True)
            gone += 1
            for above in (where.parent, where.parent.parent):
                if not any(above.iterdir()):
                    above.rmdir()
    return gone
