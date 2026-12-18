#!/usr/bin/env python3
"""Compare what each replayed model did at a watcher's wake with what Fable really did.

  compare.py

Reads out/replay/labels.jsonl (and the judges' files where they exist) and writes
out/tables/watch-replay.md: agreement on act or no act, acts missed, acts invented, at the
first turn of a wake and over every replayed turn, the control (Fable asked again), the
judges' rulings on the turns that differ, and the share of wakes where nobody acts.
"""
import json
import os
import sqlite3
from collections import Counter, defaultdict

HOME = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ACTS = ("WORK", "REACH")
ARMS = [("fable-high", "Fable at high, asked again (the control)"), ("opus-medium", "Opus at medium"),
        ("sonnet-medium", "Sonnet 5.5 at medium"), ("haiku-high", "Haiku 5.5")]
GROUPS = {"UCG59E": "the watch cell that passes every nine minutes", "HBZALA": "the review cell's four-minute waiter",
          "4O4TZU": "the two cells that wait an hour on a change or a thread", "0OQCZD": "the two cells that wait an hour on a change or a thread"}


def table(head, rows):
    return "\n".join(["| " + " | ".join(head) + " |", "|" + "|".join(" --- " for _ in head) + "|"]
                     + ["| " + " | ".join(str(c) for c in r) + " |" for r in rows]) + "\n"


def pct(a, b):
    return f"{100 * a / b:.0f}%" if b else "-"


def load():
    labels = {}
    for line in open(os.path.join(HOME, "out/replay/labels.jsonl")):
        d = json.loads(line)
        # An answer that calls no tool can only say something: the reader sometimes takes its report
        # of an earlier act for the act.
        said_only = not d.get("calls") and d["class"] in ACTS
        labels[(d["run"], d["point"], d["arm"])] = "SAY" if said_only else d["class"]
    return labels


def main():
    labels = load()
    db = sqlite3.connect(os.path.join(HOME, "db/week.db"))
    cells = json.load(open(os.path.join(HOME, "out/cells-private.json")))
    index = json.load(open(os.path.join(HOME, "db/session-index.json")))
    wakes = [k.strip() for k in open(os.path.join(HOME, "db/wakes.txt")) if k.strip()]
    control = {k.strip() for k in open(os.path.join(HOME, "db/wakes-control.txt")) if k.strip()}
    group = {}
    for k in wakes:
        tag = cells[index[k.split(".")[0]]]["tag"]
        group[k] = GROUPS.get(tag, "wakes inside build and other cells")
    real = defaultdict(dict)   # run -> point -> class
    rest = defaultdict(list)
    arm = defaultdict(lambda: defaultdict(dict))
    for (run, point, a), c in labels.items():
        if a == "real":
            real[run][point] = c
        elif a == "rest":
            rest[run].append(c)
        else:
            arm[a][run][point] = c
    out = ["# Watcher Wakes Replayed on Cheaper Models\n",
           f"{len(wakes)} wakes of Fable cells labelled wait-and-watch, drawn by dollars from the week's "
           "7,661 ($3,454), each asked again at the API with the request as the log holds it: the standing text, the tools, "
           "the conversation since the last compaction. Every replayed turn of a wake (its first three and its last) is asked "
           "with Fable's own calls and their real results before it; nothing a model calls is run. Haiku 5.5 labels each answer "
           "blind to the model. An act is work of the cell's own or a reach outside it (a message, a push, a change); "
           "no act is waiting again, looking, or a note for itself.\n"]
    # What Fable really did.
    c0 = Counter(real[k].get(0) for k in wakes if 0 in real[k])
    call = Counter(c for k in wakes for c in real[k].values())
    wake_act = {k: any(c in ACTS for c in list(real[k].values()) + rest[k]) for k in wakes}
    wake_reach = {k: any(c == "REACH" for c in list(real[k].values()) + rest[k]) for k in wakes}
    order = ["QUIET", "SAY", "REARM", "LOOK", "RECORD", "WORK", "REACH"]
    names = {"QUIET": "says it waits, calls nothing", "SAY": "calls nothing, tells something new", "REARM": "only starts the next wait",
             "LOOK": "only reads state", "RECORD": "notes for itself", "WORK": "does work of its own", "REACH": "reaches outside the cell"}
    out.append("## What Fable Really Did\n\n" + table(
        ["The answer", "At a wake's first turn", "Share", "Over every replayed turn", "Share"],
        [[names[c], c0[c], pct(c0[c], sum(c0.values())), call[c], pct(call[c], sum(call.values()))] for c in order]))
    out.append(f"\nOver the whole wake, every turn of it: {sum(wake_act.values())} of {len(wakes)} wakes hold an act "
               f"({sum(wake_reach.values())} a reach outside the cell); {len(wakes) - sum(wake_act.values())} hold none.\n")

    def score(a, runs, points):
        n = agree = missed = invented = same = both = 0
        for k in runs:
            for p, rc in real[k].items():
                if points == "first" and p != 0:
                    continue
                ac = arm[a].get(k, {}).get(p)
                if ac is None:
                    continue
                n += 1
                ra, aa = rc in ACTS, ac in ACTS
                agree += ra == aa
                missed += ra and not aa
                invented += aa and not ra
                both += ra and aa
                same += rc == ac
        return n, agree, missed, invented, same, both

    for title, points in (("At the First Turn of a Wake", "first"), ("Over Every Replayed Turn", "all")):
        rows = []
        for a, label in ARMS:
            for scope, runs in (("all 200", wakes), ("the control's 50", [k for k in wakes if k in control])):
                if a == "fable-high" and scope == "all 200":
                    continue
                n, agree, missed, invented, same, both = score(a, runs, points)
                if n:
                    rows.append([label, scope, n, f"{agree} ({pct(agree, n)})", both, missed, invented, pct(same, n)])
        out.append(f"\n## {title}\n\n" + table(
            ["Model", "Wakes", "Turns compared", "Agree on act or no act", "Both act", "Acts missed (Fable acted, it did not)",
             "Acts invented (it acted, Fable did not)", "Same class of answer"], rows))

    # By wake: the act may come a turn sooner or later, so count the wake.
    rows = []
    for a, label in ARMS:
        for scope, runs in (("all 200", wakes), ("the control's 50", [k for k in wakes if k in control])):
            if a == "fable-high" and scope == "all 200":
                continue
            ks = [k for k in runs if arm[a].get(k)]
            acts_seen = [k for k in ks if any(c in ACTS for c in real[k].values())]
            quiet = [k for k in ks if not wake_act[k]]
            caught = sum(1 for k in acts_seen if any(c in ACTS for c in arm[a][k].values()))
            woke = sum(1 for k in quiet if any(c in ACTS for c in arm[a][k].values()))
            rows.append([label, scope, len(acts_seen), f"{caught} ({pct(caught, len(acts_seen))})", len(acts_seen) - caught,
                         len(quiet), f"{woke} ({pct(woke, len(quiet))})"])
    out.append("\n## By Wake\n\nThe act may come a turn sooner or later, so here a wake counts once: Fable acted at one of the "
               "replayed turns, and the model acted at one of them or at none; or Fable acted nowhere in the wake, and the model did.\n\n"
               + table(["Model", "Wakes", "Wakes where Fable acts at a replayed turn", "The model acts in them too", "It acts at none",
                        "Wakes where Fable never acts", "The model acts in them"], rows))

    # By watcher.
    rows = []
    for g in dict.fromkeys(GROUPS.values()).keys() | {"wakes inside build and other cells"}:
        ks = [k for k in wakes if group[k] == g]
        row = [g, len(ks), sum(wake_act[k] for k in ks)]
        for a, _ in ARMS[1:]:
            n, agree, missed, invented, same, both = score(a, ks, "all")
            row.append(f"{pct(agree, n)}, {missed} missed, {invented} invented")
        quiet = [k for k in ks if not wake_act[k] and not any(c in ACTS for a, _ in ARMS[1:] for c in arm[a].get(k, {}).values())]
        row.append(f"{len(quiet)} ({pct(len(quiet), len(ks))})")
        rows.append(row)
    quiet_all = [k for k in wakes if not wake_act[k] and not any(c in ACTS for a, _ in ARMS[1:] for c in arm[a].get(k, {}).values())]
    out.append("\n## By Watcher, Over Every Replayed Turn\n\n" + table(
        ["Watcher", "Wakes drawn", "Wakes where Fable acts", "Opus at medium", "Sonnet 5.5 at medium", "Haiku 5.5",
         "Wakes where no model acts at any turn"], sorted(rows, key=lambda r: -r[1])))
    out.append(f"\nThe wakes were drawn by dollars, so a share of wakes here is a share of watch dollars: "
               f"**{len(quiet_all)} of {len(wakes)} ({pct(len(quiet_all), len(wakes))}) are wakes where Fable and all three "
               "cheaper models do nothing at every turn**.\n")

    # Judges.
    for reader in ("kimi", "grok"):
        path = os.path.join(HOME, f"out/replay/judge-{reader}.jsonl")
        if not os.path.exists(path):
            continue
        rows = []
        cases = [json.loads(line) for line in open(path)]
        cases = [c for c in cases if (labels.get((c["run"], c["point"], "real")) in ACTS) == c["fable_acts"]
                 and (labels.get((c["run"], c["point"], c["arm"])) in ACTS) != c["fable_acts"]]
        for a, label in ARMS:
            for fable_acts, what in ((True, "Fable acted, it did not"), (False, "it acted, Fable did not")):
                cs = [c for c in cases if c["arm"] == a and c["fable_acts"] == fable_acts]
                if not cs:
                    continue
                act = Counter(c["act"] for c in cs)
                better = Counter(c["better"] for c in cs)
                rows.append([label, what, len(cs), act["NEEDED"], act["OPTIONAL"], act["WRONG"], better["fable"], better["other"], better["same"]])
        out.append(f"\n## The Turns That Differ, as {reader.capitalize()} Judges Them\n\n" + table(
            ["Model", "The difference", "Turns", "The act was needed", "Optional", "Wrong", "Fable's answer better", "The other's better", "Same"], rows))
    # Where the two judges agree.
    paths = [os.path.join(HOME, f"out/replay/judge-{r}.jsonl") for r in ("kimi", "grok")]
    if all(os.path.exists(p) for p in paths):
        both = [{(c["run"], c["point"], c["arm"]): c for c in map(json.loads, open(p))} for p in paths]
        rows = []
        for a, label in ARMS:
            for fable_acts, what in ((True, "Fable acted, it did not"), (False, "it acted, Fable did not")):
                ks = [k for k in both[0] if k in both[1] and k[2] == a and both[0][k]["fable_acts"] == fable_acts
                      and (labels.get((k[0], k[1], "real")) in ACTS) == fable_acts and (labels.get(k) in ACTS) != fable_acts]
                if not ks:
                    continue
                def n(field, value):
                    return sum(1 for k in ks if both[0][k][field] == value and both[1][k][field] == value)
                rows.append([label, what, len(ks), n("act", "NEEDED"), n("act", "OPTIONAL"), n("act", "WRONG"),
                             n("better", "fable"), n("better", "other"),
                             sum(1 for k in ks if both[0][k]["better"] != both[1][k]["better"])])
        out.append("\n## Where Both Judges Say the Same\n\n" + table(
            ["Model", "The difference", "Turns both judged", "Both: the act was needed", "Both: optional", "Both: wrong",
             "Both: Fable's answer better", "Both: the other's better", "They split on which is better"], rows))
    open(os.path.join(HOME, "out/tables/watch-replay.md"), "w").write("\n".join(out))
    print("\n".join(out))


if __name__ == "__main__":
    main()
