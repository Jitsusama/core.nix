#!/usr/bin/env python3
"""Replay the watch session's passes on another model: the real request, one answer, no tool run.

  replay.py <arm> <data-dir> [workers] [chain ...]

Arms: sonnet-medium, fable-high (the control: Fable asked again). Every turn of every kept
pass is asked with the conversation exactly as Fable left it up to that turn (Fable's own
calls and their real results), as 03JP96's replay.py does, and the model's answer is kept
beside Fable's. Nothing the model calls is run. The turns of a chain (the stretch between
two compactions) are asked in order, so each reads the one before from the provider's
cache. Writes <data>/ans/<arm>/<chain>.jsonl, one line a turn. The answers hold session
text and stay in the scratch.

Two things differ from what the session was sent, in both arms alike:
- no thinking of earlier turns is carried (another model can't be handed it);
- within a chain the tools declared are every tool the chain ever held and the standing
  text is the chain's last, with the harness's store path made one string, so that a tool
  loaded or a harness reloaded mid-chain does not write the whole context again.
"""
import http.client
import json
import os
import re
import sys
import threading
import time
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import slots  # noqa: E402

ARMS = {"sonnet-medium": ("claude-sonnet-5-5", "medium"), "fable-high": ("claude-fable-5-2", "high"),
        "sonnet-high": ("claude-sonnet-5-5", "high"), "opus-medium": ("claude-opus-5-5", "medium"),
        "opus-high": ("claude-opus-5-5", "high")}
# Arms that carry a standing addition: a few words set at the end of the standing text, as a
# session started as a watcher would be told its job. rig/wordings.json holds them by arm:
# {"<arm>": {"model": ..., "effort": ..., "add": "..."}}.
ADDS = {}
_wordings = os.path.join(os.path.dirname(os.path.abspath(__file__)), "wordings.json")
if os.path.exists(_wordings):
    for _arm, _w in json.load(open(_wordings)).items():
        ARMS[_arm] = (_w["model"], _w["effort"])
        ADDS[_arm] = _w["add"]
# The relay's prices, dollars a million tokens: fresh input, output, cache read. A write
# kept five minutes is 1.25 times fresh input; that is what the replay itself is billed.
PRICES = {"claude-sonnet-5-5": (1.26, 6.3, 0.063), "claude-fable-5-2": (6.72, 33.6, 0.168),
          "claude-opus-5-5": (3.36, 16.8, 0.168)}
# The relay spreads a bare model name over several vendors' accounts, and a context one
# account cached is written whole again on the next; this road forwards to Anthropic's own
# account alone, so a chain's turns read each other's cache.
ROAD = os.environ.get("ROAD", "/vendors/anthropic/v1/messages")
STORE = re.compile(r"/nix/store/[a-z0-9]{32}-agentic-harness-pi-[0-9.]+-[0-9a-f]+")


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


def standing(chain, arm=None):
    """One standing text and one tool list for a whole chain; an arm's addition ends the text."""
    tools, system = {}, ""
    for t in chain["turns"]:
        v = chain["versions"][str(t["version"])]
        for tool in v["tools"]:
            tools[tool["name"]] = tool
        system = v["system"]
    system = STORE.sub("/nix/store/agentic-harness-pi", system)
    if arm in ADDS:
        system += "\n\n" + ADDS[arm]
    return system, list(tools.values())


def stream(body):
    """POST and read the answer as it streams: blocks, why it stopped, usage, who served it."""
    conn = http.client.HTTPConnection("127.0.0.1", 7427, timeout=900)
    conn.request("POST", ROAD, json.dumps(body),
                 {"content-type": "application/json", "anthropic-version": "2023-06-01"})
    resp = conn.getresponse()
    if resp.status != 200:
        raw = resp.read()[:800].decode(errors="replace")
        conn.close()
        raise RuntimeError(f"{resp.status}: {raw}")
    served = resp.getheader("x-relay-provider")
    blocks, usage, stop, partial = {}, {}, None, {}
    for raw in resp:
        line = raw.decode(errors="replace").strip()
        if not line.startswith("data:"):
            continue
        try:
            ev = json.loads(line[5:])
        except json.JSONDecodeError:
            continue
        kind = ev.get("type")
        if kind == "message_start":
            usage.update(ev["message"].get("usage") or {})
        elif kind == "content_block_start":
            b = ev["content_block"]
            if b.get("type") == "text":
                blocks[ev["index"]] = {"type": "text", "text": b.get("text", "")}
            elif b.get("type") == "tool_use":
                blocks[ev["index"]] = {"type": "tool_use", "id": b.get("id"), "name": b.get("name"), "input": {}}
                partial[ev["index"]] = []
        elif kind == "content_block_delta":
            d = ev["delta"]
            if d.get("type") == "text_delta" and ev["index"] in blocks:
                blocks[ev["index"]]["text"] += d["text"]
            elif d.get("type") == "input_json_delta" and ev["index"] in partial:
                partial[ev["index"]].append(d.get("partial_json", ""))
        elif kind == "message_delta":
            stop = (ev.get("delta") or {}).get("stop_reason") or stop
            usage.update({k: v for k, v in (ev.get("usage") or {}).items() if v is not None})
        elif kind == "error":
            conn.close()
            raise RuntimeError(json.dumps(ev)[:800])
    conn.close()
    if stop is None:
        raise RuntimeError("the stream ended with no stop")
    for i, parts in partial.items():
        try:
            blocks[i]["input"] = json.loads("".join(parts) or "{}")
        except json.JSONDecodeError:
            blocks[i]["input"] = {"_cut_off": "".join(parts)[:4000]}
    return [blocks[i] for i in sorted(blocks)], stop, usage, served


def ask(model, effort, system, tools, messages, marks):
    messages = [dict(m) for m in messages]
    for i in marks:
        m = dict(messages[i])
        m["content"] = [dict(b) for b in m["content"]]
        m["content"][-1]["cache_control"] = {"type": "ephemeral"}
        messages[i] = m
    body = {"model": model, "max_tokens": 16000, "stream": True,
            "system": [{"type": "text", "text": system, "cache_control": {"type": "ephemeral"}}],
            "tools": tools, "messages": messages, "thinking": {"type": "adaptive"}, "output_config": {"effort": effort}}
    fault = None
    began = time.time()
    for attempt in range(8):
        try:
            with slots.one():      # eight requests at once over the whole rig, and none while the load is past 96
                blocks, stop, u, served = stream(body)
            p_in, p_out, p_read = PRICES[model]
            usd = (u.get("input_tokens", 0) * p_in + u.get("output_tokens", 0) * p_out
                   + u.get("cache_read_input_tokens", 0) * p_read
                   + u.get("cache_creation_input_tokens", 0) * 1.25 * p_in) / 1e6
            return {"blocks": blocks, "stop": stop, "usd": usd, "error": None, "served": served,
                    "seconds": round(time.time() - began, 1), "tries": attempt + 1,
                    "usage": {"input": u.get("input_tokens", 0), "output": u.get("output_tokens", 0),
                              "read": u.get("cache_read_input_tokens", 0), "write": u.get("cache_creation_input_tokens", 0),
                              "thinking": (u.get("output_tokens_details") or {}).get("thinking_tokens", 0)}}
        except Exception as e:  # noqa: BLE001
            fault = f"{type(e).__name__}: {e}"[:600]
            if fault.startswith("RuntimeError: 400") or fault.startswith("RuntimeError: 413"):
                break
            time.sleep(min(60, 6 * (attempt + 1)))
    return {"blocks": [], "stop": None, "usage": {}, "usd": 0.0, "error": fault, "served": None,
            "seconds": round(time.time() - began, 1), "tries": attempt + 1}


def main():
    arm, data = sys.argv[1], sys.argv[2]
    workers = int(sys.argv[3]) if len(sys.argv) > 3 else 6
    only = set(sys.argv[4:])
    limit = int(os.environ.get("TURNS", "0"))
    # PASSES=3,17,40 asks only the turns of those passes (a trial of a wording).
    chosen = {int(p) for p in os.environ.get("PASSES", "").split(",") if p.strip()}
    model, effort = ARMS[arm]
    out_dir = os.path.join(data, "ans", arm)
    os.makedirs(out_dir, exist_ok=True)
    names = sorted(os.listdir(os.path.join(data, "chains")), key=lambda n: int(n[:-5]))
    names = [n for n in names if not only or n[:-5] in only]
    lock = threading.Lock()
    spent = [0.0, 0, 0]

    def one(name):
        chain = json.load(open(os.path.join(data, "chains", name)))
        dst = os.path.join(out_dir, name[:-5] + ".jsonl")
        done = set()
        if os.path.exists(dst):
            done = {json.loads(line)["id"] for line in open(dst)}
        system, tools = standing(chain, arm)
        out = open(dst, "a")
        earlier = []          # ends of the messages the last two asked turns were sent
        asked = 0
        # Taken up again after a stop: the turns already asked may still be in the cache.
        for t in [t for t in chain["turns"] if t["id"] in done][-2:]:
            messages = to_messages(chain["ctx"][:t["cut"]])
            earlier.append((len(messages) - 1, messages[-1]))
        for t in chain["turns"]:
            if t["id"] in done or not t["real"]:
                continue      # a turn the log holds no answer for has nothing to compare with
            if chosen and t["pass"] not in chosen:
                continue
            if limit and asked >= limit:
                break
            messages = to_messages(chain["ctx"][:t["cut"]])
            marks = [i for i, last in earlier[-2:] if i < len(messages) - 1 and messages[i] == last]
            a = ask(model, effort, system, tools, messages, marks + [len(messages) - 1])
            asked += 1
            earlier.append((len(messages) - 1, messages[-1]))
            out.write(json.dumps({"chain": chain["chain"], "id": t["id"], "pass": t["pass"], "arm": arm, **a}) + "\n")
            out.flush()
            with lock:
                spent[0] += a["usd"]
                spent[1] += 1
                spent[2] += 1 if a["error"] else 0
                if spent[1] % 20 == 0:
                    print(arm, spent[1], f"${spent[0]:.2f}", "errors", spent[2], time.strftime("%H:%M:%S"), flush=True)

    with ThreadPoolExecutor(workers) as pool:
        list(pool.map(one, names))
    print(arm, "done", spent[1], f"${spent[0]:.2f}", "errors", spent[2], flush=True)


if __name__ == "__main__":
    main()
