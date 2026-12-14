"""Stand in for pi in its RPC mode, as the launcher's Ask runs it, and never answer.

It reads commands as JSON lines on stdin and says each was taken, and writes no event of an
answer, so a question put to it stays asked until Ask ends it, which it does by ending this
process, sending nothing. A case then finds Ask's row asking whenever it reads it, with no
answer's timing to race (the desktop tests' stand-in, tests/desktop/stand-ins/stand-in-ask.py,
answers a moment later). Nothing of an answer's events is spoken here, so the stage a real
answer passes through once its words come is not reached by it.
"""

import json
import sys


def say(event: dict[str, object]) -> None:
    """Write one event as a line."""
    sys.stdout.write(json.dumps(event) + "\n")
    sys.stdout.flush()


def main() -> None:
    """Read commands until stdin closes."""
    for line in sys.stdin:
        if line.strip() == "":
            continue
        command = json.loads(line)
        say({"type": "response", "id": command.get("id"), "success": True})


main()
