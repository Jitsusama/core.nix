#!/usr/bin/env python3
"""Run ways and parents over the whole set, a few pairs at a time; each trial is kept as a file,
so a run stopped part way goes on where it stopped.

  run_all.py <pairs at once> <arm>/<parent> ...
"""
import json, os, sys
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import sim
RUNS, SET = sim.RUNS, sim.SET

def pair(spec):
    arm, parent = spec.rsplit("/", 1)
    ms = json.load(open(f"{sim.S}/moments/{SET}"))
    got = [r for r in sim.run(arm, parent, ms, threads=int(os.environ.get("THREADS", "6"))) if r]
    print("DONE", spec, len(got), "usd", round(sum(r["usd"] for r in got), 2), flush=True)

if __name__ == "__main__":
    with ThreadPoolExecutor(int(sys.argv[1])) as pool:
        list(pool.map(pair, sys.argv[2:]))
