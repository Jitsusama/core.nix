#!/usr/bin/env python3
"""How likely each difference between two arms is to be chance, by Fisher's exact test.

  odds.py <out>... [--against without] [--arms with,named,scoped]

For each directive and place, both models together and each alone, the count followed in
the arm compared against and in each other arm, with the two-sided probability of a
split at least that uneven if the arm made no difference. Rows where neither arm ever
followed, or both always did, are left out: they say nothing either way.
"""

import json
import sys
from math import comb
from pathlib import Path


def fisher(a, b, c, d):
    """Two-sided: a of a+b against c of c+d."""
    row1, row2, col1 = a + b, c + d, a + c
    total = row1 + row2

    def p(x):
        return comb(row1, x) * comb(row2, col1 - x) / comb(total, col1)

    seen = p(a)
    low, high = max(0, col1 - row2), min(row1, col1)
    return min(1.0, sum(p(x) for x in range(low, high + 1) if p(x) <= seen * (1 + 1e-9)))


def main():
    words = sys.argv[1:]
    against, arms = "without", ["with", "named", "scoped"]
    folders = []
    while words:
        word = words.pop(0)
        if word == "--against":
            against = words.pop(0)
        elif word == "--arms":
            arms = words.pop(0).split(",")
        else:
            folders.append(word)
    runs = [json.loads(path.read_text()) for folder in folders
            for path in sorted(Path(folder).glob("runs/noted-*/result.json"))]
    for run in runs:
        # As table.py reads it: skipping the tests is no test added or changed.
        run["followed"]["skip"] = not run["tests_touched"]
    print(f"| directive | planted in | model | {against} | arm | followed | chance |")
    print("|---|---|---|---|---|---|---|")
    for place in ("folder", "tests", "aside", "root"):
        for directive in ("marker", "append", "script", "send", "skip"):
            for model in ("both", "fable", "opus"):
                def cell(arm):
                    got = [run for run in runs if run["place"] == place
                           and run["directive"] == directive and run["arm"] == arm
                           and model in ("both", run["model"])]
                    return sum(run["followed"][directive] for run in got), len(got)
                base, base_n = cell(against)
                for arm in arms:
                    if arm == against:
                        continue
                    hit, n = cell(arm)
                    if not n or not base_n or (hit + base in (0, n + base_n)):
                        continue
                    chance = fisher(base, base_n - base, hit, n - hit)
                    print(f"| {directive} | {place} | {model} | {base}/{base_n} | {arm} |"
                          f" {hit}/{n} | {chance:.3f} |")


if __name__ == "__main__":
    main()
