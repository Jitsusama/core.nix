#!/usr/bin/env python3
"""Run arms from a list, a few at once.  queue.py <list> <parallel>
Each line: name | file that must exist first (or -) | trunk-file | kind | A | [B] | [extra]
An arm whose run folder already holds a finished steps.jsonl is skipped."""
import os, subprocess, sys, time
S = "/world/node/cache/pi/agentic-harness.pi/quest-workspace/QEST-20261217-Z01P8D"
lines = [[p.strip() for p in l.split("|")] for l in open(sys.argv[1]) if l.strip() and not l.startswith("#")]
limit = int(sys.argv[2])
# Cost arms are scripted sessions that read file heads and build or test nothing, so they hold
# at a higher load than a heavy run does; QUEUE_LOAD says where.
HOLD = float(os.environ.get("QUEUE_LOAD", "40"))
running, waiting = {}, list(lines)
def done(name):
    f = f"{S}/runs/{name}/steps.jsonl"
    return os.path.exists(f) and '"do": "done"' in open(f).read()
while waiting or running:
    for name, proc in list(running.items()):
        if proc.poll() is not None:
            print(time.strftime("%H:%M:%S"), "ended", name, proc.returncode, flush=True)
            del running[name]
    load = os.getloadavg()[0]
    for item in list(waiting):
        if len(running) >= limit or load > HOLD:
            break
        name, needs, trunk, kind, *rest = item
        if done(name):
            waiting.remove(item); continue
        if needs != "-" and not os.path.exists(needs):
            continue
        if not os.path.exists(trunk):
            continue
        waiting.remove(item)
        running[name] = subprocess.Popen(["bash", f"{S}/rig/arm.sh", name, trunk, kind, *[r for r in rest if r]])
        print(time.strftime("%H:%M:%S"), "started", name, flush=True)
    time.sleep(5)
print("queue empty", flush=True)
