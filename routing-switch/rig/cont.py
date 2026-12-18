#!/usr/bin/env python3
"""One continuation: a dressed session starts a real task on model A, is stopped at a turn's end
after K model calls, has its model set to B and is told to carry on; the tree it leaves is
scored by the task's hidden tests (NW0KRT's rig/score.py, tasks read where they lie).

  cont.py <name> <task> <A provider/id> <B provider/id> <K>
"""
import json, os, shutil, subprocess, sys, time
from pathlib import Path

S = Path("/world/node/cache/pi/agentic-harness.pi/quest-workspace/QEST-20261217-Z01P8D")
NW = Path("/world/node/cache/pi/agentic-harness.pi/quest-workspace/QEST-20261215-NW0KRT")
sys.path.insert(0, str(NW / "rig"))
sys.path.insert(0, str(S / "rig"))
import score  # noqa: E402
import run as nwrun  # noqa: E402
import drive  # noqa: E402

name, task_id, A, B, K = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4], int(sys.argv[5])
work = NW / ("work" if task_id.startswith(("h", "m")) else "workx")
task_dir = work / "tasks" / task_id
task = json.loads((task_dir / "task.json").read_text())
out = S / "cont" / name
if out.exists():
    shutil.rmtree(out)
out.mkdir(parents=True)
tree = out / "core.nix"
nwrun.fresh_tree(task_dir, task, tree)
parent = (task_dir / "parent.sha").read_text().strip()
prompt = (task_dir / "prompt.md").read_text().replace("{{TREE}}", str(tree))
# A short state folder: tests make Unix sockets under TMPDIR, whose paths end at 108 bytes.
state = Path("/home/worker/zs") / name
if state.exists():
    shutil.rmtree(state)
state.mkdir(parents=True)

class Run(drive.Pi):
    def __init__(self):
        self.run = out
        self.events = open(out / "events.jsonl", "a")
        self.calls = open(out / "calls.jsonl", "a")
        self.err = open(out / "stderr.log", "a")
        self.proc = subprocess.Popen(
            ["bash", str(S / "rig" / "pi-dressed.sh"), str(state), "--mode", "rpc",
             "--session-dir", str(out / "sessions"), "--model", A, "--thinking", "high"],
            cwd=tree, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=self.err)
        self.tag, self.step, self.seq = "A", 0, 0
        self.responses, self.settled, self.compactions, self.notices = {}, 0, [], []
        import threading
        self.cond = threading.Condition()
        self.context, self.hook, self.last_call_at = 0, None, time.time()
        self.reader = threading.Thread(target=self._read, daemon=True)
        self.reader.start()

pi = Run()
record = {"name": name, "task": task_id, "A": A, "B": B, "K": K, "started": time.time()}
seen = {"calls": 0, "aborted": False, "tool_errors": {"A": 0, "B": 0}}

def hook(rec):
    kind = rec.get("type")
    if kind == "message_end" and rec["message"].get("role") == "assistant":
        seen["calls"] += 1
    elif kind == "tool_execution_end" and rec.get("isError"):
        seen["tool_errors"][pi.tag] += 1
    elif (kind == "turn_end" and pi.tag == "A" and not seen["aborted"] and seen["calls"] >= K
          and rec.get("message", {}).get("stopReason") == "toolUse"):
        seen["aborted"] = True
        pi.send_raw({"type": "abort"})

pi.hook = hook
try:
    pi.command({"type": "get_state"}, timeout=300)
    pi.prompt(prompt, timeout=3600)
    record["calls_A"] = seen["calls"]
    record["stopped_mid_task"] = seen["aborted"]
    subprocess.run(["git", "-C", str(tree), "add", "-A"])
    (out / "at-switch.patch").write_text(
        subprocess.run(["git", "-C", str(tree), "diff", "--cached", parent],
                       capture_output=True, text=True).stdout)
    if seen["aborted"]:
        provider, _, model = B.partition("/")
        got = pi.command({"type": "set_model", "provider": provider, "modelId": model})
        record["set_model"] = {"ok": got.get("success"), "error": got.get("error")}
        pi.tag = "B"
        pi.prompt("Carry on with this task from where it stands and finish it.", timeout=3600)
    record["calls_total"] = seen["calls"]
    record["tool_errors"] = seen["tool_errors"]
finally:
    pi.close()
subprocess.run(["git", "-C", str(tree), "add", "-A"])
(out / "change.patch").write_text(
    subprocess.run(["git", "-C", str(tree), "diff", "--cached", parent],
                   capture_output=True, text=True).stdout)
score.score_tree(work, task_id, tree, out / "score.json")
record["ended"] = time.time()
(out / "record.json").write_text(json.dumps(record, indent=1))
for heavy in ("harness/node_modules",):
    shutil.rmtree(tree / heavy, ignore_errors=True)
shutil.rmtree(tree, ignore_errors=True)
shutil.rmtree(state, ignore_errors=True)
print(name, json.dumps(record))
