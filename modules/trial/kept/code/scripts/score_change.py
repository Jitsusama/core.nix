#!/usr/bin/env python3
"""Score a tree by the tests of the change whose folder this is run from.

score_change.py TREE OUT    lay the merge's tests over TREE, run them, write each by name
score_change.py --expect    run them on the parent and on the merge, and keep which tests
                            a finished change must make pass and which it mustn't break

The second is heavy, three runs of the change's tests, and is needed once for a change: on
a machine that holds no `expect/ID.json` for it in the trial's own material.
"""

import json
import signal
import sys
import tempfile
from pathlib import Path

import code_change

# Told to end, as the trial tells a scoring past its minutes, it unwinds: what the tests
# left under the short temporary folder is removed on the way out.
signal.signal(signal.SIGTERM, lambda *_: sys.exit(143))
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
    for name in found["green_not_passed"]:
        # Held to by no session, so it is said: a test that fails once on a loaded machine
        # would otherwise leave the trial unseen.
        print(f"{of['id']}: failed on the merge itself, so no session is held to it: {name}")
else:
    expect = json.loads((Path.cwd() / "expect.json").read_text())
    result = code_change.score(of, Path(sys.argv[1]), expect)
    Path(sys.argv[2]).write_text(json.dumps(result, indent=1) + "\n")
