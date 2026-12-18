#!/usr/bin/env python3
"""Price three shapes for the week's watching, from the replayed wakes.

  watchprice.py

(i) the watcher started on a cheaper model; (ii) the watcher kept on Fable and woken half as
often; (iii) a cheap sentinel that reads each wake and wakes the Fable cell only for an act.
Reads db/week.db, out/replay/labels.jsonl and out/replay/sentinel-*.jsonl; writes
out/tables/watch-shapes.md.
"""
import glob
import json
import os
import sqlite3
from collections import defaultdict

import sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from compare import load  # noqa: E402

HOME = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ACTS = ("WORK", "REACH")
GROUPS = {"UCG59E": "the watch cell that passes every nine minutes", "HBZALA": "the review cell's four-minute waiter",
          "4O4TZU": "the two cells that wait an hour on a change or a thread", "0OQCZD": "the two cells that wait an hour on a change or a thread"}
REST = "wakes inside build and other cells"
ORDER = list(dict.fromkeys(GROUPS.values())) + [REST]
# A model's price as a share of Fable's: output, new content (a write), context read again, written again.
SHARE = {"Opus": (0.5, 0.5, 1.0, 0.5), "Sonnet 5.5": (0.1875, 0.1875, 0.375, 0.1875), "Haiku 5.5": (0.0125, 0.0125, 0.0476, 0.0125)}
ARM = {"Opus": "opus-medium", "Sonnet 5.5": "sonnet-medium", "Haiku 5.5": "haiku-high"}


def table(head, rows):
    return "\n".join(["| " + " | ".join(head) + " |", "|" + "|".join(" --- " for _ in head) + "|"]
                     + ["| " + " | ".join(str(c) for c in r) + " |" for r in rows]) + "\n"


def money(x):
    return f"{x:,.0f}"


def pct(a, b):
    return f"{100 * a / b:.0f}%" if b else "-"


def main():
    db = sqlite3.connect(os.path.join(HOME, "db/week.db"))
    cells = json.load(open(os.path.join(HOME, "out/cells-private.json")))
    index = json.load(open(os.path.join(HOME, "db/session-index.json")))

    def group_of(run):
        return GROUPS.get(cells[index[run.split(".")[0]]]["tag"], REST)

    pop = defaultdict(lambda: defaultdict(float))
    cost = {}
    for run, c, co, cn, cr, cw, ctx, src in db.execute(
            """select r.run, r.cost, r.c_out, r.c_new, r.c_reread, r.c_rewrite, r.context_mean, k.source from runs r
               join kinds k on k.run = r.run where k.kind = 'WATCH' and r.model = 'claude-fable-5-2'"""):
        p = pop[group_of(run)]
        p["n"] += 1
        p["cost"] += c
        p["out"] += co
        p["new"] += cn
        p["reread"] += cr
        p["rewrite"] += cw
        p["ctx"] += ctx
        if src.startswith("auto:background work") or src == "cm:job-results":
            p["own"] += c
        cost[run] = c
    wakes = [k.strip() for k in open(os.path.join(HOME, "db/wakes.txt")) if k.strip()]
    real, arm, shown = defaultdict(list), defaultdict(lambda: defaultdict(list)), defaultdict(list)
    for (run, point, a), c in load().items():
        (real[run] if a in ("real", "rest") else arm[a][run]).append(c)
        if a == "real":
            shown[run].append(c)
    # Fable acts at a turn that was replayed: only there could another model be seen to act too.
    seen = {k: any(c in ACTS for c in shown[k]) for k in shown}
    acts = {k: any(c in ACTS for c in real[k]) for k in wakes}
    total = sum(p["cost"] for p in pop.values())
    out = ["# Three Shapes for the Week's Watching\n",
           f"The week of 10 to 16 December 2026: {sum(int(p['n']) for p in pop.values()):,} wakes of Fable cells labelled wait-and-watch, "
           f"${money(total)} as billed now. The shares come from the 200 replayed wakes, drawn by dollars, so a share of the drawn wakes "
           "is a share of dollars; a share of wakes by count weighs each drawn wake by one over its dollars.\n"]
    rows = []
    share_act = {}
    for g in ORDER:
        ks = [k for k in wakes if group_of(k) == g]
        a = sum(acts[k] for k in ks) / len(ks)
        by_count = sum(1 / cost[k] for k in ks if acts[k]) / sum(1 / cost[k] for k in ks)
        share_act[g] = a
        p = pop[g]
        rows.append([g, f"{int(p['n']):,}", money(p["cost"]), f"{p['cost'] / p['n']:.2f}", f"{p['ctx'] / p['n'] / 1000:.0f}k", len(ks),
                     f"{sum(acts[k] for k in ks)} ({pct(sum(acts[k] for k in ks), len(ks))})", f"{100 * by_count:.0f}%",
                     money(p["cost"] * (1 - a))])
    out.append("## The Wakes, and How Many Hold an Act\n\n" + table(
        ["Watcher", "Wakes a week", "$ a week", "$ a wake", "Context", "Wakes drawn", "Drawn wakes where Fable acts (share of $)",
         "Share of wakes by count where Fable acts", "$ a week in wakes with no act"], rows))

    rows = []
    for g in ORDER:
        p = pop[g]
        ks = [k for k in wakes if group_of(k) == g]
        for m, (so, sn, sr, sw) in SHARE.items():
            there = p["out"] * so + p["new"] * sn + p["reread"] * sr + p["rewrite"] * sw
            missed = sum(1 for k in ks if seen.get(k) and not any(c in ACTS for c in arm[ARM[m]].get(k, [])))
            invented = sum(1 for k in ks if not acts[k] and any(c in ACTS for c in arm[ARM[m]].get(k, [])))
            rows.append([g, m, money(p["cost"]), money(there), money(p["cost"] - there),
                         f"{missed} of {sum(bool(seen.get(k)) for k in ks)}", f"{invented} of {sum(not acts[k] for k in ks)}"])
    out.append("\n## (i) The Watcher Started on a Cheaper Model\n\nThe same tokens at the other model's prices. It holds for a cell that only "
               "watches; a wake inside a build cell is not a cell of its own. A wake counts as missed where Fable acted at a replayed turn "
               "and the model acted at none of them; as invented where the model acted and Fable never did.\n\n" + table(
        ["Watcher", "Model", "$ a week on Fable", "$ on the model", "$ saved", "Wakes with an act it missed", "Quiet wakes where it acted"], rows))

    rows = []
    for g in ORDER:
        p = pop[g]
        quiet = p["own"] * (1 - share_act[g])
        rows.append([g, money(p["own"]), money(quiet), money(quiet / 2)])
    out.append("\n## (ii) Kept on Fable, Woken Half as Often\n\nOnly a wake the cell sets for itself can be halved (its own timer or "
               "job); a wake that holds an act still has to happen, later. So the saving is half the dollars of the quiet wakes it set itself.\n\n"
               + table(["Watcher", "$ a week in wakes it set itself", "Of that, in wakes with no act", "$ saved"], rows))

    for path in sorted(glob.glob(os.path.join(HOME, "out/replay/sentinel-*.jsonl"))):
        name = os.path.basename(path)[9:-6]
        reader, mode = name.split("-")
        verdict, usd = {}, []
        for line in open(path):
            d = json.loads(line)
            verdict[d["run"]] = d["verdict"]
            usd.append(d["usd"])
        call = sum(usd) / len(usd)
        rows = []
        tot_saved = 0
        for g in ORDER:
            p = pop[g]
            ks = [k for k in wakes if group_of(k) == g and verdict.get(k)]
            woke = sum(1 for k in ks if verdict[k] == "WAKE")
            caught = sum(1 for k in ks if acts[k] and verdict[k] == "WAKE")
            false = sum(1 for k in ks if not acts[k] and verdict[k] == "WAKE")
            n_act = sum(acts[k] for k in ks)
            fable = p["cost"] * woke / len(ks)
            saved = p["cost"] - fable - p["n"] * call
            tot_saved += saved
            rows.append([g, len(ks), f"{caught} of {n_act}", f"{n_act - caught}", f"{false} of {len(ks) - n_act}",
                         money(fable), f"{p['n'] * call:.2f}", money(saved)])
        what = "the last state and what arrived" if mode == "bare" else "the last state, what arrived, and the first look's results where Fable looked first"
        out.append(f"\n## (iii) A Sentinel on {'Haiku 5.5' if reader == 'haiku' else 'Sonnet 5.5'}, Given {what[0].upper() + what[1:]}\n\n"
                   f"One bare call a wake, ${call:.4f} each as measured. The Fable cell is woken only where the sentinel says so; "
                   "a keep-warm read each 55 minutes (3 to 6 cents) is not counted.\n\n" + table(
            ["Watcher", "Wakes tried", "Wakes with an act it passed on", "Acts it slept through", "Quiet wakes it passed on",
             "$ a week Fable still costs", "$ a week the sentinel costs", "$ saved"], rows)
                   + f"\nAll watchers: ${money(tot_saved)} a week saved.\n")
    open(os.path.join(HOME, "out/tables/watch-shapes.md"), "w").write("\n".join(out))
    print("\n".join(out))


if __name__ == "__main__":
    main()
