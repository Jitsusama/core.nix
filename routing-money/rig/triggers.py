#!/usr/bin/env python3
"""What starts each find-or-answer piece and each gate-running run: counts and dollars.

  triggers.py

A piece's trigger is what started the first of its runs that finds a cause or answers a
question: a line the person typed, a peer's question, a peer's notice (fyi or finding), the
cell's own background job reporting, a carry-on after compaction, the brief a new cell was
started with, or a notice of the harness's own. Writes out/tables/triggers.md.
"""
import json
import os
import re
import sqlite3
from collections import Counter, defaultdict
from multiprocessing import Pool

HOME = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ORDER = ["a line the person typed", "a peer's question over the mesh", "a peer's notice (fyi, finding, hold)",
         "the cell's own background job reporting", "a carry-on after compaction", "the brief a new cell starts with",
         "a notice of the harness's own"]


def starter_of(job):
    """For each run's first turn, the message that came last before it: the one that started it.

    A notice that does not start a turn (an fyi read with the next turn) waits until something
    else does, so the last message before the turn is what woke the cell.
    """
    i, path, firsts = job
    out, last = {}, None
    with open(path, errors="replace") as fh:
        for line in fh:
            head = line[:200]
            if '"type":"custom_message"' in head:
                if '"customType":"mesh"' in head:
                    m = re.search(r"Mesh message \[\w+\] \((\w+)\)", line[:700])
                    asks = (m and m.group(1) == "question") or "Asked again" in line[:700]
                    last = ORDER[1] if asks else ORDER[2]
                elif '"customType":"job-results"' in head:
                    last = ORDER[3]
                else:
                    last = ORDER[6]
            elif '"type":"message"' in head:
                if '"role":"assistant"' in line[:400]:
                    m = re.search(r'"id":"([^"]+)"', head)
                    if m and m.group(1) in firsts:
                        out[firsts[m.group(1)]] = last or ORDER[6]
                    last = None
                elif '"role":"user"' in line[:400]:
                    t = line[:1500]
                    if "[Automated message" not in t:
                        last = ORDER[5] if "sprouted this session" in t else ORDER[0]
                    elif "background work is reporting" in t:
                        last = ORDER[3]
                    elif "the context was compacted" in t:
                        last = ORDER[4]
                    elif "session's start left it" in t:
                        last = ORDER[5]
                    else:
                        last = ORDER[6]
    return out


def table(head, rows):
    return "\n".join(["| " + " | ".join(head) + " |", "|" + "|".join(" --- " for _ in head) + "|"]
                     + ["| " + " | ".join(str(c) for c in r) + " |" for r in rows]) + "\n"


def main():
    db = sqlite3.connect(os.path.join(HOME, "db/week.db"))
    index = json.load(open(os.path.join(HOME, "db/session-index.json")))
    paths = json.load(open(os.path.join(HOME, "db/paths.json")))
    firsts = defaultdict(dict)
    for run, entry in db.execute("select run, entry from turns where kind = 'assistant' group by run having ts = min(ts)"):
        firsts[run.split(".")[0]][entry] = run
    trig = {}
    with Pool(8) as pool:
        for part in pool.map(starter_of, [(i, paths[index[i]], f) for i, f in firsts.items()]):
            trig.update(part)
    runs = db.execute("""select r.run, r.session, r.cost, r.turns, k.kind, k.piece, r.model from runs r
                         join kinds k on k.run = r.run order by r.session, r.started""").fetchall()
    phase, second = {}, {}
    for line in open(os.path.join(HOME, "out/labels/phase-haiku.jsonl")):
        d = json.loads(line)
        phase[d["key"]] = d["kind"]
    for line in open(os.path.join(HOME, "out/labels/haiku.jsonl")):
        d = json.loads(line)
        second[d["key"]] = d.get("second")
    find = ("CAUSE", "CODEQ", "PRODQ")
    pieces = defaultdict(lambda: {"cost": 0.0, "kinds": Counter(), "first": None, "model": None})
    for run, session, cost, turns, kind, piece, model in runs:
        p = pieces[piece]
        p["cost"] += cost
        p["kinds"][kind] += cost
        p["model"] = model
        if kind in find and p["first"] is None:
            p["first"] = run
    mine = [p for p in pieces.values() if p["kinds"].most_common(1)[0][0] in find and p["model"] == "claude-fable-5-2"]
    out = ["# What Starts Each Piece\n\nThe week of 10 to 16 December 2026, dollars as billed now. "
           "Where a message starts the piece, something outside the cell sees it first; where the cell's own job reports, "
           "the harness sees it at the job's result; a find that begins at a tool result inside a run has no message at all.\n"]
    rows = []
    tot = sum(p["cost"] for p in mine)
    for o in ORDER:
        ps = [p for p in mine if trig.get(p["first"]) == o]
        big = [p for p in ps if p["cost"] >= 5]
        rows.append([o, len(ps), f"{sum(p['cost'] for p in ps):,.0f}", f"{100 * sum(p['cost'] for p in ps) / tot:.0f}%",
                     len(big), f"{sum(p['cost'] for p in big):,.0f}"])
    big = [p for p in mine if p["cost"] >= 5]
    rows.append(["all", len(mine), f"{tot:,.0f}", "100%", len(big), f"{sum(p['cost'] for p in big):,.0f}"])
    out.append("## Find a Cause or Answer a Question: Pieces in Fable Cells\n\n" + table(
        ["What started the find or answer", "Pieces", "$", "Share", "Pieces of $5 or more", "$ in them"], rows))
    # Finds that begin inside a build run: the run is a build, a real share of it was a find.
    inside = [(c, t) for run, s, c, t, kind, piece, model in runs
              if kind in ("BUILD", "EXPERIMENT", "REVIEW") and second.get(run) in find and model == "claude-fable-5-2"]
    out.append(f"\nBeside these, {len(inside):,} runs of another kind (build, experiment, review) had a real share of finding a cause "
               f"or answering a question inside them: ${sum(c for c, _ in inside):,.0f} in those runs as a whole "
               f"({sum(1 for c, _ in inside if c >= 5)} of $5 or more, ${sum(c for c, _ in inside if c >= 5):,.0f}). "
               "There the find begins at a tool result mid-run, with no message; its own dollars are some part of the run's.\n")
    rows = []
    ver = [(run, c, t) for run, s, c, t, kind, piece, model in runs if kind == "BUILD" and phase.get(run) == "VERIFY"]
    tot = sum(c for _, c, _ in ver)
    for o in ORDER:
        rs = [(c, t) for run, c, t in ver if trig.get(run) == o]
        rows.append([o, f"{len(rs):,}", f"{sum(t for _, t in rs):,}", f"{sum(c for c, _ in rs):,.0f}",
                     f"{100 * sum(c for c, _ in rs) / tot:.0f}%"])
    rows.append(["all", f"{len(ver):,}", f"{sum(t for _, _, t in ver):,}", f"{tot:,.0f}", "100%"])
    out.append("\n## Runs That Run Builds, Tests and Gates and Read Them\n\n" + table(
        ["What started the run", "Runs", "Turns", "$", "Share"], rows))
    open(os.path.join(HOME, "out/tables/triggers.md"), "w").write("\n".join(out))
    print("\n".join(out))


if __name__ == "__main__":
    main()
