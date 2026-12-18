#!/usr/bin/env python3
"""Give each run a kind of work, by a model reading the run's evidence.

  classify.py <reader> <keys-file|all> [workers]

Readers: haiku, sonnet (the cheap pass), kimi, grok (the outside check). Labels go to
out/labels/<reader>.jsonl as {"key", "kind", "usd"}; a key already there is skipped.
The evidence (text of the session) is read from out/runs and never leaves the machine.
"""
import glob
import json
import os
import re
import sys
import threading
import time
from concurrent.futures import ThreadPoolExecutor

HOME = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(HOME, "rig"))
import llm  # noqa: E402

llm.MODELS.update({"haiku": "claude-haiku-5-5", "sonnet": "claude-sonnet-5-5"})
llm.PRICES.update({"haiku": (0.084, 0.42, 0.008, 0.105), "sonnet": (1.26, 6.3, 0.063, 1.575)})


def ask(reader, system, user, effort, max_tokens, cache):
    """llm.ask, with the two cheap Anthropic readers it does not name."""
    if reader not in ("haiku", "sonnet"):
        return llm.ask(reader, system, user, effort=effort, max_tokens=max_tokens, cache=cache)
    last = None
    for attempt in range(4):
        try:
            text, _, usage = llm._anthropic(llm.MODELS[reader], system,
                                            [{"role": "user", "content": user}], effort,
                                            max_tokens, cache)
            return {"text": text, "usd": round(llm.usd(reader, usage), 6), "error": None}
        except Exception as fault:  # noqa: BLE001
            last = f"{type(fault).__name__}: {fault}"[:300]
            time.sleep(2 * (attempt + 1))
    return {"text": "", "usd": 0.0, "error": last}


KINDS = ["BUILD", "PLAN", "REVIEW", "EXPERIMENT", "CAUSE", "CODEQ", "PRODQ", "LEAD", "CONFIG",
         "SCREEN", "REPORT", "LIST", "WATCH", "TALK"]

SYSTEM = """You label one RUN of an AI coding agent ("a cell") with the kind of work it was. A run is the work one message started: a message arrived while the cell was idle (typed by the person, sent by another cell over the mesh, a background job reporting, an hourly card), the cell took some turns, calling tools, and went idle again. Many cells work side by side on one person's machines; some build, some lead others, some only wait and answer.

You are given: the cell's name (what the cell as a whole is for), what started the run, how many turns it took, which tools it called and a sample of the calls, files it edited, and how its last reply opened and closed. Label what THIS RUN mostly did, by where its turns went, not what the cell is for in general.

The kinds:
BUILD       builds or changes code: edits source or tests, runs builds and tests on its own change, commits, pushes, rebases, opens or updates its own pull request, fixes its CI, answers review comments by changing code.
PLAN        designs before building: writes or revises a plan or design document, weighs options; no code change yet.
REVIEW      reads someone else's change, pull request, plan or document in order to judge it: a review, a council, review comments, a verdict.
EXPERIMENT  research by experiment: runs trials, measurements, benchmarks, evaluations or probes to learn a fact, scores them, compares.
CAUSE       finds why something failed or misbehaved: reads logs and state, reproduces, traces a fault to its cause. If most turns then go to the fix, it is BUILD.
CODEQ       answers a question about code or how something works by reading source, history or documentation; changes nothing.
PRODQ       answers a question about production or shared infrastructure: observability, dashboards, incidents, deploys, CI and merge-queue systems as systems, Slack threads about them.
LEAD        leads other cells and decides: an orchestrator, steward or lead dispatching work, starting cells, writing briefs for them, ruling on their questions, triaging what several cells sent, deciding what happens next. Answering one peer's question with a ruling or a decision is LEAD.
CONFIG      a configuration change: settings, nix or dotfiles options, a machine switch, a small declarative edit, tidying records and administration of the cell's own documents (journal entries, ticking items, retitling).
SCREEN      reads a screen: a browser, a page, a screenshot, a GUI.
REPORT      writes a report, digest, summary, status or description for someone: a status reply to a lead, a pull request description alone, a finding written up, a handover.
LIST        works through a long list unattended: many like items one after another (a sweep, a bulk migration, a queue of similar fixes).
WATCH       waits and watches: polls a job, a CI run or a merge queue, reads an hourly card or a peer's notice and has nothing to do but note it, checks status, acknowledges, says it is still waiting. A background job reported and the cell only reads the result and waits again.
TALK        talks with the person: answers a line the person typed, in conversation, where the run is none of the kinds above (if the person asked for a build and the run built, it is BUILD).

Answer with one line of JSON and nothing else: {"kind": "<ONE KIND>", "second": "<a second kind if a real share of the run was that, else null>"}"""


def evidence(r):
    out = [f"CELL NAME: {r['name'] or '(none)'}",
           f"TURNS: {r['turns']}   FROM {r['started'][:16]} TO {r['ended'][11:16]}   COMPACTIONS: {r['compactions']}"]
    out.append("WHAT STARTED IT (" + ", ".join(f"{k} x{v}" for k, v in r["sources"].items()) + "):")
    budget = 2400
    for src, t in r["starters"]:
        t = t.strip().replace("\n\n", "\n")
        t = t[:max(200, budget // max(1, len(r["starters"])))]
        out.append(f"  [{src}] {t}")
    out.append("TOOLS CALLED: " + (", ".join(f"{k} x{v}" for k, v in r["tools"].items()) or "none"))
    if r["calls"]:
        out.append("CALLS (first and last):")
        out += ["  " + c[:190] for c in r["calls"]]
    if r["edited"]:
        out.append(f"FILES EDITED ({r['n_edited']}): " + ", ".join(r["edited"])[:900])
    out.append(f"LAST REPLY ({r['text_chars']} characters of reply in the run): " + (r["last_text"] or "(none)"))
    return "\n".join(out)


def load_runs():
    index = json.load(open(os.path.join(HOME, "db/session-index.json")))
    runs = {}
    for i in index:
        p = os.path.join(HOME, "out/runs", f"{i}.jsonl")
        if os.path.exists(p):
            for line in open(p):
                r = json.loads(line)
                runs[f"{i}.{r['key']}"] = r
    return runs


def parse(text):
    m = re.search(r'"kind"\s*:\s*"([A-Z]+)"', text)
    s = re.search(r'"second"\s*:\s*"([A-Z]+)"', text)
    kind = m.group(1) if m and m.group(1) in KINDS else None
    return kind, (s.group(1) if s and s.group(1) in KINDS else None)


def main():
    reader, which = sys.argv[1], sys.argv[2]
    workers = int(sys.argv[3]) if len(sys.argv) > 3 else 16
    runs = load_runs()
    keys = sorted(runs) if which == "all" else [k.strip() for k in open(which) if k.strip()]
    os.makedirs(os.path.join(HOME, "out/labels"), exist_ok=True)
    path = os.path.join(HOME, "out/labels", f"{reader}.jsonl")
    done = set()
    if os.path.exists(path):
        done = {json.loads(line)["key"] for line in open(path) if '"kind": null' not in line}
    todo = [k for k in keys if k in runs and k not in done]
    lock = threading.Lock()
    out = open(path, "a")
    effort = {"haiku": "low", "sonnet": "low", "kimi": "low", "grok": "low"}[reader]
    spent = [0.0, 0]

    def one(k):
        ans = ask(reader, SYSTEM, evidence(runs[k]), effort, 2000, reader in ("haiku", "sonnet"))
        kind, second = parse(ans["text"])
        with lock:
            out.write(json.dumps({"key": k, "kind": kind, "second": second, "usd": ans["usd"],
                                  "error": ans["error"]}) + "\n")
            out.flush()
            spent[0] += ans["usd"]
            spent[1] += 1
            if spent[1] % 500 == 0:
                print(reader, spent[1], "of", len(todo), f"${spent[0]:.2f}", flush=True)

    with ThreadPoolExecutor(workers) as pool:
        list(pool.map(one, todo))
    print(reader, "done", spent[1], f"${spent[0]:.2f}")


if __name__ == "__main__":
    main()
