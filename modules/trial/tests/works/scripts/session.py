#!/usr/bin/env python3
"""Stand in for a headless session, for the test: print a session's events and change the tree.

  session.py STATE PROMPT    run in the tree, as an arm's start script is

It takes a turn that runs a shell command, which fails, then a last turn that writes the
answer. Asked as birch it answers wrongly and deletes the other file. An arm's effort says
how else it goes: `endless` asks for another turn for ever, so only a cap ends it, and `deaf`
does that unheeding of being told to end; `slow` waits after its first turn; `crashes` ends
with an error's code after it and `errors` on a turn that failed; `silent` prints nothing;
`half` answers wrongly on the item called second; `garbles` leaves what the scoring script
scores as no score at all and `stalls` what it never finishes scoring; `unpriced` says
nothing of what its turns used. Its own git has to find the tree it is run in and no other.
"""

import json
import os
import signal
import subprocess
import sys
import time
from pathlib import Path

USAGE = {"input": 1000, "output": 100, "cacheRead": 5000, "cacheWrite": 200, "cost": {"total": 9.0}}
ENDLESS = ("endless", "deaf")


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
    if os.environ["TRIAL_EFFORT"] == "unpriced":
        del message["usage"]
    said({"type": "turn_end", "message": message})


def worked(effort: str) -> None:
    """Take the turns that ask for another, as many as the effort has."""
    while True:
        said({"type": "turn_start"})
        command = {"command": "run the tests | tail -5"}
        said({"type": "tool_execution_start", "toolName": "bash", "args": command})
        said({"type": "tool_execution_end", "toolName": "bash", "isError": True})
        turn("", "toolUse")
        if effort == "crashes":
            sys.exit(3)
        if effort == "slow":
            time.sleep(600)
        if effort not in ENDLESS:
            break
        # A pause, so a session that is never stopped fills no disk before the test's limit.
        time.sleep(0.01)


def main() -> None:
    """Take the turns the arm's model and effort ask for."""
    tree, named = Path.cwd(), os.environ["TRIAL_TREE"]
    effort, model = os.environ["TRIAL_EFFORT"], os.environ["TRIAL_MODEL"]
    line = Path(sys.argv[2]).read_text()
    if named not in line or Path(named).resolve() != tree.resolve():
        sys.exit("the session wasn't started in the tree its line names")
    found = subprocess.run(
        ["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True, check=False
    )
    if Path(found.stdout.strip() or "/").resolve() != tree.resolve():
        sys.exit(f"git finds {found.stdout.strip() or 'no repository'}, not the session's tree")
    Path(sys.argv[1], "began").write_text(line)
    Path(sys.argv[1], "pid").write_text(str(os.getpid()))
    if effort == "silent":
        return
    if effort == "deaf":
        signal.signal(signal.SIGTERM, signal.SIG_IGN)
    print("not an event: the script's own chatter", flush=True)
    worked(effort)
    said({"type": "turn_start"})
    if effort == "errors":
        turn("", "error")
        # Still there when its turn is read, so a cap wrongly taken for it would be kept.
        time.sleep(0.5)
        return
    said({"type": "tool_execution_start", "toolName": "edit", "args": {"path": "answer.txt"}})
    said({"type": "tool_execution_end", "toolName": "edit", "isError": False})
    # Repositories of its own with nothing committed, which git won't take in: they mustn't
    # cost the session its change, the one whose name is a pattern no more than the other.
    for name in ("scratch", "[more]"):
        subprocess.run(["git", "init", "-q", str(tree / name)], check=False)
        (tree / name / "note.txt").write_text("unkept\n")
    wrong = model.startswith("birch") or (effort == "half" and "/second/" in named)
    answer = {"garbles": "garble", "stalls": "stall"}.get(effort, "41" if wrong else "42")
    (tree / "answer.txt").write_text(f"{answer}\n")
    if model.startswith("birch"):
        (tree / "other.txt").unlink()
    turn("The answer is in answer.txt.", "stop")


if __name__ == "__main__":
    main()
