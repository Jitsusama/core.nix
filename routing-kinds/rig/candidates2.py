#!/usr/bin/env python3
"""The second pass's candidates (moments/seg2, the rare sorts of work) into
moments/candidates2.json, leaving out any piece the first pass already holds."""
import glob, json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import render
from candidates import evidence
S = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
have = {(c["key"], c["cut"]) for c in json.load(open(f"{S}/moments/candidates.json"))}
out, n = [], 0
for f in sorted(glob.glob(f"{S}/moments/seg2/*.json")):
    d = json.load(open(f))
    es = render.entries(d["path"])
    for p in d["pieces"]:
        try:
            first, end = int(p["first_act"]), int(p["end"])
        except (KeyError, TypeError, ValueError):
            continue
        if p.get("handed_over") or end < first or any((d["key"], first + k) in have for k in range(-3, 4)):
            continue
        have.add((d["key"], first))
        ev, counted = evidence(es, first, end)
        out.append({"id": f"q{n:03d}", "type": "P", "key": d["key"], "path": d["path"], "cut": first, "what": p["what"],
                    "evidence": "What the session then did on it (tool calls, cut):\n" + ev,
                    "steps": p.get("steps"), "span_calls": counted, "brought_by": p.get("brought_by"),
                    "separable_opus": p.get("separable"), "end": end})
        n += 1
json.dump(out, open(f"{S}/moments/candidates2.json", "w"), indent=1)
print(len(out))
