#!/usr/bin/env python3
"""Drive one dressed pi session in RPC mode through a script of steps and record every
model call's tokens.

  drive.py <run-folder> <cwd> <script.json> [--session <file>] [--model provider/id] [--thinking level]

The script is a JSON list of steps:
  {"do": "prompt", "text": "...", "tag": "stay"}       send a prompt, wait until settled
  {"do": "model", "to": "anthropic/claude-opus-5-5"}   set_model
  {"do": "thinking", "to": "medium"}                   set_thinking_level
  {"do": "compact"}                                    compact now
  {"do": "sleep", "seconds": 3900}                     idle
  {"do": "copy", "to": "<path>"}                       copy the session file as it stands
  {"do": "state"}                                      get_state and get_session_stats

Every assistant message (one model call) lands as a row of <run-folder>/calls.jsonl with
the step's tag, the model, the usage pi recorded and dollars at the relay's prices.
"""

import json
import os
import shutil
import subprocess
import sys
import threading
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent

# Dollars a million tokens at the relay (its /v1/models, 17 December 2026):
# fresh input, output, cache read, cache write.
PRICES = {
    "claude-fable-5-2": (6.72, 33.6, 0.168, 8.4),
    "claude-opus-5-5": (3.36, 16.8, 0.168, 4.2),
    "claude-sonnet-5-5": (1.26, 6.3, 0.063, 1.575),
    "claude-haiku-5-5": (0.084, 0.42, 0.008, 0.105),
    "gpt-6.3-astra": (6.56, 32.8, 0.328, 8.2),
}


def usd(model, usage, hour_rate=False):
    """Dollars at the brief's prices; with hour_rate, the part of the cache write Anthropic
    reports as one-hour is priced at twice fresh input, as Anthropic lists it and pi counts it."""
    fresh, out, read, write = PRICES.get(model, (0, 0, 0, 0))
    written = usage.get("cacheWrite", 0)
    long = usage.get("cacheWrite1h", 0) if hour_rate else 0
    return (usage.get("input", 0) * fresh + usage.get("output", 0) * out
            + usage.get("cacheRead", 0) * read + (written - long) * write + long * 2 * fresh) / 1e6


class Pi:
    def __init__(self, run, cwd, words):
        self.run = Path(run)
        self.run.mkdir(parents=True, exist_ok=True)
        self.events = open(self.run / "events.jsonl", "a")
        self.calls = open(self.run / "calls.jsonl", "a")
        self.err = open(self.run / "stderr.log", "a")
        self.proc = subprocess.Popen(
            ["bash", str(HERE / "pi-dressed.sh"), str(self.run / "state"), "--mode", "rpc", *words],
            cwd=cwd, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=self.err)
        self.tag = "start"
        self.step = -1
        self.seq = 0
        self.responses = {}
        self.cond = threading.Condition()
        self.settled = 0
        self.compactions = []
        self.notices = []
        self.last_call_at = time.time()
        self.context = 0
        self.hook = None
        self.reader = threading.Thread(target=self._read, daemon=True)
        self.reader.start()

    def _read(self):
        for raw in self.proc.stdout:
            try:
                rec = json.loads(raw)
            except json.JSONDecodeError:
                continue
            kind = rec.get("type")
            if kind == "message_update":
                continue
            slim = rec
            if kind in ("message_start", "tool_execution_update"):
                continue
            self.events.write(json.dumps({"at": time.time(), "step": self.step, **slim}) + "\n")
            self.events.flush()
            if kind == "message_end" and rec["message"].get("role") == "assistant":
                m = rec["message"]
                u = m.get("usage") or {}
                row = {
                    "at": time.time(), "step": self.step, "tag": self.tag,
                    "provider": m.get("provider"), "model": m.get("model"),
                    "stop": m.get("stopReason"), "error": m.get("errorMessage"),
                    "input": u.get("input", 0), "output": u.get("output", 0),
                    "cacheRead": u.get("cacheRead", 0), "cacheWrite": u.get("cacheWrite", 0),
                    "reasoning": u.get("reasoning", u.get("reasoningTokens")),
                    "pi_cost": (u.get("cost") or {}).get("total"),
                    "cacheWrite1h": u.get("cacheWrite1h", 0),
                    "usd": round(usd(m.get("model"), u), 6),
                    "usd_hour": round(usd(m.get("model"), u, True), 6),
                    "blocks": [b.get("type") for b in m.get("content", [])],
                    "thinking_chars": sum(len(b.get("thinking", "")) for b in m.get("content", [])
                                          if b.get("type") == "thinking"),
                    "tools": [b.get("name") for b in m.get("content", []) if b.get("type") == "toolCall"],
                    "tool_args": [str((b.get("arguments") or {}).get("path")
                                      or (b.get("arguments") or {}).get("command") or "")[:160]
                                  for b in m.get("content", []) if b.get("type") == "toolCall"],
                    "ms": m.get("durationMs"),
                }
                row["prompt_tokens"] = row["input"] + row["cacheRead"] + row["cacheWrite"]
                self.context = row["prompt_tokens"] + row["output"]
                self.calls.write(json.dumps(row) + "\n")
                self.calls.flush()
            if self.hook:
                self.hook(rec)
            with self.cond:
                if kind == "response":
                    self.responses[rec.get("id")] = rec
                elif kind == "agent_settled":
                    self.settled += 1
                elif kind == "compaction_end":
                    self.compactions.append(rec)
                elif kind == "extension_ui_request":
                    self.notices.append(rec)
                self.cond.notify_all()
            if kind == "extension_ui_request" and rec.get("method") in ("select", "confirm", "input", "editor"):
                # Nothing may wait on a person here: cancel any dialog.
                self.send_raw({"type": "extension_ui_response", "id": rec.get("id"), "cancelled": True})

    def send_raw(self, obj):
        self.proc.stdin.write(json.dumps(obj).encode() + b"\n")
        self.proc.stdin.flush()

    def command(self, obj, timeout=600):
        self.seq += 1
        cid = f"c{self.seq}"
        self.send_raw({"id": cid, **obj})
        deadline = time.time() + timeout
        with self.cond:
            while cid not in self.responses:
                left = deadline - time.time()
                if left <= 0 or self.proc.poll() is not None:
                    raise RuntimeError(f"no response to {obj.get('type')}")
                self.cond.wait(min(left, 5))
            return self.responses.pop(cid)

    def prompt(self, text, timeout=3600):
        with self.cond:
            before = self.settled
        got = self.command({"type": "prompt", "message": text})
        if not got.get("success"):
            raise RuntimeError(f"prompt refused: {got}")
        deadline = time.time() + timeout
        with self.cond:
            while self.settled == before:
                left = deadline - time.time()
                if left <= 0:
                    raise RuntimeError("prompt never settled")
                if self.proc.poll() is not None:
                    raise RuntimeError("pi exited")
                self.cond.wait(min(left, 5))

    def close(self):
        try:
            self.proc.stdin.close()
        except OSError:
            pass
        try:
            self.proc.wait(timeout=120)
        except subprocess.TimeoutExpired:
            self.proc.kill()


def main():
    run, cwd, script = sys.argv[1], sys.argv[2], sys.argv[3]
    words = sys.argv[4:]
    steps = json.load(open(script))
    Path(run).mkdir(parents=True, exist_ok=True)
    shutil.copy(script, Path(run) / "script.json")
    pi = Pi(run, cwd, words)
    log = open(Path(run) / "steps.jsonl", "a")

    def note(**kw):
        log.write(json.dumps({"at": time.time(), **kw}) + "\n")
        log.flush()

    try:
        state = pi.command({"type": "get_state"}, timeout=300)
        data = state.get("data") or {}
        note(step=-1, do="state", model=(data.get("model") or {}).get("id"),
             thinking=data.get("thinkingLevel"), session=data.get("sessionFile"),
             sessionId=data.get("sessionId"))
        session_file = data.get("sessionFile")
        for index, step in enumerate(steps):
            pi.step = index
            pi.tag = step.get("tag", pi.tag)
            began = time.time()
            do = step["do"]
            if do == "prompt":
                pi.prompt(step["text"], timeout=step.get("timeout", 3600))
                note(step=index, do=do, tag=pi.tag, seconds=round(time.time() - began, 1))
            elif do == "grow":
                # Real work until the context holds `until` tokens: read one file whole a prompt.
                files = [line.strip() for line in open(step["files"]) if line.strip()]
                at = step.get("from", 0)
                while pi.context < step["until"] and at < len(files):
                    pi.prompt(f"Read `{files[at]}` whole with the read tool (one call, no offset) and tell me "
                              "in two sentences what it is responsible for. Use no other tool.")
                    at += 1
                    note(step=index, do=do, file=files[at - 1], context=pi.context)
                note(step=index, do=do, done=True, next=at, context=pi.context,
                     seconds=round(time.time() - began, 1))
            elif do == "model":
                provider, _, model = step["to"].partition("/")
                got = pi.command({"type": "set_model", "provider": provider, "modelId": model})
                st = pi.command({"type": "get_state"}).get("data") or {}
                note(step=index, do=do, to=step["to"], ok=got.get("success"), error=got.get("error"),
                     thinking=st.get("thinkingLevel"), model=(st.get("model") or {}).get("id"),
                     window=(st.get("model") or {}).get("contextWindow"))
            elif do == "thinking":
                got = pi.command({"type": "set_thinking_level", "level": step["to"]})
                st = pi.command({"type": "get_state"}).get("data") or {}
                note(step=index, do=do, to=step["to"], ok=got.get("success"), error=got.get("error"),
                     thinking=st.get("thinkingLevel"))
            elif do == "compact":
                got = pi.command({"type": "compact"}, timeout=1800)
                note(step=index, do=do, ok=got.get("success"), error=got.get("error"),
                     data={k: v for k, v in (got.get("data") or {}).items() if k != "summary"},
                     summary_chars=len((got.get("data") or {}).get("summary") or ""),
                     seconds=round(time.time() - began, 1))
            elif do == "sleep":
                time.sleep(step["seconds"])
                note(step=index, do=do, seconds=step["seconds"])
            elif do == "copy":
                shutil.copy(session_file, step["to"])
                note(step=index, do=do, to=step["to"])
            elif do == "state":
                st = pi.command({"type": "get_state"}).get("data") or {}
                stats = pi.command({"type": "get_session_stats"}).get("data") or {}
                note(step=index, do=do, model=(st.get("model") or {}).get("id"),
                     thinking=st.get("thinkingLevel"), stats=stats)
            else:
                raise RuntimeError(f"unknown step {do}")
        note(step=len(steps), do="done")
    except Exception as fault:  # noqa: BLE001
        note(step=pi.step, do="fault", error=f"{type(fault).__name__}: {fault}")
        raise
    finally:
        pi.close()


if __name__ == "__main__":
    main()
