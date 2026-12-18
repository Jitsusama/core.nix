#!/usr/bin/env python3
"""Run one headless pi session on one item by one road and keep its record.

  run.py <out> <item> <arm> <n> --prompt FILE --cwd DIR --road dressed|bare
         --model fable|opus|sonnet|haiku|astra --thinking LEVEL
         [--fork SESSION.jsonl] [--prime] [--turns 80] [--usd 15] [--minutes 40]
         [--env K=V ...] [--tools a,b,c]

After the investigating helper's rig/ask_run.py. <out>/runs/<item>-<arm>-<n>/ takes

  events.jsonl   pi's JSON event stream, whole but for message_update lines
  stderr.txt     what pi wrote beside it
  session/       the session logs pi kept
  final.txt      the cell's last words
  metrics.json   per phase and in sum: turns, tokens, dollars at the lend's prices,
                 model seconds (the sum of each turn's own duration), wall seconds,
                 tool calls; every turn's token counts

A phase is one prompt's run (agent_start to agent_end). With --prime the session is
first sent a one-word prompt, so its whole context is in the provider's cache when
the work arrives, as a live parent's is; that phase is `prime` and the work is `work`.
--fork continues a copy of a real session cut at a context size (the in-place road).
"""

import argparse
import json
import os
import shutil
import signal
import subprocess
import threading
import time
import uuid
from pathlib import Path

HERE = Path(__file__).resolve().parent
HOME = HERE.parent
STATE = HOME / "st"

MODELS = {"fable": "anthropic/claude-fable-5-2", "opus": "anthropic/claude-opus-5-5",
          "sonnet": "anthropic/claude-sonnet-5-5", "haiku": "anthropic/claude-haiku-5-5",
          "astra": "openai/gpt-6.3-astra"}
# Dollars a million tokens at the lend: fresh input, output, cache read, cache write.
PRICES = {"astra": (6.56, 32.8, 0.328, 8.2), "fable": (6.72, 33.6, 0.168, 13.44),
          "opus": (3.36, 16.8, 0.168, 6.72), "sonnet": (1.26, 6.3, 0.063, 2.52),
          "haiku": (0.084, 0.42, 0.008, 0.168)}
PRIME = "Reply with the single word: ready."


def lend_usd(model, usage):
    fresh, out, read, write = PRICES[model]
    return (usage.get("input", 0) * fresh + usage.get("output", 0) * out
            + usage.get("cacheRead", 0) * read + usage.get("cacheWrite", 0) * write) / 1e6


def text_of(message):
    parts = message.get("content") or []
    if isinstance(parts, str):
        return parts
    return "\n".join(part.get("text", "") for part in parts
                     if isinstance(part, dict) and part.get("type") == "text")


def new_phase(name):
    return {"name": name, "turns": 0, "usd": 0.0, "model_seconds": 0.0,
            "tokens": {"input": 0, "output": 0, "cacheRead": 0, "cacheWrite": 0},
            "per_turn": [], "tools": {}, "began": time.time(), "wall_seconds": None}


def main():
    said = argparse.ArgumentParser()
    said.add_argument("out", type=Path)
    said.add_argument("item")
    said.add_argument("arm")
    said.add_argument("n")
    said.add_argument("--prompt", type=Path, required=True)
    said.add_argument("--cwd", type=Path, default=None)
    said.add_argument("--road", default="dressed")
    said.add_argument("--model", required=True)
    said.add_argument("--thinking", default="high")
    said.add_argument("--fork", type=Path, default=None)
    said.add_argument("--prime", action="store_true")
    said.add_argument("--turns", type=int, default=80)
    said.add_argument("--usd", type=float, default=15.0)
    said.add_argument("--minutes", type=float, default=40.0)
    said.add_argument("--env", action="append", default=[])
    said.add_argument("--tools", default="")
    said.add_argument("--ext", default="")
    said.add_argument("--exclude", default="")
    asked = said.parse_args()

    run = f"{asked.item}-{asked.arm}-{asked.n}"
    model = asked.model
    out = asked.out.resolve() / "runs" / run
    if (out / "metrics.json").exists():
        print(run, "already run")
        return
    out.mkdir(parents=True, exist_ok=True)
    # One state folder a run: hand-overs from several parents name their runs alike, and
    # inside a parent's fence every helper has the same small process id, so the id alone
    # let one helper's end remove the folder another was still writing its session to.
    state = STATE / f"{run}.{os.getpid()}.{uuid.uuid4().hex[:8]}"
    if state.exists():
        shutil.rmtree(state)
    (state / "cwd").mkdir(parents=True)
    (state / "sessions").mkdir()
    cwd = asked.cwd or (state / "cwd")
    prompt = state / "prompt.md"
    prompt.write_text(asked.prompt.read_text().replace("{{TREE}}", str(cwd)))

    env = dict(os.environ)
    env["MODEL"] = MODELS[model]
    env["THINKING"] = asked.thinking
    for pair in asked.env:
        key, _, value = pair.partition("=")
        env[key] = value.replace("{{RUN}}", str(out)).replace("{{STATE}}", str(state))
    if asked.tools:
        env["TOOLS"] = asked.tools
    if asked.ext:
        env["EXTRA_EXT"] = asked.ext
    if asked.fork:
        copy = state / "sessions" / asked.fork.name
        shutil.copy(asked.fork, copy)
        env["FORK"] = str(copy)
    words = ["--exclude-tools", asked.exclude] if asked.exclude else []
    words += [PRIME] if asked.prime else []

    metrics = {
        "run": run, "item": asked.item, "arm": asked.arm, "road": asked.road, "model": model,
        "thinking": asked.thinking, "n": asked.n, "fork": str(asked.fork) if asked.fork else None,
        "primed": asked.prime,
        "caps": {"turns": asked.turns, "usd": asked.usd, "minutes": asked.minutes},
        "started": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "stopped_by": None, "phases": [], "tool_errors": [],
    }
    names = ["prime", "work"] if asked.prime else ["work"]
    began = time.time()
    with open(out / "events.jsonl", "w") as events, open(out / "stderr.txt", "w") as errors:
        cell = subprocess.Popen(
            ["bash", str(HERE / f"{asked.road}.sh"), str(state), str(prompt), *words],
            cwd=cwd, stdout=subprocess.PIPE, stderr=errors, stdin=subprocess.DEVNULL,
            text=True, start_new_session=True, env=env)

        def stop(why):
            if metrics["stopped_by"] is None:
                metrics["stopped_by"] = why
            try:
                os.killpg(cell.pid, signal.SIGTERM)
            except ProcessLookupError:
                pass

        clock = threading.Timer(asked.minutes * 60, stop, ["minutes"])
        clock.start()
        final = ""
        phase = None
        work_turns, work_usd = 0, 0.0
        for line in cell.stdout:
            if line.startswith('{"type":"message_update"'):
                continue
            events.write(line)
            try:
                event = json.loads(line)
            except json.JSONDecodeError:
                continue
            kind = event.get("type")
            if kind == "agent_start":
                name = names[len(metrics["phases"])] if len(metrics["phases"]) < len(names) else "more"
                phase = new_phase(name)
                metrics["phases"].append(phase)
            elif kind == "agent_end" and phase is not None:
                phase["wall_seconds"] = round(time.time() - phase.pop("began"), 1)
            elif kind == "turn_end" and phase is not None:
                message = event.get("message", {})
                usage = message.get("usage") or {}
                cost = lend_usd(model, usage)
                phase["turns"] += 1
                phase["usd"] += cost
                phase["model_seconds"] += (message.get("durationMs") or 0) / 1000
                for key in phase["tokens"]:
                    phase["tokens"][key] += usage.get(key, 0)
                phase["per_turn"].append({
                    "usd": round(cost, 5), "output": usage.get("output", 0),
                    "ms": message.get("durationMs"), "reasoning": usage.get("reasoning"),
                    "cacheRead": usage.get("cacheRead", 0), "cacheWrite": usage.get("cacheWrite", 0),
                    "input": usage.get("input", 0), "stop": message.get("stopReason"),
                    "t": round(time.time() - began, 1),
                })
                if phase["name"] != "prime":
                    final = text_of(message) or final
                    work_turns += 1
                    work_usd += cost
                    if work_turns >= asked.turns and message.get("stopReason") == "toolUse":
                        stop("turns")
                    elif work_usd >= asked.usd:
                        stop("usd")
            elif kind == "tool_execution_start" and phase is not None:
                name = event.get("toolName", "?")
                phase["tools"][name] = phase["tools"].get(name, 0) + 1
            elif kind == "tool_execution_end" and event.get("isError"):
                result = event.get("result") or {}
                metrics["tool_errors"].append({"tool": event.get("toolName"),
                                               "said": text_of(result)[:400]})
        code = cell.wait()
        clock.cancel()
    try:
        os.killpg(cell.pid, signal.SIGKILL)
    except ProcessLookupError:
        pass
    for phase in metrics["phases"]:
        if "began" in phase:
            phase["wall_seconds"] = round(time.time() - phase.pop("began"), 1)
        phase["usd"] = round(phase["usd"], 4)
        phase["model_seconds"] = round(phase["model_seconds"], 1)
    work = [p for p in metrics["phases"] if p["name"] != "prime"]
    metrics["exit"] = code
    metrics["wall_seconds"] = round(time.time() - began, 1)
    metrics["turns"] = sum(p["turns"] for p in work)
    metrics["usd"] = round(sum(p["usd"] for p in work), 4)
    metrics["model_seconds"] = round(sum(p["model_seconds"] for p in work), 1)
    metrics["work_wall_seconds"] = round(sum(p["wall_seconds"] or 0 for p in work), 1)
    metrics["tokens"] = {key: sum(p["tokens"][key] for p in work)
                         for key in ("input", "output", "cacheRead", "cacheWrite")}
    (out / "final.txt").write_text(final)
    sessions = state / "sessions"
    if sessions.exists():
        shutil.copytree(sessions, out / "session", dirs_exist_ok=True)
    (out / "metrics.json").write_text(json.dumps(metrics, indent=1))
    shutil.rmtree(state, ignore_errors=True)
    first = work[0]["per_turn"][0] if work and work[0]["per_turn"] else {}
    print(run, "turns", metrics["turns"], "usd", metrics["usd"], "model_s", metrics["model_seconds"],
          "wall", metrics["work_wall_seconds"], "first", first.get("cacheRead"), first.get("cacheWrite"),
          first.get("input"), "stopped_by", metrics["stopped_by"], "exit", code, flush=True)


if __name__ == "__main__":
    main()
