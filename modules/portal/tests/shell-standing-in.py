"""Stand in for the desktop's shell, for a check that opens the portal in a real terminal.

    shell-standing-in.py ipc call sessions reopen HANDED

Run as `qs`, the command the portal runs to have the shell bring closed
sessions back. It holds the portal to the words the shell's door takes:
HANDED is one object whose `sessions` lists each session by its `id`, a
plain word, and the folder it worked in as `cwd`, a path from the root, and
says `"window": false`, the bare word, by which the shell begins it with no
window of its own: the portal's one window is where it is joined, so one
the shell would open a window for is refused here. A session may name what
it is started with again as `env`, of which the shell passes on its fence
alone, so here it is held to naming PI_SANDBOX as "fence" or "strict" and
nothing else. Anything else is answered as the
shell refuses it, in words that begin "refused: ". Nothing here starts a
session again, so it says which it was handed, and the fence each would
start under, to the stand-in node (node-standing-in.py), whose socket is
named by SHELL_STANDING_IN_TELLS. That node holds each among its cells once
more only where the fence is the one its session ran under; then this
answers "taken", as the shell does once it has taken them all, or how many
of them it took.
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
# What a session started again reads its fence from, the fences one is
# started under, and how the stand-in node says a session ran under none.
FENCE = "PI_SANDBOX"
FENCES = ["fence", "strict"]
UNFENCED = "none"


def fence(session: dict[str, object]) -> str | None:
    """Give the fence a session handed over starts under, or nothing where it names more."""
    env = session.get("env")
    if env is None:
        return UNFENCED
    if isinstance(env, dict) and list(env) == [FENCE] and env[FENCE] in FENCES:
        return str(env[FENCE])
    return None


def handed(words: list[str]) -> list[dict[str, object]] | None:
    """Give each session handed over in the words the door takes, by its id and fence."""
    if words[:-1] != DOOR:
        return None
    try:
        sessions = json.loads(words[-1])["sessions"]
    except ValueError, KeyError, TypeError:
        return None
    if not isinstance(sessions, list):
        return None
    taken = [
        {"id": session["id"], "fence": fence(session)}
        for session in sessions
        if isinstance(session, dict)
        and isinstance(session.get("id"), str)
        and PLAIN.fullmatch(session["id"])
        and str(session.get("cwd")).startswith("/")
        and session.get("window") is False
        and fence(session) is not None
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
