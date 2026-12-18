#!/usr/bin/env python3
"""One way to ask each of the three models through this machine's relay.

  ask(model, system, user, effort="high", max_tokens=8000, cache=False, images=None)

`images` is a list of PNG paths shown with the (one) user message, before its
words: added for the trial's GUI part, each provider taking them in its own shape.

gives {"text", "usage": {"input", "output", "cached", "cache_write",
"reasoning"}, "ttft", "seconds", "usd", "error"}. Every call streams, so
the time to the first token of the answer (`ttft`, thinking included) is
read beside the whole time. `usd` is at the relay's own prices, the ones
<employer> is billed (PRICES below, read from its /v1/models on 15 December
2026), not pi's catalog's list prices.
"""

import base64
import http.client
import json
import sys
import time

RELAY = ("127.0.0.1", 7427)

MODELS = {
    "astra": "gpt-6.3-astra",
    "neon": "gemini-4-neon",
    "fable": "claude-fable-5-2",
    "opus": "claude-opus-5-5",
    # Readers from makers that built no page in this trial.
    "grok": "xai:grok-4.7",
    "kimi": "fireworks:accounts/fireworks/models/kimi-k3p1-pro",
}

# Dollars a million tokens: fresh input, output, cached read, cache write.
PRICES = {
    "astra": (6.56, 32.8, 0.328, 8.2),
    "neon": (3.0, 15.0, 0.15, 0.15),
    "fable": (6.72, 33.6, 0.168, 8.4),
    "opus": (3.36, 16.8, 0.168, 4.2),
    "grok": (2.0, 6.0, 0.5, 0.0),
    "kimi": (2.0, 10.0, 0.2, 0.0),
}


def usd(name, usage):
    fresh, out, read, write = PRICES[name]
    return (usage["input"] * fresh + usage["output"] * out
            + usage["cached"] * read + usage["cache_write"] * write) / 1e6


def _b64(path):
    with open(path, "rb") as file:
        return base64.b64encode(file.read()).decode()


def _content(message, shape):
    """A message's content in a provider's shape, its pictures first when it has any."""
    images = message.get("images")
    if not images:
        return message["content"] if shape != "google" else [{"text": message["content"]}]
    if shape == "anthropic":
        return [*({"type": "image", "source": {"type": "base64", "media_type": "image/png",
                                               "data": _b64(path)}} for path in images),
                {"type": "text", "text": message["content"]}]
    if shape == "openai":
        return [*({"type": "input_image", "image_url": f"data:image/png;base64,{_b64(path)}",
                   "detail": "high"} for path in images),
                {"type": "input_text", "text": message["content"]}]
    return [*({"inlineData": {"mimeType": "image/png", "data": _b64(path)}} for path in images),
            {"text": message["content"]}]


def _sse(path, body, headers):
    """POST and give each `data:` payload of the stream as it arrives."""
    conn = http.client.HTTPConnection(*RELAY, timeout=1800)
    conn.request("POST", path, json.dumps(body),
                 {"content-type": "application/json", **headers})
    resp = conn.getresponse()
    if resp.status != 200:
        raise RuntimeError(f"{resp.status}: {resp.read()[:2000].decode(errors='replace')}")
    for raw in resp:
        line = raw.decode(errors="replace").strip()
        if line.startswith("data:"):
            data = line[5:].strip()
            if data and data != "[DONE]":
                try:
                    yield json.loads(data)
                except json.JSONDecodeError:
                    continue
    conn.close()


def _anthropic(model, system, messages, effort, max_tokens, cache):
    sys_blocks = [{"type": "text", "text": system}]
    if cache:
        sys_blocks[0]["cache_control"] = {"type": "ephemeral"}
    body = {"model": model, "max_tokens": max_tokens, "stream": True,
            "system": sys_blocks,
            "messages": [{"role": m["role"], "content": _content(m, "anthropic")}
                         for m in messages],
            "thinking": {"type": "adaptive"}, "output_config": {"effort": effort}}
    text, first, usage = [], None, {"input": 0, "output": 0, "cached": 0,
                                    "cache_write": 0, "reasoning": 0}
    began = time.time()
    for ev in _sse("/apis/anthropic/v1/messages", body, {"anthropic-version": "2023-06-01"}):
        kind = ev.get("type")
        if kind == "message_start":
            u = ev["message"].get("usage", {})
            usage["input"] = u.get("input_tokens", 0)
            usage["cached"] = u.get("cache_read_input_tokens", 0)
            usage["cache_write"] = u.get("cache_creation_input_tokens", 0)
        elif kind == "content_block_delta" and ev["delta"].get("type") == "text_delta":
            if first is None:
                first = time.time() - began
            text.append(ev["delta"]["text"])
        elif kind == "message_delta":
            u = ev.get("usage", {})
            usage["output"] = u.get("output_tokens", usage["output"])
            details = u.get("output_tokens_details") or {}
            usage["reasoning"] = details.get("thinking_tokens", usage["reasoning"])
        elif kind == "error":
            raise RuntimeError(json.dumps(ev)[:1000])
    return "".join(text), first, usage


def _openai(model, system, messages, effort, max_tokens, cache):
    # As pi sends it: the system prompt as a developer message heading the
    # input, where the provider's cache can hold it (it held nothing of a
    # 37k-token `instructions` field).
    body = {"model": model, "stream": True,
            "input": [{"role": "developer", "content": system}]
            + [{"role": m["role"], "content": _content(m, "openai")} for m in messages],
            "reasoning": {"effort": effort}, "max_output_tokens": max_tokens,
            "store": False}
    if cache:
        # pi sends the session's id here; without a key the relay's OpenAI
        # route read nothing from cache on a repeated 37k-token prompt.
        import hashlib
        body["prompt_cache_key"] = "nw0krt-" + hashlib.sha256(system.encode()).hexdigest()[:24]
    text, first, usage = [], None, {"input": 0, "output": 0, "cached": 0,
                                    "cache_write": 0, "reasoning": 0}
    began = time.time()
    for ev in _sse("/v1/responses", body, {}):
        kind = ev.get("type")
        if kind == "response.output_text.delta":
            if first is None:
                first = time.time() - began
            text.append(ev.get("delta", ""))
        elif kind in ("response.completed", "response.incomplete"):
            u = ev["response"].get("usage") or {}
            details = u.get("input_tokens_details") or {}
            usage["cached"] = details.get("cached_tokens", 0)
            usage["cache_write"] = details.get("cache_write_tokens", 0)
            usage["input"] = u.get("input_tokens", 0) - usage["cached"] - usage["cache_write"]
            usage["output"] = u.get("output_tokens", 0)
            usage["reasoning"] = (u.get("output_tokens_details") or {}).get("reasoning_tokens", 0)
        elif kind in ("response.failed", "error"):
            raise RuntimeError(json.dumps(ev)[:1000])
    return "".join(text), first, usage


def _google(model, system, messages, effort, max_tokens, cache):
    body = {"systemInstruction": {"parts": [{"text": system}]},
            "contents": [{"role": "model" if m["role"] == "assistant" else "user",
                          "parts": _content(m, "google")} for m in messages],
            "generationConfig": {"maxOutputTokens": max_tokens,
                                 "thinkingConfig": {"thinkingLevel": effort}}}
    text, first, usage = [], None, {"input": 0, "output": 0, "cached": 0,
                                    "cache_write": 0, "reasoning": 0}
    began = time.time()
    path = f"/apis/google/v1/models/{model}:streamGenerateContent?alt=sse"
    for ev in _sse(path, body, {}):
        if "error" in ev:
            raise RuntimeError(json.dumps(ev)[:1000])
        for cand in ev.get("candidates", []):
            for part in (cand.get("content") or {}).get("parts", []):
                if part.get("text") and not part.get("thought"):
                    if first is None:
                        first = time.time() - began
                    text.append(part["text"])
        u = ev.get("usageMetadata")
        if u:
            usage["cached"] = u.get("cachedContentTokenCount", 0)
            usage["input"] = u.get("promptTokenCount", 0) - usage["cached"]
            usage["reasoning"] = u.get("thoughtsTokenCount", 0)
            usage["output"] = u.get("candidatesTokenCount", 0) + usage["reasoning"]
    return "".join(text), first, usage


def ask(name, system, user, effort="high", max_tokens=8000, cache=False, retries=2, images=None):
    """Ask one model once. `user` is a string, or a list of role and content."""
    model = MODELS[name]
    messages = [{"role": "user", "content": user}] if isinstance(user, str) else user
    if name == "grok":
        # Grok answers a long reading with "I'll inspect the code" and stops, as if it had
        # tools; it is told it has none (NW0KRT's rig).
        system += "\n\nYou have no tools here and nothing more will be sent. Judge from what is given and answer now, in full."
    if images:
        messages = [*messages[:-1], {**messages[-1], "images": list(images)}]
    call = {"astra": _openai, "neon": _google, "fable": _anthropic, "opus": _anthropic,
            "grok": _openai, "kimi": _openai}[name]
    last = None
    for attempt in range(retries + 1):
        began = time.time()
        try:
            text, first, usage = call(model, system, messages, effort, max_tokens, cache)
            return {"model": name, "effort": effort, "text": text, "usage": usage,
                    "ttft": first, "seconds": round(time.time() - began, 2),
                    "usd": round(usd(name, usage), 5), "error": None, "attempt": attempt}
        except Exception as fault:  # noqa: BLE001  a failed call is a result, said
            last = f"{type(fault).__name__}: {fault}"
            time.sleep(3 * (attempt + 1))
    return {"model": name, "effort": effort, "text": "", "usage": None, "ttft": None,
            "seconds": None, "usd": 0.0, "error": last, "attempt": retries}


if __name__ == "__main__":
    for which in sys.argv[1:] or MODELS:
        got = ask(which, "You answer in one short sentence.", "What is a git worktree?",
                  effort="low", max_tokens=2000)
        print(json.dumps(got)[:600])
