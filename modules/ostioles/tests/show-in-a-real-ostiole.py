"""Ask the ostioles daemon to show a cell in an ostiole that runs, and time it.

    show-in-a-real-ostiole.py OSTIOLES OSTIOLE NODE TIMES COMMAND...

Starts NODE, the portal's stand-in node, whose cells are joined by COMMAND;
the daemon OSTIOLES as its unit starts it, on `daemons/ostioles.sock` under a
runtime folder of the check's own; and the window OSTIOLE on a pseudo-terminal
of eighty columns by twenty-five rows, on the gate. Nothing stands in for the
daemon or the window: both are the programs as they are installed.

It then asks the daemon for a show of the mirror, as his launcher's row
would, and holds that the daemon passed it to that window, that the window
answered, and that the words its line says of a show reached its terminal.
More shows follow, turn about between the gate and the mirror, each asked by
a process of its own once the window's record says it is on the cell asked
for before, and the daemon's journal is held to a line for each.

What it measures is written to TIMES and said on standard output, each in
milliseconds: how long after the window's process started the daemon listed
it, and listed it on its cell; from the first show asked to its answer, and
to the bytes that draw it; and the least, middle and most of the shows that
followed. No time is held to a bound here, since a builder is as loaded as
its neighbours make it: the figures are a baseline to read, and a bound
belongs to a case that paces itself by the host.

A show is the person's own press, and the daemon reads who asked from the
process the kernel names and those that started it. A session runs this as
often as a builder does, so each show is asked by a process started with none
of a session's names, by a process that then ends, as the daemon's own cases
ask theirs.
"""

import fcntl
import functools
import json
import os
import pty
import re
import shutil
import socket
import statistics
import struct
import subprocess
import sys
import tempfile
import termios
import threading
import time
from pathlib import Path
from typing import TYPE_CHECKING, NamedTuple

from vm_helpers import busyness, pace

if TYPE_CHECKING:
    from collections.abc import Callable

# What a command a pi session ran carries in its environment.
A_SESSION_S = ("PI_BASH_CALL", "SUBAGENT_SUPERVISOR", "SUBAGENT_RUN_ID")
# Names the process an asker waits to have been left by before it asks.
LEFT_BY = "OSTIOLES_CHECK_LEFT_BY"
# How long an idle builder may take over any one step before the check
# says what it was waiting for and fails.
PATIENCE = 20.0
# The cell the window opens on and the one it is asked to show, by the
# addresses the stand-in node holds them at.
GATE, MIRROR = "GATE01", "MIRROR"
# What the window's line says of a show, opening and once shown.
FROM_OUTSIDE = "from outside"
# How many shows follow the first.
MORE = 20
# What a terminal is told that isn't a letter it draws.
ESCAPES = re.compile(rb"\x1b\[[0-?]*[ -/]*[@-~]|\x1b[\]P_^][^\x07\x1b]*(?:\x07|\x1b\\)|\x1b.")


def now() -> float:
    """Read the machine's one clock, in milliseconds, the same in every process."""
    return time.monotonic_ns() / 1e6


def until[Found](what: str, met: Callable[[], Found | None], *said: Callable[[], object]) -> Found:
    """Give what `met` answers once it answers anything, failing once patience is spent."""
    began = time.monotonic()
    while time.monotonic() - began < PATIENCE * pace(busyness()):
        if (found := met()) is not None:
            return found
        # Short beside every time measured, so none is lengthened by the look.
        time.sleep(0.0005)
    told = "; ".join(str(one()) for one in said)
    sys.exit(f"{what} didn't come in time; {told}")


def asks(at: str, address: str) -> None:
    """Ask the daemon at `at` for a show of `address`, once left by what started this."""
    left_by = int(os.environ[LEFT_BY])
    while os.getppid() == left_by:
        # Its starter ends at once, so this is looked for often.
        time.sleep(0.0005)
    with socket.socket(socket.AF_UNIX) as stream:
        stream.connect(at)
        ask = json.dumps({"id": 1, "ask": "show", "address": address})
        asked = now()
        stream.sendall(ask.encode() + b"\n")
        answer = stream.makefile().readline()
        answered = now()
    print(json.dumps({"asked": asked, "answered": answered, "answer": json.loads(answer)}))


def leaves(at: str, address: str) -> None:
    """Start the asker with none of a session's names, and end, leaving it no starter."""
    clean = {name: value for name, value in os.environ.items() if name not in A_SESSION_S}
    clean[LEFT_BY] = str(os.getpid())
    subprocess.Popen([sys.executable, __file__, "--asks", at, address], env=clean)


class Show(NamedTuple):
    """A show the daemon answered: when it was asked and answered, and what came of it."""

    asked: float
    answered: float
    window: str
    state: str

    @property
    def took(self) -> float:
        """Give how long its answer took, in milliseconds."""
        return self.answered - self.asked


def shown(at: Path, address: str) -> Show:
    """Ask the daemon for a show of `address` as his press would, and give what came of it."""
    leaving = [sys.executable, __file__, "--leaves", str(at), address]
    said = subprocess.run(leaving, stdout=subprocess.PIPE, check=True, timeout=PATIENCE * 4).stdout
    came = json.loads(said)
    window = came["answer"].get("shown", {})
    if window.get("state") not in ("shown", "opening"):
        sys.exit(f"a show of {address} was answered {came['answer']}")
    return Show(came["asked"], came["answered"], window["window"], window["state"])


class Drawn:
    """What the window wrote to its terminal, and when each part came."""

    def __init__(self, terminal: int) -> None:
        """Read what comes to `terminal`, the window's own, on a thread of its own."""
        self.terminal = terminal
        self.parts: list[tuple[float, bytes]] = []
        threading.Thread(target=self.read, daemon=True).start()

    def read(self) -> None:
        """Keep each part the window writes, with when it came, until its terminal closes."""
        while True:
            try:
                part = os.read(self.terminal, 65536)
            except OSError:
                return
            if not part:
                return
            self.parts.append((now(), part))

    def said(self, words: str, since: float) -> float | None:
        """Give when the bytes that draw `words` had all come, of what came after `since`."""
        letters = b""
        for at, part in list(self.parts):
            if at < since:
                continue
            letters += part
            if words.encode() in ESCAPES.sub(b"", letters):
                return at
        return None

    def last(self) -> str:
        """Give the end of what it wrote, as letters, for a failure to show."""
        wrote = b"".join(part for _, part in self.parts[-40:])
        return ESCAPES.sub(b"", wrote).decode(errors="replace")[-2000:]


def window(
    ostiole: str, home: Path, runtime: Path, node: Path
) -> tuple[subprocess.Popen[bytes], Drawn]:
    """Start the window on a pseudo-terminal of its own, on the gate, as he runs it."""
    tools = home / "bin"
    tools.mkdir()
    # Neither the desktop's shell nor a mycelium this machine has is
    # reached by a window a check runs.
    for name in ("qs", "mycelium"):
        (tools / name).write_text("#!/bin/sh\n")
        (tools / name).chmod(0o755)
    carried = {name: value for name, value in os.environ.items() if name not in A_SESSION_S}
    carried.pop("KITTY_WINDOW_ID", None)
    carried |= {
        "HOME": str(home),
        "PATH": f"{tools}:{os.environ['PATH']}",
        "XDG_CONFIG_HOME": "",
        "XDG_STATE_HOME": "",
        "AGENTS_RUNTIME_DIR": "",
        "XDG_RUNTIME_DIR": str(runtime),
        "KITTY_LISTEN_ON": f"unix:{runtime / 'kitty'}",
        "TERM": "xterm-kitty",
        "KITTY_PID": "4100",
    }
    ours, theirs = pty.openpty()
    fcntl.ioctl(theirs, termios.TIOCSWINSZ, struct.pack("HHHH", 25, 80, 0, 0))
    running = subprocess.Popen(
        [ostiole, "--socket", str(node), "gate"],
        stdin=theirs,
        stdout=theirs,
        stderr=theirs,
        env=carried,
        start_new_session=True,
    )
    os.close(theirs)
    return running, Drawn(ours)


class Watch:
    """A watch of the daemon's windows, and when each record it was told came."""

    def __init__(self, at: Path) -> None:
        """Watch the windows the daemon at `at` serves, on a thread of its own."""
        self.stream = socket.socket(socket.AF_UNIX)
        self.stream.connect(str(at))
        self.stream.sendall(b'{"id":1,"ask":"watch","kind":"window"}\n')
        # When each record came, its key and the cell it says it shows.
        self.told: list[tuple[float, str, str | None]] = []
        threading.Thread(target=self.read, daemon=True).start()

    def read(self) -> None:
        """Keep each record the daemon tells, with when it came, until it hangs up."""
        for line in self.stream.makefile():
            said = json.loads(line)
            for record in [*said.get("records", []), *said.get("changed", [])]:
                shows = (record.get("shows") or {}).get("address")
                self.told.append((now(), record.get("key"), shows))

    def first(self, key: str, on: str | None, since: float = 0) -> float | None:
        """Give when the window `key` was first told after `since`, on the cell `on` if named."""
        for at, told, shows in list(self.told):
            if at >= since and told == key and on in (None, shows):
                return at
        return None


def walked(ostioles: str, ostiole: str, node: str, command: list[str], home: Path) -> list[str]:
    """Run the node, the daemon and the window under `home`, and give what each step took."""
    runtime = home / "run"
    (runtime / "daemons").mkdir(parents=True, mode=0o700)
    at = runtime / "daemons" / "ostioles.sock"
    running: list[subprocess.Popen[bytes]] = []
    try:
        running.append(subprocess.Popen([sys.executable, node, str(home / "node"), *command]))
        until("the node's socket", lambda: (home / "node").exists() or None)
        daemon = [ostioles, str(at), "--windows", str(runtime / "portal" / "windows")]
        # What it tells the journal, kept from the check's own lines.
        with (home / "journal").open("w") as journal:
            carried = os.environ | {"XDG_RUNTIME_DIR": str(runtime)}
            running.append(subprocess.Popen(daemon, env=carried, stderr=journal))
        until("the daemon's socket", lambda: at.exists() or None)
        watch = Watch(at)

        started = now()
        its, drawn = window(ostiole, home, runtime, home / "node")
        running.append(its)
        key = f"window:{its.pid}"
        listed = until(
            "the window in the daemon's list", lambda: watch.first(key, None), drawn.last
        )
        on_gate = until("the window on the gate", lambda: watch.first(key, GATE), drawn.last)
        if drawn.said(FROM_OUTSIDE, started) is not None:
            sys.exit(f"its line spoke of outside before any show:\n{drawn.last()}")

        first = shown(at, MIRROR)
        if first.window != key:
            sys.exit(f"the show went to {first.window}, and {key} is the one open")
        frame = until(
            "the frame that says the mirror was asked for",
            lambda: drawn.said(FROM_OUTSIDE, first.asked),
            drawn.last,
        )
        on, since, more = MIRROR, first.asked, []
        for turn in range(MORE):
            until(f"the window on {on}", functools.partial(watch.first, key, on, since), drawn.last)
            on = (GATE, MIRROR)[turn % 2]
            more.append(shown(at, on))
            since = more[-1].asked
        took = sorted(one.took for one in more)
        passed = (home / "journal").read_text().count(f'in "{key}", asked of process {its.pid}')
        if passed != 1 + MORE:
            sys.exit(f"the daemon journalled {passed} shows passed to {key}, of {1 + MORE} asked")
        middle = statistics.median(took)
        spread = f"{took[0]:.1f} ms at the least, {middle:.1f} ms in the middle"
        return [
            f"the daemon listed the window {listed - started:.1f} ms after its process started",
            f"the daemon listed it on the gate {on_gate - started:.1f} ms after it started",
            f"the first show was answered {first.took:.1f} ms after it was asked, as {first.state}",
            f"the first show was drawn {frame - first.asked:.1f} ms after it was asked",
            f"{MORE} shows more were each answered in {spread} and {took[-1]:.1f} ms at the most",
        ]
    finally:
        for one in reversed(running):
            one.kill()
            one.wait()


def main() -> None:
    """Walk the show and write what each step took where the check keeps it."""
    ostioles, ostiole, node, times, command = *sys.argv[1:5], sys.argv[5:]
    # A short name, since a socket's path is no longer than the kernel takes.
    home = Path(tempfile.mkdtemp(prefix="shows-"))
    try:
        lines = walked(ostioles, ostiole, node, command, home)
    finally:
        shutil.rmtree(home, ignore_errors=True)
    Path(times).write_text("".join(f"{line}\n" for line in lines))
    print("\n".join(lines))


if __name__ == "__main__":
    if sys.argv[1] == "--asks":
        asks(sys.argv[2], sys.argv[3])
    elif sys.argv[1] == "--leaves":
        leaves(sys.argv[2], sys.argv[3])
    else:
        main()
