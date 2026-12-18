#!/usr/bin/env python3
"""show.py <run-name>...  : every call of a run, one line each."""
import json, sys
S = "/world/node/cache/pi/agentic-harness.pi/quest-workspace/QEST-20261217-Z01P8D"
for name in sys.argv[1:]:
    print("==", name)
    try:
        for l in open(f"{S}/runs/{name}/steps.jsonl"):
            r = json.loads(l)
            if r["do"] in ("model", "thinking", "compact", "fault"):
                r.pop("at"); print("   step", r)
        for l in open(f"{S}/runs/{name}/calls.jsonl"):
            r = json.loads(l)
            print(f'{r["tag"]:>10} {r["model"][-12:]:>12} in {r["input"]:>6} read {r["cacheRead"]:>6} write {r["cacheWrite"]:>6} out {r["output"]:>5} ${r["usd"]:.4f} (1h ${r["usd_hour"]:.4f}) {"/".join(b[:5] for b in r["blocks"])} {r["stop"]} {(r["error"] or "")[:200]}')
    except FileNotFoundError as f:
        print("  none yet", f)
