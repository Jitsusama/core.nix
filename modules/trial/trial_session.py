"""A piece made by a whole headless session in a fresh tree, and the scoring of what it left.

An arm whose way is a session is given an item's tree, made fresh by the item's own script,
and the person's line; the arm's start script runs the session there and prints its events,
one JSON object a line, as pi's print mode does. The session is stopped at its cap of turns,
dollars or minutes and kept as capped, which isn't finished; one that ended any other way
than by saying its last is set aside. What it changed is kept as a patch against the tree as
it was made, and the tree goes at once: scoring makes the item's tree anew, lays the patch on
it and runs the item's own script there, so every arm is scored from its change alone on the
same tree. Dollars are the turns' token counts at the trial's prices and model time the
turns' own durations, never the clock.

Git reads each tree through a repository of the trial's own that lies beside the tree, not in
it, with none of the caller's settings: what a session did to a repository in its tree, or
one the trial's folder lies in, decides nothing that is kept. Every script and session runs
in a process group of its own, which is ended whole at its time, at its cap or when the run
is told to stop; what leaves that group, as by `setsid`, isn't reached.
"""

from __future__ import annotations

import contextlib
import hashlib
import json
import os
import shutil
import signal
import subprocess
import threading
import time
from dataclasses import dataclass, field
from pathlib import Path
from queue import Empty, SimpleQueue
from typing import TYPE_CHECKING

import trial_queue as queue
import trial_records as records
from trial_makes import Made
from trial_says import FailedError

if TYPE_CHECKING:
    from collections.abc import Iterator

    from trial_folder import Item, Measure, Model, Trial
    from trial_makes import Of

STOPPED = "stopped"
# How pi says a turn ended that asks for nothing more: the session has said its last.
FINISHED = "stop"
# How long an item's script has to make its tree, and git to read one.
PREPARE_MINUTES = 30.0
GIT_MINUTES = 10.0
# How long a session told to end has before it is ended outright, and how often what is
# under way is looked at again.
GRACE_SECONDS = float(os.environ.get("TRIAL_GRACE_SECONDS", "10"))
LOOK_SECONDS = 0.5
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
# The file that says a folder is the trial's to work and delete in.
MARK = ".trial-work"
# The process groups of the scripts and sessions under way, ended first by a run that leaves.
UNDER_WAY: set[int] = set()


def base(trial: Trial, of: Of, part: str) -> Path:
    """Give the folder one part of a piece's work lies in: its session, or a scoring of it."""
    return trial.heavy.work / of.item / of.arm / str(of.repeat) / part


def _signalled(group: int, sent: signal.Signals) -> None:
    """Signal a whole process group, which may have ended by itself and left nothing to end."""
    with contextlib.suppress(ProcessLookupError):
        os.killpg(group, sent)


def end_all() -> None:
    """End every script and session under way outright, for a run that leaves at once."""
    for group in list(UNDER_WAY):
        _signalled(group, signal.SIGKILL)


def _tail(said: bytes) -> str:
    """Give the end of what a script said, which is where it says why it failed."""
    return said.decode(errors="replace")[-TAIL:].strip()


def _ran(
    words: list[str], cwd: Path, minutes: float, env: dict[str, str], *, heeds_stop: bool = True
) -> tuple[int, bytes]:
    """Run one of the trial's own scripts, or git, giving its exit code and what it printed.

    It runs in a group of its own, so all it started ends with it at its time or when the run
    is told to stop. A failure is given with what it said in complaint, not what it printed.
    """
    until = time.monotonic() + minutes * 60
    # The words are the trial's own scripts and git, with paths the tool made: no shell.
    cell = subprocess.Popen(  # noqa: S603
        words,
        cwd=cwd,
        env=env,
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        start_new_session=True,
    )
    UNDER_WAY.add(cell.pid)
    late = False
    try:
        while True:
            try:
                printed, complained = cell.communicate(timeout=LOOK_SECONDS)
                break
            except subprocess.TimeoutExpired:
                late = time.monotonic() >= until
                if late or (heeds_stop and queue.STOP.is_set()):
                    _signalled(cell.pid, signal.SIGKILL)
    finally:
        # Anything it left running goes with it.
        _signalled(cell.pid, signal.SIGKILL)
        UNDER_WAY.discard(cell.pid)
    if late:
        return 124, f"it ran past {minutes:.0f} minutes: {_tail(printed + complained)}".encode()
    return cell.returncode, (printed + complained if cell.returncode else printed)


def _git(where: Path, *words: str) -> tuple[int, bytes]:
    """Run git over the tree in a folder, through the trial's own repository beside the tree."""
    env = {name: value for name, value in os.environ.items() if not name.startswith("GIT_")}
    env |= {"GIT_CONFIG_GLOBAL": os.devnull, "GIT_CONFIG_NOSYSTEM": "1", "GIT_TERMINAL_PROMPT": "0"}
    tree = where / "tree"
    git = ["git", f"--git-dir={where / 'base.git'}", f"--work-tree={tree}", *words]
    # A session that ended is read to its end though the run was told to stop meanwhile.
    return _ran(git, tree, GIT_MINUTES, env, heeds_stop=False)


def _plain(trial: Trial) -> dict[str, str]:
    """Give what a script that makes or scores a tree is run with: no model's key."""
    keys = {model.key_env for model in trial.models.values()}
    return {name: value for name, value in os.environ.items() if name not in keys}


def _gone(where: Path) -> None:
    """Remove a folder of the trial's work whole, though what was made in it locked itself."""
    for folder, _, _ in os.walk(where):
        Path(folder).chmod(0o700)
    shutil.rmtree(where, ignore_errors=True)
    if where.exists():
        why = f"{where} couldn't be removed"
        raise OSError(why)


def _owned(work: Path) -> str:
    """Say why a folder isn't the trial's to work and delete in, nothing where it is."""
    work.mkdir(parents=True, exist_ok=True)
    if not (work / MARK).is_file():
        if any(work.iterdir()):
            return f"{work} holds what no trial laid there: name an empty folder as its `work`"
        (work / MARK).write_text("trial lays its sessions' trees here and removes them.\n")
    return ""


def _fresh(trial: Trial, item: Item, where: Path) -> tuple[str, str]:
    """Make an item's tree anew in a folder: the id of the tree as made, or why it couldn't be."""
    why = "" if item.tree else "the item names no tree"
    why = why or _owned(trial.heavy.work)
    if why or not item.tree:
        return "", why
    _gone(where)
    tree = where / "tree"
    tree.mkdir(parents=True)
    folder = trial.folder / "items" / item.name
    code, said = _ran([str(item.tree.prepare), str(tree)], folder, PREPARE_MINUTES, _plain(trial))
    _left_if_stopped()
    if code:
        return "", f"its tree couldn't be made: {_tail(said)}"
    for words in (("init", "-q"), ("add", "-A"), ("write-tree",)):
        code, said = _git(where, *words)
        if code:
            return "", f"git couldn't take in its tree: {_tail(said)}"
    return said.decode().strip(), ""


def _left_if_stopped() -> None:
    """Leave a step unmade whose script was ended because the run was told to stop."""
    if queue.STOP.is_set():
        why = "the run was stopped while its tree was made or scored"
        raise queue.HeldError(why)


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
    # Ended by the tool after it had said its last, which is no cap and no failure of its own.
    let_go: bool = False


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
    # A session that has said its last ended by itself, whatever that last turn brought it to.
    if caps is None or watch.last_stop == FINISHED:
        return None
    if watch.turns >= caps.turns:
        return "turns"
    if trial.models[arm.model].usd(watch.usage) >= caps.usd:
        return "usd"
    return None


def _event(line: str) -> dict[str, object] | None:
    """Give the event a line of a session's output holds, or nothing where it holds none."""
    try:
        event = json.loads(line)
    except json.JSONDecodeError:
        # A line that isn't an event is the script's own chatter: kept, not counted.
        return None
    return event if isinstance(event, dict) else None


def _lines(cell: subprocess.Popen[str]) -> Iterator[str]:
    """Give a session's lines as it prints them, to its end.

    Once it has ended it is read no longer than a look more: what still holds its output open
    is something it started that left its group, which would otherwise be waited on for ever.
    """
    held: SimpleQueue[str | None] = SimpleQueue()

    def read() -> None:
        for line in cell.stdout or ():
            held.put(line)
        held.put(None)

    threading.Thread(target=read, daemon=True).start()
    while True:
        try:
            line = held.get(timeout=LOOK_SECONDS)
        except Empty:
            if cell.poll() is not None:
                return
            continue
        if line is None:
            return
        yield line


@dataclass
class _Run:
    """One session to run: its arm's place in the trial, its folder and where its events go."""

    trial: Trial
    of: Of
    where: Path
    events: Path


def _session(run: _Run, env: dict[str, str], watch: _Watch) -> tuple[int, str]:
    """Run an arm's session in its tree to its end or its cap, giving its exit and complaint."""
    arm = run.trial.arms[run.of.arm]
    caps, model = arm.session, run.trial.models[arm.model]
    if caps is None:
        return 1, "the arm is no session"
    run.events.parent.mkdir(parents=True, exist_ok=True)
    with run.events.open("w") as kept, (run.where / "stderr.txt").open("w") as errors:
        # The start script is the trial's own, given the folder and prompt the tool made.
        cell = subprocess.Popen(  # noqa: S603
            [str(caps.start), str(run.where / "state"), str(run.where / "prompt.md")],
            cwd=run.where / "tree",
            env=env,
            stdin=subprocess.DEVNULL,
            stdout=subprocess.PIPE,
            stderr=errors,
            encoding="utf-8",
            errors="replace",
            start_new_session=True,
        )
        UNDER_WAY.add(cell.pid)
        timers: list[threading.Timer] = []

        def stop(why: str) -> None:
            # One that had said its last when its time came isn't capped, only waited on no more.
            if why == STOPPED or watch.last_stop != FINISHED:
                watch.capped = watch.capped or why
            watch.let_go = not watch.capped
            # Its whole group goes, so what the session started stops with it; and outright,
            # a little later, where it doesn't heed being told.
            _signalled(cell.pid, signal.SIGTERM)
            timers.append(threading.Timer(GRACE_SECONDS, _signalled, [cell.pid, signal.SIGKILL]))
            timers[-1].start()

        def stopped() -> None:
            queue.STOP.wait()
            if cell.poll() is None:
                stop(STOPPED)

        timers.append(threading.Timer(caps.minutes * 60, stop, ["minutes"]))
        timers[0].start()
        threading.Thread(target=stopped, daemon=True).start()
        try:
            for line in _lines(cell):
                kept.write(line)
                event = _event(line)
                if event is not None:
                    _seen(watch, event, model)
                    over = None if watch.capped else _over(watch, run.trial, run.of)
                    if over:
                        stop(over)
            code = cell.wait()
        finally:
            # Whatever came between, nothing of the session is left running or still timed.
            for timer in timers:
                timer.cancel()
            _signalled(cell.pid, signal.SIGKILL)
            UNDER_WAY.discard(cell.pid)
    return code, (run.where / "stderr.txt").read_text(errors="replace")[-TAIL:]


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
        "text": watch.final,
        "capped": watch.capped,
        "at": records.now(),
    }


def _unfinished(watch: _Watch, code: int, said: str) -> str:
    """Say why a session that ended isn't a piece to count, nothing where it is one.

    A session stopped at its cap is one, kept as capped. One that ended by an error, or was
    cut off, left a tree nobody finished: tabled, it would read as work the arm did and failed.
    """
    ended = watch.last_stop or "nothing"
    # The first that holds says it; a cap, where one stopped it, comes before how it then ended.
    reasons = (
        (watch.capped == STOPPED, "the run was stopped while the session worked"),
        (watch.turns == 0, f"the session took no turn: {said}"),
        (
            not any(watch.usage.values()),
            "its turns carried no count of tokens, so it can't be priced or capped",
        ),
        (watch.capped is not None, ""),
        (bool(code) and not watch.let_go, f"the session ended with code {code}: {said}"),
        (
            watch.last_stop != FINISHED,
            f"its last turn ended as {ended}, not as {FINISHED}: it didn't finish by itself",
        ),
    )
    return next((why for holds, why in reasons if holds), "")


def _change(where: Path, made_as: str) -> tuple[str, str]:
    """Give what a session changed, as a patch against its tree as made, or why git couldn't."""
    diff = ("diff", "--cached", "--binary", "--no-ext-diff", "--no-textconv", made_as)
    code, said = _git(where, "add", "-A")
    code, said = (code, said) if code else _git(where, *diff)
    with contextlib.suppress(UnicodeDecodeError):
        return ("", f"git couldn't keep its change: {_tail(said)}") if code else (said.decode(), "")
    # A change to text that isn't UTF-8 can't lie in a record as text: it is kept as git
    # keeps a change to any file it can't read as text, which is in plain letters.
    (where / "base.git" / "info").mkdir(exist_ok=True)
    (where / "base.git" / "info" / "attributes").write_text("* -diff\n")
    code, said = _git(where, *diff)
    return ("", f"git couldn't keep its change: {_tail(said)}") if code else (said.decode(), "")


def piece(trial: Trial, of: Of) -> Made:
    """Make an arm's piece of an item by a whole session in a fresh tree."""
    item, arm = trial.items[of.item], trial.arms[of.arm]
    model = trial.models[arm.model]
    where = base(trial, of, "session")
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
    made_as, why = _fresh(trial, item, where)
    caps = arm.session
    if why or caps is None:
        return Made(record, why or "the arm is no session")
    (where / "state").mkdir()
    line = _line(trial, item, of, where / "tree")
    (where / "prompt.md").write_text(line)
    system = "\n\n".join(path.read_text() for path in arm.system_add)
    (where / "system-add.md").write_text(system)
    env = {
        **os.environ,
        "TRIAL_MODEL": model.ident,
        "TRIAL_EFFORT": arm.effort,
        "TRIAL_TREE": str(where / "tree"),
        "TRIAL_SYSTEM_ADD": str(where / "system-add.md") if system else "",
    }
    events = records.events(trial.records, of.item, of.arm, of.repeat)
    record |= {
        "given": {
            "ask_sha256": records.sha(line),
            "system_add_sha256": records.sha(system),
            "start_sha256": hashlib.sha256(caps.start.read_bytes()).hexdigest(),
            "added": [
                str(path.relative_to(trial.folder)) for path in (*arm.system_add, *arm.ask_add)
            ],
            "caps": {"turns": caps.turns, "usd": caps.usd, "minutes": caps.minutes},
        },
        "tree_as_made": made_as,
        "events": str(events.relative_to(trial.records)),
    }
    watch = _Watch()
    try:
        code, said = _session(_Run(trial, of, where, events), env, watch)
    except OSError as failed:
        # What it spent before it couldn't be followed is kept with why, never lost.
        return Made(record | _spent(watch, model, began), f"the session couldn't be run: {failed}")
    record |= {"exit": code, **_spent(watch, model, began)}
    why = _unfinished(watch, code, said)
    patch, why = ("", why) if why else _change(where, made_as)
    if why:
        return Made(record, why)
    # Its change is all that is kept of the tree, which goes as soon as that is in hand.
    _gone(where)
    return Made(record | {"patch": patch})


def _remade(trial: Trial, item: Item, piece_of: dict[str, object], where: Path) -> str:
    """Make a piece's tree again from the item's and its patch, saying why where it can't be."""
    made_as, why = _fresh(trial, item, where)
    if why:
        return why
    if made_as != records.text_in(piece_of, "tree_as_made"):
        return (
            "the item's tree is no longer made as it was when the session worked, so its "
            "change has nothing to lie on: make the piece again"
        )
    patch = where / "change.patch"
    patch.write_text(records.text_in(piece_of, "patch"))
    if not patch.read_text().strip():
        return ""
    code, said = _git(where, "apply", "--index", "--binary", str(patch))
    return f"its change no longer lies on the item's tree: {_tail(said)}" if code else ""


def _names(held: dict[str, object], name: str) -> list[str]:
    """Give a list of test names from a table, none where it holds none."""
    return [str(one) for one in records.list_in(held, name)]


def _scored(out: Path, expect: Path) -> tuple[dict[str, object], dict[str, object], str]:
    """Read what a scoring left and what it is held against, or say why either can't be read."""
    try:
        scored, expected = records.read(out), records.read(expect)
    except FailedError as failed:
        return {}, {}, f"{failed.what}: {failed.why}"
    if scored is None or expected is None:
        return {}, {}, "its tests gave no score" if scored is None else f"{expect} is gone"
    if not isinstance(scored.get("tests"), dict):
        return {}, {}, "its tests' score holds no table of `tests`, each test by name"
    return scored, expected, ""


def score(trial: Trial, measure: Measure, of: Of) -> Made:
    """Score what a session left by the item's hidden tests: what it solved and what it broke."""
    item = trial.items[of.item]
    held = records.read(records.piece(trial.records, of.item, of.arm, of.repeat)) or {}
    where = base(trial, of, f"score-{measure.name}")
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
    why = _remade(trial, item, held, where)
    if why:
        return Made(record, why)
    out = where / "score.json"
    (where / "tmp").mkdir()
    began = time.monotonic()
    code, said = _ran(
        [str(item.tests.score), str(where / "tree"), str(out)],
        trial.folder / "items" / item.name,
        item.tests.minutes,
        {**_plain(trial), "TMPDIR": str(where / "tmp")},
    )
    _left_if_stopped()
    scored, expect, why = _scored(out, item.tests.expect)
    if why:
        return Made(record, f"{why} (its script ended with code {code}): {_tail(said)}")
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
    # The tree and all the tests built in it go once it is scored.
    _gone(where)
    return Made(record)
