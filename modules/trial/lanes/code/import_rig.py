#!/usr/bin/env python3
"""Bring in what the rig this lane was first run by made, so that none of it is paid twice.

The rig was a set of scripts of its own: it kept each session in a folder named by its
change, arm and try, with what it counted, its patch and its score, and each blind reading
of a change's patches in a file named by the change and its reader. This reads those
folders and lays each where `trial` keeps the record of the same thing, in the record's own
shape, saying which folder it came from. It asks no model, runs no test and changes nothing
where it reads. `trial adopt` then takes what was laid as the trial's own.

    import_rig.py RIG    RIG is the folder holding the rig's out, outx, outg, theirs, lane1e

What is brought in, and what isn't:

- For each change and arm, the one session the rig's readers read: the first try that
  passed the change's tests and ended by itself, one stopped at a cap only where there is
  no other. The tries before it that didn't pass are left, so the tests' table here says
  nothing of how often an arm solves a change at its first try.
- That session's score, as the rig's own scoring gave it. The tool can't score such a
  session again: its tree was made by the rig, not by this lane's `prepare`.
- Each reader's marks and ranking of a change's patches. The rig read a seventh patch
  beside the lane's six on eighteen of the changes, Astra's under a text this lane has no
  arm for; its letter, marks and place are left out, and the others keep their order.
"""

from __future__ import annotations

import json
import sys
import tomllib
from collections import Counter
from datetime import UTC, datetime
from pathlib import Path
from typing import Any

HERE = Path(__file__).resolve().parent
USAGE = 64
COMMAND_CHARS = 400
# Where the rig kept the sessions of each of its three sets of changes.
SETS = {"h": "out", "m": "out", "x": "outx", "g": "outg"}
# The rig's name for each of the lane's arms; Fable's sessions on the first eight changes
# were made before the others, in a folder of their own, under another name.
RIG_ARM = {
    "opus-high": ("opus",),
    "fable-high": ("fable", "theirs:dressed"),
    "fable-medium": ("fableM",),
    "astra-high": ("astra",),
    "neon-high": ("neon",),
}
# The rig's name for each patch a reader met, as the lane's; one it names no arm for is left.
READ_AS = {
    "opus": "opus-high",
    "fable": "fable-high",
    "fable medium": "fable-medium",
    "astra": "astra-high",
    "neon": "neon-high",
    "merged": "real",
}
PANEL = "read-as-a-maintainer"
TESTS = "hidden"
GROUP = "sessions"


class Lane:
    """The lane as declared, and where the rig's folders and the trial's records lie."""

    def __init__(self, rig: Path) -> None:
        """Read what the lane declares, so only what it has a place for is brought in."""
        self.rig = rig
        self.records = HERE / "records"
        self.arms = {
            path.stem: tomllib.loads(path.read_text()) for path in (HERE / "arms").glob("*.toml")
        }
        self.models = tomllib.loads((HERE / "models.toml").read_text())["models"]
        self.items = sorted(path.parent.name for path in (HERE / "items").glob("*/item.toml"))
        self.told: Counter[str] = Counter()

    def lay(self, kind: str, path: Path, record: dict[str, Any], source: Path) -> None:
        """Write one record where the trial keeps it, unless one already lies there."""
        if path.exists():
            self.told[f"{kind}: already there"] += 1
            return
        made = datetime.fromtimestamp(source.stat().st_mtime, UTC).isoformat(timespec="seconds")
        whole = {
            **record,
            "at": made,
            "imported": {"by": "import_rig.py", "of": str(source.relative_to(self.rig))},
        }
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(whole, indent=1, ensure_ascii=False) + "\n")
        self.told[f"{kind}: laid"] += 1

    def read(self, item: str, arm: str) -> Path | None:
        """Give the folder of the session the rig's readers read of a change by an arm."""
        capped = None
        for name in RIG_ARM[arm]:
            under, _, rig_arm = name.rpartition(":")
            for count in "1234":
                run = self.rig / (under or SETS[item[0]]) / "runs" / f"{item}-{rig_arm}-{count}"
                score, metrics = run / "score.json", run / "metrics.json"
                if not (score.exists() and metrics.exists() and (run / "change.patch").exists()):
                    continue
                if not json.loads(score.read_text()).get("solved"):
                    continue
                if json.loads(metrics.read_text()).get("stopped_by"):
                    capped = capped or run
                    continue
                return run
        return capped

    def piece(self, item: str, arm: str, run: Path) -> None:
        """Lay a session as its arm's piece of the change: what it counted, said and changed."""
        declared = self.arms[arm]
        model = self.models[declared["model"]]
        metrics = json.loads((run / "metrics.json").read_text())
        turns: list[dict[str, Any]] = [
            {
                "input": turn.get("input") or 0,
                "output": turn.get("output") or 0,
                "cache_read": turn.get("cacheRead") or 0,
                "cache_write": turn.get("cacheWrite") or 0,
                "usd": turn.get("usd") or 0.0,
                "ms": turn.get("ms") or 0,
                "stop": turn.get("stop") or "",
            }
            for turn in metrics.get("per_turn") or []
        ]
        used = metrics.get("tokens") or {}
        tools = metrics.get("tools") or {}
        errors = metrics.get("tool_errors") or 0
        final = run / "final.txt"
        record = {
            "schema": "trial.piece/1",
            "item": item,
            "arm": arm,
            "repeat": 1,
            "model": declared["model"],
            "maker": model["maker"],
            "effort": declared["effort"],
            "way": "session",
            "from": None,
            "given": {"caps": metrics.get("caps")},
            # Made by the rig from the change's parent, not by this lane's `prepare`.
            "tree_as_made": "the rig's own",
            "events": None,
            "exit": metrics.get("exit"),
            "asked": [model["id"]],
            "usage": {
                "input": used.get("input") or 0,
                "output": used.get("output") or 0,
                "cache_read": used.get("cacheRead") or 0,
                "cache_write": used.get("cacheWrite") or 0,
                "reasoning": sum(turn.get("reasoning") or 0 for turn in metrics["per_turn"]),
            },
            "usd": metrics.get("usd") or 0.0,
            "usd_said": metrics.get("usd") or 0.0,
            "model_seconds": round(sum(turn["ms"] for turn in turns) / 1000, 2),
            "wall_seconds": metrics.get("wall_seconds") or 0.0,
            "turns": metrics.get("turns") or 0,
            "per_turn": turns,
            "tools": tools,
            "tool_calls_a_turn": round(sum(tools.values()) / max(metrics.get("turns") or 0, 1), 2),
            "tool_errors": errors if isinstance(errors, int) else len(errors),
            "shell": _shell(run / "events.jsonl"),
            "text": final.read_text(errors="replace") if final.exists() else "",
            "capped": metrics.get("stopped_by"),
            "patch": (run / "change.patch").read_text(errors="replace"),
        }
        self.lay("piece", self.records / "pieces" / item / arm / "1.json", record, run)

    def score(self, item: str, arm: str, run: Path) -> None:
        """Lay the rig's score of a session as the reading of the change's own tests."""
        got = json.loads((run / "score.json").read_text())
        compiled = got.get("compiled") is True
        record = {
            "schema": "trial.tests-reading/1",
            "measure": TESTS,
            "item": item,
            "arm": arm,
            "repeat": 1,
            "capped": json.loads((run / "metrics.json").read_text()).get("stopped_by"),
            "usd": 0.0,
            "compiled": compiled,
            "own_tests": got.get("own_tests") or 0,
            "own_passed": got.get("own_passed") or 0,
            "own_missed": got.get("own_missed") or [],
            "rest_tests": got.get("rest_tests") or 0,
            "rest_broken": got.get("rest_broken") or [],
            "solved": got.get("solved") is True,
            "broke_nothing": compiled and not got.get("rest_broken"),
            "seconds": round(sum(log.get("seconds") or 0 for log in got.get("logs") or []), 1),
        }
        at = self.records / "readings" / TESTS / item / f"{arm}.1.json"
        self.lay("score", at, record, run / "score.json")

    def sessions(self) -> None:
        """Lay each arm's session of each change, and its score."""
        for item in self.items:
            for arm in RIG_ARM:
                run = self.read(item, arm)
                if arm not in self.arms or run is None:
                    self.told["left: no session of an arm passed a change, or no such arm"] += 1
                    continue
                self.piece(item, arm, run)
                self.score(item, arm, run)

    def panels(self) -> None:
        """Lay each reader's marks and ranking of a change's patches, read side by side."""
        for path in sorted((self.rig / "lane1e" / "panel-opus").glob("*.json")):
            item, reader = path.name.removesuffix(".json").split(".")
            got = json.loads(path.read_text())
            if item not in self.items or reader not in self.models:
                self.told[
                    "left: a reading of a change or by a reader the lane doesn't declare"
                ] += 1
                continue
            if got.get("error") or not got.get("marks"):
                self.told["left: a reading with no marks"] += 1
                continue
            letters = {
                letter: READ_AS[name] for letter, name in got["letters"].items() if name in READ_AS
            }
            if set(letters.values()) != set(READ_AS.values()):
                self.told["left: a reading that lacks one of the lane's patches"] += 1
                continue
            marks = {
                key: held
                for key, held in got["marks"].items()
                if key in letters or key not in got["letters"]
            }
            marks["rank"] = [letter for letter in marks.get("rank") or [] if letter in letters]
            record = {
                "schema": "trial.panel-reading/1",
                "measure": PANEL,
                "item": item,
                "group": GROUP,
                "repeat": 1,
                "reader": reader,
                "reader_maker": self.models[reader]["maker"],
                "take": 1,
                "letters": letters,
                "marks": marks,
                "asked": [self.models[reader]["id"]],
                "usage": dict.fromkeys(
                    ("input", "output", "cache_read", "cache_write", "reasoning"), 0
                ),
                "usd": got.get("usd") or 0.0,
                "model_seconds": 0.0,
                "first_token_seconds": None,
                "tries": 1,
            }
            at = self.records / "readings" / PANEL / item / f"{GROUP}.1.{reader}.1.json"
            self.lay("panel", at, record, path)


def _shell(events: Path) -> list[str]:
    """Give the shell commands a session ran, from the stream of events the rig kept."""
    if not events.exists():
        return []
    commands = []
    for line in events.read_text(errors="replace").splitlines():
        if '"tool_execution_start"' not in line:
            continue
        try:
            event = json.loads(line)
        except json.JSONDecodeError:
            continue
        command = (event.get("args") or {}).get("command")
        if event.get("toolName") == "bash" and isinstance(command, str) and command:
            commands.append(command[:COMMAND_CHARS])
    return commands


def main() -> int:
    """Bring in the rig named, and say what was laid and what was left."""
    if len(sys.argv) != 2 or not (Path(sys.argv[1]) / "lane1e").is_dir():  # noqa: PLR2004 the program and the rig's folder
        print(__doc__)
        return USAGE
    if not (HERE / "records").is_dir():
        print("\u2715 The lane isn't laid on this machine yet: run lay_code.py first.")
        return USAGE
    lane = Lane(Path(sys.argv[1]).resolve())
    lane.sessions()
    lane.panels()
    for line, count in sorted(lane.told.items()):
        print(f"{count:6}  {line}")
    print("\nNow run `trial adopt` over this folder, then `trial status`.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
