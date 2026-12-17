#!/usr/bin/env python3
"""Make the tree a session starts in for the change whose folder this is run from.

prepare_change.py TREE
"""

import sys
from pathlib import Path

import code_change

code_change.prepare(code_change.change(Path.cwd()), Path(sys.argv[1]))
