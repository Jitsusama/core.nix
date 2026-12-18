#!/usr/bin/env python3
"""find.py <brief> <phrase>...: each phrase in the brief's content with whitespace folded, with what stands around it."""
import re, sys
from pathlib import Path
folder = Path(__file__).resolve().parent.parent / "p2" / "briefs" / sys.argv[1] / "content"
for phrase in sys.argv[2:]:
    hit = False
    for f in sorted(folder.iterdir()):
        text = re.sub(r"\s+", " ", f.read_text())
        for m in list(re.finditer(re.escape(phrase), text, re.I))[:2]:
            hit = True
            print(f"[{f.name}] …{text[max(0, m.start() - 260):m.end() + 260]}…\n")
    if not hit:
        print(f"NOT FOUND: {phrase}\n")
