#!/usr/bin/env python3
"""Draw the compaction moments to replay.

Base: for every session that compacted in the week, up to three moments in a row from a
random place (all of them where it has three or fewer), so every kind of session is in and
no session of hundreds of compactions fills the sample. Extra: forty more, drawn alike from
the moments not yet taken whose stretch before or after was not mostly build-row work, since
those are where naming the kind is hard; they are reported apart. Writes out/sample.json.
"""
import json
import os
import random
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import HOME  # noqa: E402

rng = random.Random(20261218)
m = json.load(open(os.path.join(HOME, "out/moments.json")))
base, pool = [], []
for sid in sorted(m):
    s = m[sid]
    n = len(s["moments"])
    if n == 0:
        continue
    start = 0 if n <= 3 else rng.randrange(0, n - 2)
    took = set(range(start, min(n, start + 3)))
    for k in sorted(took):
        base.append({"session": sid, "i": s["i"], "n": k, "entry": s["moments"][k]["entry"], "set": "base"})
    for k in range(n):
        if k in took:
            continue
        b, a = s["stretches"][k], s["stretches"][k + 1]
        if b["turns"] and (b["top_row"] != "build" or (a["turns"] and a["top_row"] != "build")):
            pool.append({"session": sid, "i": s["i"], "n": k, "entry": s["moments"][k]["entry"], "set": "extra"})
extra = rng.sample(pool, 40)
json.dump(base + extra, open(os.path.join(HOME, "out/sample.json"), "w"), indent=0)
ctx = [m[x["session"]]["moments"][x["n"]]["context"] for x in base + extra]
print("base", len(base), "sessions", len({x["session"] for x in base}), "extra", len(extra), "of", len(pool),
      "context tokens", sum(ctx), "max", max(ctx))
