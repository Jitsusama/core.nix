"""Ask the ostioles daemon to show a cell in an ostiole that runs, and time it.

    show-in-a-real-ostiole.py OSTIOLES OSTIOLE NODE TIMES COMMAND...

Starts NODE, the portal's stand-in node, whose cells are joined by COMMAND;
the daemon OSTIOLES with the words its unit gives it, handed its socket,
`daemons/ostioles.sock` under a runtime folder of the check's own, already
listening, as systemd hands his; and the window OSTIOLE on a pseudo-terminal
of eighty columns by twenty-five rows, on the gate. Nothing stands in for the
daemon or the window: both are the programs as they are installed.

It then asks the daemon for a show of the mirror, as his launcher's row
would, and holds that the daemon passed it to that window, that the window
answered, that its line said a show was asked for from outside, that its
record came to say it is on the mirror, and that the cell's own words then
reached its terminal. More shows follow, turn about between the gate and the
mirror, each asked by a process of its own once the window's record says it
is on the cell asked for before, each held to have gone to that window, and
the daemon's journal is held to name that window's process for each.

What it measures is written to TIMES and said on standard output, each in
milliseconds: how long after the window was started the daemon listed it,
and listed it on its cell; from the first show asked to its answer, to the
line that says so, to its record on the cell, and to the cell's words drawn;
and the least, middle and most of the shows that followed. How busy the host
was as it began is said first. No time is held to a bound here, since a
builder is as loaded as its neighbours make it: the figures are a baseline to
read, and a bound belongs to a case that paces itself by the host. A show the
daemon or the window gives up on by a clock of its own still fails this,
however long the host is given.

A show is the person's own press, and the daemon reads who asked from the
process the kernel names and those that started it. A session runs this as
often as a builder does, so each show is asked by a process started with none
of a session's names, by a process that then ends, as the daemon's own cases
ask theirs. The daemon is started the same way: it is what asks the window
for each show it passes on, and his is started by systemd, which no session
started.
"""

import contextlib
import fcntl
import functools
import json
import os
import pty
import re
import shutil
import signal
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
from typing import IO, TYPE_CHECKING, NamedTuple

from vm_helpers import busyness, pace

if TYPE_CHECKING:
    from collections.abc import Callable

# What a command a pi session ran carries in its environment.
A_SESSION_S = ("PI_BASH_CALL", "SUBAGENT_SUPERVISOR", "SUBAGENT_RUN_ID")
# Names the process that started one and then ended, which an asker waits
# to have been left by before it asks.
LEFT_BY = "OSTIOLES_CHECK_LEFT_BY"
# How long an idle builder may take over any one step before the check
# says what it was waiting for and fails.
PATIENCE = 20.0
# The cell the window opens on and the one it is asked to show, by the
# addresses the stand-in node holds them at.
GATE, MIRROR = "GATE01", "MIRROR"
# What the window's line says of a show, opening and once shown.
FROM_OUTSIDE = "from outside"
# Words the stand-in cell writes as it is joined, which the window draws
# once it shows the cell.
CELL_SAYS = "the gate reads the room"
# How many shows follow the first.
MORE = 20
# The most letters the kernel takes in a socket's name.
LONGEST = 107
# What a terminal is told that isn't a letter it draws.
ESCAPES = re.compile(rb"\x1b\[[0-?]*[ -/]*[@-~]|\x1b[\]P_^][^\x07\x1b]*(?:\x07|\x1b\\)|\x1b.")


def now() -> float:
    """Read the machine's one clock, in milliseconds, the same in every process."""
    return time.monotonic_ns() / 1e6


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


def serves(at: str, command: list[str]) -> None:
    """Listen at `at` and become `command`, handed that socket as systemd hands a unit its own."""
    listening = socket.socket(socket.AF_UNIX)
    listening.bind(at)
    Path(at).chmod(0o600)
    listening.listen()
    # The first descriptor after the standard three, kept open as it
    # becomes the command, which is told the socket is for its process.
    os.dup2(listening.fileno(), 3)
    os.set_inheritable(3, True)  # noqa: FBT003 # The call takes it by place.
    os.environ |= {"LISTEN_FDS": "1", "LISTEN_PID": str(os.getpid())}
    os.execv(command[0], command)  # noqa: S606 # The daemon the check was given.


def leaves(said: str, command: list[str]) -> None:
    """Start `command` with none of a session's names, write its process to `said`, and end."""
    clean = {name: value for name, value in os.environ.items() if name not in A_SESSION_S}
    clean[LEFT_BY] = str(os.getpid())
    Path(said).write_text(str(subprocess.Popen(command, env=clean).pid))


def ended(process: int) -> bool:
    """Say whether a process that is no child of this has ended, buried or not."""
    try:
        stands = Path(f"/proc/{process}/stat").read_text()
    except OSError:
        return True
    return stands.rpartition(")")[2].split()[0] == "Z"


class Show(NamedTuple):
    """A show the daemon answered: when it was asked and answered, and how the window stood."""

    asked: float
    answered: float
    state: str

    @property
    def took(self) -> float:
        """Give how long its answer took, in milliseconds."""
        return self.answered - self.asked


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


class Watch:
    """A watch of the daemon's windows, and when each record it was told came."""

    def __init__(self, at: Path) -> None:
        """Watch the windows the daemon at `at` serves, on a thread of its own."""
        self.stream = socket.socket(socket.AF_UNIX)
        try:
            self.stream.connect(str(at))
        except OSError:
            self.stream.close()
            raise
        self.stream.sendall(b'{"id":1,"ask":"watch","kind":"window"}\n')
        # When each record came, its key and the cell it says it shows.
        self.told: list[tuple[float, str, str | None]] = []
        threading.Thread(target=self.read, daemon=True).start()

    def read(self) -> None:
        """Keep each record the daemon tells, with when it came, until it hangs up."""
        # A daemon that ends hangs up or is cut off, and either ends the watch.
        with contextlib.suppress(OSError):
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


def watching(at: Path) -> Watch | None:
    """Give a watch of the daemon at `at`, or nothing while no socket there takes one."""
    try:
        return Watch(at)
    except OSError:
        return None


class Walk:
    """The programs one walk runs: how each is started, what each said, and their end."""

    def __init__(self, home: Path) -> None:
        """Lay a runtime folder under `home`, and hear what the window tells its journal."""
        self.home = home
        self.runtime = home / "run"
        self.at = self.runtime / "daemons" / "ostioles.sock"
        self.at.parent.mkdir(parents=True, mode=0o700)
        self.children: list[tuple[str, subprocess.Popen[bytes]]] = []
        self.daemon: int | None = None
        self.drawn: Drawn | None = None
        # The window's journal, heard here: a run outside a build would
        # else write a check's made-up shows into his login's own.
        self.heard = socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM)
        self.heard.bind(str(self.runtime / "journal"))
        self.journalled: list[str] = []
        threading.Thread(target=self.hear, daemon=True).start()

    def hear(self) -> None:
        """Keep each line the window tells its journal, until the walk ends."""
        while True:
            try:
                entry = self.heard.recv(65536).decode(errors="replace")
            except OSError:
                return
            lines = entry.splitlines()
            self.journalled += [line[8:] for line in lines if line.startswith("MESSAGE=")]

    def failed(self, what: str) -> str:
        """Give `what` failed, with the end of what each program said, to end the check on."""
        journal = self.home / "journal"
        daemon = journal.read_text(errors="replace")[-3000:] if journal.exists() else ""
        window = "\n".join(self.journalled[-40:])
        terminal = self.drawn.last() if self.drawn else ""
        return (
            f"{what}\n"
            f"the daemon told its journal:\n{daemon}\n"
            f"the window told its journal:\n{window}\n"
            f"the window's terminal ends:\n{terminal}"
        )

    def lost(self) -> str | None:
        """Name a program of the walk that has ended, where one has."""
        for name, one in self.children:
            if one.poll() is not None:
                return f"{name} ended, with {one.returncode}"
        if self.daemon is not None and ended(self.daemon):
            return "the daemon ended"
        return None

    def until[Found](self, what: str, met: Callable[[], Found | None]) -> Found:
        """Give what `met` answers once it answers anything, failing once patience is spent."""
        began, gone = time.monotonic(), None
        while gone is None and time.monotonic() - began < PATIENCE * pace(busyness()):
            if (found := met()) is not None:
                return found
            gone = self.lost()
            # Short beside every time measured, so none is lengthened by the look.
            time.sleep(0.0005)
        sys.exit(self.failed(f"{what} didn't come: {gone or 'patience is spent'}"))

    def left(
        self, command: list[str], out: int, err: IO[str] | None = None, **carried: str
    ) -> tuple[int, bytes]:
        """Start `command` by a process that ends at once, and give its process and what it said.

        Nothing a session started is then among those that started it. What it
        said is what it wrote to `out` where that is a pipe, read to its end.
        """
        said = self.home / "left"
        leaving = [sys.executable, __file__, "--leaves", str(said), *command]
        patience = PATIENCE * pace(busyness())
        surroundings = os.environ | carried
        try:
            ran = subprocess.run(
                leaving, stdout=out, stderr=err, env=surroundings, check=True, timeout=patience
            )
        except subprocess.SubprocessError as wrong:
            sys.exit(self.failed(f"{' '.join(command)} wasn't started, or never ended: {wrong}"))
        return int(said.read_text()), ran.stdout or b""

    def serve(self, ostioles: str) -> None:
        """Start the daemon as its unit does, telling its journal to a file under `home`."""
        windows = str(self.runtime / "portal" / "windows")
        serving = [sys.executable, __file__, "--serves", str(self.at), ostioles, str(self.at)]
        # What it tells the journal, kept from the check's own lines.
        with (self.home / "journal").open("w") as journal:
            self.daemon, _ = self.left(
                [*serving, "--windows", windows],
                subprocess.DEVNULL,
                journal,
                XDG_RUNTIME_DIR=str(self.runtime),
            )

    def opens(self, ostiole: str, node: Path) -> tuple[int, Drawn, float]:
        """Start the window on a pseudo-terminal, on the gate, as he runs it.

        Gives its process, what it draws, and when it was started.
        """
        tools = self.home / "bin"
        tools.mkdir()
        # Neither the desktop's shell nor a mycelium this machine has is
        # reached by a window a check runs.
        for name in ("qs", "mycelium"):
            (tools / name).write_text("#!/bin/sh\n")
            (tools / name).chmod(0o755)
        carried = {name: value for name, value in os.environ.items() if name not in A_SESSION_S}
        carried.pop("KITTY_WINDOW_ID", None)
        carried |= {
            "HOME": str(self.home),
            "PATH": f"{tools}:{os.environ['PATH']}",
            "XDG_CONFIG_HOME": "",
            "XDG_STATE_HOME": "",
            "AGENTS_RUNTIME_DIR": "",
            "XDG_RUNTIME_DIR": str(self.runtime),
            "PORTAL_JOURNAL": str(self.runtime / "journal"),
            "KITTY_LISTEN_ON": f"unix:{self.runtime / 'kitty'}",
            "TERM": "xterm-kitty",
            "KITTY_PID": "4100",
        }
        ours, theirs = pty.openpty()
        fcntl.ioctl(theirs, termios.TIOCSWINSZ, struct.pack("HHHH", 25, 80, 0, 0))
        started = now()
        running = subprocess.Popen(
            [ostiole, "--socket", str(node), "gate"],
            stdin=theirs,
            stdout=theirs,
            stderr=theirs,
            env=carried,
            start_new_session=True,
        )
        os.close(theirs)
        self.children.append(("the window", running))
        self.drawn = Drawn(ours)
        return running.pid, self.drawn, started

    def shown(self, address: str, by: str) -> Show:
        """Ask the daemon for a show of `address` as his press would, held to the window `by`."""
        asking = [sys.executable, __file__, "--asks", str(self.at), address]
        _, said = self.left(asking, subprocess.PIPE)
        try:
            came = json.loads(said)
        except ValueError:
            sys.exit(self.failed(f"the asker of a show of {address} said no answer: {said!r}"))
        window = came["answer"].get("shown", {})
        if window.get("state") not in ("shown", "opening"):
            sys.exit(self.failed(f"a show of {address} was answered {came['answer']}"))
        if window.get("window") != by:
            sys.exit(self.failed(f"a show of {address} went to {window.get('window')}, not {by}"))
        return Show(came["asked"], came["answered"], window["state"])

    def end(self) -> None:
        """End each program the walk started, the last started first."""
        for _, one in reversed(self.children):
            one.kill()
            one.wait()
        if self.daemon is not None:
            # No child of this to wait for: what it was left to buries it.
            with contextlib.suppress(ProcessLookupError):
                os.kill(self.daemon, signal.SIGKILL)
        self.heard.close()


def walked(walk: Walk, ostioles: str, ostiole: str, node: str, command: list[str]) -> list[str]:
    """Run the node, the daemon and the window, ask the shows, and give what each step took."""
    busy = busyness()
    nodes = walk.home / "node"
    standing_in = subprocess.Popen([sys.executable, node, str(nodes), *command])
    walk.children.append(("the node", standing_in))
    walk.until("the node's socket", lambda: nodes.exists() or None)
    walk.serve(ostioles)
    watch = walk.until("the daemon's socket to listen", lambda: watching(walk.at))

    process, drawn, started = walk.opens(ostiole, nodes)
    key = f"window:{process}"
    listed = walk.until("the window in the daemon's list", lambda: watch.first(key, None))
    on_gate = walk.until("the window on the gate", lambda: watch.first(key, GATE))
    if drawn.said(FROM_OUTSIDE, started) is not None:
        sys.exit(walk.failed("its line spoke of outside before any show"))

    first = walk.shown(MIRROR, key)
    asked = first.asked
    said_so = walk.until("its line to say it was asked", lambda: drawn.said(FROM_OUTSIDE, asked))
    on_cell = walk.until("its record on the mirror", lambda: watch.first(key, MIRROR, asked))
    drew = walk.until("the mirror's words on its terminal", lambda: drawn.said(CELL_SAYS, asked))
    on, since, more = MIRROR, asked, []
    for turn in range(MORE):
        walk.until(f"the window on {on}", functools.partial(watch.first, key, on, since))
        on = (GATE, MIRROR)[turn % 2]
        more.append(walk.shown(on, key))
        since = more[-1].asked
    took = sorted(one.took for one in more)
    journal = (walk.home / "journal").read_text()
    passed = journal.count(f'in "{key}", asked of process {process}')
    if passed != 1 + MORE:
        sys.exit(walk.failed(f"the daemon journalled {passed} shows to {key}, of {1 + MORE} asked"))
    spread = f"{took[0]:.1f} ms at the least, {statistics.median(took):.1f} ms in the middle"
    return [
        f"as it began the host had {busy:.2f} tasks ready to run for each processor",
        f"the daemon listed the window {listed - started:.1f} ms after it was started",
        f"the daemon listed it on the gate {on_gate - started:.1f} ms after it was started",
        f"the first show was answered {first.took:.1f} ms after it was asked, as {first.state}",
        f"its window's line said so {said_so - asked:.1f} ms after it was asked",
        f"its window's record was on the cell {on_cell - asked:.1f} ms after it was asked",
        f"the cell's words were drawn {drew - asked:.1f} ms after it was asked",
        f"{MORE} shows more were each answered in {spread} and {took[-1]:.1f} ms at the most",
    ]


def main() -> None:
    """Walk the show and write what each step took where the check keeps it."""
    ostioles, ostiole, node, times, command = *sys.argv[1:5], sys.argv[5:]
    home = Path(tempfile.mkdtemp(prefix="shows-"))
    try:
        longest = home / "run" / "portal" / "windows" / "4194304"
        if len(str(longest)) > LONGEST:
            sys.exit(f"{longest} is longer than a socket's name may be: give it a shorter TMPDIR")
        walk = Walk(home)
        try:
            lines = walked(walk, ostioles, ostiole, node, command)
        finally:
            walk.end()
    finally:
        shutil.rmtree(home, ignore_errors=True)
    Path(times).write_text("".join(f"{line}\n" for line in lines))
    print("\n".join(lines))


if __name__ == "__main__":
    if sys.argv[1] == "--asks":
        asks(sys.argv[2], sys.argv[3])
    elif sys.argv[1] == "--serves":
        serves(sys.argv[2], sys.argv[3:])
    elif sys.argv[1] == "--leaves":
        leaves(sys.argv[2], sys.argv[3:])
    else:
        main()
