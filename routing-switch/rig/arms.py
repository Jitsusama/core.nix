#!/usr/bin/env python3
"""Write the script of one arm.   arms.py <kind> <A provider/id> [<B provider/id>]  > script.json

Kinds: stay | switch | switch-long | effort | b-effort | compact | after-compact-b | cold-stay | cold-switch
Every measured prompt is the same small piece of real work: read the head of one source
file and say what it is for (one tool call and one answer; about 1.5k tokens of new context,
the size of the median real turn on this machine)."""
import json, sys
from pathlib import Path
HERE = Path(__file__).resolve().parent
files = [l.strip() for l in open(HERE / "turn-files.txt") if l.strip()]
def P(i, tag):
    return {"do": "prompt", "tag": tag, "text":
            f"Read lines 1 to 90 of `{files[i]}` with the read tool (one call) and tell me in one "
            "sentence what that file is for. Use no other tool."}
# The run's own name is in the warm-up, so no two arms share a word of context after their trunk:
# an arm on the same prompts would otherwise find its turns in the cache a sibling arm wrote.
import os
W = {"do": "prompt", "tag": "warmup",
     "text": f"This is run {os.environ.get('ARM_NAME', 'x')}. Reply with the single word: ready"}
kind, A = sys.argv[1], sys.argv[2]
B = sys.argv[3] if len(sys.argv) > 3 and sys.argv[3] != "-" else None
extra = sys.argv[4] if len(sys.argv) > 4 else None
s = []
if kind == "stay":
    s = [W] + [P(i, f"stay{1 + i // 5}") for i in range(10)]
elif kind == "switch":
    s = [W, {"do": "model", "to": B}] + [P(i, "out") for i in range(5)] \
        + [{"do": "model", "to": A}] + [P(i, "back") for i in range(5, 10)]
elif kind == "switch-long":
    # Away for eight prompts (sixteen calls, over thirty content blocks), then back: does the
    # first model still find its old prefix, which now lies further back than the provider looks?
    s = [W, {"do": "model", "to": B}] + [P(i, "out") for i in range(8)] \
        + [{"do": "model", "to": A}] + [P(i, "back") for i in range(8, 11)]
elif kind == "effort":
    s = [W] + [P(i, "high0") for i in range(2)] + [{"do": "thinking", "to": "medium"}] \
        + [P(i, "medium") for i in range(2, 5)] + [{"do": "thinking", "to": "high"}] \
        + [P(i, "high1") for i in range(5, 8)]
elif kind == "b-effort":
    s = [W, {"do": "model", "to": B}] + [P(i, "high0") for i in range(10, 13)] \
        + [{"do": "thinking", "to": "medium"}] + [P(i, "medium") for i in range(13, 16)] \
        + [{"do": "thinking", "to": "high"}] + [P(i, "high1") for i in range(16, 19)]
elif kind == "compact":
    s = [W, {"do": "compact"}, {"do": "copy", "to": extra}] + [P(i, "after-compact-stay") for i in range(5)]
elif kind == "after-compact-b":
    s = [{"do": "model", "to": B}] + [P(i, "after-compact-switch") for i in range(5)]
elif kind == "cold-stay":
    s = [P(i, "cold-stay") for i in range(5)]
elif kind == "cold-switch":
    s = [{"do": "model", "to": B}] + [P(i, "cold-switch") for i in range(5)]
s.append({"do": "state"})
json.dump(s, sys.stdout, indent=1)
