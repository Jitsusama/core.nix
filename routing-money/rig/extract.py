#!/usr/bin/env python3
"""Cut each session log of the week into runs and keep the evidence a classifier reads.

A run is the work one message started: it opens at the first message (typed, a peer's, a
background job's report, an hourly card) that arrives after the cell went idle (its last
answer did not stop for a tool), and holds every turn until the cell goes idle again.
Writes, per session, out/runs/<n>.jsonl (one run a line, with text: stays on the machine)
and out/turnmap/<n>.tsv (entry id of each billed turn -> run key).
"""
import json
import os
import re
import sys
from collections import Counter
from multiprocessing import Pool

HOME = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
FROM, TO = "2026-12-10T00:00:00", "2026-12-17T00:00:00"
STAMP = re.compile(r'"timestamp":"(2026-12-\d\dT[\d:.]+Z)"')


def stamp_of(line):
    m = STAMP.search(line[:220]) or STAMP.search(line[-160:])
    return m.group(1) if m else None


def text_of(content):
    if isinstance(content, str):
        return content
    out = []
    for c in content or []:
        if isinstance(c, dict) and c.get("type") == "text":
            out.append(c.get("text", ""))
    return "\n".join(out)


def brief_call(c):
    name = c.get("name", "?")
    a = c.get("arguments") or {}
    if not isinstance(a, dict):
        return name, None, name
    path = a.get("path")
    if name == "bash":
        s = "bash: " + str(a.get("command", ""))[:170].replace("\n", " ; ")
    elif name in ("read", "edit", "write"):
        s = f"{name}: {path}"
    elif name == "mesh_send":
        s = f"mesh_send to={a.get('to')} intent={a.get('intent')}: " + str(a.get("text", ""))[:110].replace("\n", " ")
    elif name == "codemode":
        s = "codemode: " + str(a.get("code", ""))[:170].replace("\n", " ; ")
    else:
        s = name + ": " + json.dumps(a)[:150]
    return name, path if name in ("edit", "write") else None, s


def source_of_user(text):
    if text.startswith("[Automated message"):
        m = re.match(r"\[Automated message, no human input: ([^\]]{0,60})", text)
        return "auto:" + (m.group(1).strip(". ") if m else "?")
    if text.startswith("The cell ") and "sprouted this session" in text[:120]:
        return "sprout-start"
    return "typed"


def new_run(sid, n, ts):
    return {
        "key": f"{n}", "session": sid, "started": ts, "ended": ts, "starters": [],
        "sources": Counter(), "turns": 0, "tools": Counter(), "calls": [], "edited": Counter(),
        "last_text": "", "text_chars": 0, "compactions": 0, "levels": Counter(),
        "typed_mid": 0,
    }


def flush(run, name, out, in_window):
    if run is None or run["turns"] == 0 or not in_window:
        return
    calls = run["calls"]
    if len(calls) > 22:
        calls = calls[:12] + ["…"] + calls[-9:]
    lt = run["last_text"]
    if len(lt) > 800:
        lt = lt[:450] + " … " + lt[-300:]
    out.write(json.dumps({
        "key": run["key"], "session": run["session"], "name": name,
        "started": run["started"], "ended": run["ended"], "turns": run["turns"],
        "sources": dict(run["sources"]), "starters": run["starters"][-6:],
        "n_starters": len(run["starters"]),
        "tools": dict(run["tools"].most_common(14)), "calls": calls,
        "edited": [p for p, _ in run["edited"].most_common(14)], "n_edited": len(run["edited"]),
        "last_text": lt, "text_chars": run["text_chars"], "compactions": run["compactions"],
        "levels": dict(run["levels"]),
    }) + "\n")


def one(job):
    i, sid, path = job
    name = ""
    run = None
    idle = True  # nothing running: the next message opens a run
    pending = []  # messages seen while idle, before the first turn
    n = 0
    runs_out = open(os.path.join(HOME, "out/runs", f"{i}.jsonl"), "w")
    map_out = open(os.path.join(HOME, "out/turnmap", f"{i}.tsv"), "w")
    in_window = False
    with open(path, errors="replace") as fh:
        for line in fh:
            head = line[:120]
            ts = stamp_of(line)
            if '"type":"session_info"' in head:
                try:
                    name = json.loads(line).get("name") or name
                except Exception:
                    pass
                continue
            if ts is None or ts < FROM:
                continue
            if ts >= TO:
                break
            if '"type":"message"' in head:
                e = json.loads(line)
                m = e["message"]
                role = m.get("role")
                if role == "user":
                    t = text_of(m.get("content"))
                    src = source_of_user(t)
                    if idle or run is None:
                        pending.append((src, t[:600]))
                    else:
                        run["starters"].append([src + " (mid-run)", t[:300]])
                        run["sources"][src + "+mid"] += 1
                        if src == "typed":
                            run["typed_mid"] += 1
                elif role == "assistant":
                    if idle and pending or run is None:
                        flush(run, name, runs_out, in_window)
                        n += 1
                        run = new_run(sid, n, ts)
                        for src, t in pending:
                            run["starters"].append([src, t])
                            run["sources"][src] += 1
                        pending = []
                    in_window = True
                    run["turns"] += 1
                    run["ended"] = ts
                    lvl = m.get("thinkingLevel")
                    if lvl:
                        run["levels"][lvl] += 1
                    texts = []
                    for c in m.get("content") or []:
                        if c.get("type") == "toolCall":
                            nm, edited, s = brief_call(c)
                            run["tools"][nm] += 1
                            run["calls"].append(s)
                            if len(run["calls"]) > 400:
                                run["calls"] = run["calls"][:12] + run["calls"][-200:]
                            if edited:
                                run["edited"][edited] += 1
                        elif c.get("type") == "text":
                            texts.append(c.get("text", ""))
                    if texts:
                        run["last_text"] = "\n".join(texts)
                        run["text_chars"] += sum(len(t) for t in texts)
                    reasoning = (m.get("usage") or {}).get("reasoning") or 0
                    map_out.write(f"{e['id']}\t{n}\t{reasoning}\n")
                    idle = m.get("stopReason") != "toolUse"
            elif '"type":"custom_message"' in head:
                e = json.loads(line)
                ct = e.get("customType")
                t = text_of(e.get("content"))
                src = "cm:" + str(ct)
                if idle or run is None:
                    pending.append((src, t[:600]))
                else:
                    run["starters"].append([src + " (mid-run)", t[:300]])
                    run["sources"][src + "+mid"] += 1
            elif '"type":"compaction"' in head:
                m = re.search(r'"id":"([^"]+)"', head)
                if run is not None:
                    run["compactions"] += 1
                if m:
                    map_out.write(f"{m.group(1)}\t{n if run is not None else 0}\t0\n")
    flush(run, name, runs_out, in_window)
    runs_out.close()
    map_out.close()
    return i, sid, n


if __name__ == "__main__":
    paths = json.load(open(os.path.join(HOME, "db/paths.json")))
    os.makedirs(os.path.join(HOME, "out/runs"), exist_ok=True)
    os.makedirs(os.path.join(HOME, "out/turnmap"), exist_ok=True)
    jobs = [(i, sid, p) for i, (sid, p) in enumerate(sorted(paths.items()))]
    json.dump({i: sid for i, sid, _ in jobs}, open(os.path.join(HOME, "db/session-index.json"), "w"))
    jobs.sort(key=lambda j: -os.path.getsize(j[2]))
    with Pool(int(sys.argv[1]) if len(sys.argv) > 1 else 6) as pool:
        total = 0
        for i, sid, n in pool.imap_unordered(one, jobs):
            total += n
            print(i, sid[:40], n, flush=True)
    print("runs", total)
