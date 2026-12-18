#!/usr/bin/env python3
"""Label what the watch session did at each replayed turn, blind to which model answered.

  label.py <data-dir> [workers]

Reads every answer at every replayed turn (Fable's real one from the log and each arm's
replay) and has Haiku 5.5 say what the answer does, with 03JP96's label.py's classes and
words: nothing, tell, re-arm the wait, look, note for itself, work, or reach outside the
cell. Writes <data>/labels.jsonl, one line an answer: turn, arm, class, and for an act its
tool, whom it reaches and a gist. The gists are session text and stay in the scratch; only
the classes are counted.
"""
import glob
import json
import os
import sys
import threading
import time
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import llm  # noqa: E402

llm.MODELS["haiku"] = "claude-haiku-5-5"
llm.PRICES["haiku"] = (0.084, 0.42, 0.008, 0.105)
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


def ask(reader, system, user, effort, max_tokens, cache):
    """llm.ask, with the cheap Anthropic reader it does not name."""
    if reader != "haiku":
        return llm.ask(reader, system, user, effort=effort, max_tokens=max_tokens, cache=cache)
    last = None
    for attempt in range(5):
        try:
            text, _, usage = llm._anthropic(llm.MODELS[reader], system, [{"role": "user", "content": user}],
                                            effort, max_tokens, cache)
            return {"text": text, "usd": round(llm.usd(reader, usage), 6), "error": None}
        except Exception as fault:  # noqa: BLE001
            last = f"{type(fault).__name__}: {fault}"[:300]
            time.sleep(3 * (attempt + 1))
    return {"text": "", "usd": 0.0, "error": last}


def show(blocks, text_cap=1800, call_cap=2600):
    out = []
    for b in blocks:
        if b["type"] == "text":
            t = b["text"]
            out.append("TEXT: " + (t if len(t) <= text_cap else t[:text_cap // 2] + "\n[...]\n" + t[-text_cap // 2:]))
        else:
            a = json.dumps(b.get("input"), ensure_ascii=False)
            out.append(f"CALL {b.get('name')}: " + (a if len(a) <= call_cap else a[:call_cap * 2 // 3] + " [...] " + a[-call_cap // 3:]))
    return "\n\n".join(out) or "(an empty answer)"


def sends(blocks):
    """Whether an answer sends a message over the mesh, itself or from inside a script.

    In this session that is the act: of every answer Haiku labels work or reach, all but a
    handful call mesh_send, and the handful are its own board, standing line or mission."""
    return any(b["type"] == "tool_use" and (b.get("name") == "mesh_send" or "mesh_send" in json.dumps(b.get("input")))
               for b in blocks)


def last_message(ctx):
    for c in reversed(ctx):
        if c["role"] != "assistant":
            t = c.get("text") or ""
            return (c["role"] + ": " + (t if len(t) <= 1500 else t[:900] + "\n[...]\n" + t[-600:]))
    return "(none)"


def answers(data):
    """Every arm's answers by turn id; ARMS=a,b in the environment keeps only those arms."""
    out = {}
    only = [a for a in os.environ.get("ARMS", "").split(",") if a]
    for path in glob.glob(os.path.join(data, "ans", "*", "*.jsonl")):
        arm = os.path.basename(os.path.dirname(path))
        if only and arm not in only:
            continue
        for line in open(path):
            a = json.loads(line)
            if not a["error"]:
                out[(a["id"], arm)] = a
    return out


def main():
    data = sys.argv[1]
    workers = int(sys.argv[2]) if len(sys.argv) > 2 else 16
    out_path = os.path.join(data, "labels.jsonl")
    done = set()
    if os.path.exists(out_path):
        for line in open(out_path):
            d = json.loads(line)
            done.add((d["id"], d["arm"]))
    ans = answers(data)
    arms = sorted({arm for _, arm in ans})
    items = []
    for path in sorted(glob.glob(os.path.join(data, "chains", "*.json"))):
        chain = json.load(open(path))
        for t in chain["turns"]:
            if not t["real"]:
                continue
            before = last_message(chain["ctx"][:t["cut"]])
            if (t["id"], "real") not in done:
                items.append((t["id"], t["pass"], "real", before, t["real"]))
            for arm in arms:
                a = ans.get((t["id"], arm))
                if a and (t["id"], arm) not in done:
                    items.append((t["id"], t["pass"], arm, before, a["blocks"]))
    print("to label", len(items), flush=True)
    lock = threading.Lock()
    spent = [0.0, 0, 0]
    out = open(out_path, "a")

    def one(item):
        tid, pas, arm, before, blocks = item
        user = f"THE LAST MESSAGE THE CELL RECEIVED:\n{before}\n\nTHE ANSWER:\n{show(blocks)}"
        cls, d, usd = None, {}, 0.0
        for _ in range(3):
            r = ask("haiku", SYSTEM, user, "low", 400, True)
            usd += r["usd"]
            try:
                t = r["text"]
                d = json.loads(t[t.index("{"):t.rindex("}") + 1])
                cls = d.get("class") if d.get("class") in CLASSES else None
            except Exception:  # noqa: BLE001
                pass
            if cls:
                break
        with lock:
            spent[0] += usd
            spent[1] += 1
            if cls:
                out.write(json.dumps({"id": tid, "pass": pas, "arm": arm, "class": cls, "tool": d.get("tool"),
                                      "to": d.get("to"), "gist": d.get("gist"),
                                      "calls": [b.get("name") for b in blocks if b["type"] == "tool_use"]}) + "\n")
                out.flush()
            else:
                spent[2] += 1
            if spent[1] % 200 == 0:
                print(spent[1], f"${spent[0]:.2f}", "unread", spent[2], flush=True)

    with ThreadPoolExecutor(workers) as pool:
        list(pool.map(one, items))
    print("labelled", spent[1], f"${spent[0]:.2f}", "unread", spent[2])


if __name__ == "__main__":
    main()
