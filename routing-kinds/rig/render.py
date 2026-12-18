#!/usr/bin/env python3
"""Read a pi session log (jsonl) as a list of plain entries a model can be shown.

  entries(path) -> [{"i": line number, "role": user|assistant|tool|peer|note, "text": str,
                     "calls": [(name, args)]}]

Thinking is left out: it is not resent across models, and a moment's state must be what any
model could be given. Tool arguments and results are cut to a length; the cut is said.
"""
import json, sys

def cut(s, head, tail=0):
    if len(s) <= head + tail + 40:
        return s
    return s[:head] + f" …[{len(s) - head - tail} chars cut]… " + (s[-tail:] if tail else "")

def text_of(content):
    if isinstance(content, str):
        return content
    return "\n".join(b.get("text", "") for b in content or [] if isinstance(b, dict) and b.get("type") == "text")

SHOWN_CUSTOM = {"mesh": "peer", "job-results": "note", "mesh-glance": None}

def entries(path, arg_cut=500, res_cut=(500, 200)):
    out = []
    for i, line in enumerate(open(path, errors="replace")):
        try:
            e = json.loads(line)
        except json.JSONDecodeError:
            continue
        kind = e.get("type")
        if kind == "message":
            m = e["message"]
            role = m.get("role")
            if role == "user":
                out.append({"i": i, "role": "user", "text": text_of(m.get("content")), "calls": []})
            elif role == "assistant":
                said, calls = [], []
                for b in m.get("content") or []:
                    if not isinstance(b, dict):
                        continue
                    if b.get("type") == "text" and b.get("text", "").strip():
                        said.append(b["text"])
                    elif b.get("type") == "toolCall":
                        calls.append((b["name"], b.get("arguments") or {}))
                out.append({"i": i, "role": "assistant", "text": "\n".join(said), "calls": calls})
            elif role == "toolResult":
                out.append({"i": i, "role": "tool", "name": m.get("toolName"),
                            "text": cut(text_of(m.get("content")), *res_cut), "calls": []})
        elif kind == "custom_message" and e.get("customType") in ("mesh", "job-results"):
            role = "peer" if e["customType"] == "mesh" else "note"
            out.append({"i": i, "role": role, "text": cut(text_of(e.get("content")), 1500, 300), "calls": []})
        elif kind == "compaction":
            out.append({"i": i, "role": "note", "text": "[The session was compacted here. Its summary:]\n" + cut(e.get("summary", ""), 6000, 1000), "calls": []})
    return out

def show(entry, arg_cut=500):
    head = {"user": "USER", "assistant": "ASSISTANT", "tool": f"TOOL RESULT ({entry.get('name')})",
            "peer": "MESH MESSAGE", "note": "NOTE"}[entry["role"]]
    lines = [f"### @{entry['i']} {head}"]
    if entry["text"]:
        lines.append(entry["text"])
    for name, args in entry["calls"]:
        lines.append(f"[tool call: {name} {cut(json.dumps(args, ensure_ascii=False), arg_cut)}]")
    return "\n".join(lines)

if __name__ == "__main__":
    es = entries(sys.argv[1])
    t = "\n\n".join(show(e) for e in es)
    print(len(es), len(t))
