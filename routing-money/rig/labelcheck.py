#!/usr/bin/env python3
"""Check Haiku's labels of the answers against a reader outside the makers.

  labelcheck.py <reader> [n]

Draws n answers (seed 1223) from the replayed turns, has the reader label each with the same
words Haiku had, and counts how often the two agree on act or no act and on the class.
"""
import json
import os
import random
import sys
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from classify import ask  # noqa: E402
from compare import ACTS, load  # noqa: E402
from label import CLASSES, SYSTEM, last_message, show  # noqa: E402

HOME = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def main():
    reader, n = sys.argv[1], int(sys.argv[2]) if len(sys.argv) > 2 else 150
    labels = load()
    keys = sorted(k for k in labels if k[2] != "rest")
    random.Random(1223).shuffle(keys)

    def one(k):
        run, point, arm = k
        req = json.load(open(os.path.join(HOME, "out/replay/req", f"{run}.json")))
        blocks = req["real"][point] if arm == "real" else json.load(
            open(os.path.join(HOME, "out/replay/ans", arm, f"{run}.json")))["answers"][point]["blocks"]
        user = f"THE LAST MESSAGE THE CELL RECEIVED:\n{last_message(req['ctx'][:req['cuts'][point]])}\n\nTHE ANSWER:\n{show(blocks)}"
        r = ask(reader, SYSTEM, user, "low", 1500, False)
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
