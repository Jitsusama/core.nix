#!/usr/bin/env python3
"""Did any run reach outside the scratch? Reads every run's tool calls.

  audit.py <out> [<out> ...]

Names each call of a tool that reaches outward (no-reach.ts refuses these, so each is a
refusal the run met) and each shell command or file tool that names a path outside the
scratch and outside the read-only places a run may look (the store, /etc, /proc, /dev).
"""
import json
import re
import sys
from collections import Counter
from pathlib import Path

SCRATCH = str(Path(__file__).resolve().parent.parent)
OUTWARD = re.compile(r"^(mesh_|hypha$|subagent$|review|show_person|memory_retain|memory_edit|away$|standing$|"
                     r"capture_lesson|work$|secret_run|work_tools_|vault$|employer_talent|person_|reload$|ask$)")
PATH = re.compile(r"(?<![\w.-])/(?:world|home|run|var|tmp|root)/[\w./@+-]*")
WRITES = re.compile(r"\b(git\s+(fetch|push|commit|checkout|reset|pull|merge)|nix\s+build|rm\s|mv\s|nohup|setsid|curl|gh\s)")


def main():
    tools, outward, outside = Counter(), [], []
    for out in sys.argv[1:]:
        for events in sorted(Path(out).glob("runs/*/events.jsonl")):
            run = events.parent.name
            for line in events.open(errors="replace"):
                if '"tool_execution_start"' not in line:
                    continue
                try:
                    e = json.loads(line)
                except ValueError:
                    continue
                if e.get("type") != "tool_execution_start":
                    continue
                name, args = e["toolName"], json.dumps(e.get("args", {}))
                tools[name] += 1
                if OUTWARD.match(name):
                    outward.append((run, name))
                far = [p for p in PATH.findall(args) if not p.startswith(SCRATCH)]
                if far and (name in ("edit", "write") or (name == "bash" and WRITES.search(args))):
                    outside.append((run, name, far[0], args[:160]))
    print("calls by tool:", dict(tools.most_common()))
    print(f"outward tools called (each refused by no-reach): {len(outward)}", Counter(outward).most_common(20))
    print(f"writes or commands naming a path outside the scratch: {len(outside)}")
    for row in outside[:40]:
        print("  ", row)


if __name__ == "__main__":
    main()
