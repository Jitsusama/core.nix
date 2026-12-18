#!/usr/bin/env python3
"""Cut the turns that run a build, test or gate, wait on it or read it.

  gate.py extract          every turn of the build and watch runs, with its calls and results
  gate.py label [workers]  Haiku 5.5 says what each turn does

extract writes out/gate/turns/<i>.jsonl (session text, local only); label writes
out/gate/labels.jsonl: run, entry, class, outcome, the characters its results added.
"""
import json
import os
import sqlite3
import sys
import threading
from concurrent.futures import ThreadPoolExecutor
from multiprocessing import Pool

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

HOME = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CLASSES = ["START", "WAIT", "READ", "FIX", "LAND", "TALK", "OTHER"]

SYSTEM = """You label ONE TURN of an AI coding agent ("a cell") that is building or changing code. A turn is one answer of the model: the tools it called, with their arguments, and what came back. You may also be shown a background job's report that arrived just before the turn.

Say what the turn does, by where its weight is:
START  starts a build, a compile, a test run, a lint, a format check, a type check, a gate, a verify, an evaluation of a build (nix build, cargo, npm, pytest, vitest, tsc, make and the like) or a CI run, in the foreground or the background, on its own change.
WAIT   only waits or polls: a sleep, a wait on a job, asks whether a job, a build or CI is done, lists jobs, reads a status line or a check's state. No output of the build or test is read beyond "still running" or "done".
READ   reads the output of a build, test, gate or CI run that already ran: tails or greps its log, reads a job's result, opens the failing test's output, a CI failure's log.
FIX    edits or writes source, tests, scripts, configuration or documents.
LAND   commits, pushes, rebases, opens or updates a pull request, merges.
TALK   messages another cell or the person, or notes for itself (journal, standing line, memory, plan).
OTHER  anything else: reads source, searches code, looks around, sets something up.

A turn that starts the build or test and gets its whole result back in the same call is START. If the turn does several things, take the one that the turn is mostly for; an edit beats a read, a start beats a wait.

Then the outcome of the build, test or gate as far as this turn's results show it: PASS (it ran and was green), FAIL (it ran and something failed: a test, a compile error, a lint), PENDING (it is still running, or went to the background), or null when the turn shows no build or test result at all.

Answer with one line of JSON and nothing else: {"class": "<ONE CLASS>", "outcome": "PASS" | "FAIL" | "PENDING" | null}"""


def text_of(content):
    if isinstance(content, str):
        return content
    return "\n".join(c.get("text", "") for c in content or [] if isinstance(c, dict) and c.get("type") == "text")


def extract_one(job):
    i, path, runs = job  # runs: entry id -> run key, for the wanted turns
    out = open(os.path.join(HOME, "out/gate/turns", f"{i}.jsonl"), "w")
    open_turn, by_call, arrived = None, {}, []

    def flush():
        if open_turn:
            out.write(json.dumps(open_turn) + "\n")

    with open(path, errors="replace") as fh:
        for line in fh:
            head = line[:160]
            if '"type":"message"' in head:
                if '"role":"assistant"' not in line[:400] and '"role":"toolResult"' not in line[:400]:
                    continue
                e = json.loads(line)
                m = e["message"]
                if m.get("role") == "assistant":
                    flush()
                    open_turn, by_call = None, {}
                    if e["id"] in runs:
                        calls = []
                        for c in m.get("content") or []:
                            if c.get("type") == "toolCall":
                                a = json.dumps(c.get("arguments"), ensure_ascii=False)
                                calls.append({"name": c.get("name"), "args": a if len(a) <= 600 else a[:400] + " [...] " + a[-200:]})
                                by_call[c.get("id")] = len(calls) - 1
                        open_turn = {"run": runs[e["id"]], "entry": e["id"], "calls": calls, "results": [None] * len(calls),
                                     "arrived": arrived}
                    arrived = []
                elif m.get("role") == "toolResult" and open_turn and m.get("toolCallId") in by_call:
                    t = text_of(m.get("content"))
                    open_turn["results"][by_call[m["toolCallId"]]] = {
                        "chars": len(t), "error": bool(m.get("isError")),
                        "text": t if len(t) <= 700 else t[:250] + "\n[...]\n" + t[-450:]}
            elif '"type":"custom_message"' in head and '"customType":"job-results"' in line[:300]:
                e = json.loads(line)
                t = text_of(e.get("content"))
                arrived.append({"chars": len(t), "text": t if len(t) <= 700 else t[:300] + "\n[...]\n" + t[-400:]})
    flush()
    out.close()


def extract():
    db = sqlite3.connect(os.path.join(HOME, "db/week.db"))
    index = json.load(open(os.path.join(HOME, "db/session-index.json")))
    paths = json.load(open(os.path.join(HOME, "db/paths.json")))
    os.makedirs(os.path.join(HOME, "out/gate/turns"), exist_ok=True)
    wanted = {}
    for run, entry in db.execute("""select t.run, t.entry from turns t join kinds k on k.run = t.run
                                    where t.kind = 'assistant' and k.kind in ('BUILD', 'WATCH')"""):
        wanted.setdefault(run.split(".")[0], {})[entry] = run
    jobs = [(i, paths[index[i]], runs) for i, runs in wanted.items()]
    with Pool(8) as pool:
        pool.map(extract_one, jobs)
    print("sessions", len(jobs), "turns", sum(len(r) for r in wanted.values()))


def show(t):
    parts = []
    for a in t["arrived"][-2:]:
        parts.append(f"A BACKGROUND JOB'S REPORT ARRIVED ({a['chars']} characters):\n{a['text']}")
    for c, r in zip(t["calls"], t["results"]):
        parts.append(f"CALL {c['name']}: {c['args']}")
        if r:
            parts.append(f"RESULT ({r['chars']} characters{', an error' if r['error'] else ''}):\n{r['text']}")
    return "\n\n".join(parts) or "(no tool call: the turn only wrote text)"


def label():
    from classify import ask
    workers = int(sys.argv[2]) if len(sys.argv) > 2 else 32
    out_path = os.path.join(HOME, "out/gate/labels.jsonl")
    done = set()
    if os.path.exists(out_path):
        done = {json.loads(line)["entry"] for line in open(out_path)}
    items = []
    folder = os.path.join(HOME, "out/gate/turns")
    for name in sorted(os.listdir(folder)):
        for line in open(os.path.join(folder, name)):
            t = json.loads(line)
            if t["run"] + "/" + t["entry"] not in done:
                items.append(t)
    # The runs that run gates first, so a first count does not wait on the rest.
    first = {json.loads(line)["key"] for line in open(os.path.join(HOME, "out/labels/phase-haiku.jsonl"))
             if '"kind": "VERIFY"' in line}
    items.sort(key=lambda t: t["run"] not in first)
    print("to label", len(items), flush=True)
    lock = threading.Lock()
    spent = [0.0, 0]
    out = open(out_path, "a")

    def one(t):
        chars = sum(r["chars"] for r in t["results"] if r) + sum(a["chars"] for a in t["arrived"])
        if not t["calls"] and not t["arrived"]:
            row = {"class": "TEXT", "outcome": None}
            usd = 0.0
        else:
            r = ask("haiku", SYSTEM, show(t), "low", 800, True)
            usd = r["usd"]
            row = None
            try:
                d = json.loads(r["text"][r["text"].index("{"):r["text"].rindex("}") + 1])
                if d.get("class") in CLASSES:
                    row = {"class": d["class"], "outcome": d.get("outcome") if d.get("outcome") in ("PASS", "FAIL", "PENDING") else None}
            except Exception:  # noqa: BLE001
                pass
        with lock:
            spent[0] += usd
            spent[1] += 1
            if row:
                out.write(json.dumps({"entry": t["run"] + "/" + t["entry"], "run": t["run"], **row, "chars": chars,
                                      "arrived": sum(a["chars"] for a in t["arrived"]),
                                      "tools": [c["name"] for c in t["calls"]]}) + "\n")
            if spent[1] % 200 == 0:
                out.flush()
            if spent[1] % 2000 == 0:
                print(spent[1], f"${spent[0]:.2f}", flush=True)

    with ThreadPoolExecutor(workers) as pool:
        list(pool.map(one, items))
    out.close()
    print("labelled", spent[1], f"${spent[0]:.2f}")


SECOND = """You are shown ONE TURN of an AI coding agent that is building or changing code: the tools it called, with their arguments, and what came back. A first reader said the turn reads the output of a build, a test, a gate or a CI run. Check that.

OUTPUT  what the turn reads is what a run printed or left: the log or the printed result of a build, a compile, a test run, a lint, a type check, a gate, a verify or a CI run; a background job's result; a failing test's message; a check's findings.
SOURCE  what the turn reads is something a person or the agent wrote, not what a run printed: source code, a test's source, a script, configuration, a document, a record, a note, a diff, a commit log, a list of files, a search of the code.

If it reads both, take the one that most of the characters that came back are.

Answer with one line of JSON and nothing else: {"reads": "OUTPUT" | "SOURCE"}"""


def second():
    """A second look at the turns labelled READ: source read is not a gate's output read."""
    from classify import ask
    workers = int(sys.argv[2]) if len(sys.argv) > 2 else 32
    out_path = os.path.join(HOME, "out/gate/second.jsonl")
    done = {json.loads(line)["entry"] for line in open(out_path)} if os.path.exists(out_path) else set()
    want = {json.loads(line)["entry"] for line in open(os.path.join(HOME, "out/gate/labels.jsonl")) if '"class": "READ"' in line} - done
    items = []
    folder = os.path.join(HOME, "out/gate/turns")
    for name in sorted(os.listdir(folder)):
        for line in open(os.path.join(folder, name)):
            t = json.loads(line)
            if t["run"] + "/" + t["entry"] in want:
                items.append(t)
    first = {json.loads(line)["key"] for line in open(os.path.join(HOME, "out/labels/phase-haiku.jsonl"))
             if '"kind": "VERIFY"' in line}
    items.sort(key=lambda t: t["run"] not in first)
    print("to look at again", len(items), flush=True)
    lock = threading.Lock()
    spent = [0.0, 0]
    out = open(out_path, "a")

    def one(t):
        r = ask("haiku", SECOND, show(t), "low", 800, True)
        reads = None
        try:
            reads = json.loads(r["text"][r["text"].index("{"):r["text"].rindex("}") + 1]).get("reads")
        except Exception:  # noqa: BLE001
            pass
        with lock:
            spent[0] += r["usd"]
            spent[1] += 1
            if reads in ("OUTPUT", "SOURCE"):
                out.write(json.dumps({"entry": t["run"] + "/" + t["entry"], "reads": reads}) + "\n")
            if spent[1] % 200 == 0:
                out.flush()
            if spent[1] % 1000 == 0:
                print(spent[1], f"${spent[0]:.2f}", flush=True)

    with ThreadPoolExecutor(workers) as pool:
        list(pool.map(one, items))
    out.close()
    print("looked at", spent[1], f"${spent[0]:.2f}")


if __name__ == "__main__":
    {"extract": extract, "label": label, "second": second}[sys.argv[1]]()
