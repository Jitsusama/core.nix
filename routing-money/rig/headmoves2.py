#!/usr/bin/env python3
"""For each whole rewrite after a tool change that still read its head, say what the provider dropped and how much was added.
  headmoves2.py OUT/toolload.jsonl [all]     counts, paths and tool-free names only, no session text
"""
import glob, json, os, sys
rows = []
for l in open(sys.argv[1]):
    g = json.loads(l)
    first = g["opening"][:1] == ["system"]
    if not first and len(sys.argv) < 3: continue
    for r in g["rows"]:
        if (r["added"] or r["removed"]) and not r["compaction"] and not r["model_changed"] and r["gap"] < 300 and r["write"] - r["grew"] > r["context"] / 2 and r["read"] > 0:
            rows.append((g["session"], first, r))
root = os.path.expanduser("~/.pi/agent/sessions/")
def turn(e):
    u = (e.get("message") or {}).get("usage") or {}
    return e.get("type") == "message" and e["message"].get("role") == "assistant" and (u.get("cacheRead") or 0) + (u.get("cacheWrite") or 0) > 0
def ctx(e):
    u = e["message"].get("usage") or {}
    return (u.get("input") or 0) + (u.get("cacheRead") or 0) + (u.get("cacheWrite") or 0)
def drops(e):
    out = []
    for d in e["message"].get("diagnostics") or []:
        if d.get("type") == "anthropic_input_transformations":
            out += [(t.get("type"), t.get("reason"), t.get("path")) for t in d["details"]["transformations"]]
    return out
def said(d):
    if not d: return "0"
    kinds = sorted({"%s/%s" % (a, b) for a, b, _ in d})
    at = sorted(int(p.split(".")[1]) for _, _, p in d if p and p.split(".")[1].isdigit())
    return "%d %s first m%s last m%s" % (len(d), ",".join(kinds), at[0] if at else "?", at[-1] if at else "?")
def blocks(e):
    m = e.get("message") or {}
    if e.get("type") == "custom_message": return 1
    if e.get("type") != "message": return 0
    if m.get("role") == "system":
        return (1 if m.get("sections") or m.get("content") else 0) + len(m.get("toolsAdded") or []) + len(m.get("toolsRemoved") or [])
    c = m.get("content")
    return len(c) if isinstance(c, list) else 1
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
    k = i - 1
    while k > 0 and ents[k].get("type") != "compaction": k -= 1
    since = sum(1 for e in ents[k:i] if e.get("type") == "message" and e["message"].get("role") in ("user", "assistant", "toolResult"))
    think = sum(1 for e in ents[k:j + 1] if turn(e) for b in e["message"].get("content") or [] if isinstance(b, dict) and b.get("type") == "thinking")
    added = sum(blocks(e) for e in ents[j:i])
    reload = any(str(e.get("customType", "")).startswith(("reload", "session-start", "harness-start")) for e in ents[j:i])
    d0, d1 = drops(ents[j]), drops(ents[i])
    d2 = drops(ents[n]) if n < len(ents) else []
    key = ("drops rose" if len(d1) > len(d0) else "drops same" if len(d1) == len(d0) else "drops fell") + (" reload" if reload else "") + (" over20" if added > 20 else "")
    tally[key] = tally.get(key, 0) + 1
    print("%s %s %s %s | ctx %d -> %d | read %d | blocks added %d | msgs since compaction %d thinking blocks there %d | dropped before: %s | at it: %s | after: %s | %s" % (
        "S" if first else "M", s[:19] + s[-10:-6], r["entry"], r["day"], ctx(ents[j]), r["context"], r["read"], added, since, think, said(d0), said(d1), said(d2), "reload" if reload else "run"))
print("TALLY", sorted(tally.items(), key=lambda kv: -kv[1]))
