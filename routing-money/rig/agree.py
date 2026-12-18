#!/usr/bin/env python3
"""How far the cheap readers agree with the outside readers (Kimi, Grok) on the 150 runs.

Prints, for each pair of readers, the share of runs and the share of dollars on which they
give the same kind, over the uniform half, the dollar-drawn half and both; then the kinds
each cheap reader gives against what both outside readers agree on. Counts only.
"""
import json
import os
import sqlite3
import sys
from collections import Counter, defaultdict

HOME = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
# The trial's rows: which kinds share a best model. Agreement on the row is what the price needs.
ROW = {"BUILD": "fable", "PLAN": "fable", "REVIEW": "fable", "EXPERIMENT": "fable",
       "CAUSE": "astra", "CODEQ": "astra", "PRODQ": "astra", "LEAD": "astra",
       "CONFIG": "opus-medium", "SCREEN": "opus-medium", "REPORT": "opus-high",
       "LIST": "fable-medium", "WATCH": "watch", "TALK": "talk"}


def labels(reader):
    p = os.path.join(HOME, "out/labels", f"{reader}.jsonl")
    out = {}
    if os.path.exists(p):
        for line in open(p):
            r = json.loads(line)
            if r["kind"]:
                out[r["key"]] = r
    return out


def main():
    readers = sys.argv[1:] or ["haiku", "sonnet", "kimi", "grok"]
    L = {r: labels(r) for r in readers}
    db = sqlite3.connect(os.path.join(HOME, "db/week.db"))
    cost = dict(db.execute("select run, cost from runs"))
    uni = open(os.path.join(HOME, "db/sample-uniform.txt")).read().split()
    dol = open(os.path.join(HOME, "db/sample-dollar.txt")).read().split()
    for name, keys in (("uniform 75", uni), ("dollar-drawn 75", dol), ("all 150", uni + dol)):
        print(f"\n== {name} ==")
        for i, a in enumerate(readers):
            for b in readers[i + 1:]:
                both = [k for k in keys if k in L[a] and k in L[b]]
                if not both:
                    continue
                same = sum(L[a][k]["kind"] == L[b][k]["kind"] for k in both)
                row = sum(ROW[L[a][k]["kind"]] == ROW[L[b][k]["kind"]] for k in both)
                loose = sum(L[a][k]["kind"] in (L[b][k]["kind"], L[b][k]["second"])
                            or L[b][k]["kind"] in (L[a][k]["kind"], L[a][k]["second"]) for k in both)
                print(f"{a:7} {b:7} n={len(both):3}  same kind {same/len(both):.0%}  same row {row/len(both):.0%}  first or second {loose/len(both):.0%}")
    if "kimi" in L and "grok" in L:
        keys = [k for k in uni + dol if k in L["kimi"] and k in L["grok"]]
        agreed = [k for k in keys if L["kimi"][k]["kind"] == L["grok"][k]["kind"]]
        print(f"\nKimi and Grok give one kind on {len(agreed)} of {len(keys)}")
        for r in readers:
            if r in ("kimi", "grok"):
                continue
            have = [k for k in agreed if k in L[r]]
            ok = sum(L[r][k]["kind"] == L["kimi"][k]["kind"] for k in have)
            okrow = sum(ROW[L[r][k]["kind"]] == ROW[L["kimi"][k]["kind"]] for k in have)
            print(f"  {r}: same kind as both on {ok} of {len(have)} ({ok/max(1,len(have)):.0%}), same row {okrow/max(1,len(have)):.0%}")
            conf = Counter((L["kimi"][k]["kind"], L[r][k]["kind"]) for k in have if L[r][k]["kind"] != L["kimi"][k]["kind"])
            print("    differs (outside -> reader):", ", ".join(f"{a}->{b} x{n}" for (a, b), n in conf.most_common(12)))
    for r in readers:
        print(r, dict(Counter(v["kind"] for v in L[r].values()).most_common()))


if __name__ == "__main__":
    main()
