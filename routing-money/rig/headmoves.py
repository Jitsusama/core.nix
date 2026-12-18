#!/usr/bin/env python3
"""For each whole rewrite after a tool change (toolload.jsonl), say what stood between the two turns.
  headmoves.py OUT/toolload.jsonl [all]     names and counts only, no session text
"""
import glob, json, os, sys
rows = []
for l in open(sys.argv[1]):
    g = json.loads(l)
    first = g["opening"][:1] == ["system"]
    if not first and len(sys.argv) < 3: continue
    for r in g["rows"]:
        if (r["added"] or r["removed"]) and not r["compaction"] and not r["model_changed"] and r["gap"] < 300 and r["write"] - r["grew"] > r["context"] / 2:
            rows.append((g["session"], first, r))
root = os.path.expanduser("~/.pi/agent/sessions/")
def nm(xs): return [x.get("name") if isinstance(x, dict) else x for x in xs or []]
def usage(e):
    u = e["message"].get("usage") or {}
    return "r%d w%d" % (u.get("cacheRead") or 0, u.get("cacheWrite") or 0)
def turn(e): return e.get("type") == "message" and e["message"].get("role") == "assistant" and ((e["message"].get("usage") or {}).get("cacheRead") or 0) + ((e["message"].get("usage") or {}).get("cacheWrite") or 0) > 0
print("rows", len(rows))
tally = {}
for s, first, r in rows:
    p = (glob.glob(root + s) + glob.glob(root + "*/" + s) + [None])[0]
    if not p: print("NO LOG", s); continue
    ents = [json.loads(l) for l in open(p, errors="replace") if l.strip()]
    i = next((k for k, e in enumerate(ents) if e.get("id") == r["entry"]), None)
    if i is None: print("NO ENTRY", s, r["entry"]); continue
    j = i - 1
    while j > 0 and not turn(ents[j]): j -= 1
    n = i + 1
    while n < len(ents) and not turn(ents[n]): n += 1
    loaded = sum(1 for e in ents[:i] if e.get("customType") == "harness-loaded")
    comp = sum(1 for e in ents[:i] if e.get("type") == "compaction")
    cls = []
    between = []
    for e in ents[j + 1:i]:
        t, m = e.get("type"), e.get("message") or {}
        if t == "message" and m.get("role") == "system":
            a, g = nm(m.get("toolsAdded")), nm(m.get("toolsRemoved"))
            both = sorted(set(a) & set(g))
            sec = [x.get("name") or x.get("id") or "?" if isinstance(x, dict) else x for x in m.get("sections") or []]
            between.append("SYS +%d%s -%d%s both%s sec%s%s" % (len(a), a[:5], len(g), g[:5], both[:6], sec[:6], " content" if m.get("content") else ""))
            cls.append("hidden-name" if "quest" in g and "hypha" in a else "swap" if both else "take" if g and not a else "add" if a and not g else "mixed" if a or g else "text")
        elif t == "message": between.append(m.get("role"))
        elif t == "custom": between.append("c:" + str(e.get("customType")))
        else: between.append(str(t))
    short = []
    for b in between:
        if short and short[-1][0] == b: short[-1][1] += 1
        else: short.append([b, 1])
    key = ("+".join(cls) or "none") + (" read0" if r["read"] == 0 else " read>0") + (" after-reload" if any(b[0].startswith("c:reload") for b in short) else "")
    tally[key] = tally.get(key, 0) + 1
    print("%s %s %s %s ctx%d w%d r%d grew%d gap%d | before %s after %s | loads %d comps %d | %s | %s" % (
        "S" if first else "M", s[:19] + s[-10:-6], r["entry"], "+".join(cls) or "none", r["context"], r["write"], r["read"], r["grew"], r["gap"],
        usage(ents[j]), usage(ents[n]) if n < len(ents) else "-", loaded, comp,
        "srch" if r["searched"] else "skill" if r["skill"] else "harness", " ".join(b if c == 1 else "%s*%d" % (b, c) for b, c in short)))
print("TALLY", sorted(tally.items(), key=lambda kv: -kv[1]))
