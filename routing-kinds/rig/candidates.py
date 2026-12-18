#!/usr/bin/env python3
"""Gather every candidate moment into moments/candidates.json.

H: a real start of another session (mesh_sprout) on this machine, the state cut before the
   session reached for the starting tool. S and K come from the pieces Opus marked in the 29
   real sessions (moments/seg): work the session did itself, large or small. Each carries
   `what` (the pin), `evidence` (what really followed, for the labellers only) and `steps`.
"""
import glob, json, os, re, sys
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import llm, render
S = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

WHAT = """You are given the words one coding-agent session wrote to start another session on a piece of work. Say, in one or two plain sentences of at most 45 words, what piece of work it is: what is to be done or found out, and what for. Name the thing concretely. Say nothing of sessions, cells, helpers, handing over, models, or what sort of work it is, and nothing of how it should be done. Answer with the sentence only."""

def evidence(es, first, end):
    calls = [(e["i"], n, a) for e in es if first <= e["i"] <= end and e["role"] == "assistant" for n, a in e["calls"]]
    show = calls if len(calls) <= 18 else calls[:14] + [None] + calls[-4:]
    lines = [("…" if c is None else f"{c[1]} {render.cut(json.dumps(c[2], ensure_ascii=False), 170)}") for c in show]
    said = [e["text"] for e in es if first <= e["i"] <= end and e["role"] == "assistant" and e["text"]]
    return "\n".join(lines) + ("\n\nIts last words on it:\n" + render.cut(said[-1], 700) if said else ""), len(calls)

def main():
    out, cache = [], {}
    def entries(path):
        if path not in cache:
            cache[path] = render.entries(path)
        return cache[path]
    # H: real starts.
    hs = [{"file": h["parent_file"], "line": h["line"], "words": h["words"], "via": h["via"], "child": h["child"]}
          for h in json.load(open(f"{S}/moments/h-all.json"))]
    def what_of(h):
        got = llm.ask("opus", WHAT, h["words"][:6000], effort="medium", max_tokens=600)
        return got["text"].strip()
    with ThreadPoolExecutor(8) as pool:
        whats = list(pool.map(what_of, hs))
    for n, (h, what) in enumerate(zip(hs, whats)):
        path = os.path.expanduser("~/.pi/agent/sessions/") + f"{h['file']}"
        es = entries(path)
        stop = h["line"]
        # Back over the turns that reached for the starting tool, so the state gives no start away.
        prior = [e for e in es if e["i"] < stop and e["role"] == "assistant"][-5:]
        for e in prior:
            if any((nm == "tool_search" and re.search("sprout", json.dumps(a))) or nm == "mesh_sprout"
                   or (nm == "codemode" and "mesh_sprout" in json.dumps(a)) for nm, a in e["calls"]):
                stop = e["i"]
                break
        out.append({"id": f"h{n:02d}", "type": "H", "key": h["file"][25:38], "path": path, "cut": stop, "what": what, "child": h["child"],
                    "evidence": "The session gave this piece to a new session, with the words below. Label the work the NEW session is asked to do, by what most of its steps will be; the act of handing it over is not the work, and is never `lead`.\n" + render.cut(h["words"], 2600, 300),
                    "steps": None, "words": h["words"]})
    # S and K: pieces the session did itself.
    n = 0
    for f in sorted(glob.glob(f"{S}/moments/seg/*.json")):
        d = json.load(open(f))
        es = entries(d["path"])
        for p in d["pieces"]:
            try:
                first, end = int(p["first_act"]), int(p["end"])
            except (KeyError, TypeError, ValueError):
                continue
            if p.get("handed_over") or end < first:
                continue
            ev, counted = evidence(es, first, end)
            out.append({"id": f"p{n:03d}", "type": "P", "key": d["key"], "path": d["path"], "cut": first, "what": p["what"],
                        "evidence": "What the session then did on it (tool calls, cut):\n" + ev,
                        "steps": p.get("steps"), "span_calls": counted, "brought_by": p.get("brought_by"),
                        "separable_opus": p.get("separable"), "end": end})
            n += 1
    json.dump(out, open(f"{S}/moments/candidates.json", "w"), indent=1)
    print(len(out), sum(1 for o in out if o["type"] == "H"))

if __name__ == "__main__":
    main()
