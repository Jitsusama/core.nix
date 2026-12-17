#!/usr/bin/env python3
"""Lay the code trial's folder from what this machine holds of it.

The trial's declaration lies in the folder above this file's: each change as a session is
asked for it, beside the scripts here that make its tree and score it. What those work from
lies outside any repository, in the machine's own material for the trial: for each change
the repository at its parent and at its merge, the tests a finished change must pass, and
every record made.
This links them in where the folder names them and writes each change as it was merged, so
that `trial check` reads the folder as it stands. A machine that holds none of it is told
what is missing and how each part is made, and nothing is laid.

    lay_code.py            lay the folder from the machine's own material
    lay_code.py --fetch    fetch first each change's two repositories that are missing,
                           about 130 MB a change, from $TRIAL_CODE_SOURCE or the
                           repository's public home

Where the material lies: `$TRIAL_KEPT_DATA/code`, else `$XDG_DATA_HOME/trial/kept/code`,
else `~/.local/share/trial/kept/code`.
"""

from __future__ import annotations

import os
import shutil
import sys
import tempfile
import tomllib
from pathlib import Path

import code_change

# The trial's folder, which this file's lies in.
HERE = Path(__file__).resolve().parent.parent

NOT_FOUND = 66
USAGE = 64
SOURCE = "https://github.com/Jitsusama/core.nix.git"
# How much history a session is given, and how much the scoring needs to read a merge.
DEPTHS = {"starts": 30, "ends": 2}


def _fetched(kind: str, name: str, commit: str) -> None:
    """Fetch one commit and the history kept of it into a repository of its own."""
    held = code_change.data()
    at = held / kind / f"{name}.git"
    if at.is_dir():
        return
    source = os.environ.get("TRIAL_CODE_SOURCE") or SOURCE
    at.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=held) as work:
        for words in (
            ["init", "-q", "-b", "task", work],
            ["-C", work, "fetch", "-q", "--depth", str(DEPTHS[kind]), source, commit],
            ["-C", work, "update-ref", "refs/heads/task", commit],
        ):
            code, said = code_change.ran(["git", *words], held)
            if code:
                code_change.stop(f"git {words[0]} failed for {kind}/{name}.git: {said[-600:]}")
        (Path(work) / ".git" / "FETCH_HEAD").unlink(missing_ok=True)
        shutil.move(Path(work) / ".git", at)
    print(f"fetched {kind}/{name}.git")


def _missing(changes: list[Path]) -> list[str]:
    """Give each thing the folder needs that this machine doesn't hold, and how it is made."""
    held = code_change.data()
    missing = []
    for item in changes:
        name = item.name
        gone = [kind for kind in DEPTHS if not (held / kind / f"{name}.git").is_dir()]
        if gone:
            missing.append(f"{name}: its repository at {' and '.join(gone)}; lay_code.py --fetch")
        elif not (held / "expect" / f"{name}.json").is_file():
            missing.append(
                f"{name}: expect/{name}.json, the tests a finished change must pass; "
                f"(cd items/{name} && ../../scripts/score_change.py --expect), which is heavy"
            )
    return missing


def lay() -> int:
    """Link the machine's material in and write each merged change, or say what is missing."""
    held = code_change.data()
    changes = sorted(path.parent for path in (HERE / "items").glob("*/change.toml"))
    missing = _missing(changes)
    if missing:
        print(f"\u2715 This machine doesn't hold what the code trial works from, in {held}:")
        for line in missing:
            print(f"    {line}")
        print("  Nothing was laid. README.md says what each part is.")
        return NOT_FOUND
    (held / "records").mkdir(exist_ok=True)
    for at, to in ((HERE / "records", held / "records"),):
        if at.is_symlink():
            at.unlink()
        at.symlink_to(to)
    for item in changes:
        of = tomllib.loads((item / "change.toml").read_text()) | {"id": item.name}
        (item / "merged.diff").write_text(code_change.merged(of))
        link = item / "expect.json"
        if link.is_symlink():
            link.unlink()
        link.symlink_to(held / "expect" / f"{item.name}.json")
    print(f"Laid {len(changes)} changes; records lie in {held}.")
    if not os.access(held / "dress", os.X_OK):
        print(f"No session can be started yet: {held}/dress isn't there (scripts/start).")
    return 0


def main() -> int:
    """Lay the folder, fetching first where asked."""
    words = sys.argv[1:]
    if words not in ([], ["--fetch"]):
        print(__doc__)
        return 0 if words[0] in {"-h", "--help"} else USAGE
    if words:
        for item in sorted((HERE / "items").glob("*/change.toml")):
            of = tomllib.loads(item.read_text())
            _fetched("starts", item.parent.name, of["parent"])
            _fetched("ends", item.parent.name, of["merge"])
    return lay()


if __name__ == "__main__":
    sys.exit(main())
