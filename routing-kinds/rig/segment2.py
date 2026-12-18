#!/usr/bin/env python3
"""The second pass: ask Opus to mark only the rare sorts of work in each real session: where each began and ended,
what it was, who brought it, whether it was handed to another session.

  segment.py <key> ...     writes moments/seg/<key>.json

A piece's kind is NOT asked here: the kinds are labelled afterwards by three labellers who do
not see this model's view of it.
"""
import glob, json, os, re, sys
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import llm, render

S = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SYSTEM = """You read a stretch of the log of a coding agent's session and mark only the pieces of work of certain sorts, which are rare and easy to miss.

Each entry opens with a line `### @N ROLE`; N is the entry's number. Mark a piece only if it is one of these:
- a setting or configuration changed: a flag, a pin, a version, a declared value, a line of a config file; not program logic;
- a screenshot or a rendered page looked at for faults;
- a digest or summary of something written for a person: what a thread, a document, a run or a day's work says, in short;
- a report written for someone who was not there: a full account of work or findings;
- a long list of like items worked through one after another (ten or more files, rows, sessions, changes treated the same way);
- a plan or design written for work to come;
- a review of a change or a document, with remarks or a verdict;
- a question answered about a running system, a live machine or production from its logs, metrics or state;
- something found out from documentation, pages or papers: how a thing is done or what a source says.
Mark none of the session's ordinary building, testing, debugging or shepherding of changes. Mark small pieces (two to eight tool calls) as well as large ones, and say for each whether the session handed it to another session (mesh_sprout, hypha or quest with action inoculate or spawn, `mycelium sprout`) or did it itself. If the stretch holds none, answer [].

Answer with JSON only, a list of at most 10 objects, in the order they began:
{"start": N of the entry where the piece begins: the USER or MESH MESSAGE entry that brings it, or, where the session took it up by itself, the first ASSISTANT entry that acts on it,
 "first_act": N of the first ASSISTANT entry that acts on it (the same as start when the session took it up by itself),
 "end": N of the last entry of work on it,
 "what": one or two plain sentences, at most 45 words, saying what was to be done or found out and what for, as the session understood it when it began. Say nothing of how it turned out, how it should be done, who should do it, or what sort of work it is. Name the thing concretely (the file, the fault, the system) so that someone who had read the session so far would know exactly which piece is meant,
 "brought_by": "person" | "peer" | "self",
 "handed_over": true | false,
 "separable": "yes" | "partly" | "no"  (could a fresh session holding the repository and a brief of a few sentences have done it without this session's history?),
 "steps": the number of tool calls the session spent on it, counted}
"""

def chunks(es, limit=330_000):
    part, size = [], 0
    for e in es:
        t = render.show(e, 300)
        if size + len(t) > limit and part:
            yield part
            part, size = [], 0
        part.append(t)
        size += len(t)
    if part:
        yield part

def one(key):
    path = glob.glob(os.path.expanduser("~/.pi/agent/sessions/") + f"*_{key}*.jsonl")[0]
    es = render.entries(path, res_cut=(300, 100))
    for e in es:
        if e["role"] == "peer":
            e["text"] = render.cut(e["text"], 350)
    found, spent = [], 0.0
    for n, part in enumerate(chunks(es)):
        got = llm.ask("opus", SYSTEM, "\n\n".join(part) + "\n\nNow the JSON list, and nothing else.",
                      effort="high", max_tokens=12000)
        spent += got["usd"]
        m = re.search(r"\[.*\]", got["text"], re.S)
        try:
            pieces = json.loads(m.group(0)) if m else []
        except json.JSONDecodeError:
            pieces = []
            print(key, n, "unparsed", got["error"], got["text"][:200], flush=True)
        for p in pieces:
            p["key"], p["chunk"] = key, n
        found += pieces
        print(key, n, len(pieces), round(got["usd"], 2), flush=True)
    json.dump({"key": key, "path": path, "pieces": found, "usd": spent},
              open(f"{S}/moments/seg2/{key}.json", "w"), indent=1)
    return spent

if __name__ == "__main__":
    with ThreadPoolExecutor(6) as pool:
        print("spent", round(sum(pool.map(one, sys.argv[1:])), 2))
