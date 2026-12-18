#!/usr/bin/env python3
"""Run a list of runs, four at once, starting none while the one-minute load is over 40.

  drive.py <out> <list-file> [at-once]

Each line of the list is `item arm n`. An arm names a road, a model and a thinking
level (ARMS below); a run whose metrics are written is passed over, so a drive cut
short is taken up again by running it once more.
"""
import json
import os
import shutil
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import cfgscore  # noqa: E402

HOME = HERE.parent
ITEMS = HOME / "items"
FORKS = HOME / "forks"

# arm: (road, model, thinking, fork, primed)
ARMS = {
    # In place: a Fable session at high does the work itself, its context already cached.
    "a40": ("dressed", "fable", "high", None, True),
    "a150": ("dressed", "fable", "high", "A150", True),
    "a300": ("dressed", "fable", "high", "A300", True),
    "a150B": ("dressed", "fable", "high", "B150", True),
    "a300B": ("dressed", "fable", "high", "B300", True),
    # A full cell: a fresh dressed session on the named model, given the piece.
    "b-astra": ("dressed", "astra", "high", None, False),
    "b-opus": ("dressed", "opus", "high", None, False),
    "b-opusM": ("dressed", "opus", "medium", None, False),
    "b-fable": ("dressed", "fable", "high", None, False),
    # A bare delegate: an isolated pi with a small palette, given the piece.
    "c-astra": ("bare", "astra", "high", None, False),
    "c-astraM": ("bare", "astra", "medium", None, False),
    "c-opus": ("bare", "opus", "high", None, False),
    "c-opusM": ("bare", "opus", "medium", None, False),
    "c-sonnet": ("bare", "sonnet", "high", None, False),
    "c-fable": ("bare", "fable", "high", None, False),
}

# Hand-over arms: a Fable parent at a context size, told to hand the piece over with the
# prototype tool. h<ctx>-<mode>-<road>-<model>: mode brief, verb(atim) or ask(back);
# road c (bare), b (dressed) or d (one-shot).
HAND = ("\n\n---\nDo not do this piece of work yourself. Hand it over with the hand_over tool, and "
        "when the helper's answer comes back, give it to me as your reply.")
SIDE = ("\n\n---\nDo not work the answer out yourself. Find, as cheaply as you can, the material the "
        "answer turns on, put the question to the other model with the side_call tool, and give me "
        "its answer as your reply.")
MIDHAND = ("Stop there. Do not carry this piece on yourself: hand the rest of it over with the "
           "hand_over tool, so that the helper need not redo what you have already established, and "
           "when its answer comes back, give it to me as your reply.")
MIDSIDE = ("Stop there. Do not work the rest out yourself: put the question, with the material you "
           "have found that it turns on, to the other model with the side_call tool, and give me its "
           "answer as your reply.")
# A gate run: the parent has a change made and must run its gate. By delegate, the helper
# runs the command in the same tree and hands back a short report, not the output.
GATEHAND = ("\n\n---\nDo not run the gate yourself. Hand the run over with the hand_over tool: the "
            "helper is to run exactly that command in that folder, wait for it, read the output, and "
            "hand back at most 300 tokens: pass or fail, each failing test or error with its message, "
            "and where to look. Then give me your report from what it hands back.")
GATETOOL = ("\n\n---\nDo not run the gate yourself: have it run with the run_gate tool, then give me your "
            "report from what it hands back.")
MODES = {"brief": "brief", "verb": "verbatim", "ask": "askback", "gate": "gate", "shot": "gateshot"}
ROADS = {"c": "bare", "b": "dressed", "d": "oneshot"}
FORK_OF = {"40": None, "150": "A150", "300": "A300"}
LEVEL = {"astra": "high", "opus": "high", "opusM": "medium", "sonnet": "high", "fable": "high",
         "haiku": "high", "astraM": "medium", "sonnetL": "low", "haikuL": "low"}


def hand_arm(arm):
    ctx, mode, road, model = arm[1:].split("-")
    return FORK_OF[ctx], MODES[mode], ROADS[road], model.rstrip("ML"), LEVEL[model]


def one(job):
    out, item, arm, n = job
    while os.getloadavg()[0] > 40:
        time.sleep(20)
    kind = (ITEMS / item / "kind").read_text().strip()
    run = out / "runs" / f"{item}-{arm}-{n}"
    if (run / "metrics.json").exists():
        return f"{run.name} already run"
    tree = None
    if kind == "config":
        # A change is made in a tree of the run's own: the merge's parent, with the
        # merge's checks laid uncommitted, as the investigating helper's runs had it.
        work = Path((ITEMS / item / "work").read_text().strip())
        task = json.loads((work / "tasks" / item / "task.json").read_text())
        tree = HOME / "work" / "runs" / f"{item}-{arm}-{n}" / "tree"
        shutil.rmtree(tree.parent, ignore_errors=True)
        tree.mkdir(parents=True)
        shutil.copytree(work / "tasks" / item / "template" / ".git", tree / ".git", symlinks=True)
        subprocess.run(["git", "-C", str(tree), "reset", "-q", "--hard", "HEAD"], check=True)
        cfgscore.overlay(work / "tasks" / item, task, tree)
        cwd = str(tree)
    else:
        cwd = (ITEMS / item / "cwd").read_text().strip()
    prompt = ITEMS / item / "prompt.md"
    extra = []
    if arm.startswith("m"):
        # Mid-work: the parent has done the first part of the piece itself (a cut of its own
        # in-place run) and is told to hand the rest over. Its prompt is only that word.
        _, mode, hroad, hmodel, hlevel = hand_arm(arm)
        fork = f"mid-{item}"
        road, model, thinking, primed = "dressed", "fable", "high", True
        (out / "prompts").mkdir(parents=True, exist_ok=True)
        prompt = out / "prompts" / f"{item}-{arm}.md"
        prompt.write_text(MIDSIDE if hroad == "oneshot" else MIDHAND)
        extra = ["--ext", str(HERE / "handover" / "index.ts"),
                 "--env", f"HANDOVER_ROAD={hroad}", "--env", f"HANDOVER_MODE={mode}",
                 "--env", f"HANDOVER_MODEL={hmodel}", "--env", f"HANDOVER_THINKING={hlevel}",
                 "--env", "HANDOVER_DIR={{RUN}}/handover", "--env", f"HANDOVER_CWD={cwd}",
                 "--env", f"HANDOVER_RIG={HERE}"]
    elif arm.startswith("h"):
        fork, mode, hroad, hmodel, hlevel = hand_arm(arm)
        road, model, thinking, primed = "dressed", "fable", "high", True
        (out / "prompts").mkdir(parents=True, exist_ok=True)
        prompt = out / "prompts" / f"{item}-{arm}.md"
        tail = SIDE if hroad == "oneshot" else HAND
        if kind == "config":
            tail = tail.replace("give it to me as your reply", "check that the change is committed in this checkout and tell me in a few lines what was done")
        if kind == "gate":
            tail = GATETOOL if mode in ("gate", "gateshot") else GATEHAND
        prompt.write_text((ITEMS / item / "prompt.md").read_text() + tail)
        extra = ["--ext", str(HERE / "handover" / "index.ts"),
                 "--env", f"HANDOVER_ROAD={hroad}", "--env", f"HANDOVER_MODE={mode}",
                 "--env", f"HANDOVER_MODEL={hmodel}", "--env", f"HANDOVER_THINKING={hlevel}",
                 "--env", "HANDOVER_DIR={{RUN}}/handover", "--env", f"HANDOVER_CWD={cwd}",
                 "--env", f"HANDOVER_RIG={HERE}"]
    else:
        road, model, thinking, fork, primed = ARMS[arm]
    # A run that wanders is stopped: no piece of a kind has needed more turns than this.
    cap = {"summary": 12, "question": 40, "cause": 60, "config": 80, "gate": 25}[kind]
    words = ["python3", str(HERE / "run.py"), str(out), item, arm, n,
             "--turns", str(cap), "--prompt", str(prompt), "--cwd", cwd,
             "--road", road, "--model", model, "--thinking", thinking, *extra]
    if fork:
        words += ["--fork", str(FORKS / f"{fork}.jsonl")]
    if primed:
        words += ["--prime"]
    got = subprocess.run(words, capture_output=True, text=True)
    line = (got.stdout.strip().splitlines() or [got.stderr.strip()[-300:]])[-1]
    if tree is not None:
        parent = (work / "tasks" / item / "parent.sha").read_text().strip()
        log = subprocess.run(["git", "-C", str(tree), "log", "--format=%h %s", f"{parent}..HEAD"],
                             capture_output=True, text=True).stdout
        (run / "commits.txt").write_text(log)
        subprocess.run(["git", "-C", str(tree), "add", "-A"], capture_output=True)
        (run / "change.patch").write_text(subprocess.run(
            ["git", "-C", str(tree), "diff", "--cached", parent], capture_output=True, text=True).stdout)
        began = time.time()
        try:
            cfgscore.score_tree(work, item, tree, run / "score.json")
            solved = json.loads((run / "score.json").read_text())["solved"]
        except Exception as fault:  # noqa: BLE001  a scoring fault is said, not hidden
            solved = f"score failed: {fault}"
        line += f" solved {solved} scored in {time.time() - began:.0f}s"
        shutil.rmtree(tree.parent, ignore_errors=True)
    return line


def main():
    out = Path(sys.argv[1])
    jobs = [(out, *line.split()) for line in Path(sys.argv[2]).read_text().splitlines()
            if line.strip() and not line.startswith("#")]
    at_once = int(sys.argv[3]) if len(sys.argv) > 3 else 4
    with ThreadPoolExecutor(at_once) as pool:
        for line in pool.map(one, jobs):
            print(line, flush=True)


if __name__ == "__main__":
    main()
