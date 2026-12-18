#!/usr/bin/env python3
"""Have each judge read again, several times, the turns where an arm rested without Fable's message.

  rejudge.py <reader> <data-dir> [rounds=3] [workers=8]     reader: kimi or grok
  rejudge.py count <data-dir> <tables-dir>
  rejudge.py pool <data-root> <tables-dir> <set> [<set> ...]

A real miss is a turn both judges call needed, and each judge read each turn once. How
much of a count of 0, 2 or 5 is the judges' own wobble is not seen from one reading. So
every turn in <data>/held-turns.json (compare.py writes it) is read again by the same
judge, with the same words and the same shuffled order as judge.py gave it, `rounds`
times more. Writes <data>/rejudge-<reader>.jsonl (no reasons kept). `count` writes
<tables>/rejudged.md: for each arm, the passes with a real miss at the first reading, the
passes where each judge calls the act needed in most of its readings, and the count one
more reading by both would give on average. `pool` writes <tables>/rejudged-all.md: the
same counts for each set and for all of them together.
"""
import glob
import json
import os
import random
import sys
import threading
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import llm  # noqa: E402
from act import about  # noqa: E402
from judge import ONE, tail_of  # noqa: E402
from label import answers, show  # noqa: E402


def chains(data):
    turns = {}
    for path in glob.glob(os.path.join(data, "chains", "*.json")):
        chain = json.load(open(path))
        for t in chain["turns"]:
            turns[t["id"]] = (chain, t)
    return turns


def read(reader, data, rounds, workers):
    held = json.load(open(os.path.join(data, "held-turns.json")))
    out_path = os.path.join(data, f"rejudge-{reader}.jsonl")
    done = defaultdict(int)
    if os.path.exists(out_path):
        for d in map(json.loads, open(out_path)):
            done[(d["id"], d["arm"])] += 1
    ans, turns = answers(data), chains(data)
    NAME = about(data)["name"]
    cases = [(tid, arm, n) for arm, ids in held.items() for tid in ids
             for n in range(done[(tid, arm)], rounds)]
    print("readings to make", len(cases), flush=True)
    lock = threading.Lock()
    spent = [0.0, 0, 0]
    out = open(out_path, "a")

    def one(case):
        tid, arm, n = case
        chain, t = turns[tid]
        fable_is_a = random.Random(f"{tid}.{arm}").random() < 0.5      # judge.py's own order
        real, other = t["real"], ans[(tid, arm)]["blocks"]
        a, b = (real, other) if fable_is_a else (other, real)
        user = (f"WHAT THE CELL IS FOR: {NAME}\n\nTHE END OF ITS CONVERSATION UP TO THIS MOMENT:\n{tail_of(chain['ctx'][:t['cut']])}\n\n"
                f"=== ANSWER A ===\n{show(a, 5000, 7000)}\n\n=== ANSWER B ===\n{show(b, 5000, 7000)}")
        act, usd = None, 0.0
        for _ in range(3):
            r = llm.ask(reader, ONE, user, effort="low", max_tokens=2500)
            usd += r["usd"]
            try:
                d = json.loads(r["text"][r["text"].index("{"):r["text"].rindex("}") + 1])
                if d.get("act") in ("NEEDED", "OPTIONAL", "WRONG"):
                    act = d["act"]
            except Exception:  # noqa: BLE001
                pass
            if act:
                break
        with lock:
            spent[0] += usd
            spent[1] += 1
            if act:
                out.write(json.dumps({"id": tid, "pass": t["pass"], "arm": arm, "round": n + 1, "act": act}) + "\n")
                out.flush()
            else:
                spent[2] += 1
            if spent[1] % 50 == 0:
                print(spent[1], f"${spent[0]:.2f}", "unread", spent[2], flush=True)

    with ThreadPoolExecutor(workers) as pool:
        list(pool.map(one, cases))
    print(reader, "read again", spent[1], f"${spent[0]:.2f}", "unread", spent[2])


def tally(data):
    """For each arm: held passes, readings, and the passes needed at first, in most of both, in most of either, and the mean."""
    held = json.load(open(os.path.join(data, "held-turns.json")))
    turns = chains(data)
    seen = {r: defaultdict(list) for r in ("kimi", "grok")}      # every reading, the first one first
    for r in seen:
        for d in map(json.loads, open(os.path.join(data, f"judge-{r}.jsonl"))):
            if d.get("act") and d["fable_acts"] and not d["other_acts"]:
                seen[r][(d["id"], d["arm"])] = [d["act"]]         # the last ruling of the case as it stands
        for d in map(json.loads, open(os.path.join(data, f"rejudge-{r}.jsonl"))):
            seen[r][(d["id"], d["arm"])].append(d["act"])
    out = {}
    for arm, ids in held.items():
        first, most, mean, either_most, n = set(), set(), defaultdict(float), set(), 0
        for tid in ids:
            k, g = seen["kimi"][(tid, arm)], seen["grok"][(tid, arm)]
            if not k or not g:
                continue
            n = max(n, len(k), len(g))
            pas = turns[tid][1]["pass"]
            share = [sum(a == "NEEDED" for a in x) / len(x) for x in (k, g)]
            if k[0] == g[0] == "NEEDED":
                first.add(pas)
            if share[0] > 0.5 and share[1] > 0.5:
                most.add(pas)
            if share[0] > 0.5 or share[1] > 0.5:
                either_most.add(pas)
            mean[pas] = max(mean[pas], share[0] * share[1])
        out[arm] = {"held": len({turns[t][1]["pass"] for t in ids}), "readings": n, "first": sorted(first), "most": sorted(most),
                    "either": sorted(either_most), "mean": sum(mean.values())}
    return out


def line(name, t):
    return [name, t["held"], t["readings"], len(t["first"]), len(t["most"]), len(t["either"]), f"{t['mean']:.1f}"]


def write(path, first, rows):
    head = [first, "Passes where it rested without Fable's message", "Readings by each judge", "Real misses at the first reading",
            "Needed in most readings of both judges", "Needed in most readings of either judge",
            "Real misses one more reading by both would give, on average"]
    text = "\n".join(["| " + " | ".join(head) + " |", "|" + "|".join(" --- " for _ in head) + "|"]
                     + ["| " + " | ".join(str(c) for c in r) + " |" for r in rows]) + "\n"
    open(path, "w").write(text)
    print(text)


def count(data, tables):
    write(os.path.join(tables, "rejudged.md"), "Arm", [line(arm, t) for arm, t in tally(data).items()])


def pool(root, tables, sets):
    rows, all_ = [], {}
    for s in sets:
        for arm, t in tally(os.path.join(root, s)).items():
            rows.append([f"{s}: {arm}"] + line(arm, t)[1:])
            a = all_.setdefault(arm, {"held": 0, "readings": 0, "first": [], "most": [], "either": [], "mean": 0.0})
            a["held"] += t["held"]
            a["readings"] = max(a["readings"], t["readings"])
            a["mean"] += t["mean"]
            for k in ("first", "most", "either"):
                a[k] += [(s, p) for p in t[k]]
    rows += [line(f"every pass: {arm}", t) for arm, t in all_.items()]
    write(os.path.join(tables, "rejudged-all.md"), "Passes and arm", rows)
    for arm, t in all_.items():
        print(arm, "first", t["first"], "most of both", t["most"])


if __name__ == "__main__":
    if sys.argv[1] == "count":
        count(sys.argv[2], sys.argv[3])
    elif sys.argv[1] == "pool":
        pool(sys.argv[2], sys.argv[3], sys.argv[4:])
    else:
        read(sys.argv[1], sys.argv[2], int(sys.argv[3]) if len(sys.argv) > 3 else 3,
             int(sys.argv[4]) if len(sys.argv) > 4 else 8)
