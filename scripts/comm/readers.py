#!/usr/bin/env python3
"""The full read by each reader alone, by arm, and how often a reader gave up on a page.

    readers.py <comm>

read.py's tables give each cell as the mean of both readers. This sets the two apart,
because one of them (Grok) answers "not stated" to half or more of a key's questions on
some pages whose whole text it was handed and which hold the answers: a reading that says
more about the reader than the page. Writes <comm>/table-readers.md.
"""
import json
import statistics as st
import sys
from collections import defaultdict
from pathlib import Path

ARMS = ["fable", "opus", "neon", "astra", "fableM", "opusM", "astraM", "astraR", "opusMR", "astraLF", "astraLO"]
WORTH = {"right": 1.0, "partly": 0.5, "wrong": 0.0, "absent": 0.0}


def rows(path):
    with open(path) as lines:
        for line in lines:
            if line.strip().startswith("{"):
                yield json.loads(line)


def main(comm):
    score = defaultdict(lambda: defaultdict(list))      # arm -> reader -> a reading's share right
    gave_up = defaultdict(lambda: defaultdict(list))    # arm -> reader -> pages given up on
    readings = defaultdict(lambda: defaultdict(int))
    blank = set()                                       # readings with half or more "not stated"
    for row in rows(comm / "reads" / "quiz.jsonl"):
        key = row.get("key", "").split("|")
        answers = (row.get("said") or {}).get("answers") or []
        if len(key) < 3 or key[1] != "full" or not answers:
            continue
        arm = key[0].split("-")[1]
        readings[arm][key[2]] += 1
        absent = sum(isinstance(a, str) and a.strip().lower().startswith("not stated") for a in answers)
        if absent * 2 >= len(answers):
            blank.add(row["key"])
            gave_up[arm][key[2]].append(key[0])
    kept = defaultdict(lambda: defaultdict(list))        # the same, readings given up on left out
    for row in rows(comm / "reads" / "grades.jsonl"):
        if row.get("kind") != "quiz" or row.get("depth") != "full" or not row.get("said"):
            continue
        marks = [WORTH.get(m, 0.0) for m in (row["said"].get("marks") or [])]
        if not marks:
            continue
        arm = row["page"].split("-")[1]
        score[arm][row["reader"]].append(st.mean(marks))
        if row["of"] not in blank:
            kept[arm]["both"].append(st.mean(marks))
    pct = lambda values: f"{100 * st.mean(values):.0f}%" if values else "-"
    out = ["# The Full Read by Each Reader Alone", "",
           "A reading is given up on when the reader answers \"not stated\" to half or more of the key's questions.", "",
           "| arm | full read, both readers | Kimi alone | Grok alone | Grok's readings given up on | Kimi's | both readers, those readings left out |",
           "| --- | --- | --- | --- | --- | --- | --- |"]
    for arm in ARMS:
        if arm not in score:
            continue
        both = score[arm]["kimi"] + score[arm]["grok"]
        out.append(f"| {arm} | {pct(both)} | {pct(score[arm]['kimi'])} | {pct(score[arm]['grok'])} | "
                   f"{len(gave_up[arm]['grok'])} of {readings[arm]['grok']} | {len(gave_up[arm]['kimi'])} of {readings[arm]['kimi']} | "
                   f"{pct(kept[arm]['both'])} |")
    pages = sorted({p for arm in gave_up.values() for ps in arm.values() for p in ps})
    out += ["", "Pages a reading gave up on: " + ", ".join(pages) + ".", ""]
    (comm / "table-readers.md").write_text("\n".join(out))
    print("\n".join(out))


if __name__ == "__main__":
    main(Path(sys.argv[1]))
