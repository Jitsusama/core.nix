#!/usr/bin/env python3
"""Run again the production runs that ended before their first turn did (the rig's fault: two
gateway tools called at once as the session's first step leave the process with nothing to wait
on), up to three more times each, three at once, none started while the load is over 40."""
import json, os, shutil, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
jobs = {}
for folder in ("queue", "queue-b"):
    for path in (HERE / folder).glob("30-production*.jsonl"):
        for line in path.read_text().splitlines():
            if line.strip() and not line.startswith("#"):
                job = json.loads(line)
                jobs[f"{job['item']}-{job['arm']}-{job['n']}"] = job


def dead(name):
    path = HERE / "part1/out/runs" / name / "metrics.json"
    return not path.exists() or json.loads(path.read_text()).get("turns", 0) == 0


def again(name):
    job = jobs[name]
    for go in range(3):
        while os.getloadavg()[0] > 40:
            time.sleep(30)
        old = HERE / "part1/out/runs" / name
        if old.exists():
            kept = HERE / "part1/failed" / f"{name}.{int(time.time())}"
            kept.parent.mkdir(exist_ok=True)
            shutil.move(str(old), str(kept))
        command = ["python3", str(HERE / "rig/ask_run.py"), job["out"], job["item"], job["arm"], str(job["n"]),
                   "--prompt", job["prompt"]]
        for key in ("turns", "usd", "minutes", "exclude"):
            command += [f"--{key}", str(job[key])]
        got = subprocess.run(command, capture_output=True, text=True, cwd=str(HERE))
        print(time.strftime("%H:%MZ", time.gmtime()), name, "try", go + 1, (got.stdout.strip().splitlines() or ["?"])[-1][:160], flush=True)
        if not dead(name):
            return


names = sorted(name for name in jobs if dead(name))
print("dead:", names, flush=True)
with ThreadPoolExecutor(3) as pool:
    list(pool.map(again, names))
print("still dead:", sorted(name for name in jobs if dead(name)))
