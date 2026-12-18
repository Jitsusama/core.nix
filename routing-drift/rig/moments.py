#!/usr/bin/env python3
"""Cut each session of the week at its compactions and say what each stretch was spent on.

Reads the money helper's week.db (read only). A moment is one compaction that landed in the
week; the stretch before it holds the session's answered turns since the compaction before
(or since the session's first turn of the week), the stretch after it the turns up to the
next compaction (or the session's last turn of the week). Each stretch's dollars are split by
the week's labels, folded to the eight kinds and the table's rows. Writes out/moments.json
(counts and dollars only, no text).
"""
import json
import os
import sys
from collections import defaultdict

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import BUILDLIKE, HOME, KIND_OF, ROW_OF, db, index  # noqa: E402


def top(d):
    return max(d.items(), key=lambda kv: kv[1])[0] if d else None


def stretch(turns):
    by_label, by_kind, by_row = defaultdict(float), defaultdict(float), defaultdict(float)
    for t in turns:
        by_label[t["label"]] += t["cost"]
        k = KIND_OF[t["label"]]
        by_kind[k] += t["cost"]
        by_row[ROW_OF[k]] += t["cost"]
    total = sum(by_label.values())
    runs = []
    for t in turns:
        if not runs or runs[-1] != t["run"]:
            runs.append(t["run"])
    return {"turns": len(turns), "usd": round(total, 4),
            "by_label": {k: round(v, 4) for k, v in by_label.items()},
            "by_kind": {k: round(v, 4) for k, v in by_kind.items()},
            "by_row": {k: round(v, 4) for k, v in by_row.items()},
            "top_kind": top(by_kind), "top_row": top(by_row),
            "buildlike": round(sum(v for k, v in by_label.items() if k in BUILDLIKE), 4),
            "from": turns[0]["ts"] if turns else None, "to": turns[-1]["ts"] if turns else None,
            "runs": runs, "context_first": turns[0]["context"] if turns else None}


def main():
    c = db()
    label = dict(c.execute("select run, kind from kinds"))
    idx = {v: k for k, v in index().items()}
    sessions = defaultdict(list)
    for sid, entry, run, ts, kind, model, level, context, cost in c.execute(
            "select session, entry, run, ts, kind, model, level, context, cost from turns "
            "where kind in ('assistant', 'compaction') order by session, ts"):
        sessions[sid].append({"entry": entry, "run": run, "ts": ts, "kind": kind, "model": model,
                              "level": level, "context": context, "cost": cost,
                              "label": label.get(run)})
    out = {}
    for sid, turns in sessions.items():
        cuts = [i for i, t in enumerate(turns) if t["kind"] == "compaction"]
        bounds = [-1] + cuts + [len(turns)]
        stretches = []
        for a, b in zip(bounds, bounds[1:]):
            stretches.append(stretch([t for t in turns[a + 1:b] if t["kind"] == "assistant"]))
        moments = []
        for n, i in enumerate(cuts):
            t = turns[i]
            moments.append({"entry": t["entry"], "ts": t["ts"], "model": t["model"],
                            "level": t["level"], "context": t["context"],
                            "summary_usd": round(t["cost"], 4), "n": n})
        out[sid] = {"i": idx[sid], "started_in_week": sid[:10] >= "2026-12-10",
                    "model": turns[0]["model"], "usd": round(sum(t["cost"] for t in turns), 4),
                    "moments": moments, "stretches": stretches}
    json.dump(out, open(os.path.join(HOME, "out/moments.json"), "w"))
    n = sum(len(s["moments"]) for s in out.values())
    print("sessions", len(out), "moments", n, "usd", round(sum(s["usd"] for s in out.values()), 2))


if __name__ == "__main__":
    main()
