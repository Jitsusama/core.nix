#!/usr/bin/env python3
"""Say which part of building each run labelled "build or change code" was.

  phase.py <reader> <keys-file|build> [workers]

"Build" holds most of the week, so it is cut once more by what the run's turns went to.
Labels go to out/labels/phase-<reader>.jsonl. Same evidence as classify.py.
"""
import json
import os
import re
import sys
import threading
from concurrent.futures import ThreadPoolExecutor

HOME = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(HOME, "rig"))
import classify  # noqa: E402

PHASES = ["WRITE", "VERIFY", "LAND", "COORD", "READ", "OTHER"]
SYSTEM = """You are given one RUN of an AI coding agent ("a cell") that was building or changing code. A run is the work one message started: the cell took some turns, calling tools, and went idle. Say which PART of building this run mostly was, by where its turns went.

WRITE   writes or edits source, tests, scripts or documents of the change itself: the turns go to composing the change (edit or write calls, or shell commands that rewrite files), with whatever small checks sit between edits.
VERIFY  runs the builds, tests, linters, gates or trial runs on its change and reads what they said: starts them, waits for them, reads logs and failures, reruns, perhaps a small fixup. The turns go to running and reading, not composing.
LAND    moves a finished change along: commits, pushes, rebases onto main, resolves conflicts, opens or updates the pull request and its description, answers the merge gate, queues, merges, cleans up branches and worktrees.
COORD   settles the change with other cells: reads and answers their messages about it, asks for and gives rulings, reports its state to a lead, keeps its records (journal, standing lines), while the building itself waits.
READ    reads code, history or documentation to understand before changing anything.
OTHER   none of these.

Answer with one line of JSON and nothing else: {"part": "<ONE PART>", "second": "<a second part if a real share of the run was that, else null>"}"""


def parse(text):
    m = re.search(r'"part"\s*:\s*"([A-Z]+)"', text)
    s = re.search(r'"second"\s*:\s*"([A-Z]+)"', text)
    return (m.group(1) if m and m.group(1) in PHASES else None,
            s.group(1) if s and s.group(1) in PHASES else None)


def main():
    reader, which = sys.argv[1], sys.argv[2]
    workers = int(sys.argv[3]) if len(sys.argv) > 3 else 16
    runs = classify.load_runs()
    if which == "build":
        keys = [json.loads(line)["key"] for line in open(os.path.join(HOME, "out/labels/haiku.jsonl"))
                if '"kind": "BUILD"' in line]
    else:
        keys = [k.strip() for k in open(which) if k.strip()]
    path = os.path.join(HOME, "out/labels", f"phase-{reader}.jsonl")
    done = set()
    if os.path.exists(path):
        done = {json.loads(line)["key"] for line in open(path) if '"kind": null' not in line}
    todo = [k for k in dict.fromkeys(keys) if k in runs and k not in done]
    lock = threading.Lock()
    out = open(path, "a")
    spent = [0.0, 0]

    def one(k):
        ans = classify.ask(reader, SYSTEM, classify.evidence(runs[k]), "low", 2000, reader in ("haiku", "sonnet"))
        part, second = parse(ans["text"])
        with lock:
            out.write(json.dumps({"key": k, "kind": part, "second": second, "usd": ans["usd"], "error": ans["error"]}) + "\n")
            out.flush()
            spent[0] += ans["usd"]
            spent[1] += 1
            if spent[1] % 1000 == 0:
                print(reader, spent[1], "of", len(todo), f"${spent[0]:.2f}", flush=True)

    with ThreadPoolExecutor(workers) as pool:
        list(pool.map(one, todo))
    print(reader, "done", spent[1], f"${spent[0]:.2f}")


if __name__ == "__main__":
    main()
