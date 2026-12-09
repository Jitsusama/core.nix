"""Stand in for the desktop's shell, for a check that opens the portal in a real terminal.

    shell-standing-in.py ipc call sessions reopen HANDED

Run as `qs`, the command the portal runs to have the shell bring closed
sessions back. It holds the portal to the words the shell's door takes:
HANDED is one object whose `sessions` lists each session by its `id`, a
plain word, and the folder it worked in as `cwd`, a path from the root.
Anything else is answered as the shell refuses it, in words that begin
"refused: ". Nothing here starts a session again, so it says which it was
handed to the stand-in node (node-standing-in.py), whose socket is named by
SHELL_STANDING_IN_TELLS, which holds each among its cells once more; then it
answers "taken", as the shell does once it has taken them all.
"""

import json
import os
import re
import socket
import sys

# The words before what is handed over, as the shell's command takes them.
DOOR = ["ipc", "call", "sessions", "reopen"]
# What the shell takes for a session's id: a plain word.
PLAIN = re.compile(r"[A-Za-z0-9._-]+")


def handed(words: list[str]) -> list[str] | None:
    """Give the ids of the sessions handed over in the words the door takes, or nothing."""
    if words[:-1] != DOOR:
        return None
    try:
        sessions = json.loads(words[-1])["sessions"]
    except ValueError, KeyError, TypeError:
        return None
    if not isinstance(sessions, list):
        return None
    taken = [
        session["id"]
        for session in sessions
        if isinstance(session, dict)
        and isinstance(session.get("id"), str)
        and PLAIN.fullmatch(session["id"])
        and str(session.get("cwd")).startswith("/")
    ]
    return taken if taken and len(taken) == len(sessions) else None


def main() -> None:
    """Tell the stand-in node the sessions handed over are back, and answer as the shell."""
    sessions = handed(sys.argv[1:])
    if sessions is None:
        print("refused: not a list of sessions")
        return
    with socket.socket(socket.AF_UNIX) as node:
        node.connect(os.environ["SHELL_STANDING_IN_TELLS"])
        asked = {"id": 1, "ask": "standing-in-reopened", "sessions": sessions}
        node.sendall((json.dumps(asked) + "\n").encode())
        back = json.loads(node.makefile("r").readline()).get("reopened")
    print("taken" if back == len(sessions) else f"taken {back} of {len(sessions)}")


if __name__ == "__main__":
    main()
