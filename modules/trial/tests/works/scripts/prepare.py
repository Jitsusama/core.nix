#!/usr/bin/env python3
"""Make an item's tree for the test: an answer still to be given, and a file to leave alone.

prepare.py TREE
"""

import sys
from pathlib import Path

tree = Path(sys.argv[1])
(tree / "answer.txt").write_text("?\n")
(tree / "other.txt").write_text("kept\n")
