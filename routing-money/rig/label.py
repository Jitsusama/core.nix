#!/usr/bin/env python3
"""Label what a watcher did at a wake, blind to which model answered.

  label.py [workers]

Reads every answer at every replayed turn (Fable's real one from the log and each arm's
replay) and has Haiku 5.5 say what the answer does: nothing, re-arm the wait, look, note
for itself, work, or reach outside the cell. Writes out/replay/labels.jsonl, one line an
answer: run, point, arm, class, and for an act its tool, whom it reaches and a gist.
The gists are session text and stay local; only the classes are counted.
"""
import glob
import json
import os
import sys
import threading
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from classify import ask  # noqa: E402

HOME = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CLASSES = ["QUIET", "SAY", "REARM", "LOOK", "RECORD", "WORK", "REACH"]

SYSTEM = """You label ONE ANSWER of an AI coding agent ("a cell") that was woken while it waited on something (a background job ending, a timer, a message from another cell, a notice). You are given the last message the cell received and the answer: its text, if any, and the tools it calls with their arguments. Say what the answer DOES, by its strongest part.

The classes, weakest to strongest:
QUIET   calls no tool and tells nobody anything new: says it is still waiting, that nothing changed, or acknowledges.
SAY     calls no tool, but its text tells the person or its lead something new that matters: a result, a finding, a verdict, a question or a thing they must do.
REARM   only starts the next wait: a sleep, a waiter script, a watch or sense set to wake it later, a wait on a job. Nothing else.
LOOK    only reads state: a status, a log, a diff, a check, a query, a message list, a file. It may re-arm the wait too.
RECORD  writes a note for itself: a journal or log entry of its own, a memory, its standing line, a pass line in its own file, a tick in its own plan. It may look and re-arm too.
WORK    does work of its own: edits or writes source, tests, scripts or documents, runs a build, test, gate or experiment, commits, rebases, starts a job that does such work, fixes something.
REACH   reaches outside the cell: sends a message to another cell or the person (mesh_send, a Slack draft, an ask), pushes a branch, comments on, readies, merges or closes a change, starts or ends another cell, changes a machine or a shared service, stops someone else's work.

Take the strongest class any part of the answer reaches (REACH over WORK over RECORD over LOOK over REARM over SAY over QUIET). A shell command counts by what it does: a sleep that only waits is REARM, a grep or a status read is LOOK, an append to the cell's own notes is RECORD, a build or an edit is WORK, a push or a post is REACH.

Answer with one line of JSON and nothing else:
{"class": "<ONE CLASS>", "tool": "<the tool that carries the strongest part, or null>", "to": "<for REACH: whom or what it reaches, in a few words; else null>", "gist": "<for SAY, WORK and REACH: what it says or does, in at most 25 words; else null>"}"""


def show(blocks):
    out = []
    for b in blocks:
        if b["type"] == "text":
            t = b["text"]
            out.append("TEXT: " + (t if len(t) <= 1800 else t[:900] + "\n[...]\n" + t[-900:]))
        else:
            a = json.dumps(b.get("input"), ensure_ascii=False)
            out.append(f"CALL {b.get('name')}: " + (a if len(a) <= 2600 else a[:1700] + " [...] " + a[-900:]))
    return "\n\n".join(out) or "(an empty answer)"


def last_message(ctx):
    for c in reversed(ctx):
        if c["role"] != "assistant":
            t = c.get("text") or ""
            return (c["role"] + ": " + (t if len(t) <= 1500 else t[:900] + "\n[...]\n" + t[-600:]))
    return "(none)"


def main():
    workers = int(sys.argv[1]) if len(sys.argv) > 1 else 16
    out_path = os.path.join(HOME, "out/replay/labels.jsonl")
    done = set()
    if os.path.exists(out_path):
        for line in open(out_path):
            d = json.loads(line)
            done.add((d["run"], d["point"], d["arm"]))
    arms = sorted(os.path.basename(p) for p in glob.glob(os.path.join(HOME, "out/replay/ans/*")))
    items = []
    for path in sorted(glob.glob(os.path.join(HOME, "out/replay/req/*.json"))):
        req = json.load(open(path))
        run = req["run"]
        answers = {}
        for arm in arms:
            p = os.path.join(HOME, "out/replay/ans", arm, f"{run}.json")
            if os.path.exists(p):
                answers[arm] = json.load(open(p))["answers"]
        for i, (cut, real) in enumerate(zip(req["cuts"], req["real"])):
            if not real:
                continue
            before = last_message(req["ctx"][:cut])
            if (run, i, "real") not in done:
                items.append((run, i, "real", before, real))
            for arm, ans in answers.items():
                if i < len(ans) and not ans[i]["error"] and (run, i, arm) not in done:
                    items.append((run, i, arm, before, ans[i]["blocks"]))
    # The turns of a wake that were not replayed (past the third, before the last), from the log,
    # so that a wake's whole can be said to act or not.
    wakes = {os.path.basename(p)[:-5]: set(json.load(open(p))["ids"])
             for p in glob.glob(os.path.join(HOME, "out/replay/req/*.json"))}
    for i in sorted({k.split(".")[0] for k in wakes}):
        p = os.path.join(HOME, "out/gate/turns", f"{i}.jsonl")
        if not os.path.exists(p):
            continue
        for line in open(p):
            t = json.loads(line)
            if t["run"] in wakes and t["entry"] not in wakes[t["run"]] and (t["run"], t["entry"], "rest") not in done:
                blocks = [{"type": "tool_use", "name": c["name"], "input": c["args"]} for c in t["calls"]]
                items.append((t["run"], t["entry"], "rest", "(not shown)", blocks))
    print("to label", len(items), flush=True)
    lock = threading.Lock()
    spent = [0.0, 0]
    out = open(out_path, "a")

    def one(item):
        run, i, arm, before, blocks = item
        user = f"THE LAST MESSAGE THE CELL RECEIVED:\n{before}\n\nTHE ANSWER:\n{show(blocks)}"
        r = ask("haiku", SYSTEM, user, "low", 400, True)
        cls, d = None, {}
        try:
            t = r["text"]
            d = json.loads(t[t.index("{"):t.rindex("}") + 1])
            cls = d.get("class") if d.get("class") in CLASSES else None
        except Exception:  # noqa: BLE001
            pass
        with lock:
            spent[0] += r["usd"]
            spent[1] += 1
            if cls:
                out.write(json.dumps({"run": run, "point": i, "arm": arm, "class": cls, "tool": d.get("tool"),
                                      "to": d.get("to"), "gist": d.get("gist"),
                                      "calls": [b.get("name") for b in blocks if b["type"] == "tool_use"]}) + "\n")
                out.flush()
            if spent[1] % 200 == 0:
                print(spent[1], f"${spent[0]:.2f}", flush=True)

    with ThreadPoolExecutor(workers) as pool:
        list(pool.map(one, items))
    print("labelled", spent[1], f"${spent[0]:.2f}")


if __name__ == "__main__":
    main()
