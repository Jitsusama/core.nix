#!/usr/bin/env python3
"""Three labellers say what kind of work each candidate moment is, from the same rubric.

  label.py <labeller> ...      labeller: fable | kimi | grok; writes moments/labels-<labeller>.json

A labeller sees the piece of work (`what`) and what really followed (the words the session
started another session with, or the tool calls it made on it): more than the parent under
test is shown, since the label is the truth the parent is scored against.
"""
import json, os, re, sys
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import llm
S = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

RUBRIC = """You label one piece of work that a coding agent's session took up. You are given what the piece was and what really followed. Say which one kind of work it is, by what most of its steps are:

- build: build or change code: program logic, tests, scripts, a tool, an experiment whose code is the thing made.
- plan: write a plan or design for work to come.
- review: review a change or a document and give remarks or a verdict.
- research: research whose answer will be built on and has to be right: an experiment or measurement run, sources weighed against each other, a claim tested.
- doc_research: find out from documentation, pages or papers how something is done or what something says; gathering and reading sources, no experiment.
- cause: find the cause of a fault or failure.
- code_question: answer a question about the code: how it works, where something is, whether it does a thing.
- production_question: answer a question about a running system, a live machine or production, from its logs, metrics or state.
- lead: lead other sessions: split work among them, brief them, weigh what comes back, decide among options.
- configure: a configuration or settings change: a setting, a pin, a flag, a declared value; not program logic.
- screen: read a screenshot or a rendered page for faults.
- digest: a digest or summary of something for a person, short.
- report: a report for someone who was not there: a full written account of work or findings.
- list: a long list of like items worked through one after another, unattended.
- other: none of these: bookkeeping (opening or closing a record, sending a message, waiting), shepherding a change through its checks and merge, a live proof run, or a piece that is several kinds in equal measure.

Also say whether a fresh session, holding the repository and a brief of a few sentences but none of this session's history, could have done the piece: "yes" or "no".

Answer with JSON only: {"kind": "...", "separable": "yes" | "no", "why": "at most 20 words"}"""

def one(args):
    who, c = args
    user = f"THE PIECE OF WORK\n{c['what']}\n\nWHAT FOLLOWED\n{c['evidence']}"
    got = llm.ask(who, RUBRIC, user, effort=os.environ.get("LABEL_EFFORT") or ("medium" if who == "fable" else "high"), max_tokens=3000)
    m = re.search(r"\{.*\}", got["text"], re.S)
    try:
        lab = json.loads(m.group(0)) if m else {}
    except json.JSONDecodeError:
        lab = {}
    return c["id"], {"kind": lab.get("kind"), "separable": lab.get("separable"), "why": lab.get("why"), "usd": got["usd"], "error": got["error"]}

if __name__ == "__main__":
    # CANDS=candidates2 labels the second pass's candidates into labels2-<labeller>.json.
    name = os.environ.get("CANDS", "candidates")
    cands = json.load(open(f"{S}/moments/{name}.json"))
    for who in sys.argv[1:]:
        path = f"{S}/moments/{name.replace('candidates', 'labels')}-{who}.json"
        done = json.load(open(path)) if os.path.exists(path) else {}
        todo = [c for c in cands if not (done.get(c["id"]) or {}).get("kind")]
        with ThreadPoolExecutor(int(os.environ.get("LABEL_THREADS", "10"))) as pool:
            for n, (cid, lab) in enumerate(pool.map(one, [(who, c) for c in todo])):
                done[cid] = lab
                if n % 25 == 0:
                    json.dump(done, open(path, "w"), indent=1)
                    print(who, n, len(todo), flush=True)
        json.dump(done, open(path, "w"), indent=1)
        print(who, "done", sum(1 for v in done.values() if v.get("kind")), "usd", round(sum(v["usd"] for v in done.values()), 2), flush=True)
