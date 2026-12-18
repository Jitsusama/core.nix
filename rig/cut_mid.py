#!/usr/bin/env python3
"""Cut a finished in-place run's session part-way through the piece of work.

  cut_mid.py <session.jsonl> <share> <out.jsonl>

Keeps every entry up to the assistant message that ends the first <share> (0 to 1) of
the work's turns that called tools, with that message's tool results, so the session
stands mid-work: the parent has read and ruled out some things and concluded nothing.
The work is everything after the last user message. Prints the turn it cut at and how
many turns the run went on to take.
"""
import json
import sys
from pathlib import Path

src, share, out = Path(sys.argv[1]), float(sys.argv[2]), Path(sys.argv[3])
entries = [json.loads(line) for line in src.open(errors="replace") if line.strip()]
is_role = lambda e, role: e.get("type") == "message" and (e.get("message") or {}).get("role") == role  # noqa: E731
start = max(i for i, e in enumerate(entries) if is_role(e, "user"))
turns = [i for i, e in enumerate(entries) if i > start and is_role(e, "assistant")]
cut_turn = max(1, round(len(turns) * share))
last = turns[cut_turn - 1]
end = turns[cut_turn] if cut_turn < len(turns) else len(entries)
out.write_text("".join(json.dumps(e) + "\n" for e in entries[:end]))
print(out.name, "cut after work turn", cut_turn, "of", len(turns))
