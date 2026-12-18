#!/usr/bin/env python3
"""What the measurement spent, by part, from the records each part kept.

  spent.py            prints the table (tables/spent.md is this output)
"""
import glob
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import HOME  # noqa: E402


def lines(path):
    usd = n = 0
    for line in open(path):
        r = json.loads(line)
        usd += r.get("usd") or 0
        n += 1
    return n, usd


def main():
    rows = []
    for p in sorted(glob.glob(os.path.join(HOME, "out/ans/*.jsonl"))):
        n, usd = lines(p)
        if n:
            rows.append((f"naming, {os.path.basename(p)[:-6]}", n, usd))
    got = [json.load(open(p)) for p in glob.glob(os.path.join(HOME, "c/*/summary.json"))]
    rows.append(("summaries for the continuations (Opus)", len(got), sum(g.get("usd") or 0 for g in got)))
    for arm, says in (("old", "continuations left on Opus 5.5"), ("new", "continuations moved to Fable 5.2")):
        got = [json.load(open(p)) for p in glob.glob(os.path.join(HOME, f"c/*/{arm}/record.json"))]
        rows.append((says, len(got), sum(g.get("usd") or 0 for g in got)))
    got = [json.load(open(p)) for p in glob.glob(os.path.join(HOME, "c/*/verdict-*.json"))]
    rows.append(("blind readers (Kimi, Grok)", len(got), sum(g.get("usd") or 0 for g in got)))
    # What kept no record of its own cost, noted by hand as it ran.
    for r in json.load(open(os.path.join(HOME, "out/trials.json"))):
        rows.append((r["part"], r["n"], r["usd"]))
    print("| Part | Requests or runs | $ |")
    print("|---|---|---|")
    for name, n, usd in rows:
        print(f"| {name} | {n} | {usd:.2f} |")
    print(f"| all | | {sum(r[2] for r in rows):.2f} |")


if __name__ == "__main__":
    main()
