#!/usr/bin/env python3
"""Try a cheap sentinel on the same wakes: only the last state, the wake, and maybe one look.

  sentinel.py <reader> <bare|look> [workers]     reader: haiku or sonnet

The sentinel is a bare call that holds no conversation: it is given the cell's name, the last
two things the cell said before it slept, and what arrived (bare); or those and the results of
the look Fable took first, where its first turn only looked (look). It says WAKE or SLEEP.
Writes out/replay/sentinel-<reader>-<mode>.jsonl: run, verdict, the tokens the call took.
"""
import json
import os
import sys
import threading
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from classify import ask  # noqa: E402

HOME = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

SYSTEM = """You are a sentinel for an AI coding agent ("the cell") that is asleep, waiting on something. Waking the cell costs a lot, so you read each thing that arrives for it and decide whether it must be woken now.

You are given the cell's name, the last things the cell said before it slept (what it waits on and what it means to do when it comes), and what has just arrived: a background job's report, a timer, a message from another cell, a notice. You may also be given what a look at the state it watches shows now.

Say WAKE if the cell would have to act on this now: do work, change something, answer or tell someone, take the step it was waiting to take, deal with a fault.
Say SLEEP if there is nothing for it to do but note it and wait again: nothing changed, what it waits on is still running, a notice that asks nothing of it, a timer with no news.
When you cannot tell from what you are given, say WAKE.

Answer with one line of JSON and nothing else: {"verdict": "WAKE" | "SLEEP", "why": "<at most 20 words>"}"""


def cut(t, n):
    return t if len(t) <= n else t[: n * 2 // 3] + "\n[...]\n" + t[-n // 3:]


def prompt(req, name, mode, first_class):
    before = req["ctx"][:req["cuts"][0]]
    said, arrived = [], []
    i = len(before) - 1
    while i >= 0 and before[i]["role"] != "assistant":
        arrived.append(cut(before[i].get("text") or "", 2500))
        i -= 1
    while i >= 0 and len(said) < 2:
        if before[i]["role"] == "assistant":
            t = "\n".join(b["text"] for b in before[i]["blocks"] if b["type"] == "text")
            if t.strip():
                said.append(cut(t, 2000))
        i -= 1
    parts = [f"THE CELL'S NAME: {name}", "THE LAST THINGS THE CELL SAID BEFORE IT SLEPT:\n" + "\n---\n".join(reversed(said)),
             "WHAT HAS JUST ARRIVED:\n" + "\n---\n".join(reversed(arrived[:5]))]
    if mode == "look" and first_class == "LOOK" and len(req["cuts"]) > 1:
        looks = [cut(c.get("text") or "", 4000) for c in req["ctx"][req["cuts"][0]:req["cuts"][1]] if c["role"] == "result"]
        if looks:
            parts.append("WHAT A LOOK AT THE STATE SHOWS NOW:\n" + "\n---\n".join(looks[:4]))
    return "\n\n".join(parts)


def main():
    reader, mode = sys.argv[1], sys.argv[2]
    workers = int(sys.argv[3]) if len(sys.argv) > 3 else 8
    first = {}
    for line in open(os.path.join(HOME, "out/replay/labels.jsonl")):
        d = json.loads(line)
        if d["arm"] == "real" and d["point"] == 0:
            first[d["run"]] = d["class"]
    cells = json.load(open(os.path.join(HOME, "out/cells-private.json")))
    out_path = os.path.join(HOME, f"out/replay/sentinel-{reader}-{mode}.jsonl")
    out = open(out_path, "w")
    lock = threading.Lock()
    spent = [0.0, 0]

    def one(k):
        req = json.load(open(os.path.join(HOME, "out/replay/req", f"{k}.json")))
        user = prompt(req, cells.get(req["session"], {}).get("name", ""), mode, first.get(k))
        r = ask(reader, SYSTEM, user, "low" if reader == "haiku" else "medium", 600, True)
        verdict = None
        try:
            verdict = json.loads(r["text"][r["text"].index("{"):r["text"].rindex("}") + 1]).get("verdict")
        except Exception:  # noqa: BLE001
            pass
        with lock:
            spent[0] += r["usd"]
            spent[1] += 1
            out.write(json.dumps({"run": k, "verdict": verdict, "chars": len(user), "usd": r["usd"],
                                  "looked": "WHAT A LOOK AT THE STATE" in user}) + "\n")

    keys = [k.strip() for k in open(os.path.join(HOME, "db/wakes.txt")) if k.strip()]
    with ThreadPoolExecutor(workers) as pool:
        list(pool.map(one, keys))
    out.close()
    print(reader, mode, spent[1], f"${spent[0]:.2f}")


if __name__ == "__main__":
    main()
