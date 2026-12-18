#!/usr/bin/env python3
"""Close a cut session copy so the harness reads it as settled, not as a killed run.

  settle_fork.py <fork.jsonl> [...]

A session cut mid-run ends on a tool result, and the harness tells such a session, as
it returns, that the machine ended it and to carry on with its old work (job-workflow
cut-off.ts). On 17 December that sent six measurement runs back to a real review. So
one closing assistant message is appended, shaped like the copy's own last one, with
no tool call and stop reason `stop`; the copy's real turns are untouched. The file is
rewritten in place and the cut as it was is kept beside it as <name>.raw.
"""
import json
import shutil
import sys
import uuid
from pathlib import Path

for name in sys.argv[1:]:
    path = Path(name)
    entries = [json.loads(line) for line in path.open(errors="replace") if line.strip()]
    last_said = next(e for e in reversed(entries)
                     if e.get("type") == "message" and e["message"].get("role") == "assistant")
    head = entries[0]
    if head.get("type") == "session" and not head.get("copyOf"):
        # An id of its own: state the harness keys by session must never be the real one's.
        head["copyOf"], head["id"] = head["id"], str(uuid.uuid4())
        path.write_text("".join(json.dumps(e) + "\n" for e in entries))
        print(path.name, "given the id", head["id"])
    if last_said["message"].get("stopReason") == "stop" and entries[-1] is last_said:
        print(path.name, "already settled")
        continue
    raw = path.with_suffix(".raw")
    if not raw.exists():
        shutil.copy(path, raw)
    message = dict(last_said["message"])
    message["content"] = [{"type": "text", "text": "Stopping here for now."}]
    message["stopReason"] = "stop"
    message["usage"] = {key: (0 if isinstance(value, (int, float)) else value)
                        for key, value in (message.get("usage") or {}).items()}
    if isinstance(message["usage"].get("cost"), dict):
        message["usage"]["cost"] = {key: 0 for key in message["usage"]["cost"]}
    closing = {"type": "message", "id": uuid.uuid4().hex[:8], "parentId": entries[-1]["id"],
               "timestamp": entries[-1]["timestamp"], "message": message}
    with path.open("a") as out:
        out.write(json.dumps(closing) + "\n")
    print(path.name, "settled after", len(entries), "entries")
