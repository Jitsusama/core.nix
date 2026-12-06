"""Stand in for a node that is reached and gives no answer.

Listens at the socket it is given, says so by a file beside it named for
the socket with `.listening` after it, and takes each ask. Told to hang
up, it then closes the asker's end; otherwise it holds every asker open
without a word, until it is stopped.

`mycelium-takes-the-changes-reader-s-words` asks it what the reader asks
of a node, so what the locked mycelium says of a node that gave no answer
is held to the words the reader takes as a node that may be starting.

Usage: a-node-that-gives-no-answer.py SOCKET quiet|hangs-up
"""

import socket
import sys
from pathlib import Path

# More than any ask the reader makes holds, so one read takes it whole.
AN_ASK = 65536


def stand(at: str, how: str) -> None:
    """Answer no ask made at `at`, hanging up on each where `how` says so."""
    node = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    node.bind(at)
    node.listen()
    Path(at + ".listening").touch()
    held = []
    while True:
        asker, _ = node.accept()
        asker.recv(AN_ASK)
        if how == "hangs-up":
            asker.close()
        else:
            held.append(asker)


if __name__ == "__main__":
    stand(sys.argv[1], sys.argv[2])
