#!/usr/bin/env python3
"""Carry on every prepared moment where the rule moves, both arms, a few at once.

  cont_queue.py <parallel> <key ...>
  cont_queue.py <parallel> all          every prepared moment no run has begun on, as each is prepared

A moment is run when Opus, writing its summary, named build or study (the rule moves there).
Holds while the one-minute load is over 96. A moment already run is skipped.
"""
import glob
import json
import os
import subprocess
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import HOME  # noqa: E402

limit, keys = int(sys.argv[1]), sys.argv[2:]
moments = json.load(open(os.path.join(HOME, "out/moments.json")))
stamp = {f"{s['i']}.{mo['entry']}": mo["ts"] for s in moments.values() for mo in s["moments"]}
waiting, running, seen = [], {}, set(os.environ.get("QUEUE_SKIP", "").split())


def take(key):
    """Queue both arms of one prepared moment, unless the rule does not move there or a run has begun."""
    seen.add(key)
    p = os.path.join(HOME, "c", key, "prepared.json")
    if not os.path.exists(p):
        print("not prepared", key)
        return
    d = json.load(open(p))
    if "moment" not in d:
        d["moment"] = stamp[key]
        json.dump(d, open(p, "w"))
    if d["kind_named"] not in ("build", "study"):
        print("the rule does not move at", key, "named", d["kind_named"], flush=True)
        return
    for arm in ("old", "new"):
        if not os.path.exists(os.path.join(HOME, "c", key, arm)):
            waiting.append((key, arm))


def preparing():
    return subprocess.run(["pgrep", "-f", "cont_prepare.py"], capture_output=True).returncode == 0


every = keys == ["all"]
for key in ([] if every else keys):
    take(key)
while waiting or running or (every and preparing()):
    if every:
        for p in sorted(glob.glob(os.path.join(HOME, "c/*/prepared.json"))):
            key = os.path.basename(os.path.dirname(p))
            if key not in seen:
                take(key)
    for job, proc in list(running.items()):
        if proc.poll() is not None:
            print(time.strftime("%H:%M:%S"), "ended", *job, flush=True)
            del running[job]
    while waiting and len(running) < limit and os.getloadavg()[0] <= 96:
        job = waiting.pop(0)
        log = open(os.path.join(HOME, "c", job[0], f"run-{job[1]}.log"), "w")
        running[job] = subprocess.Popen([sys.executable, os.path.join(HOME, "rig/cont_run.py"), *job],
                                        stdout=log, stderr=subprocess.STDOUT)
        print(time.strftime("%H:%M:%S"), "started", *job, flush=True)
    time.sleep(5)
print("queue empty")
