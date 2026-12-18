#!/usr/bin/env python3
"""Cut a real pi session where its context first reaches a size, to continue from there.

  cut_session.py <session.jsonl> <tokens> <out.jsonl>

Keeps every entry up to the first assistant message whose request held at least
<tokens> (input + cache read + cache write), then that message's tool results, and
stops before the next assistant or user message. Refuses a session that compacted
before that point, so the cut is one unbroken run of real turns. The cut file is a
private copy of a real session: it stays in the scratch folder.
"""
import json
import sys
from pathlib import Path

src, want, out = Path(sys.argv[1]), int(sys.argv[2]), Path(sys.argv[3])
kept, reached, size = [], False, 0
for line in src.open(errors="replace"):
    try:
        entry = json.loads(line)
    except json.JSONDecodeError:
        continue
    kind = entry.get("type")
    message = entry.get("message") or {}
    role = message.get("role")
    if kind == "compaction" and not reached:
        raise SystemExit(f"{src.name}: compacted before {want} tokens (at {size})")
    if reached and (kind == "message" and role in ("assistant", "user") or kind == "custom_message"):
        break
    kept.append(line if line.endswith("\n") else line + "\n")
    if kind == "message" and role == "assistant":
        usage = message.get("usage") or {}
        size = usage.get("input", 0) + usage.get("cacheRead", 0) + usage.get("cacheWrite", 0)
        if size >= want:
            reached = True
            size += usage.get("output", 0)
if not reached:
    raise SystemExit(f"{src.name}: never reached {want} tokens (last {size})")
out.write_text("".join(kept))
print(out.name, "entries", len(kept), "context about", size)
