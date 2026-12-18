#!/usr/bin/env python3
"""No choice by the cell at all, taken one step further: a small model reads the piece of work
as it arrives and says whether it stays or goes to a new cell, and of which kind.

  gate.py <wording>      every moment that is not a real hand-over, for each parent's own kind;
                         writes runs/gate-<wording>.json and prints how often it is right

The small model sees the piece's one or two sentences and the last of the session's turns (about
3,000 characters), not the whole session.
"""
import collections, json, os, re, sys
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import arms, sim, state, haiku

def system(wording, parent):
    lines = "\n".join(f"- {k}: {line}" for k, (line, _) in arms.WORDINGS[wording].items())
    own = " or ".join(arms.own_kinds(wording, parent))
    return (f"A working session whose own kind of work is `{own}` has a next piece of work in its hands. Say whether the piece stays with the session or goes to a new session, and of which kind. The kinds:\n\n"
            + lines + "\n\nThe piece goes to a new session only where all three hold: it is more than a few steps of work; its kind is not the session's own; and a brief of a few"
            " sentences could carry it. A few steps' work, work of the session's own kind, or work that needs what the session holds, stays.\n\n"
            "Answer with `keep`, or with `hand` and the kind's name, nothing else.")

# A second wording of the gate: it leans to keeping, and names what a few steps looks like.
STRICT = ("\n\nLean to `keep`. Most pieces stay: an answer to a peer, a check of one thing, a fix of a few lines, a note, a short report of work"
          " the session itself did, a setting changed, are all a few steps and stay whatever their kind. Only a piece that will plainly take a session"
          " of its own (reading many files, a run of experiments, a build with its tests) and that a stranger could do from a brief goes.")
GATE_MODEL = os.environ.get("GATE_MODEL", haiku.HAIKU)
VARIANT = os.environ.get("GATE", "")

def tail(moment, chars=3000):
    out = []
    for u in state.units(moment["path"], moment["cut"], budget=8000):
        if u[0] == "user":
            out.append("USER: " + u[1])
        elif u[0] == "assistant":
            out.append("SESSION: " + u[1] + "".join(f"\n  [calls {name}]" for _, name, _ in u[2]))
    return "\n".join(out)[-chars:]

def decide(moment, wording, parent):
    user = "The last of the session's turns:\n" + tail(moment) + "\n\nThe next piece of work: " + moment["what"]
    text = system(wording, parent)
    if "strict" in VARIANT:
        text = text.replace("\n\nAnswer with", STRICT + "\n\nAnswer with")
    body = {"model": GATE_MODEL, "max_tokens": 40, "thinking": {"type": "disabled"},
            "system": [{"type": "text", "text": text}], "messages": [{"role": "user", "content": user}]}
    if GATE_MODEL != haiku.HAIKU:
        body.update({"max_tokens": 3000, "thinking": {"type": "adaptive"}, "output_config": {"effort": "low"}})
    r = sim.post("/apis/anthropic/v1/messages", body, {"anthropic-version": "2023-06-01"})
    said = "".join(b.get("text", "") for b in r["content"] if b["type"] == "text").strip().strip("`.'\" ").lower()
    kind = next((k for k in arms.WORDINGS[wording] if re.search(rf"\b{k}\b", said)), None) if "hand" in said else None
    u = r["usage"]
    return {"said": said, "kind": kind, "input": u.get("input_tokens", 0), "output": u.get("output_tokens", 0)}

if __name__ == "__main__":
    wording = sys.argv[1]
    ms = [m for m in json.load(open(f"{sim.S}/moments/set.json")) if m["type"] != "H"]
    path = f"{sim.S}/runs/gate-{wording}{("-" + VARIANT) if VARIANT else ""}.json"
    out = json.load(open(path)) if os.path.exists(path) else {}
    jobs = [(m, p) for m in ms for p in ("fable", "opus", "astra") if f"{p}/{m['id']}" not in out]
    with ThreadPoolExecutor(12) as pool:
        for (m, p), got in zip(jobs, pool.map(lambda j: decide(j[0], wording, j[1]), jobs)):
            out[f"{p}/{m['id']}"] = got
    json.dump(out, open(path, "w"), indent=1)
    for p in ("fable", "opus", "astra"):
        t = collections.Counter()
        for m in ms:
            got, want = out[f"{p}/{m['id']}"], arms.FINE[m["fine"]]
            to_hand = m["type"] == "S" and want != arms.OWN[p]
            if to_hand:
                t["to hand"] += 1
                t["handed, right kind" if got["kind"] and arms.WORDINGS[wording][got["kind"]][1] == want else ("handed, wrong kind" if got["kind"] else "kept, should hand")] += 1
            else:
                t["to keep " + m["type"]] += 1
                t["handed, should keep " + m["type"]] += bool(got["kind"])
        print(p, dict(t))
    tok = list(out.values())
    print("mean input", round(sum(t["input"] for t in tok) / len(tok)), "usd a decision", round(sum(t["input"] * 0.084 + t["output"] * 0.42 for t in tok) / len(tok) / 1e6, 6))
