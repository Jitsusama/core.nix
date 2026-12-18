#!/usr/bin/env python3
"""Check Haiku's labels of gate turns against a reader outside the makers.

  gatecheck.py <reader> [n] [again]

Draws n labelled turns of the gate-running runs (seed 1223), has the reader label each with
the words Haiku had, and counts agreement on gate turn or not (start, wait, read) and on class.
"""
import json
import os
import random
import sys
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from classify import ask  # noqa: E402
from gate import CLASSES, SYSTEM, show  # noqa: E402

HOME = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
GATE = ("START", "WAIT", "READ")


def main():
    reader, n = sys.argv[1], int(sys.argv[2]) if len(sys.argv) > 2 else 150
    label = {}
    for line in open(os.path.join(HOME, "out/gate/labels.jsonl")):
        d = json.loads(line)
        if d["class"] != "TEXT":
            label[d["entry"]] = d["class"]
    second = os.path.join(HOME, "out/gate/second.jsonl")
    if os.path.exists(second):
        for line in open(second):
            d = json.loads(line)
            if d["reads"] == "SOURCE" and label.get(d["entry"]) == "READ":
                label[d["entry"]] = "OTHER"
    verify = {json.loads(line)["key"] for line in open(os.path.join(HOME, "out/labels/phase-haiku.jsonl"))
              if '"kind": "VERIFY"' in line}
    turns = []
    folder = os.path.join(HOME, "out/gate/turns")
    for name in sorted(os.listdir(folder)):
        for line in open(os.path.join(folder, name)):
            t = json.loads(line)
            if t["run"] in verify and t["run"] + "/" + t["entry"] in label:
                turns.append(t)
    random.Random(1223).shuffle(turns)

    def one(t):
        r = ask(reader, SYSTEM, show(t), "low", 1500, False)
        try:
            c = json.loads(r["text"][r["text"].index("{"):r["text"].rindex("}") + 1]).get("class")
            return (label[t["run"] + "/" + t["entry"]], c if c in CLASSES else None, r["usd"])
        except Exception:  # noqa: BLE001
            return (None, None, r["usd"])

    saved = os.path.join(HOME, f"out/gate/check-{reader}.jsonl")
    if len(sys.argv) > 3 and sys.argv[3] == "again" and os.path.exists(saved):
        was = {(d["run"], d["entry"]): d["reader"] for d in map(json.loads, open(saved))}
        rows = [(label[t["run"] + "/" + t["entry"]], was.get((t["run"], t["entry"])), 0.0) for t in turns[:n]]
    else:
        with ThreadPoolExecutor(10) as pool:
            rows = list(pool.map(one, turns[:n]))
    got = [(a, b) for a, b, _ in rows if a and b]
    with open(saved, "w") as f:
        for t, (a, b, _) in zip(turns[:n], rows):
            f.write(json.dumps({"run": t["run"], "entry": t["entry"], "haiku": a, "reader": b}) + "\n")
    from collections import Counter
    for (a, b), c in sorted(Counter(got).items(), key=lambda x: -x[1]):
        if a != b:
            print(f"  haiku {a} reader {b}: {c}")
    g = sum((a in GATE) == (b in GATE) for a, b in got)
    print(reader, "turns", len(got), "agree on gate turn or not", g, f"({100 * g / len(got):.0f}%)",
          "same class", sum(a == b for a, b in got), f"({100 * sum(a == b for a, b in got) / len(got):.0f}%)",
          "haiku gate, reader not", sum(a in GATE and b not in GATE for a, b in got),
          "reader gate, haiku not", sum(b in GATE and a not in GATE for a, b in got), f"${sum(u for *_, u in rows):.2f}")


if __name__ == "__main__":
    main()
