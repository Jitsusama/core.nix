#!/usr/bin/env python3
"""The arms the main table leaves out: effort changes, compaction, timing.

  extras.py [--hour]

Effort arms    for each change of level, the first call after it: how much of the prompt was read
               from cache and how much written (a rewrite shows as a large write).
Compaction     what the compaction itself cost, the context before and after, then five prompts
               staying and five on each other model from the same compacted session.
Timing         the first call on return after 50 and 70 minutes away, the first call after a
               live session sat idle 70 minutes, and the first calls of a session resumed after
               71 minutes with nothing alive (stay, and switch).
"""
import json
import sys
from pathlib import Path

S = Path("/world/node/cache/pi/agentic-harness.pi/quest-workspace/QEST-20261217-Z01P8D")
HOUR = "--hour" in sys.argv
PRICES = {
    "claude-fable-5-2": (6.72, 33.6, 0.168, 8.4),
    "claude-opus-5-5": (3.36, 16.8, 0.168, 4.2),
    "claude-sonnet-5-5": (1.26, 6.3, 0.063, 1.575),
    "claude-haiku-5-5": (0.084, 0.42, 0.008, 0.105),
    "gpt-6.3-astra": (6.56, 32.8, 0.328, 8.2),
}
SHORT = {"claude-fable-5-2": "Fable", "claude-opus-5-5": "Opus", "claude-sonnet-5-5": "Sonnet",
         "claude-haiku-5-5": "Haiku", "gpt-6.3-astra": "Astra"}


def cost(row):
    return row["usd_hour"] if HOUR else row["usd"]


def write_price(model):
    fresh, _, _, write = PRICES[model]
    return 2 * fresh if HOUR and model.startswith("claude") else write


def cold(row):
    _, _, read, _ = PRICES[row["model"]]
    return cost(row) + row["cacheRead"] * (write_price(row["model"]) - read) / 1e6


def warm(row):
    _, out, read, _ = PRICES[row["model"]]
    return (row["prompt_tokens"] * read + row["output"] * out) / 1e6


def load(name):
    run = S / "runs" / name
    if not (run / "steps.jsonl").exists():
        return None, None
    steps = [json.loads(line) for line in (run / "steps.jsonl").open()]
    if not any(step["do"] == "done" for step in steps):
        return None, None
    return [json.loads(line) for line in (run / "calls.jsonl").open()], steps


def line(row):
    return (f"{SHORT[row['model']]:>6} prompt {row['prompt_tokens']:>7} read {row['cacheRead']:>7} "
            f"write {row['cacheWrite']:>7} fresh {row['input']:>6} out {row['output']:>5} ${cost(row):.4f}")


def effort():
    print("## Effort changes (first call after each change of level)")
    for name in ("f40-effort", "f150-effort", "f300-effort", "o150-effort", "f150-astra-effort"):
        rows, _ = load(name)
        if not rows:
            continue
        rows = [r for r in rows if r["stop"] not in ("error", "aborted")]
        print(f"{name}:")
        before = None
        for tag in ("high0", "medium", "high1"):
            these = [r for r in rows if r["tag"] == tag]
            if not these:
                continue
            total = sum(map(cost, these))
            first = these[0]
            kept = "" if before is None else f"  (prompt before the change {before['prompt_tokens'] + before['output']})"
            print(f"  {tag:>6}: {len(these)} calls ${total:.3f}; first {line(first)}{kept}")
            before = these[-1]


def compaction():
    print("## Compaction, then stay or switch")
    for size in ("150", "300"):
        rows, steps = load(f"f{size}-compact")
        if not rows:
            continue
        step = next((s for s in steps if s["do"] == "compact"), {})
        data = step.get("data") or {}
        usage = data.get("usage") or {}
        details = data.get("details") or {}
        fresh, out, read, _ = PRICES["claude-fable-5-2"]
        bill = (usage.get("input", 0) * fresh + usage.get("output", 0) * out + usage.get("cacheRead", 0) * read) / 1e6
        print(f"f{size}-compact: {data.get('tokensBefore'):,} tokens to {data.get('estimatedTokensAfter'):,}; the summary read "
              f"{usage.get('cacheRead', 0):,} from cache, took {usage.get('input', 0):,} fresh and wrote "
              f"{usage.get('output', 0):,} out, ${bill:.3f}; written {details.get('written')} by the "
              f"{details.get('summariser')} summariser in {step.get('seconds')} s")
        for tag in sorted({r["tag"] for r in rows}):
            these = [r for r in rows if r["tag"] == tag and r["stop"] not in ("error", "aborted")]
            if these:
                print(f"  {tag:>20}: {len(these)} calls ${sum(map(cost, these)):.3f}; first {line(these[0])}")
        for to in ("opus", "astra", "sonnet"):
            rows, _ = load(f"f{size}-cb-{to}")
            if not rows:
                continue
            these = [r for r in rows if r["stop"] not in ("error", "aborted")]
            first = these[0]
            total = sum(map(cost, these))
            print(f"  {'then ' + to:>20}: {len(these)} calls ${total:.3f} (cold ${total - cost(first) + cold(first):.3f}); "
                  f"first {line(first)}; first cold ${cold(first):.3f}, one-time ${cold(first) - warm(first):.3f}")


def timing():
    print("## Timing")
    for name in ("tm1-back50", "tm2-back70", "tm3-idle-live", "tm4-idle-dead-prep", "tm4-cold-stay",
                 "tm4-cold-opus", "tm4-cold-astra"):
        rows, steps = load(name)
        if not rows:
            continue
        print(f"{name}:")
        last = None
        for row in rows:
            if row["stop"] in ("error", "aborted"):
                print(f"  {row['tag']:>12}: failed {str(row.get('error'))[:120]}")
                continue
            if row["tag"] != last:
                print(f"  {row['tag']:>12}: first {line(row)}  cold ${cold(row):.3f}")
                last = row["tag"]


if __name__ == "__main__":
    print(f"prices: {'one-hour write rate' if HOUR else 'the brief'}")
    effort()
    compaction()
    timing()
