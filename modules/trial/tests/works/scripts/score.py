#!/usr/bin/env python3
"""Score a tree for the test, as an item's hidden tests would: each test by name.

score.py TREE OUT
"""

import json
import sys
from pathlib import Path

tree, out = Path(sys.argv[1]), Path(sys.argv[2])
answer, other = tree / "answer.txt", tree / "other.txt"
tests = {
    "answers": answer.is_file() and answer.read_text() == "42\n",
    "keeps the other file": other.is_file() and other.read_text() == "kept\n",
}
passed = {name: "passed" if held else "failed" for name, held in tests.items()}
out.write_text(json.dumps({"compiled": True, "tests": passed}))
