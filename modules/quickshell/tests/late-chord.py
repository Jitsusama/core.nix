"""Stand in for a busy old shell that reads a chord late (tests/hands-over.sh).

It listens on the launcher's socket, as the old shell does, and sends a chord
down it as launcher-say would, then says it was sent. Only after LATE does it
read the chord, as a shell busy on a loaded machine does, and writes "true" in
SAYS, what the real one's showing says once its line is read. For "toggle",
that the launcher is opening: drawn from what it kept, on the screen but not
yet open. For "line", that Super+S's line is up, which the real shell sets in
the handler that reads it while the line's mark is written off its thread, so
the mark is left as it was, a write still pending. A handover that took the
socket aside and waited a fixed moment had ended the old shell under that
opening (a gate, 2026-11-15), one that read open alone did so again (a gate
of af931a2d), and one that read the line in its mark alone ended it with the
line up (a review of 7b019cc1).

Usage: late-chord.py SOCKET CHORD SAYS SENT
"""

import socket
import sys
import time
from pathlib import Path

# How long the chord waits unread: past the 50 ms the handover once waited,
# and within the second it now waits for a chord to be read.
LATE = 0.5


def main() -> None:
    """Listen, send a chord to it, and read it only once LATE has passed."""
    path, word, said, sent = sys.argv[1:]
    with socket.socket(socket.AF_UNIX) as listening:
        listening.bind(path)
        listening.listen()
        with socket.socket(socket.AF_UNIX) as chord:
            chord.connect(path)
            chord.sendall(f"{word}\n".encode())
        Path(sent).write_text("sent\n")
        time.sleep(LATE)
        heard, _ = listening.accept()
        # Said before the connection closes, as the real shell answers its IPC only once the
        # handler that read the line has begun the opening (Launcher.qml's beginOpening) or
        # brought the line up (TalkLine.qml's bringUp).
        with heard:
            heard.recv(4096)
            Path(said).write_text("true\n")
        # Listening on, as a shell does, until the case ends it.
        while True:
            time.sleep(1)


if __name__ == "__main__":
    main()
