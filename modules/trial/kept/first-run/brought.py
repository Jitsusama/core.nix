"""What the two importers share: a kept trial as declared, and a record laid in it once.

Each importer reads the folder a trial's first run left and lays what it finds where
`trial` keeps the record of the same thing. What they do alike is here: reading the arms and
models the trial declares, laying a record only where none lies, marked with the file it
came from, counting what was laid and what was left, and saying how the command is run.
"""

from __future__ import annotations

import json
import sys
import tomllib
from collections import Counter
from datetime import UTC, datetime
from pathlib import Path
from typing import Any

# The folder of kept trials, which this folder lies in.
KEPT = Path(__file__).resolve().parent.parent
USAGE = 64
# What a command is run with: its own name and the one folder it reads.
WORDS = 2


class Brought:
    """A kept trial as declared, the folder its first run left, and what was laid of it."""

    def __init__(self, name: str, by: str, source: Path) -> None:
        """Read what the trial declares, so only what it has a place for is brought in."""
        self.here = KEPT / name
        self.by = by
        self.source = source
        self.records = self.here / "records"
        self.arms = {
            path.stem: tomllib.loads(path.read_text())
            for path in (self.here / "arms").glob("*.toml")
        }
        self.models = tomllib.loads((self.here / "models.toml").read_text())["models"]
        self.told: Counter[str] = Counter()

    def lay(self, kind: str, path: Path, record: dict[str, Any], source: Path) -> None:
        """Write one record where the trial keeps it, unless one already lies there."""
        if path.exists():
            self.told[f"{kind}: already there"] += 1
            return
        made = datetime.fromtimestamp(source.stat().st_mtime, UTC).isoformat(timespec="seconds")
        whole = {
            **record,
            "at": made,
            "imported": {"by": self.by, "of": str(source.relative_to(self.source))},
        }
        path.parent.mkdir(parents=True, exist_ok=True)
        # Beside its place and then moved there, so one stopped half written is never
        # taken for a record that is already there.
        part = path.with_name(f"{path.name}.part")
        part.write_text(json.dumps(whole, indent=1, ensure_ascii=False) + "\n")
        part.replace(path)
        self.told[f"{kind}: laid"] += 1

    def say(self) -> None:
        """Say what was laid and what was left, each with its count, and what to run next."""
        for line, count in sorted(self.told.items()):
            print(f"{count:6}  {line}")
        print(f"\nNow run `trial adopt` over {self.here}, then `trial status`.")


def asked(usage: str, holds: str, name: str, lay: str) -> Path | None:
    """Give the folder the command was handed, or say why it can't be read and give none.

    `holds` is a folder a first run's folder always has, by which another folder handed by
    mistake is told; `lay` is the script that lays the trial on a machine.
    """
    if len(sys.argv) != WORDS or not (Path(sys.argv[1]) / holds).is_dir():
        print(usage)
        return None
    if not (KEPT / name / "records").is_dir():
        print(f"\u2715 The trial isn't laid on this machine yet: run {lay} first.")
        return None
    return Path(sys.argv[1]).resolve()
