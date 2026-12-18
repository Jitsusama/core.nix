#!/usr/bin/env python3
"""What one tapped request holds, by part: bytes of standing text (system),
of declared tools, of the conversation, and the usage its answer reports.
Usage: start_parts.py <tap-folder> [n ...]"""
import json, re, sys
from pathlib import Path
tap = Path(sys.argv[1])
ns = sys.argv[2:] or sorted({p.name[:4] for p in tap.glob("*.request.json")})
def size(o): return len(json.dumps(o, ensure_ascii=False))
for n in ns:
    raw = (tap / f"{n}.request.json").read_bytes()
    if not raw: continue
    b = json.loads(raw)
    path = (tap / f"{n}.path").read_text().strip()
    if "system" in b or "/messages" in path:   # anthropic-messages
        system = b.get("system") or []
        sysb = sum(len(x.get("text", "")) for x in system) if isinstance(system, list) else len(system)
        marks = [i for i, x in enumerate(system) if isinstance(x, dict) and x.get("cache_control")] if isinstance(system, list) else []
        tools = b.get("tools") or []
        msgs = b.get("messages") or []
        eff = (b.get("output_config") or {}).get("effort") or (b.get("thinking") or {})
    else:                                      # openai-responses
        sysb = len(b.get("instructions") or "")
        inp = b.get("input") or []
        dev = [x for x in inp if isinstance(x, dict) and x.get("role") in ("developer", "system")]
        sysb += sum(size(x.get("content")) for x in dev)
        marks = [b.get("prompt_cache_key"), b.get("prompt_cache_retention")]
        tools = b.get("tools") or []
        msgs = [x for x in inp if x not in dev]
        eff = b.get("reasoning")
    names = [t.get("name") or (t.get("function") or {}).get("name") or t.get("type") for t in tools]
    resp = (tap / f"{n}.response").read_bytes().decode("utf8", "replace")
    usage = {}
    for m in re.finditer(r'"usage":\s*(\{[^{}]*(?:\{[^{}]*\}[^{}]*)*\})', resp):
        try: usage.update(json.loads(m.group(1)))
        except Exception: pass
    print(json.dumps({"n": n, "path": path, "model": b.get("model"), "effort": eff,
        "system_chars": sysb, "cache_marks": marks, "tools": len(tools), "tools_chars": size(tools),
        "messages": len(msgs), "messages_chars": size(msgs), "max_tokens": b.get("max_tokens") or b.get("max_output_tokens"),
        "usage": usage, "tool_names": names}))
