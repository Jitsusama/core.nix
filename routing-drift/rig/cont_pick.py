#!/usr/bin/env python3
"""Which real compaction moments are worth carrying on: those with a real next piece to do.

  cont_pick.py            prints candidates, longest real next piece first

A candidate is a compaction in a session that starts on a weak row (by either reading) whose
stretch before was mostly build-row work, so the rule has moved there or before. For each:
how many model calls the real session made in answer to the message that followed the
compaction, whether that message was the harness's own carry-on, and whether the folder the
session ran in can still be entered. Prints indexes and counts only.
"""
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import HOME, KIND_OF, ROW_OF, WEAK, db, paths  # noqa: E402


def main():
    c = db()
    m = json.load(open(os.path.join(HOME, "out/moments.json")))
    label = dict(c.execute("select run, kind from kinds"))
    first_run = {}
    for run, _ in c.execute("select run, min(ts) t from turns group by run order by t"):
        first_run.setdefault(run.split(".")[0], KIND_OF[label[run]])
    words = {v["i"]: v["kind"] for v in json.load(open(os.path.join(HOME, "out/starts.json"))).values()}
    p = paths()
    rows = []
    for sid, s in m.items():
        i = s["i"]
        if not (ROW_OF[first_run[i]] in WEAK or ROW_OF.get(words.get(i), "build") in WEAK):
            continue
        want = {mo["entry"]: n for n, mo in enumerate(s["moments"])
                if s["stretches"][n]["turns"] and s["stretches"][n]["top_row"] == "build"}
        if not want:
            continue
        at, calls, carry, cwd = None, 0, False, None
        with open(p[sid], errors="replace") as fh:
            for k, line in enumerate(fh):
                if k == 0:
                    cwd = json.loads(line).get("cwd")
                    continue
                head = line[:60]
                if '"type":"compaction"' in head:
                    if at is not None:
                        rows.append((calls, i, at, carry))
                    e = json.loads(line)
                    at, calls, carry, started = (want.get(e["id"]), 0, False, False) if e["id"] in want else (None, 0, False, False)
                    continue
                if at is None:
                    continue
                if '"type":"message"' in head:
                    msg = json.loads(line)["message"]
                    if msg.get("role") == "assistant":
                        started = True
                        calls += 1
                    elif msg.get("role") == "user":
                        if started:
                            rows.append((calls, i, at, carry))
                            at = None
                        else:
                            carry = "the context was compacted" in json.dumps(msg.get("content"))[:400]
                elif '"type":"custom_message"' in head and started:
                    if json.loads(line).get("customType") in ("mesh", "job-results", "mesh-glances"):
                        rows.append((calls, i, at, carry))
                        at = None
        if at is not None:
            rows.append((calls, i, at, carry))
        for r in rows:
            if r[1] == i and len(r) == 4:
                rows[rows.index(r)] = r + (bool(cwd) and os.access(cwd, os.R_OK | os.X_OK), words.get(i), first_run[i])
    print("calls session moment carry-on folder words first-run")
    for r in sorted(rows, reverse=True)[:60]:
        print(*r)


if __name__ == "__main__":
    main()
