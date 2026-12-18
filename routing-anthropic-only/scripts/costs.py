#!/usr/bin/env python3
"""What a run of each lane costs each model, from the runs' own token counts at the relay's prices.

  costs.py            every lane
  costs.py part3      one lane

Two figures a run: with cache writes at 1.25 times fresh input (five-minute writes, which these
runs made: their records show no one-hour write) and at 2 times (one-hour writes, which a room's
live sessions now ask for). Then each arm's cost as a share of Opus at high and of Fable at high,
at the 2 times rate. Only runs that every listed arm shares an item with are counted, so an arm
that ran fewer items is not flattered.
"""
import json, statistics, sys
from collections import defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
FRESH = {"astra": (6.56, 32.80, 0.328, 8.20), "fable": (6.72, 33.60, 0.168, None),
         "opus": (3.36, 16.80, 0.168, None), "sonnet": (1.26, 6.30, 0.063, None),
         "haiku": (0.084, 0.42, 0.008, None), "neon": (3.00, 15.00, 0.15, 0.15)}
LANES = {"part3": "leading and deciding", "lane7": "finding a cause", "part2": "a question about code",
         "part1": "a question about production", "part4": "a configuration change"}
ORDER = ["astra", "astraM", "fable", "fableM", "opus", "opusM", "sonnet", "sonnetM", "haiku"]


def usd(arm, tokens, write_times):
    model = arm.rstrip("M")
    fresh, out, read, write = FRESH[model]
    if write is None:
        write = fresh * write_times
    return (tokens.get("input", 0) * fresh + tokens.get("output", 0) * out
            + tokens.get("cacheRead", 0) * read + tokens.get("cacheWrite", 0) * write) / 1e6


def lane(name):
    rows = defaultdict(lambda: defaultdict(list))  # arm -> item -> [(usd125, usd2, minutes, turns, capped)]
    for run in sorted((HERE / name / "out" / "runs").iterdir()):
        metrics = run / "metrics.json"
        if not metrics.exists():
            continue
        m = json.loads(metrics.read_text())
        arm = m.get("arm")
        if arm not in ORDER:
            continue
        item = m.get("item") or m.get("task") or run.name.rsplit("-", 2)[0]
        tokens = m.get("tokens", {})
        minutes = (m["model_seconds"] / 60 if "model_seconds" in m
                   else sum(t.get("ms", 0) for t in m.get("per_turn", [])) / 60000)
        rows[arm][item].append((usd(arm, tokens, 1.25), usd(arm, tokens, 2.0), minutes, m.get("turns", 0),
                                bool(m.get("stopped_by"))))
    if not rows:
        return
    items = set.intersection(*(set(by) for by in rows.values()))
    print(f"\n## {LANES[name]} ({name}): {len(items)} items every arm ran\n")
    print("| model | effort | runs | $ a run, writes at 1.25x | $ a run, writes at 2x | of Opus high | of Fable high | model min | turns | capped |")
    print("|---|---|---|---|---|---|---|---|---|---|")
    mean = {}
    for arm in ORDER:
        if arm not in rows:
            continue
        runs = [r for item in items for r in rows[arm][item]]
        mean[arm] = (statistics.mean(r[0] for r in runs), statistics.mean(r[1] for r in runs),
                     statistics.mean(r[2] for r in runs), statistics.mean(r[3] for r in runs),
                     sum(r[4] for r in runs), len(runs))
    for arm, (low, high, minutes, turns, capped, n) in mean.items():
        of_opus = f"{high / mean['opus'][1]:.0%}" if "opus" in mean else "-"
        of_fable = f"{high / mean['fable'][1]:.0%}" if "fable" in mean else "-"
        print(f"| {arm.rstrip('M')} | {'medium' if arm.endswith('M') else 'high'} | {n} | {low:.3f} | {high:.3f} "
              f"| {of_opus} | {of_fable} | {minutes:.1f} | {turns:.0f} | {capped} |")


if __name__ == "__main__":
    for name in sys.argv[1:] or LANES:
        if (HERE / name / "out" / "runs").exists():
            lane(name)
