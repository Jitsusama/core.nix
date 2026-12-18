#!/usr/bin/env python3
"""Rebuild the real request a watcher's wake was answered from, for replay on other models.

  rebuild.py <keys-file> [points]

For each run named (a wake), walks its session log in order and keeps what the model was
sent at each of the run's turns (the first three and the last): the standing text, the tools
declared, and the conversation as the log holds it since the last compaction. Writes
out/replay/req/<run>.json with the raw context up to the run's last kept turn, where each
turn cuts it, and what Fable really answered there. The files hold session text: they stay
in the scratch and are deleted after the replay.
"""
import json
import os
import sys
from collections import defaultdict

HOME = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def text_of(content):
    if isinstance(content, str):
        return content
    out = []
    for c in content or []:
        if isinstance(c, dict):
            if c.get("type") == "text":
                out.append(c.get("text", ""))
            elif c.get("type") == "image":
                out.append("[an image]")
    return "\n".join(out)


def answer_of(m):
    blocks = []
    for c in m.get("content") or []:
        if c.get("type") == "text" and c.get("text"):
            blocks.append({"type": "text", "text": c["text"]})
        elif c.get("type") == "toolCall":
            blocks.append({"type": "tool_use", "id": c.get("id"), "name": c.get("name"),
                           "input": c.get("arguments") if isinstance(c.get("arguments"), dict) else {}})
    return blocks


def one_session(sid, path, wakes, out_dir):
    """wakes: run key -> ordered entry ids of the turns to keep."""
    want = {}
    for run, ids in wakes.items():
        for i, eid in enumerate(ids):
            want[eid] = (run, i, len(ids))
    sections, tools, ctx = {}, {}, []
    open_wakes = {}
    left = len(wakes)
    with open(path, errors="replace") as fh:
        for line in fh:
            head = line[:160]
            if '"type":"custom",' in head or '"type":"usage"' in head or '"type":"session' in head:
                continue
            if '"type":"message"' in head:
                e = json.loads(line)
                m = e["message"]
                role = m.get("role")
                if role == "system":
                    sections.update(m.get("sections") or {})
                    for t in m.get("toolsAdded") or []:
                        tools[t["name"]] = t
                    for t in m.get("toolsRemoved") or []:
                        tools.pop(t.get("name"), None)
                elif role == "user":
                    ctx.append({"id": e["id"], "role": "user", "text": text_of(m.get("content"))})
                elif role == "toolResult":
                    ctx.append({"id": e["id"], "role": "result", "call": m.get("toolCallId"),
                                "text": text_of(m.get("content")), "error": bool(m.get("isError"))})
                elif role == "assistant":
                    blocks = answer_of(m)
                    if e["id"] in want:
                        run, i, n = want[e["id"]]
                        w = open_wakes.setdefault(run, {"cuts": [], "real": [], "ids": []})
                        w["cuts"].append(len(ctx))
                        w["real"].append(blocks)
                        w["ids"].append(e["id"])
                        if i == n - 1:
                            dump(run, sid, sections, tools, ctx, w, out_dir)
                            open_wakes.pop(run)
                            left -= 1
                            if left == 0 and not open_wakes:
                                return
                    if blocks:
                        ctx.append({"id": e["id"], "role": "assistant", "blocks": blocks})
            elif '"type":"custom_message"' in head:
                e = json.loads(line)
                ctx.append({"id": e["id"], "role": "user", "text": text_of(e.get("content"))})
            elif '"type":"branch_summary"' in head:
                e = json.loads(line)
                ctx.append({"id": e["id"], "role": "user", "text": "[Summary of a branch left behind]\n" + (e.get("summary") or "")})
            elif '"type":"context_edit"' in head:
                e = json.loads(line)
                for j in range(len(ctx) - 1, -1, -1):
                    if ctx[j]["id"] == e.get("targetId"):
                        if e.get("replacement") is None:
                            ctx.pop(j)
                            for w in open_wakes.values():
                                w["cuts"] = [c - 1 if c > j else c for c in w["cuts"]]
                        elif ctx[j]["role"] != "assistant":
                            ctx[j]["text"] = text_of(e["replacement"])
                        break
            elif '"type":"compaction"' in head:
                e = json.loads(line)
                # A compaction inside a wake ends it at the turns kept so far.
                for run, w in list(open_wakes.items()):
                    dump(run, sid, sections, tools, ctx, w, out_dir)
                    left -= 1
                    want = {k: v for k, v in want.items() if v[0] != run}
                open_wakes.clear()
                sm = e.get("systemMessage")
                if sm:
                    sections = dict(sm.get("sections") or {})
                    tools = {t["name"]: t for t in sm.get("toolsAdded") or []}
                kept = []
                for j, c in enumerate(ctx):
                    if c["id"] == e.get("firstKeptEntryId"):
                        kept = ctx[j:]
                        break
                ctx = [{"id": e["id"], "role": "user",
                        "text": "[The conversation before this point was compacted into this summary]\n\n" + (e.get("summary") or "")}] + kept


def dump(run, sid, sections, tools, ctx, w, out_dir):
    last = w["cuts"][-1]
    json.dump({"run": run, "session": sid, "system": "\n\n".join(v for v in sections.values() if v),
               "tools": [{"name": t["name"], "description": t.get("description", ""),
                          "input_schema": t.get("parameters") or {"type": "object", "properties": {}}}
                         for t in tools.values()],
               "ctx": ctx[:last], "cuts": w["cuts"], "real": w["real"], "ids": w["ids"]},
              open(os.path.join(out_dir, f"{run}.json"), "w"))


def main():
    import sqlite3
    from multiprocessing import Pool
    keys = [k.strip() for k in open(sys.argv[1]) if k.strip()]
    index = json.load(open(os.path.join(HOME, "db/session-index.json")))
    paths = json.load(open(os.path.join(HOME, "db/paths.json")))
    db = sqlite3.connect(os.path.join(HOME, "db/week.db"))
    out_dir = os.path.join(HOME, "out/replay/req")
    os.makedirs(out_dir, exist_ok=True)
    by_session = defaultdict(dict)
    for k in keys:
        ids = [e for (e,) in db.execute("select entry from turns where run = ? and kind = 'assistant' order by ts", (k,))]
        # The first three turns of a wake and its last.
        by_session[k.split(".")[0]][k] = ids if len(ids) <= 4 else ids[:3] + ids[-1:]
    jobs = [(index[i], paths[index[i]], wakes, out_dir) for i, wakes in by_session.items()]
    with Pool(8) as pool:
        pool.starmap(one_session, jobs)
    print("wakes", len(keys), "files", len(os.listdir(out_dir)))


if __name__ == "__main__":
    main()
