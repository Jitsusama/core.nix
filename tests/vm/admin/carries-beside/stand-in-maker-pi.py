"""Stand in for pi on kestrel, as the session whose asks make the two machines.

default.nix, beside this, runs it as kestrel's account under the name `pi`, told the agent
fence, so kestrel's node proves a session asks what this asks: its presence, filed under the
session's name, names this process and when it started, the process goes by pi's name, and
it holds the session's log open where pi keeps one. A node books a machine made for a proven
session as a worker, whose word of its own carries it keeps; one its person asked for is a
machine of the person's own, which tells it of none.

It runs each ask the tests lay in its folder, a command's words as a file of JSON named
`N.ask`, as its child, and keeps how that ended beside it as `N.answer`, written whole.

    pi TOLD
"""

from __future__ import annotations

import datetime as dt
import json
import os
import subprocess
import sys
import time
from pathlib import Path
from typing import Any

# How often it looks for an ask of the tests'.
LOOKS = 0.5


def laid(file: Path, said: object) -> None:
    """Write what was said as a file of JSON, named in whole."""
    file.parent.mkdir(parents=True, exist_ok=True)
    laying = file.with_name(f".{file.name}.laying")
    laying.write_text(json.dumps(said))
    laying.rename(file)


def present(maker: dict[str, Any], ticks: int) -> None:
    """Say the session's presence where its harness files one, as of now."""
    at = dt.datetime.now(dt.UTC).isoformat(timespec="milliseconds").replace("+00:00", "Z")
    presence = {
        "session": maker["session"],
        "addresses": [maker["address"]],
        "groups": [],
        "state": "listening",
        "fence": os.environ.get("PI_SANDBOX", ""),
        "cwd": str(Path.cwd()),
        "owner": {"pid": os.getpid(), "startTicks": ticks},
        "at": at,
    }
    harness = Path.home() / ".local" / "state" / "pi" / "agentic-harness.pi"
    laid(harness / "mesh-workflow" / "presence" / f"{maker['session']}.json", presence)


def main() -> None:
    """Be the session, and ask what the tests lay for as long as it runs."""
    maker: dict[str, Any] = json.loads(Path(sys.argv[1]).read_text())["maker"]
    logs = Path.home() / ".pi" / "agent" / "sessions" / "--made--"
    logs.mkdir(parents=True, exist_ok=True)
    # When this process started, in the kernel's ticks, the twentieth field after its name.
    ticks = int(Path("/proc/self/stat").read_text().rsplit(")", 1)[1].split()[19])
    with (logs / f"2026-12-06T00-00-00-000Z_{maker['session']}.jsonl").open("a"):
        present(maker, ticks)
        while True:
            for ask in sorted(Path(maker["asks"]).glob("*.ask")):
                answer = ask.with_suffix(".answer")
                if answer.exists():
                    continue
                present(maker, ticks)
                words: list[str] = json.loads(ask.read_text())
                ran = subprocess.run(words, capture_output=True, text=True, check=False)
                laid(answer, {"ended": ran.returncode, "said": ran.stdout, "why": ran.stderr})
            time.sleep(LOOKS)


if __name__ == "__main__":
    main()
