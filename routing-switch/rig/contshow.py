#!/usr/bin/env python3
"""Tabulate the continuations: a task begun by one model, stopped after K calls, finished by another.

  contshow.py            a markdown table, one row a continuation, with the solo runs of the same
                         task beside it (the routing round's own runs, same task, same scoring)

Dollars are at the brief's prices, from the token counts of each call.
"""
import json
import re
import statistics
from pathlib import Path

S = Path("/world/node/cache/pi/agentic-harness.pi/quest-workspace/QEST-20261217-Z01P8D")
NW = Path("/world/node/cache/pi/agentic-harness.pi/quest-workspace/QEST-20261215-NW0KRT")
SHORT = {"claude-fable-5-2": "Fable", "claude-opus-5-5": "Opus", "claude-sonnet-5-5": "Sonnet 5.5",
         "claude-haiku-5-5": "Haiku", "gpt-6.3-astra": "Astra"}
ARM = {"Opus": "opus", "Astra": "astra", "Fable": "fable"}


def solo(task, model):
    """The solo runs of this task by this model at high effort: turns and dollars, as the lead's rig counted."""
    arm = ARM.get(model)
    if not arm:
        return "none run"
    found = []
    for root in ("out", "outx"):
        for run in sorted((NW / root / "runs").glob(f"{task}-{arm}-[0-9]*")):
            try:
                metrics = json.loads((run / "metrics.json").read_text())
                score = json.loads((run / "score.json").read_text())
            except (OSError, ValueError):
                continue
            found.append((metrics["turns"], metrics["usd"], score.get("solved")))
    if not found:
        return "none run"
    turns = statistics.median(t for t, _, _ in found)
    usd = statistics.median(u for _, u, _ in found)
    solved = sum(1 for _, _, s in found if s)
    return f"{turns:.0f} calls, {usd:.2f}, solved {solved}/{len(found)}"


def paths(call):
    """The files a call touched, as far as its arguments name them."""
    seen = set()
    for arg in call.get("tool_args") or []:
        seen.update(re.findall(r"[\w./-]+\.(?:ts|tsx|js|json|md|nix|sh|py|rs|toml)\b", arg))
    return seen


def main():
    print("| Run | Task | From, calls | To, calls | Solved | Own tests | Others broken | Cost before / after | "
          "First call after: read / wrote, cost, did | Errors after | Files touched again | Solo, to-model | Solo, from-model |")
    print("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for folder in sorted((S / "cont").iterdir()):
        if not (folder / "record.json").exists():
            continue
        record = json.loads((folder / "record.json").read_text())
        score = json.loads((folder / "score.json").read_text()) if (folder / "score.json").exists() else {}
        calls = [json.loads(line) for line in (folder / "calls.jsonl").open()]
        a = [c for c in calls if c["tag"] == "A" and c["stop"] not in ("error", "aborted")]
        b = [c for c in calls if c["tag"] == "B"]
        b_good = [c for c in b if c["stop"] not in ("error", "aborted")]
        faults = [c for c in b if c["stop"] == "error"]
        first = b_good[0] if b_good else None
        seen_a = set().union(*(paths(c) for c in a)) if a else set()
        again = set().union(*(paths(c) for c in b_good if "read" in c["tools"] or "bash" in c["tools"])) & seen_a \
            if b_good else set()
        from_model = SHORT[record["A"].split("/")[1]]
        to_model = SHORT[record["B"].split("/")[1]]
        did = (f"{first['cacheRead']:,} / {first['cacheWrite']:,}, {first['usd']:.2f}, "
               f"{'+'.join(first['tools']) or 'answered'}") if first else "no call"
        tool_errors = record.get("tool_errors") or {}
        print(f"| {record['name']} | {record['task']} | {from_model}, {len(a)} | {to_model}, {len(b_good)} | "
              f"{'yes' if score.get('solved') else 'NO'} | {score.get('own_passed')}/{score.get('own_tests')} | "
              f"{len(score.get('rest_broken') or [])} | {sum(c['usd'] for c in a):.2f} / {sum(c['usd'] for c in b_good):.2f} | "
              f"{did} | {len(faults)} failed calls, {tool_errors.get('B', 0)} tool errors | {len(again)} of {len(seen_a)} | "
              f"{solo(record['task'], to_model)} | {solo(record['task'], from_model)} |")


if __name__ == "__main__":
    main()
