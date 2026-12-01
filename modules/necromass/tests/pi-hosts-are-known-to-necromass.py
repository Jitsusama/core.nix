"""Start a pi host as its unit does, and ask necromass whether what runs is a host.

While a roster is torn, necromass counts a process as a pi host by its command line alone
(`runs_a_host`), and host.nix writes that line: nothing else ties the two, so a change to
either could leave a live host's sessions swept as ended. This runs each line a host's unit
gives systemd, with a stand-in node that writes down its own command line as /proc holds it,
once with the harness's .mjs installed and once with only its .ts, and fails where
necromass would take what runs for something else.

Its arguments are necromass's own file, the folder the units name as pi-packages' root,
and then each unit's command line, with systemd's doubled $ and % made single. The stand-in
writes where CMDLINE names.
"""

from __future__ import annotations

import importlib.util
import os
import shlex
import subprocess
import sys
import tempfile
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable

SCRIPTS = Path("github.com/Jitsusama/agentic-harness.pi/current/scripts")


def necromass(path: str) -> Callable[[bytes], bool]:
    """Load necromass from its file without running its command, and return its host test."""
    spec = importlib.util.spec_from_file_location("necromass", path)
    if spec is None or spec.loader is None:
        sys.exit(f"can't load necromass from {path}")
    module = importlib.util.module_from_spec(spec)
    # Its dataclasses look their module up by name as they're made.
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    runs_a_host: Callable[[bytes], bool] = module.runs_a_host
    return runs_a_host


def started(line: str, root: str, into: Path, entry: str) -> bytes:
    """Run `line` where only `entry` is installed, and return what its node was given."""
    scripts = into / "root" / SCRIPTS
    scripts.mkdir(parents=True, exist_ok=True)
    for name in ("pi-host.mjs", "pi-host.ts"):
        (scripts / name).unlink(missing_ok=True)
    (scripts / entry).touch()
    cmdline = into / "cmdline"
    cmdline.unlink(missing_ok=True)
    words = shlex.split(line.replace(root, str(into / "root")))
    subprocess.run(words, check=True, env={**os.environ, "CMDLINE": str(cmdline)})
    return cmdline.read_bytes()


def main() -> None:
    """Fail on the first host start necromass wouldn't take for a host's."""
    runs_a_host = necromass(sys.argv[1])
    root, lines = sys.argv[2], sys.argv[3:]
    if not lines:
        sys.exit("no unit's line was given")
    with tempfile.TemporaryDirectory() as folder:
        for line in lines:
            for entry in ("pi-host.mjs", "pi-host.ts"):
                cmdline = started(line, root, Path(folder), entry)
                # The start chose the entry installed, or this proves only one of them.
                if f"/{entry}\0".encode() not in cmdline:
                    sys.exit(f"{line!r} didn't start {entry}: {cmdline!r}")
                if not runs_a_host(cmdline):
                    sys.exit(f"necromass doesn't read {cmdline!r} as a pi host's")


if __name__ == "__main__":
    main()
