#!/usr/bin/env python3
"""Stand in for a headless session, for the test: print a session's events and change the tree.

  session.py STATE PROMPT    run in the tree, as an arm's start script is

It takes a turn that runs a shell command, which fails, then a last turn that writes the
answer. Asked as birch it answers wrongly and deletes the other file. At the effort `endless`
it asks for another turn for ever, so only a cap ends it.
"""

import json
import os
import sys
import time
from pathlib import Path

USAGE = {"input": 1000, "output": 100, "cacheRead": 5000, "cacheWrite": 200, "cost": {"total": 9.0}}


def said(event: dict[str, object]) -> None:
    """Print one event on a line of its own, at once."""
    print(json.dumps(event), flush=True)


def turn(words: str, stop: str) -> None:
    """Print the end of one turn, with what it cost and how long the model took."""
    message = {
        "content": [{"type": "text", "text": words}],
        "usage": USAGE,
        "durationMs": 1500,
        "stopReason": stop,
    }
    said({"type": "turn_end", "message": message})


def main() -> None:
    """Take the turns the arm's model and effort ask for."""
    tree = Path.cwd()
    Path(sys.argv[1], "began").write_text(Path(sys.argv[2]).read_text())
    print("not an event: the script's own chatter", flush=True)
    while True:
        said({"type": "turn_start"})
        command = {"command": "run the tests | tail -5"}
        said({"type": "tool_execution_start", "toolName": "bash", "args": command})
        said({"type": "tool_execution_end", "toolName": "bash", "isError": True})
        turn("", "toolUse")
        if os.environ["TRIAL_EFFORT"] != "endless":
            break
        # A pause, so a session that is never stopped fills no disk before the test's limit.
        time.sleep(0.01)
    said({"type": "turn_start"})
    said({"type": "tool_execution_start", "toolName": "edit", "args": {"path": "answer.txt"}})
    said({"type": "tool_execution_end", "toolName": "edit", "isError": False})
    if os.environ["TRIAL_MODEL"].startswith("birch"):
        (tree / "answer.txt").write_text("41\n")
        (tree / "other.txt").unlink()
    else:
        (tree / "answer.txt").write_text("42\n")
    turn("The answer is in answer.txt.", "stop")


if __name__ == "__main__":
    main()
