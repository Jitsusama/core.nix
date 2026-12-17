#!/usr/bin/env python3
"""Score a tree by the tests of the change whose folder this is run from.

score_change.py TREE OUT    lay the merge's tests over TREE, run them, write each by name
score_change.py --expect    run them on the parent and on the merge, and keep which tests
                            a finished change must make pass and which it mustn't break

The second is heavy, three runs of the change's tests, and is needed once for a change: on
a machine that holds no `expect/ID.json` for it in the lane's own material.
"""

import json
import sys
import tempfile
from pathlib import Path

import code_change

of = code_change.change(Path.cwd())
if sys.argv[1:] == ["--expect"]:
    with tempfile.TemporaryDirectory(dir=code_change.data()) as work:
        found = code_change.expected(of, Path(work))
    kept = code_change.data() / "expect" / f"{of['id']}.json"
    kept.parent.mkdir(exist_ok=True)
    kept.write_text(json.dumps(found, indent=1) + "\n")
    print(
        f"{of['id']}: {len(found['fail_to_pass'])} tests of its own, "
        f"{len(found['pass_to_pass'])} it mustn't break"
    )
else:
    expect = json.loads((Path.cwd() / "expect.json").read_text())
    result = code_change.score(of, Path(sys.argv[1]), expect)
    Path(sys.argv[2]).write_text(json.dumps(result, indent=1) + "\n")
