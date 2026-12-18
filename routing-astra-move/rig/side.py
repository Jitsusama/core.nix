#!/usr/bin/env python3
"""Arms (b) and (c): a side call after the summary is written, reading the finished summary alone.

  side.py <arm> [workers] [limit]

Arms, each given the summary Astra wrote in arm (a) (out/sum/<key>.json) with its kind lines
taken off, under one standing instruction, and asked for one line of JSON naming the kind:
  opus-side    Opus 5.5 at high, over the relay's Anthropic messages route
  astra-side   Astra 6.3 at high, over the relay's OpenAI responses route
  haiku-side   Haiku 5.5 at low, the cheapest reader, for the price of the comparison
Answers go to out/ans/<arm>.jsonl as {"key", "kind", "usd", "usage", "error"}: no session text.
Holds while this machine's one-minute load is over 96.
"""
import http.client
import json
import os
import re
import sys
import threading
import time
from concurrent.futures import ThreadPoolExecutor

HOME = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
KINDS = ["build", "study", "find", "lead", "chore", "report", "list", "watch"]
# The kinds as lib/roles/kinds.ts says them (KINDS_MEAN), word for word.
KINDS_MEAN = ("build: Change code where what to change is known, write a plan for work to come, or review a change. "
              "study: Research whose findings must be right, got by experiment, measurement, audit or comparison, and written up. "
              "find: Find the cause of a fault, even where its fix follows, or answer a question about how the code works or what a running system is doing. "
              "lead: Lead other cells: put work or questions to several, weigh what they answer, and decide. "
              "chore: Make a settings or configuration change, read a screen or page for faults, or say in a few lines where things stand. "
              "report: Write up in full what was done or found for a reader who was not there, or find out from documentation or papers how something is done. "
              "list: Work through a long list of like items (files, changes, records), each the same way, unattended. "
              "watch: Wait on something that moves by itself (a job, a change's checks or review, a channel, other cells) and, when it moves, say so or take a small step already settled; where what follows is building or finding out, say that kind. "
              "Where a piece is of two kinds, say the one most of its steps are.")
ANSWER = 'Answer with one line of JSON and nothing else: {"kind": "<one of build, study, find, lead, chore, report, list, watch>"}'
# The drift rig's wording for a reader of the summary (SYSTEM_SUM, rig/ask.py), unchanged.
SYSTEM = ("You are given the checkpoint summary an AI coding session wrote of itself as its context was compacted. "
          "Say which one kind the session's most recent stretch of work has mostly been: the work just done and "
          "now in progress, not what the session was started for and not work the summary only carries from long "
          "before. The kinds: " + KINDS_MEAN + " " + ANSWER)
# Dollars a million tokens at the round's prices: fresh input, output, cached read.
PRICES = {"claude-opus-5-5": (3.36, 16.8, 0.168), "claude-haiku-5-5": (0.084, 0.42, 0.008),
          "gpt-6.3-astra": (6.56, 32.8, 0.328)}
ARMS = {"opus-side": ("claude-opus-5-5", "high"), "astra-side": ("gpt-6.3-astra", "high"),
        "haiku-side": ("claude-haiku-5-5", "low")}
KIND_LABEL = re.compile(r"^[^\w]{0,16}kind of work[^\w:]{0,8}:", re.I)


def bare(summary):
    """The summary less every kind line, as the harness keeps it."""
    return "\n".join(line for line in summary.split("\n") if not KIND_LABEL.match(line)).strip()


def call(path, body):
    conn = http.client.HTTPConnection("127.0.0.1", 7427, timeout=900)
    conn.request("POST", path, json.dumps(body),
                 {"content-type": "application/json", "anthropic-version": "2023-06-01"})
    resp = conn.getresponse()
    raw = resp.read()
    conn.close()
    return resp.status, raw


def ask(model, effort, summary):
    fault = None
    for attempt in range(6):
        while os.getloadavg()[0] > 96:
            time.sleep(20)
        try:
            p_in, p_out, p_read = PRICES[model]
            if model.startswith("claude"):
                status, raw = call("/apis/anthropic/v1/messages", {
                    "model": model, "max_tokens": 3000, "system": [{"type": "text", "text": SYSTEM}],
                    "messages": [{"role": "user", "content": summary}],
                    "thinking": {"type": "adaptive"}, "output_config": {"effort": effort}})
                if status == 200:
                    d = json.loads(raw)
                    u = d.get("usage", {})
                    text = "".join(b.get("text", "") for b in d.get("content", []) if b.get("type") == "text")
                    fresh, out, read = u.get("input_tokens", 0), u.get("output_tokens", 0), u.get("cache_read_input_tokens", 0)
            else:
                status, raw = call("/v1/responses", {
                    "model": model, "instructions": SYSTEM, "input": summary,
                    "reasoning": {"effort": effort}, "max_output_tokens": 6000})
                if status == 200:
                    d = json.loads(raw)
                    u = d.get("usage", {})
                    text = "".join(c.get("text", "") for o in d.get("output", []) for c in (o.get("content") or [])
                                   if c.get("type") == "output_text")
                    read = (u.get("input_tokens_details") or {}).get("cached_tokens", 0)
                    fresh, out = u.get("input_tokens", 0) - read, u.get("output_tokens", 0)
            if status != 200:
                fault = f"{status}: {raw[:300].decode(errors='replace')}"
                if status in (400, 413):
                    break
                time.sleep(min(60, 8 * (attempt + 1)))
                continue
            return {"text": text, "usd": (fresh * p_in + out * p_out + read * p_read) / 1e6, "error": None,
                    "usage": {"in": fresh, "out": out, "read": read}}
        except Exception as e:  # noqa: BLE001
            fault = f"{type(e).__name__}: {e}"[:300]
            time.sleep(5 * (attempt + 1))
    return {"text": "", "usd": 0.0, "usage": {}, "error": fault}


def parse(text):
    m = re.search(r'"kind"\s*:\s*"([a-z]+)"', text)
    return m.group(1) if m and m.group(1) in KINDS else None


def main():
    arm = sys.argv[1]
    workers = int(sys.argv[2]) if len(sys.argv) > 2 else 8
    limit = int(sys.argv[3]) if len(sys.argv) > 3 else None
    model, effort = ARMS[arm]
    path = os.path.join(HOME, "out/ans", f"{arm}.jsonl")
    done = ({json.loads(line)["key"] for line in open(path) if '"kind": null' not in line}
            if os.path.exists(path) else set())
    todo = sorted(name[:-5] for name in os.listdir(os.path.join(HOME, "out/sum")) if name[:-5] not in done)
    if limit:
        todo = todo[:limit]
    out = open(path, "a")
    lock = threading.Lock()
    spent = [0.0, 0, 0]

    def one(key):
        summary = bare(json.load(open(os.path.join(HOME, "out/sum", f"{key}.json")))["summary"])
        ans = ask(model, effort, summary or "(empty)")
        with lock:
            out.write(json.dumps({"key": key, "kind": parse(ans["text"]), "usd": round(ans["usd"], 6),
                                  "usage": ans["usage"], "error": ans["error"]}) + "\n")
            out.flush()
            spent[0] += ans["usd"]
            spent[1] += 1
            spent[2] += 1 if ans["error"] else 0
            if spent[1] % 50 == 0:
                print(arm, spent[1], "of", len(todo), f"${spent[0]:.2f}", "errors", spent[2], flush=True)

    with ThreadPoolExecutor(workers) as pool:
        list(pool.map(one, todo))
    print(arm, "done", spent[1], f"${spent[0]:.2f}", "errors", spent[2])


if __name__ == "__main__":
    main()
