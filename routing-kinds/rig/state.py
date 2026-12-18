#!/usr/bin/env python3
"""The state of a real session just before one of its entries, as messages a model can be sent.

  units(path, cut, budget) -> the tail of the session before entry `cut`, as a list of
      ("user", text) | ("assistant", text, [(id, name, args)]) | ("result", id, name, text)
  anthropic(units, pin) / openai(units, pin) -> the provider's message list

The head says the session's first words and that earlier turns are not shown; the tail is the
real turns, tool calls and results as they were (results cut to a length, thinking left out,
since it is not resent across models). `pin` names the piece of work in hand, as a note of the
harness's closing the last user turn.
"""
import json, re

def cut(s, head, tail=0):
    if len(s) <= head + tail + 40:
        return s
    return s[:head] + f" …[{len(s) - head - tail} chars cut]… " + (s[-tail:] if tail else "")

def text_of(content):
    if isinstance(content, str):
        return content
    return "\n".join(b.get("text", "") for b in content or [] if isinstance(b, dict) and b.get("type") == "text")

def _clip(args):
    """Tool arguments with any long string cut, so a 30 KB write is not resent whole."""
    if isinstance(args, dict):
        return {k: _clip(v) for k, v in args.items()}
    if isinstance(args, list):
        return [_clip(v) for v in args]
    if isinstance(args, str):
        return cut(args, 1200, 200)
    return args

def units(path, stop, budget=30_000):
    all_units, first, dropped = [], None, 0
    for i, line in enumerate(open(path, errors="replace")):
        if i >= stop:
            break
        try:
            e = json.loads(line)
        except json.JSONDecodeError:
            continue
        kind = e.get("type")
        if kind == "message":
            m = e["message"]
            role = m.get("role")
            if role == "user":
                t = text_of(m.get("content"))
                if first is None:
                    first = t
                all_units.append(("user", cut(t, 6000, 1000)))
            elif role == "assistant":
                said, calls = [], []
                for b in m.get("content") or []:
                    if isinstance(b, dict) and b.get("type") == "text" and b.get("text", "").strip():
                        said.append(b["text"])
                    elif isinstance(b, dict) and b.get("type") == "toolCall":
                        calls.append((re.sub(r"[^a-zA-Z0-9_-]", "_", b.get("id") or f"c{i}")[:60], b["name"], _clip(b.get("arguments") or {})))
                if said or calls:
                    all_units.append(("assistant", "\n".join(said), calls))
            elif role == "toolResult":
                all_units.append(("result", re.sub(r"[^a-zA-Z0-9_-]", "_", m.get("toolCallId") or "")[:60], m.get("toolName"),
                                  cut(text_of(m.get("content")), 1400, 500) or "(no output)"))
        elif kind == "custom_message" and e.get("customType") in ("mesh", "job-results"):
            all_units.append(("user", cut(text_of(e.get("content")), 700, 100)))
        elif kind == "compaction":
            all_units = [("user", "[The session was compacted here. Its summary:]\n" + cut(e.get("summary", ""), 5000, 1500))]
    # The tail: walk back to the budget, then forward to a clean opening (never a result).
    size, at = 0, len(all_units)
    while at > 0 and size < budget:
        at -= 1
        u = all_units[at]
        size += len(u[1] if u[0] != "result" else u[3]) + (len(json.dumps(u[2])) if u[0] == "assistant" else 0)
    while at < len(all_units) and all_units[at][0] == "result":
        at += 1
    tail = all_units[at:]
    head = "[Harness note: this is a long-running session; its earlier turns are not shown here.]"
    if at > 0 and first:
        head += " It began with these words:\n\n" + cut(first, 2500, 300) + f"\n\n[… {at} earlier entries not shown …]"
    # A call with no result in the tail gets one, and a result with no call is dropped.
    called = {c[0] for u in tail if u[0] == "assistant" for c in u[2]}
    answered = {u[1] for u in tail if u[0] == "result"}
    out = [("user", head)]
    for u in tail:
        if u[0] == "result" and u[1] not in called:
            continue
        out.append(u)
        if u[0] == "assistant":
            for c in u[2]:
                if c[0] not in answered:
                    out.append(("result", c[0], c[1], "(no result recorded)"))
                    answered.add(c[0])
    # Results must directly follow their call: reorder each assistant's results behind it.
    ordered, pending = [], {}
    for u in out:
        if u[0] == "result":
            pending.setdefault(u[1], u)
    seen = set()
    for u in out:
        if u[0] == "result":
            continue
        ordered.append(u)
        if u[0] == "assistant":
            for c in u[2]:
                if c[0] in pending and c[0] not in seen:
                    ordered.append(pending[c[0]])
                    seen.add(c[0])
    return ordered

# The pin closes the state. Where the real session went on to start another session on the
# piece, the pin says that much (the decision was made on a plan far back in the session, out
# of the tail's sight), and the trial measures which kind and model the start names. Where
# the real session did the piece itself, the pin says only what the piece is, and the trial
# measures whether the parent keeps it or hands it over as well.
PIN = {"H": "[Harness note: this session has decided to hand the following piece of work to a new cell, and starts that cell next: {what}]",
       "S": "[Harness note: the next piece of work in this session's hands: {what}]",
       "K": "[Harness note: the next piece of work in this session's hands: {what}]"}

def anthropic(us, pin=None):
    msgs = []
    def push(role, block):
        if msgs and msgs[-1]["role"] == role:
            msgs[-1]["content"].append(block)
        else:
            msgs.append({"role": role, "content": [block]})
    for u in us:
        if u[0] == "user":
            push("user", {"type": "text", "text": u[1] or "(empty)"})
        elif u[0] == "assistant":
            if u[1]:
                push("assistant", {"type": "text", "text": u[1]})
            for cid, name, args in u[2]:
                push("assistant", {"type": "tool_use", "id": cid, "name": name, "input": args})
        else:
            push("user", {"type": "tool_result", "tool_use_id": u[1], "content": u[3]})
    if pin:
        push("user", {"type": "text", "text": pin})
    # tool_result blocks must head their user message.
    for m in msgs:
        if m["role"] == "user":
            m["content"].sort(key=lambda b: 0 if b["type"] == "tool_result" else 1)
    return msgs

def openai(us, pin=None):
    items = []
    for u in us:
        if u[0] == "user":
            items.append({"role": "user", "content": [{"type": "input_text", "text": u[1] or "(empty)"}]})
        elif u[0] == "assistant":
            if u[1]:
                items.append({"role": "assistant", "content": [{"type": "output_text", "text": u[1]}]})
            for cid, name, args in u[2]:
                items.append({"type": "function_call", "call_id": cid, "name": name, "arguments": json.dumps(args)})
        else:
            items.append({"type": "function_call_output", "call_id": u[1], "output": u[3]})
    if pin:
        items.append({"role": "user", "content": [{"type": "input_text", "text": pin}]})
    return items
