#!/usr/bin/env python3
"""Replay a watcher's wake on another model: the real request, one answer, no tool run.

  replay.py <arm> <keys-file> [workers]

Arms: opus-medium, sonnet-medium, haiku-high, fable-high (the control: Fable asked again).
For each wake rebuilt by rebuild.py, each of its kept turns is asked in order with the
conversation exactly as Fable left it up to that turn (Fable's own calls and their real
results), and the model's answer is kept beside Fable's. Nothing the model calls is run.
Writes out/replay/ans/<arm>/<run>.json. The answers hold session text and stay local.
"""
import http.client
import json
import os
import sys
import threading
import time
from concurrent.futures import ThreadPoolExecutor

HOME = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ARMS = {"opus-medium": ("claude-opus-5-5", "medium"), "sonnet-medium": ("claude-sonnet-5-5", "medium"),
        "haiku-high": ("claude-haiku-5-5", "high"), "fable-high": ("claude-fable-5-2", "high")}
# fresh input, output, cache read; a five-minute write is 1.25 times fresh input
PRICES = {"claude-opus-5-5": (3.36, 16.8, 0.168), "claude-sonnet-5-5": (1.26, 6.3, 0.063),
          "claude-haiku-5-5": (0.084, 0.42, 0.008), "claude-fable-5-2": (6.72, 33.6, 0.168)}


def to_messages(ctx):
    """The log's entries as the provider's messages: results first, orphans made plain text."""
    out = []
    for c in ctx:
        if c["role"] == "assistant":
            role, blocks = "assistant", [dict(b) for b in c["blocks"]]
        elif c["role"] == "result":
            role = "user"
            blocks = [{"type": "tool_result", "tool_use_id": c["call"], "content": c["text"] or "(no output)",
                       **({"is_error": True} if c["error"] else {})}]
        else:
            role, blocks = "user", ([{"type": "text", "text": c["text"]}] if c["text"].strip() else [])
        if not blocks:
            continue
        if out and out[-1]["role"] == role:
            out[-1]["content"] += blocks
        else:
            out.append({"role": role, "content": blocks})
    for i, m in enumerate(out):
        if m["role"] == "assistant":
            answered = set()
            if i + 1 < len(out):
                answered = {b["tool_use_id"] for b in out[i + 1]["content"] if b["type"] == "tool_result"}
            kept = [b for b in m["content"] if b["type"] != "tool_use" or b["id"] in answered]
            m["content"] = kept or [{"type": "text", "text": "(a call that was not run)"}]
        else:
            asked = set()
            if i > 0:
                asked = {b["id"] for b in out[i - 1]["content"] if b["type"] == "tool_use"}
            fixed = []
            for b in m["content"]:
                if b["type"] == "tool_result" and b["tool_use_id"] not in asked:
                    fixed.append({"type": "text", "text": "[result of an earlier call]\n" + str(b["content"])})
                else:
                    fixed.append(b)
            m["content"] = [b for b in fixed if b["type"] == "tool_result"] + [b for b in fixed if b["type"] != "tool_result"]
    if out and out[0]["role"] != "user":
        out.insert(0, {"role": "user", "content": [{"type": "text", "text": "(the session carries on)"}]})
    if out and out[-1]["role"] != "user":
        out.append({"role": "user", "content": [{"type": "text", "text": "(carry on)"}]})
    return out


def ask(model, effort, system, tools, messages):
    messages = [dict(m) for m in messages]
    last = dict(messages[-1])
    last["content"] = [dict(b) for b in last["content"]]
    last["content"][-1]["cache_control"] = {"type": "ephemeral"}
    messages[-1] = last
    tools = [dict(t) for t in tools]
    if tools:
        tools[-1]["cache_control"] = {"type": "ephemeral"}
    body = {"model": model, "max_tokens": 6000, "system": [{"type": "text", "text": system, "cache_control": {"type": "ephemeral"}}],
            "tools": tools, "messages": messages, "thinking": {"type": "adaptive"}, "output_config": {"effort": effort}}
    payload = json.dumps(body)
    fault = None
    for attempt in range(8):
        try:
            conn = http.client.HTTPConnection("127.0.0.1", 7427, timeout=900)
            conn.request("POST", "/apis/anthropic/v1/messages", payload,
                         {"content-type": "application/json", "anthropic-version": "2023-06-01"})
            resp = conn.getresponse()
            raw = resp.read()
            conn.close()
            if resp.status != 200:
                fault = f"{resp.status}: {raw[:600].decode(errors='replace')}"
                if resp.status in (400, 413):
                    break
                time.sleep(min(60, 8 * (attempt + 1)))
                continue
            d = json.loads(raw)
            u = d.get("usage", {})
            p_in, p_out, p_read = PRICES[model]
            usd = (u.get("input_tokens", 0) * p_in + u.get("output_tokens", 0) * p_out
                   + u.get("cache_read_input_tokens", 0) * p_read
                   + u.get("cache_creation_input_tokens", 0) * 1.25 * p_in) / 1e6
            blocks = [b for b in d.get("content", []) if b.get("type") in ("text", "tool_use")]
            return {"blocks": blocks, "stop": d.get("stop_reason"), "usage": u, "usd": usd, "error": None}
        except Exception as e:  # noqa: BLE001
            fault = f"{type(e).__name__}: {e}"[:400]
            time.sleep(5 * (attempt + 1))
    return {"blocks": [], "stop": None, "usage": {}, "usd": 0.0, "error": fault}


def main():
    arm, keys_file = sys.argv[1], sys.argv[2]
    workers = int(sys.argv[3]) if len(sys.argv) > 3 else 6
    model, effort = ARMS[arm]
    keys = [k.strip() for k in open(keys_file) if k.strip()]
    out_dir = os.path.join(HOME, "out/replay/ans", arm)
    os.makedirs(out_dir, exist_ok=True)
    lock = threading.Lock()
    spent = [0.0, 0, 0]

    def one(k):
        dst = os.path.join(out_dir, f"{k}.json")
        src = os.path.join(HOME, "out/replay/req", f"{k}.json")
        if os.path.exists(dst) or not os.path.exists(src):
            return
        req = json.load(open(src))
        answers = []
        for cut, real in zip(req["cuts"], req["real"]):
            if not real:  # a turn that failed in the log: nothing to compare with
                answers.append({"blocks": [], "stop": None, "usage": {}, "usd": 0.0, "error": "skipped"})
                continue
            answers.append(ask(model, effort, req["system"], req["tools"], to_messages(req["ctx"][:cut])))
        json.dump({"run": k, "arm": arm, "answers": answers}, open(dst, "w"))
        with lock:
            spent[0] += sum(a["usd"] for a in answers)
            spent[1] += 1
            spent[2] += sum(1 for a in answers if a["error"] and a["error"] != "skipped")
            if spent[1] % 10 == 0:
                print(arm, spent[1], f"${spent[0]:.2f}", "errors", spent[2], flush=True)

    with ThreadPoolExecutor(workers) as pool:
        list(pool.map(one, keys))
    print(arm, "done", spent[1], f"${spent[0]:.2f}", "errors", spent[2])


if __name__ == "__main__":
    main()
