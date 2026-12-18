#!/usr/bin/env python3
"""What the measurement itself cost: every model call the rig made, at the brief's prices, at the
one-hour write rate, and as pi's own catalogue counted it."""
import json
from pathlib import Path

S = Path("/world/node/cache/pi/agentic-harness.pi/quest-workspace/QEST-20261217-Z01P8D")
brief = hour = catalogue = 0.0
calls = runs = 0
for file in S.rglob("calls.jsonl"):
    runs += 1
    for line in file.open():
        row = json.loads(line)
        calls += 1
        brief += row.get("usd") or 0
        hour += row.get("usd_hour") or 0
        catalogue += row.get("pi_cost") or 0
print(f"{runs} runs, {calls} calls: {brief:.2f} at the brief's prices, {hour:.2f} with one-hour writes at twice "
      f"fresh input, {catalogue:.2f} as pi's catalogue counts it")
