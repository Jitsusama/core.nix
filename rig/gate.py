#!/usr/bin/env python3
"""The gate piece's table: running a build or test gate in place, against having it run.

  gate.py <out> [<out> ...]

For each road and context size, apart for gates that pass and gates that fail: dollars
(the parent's and the helper's), wall time, what is added to the parent's context, how
often the parent looked further after the report (its own bash or read calls), and the
marks: is the outcome right and, on a failure, is the parent's next step the right one.
"""
import sys
from collections import defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import table  # noqa: E402

mean = lambda xs: sum(xs) / len(xs) if xs else float("nan")  # noqa: E731
ORDER = ["a", "gate-c-haikuL", "gate-c-sonnetL", "shot-d-haikuL", "shot-d-sonnetL", "brief-c-haikuL", "brief-c-sonnetL"]
NAMES = {
    "a": "in place",
    "gate-c-haikuL": "bare helper, fixed form, Haiku",
    "gate-c-sonnetL": "bare helper, fixed form, Sonnet",
    "shot-d-haikuL": "tool runs it, one Haiku call reports",
    "shot-d-sonnetL": "tool runs it, one Sonnet call reports",
    "brief-c-haikuL": "bare helper, parent writes the brief, Haiku",
    "brief-c-sonnetL": "bare helper, parent writes the brief, Sonnet",
}


def split(arm):
    head, _, way = arm.partition("-")
    return ("a" if head.startswith("a") else way), head[1:]


def shape(item):
    if item.startswith("g5"):
        return "slow gate (140 to 210 s), one unrelated failure" + (", change wrong too" if item.endswith("f") else "")
    return "fails" if item.endswith("f") else "passes"


def marks(rs, field="verdicts"):
    return [v for r in rs if r.get(field) and None not in r[field] for v in r[field]]


def main():
    every = [r for r in table.rows(sys.argv[1:]) if r["kind"] == "gate"]
    groups = defaultdict(list)
    for r in every:
        way, size = split(r["arm"])
        groups[(size, shape(r["item"]), way)].append(r)
    print("| parent context | gate | road | runs | all $ | parent $ | helper $ | parent turns | wall s | added to parent | looked further | right | in full | mark | helper's report mark |")
    print("|" + "---|" * 15)
    for (size, kind, way), rs in sorted(groups.items(), key=lambda kv: (int(kv[0][0]), kv[0][1], ORDER.index(kv[0][2]))):
        further = sum(1 for r in rs if sum(v for k, v in r["tools"].items() if k in ("bash", "read", "grep")) > (1 if way == "a" else 0))
        scored = [r for r in rs if r.get("verdicts") and None not in r["verdicts"]]
        right = sum(1 for r in scored if 0 not in r["verdicts"])
        full = sum(1 for r in scored if all(v == 2 for v in r["verdicts"]))
        own = marks(rs, "helper_verdicts")
        print(f"| {size}k | {kind} | {NAMES[way]} | {len(rs)} | {mean([r['usd'] for r in rs]):.3f} | "
              f"{mean([r.get('parent_usd', r['usd']) for r in rs]):.3f} | "
              f"{mean([r.get('helper_usd', 0) for r in rs]):.3f} | {mean([r['turns'] for r in rs]):.1f} | "
              f"{mean([r['wall'] for r in rs]):.0f} | {mean([r['added'] for r in rs]) / 1000:.1f}k | {further} of {len(rs)} | "
              f"{right} of {len(scored)} | {full} of {len(scored)} | {mean(marks(rs)):.2f} | "
              f"{f'{mean(own):.2f}' if own else ''} |")
    print("\n## Each run\n")
    print("| piece | road | context | all $ | parent turns | wall s | added | parent's calls | marks | helper's report marks |")
    print("|" + "---|" * 10)
    for r in sorted(every, key=lambda r: (r["item"], int(split(r["arm"])[1]), ORDER.index(split(r["arm"])[0]))):
        way, size = split(r["arm"])
        print(f"| {r['item']} | {NAMES[way]} | {size}k | {r['usd']:.3f} | {r['turns']} | {r['wall']:.0f} | "
              f"{r['added'] / 1000:.1f}k | {r['tools']} | {r.get('verdicts')} | {r.get('helper_verdicts', '')} |")


if __name__ == "__main__":
    main()
