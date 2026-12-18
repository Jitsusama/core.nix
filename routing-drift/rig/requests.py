#!/usr/bin/env python3
"""Rebuild what a summariser saw at each compaction of the week, for replay.

  requests.py [workers]

Walks each session log once, as the money helper's rebuild.py does. At every compaction that
landed in the week it writes one line of out/digest/<i>.jsonl: the summary that was written,
and a digest of the stretch since the compaction before (what arrived, the tools called, a
sample of the calls, files edited, the last reply). For the sampled moments (out/sample.json)
it also writes out/req/<i>.<entry>.json: the standing text, the tools and the conversation
as the log holds it just before the compaction. Both hold session text and stay in the
scratch; out/req is deleted once the replay is read.
"""
import json
import os
import sys
from collections import Counter, defaultdict
from multiprocessing import Pool

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import HOME, index, paths  # noqa: E402

FROM, TO = "2026-12-10T00:00:00", "2026-12-17T00:00:00"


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


def brief_call(b):
    name, a = b.get("name", "?"), b.get("input") or {}
    if name == "bash":
        return "bash: " + str(a.get("command", ""))[:150].replace("\n", " ; "), None
    if name in ("read", "edit", "write"):
        return f"{name}: {a.get('path')}", a.get("path") if name != "read" else None
    if name == "mesh_send":
        return f"mesh_send to={a.get('to')} intent={a.get('intent')}: " + str(a.get("text", ""))[:100].replace("\n", " "), None
    if name == "codemode":
        return "codemode: " + str(a.get("code", ""))[:150].replace("\n", " ; "), None
    return name + ": " + json.dumps(a)[:130], None


def spread(items, n):
    """At most n of items, evenly through them, keeping order."""
    if len(items) <= n:
        return items
    step = len(items) / n
    return [items[int(i * step)] for i in range(n)]


def digest(name, fresh):
    arrived, calls, tools, edited, last, turns = [], [], Counter(), Counter(), "", 0
    for c in fresh:
        if c["role"] == "user":
            arrived.append(c["text"].strip().replace("\n\n", "\n")[:260])
        elif c["role"] == "assistant":
            turns += 1
            texts = []
            for b in c["blocks"]:
                if b["type"] == "tool_use":
                    s, path = brief_call(b)
                    tools[b.get("name", "?")] += 1
                    calls.append(s)
                    if path:
                        edited[path] += 1
                else:
                    texts.append(b["text"])
            if texts:
                last = "\n".join(texts)
    if len(last) > 900:
        last = last[:500] + " … " + last[-350:]
    out = [f"SESSION NAME: {name or '(none)'}", f"TURNS SINCE THE LAST COMPACTION: {turns}",
           f"MESSAGES THAT ARRIVED ({len(arrived)}; a sample, in order):"]
    out += ["  - " + t for t in spread(arrived, 24)]
    out.append("TOOLS CALLED: " + (", ".join(f"{k} x{v}" for k, v in tools.most_common(16)) or "none"))
    out.append(f"CALLS ({len(calls)}; a sample, in order):")
    out += ["  " + s[:180] for s in spread(calls, 70)]
    if edited:
        out.append(f"FILES EDITED ({len(edited)}): " + ", ".join(p for p, _ in edited.most_common(20))[:1200])
    out.append("LAST REPLY: " + (last or "(none)"))
    return "\n".join(out)


def one(job):
    i, sid, path, wanted = job[:4]
    digest_dir, req_dir = job[4:] if len(job) > 4 else ("out/digest", "out/req")
    sections, tools, ctx = {}, {}, []
    fresh_from, name, n = 0, "", 0
    out = open(os.path.join(HOME, digest_dir, f"{i}.jsonl") if digest_dir else os.devnull, "w")
    with open(path, errors="replace") as fh:
        for line in fh:
            head = line[:160]
            if '"type":"session_info"' in head:
                try:
                    name = json.loads(line).get("name") or name
                except Exception:  # noqa: BLE001
                    pass
                continue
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
                    if blocks:
                        ctx.append({"id": e["id"], "role": "assistant", "blocks": blocks})
            elif '"type":"custom_message"' in head:
                e = json.loads(line)
                ctx.append({"id": e["id"], "role": "user", "text": text_of(e.get("content"))})
            elif '"type":"branch_summary"' in head:
                e = json.loads(line)
                ctx.append({"id": e["id"], "role": "user",
                            "text": "[Summary of a branch left behind]\n" + (e.get("summary") or "")})
            elif '"type":"context_edit"' in head:
                e = json.loads(line)
                for j in range(len(ctx) - 1, -1, -1):
                    if ctx[j]["id"] == e.get("targetId"):
                        if e.get("replacement") is None:
                            ctx.pop(j)
                            if j < fresh_from:
                                fresh_from -= 1
                        elif ctx[j]["role"] != "assistant":
                            ctx[j]["text"] = text_of(e["replacement"])
                        break
            elif '"type":"compaction"' in head:
                e = json.loads(line)
                ts = e.get("timestamp", "")
                if FROM <= ts < TO:
                    n += 1
                    out.write(json.dumps({
                        "entry": e["id"], "ts": ts, "had_summary": bool(ctx and ctx[0].get("summary")),
                        "summary": e.get("summary") or "",
                        "summariser": (e.get("details") or {}).get("summariser") if isinstance(e.get("details"), dict) else None,
                        "digest": digest(name, ctx[fresh_from:])}) + "\n")
                    if e["id"] in wanted:
                        json.dump({"session": sid, "entry": e["id"], "name": name,
                                   "had_summary": bool(ctx and ctx[0].get("summary")),
                                   "system": "\n\n".join(v for v in sections.values() if v),
                                   "tools": [{"name": t["name"], "description": t.get("description", ""),
                                              "input_schema": t.get("parameters") or {"type": "object", "properties": {}}}
                                             for t in tools.values()],
                                   "ctx": ctx},
                                  open(os.path.join(HOME, req_dir, f"{i}.{e['id']}.json"), "w"))
                sm = e.get("systemMessage")
                if sm:
                    sections = dict(sm.get("sections") or {})
                    tools = {t["name"]: t for t in sm.get("toolsAdded") or []}
                kept = []
                for j, c in enumerate(ctx):
                    if c["id"] == e.get("firstKeptEntryId"):
                        kept = ctx[j:]
                        break
                ctx = [{"id": e["id"], "role": "user", "summary": True,
                        "text": "[The conversation before this point was compacted into this summary]\n\n" + (e.get("summary") or "")}] + kept
                fresh_from = len(ctx)
                if ts >= TO:
                    break
    out.close()
    return i, n


def main():
    for d in ("out/digest", "out/req"):
        os.makedirs(os.path.join(HOME, d), exist_ok=True)
    wanted = defaultdict(set)
    for x in json.load(open(os.path.join(HOME, "out/sample.json"))):
        wanted[x["session"]].add(x["entry"])
    moments = json.load(open(os.path.join(HOME, "out/moments.json")))
    p = paths()
    jobs = [(i, sid, p[sid], wanted.get(sid, set())) for i, sid in index().items()
            if moments.get(sid, {}).get("moments")]
    jobs.sort(key=lambda j: -os.path.getsize(j[2]))
    total = 0
    with Pool(int(sys.argv[1]) if len(sys.argv) > 1 else 6) as pool:
        for i, n in pool.imap_unordered(one, jobs):
            total += n
            print(i, n, flush=True)
    print("moments", total, "requests", len(os.listdir(os.path.join(HOME, "out/req"))))


if __name__ == "__main__":
    main()
