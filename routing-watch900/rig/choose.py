#!/usr/bin/env python3
"""Choose the passes of a session that the money helper's week calls wait-and-watch.

  choose.py <week.db> <session number in its index> <data-dir> [draw]

03JP96's ledger of the week of 10 to 16 December 2026 gave every run (a wake and the turns
until the session went idle) one of fourteen kinds. A run is kept where the ledger calls
it WATCH and it is one pass of build.py's survey: the same first answer and the same
count of turns. With `draw`, that many are drawn alike (seed 1218); without, all are
kept. Writes <data>/chosen.txt, one pass of the survey a line, and prints the counts.
The choice is made from the ledger alone, before any pass is replayed or read.
"""
import json
import os
import random
import sqlite3
import sys


def main():
    db_path, session, data = sys.argv[1], sys.argv[2], sys.argv[3]
    draw = int(sys.argv[4]) if len(sys.argv) > 4 else 0
    db = sqlite3.connect(f"file:{db_path}?mode=ro", uri=True)
    survey = {p["start"]: p for p in json.load(open(os.path.join(data, "survey.json")))}
    runs = db.execute("select r.started, r.turns from runs r join kinds k on k.run = r.run "
                      "where k.kind = 'WATCH' and r.run like ? order by r.started", (session + ".%",)).fetchall()
    held = [survey[s]["pass"] for s, n in runs if s in survey and survey[s]["turns"] == n]
    kept = sorted(random.Random(1218).sample(held, draw)) if draw and draw < len(held) else held
    open(os.path.join(data, "chosen.txt"), "w").write("\n".join(map(str, kept)) + "\n")
    print("runs the week calls watch", len(runs), "that are one pass of the log", len(held), "kept", len(kept))


if __name__ == "__main__":
    main()
