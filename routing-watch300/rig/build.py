#!/usr/bin/env python3
"""Cut the watch session's log into passes and keep what the model was sent at every turn.

  build.py <log.jsonl> <out-dir> [passes=300]

A pass is one wake and the turns the session ran until it rested (an answer that ends the
run). The newest N whole passes are kept. The log is walked in order, as 03JP96's
rebuild.py walks it: the standing text, the tools declared, and the conversation since the
last compaction. The stretch between two compactions is a chain: its entries are written
once, and each turn says where it cuts them, so a replay can ask the turns in order and
read the chain from the provider's cache. Writes <out>/chains/<n>.json (session text; it
stays in the scratch) and <out>/passes.json (counts only).
"""
import json
import os
import sys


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


def main():
    path, out_dir = sys.argv[1], sys.argv[2]
    keep = int(sys.argv[3]) if len(sys.argv) > 3 else 300
    os.makedirs(os.path.join(out_dir, "chains"), exist_ok=True)
    sections, tools = {}, {}
    versions = []            # (system text, tools) as they stood at some turn
    chains = []              # each: {"ctx": [...], "turns": [...], "edits": n}
    chain = {"ctx": [], "turns": [], "edits": 0}
    chains.append(chain)
    passes = []              # each: {"turns": [(chain, index)], "woke": kind, ...}
    cur = None               # the pass being run
    woke = None              # what last arrived while the session rested

    def version():
        system = "\n\n".join(v for v in sections.values() if v)
        tl = [{"name": t["name"], "description": t.get("description", ""),
               "input_schema": t.get("parameters") or {"type": "object", "properties": {}}} for t in tools.values()]
        key = json.dumps([system, tl], sort_keys=True)
        for i, (k, _, _) in enumerate(versions):
            if k == key:
                return i
        versions.append((key, system, tl))
        return len(versions) - 1

    with open(path, errors="replace") as fh:
        for line in fh:
            head = line[:160]
            if '"type":"custom",' in head or '"type":"usage"' in head or '"type":"session' in head:
                continue
            ctx = chain["ctx"]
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
                    if cur is None:
                        woke = "own job" if "background work is reporting" in ctx[-1]["text"][:200] else "typed or other"
                elif role == "toolResult":
                    ctx.append({"id": e["id"], "role": "result", "call": m.get("toolCallId"),
                                "text": text_of(m.get("content")), "error": bool(m.get("isError"))})
                elif role == "assistant":
                    blocks = answer_of(m)
                    if cur is None:
                        cur = {"turns": [], "woke": woke, "start": e.get("timestamp")}
                    u = m.get("usage") or {}
                    chain["turns"].append({"id": e["id"], "cut": len(ctx), "real": blocks, "version": version(),
                                           "pass": len(passes), "stop": m.get("stopReason"), "model": m.get("model"),
                                           "ts": e.get("timestamp"),
                                           "usage": {k: u.get(k, 0) for k in ("input", "output", "cacheRead", "cacheWrite")}})
                    cur["turns"].append((len(chains) - 1, len(chain["turns"]) - 1))
                    if blocks:
                        ctx.append({"id": e["id"], "role": "assistant", "blocks": blocks})
                    # An answer cut off (a compaction, a reload, a fault) rests nothing: the wake's
                    # work carries on in the turns that follow, so the pass stays open.
                    if m.get("stopReason") == "stop":
                        cur["end"] = e.get("timestamp")
                        passes.append(cur)
                        cur, woke = None, None
            elif '"type":"custom_message"' in head:
                e = json.loads(line)
                ctx.append({"id": e["id"], "role": "user", "text": text_of(e.get("content"))})
                if cur is None and e.get("customType") in ("mesh", "job-results"):
                    woke = "a peer's message" if e.get("customType") == "mesh" else "own job"
            elif '"type":"branch_summary"' in head:
                e = json.loads(line)
                ctx.append({"id": e["id"], "role": "user", "text": "[Summary of a branch left behind]\n" + (e.get("summary") or "")})
            elif '"type":"context_edit"' in head:
                e = json.loads(line)
                chain["edits"] += 1
                for j in range(len(ctx) - 1, -1, -1):
                    if ctx[j]["id"] == e.get("targetId"):
                        if e.get("replacement") is None:
                            ctx.pop(j)
                            for t in chain["turns"]:
                                if t["cut"] > j:
                                    t["cut"] -= 1
                        elif ctx[j]["role"] != "assistant":
                            ctx[j]["text"] = text_of(e["replacement"])
                        break
            elif '"type":"compaction"' in head:
                e = json.loads(line)
                sm = e.get("systemMessage")
                if sm:
                    sections = dict(sm.get("sections") or {})
                    tools = {t["name"]: t for t in sm.get("toolsAdded") or []}
                kept = []
                for j, c in enumerate(ctx):
                    if c["id"] == e.get("firstKeptEntryId"):
                        kept = ctx[j:]
                        break
                chain = {"ctx": [{"id": e["id"], "role": "user",
                                  "text": "[The conversation before this point was compacted into this summary]\n\n" + (e.get("summary") or "")}] + kept,
                         "turns": [], "edits": 0}
                chains.append(chain)

    first = len(passes) - keep
    used = sorted({c for p in passes[first:] for c, _ in p["turns"]})
    index = []
    for n in used:
        c = chains[n]
        turns = [t for t in c["turns"] if t["pass"] >= first]
        if not turns:
            continue
        vs = sorted({t["version"] for t in turns})
        json.dump({"chain": n, "ctx": c["ctx"][:max(t["cut"] for t in turns)],
                   "turns": [{**t, "pass": t["pass"] - first} for t in turns],
                   "versions": {str(v): {"system": versions[v][1], "tools": versions[v][2]} for v in vs}},
                  open(os.path.join(out_dir, "chains", f"{n}.json"), "w"))
        index.append({"chain": n, "turns": len(turns), "edits": c["edits"], "versions": len(vs),
                      "chars": sum(len(json.dumps(x)) for x in c["ctx"][:max(t["cut"] for t in turns)])})
    rows = []
    for i, p in enumerate(passes[first:]):
        ts = [chains[c]["turns"][j] for c, j in p["turns"]]
        rows.append({"pass": i, "woke": p["woke"], "start": p["start"], "end": p.get("end"),
                     "cut_off": sum(1 for t in ts if t["stop"] not in ("toolUse", "stop")),
                     "turns": [t["id"] for t in ts], "chains": sorted({c for c, _ in p["turns"]}),
                     "models": sorted({t["model"] for t in ts}),
                     "usage": [t["usage"] for t in ts]})
    json.dump({"passes": rows, "chains": index, "all_passes": len(passes)}, open(os.path.join(out_dir, "passes.json"), "w"))
    print("passes in the log", len(passes), "kept", len(rows), "chains", len(index), "turns", sum(len(r["turns"]) for r in rows))


if __name__ == "__main__":
    main()
