#!/usr/bin/env python3
"""Drive one dressed pi session in rpc mode through a script of steps, and
print each assistant message's usage as it ends.

Usage: rpc.py <state-folder> <model> <thinking> <steps.json>
steps.json: a list of
  {"prompt": "..."}                         one turn, waited to its end
  {"thinking": "medium"}                    set_thinking_level
  {"model": ["anthropic", "claude-opus-5-5"]}  set_model
"""
import json
import os
import subprocess
import sys
from pathlib import Path

here = Path(__file__).resolve().parent
state, model, thinking, steps = sys.argv[1], sys.argv[2], sys.argv[3], json.load(open(sys.argv[4]))
env = dict(os.environ, MODEL=model, THINKING=thinking, RPC="1")
cwd = Path(state) / "cwd"
cwd.mkdir(parents=True, exist_ok=True)
proc = subprocess.Popen([str(here / "dressed.sh"), state, "/dev/null"], cwd=cwd, env=env,
                        stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=open(Path(state) / "err.log", "w"), text=True)
log = open(Path(state) / "events.jsonl", "w")


def send(command):
    proc.stdin.write(json.dumps(command) + "\n")
    proc.stdin.flush()


def until(done):
    for line in proc.stdout:
        log.write(line)
        try:
            event = json.loads(line)
        except ValueError:
            continue
        if event.get("type") == "message_end":
            m = event.get("message") or {}
            if m.get("role") == "assistant":
                u = m.get("usage") or {}
                text = "".join(c.get("text", "") for c in m.get("content", []) if c.get("type") == "text")
                tools = [c.get("name") for c in m.get("content", []) if c.get("type") == "toolCall"]
                print(json.dumps({"model": f"{m.get('provider')}/{m.get('model')}", "level": m.get("thinkingLevel"),
                                  "input": u.get("input"), "cacheRead": u.get("cacheRead"), "cacheWrite": u.get("cacheWrite"),
                                  "output": u.get("output"), "stop": m.get("stopReason"), "tools": tools,
                                  "error": m.get("errorMessage"), "text": text[:160]}), flush=True)
        if done(event):
            return event
    raise SystemExit("pi ended early; see err.log")


for n, step in enumerate(steps):
    if "prompt" in step:
        print(f"-- prompt {n}: {step['prompt'][:70]}", flush=True)
        send({"id": f"p{n}", "type": "prompt", "message": step["prompt"]})
        until(lambda e: e.get("type") in ("agent_settled", "agent_end") and e.get("type") == "agent_settled")
    elif "thinking" in step:
        send({"id": f"t{n}", "type": "set_thinking_level", "level": step["thinking"]})
        answer = until(lambda e: e.get("type") == "response" and e.get("id") == f"t{n}")
        print(f"-- thinking {step['thinking']}: {answer.get('success')} {answer.get('error', '')}", flush=True)
    elif "model" in step:
        send({"id": f"m{n}", "type": "set_model", "provider": step["model"][0], "modelId": step["model"][1]})
        answer = until(lambda e: e.get("type") == "response" and e.get("id") == f"m{n}")
        print(f"-- model {'/'.join(step['model'])}: {answer.get('success')} {answer.get('error', '')}", flush=True)
proc.stdin.close()
try:
    proc.wait(timeout=60)
except subprocess.TimeoutExpired:
    proc.terminate()
