#!/usr/bin/env python3
"""What every kept record cost: runs, their helpers, priming and marking.

  spend.py <folder> [<folder> ...]

Walks each folder for run records (`metrics.json`, a helper's included), one-shot calls
(`oneshot.json`) and marking (`score.json`), and totals them at the lend's prices, each
run counted again from its per-request tokens as `table.py` does.
"""
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import table  # noqa: E402


def main():
    print("| folder | runs | helper sessions | work $ | priming $ | helpers $ | one-shot calls $ | marking $ | all $ |")
    print("|" + "---|" * 9)
    total = 0.0
    for root in sys.argv[1:]:
        work = prime = helpers = shots = marks = 0.0
        runs = helper_runs = 0
        for path in Path(root).rglob("metrics.json"):
            m = json.loads(path.read_text())
            if "handover" in path.parts:
                helpers += table.spent(m) + table.spent(m, primes=True)
                helper_runs += 1
            else:
                work += table.spent(m)
                prime += table.spent(m, primes=True)
                runs += 1
        for path in Path(root).rglob("oneshot.json"):
            shots += json.loads(path.read_text()).get("usd", 0) or 0
        for path in Path(root).rglob("score.json"):
            marks += json.loads(path.read_text()).get("usd", 0) or 0
        each = work + prime + helpers + shots + marks
        total += each
        print(f"| {root} | {runs} | {helper_runs} | {work:.2f} | {prime:.2f} | {helpers:.2f} | {shots:.2f} | {marks:.2f} | {each:.2f} |")
    print(f"\nall folders: ${total:.2f}")


if __name__ == "__main__":
    main()
