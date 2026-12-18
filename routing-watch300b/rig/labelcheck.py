#!/usr/bin/env python3
"""Check Haiku's labels of the answers against a reader of another maker.

  labelcheck.py <reader> <data-dir> [n]

Draws n answers (seed 1223) from the replayed turns, has the reader label each with the same
words Haiku had, and counts how often the two agree on act or no act and on the class
(03JP96's labelcheck.py, on this session's turns).
"""
import glob
import json
import os
import random
import sys
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import llm  # noqa: E402
from judge import ACTS, load  # noqa: E402
from label import CLASSES, SYSTEM, answers, last_message, show  # noqa: E402


def main():
    reader, data = sys.argv[1], sys.argv[2]
    n = int(sys.argv[3]) if len(sys.argv) > 3 else 150
    labels = load(data)
    ans = answers(data)
    turns = {}
    for path in glob.glob(os.path.join(data, "chains", "*.json")):
        chain = json.load(open(path))
        for t in chain["turns"]:
            turns[t["id"]] = (chain, t)
    keys = sorted(labels)
    random.Random(1223).shuffle(keys)

    def one(k):
        tid, arm = k
        chain, t = turns[tid]
        blocks = t["real"] if arm == "real" else ans[k]["blocks"]
        user = f"THE LAST MESSAGE THE CELL RECEIVED:\n{last_message(chain['ctx'][:t['cut']])}\n\nTHE ANSWER:\n{show(blocks)}"
        r = llm.ask(reader, SYSTEM, user, effort="low", max_tokens=1500)
        try:
            d = json.loads(r["text"][r["text"].index("{"):r["text"].rindex("}") + 1])
            c = d.get("class")
            if c in ACTS and not any(b["type"] == "tool_use" for b in blocks):
                c = "SAY"
            return (labels[k], c if c in CLASSES else None, r["usd"])
        except Exception:  # noqa: BLE001
            return (labels[k], None, r["usd"])

    with ThreadPoolExecutor(10) as pool:
        rows = list(pool.map(one, keys[:n]))
    got = [(a, b) for a, b, _ in rows if b]
    act = sum((a in ACTS) == (b in ACTS) for a, b in got)
    print(reader, "answers", len(got), "agree on act or no act", act, f"({100 * act / len(got):.0f}%)",
          "same class", sum(a == b for a, b in got), f"({100 * sum(a == b for a, b in got) / len(got):.0f}%)",
          "haiku act, reader not", sum(a in ACTS and b not in ACTS for a, b in got),
          "reader act, haiku not", sum(b in ACTS and a not in ACTS for a, b in got), f"${sum(u for *_, u in rows):.2f}")


if __name__ == "__main__":
    main()
