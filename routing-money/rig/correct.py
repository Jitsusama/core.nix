#!/usr/bin/env python3
"""Correct the dollar shares by kind for what the outside readers say of the same runs.

The check runs were drawn two ways: 75 with every run alike (they correct shares of runs)
and 300 with a run's chance in proportion to its dollars (each stands for the same dollars,
so they correct shares of dollars). The reference kind of a checked run is what two of the
three readers (Haiku, Kimi, Grok) agree on; where all three differ, Kimi's. The corrected
share of kind k is the sum over Haiku's kinds j of Haiku's share of j on every run times
the share of checked runs Haiku called j that the reference calls k. Counts only.
"""
import json
import os
import sqlite3
import sys
from collections import Counter, defaultdict

HOME = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(HOME, "rig"))
from agree import ROW, labels  # noqa: E402
from analyze import KINDS, SAYS, table  # noqa: E402


def main():
    L = {r: labels(r) for r in ("haiku", "kimi", "grok")}
    db = sqlite3.connect(os.path.join(HOME, "db/week.db"))
    cost = dict(db.execute("select run, cost from runs"))
    total = sum(cost.values())
    uni = open(os.path.join(HOME, "db/sample-uniform.txt")).read().split()
    dol = open(os.path.join(HOME, "db/sample-dollar.txt")).read().split() + \
        open(os.path.join(HOME, "db/sample-dollar2.txt")).read().split()

    def ref(k):
        votes = Counter(L[r][k]["kind"] for r in L if k in L[r])
        kind, n = votes.most_common(1)[0]
        return kind if n >= 2 else L["kimi"].get(k, L["haiku"][k])["kind"]

    out = []
    for name, keys, weight in (("runs (75 drawn alike)", uni, None), ("dollars (300 drawn by dollars)", dol, cost)):
        keys = [k for k in keys if all(k in L[r] for r in L)]
        n = len(keys)
        pair = {}
        for a, b in (("haiku", "kimi"), ("haiku", "grok"), ("kimi", "grok")):
            pair[(a, b)] = (sum(L[a][k]["kind"] == L[b][k]["kind"] for k in keys) / n,
                            sum(ROW[L[a][k]["kind"]] == ROW[L[b][k]["kind"]] for k in keys) / n)
        three = sum(len({L[r][k]["kind"] for r in L}) == 1 for k in keys) / n
        two = sum(len({L[r][k]["kind"] for r in L}) <= 2 for k in keys) / n
        hr = sum(L["haiku"][k]["kind"] == ref(k) for k in keys) / n
        hrow = sum(ROW[L["haiku"][k]["kind"]] == ROW[ref(k)] for k in keys) / n
        out.append(f"## Agreement on {name}, n = {n}\n")
        out.append(table(["Readers", "Same kind", "Same row of the trial's table"],
                         [[f"{a} and {b}", f"{s:.0%}", f"{r:.0%}"] for (a, b), (s, r) in pair.items()]
                         + [["all three", f"{three:.0%}", ""], ["at least two", f"{two:.0%}", ""],
                            ["Haiku and the reference", f"{hr:.0%}", f"{hrow:.0%}"]]))
        # shares
        if weight is None:
            allshare = Counter()
            for k, v in L["haiku"].items():
                if k in cost:
                    allshare[v["kind"]] += 1
            tot = sum(allshare.values())
        else:
            allshare = Counter()
            for k, v in L["haiku"].items():
                if k in cost:
                    allshare[v["kind"]] += cost[k]
            tot = sum(allshare.values())
        conf = defaultdict(Counter)
        for k in keys:
            conf[L["haiku"][k]["kind"]][ref(k)] += 1
        corrected = Counter()
        for j in KINDS:
            share = allshare[j] / tot
            if sum(conf[j].values()) == 0:
                corrected[j] += share
                continue
            for k2, c in conf[j].items():
                corrected[k2] += share * c / sum(conf[j].values())
        rows = []
        for k in sorted(KINDS, key=lambda k: -allshare[k]):
            s = {r: sum(L[r][x]["kind"] == k for x in keys) / n for r in L}
            refs = sum(ref(x) == k for x in keys) / n
            rows.append([SAYS[k], f"{allshare[k]/tot:.1%}", f"{s['haiku']:.0%}", f"{s['kimi']:.0%}", f"{s['grok']:.0%}",
                         f"{refs:.0%}", f"{corrected[k]:.1%}",
                         (f"{corrected[k]*total:,.0f}" if weight else "")])
        out.append(table(["Kind", "Haiku, every run", "Haiku, checked", "Kimi, checked", "Grok, checked", "Reference, checked",
                          "Corrected share", "Corrected $ now" if weight else ""], rows))
        rowshare = Counter()
        rowall = Counter()
        for k in KINDS:
            rowshare[ROW[k]] += corrected[k]
            rowall[ROW[k]] += allshare[k] / tot
        out.append(table(["Trial's row", "Haiku, every run", "Corrected"],
                         [[r, f"{rowall[r]:.1%}", f"{v:.1%}"] for r, v in rowshare.most_common()]))
        if weight:
            json.dump({k: corrected[k] for k in KINDS}, open(os.path.join(HOME, "out/corrected-dollar-shares.json"), "w"))
    text = "\n".join(out)
    open(os.path.join(HOME, "out/tables/agreement.md"), "w").write(text)
    print(text)


if __name__ == "__main__":
    main()
