#!/usr/bin/env python3
"""Count what a tool loaded mid-session costs in cache rewritten.

  toolload.py

Walks the week's session logs (db/paths.json, and any log written to since 16 December). A turn
counts when the tool list changed since the turn before (a system message with toolsAdded or
toolsRemoved), with no compaction and no change of model between. Rewritten tokens are the turn's
cache write less what the context grew by. Writes out/toolload.jsonl (counts only).
"""
import glob
import json
import os
import re
from datetime import datetime
from multiprocessing import Pool

HOME = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
STAMP = re.compile(r'"timestamp":"(\d{4}-\d\d-\d\dT[\d:.]+Z)"')
WRITE = {"claude-fable-5-2": 13.44, "claude-fable-5-1": 13.44, "claude-opus-5-5": 6.72, "claude-sonnet-5-5": 2.52, "claude-haiku-5-5": 0.168}


def when(s):
    return datetime.strptime(s, "%Y-%m-%dT%H:%M:%S.%fZ").timestamp()


def walk(path):
    rows, opening, opened = [], [], False
    prev_ctx, prev_at, model = None, None, None
    pend = None  # what stood between two turns
    searched = skill = False
    since = {"compaction": 0, "loaded": 0, "start": 0}  # tool changes since each

    def fresh():
        return {"added": 0, "removed": 0, "system": 0, "compaction": 0, "model": 0, "names": [], "gone": [], "loaded": 0}

    pend = fresh()
    for line in open(path, errors="replace"):
        head = line[:200]
        if '"type":"message"' in head:
            m = STAMP.search(line[:400])
            if '"role":"assistant"' in line[:600]:
                if not opened:
                    opened = True
                if m and m.group(1) < "2026-12-09":
                    # Before the week: keep only the context it left. Cheap: no parse unless near.
                    if m.group(1) < "2026-12-08":
                        prev_ctx, prev_at, pend = None, None, fresh()
                        searched = skill = False
                        continue
                d = json.loads(line)
                msg = d["message"]
                u = msg.get("usage") or {}
                ctx = (u.get("input") or 0) + (u.get("cacheRead") or 0) + (u.get("cacheWrite") or 0)
                at = when(d["timestamp"])
                calls = [c for c in msg.get("content") or [] if isinstance(c, dict) and c.get("type") == "toolCall"]
                if ctx:
                    if d["timestamp"] >= "2026-12-10" and prev_ctx and (pend["added"] or pend["removed"] or searched or skill):
                        write = u.get("cacheWrite") or 0
                        rows.append({"session": os.path.basename(path), "cell": path.split("/")[-2][-8:-2], "entry": d["id"], "day": d["timestamp"][:10],
                                     "model": msg.get("model"), "context": ctx, "write": write, "read": u.get("cacheRead") or 0,
                                     "grew": max(0, ctx - prev_ctx), "gap": at - prev_at, **{k: pend[k] for k in ("added", "removed", "system", "compaction")}, "model_changed": pend["model"],
                                     "removed_names": pend["gone"][:6],
                                     "nth": dict(since), "loaded_between": pend["loaded"],
                                     "names": pend["names"][:6], "searched": searched, "skill": skill})
                    prev_ctx, prev_at, pend = ctx, at, fresh()
                    searched = any(c.get("name") == "tool_search" for c in calls)
                    skill = any(c.get("name") == "read" and "SKILL.md" in json.dumps(c.get("arguments") or {}) for c in calls)
            elif '"role":"system"' in line[:600]:
                if not opened:
                    opening.append("system")
                d = json.loads(line)
                msg = d["message"]
                a, r = msg.get("toolsAdded") or [], msg.get("toolsRemoved") or []
                if a or r:
                    for k in since:
                        since[k] += 1
                pend["added"] += len(a)
                pend["removed"] += len(r)
                pend["names"] += [x.get("name") if isinstance(x, dict) else x for x in a]
                pend["gone"] += [x.get("name") if isinstance(x, dict) else x for x in r]
                if msg.get("sections") or msg.get("content"):
                    pend["system"] += 1
            elif not opened and '"role":"user"' in line[:600]:
                opening.append("user")
        elif '"type":"custom_message"' in head:
            if not opened:
                k = re.search(r'"customType":"([^"]+)"', line[:400])
                opening.append("custom:" + (k.group(1) if k else "?"))
        elif '"type":"compaction"' in head:
            pend["compaction"] += 1
            since["compaction"] = 0
        elif '"customType":"harness-loaded"' in line[:400]:
            pend["loaded"] += 1
            since["loaded"] = 0
        elif '"type":"model_change"' in head and opened:
            pend["model"] += 1
    return {"session": os.path.basename(path), "cell": path.split("/")[-2][-8:-2], "opening": opening, "rows": rows}


def main():
    paths = set(json.load(open(os.path.join(HOME, "db/paths.json"))).values())
    root = os.path.expanduser("~/.pi/agent/sessions/")
    for p in glob.glob(root + "*.jsonl") + glob.glob(root + "*/*.jsonl"):
        if os.path.getmtime(p) > datetime(2026, 12, 16).timestamp():
            paths.add(p)
    with Pool(8) as pool:
        got = pool.map(walk, sorted(paths), chunksize=1)
    with open(os.path.join(HOME, "out/toolload.jsonl"), "w") as f:
        for g in got:
            f.write(json.dumps(g) + "\n")
    print("sessions", len(got), "rows", sum(len(g["rows"]) for g in got))


if __name__ == "__main__":
    main()
