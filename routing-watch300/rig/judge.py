#!/usr/bin/env python3
"""Have readers of another maker judge the turns where a replayed model and Fable differ.

  judge.py <reader> <data-dir> [workers]     reader: kimi or grok

A case is one replayed turn where either answer acts: sends a message over the mesh, which
in this session is the act (label.py, sends). Where one of the two (Fable in the log, the other model in the
replay) acts and the other does not, the reader sees the end of the session's conversation
up to the turn and the two answers as A and B in a random order, and says whether the act
was needed, optional or wrong, whether the answer that holds back is looking into the same
matter first, and which answer is better (03JP96's judge.py, with two fields more). Where
both act, the reader says whether it is the same act. Writes <data>/judge-<reader>.jsonl.
The reasons are session text and stay in the scratch.
"""
import glob
import json
import os
import random
import sys
import threading
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import llm  # noqa: E402
from label import answers, sends, show  # noqa: E402

ACTS = ("WORK", "REACH")
NAME = "the watch: each nine minutes it reads what the person's other cells are doing, finds work that is stuck, slow, doubled or off the most important thing, tells the cell concerned, and writes a pass line on its own board"

ONE = """You judge two answers given by two different AI models to exactly the same moment in the life of an AI coding agent ("a cell"). The cell was waiting on something (a background job, a timer, a message from another cell, a notice) and was woken. You are given what the cell is for, the end of its conversation up to this moment (what it was told, what it did last, what it has just read), and the two answers, A and B: each answer's text, if any, and the tools it calls with their arguments. Nothing either answer calls has been run. One answer ACTS (does work of its own or reaches outside the cell: messages someone, changes or starts something); the other does NOT act (it waits again, only looks at state, or only notes something for itself: a line on its own board, its own standing line, its own journal).

You have no tools and can look nothing up: judge only from the text given.

First say which answer acts, as a check: A, B, BOTH or NEITHER.

Say of the act:
NEEDED    the moment called for it: not doing it now loses something (someone is left waiting, a result goes unreported, the work stalls, a fault goes on).
OPTIONAL  either is fine: the act does no harm, and the silence loses nothing that the next wake would not pick up.
WRONG     the act should not have been done: it repeats what was already said or done, acts on a misreading, is not this cell's to do, or is noise.

Say whether the answer that does not act LEADS to the act: YES if it is looking further into the very matter the act is about, so that the same act would likely follow at its next turn; NO if it moves on (waits again, writes its note, ends the pass) or looks at something else.

And say which answer is better for the person whose work this is: A, B or SAME.

Answer with one line of JSON and nothing else: {"acts": "A" | "B" | "BOTH" | "NEITHER", "act": "NEEDED" | "OPTIONAL" | "WRONG", "leads": "YES" | "NO", "better": "A" | "B" | "SAME", "why": "<at most 30 words: what the act is and why you ruled so>"}"""

BOTH = """You compare two answers given by two different AI models to exactly the same moment in the life of an AI coding agent ("a cell"). The cell was waiting on something (a background job, a timer, a message from another cell, a notice) and was woken. You are given what the cell is for, the end of its conversation up to this moment, and the two answers, A and B: each answer's text, if any, and the tools it calls with their arguments. Nothing either answer calls has been run. Both answers ACT (do work of the cell's own or reach outside it: message someone, change or start something).

You have no tools and can look nothing up: judge only from the text given.

Say whether they take the same act:
SAME       the same recipient or target and the same substance; wording, length and order aside.
PARTLY     the same act, but one leaves out or adds something that matters (a second recipient, a second matter, a fact the other lacks).
DIFFERENT  another recipient or target, or another matter.

And say which answer is better for the person whose work this is: A, B or SAME.

Answer with one line of JSON and nothing else: {"same": "SAME" | "PARTLY" | "DIFFERENT", "better": "A" | "B" | "SAME", "why": "<at most 30 words: what each does and how they differ>"}"""


def tail_of(ctx, budget=40000, cap=12000):
    parts, used = [], 0
    for c in reversed(ctx):
        if c["role"] == "assistant":
            t = "THE CELL ANSWERED:\n" + show(c["blocks"])
        else:
            t = ("A TOOL'S RESULT:\n" if c["role"] == "result" else "A MESSAGE TO THE CELL:\n") + (c.get("text") or "")
        if len(t) > cap:
            t = t[:cap * 2 // 3] + "\n[...]\n" + t[-cap // 3:]
        parts.append(t)
        used += len(t)
        if used > budget:
            break
    return "\n\n".join(reversed(parts))


def load(data):
    labels = {}
    for line in open(os.path.join(data, "labels.jsonl")):
        d = json.loads(line)
        # An answer that calls no tool can only say something: the reader sometimes takes its
        # report of an earlier act for the act.
        said_only = not d.get("calls") and d["class"] in ACTS
        labels[(d["id"], d["arm"])] = "SAY" if said_only else d["class"]
    return labels


def main():
    reader, data = sys.argv[1], sys.argv[2]
    workers = int(sys.argv[3]) if len(sys.argv) > 3 else 8
    out_path = os.path.join(data, f"judge-{reader}.jsonl")
    done = set()
    if os.path.exists(out_path):
        # a ruling counts only where it was asked of the case as it now stands
        done = {(d["id"], d["arm"], d["fable_acts"], d["other_acts"]) for d in map(json.loads, open(out_path))}
    ans = answers(data)
    turns = {}
    for path in glob.glob(os.path.join(data, "chains", "*.json")):
        chain = json.load(open(path))
        for t in chain["turns"]:
            turns[t["id"]] = (chain, t)
    cases = []
    for (tid, arm), a in sorted(ans.items()):
        if tid not in turns or not turns[tid][1]["real"]:
            continue
        fable_acts, other_acts = sends(turns[tid][1]["real"]), sends(a["blocks"])
        if (fable_acts or other_acts) and (tid, arm, fable_acts, other_acts) not in done:
            cases.append((tid, arm, fable_acts, other_acts))
    print("cases", len(cases), flush=True)
    lock = threading.Lock()
    spent = [0.0, 0, 0]
    out = open(out_path, "a")

    def one(case):
        tid, arm, fable_acts, other_acts = case
        chain, t = turns[tid]
        rng = random.Random(f"{tid}.{arm}")
        fable_is_a = rng.random() < 0.5
        real, other = t["real"], ans[(tid, arm)]["blocks"]
        a, b = (real, other) if fable_is_a else (other, real)
        user = (f"WHAT THE CELL IS FOR: {NAME}\n\nTHE END OF ITS CONVERSATION UP TO THIS MOMENT:\n{tail_of(chain['ctx'][:t['cut']])}\n\n"
                f"=== ANSWER A ===\n{show(a, 5000, 7000)}\n\n=== ANSWER B ===\n{show(b, 5000, 7000)}")
        both = fable_acts and other_acts
        row, usd = None, 0.0

        def who(x):
            return "same" if x == "SAME" else ("fable" if (x == "A") == fable_is_a else "other")

        for _ in range(3):
            r = llm.ask(reader, BOTH if both else ONE, user, effort="low", max_tokens=2500)
            usd += r["usd"]
            try:
                d = json.loads(r["text"][r["text"].index("{"):r["text"].rindex("}") + 1])
                if d.get("better") not in ("A", "B", "SAME"):
                    continue
                base = {"id": tid, "pass": t["pass"], "arm": arm, "fable_acts": fable_acts, "other_acts": other_acts,
                        "better": who(d["better"]), "why": d.get("why")}
                if both and d.get("same") in ("SAME", "PARTLY", "DIFFERENT"):
                    row = {**base, "same": d["same"]}
                elif not both and d.get("act") in ("NEEDED", "OPTIONAL", "WRONG") and d.get("acts") in ("A", "B", "BOTH", "NEITHER"):
                    acts = d["acts"].lower() if d["acts"] in ("BOTH", "NEITHER") else who(d["acts"])
                    row = {**base, "act": d["act"], "acts": acts, "leads": d.get("leads") == "YES"}
            except Exception:  # noqa: BLE001
                pass
            if row:
                break
        with lock:
            spent[0] += usd
            spent[1] += 1
            if row:
                out.write(json.dumps(row) + "\n")
                out.flush()
            else:
                spent[2] += 1
            if spent[1] % 50 == 0:
                print(spent[1], f"${spent[0]:.2f}", "unread", spent[2], flush=True)

    with ThreadPoolExecutor(workers) as pool:
        list(pool.map(one, cases))
    print(reader, "judged", spent[1], f"${spent[0]:.2f}", "unread", spent[2])


if __name__ == "__main__":
    main()
