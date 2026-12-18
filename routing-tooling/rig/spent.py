#!/usr/bin/env python3
"""Dollars every run under runs/ took, from each session log's own usage at the lend's prices."""
import json, sys
from pathlib import Path
P = {"claude-fable-5-2": (6.72, 33.6, 0.168, 8.4), "claude-opus-5-5": (3.36, 16.8, 0.168, 4.2),
     "claude-sonnet-5-5": (1.26, 6.3, 0.063, 1.575), "claude-haiku-5-5": (0.084, 0.42, 0.008, 0.105),
     "gpt-6.3-astra": (6.56, 32.8, 0.328, 8.2)}
total = 0.0; by = {}
for log in Path(sys.argv[1]).rglob("sessions/**/*.jsonl"):
    for line in open(log):
        try: e = json.loads(line)
        except ValueError: continue
        m = e.get("message") or {}
        if e.get("type") == "message" and m.get("role") == "assistant" and m.get("model") in P:
            u = m.get("usage") or {}; p = P[m["model"]]
            usd = ((u.get("input") or 0) * p[0] + (u.get("output") or 0) * p[1] + (u.get("cacheRead") or 0) * p[2] + (u.get("cacheWrite") or 0) * p[3]) / 1e6
            total += usd; by[m["model"]] = by.get(m["model"], 0) + usd
print(round(total, 2), {k: round(v, 2) for k, v in by.items()})
