#!/usr/bin/env python3
"""Make an item's tree for the test: an answer still to be given, and a file to leave alone.

prepare.py TREE
"""

import os
import sys
from pathlib import Path

if "GIT_DIR" in os.environ:
    # Its git would act on the caller's repository, not on the tree it is to make.
    sys.exit("prepare was run with the caller's GIT_DIR")

tree = Path(sys.argv[1])
(tree / "answer.txt").write_text("?\n")
(tree / "other.txt").write_text("kept\n")
