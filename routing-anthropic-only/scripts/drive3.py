#!/usr/bin/env python3
"""One driver for every list of this cell, three at once, lists taken in the order of their names.

  drive2.py <queue-folder>

The folder holds lists named NN-name.jsonl; a lower NN goes first. A list's
first line may be `#cap N`: no more than N of its jobs run at once, so a
long list leaves room for a short one. A job is either an ask_run job
({"out","item","arm","n","prompt",...}) or a command ({"name","cmd":[...],
"done": path}). A job whose done file exists (and is not a placeholder) is
skipped. The folder is read again each time a slot is free, so lists can be
added, renamed or removed while it runs. It stops when a file STOP is there.
It shares the three slot locks with the older drivers and waits while the
one-minute load is over LOAD.
"""
import fcntl, json, os, subprocess, sys, threading, time
from pathlib import Path

HERE = Path(__file__).resolve().parent
SLOTS = HERE.parent / "slots-b"
SLOTS.mkdir(exist_ok=True)
Q = Path(sys.argv[1])
LOAD = 40.0
lock = threading.Lock()
running = {}   # job name -> list name
tries = {}
log = open(Q / "log", "a")


def say(*words):
    with lock:
        print(time.strftime("%H:%M:%SZ", time.gmtime()), *words, file=log, flush=True)


def name_of(job):
    return job.get("name") or f"{job['item']}-{job['arm']}-{job['n']}"


def done_of(job):
    path = Path(job["done"]) if job.get("done") else Path(job["out"]) / "runs" / name_of(job) / "metrics.json"
    if not path.exists():
        return False
    try:
        return "placeholder" not in path.read_text()[:200]
    except OSError:
        return False


def pick():
    with lock:
        for path in sorted(Q.glob("[0-9]*.jsonl")):
            lines = path.read_text().splitlines()
            cap = 3
            if lines and lines[0].startswith("#cap"):
                cap = int(lines[0].split()[1])
            if sum(1 for l in running.values() if l == path.name) >= cap:
                continue
            for line in lines:
                if not line.strip() or line.startswith("#"):
                    continue
                job = json.loads(line)
                name = name_of(job)
                if name in running or tries.get(name, 0) >= 2 or done_of(job):
                    continue
                running[name] = path.name
                tries[name] = tries.get(name, 0) + 1
                return job, path.name
    return None, None


def take_slot():
    for n in range(3):
        handle = open(SLOTS / f"slot{n}.lock", "w")
        try:
            fcntl.flock(handle, fcntl.LOCK_EX | fcntl.LOCK_NB)
            return handle
        except OSError:
            handle.close()
    return None


def work():
    while not (Q / "STOP").exists():
        slot = take_slot()
        if slot is None:
            time.sleep(4)
            continue
        try:
            if os.getloadavg()[0] > LOAD:
                slot.close()
                time.sleep(30)
                continue
            job, where = pick()
            if job is None:
                slot.close()
                time.sleep(15)
                continue
            name = name_of(job)
            if job.get("cmd"):
                command = [str(w) for w in job["cmd"]]
            else:
                command = ["python3", str(HERE / "ask_run.py"), job["out"], job["item"], job["arm"], str(job["n"]), "--prompt", job["prompt"]]
                for key in ("cwd", "turns", "usd", "minutes", "exclude"):
                    if job.get(key) is not None:
                        command += [f"--{key}", str(job[key])]
            say(name, "starts", f"({where})")
            got = subprocess.run(command, capture_output=True, text=True, cwd=job.get("at") or str(HERE.parent))
            say(name, "ends:", (got.stdout.strip().splitlines() or [got.stderr.strip()[-300:]])[-1][:400])
            with lock:
                running.pop(name, None)
        finally:
            slot.close()


threads = [threading.Thread(target=work) for _ in range(3)]
for t in threads:
    t.start()
for t in threads:
    t.join()
say("stopped")
