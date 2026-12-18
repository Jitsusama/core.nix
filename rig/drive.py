#!/usr/bin/env python3
"""Run the queue of runs, six at once at most, one in each slot.

  drive.py <out> <queue-folder> [<at-once>]

The queue is every *.list file of the folder, taken in the order of their names: a
later file's runs start only when no run of an earlier one is left to start, and a file
laid in the folder while the drive runs is taken up. Each line of a list is
`model arm variant directive place n` (run.py's words after the slot). Within a file the
runs go in a shuffled order, the same every time, so no arm has the quiet hours to
itself. A run whose result is already written is passed over, so a drive cut short is
taken up by running it again. No run starts while the machine's one-minute load is over
96, twice its cores (the first 130 runs went four at once under a bound of 40, which
the trial's cell lifted for runs this light on 18 December at 02:01Z). A file named STOP in the folder ends the drive once the runs in hand are read.
"""

import os
import random
import subprocess
import sys
import threading
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
out = Path(sys.argv[1])
folder = Path(sys.argv[2])
at_once = int(sys.argv[3]) if len(sys.argv) > 3 else 6
(out / "logs").mkdir(parents=True, exist_ok=True)
gate = threading.Lock()
claim = threading.Lock()
claimed = set()


def name_of(row):
    model, arm, variant, directive, place, n = row
    where = place if directive != "none" else "x"
    return f"{variant}-{directive}-{where}-{model}-{arm}-{n}"


def next_row():
    """The next run to start, or None when the queue holds none."""
    with claim:
        if (folder / "STOP").exists():
            return None
        for path in sorted(folder.glob("*.list")):
            rows = [line.split() for line in path.read_text().splitlines() if line.strip()]
            random.Random(1217).shuffle(rows)
            for row in rows:
                name = name_of(row)
                if name in claimed or (out / "runs" / name / "result.json").exists():
                    continue
                claimed.add(name)
                return row
        return None


def quiet():
    """Wait for the machine's load to allow a start; one start at a time."""
    with gate:
        while os.getloadavg()[0] > 96:
            time.sleep(15)
        time.sleep(2)


def work(slot):
    while True:
        row = next_row()
        if row is None:
            return
        name = name_of(row)
        quiet()
        with open(out / "logs" / f"{name}.log", "w") as log:
            subprocess.run([sys.executable, str(HERE / "run.py"), str(out), str(slot), *row],
                           stdout=log, stderr=log)
        last = (out / "logs" / f"{name}.log").read_text().strip().splitlines()[-1:]
        print(time.strftime("%H:%M:%S"), *last, flush=True)


threads = [threading.Thread(target=work, args=(slot,)) for slot in range(at_once)]
for thread in threads:
    thread.start()
for thread in threads:
    thread.join()
print("drive done", flush=True)
