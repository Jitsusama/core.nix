#!/usr/bin/env python3
"""The table of a part whose runs redo a merged change in a fresh tree (run.py).

  redo_table.py <out> [--runs]

For each model and effort: runs, solved (the merge's own checks pass and
nothing else is broken), own checks passed of own checks, runs that broke
another check, model minutes (the sum of each turn's own duration), lend
dollars recomputed from the run's token counts, turns, runs a cap stopped.
"""
import json, statistics, sys
from collections import defaultdict
from pathlib import Path

PRICE = {  # dollars a million tokens: fresh input, output, cache read, cache write
    "astra": (6.56, 32.80, 0.328, 8.20),
    "fable": (6.72, 33.60, 0.168, 8.40),
    "neon": (3.00, 15.00, 0.15, 0.15),
    "opus": (3.36, 16.80, 0.168, 4.20),
    "sonnet": (1.26, 6.30, 0.063, 1.575),
    "haiku": (0.084, 0.42, 0.008, 0.105),
}


def model_of(arm):
    return next(m for m in PRICE if arm.startswith(m))


def effort_of(arm):
    return "medium" if arm.endswith("M") else "high"


def lend(arm, tokens):
    i, o, r, w = PRICE[model_of(arm)]
    return (tokens.get("input", 0) * i + tokens.get("output", 0) * o
            + tokens.get("cacheRead", 0) * r + tokens.get("cacheWrite", 0) * w) / 1e6


def main():
    out = Path(sys.argv[1])
    rows = defaultdict(list)
    for run in sorted((out / "runs").iterdir()):
        metrics, score = run / "metrics.json", run / "score.json"
        if not metrics.exists() or not score.exists():
            continue
        m, s = json.loads(metrics.read_text()), json.loads(score.read_text())
        row = {
            "run": run.name, "task": m["task"],
            "solved": bool(s.get("solved")),
            "own": s.get("own_tests", 0), "own_passed": s.get("own_passed", 0),
            "broke": len(s.get("rest_broken", [])),
            "compiled": bool(s.get("compiled")),
            "minutes": sum(t.get("ms", 0) for t in m.get("per_turn", [])) / 60000,
            "usd": lend(m["arm"], m.get("tokens", {})),
            "turns": m.get("turns", 0), "capped": m.get("stopped_by"),
            "commits": len(m.get("commits", [])), "uncommitted": len(m.get("left_uncommitted", [])),
        }
        rows[(model_of(m["arm"]), effort_of(m["arm"]))].append(row)
        if "--runs" in sys.argv:
            print(json.dumps(row))
    print("| model | effort | runs | solved | own checks passed | runs breaking another check | model min (mean) | model min (median) | $ a run | turns | capped | $ total |")
    print("|---|---|---|---|---|---|---|---|---|---|---|---|")
    for (model, effort), runs in sorted(rows.items(), key=lambda kv: (kv[0][1], ["fable", "opus", "astra", "neon", "sonnet", "haiku"].index(kv[0][0]))):
        mins = [r["minutes"] for r in runs]
        usd = [r["usd"] for r in runs]
        print(f"| {model} | {effort} | {len(runs)} | {sum(r['solved'] for r in runs)} | "
              f"{sum(r['own_passed'] for r in runs)} of {sum(r['own'] for r in runs)} | {sum(1 for r in runs if r['broke'])} | "
              f"{statistics.mean(mins):.1f} | {statistics.median(mins):.1f} | {statistics.mean(usd):.2f} | "
              f"{statistics.mean(r['turns'] for r in runs):.0f} | {sum(1 for r in runs if r['capped'])} | {sum(usd):.2f} |")


if __name__ == "__main__":
    main()
