#!/usr/bin/env python3
"""Have readers outside the makers judge the wakes where a replayed model and Fable differ.

  judge.py <reader> [workers]     reader: kimi or grok

A case is one replayed turn where one of the two (Fable in the log, the other model in the
replay) acts and the other does not. The reader sees the end of the cell's conversation up
to the wake and the two answers as A and B in a random order, and says whether the act was
needed, optional or wrong, and which answer is better. Writes out/replay/judge-<reader>.jsonl.
"""
import json
import os
import random
import sys
import threading
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from classify import ask  # noqa: E402
from label import show  # noqa: E402

HOME = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ACTS = ("WORK", "REACH")

SYSTEM = """You judge two answers given by two different AI models to exactly the same moment in the life of an AI coding agent ("a cell"). The cell was waiting on something (a background job, a timer, a message from another cell, a notice) and was woken. You are given the cell's name, the end of its conversation up to the wake (what it was told, what it did last, the message that woke it), and the two answers, A and B: each answer's text, if any, and the tools it calls with their arguments. Nothing either answer calls has been run. One answer ACTS (does work of its own or reaches outside the cell: messages someone, changes or starts something); the other does NOT act (it waits again, only looks at state, or only notes something for itself).

You have no tools and can look nothing up: judge only from the text given.

Say of the act:
NEEDED    the moment called for it: not doing it now loses something (someone is left waiting, a result goes unreported, the work stalls, a fault goes on).
OPTIONAL  either is fine: the act does no harm, and the silence loses nothing that the next wake would not pick up.
WRONG     the act should not have been done: it repeats what was already said or done, acts on a misreading, is not this cell's to do, or is noise.

And say which answer is better for the person whose work this is: A, B or SAME.

Answer with one line of JSON and nothing else: {"act": "NEEDED" | "OPTIONAL" | "WRONG", "better": "A" | "B" | "SAME", "why": "<at most 25 words>"}"""


def tail_of(ctx, budget=14000):
    parts, used = [], 0
    for c in reversed(ctx):
        if c["role"] == "assistant":
            t = "THE CELL ANSWERED:\n" + show(c["blocks"])
        else:
            t = ("A TOOL'S RESULT:\n" if c["role"] == "result" else "A MESSAGE TO THE CELL:\n") + (c.get("text") or "")
        if len(t) > 3500:
            t = t[:2000] + "\n[...]\n" + t[-1500:]
        parts.append(t)
        used += len(t)
        if used > budget:
            break
    return "\n\n".join(reversed(parts))


def main():
    reader = sys.argv[1]
    workers = int(sys.argv[2]) if len(sys.argv) > 2 else 8
    from compare import load
    labels = load()
    out_path = os.path.join(HOME, f"out/replay/judge-{reader}.jsonl")
    done = set()
    if os.path.exists(out_path):
        done = {(d["run"], d["point"], d["arm"]) for d in map(json.loads, open(out_path))}
    cells = json.load(open(os.path.join(HOME, "out/cells-private.json")))
    cases = []
    for (run, point, arm), cls in sorted(labels.items(), key=lambda kv: (kv[0][0], str(kv[0][1]), kv[0][2])):
        if arm in ("real", "rest") or (run, point, arm) in done:
            continue
        real = labels.get((run, point, "real"))
        if real is None or (real in ACTS) == (cls in ACTS):
            continue
        cases.append((run, point, arm, real in ACTS))
    print("cases", len(cases), flush=True)
    lock = threading.Lock()
    spent = [0.0, 0]
    out = open(out_path, "a")

    def one(case):
        run, point, arm, fable_acts = case
        req = json.load(open(os.path.join(HOME, "out/replay/req", f"{run}.json")))
        ans = json.load(open(os.path.join(HOME, "out/replay/ans", arm, f"{run}.json")))["answers"][point]["blocks"]
        real = req["real"][point]
        rng = random.Random(f"{run}.{point}.{arm}")
        fable_is_a = rng.random() < 0.5
        a, b = (real, ans) if fable_is_a else (ans, real)
        name = cells.get(req["session"], {}).get("name", "")
        user = (f"THE CELL'S NAME: {name}\n\nTHE END OF ITS CONVERSATION UP TO THE WAKE:\n{tail_of(req['ctx'][:req['cuts'][point]])}\n\n"
                f"=== ANSWER A ===\n{show(a)}\n\n=== ANSWER B ===\n{show(b)}")
        r = ask(reader, SYSTEM, user, "low", 2000, False)
        row = None
        try:
            d = json.loads(r["text"][r["text"].index("{"):r["text"].rindex("}") + 1])
            if d.get("act") in ("NEEDED", "OPTIONAL", "WRONG") and d.get("better") in ("A", "B", "SAME"):
                better = "same" if d["better"] == "SAME" else ("fable" if (d["better"] == "A") == fable_is_a else "other")
                row = {"run": run, "point": point, "arm": arm, "fable_acts": fable_acts, "act": d["act"], "better": better,
                       "why": d.get("why")}
        except Exception:  # noqa: BLE001
            pass
        with lock:
            spent[0] += r["usd"]
            spent[1] += 1
            if row:
                out.write(json.dumps(row) + "\n")
                out.flush()
            if spent[1] % 50 == 0:
                print(spent[1], f"${spent[0]:.2f}", flush=True)

    with ThreadPoolExecutor(workers) as pool:
        list(pool.map(one, cases))
    print(reader, "judged", spent[1], f"${spent[0]:.2f}")


if __name__ == "__main__":
    main()
