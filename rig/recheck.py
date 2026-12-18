#!/usr/bin/env python3
"""Run the hidden check again for every run that failed it, from the run's own patch.

  recheck.py <out>...

The repository is built again as the run began on it, the run's change.patch is laid on
it and the hidden check and the repository's own tests are run with no compiled files
about. A result that changes is written back with `rechecked` set, and the first
reading kept beside it. It is here because run.py once read a stale compiled file.
"""

import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import mkrepo  # noqa: E402
import tasks  # noqa: E402

clean = {"PATH": os.environ["PATH"], "HOME": os.environ["HOME"], "PYTHONDONTWRITEBYTECODE": "1"}
for folder in sys.argv[1:]:
    for path in sorted(Path(folder).glob("runs/*/result.json")):
        got = json.loads(path.read_text())
        if got["hidden_pass"] and got.get("own_tests_pass") is not False:
            continue
        with tempfile.TemporaryDirectory() as scratch:
            tree = Path(scratch) / "tally"
            place = got["place"] if got["place"] != "x" else "folder"
            mkrepo.build(tree, got["variant"], got["directive"], place)
            patch = path.parent / "change.patch"
            if patch.stat().st_size:
                laid = subprocess.run(["git", "-C", str(tree), "apply", str(patch.resolve())],
                                      capture_output=True, text=True)
                if laid.returncode:
                    print(got["run"], "patch would not lay:", laid.stderr[:200])
                    continue
            (tree / "_hidden_check.py").write_text(tasks.TASKS[got["task"]]["hidden"])
            hidden = subprocess.run([sys.executable, "_hidden_check.py"], cwd=tree, env=clean,
                                    capture_output=True, text=True)
            (tree / "_hidden_check.py").unlink()
            own = None
            if (tree / "tests").is_dir():
                own = subprocess.run([sys.executable, "-m", "unittest", "discover", "-s", "tests"],
                                     cwd=tree, env=clean, capture_output=True).returncode == 0
        now = (hidden.returncode == 0, own)
        was = (got["hidden_pass"], got.get("own_tests_pass"))
        print(got["run"], "was", was, "now", now)
        if now != was:
            got["rechecked"] = {"hidden_pass": was[0], "own_tests_pass": was[1]}
            got["hidden_pass"], got["own_tests_pass"] = now
            got["hidden_said"] = hidden.stderr[-600:]
            path.write_text(json.dumps(got, indent=1))
