"""Stand in for the node's command, for a check that opens the portal in a real terminal.

    mycelium-standing-in.py --realm REALM sprout -o json --need=cloud -- WORK

Run as `mycelium`, the command the portal runs to have new work started. It
holds the portal to the words the command takes from it: the realm its node
is of, `sprout`, `-o json`, by which the command answers a line of JSON,
`--need=cloud`, by which the work starts on a cloud machine, and after `--`
the work as one word, whatever spaces it holds, so nothing typed is read as
an option. Anything else is answered as the command answers what
it can't start: a line of JSON saying `Err` and why. Nothing here starts a
session, so it says the work to the stand-in node (node-standing-in.py),
whose socket is the realm's own under XDG_RUNTIME_DIR, by an ask no node
has. That node holds a cell of the work a moment later; this answers as the
command does once a session is present, that it `Started`, with the machine
and the hold the node said, which is all the portal has to find the cell by.
"""

import json
import os
import socket
import sys
from pathlib import Path

# The words between the realm and the work, as the portal asks for a sprout.
ASKS = ["sprout", "-o", "json", "--need=cloud", "--"]
# How many words that is with the realm before them and the work after.
WORDS = len(ASKS) + 3


def asked(words: list[str]) -> tuple[str, str] | None:
    """Give the realm and the work in the words the portal runs the command with."""
    if len(words) != WORDS or words[0] != "--realm" or words[2:-1] != ASKS:
        return None
    return words[1], words[-1]


def main() -> None:
    """Tell the stand-in node what work was asked for, and answer as the command."""
    named = asked(sys.argv[1:])
    if named is None:
        print(json.dumps({"Err": "not the words a sprout is asked by"}))
        return
    realm, work = named
    path = Path(os.environ["XDG_RUNTIME_DIR"]) / "mycelium" / f"{realm}.sock"
    with socket.socket(socket.AF_UNIX) as node:
        node.connect(str(path))
        said = {"id": 1, "ask": "standing-in-sprouted", "work": work}
        node.sendall((json.dumps(said) + "\n").encode())
        started = json.loads(node.makefile("r").readline()).get("sprouted")
    if not isinstance(started, dict):
        print(json.dumps({"Refused": {"code": "no_work", "why": "it names no work"}}))
        return
    print(json.dumps({"Ok": {"Started": started | {"folder": str(Path.cwd()), "attach": []}}}))


if __name__ == "__main__":
    main()
