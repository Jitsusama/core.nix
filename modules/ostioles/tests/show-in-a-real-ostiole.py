"""Ask the ostioles daemon to show a cell in an ostiole that runs, and time it.

    show-in-a-real-ostiole.py OSTIOLES OSTIOLE NODE TIMES COMMAND...

Starts NODE, the portal's stand-in node, whose cells are joined by COMMAND;
the daemon OSTIOLES with the words its unit gives it, handed its socket,
`daemons/ostioles.sock` under a runtime folder of the check's own, already
listening, by systemd's own `systemd-socket-activate`, which hands a program
a socket as systemd hands a unit's, at the first to connect; and the window
OSTIOLE on a pseudo-terminal of eighty columns by twenty-five rows, on the
gate. Nothing stands in for the daemon or the window: both are the programs
as they are installed.

Once the gate's last words are on the terminal, so its first drawing is
done, it asks the daemon for a show of another cell, one that asks nothing
of him and points him at no look, as his launcher's row would. It holds that
the daemon passed it to that window, that the window answered, that its line
said the cell came from outside, that the daemon listed the window on that
cell, which it says as it joins it, and that the cell's own words, the first
and then the last after them, reached its terminal. Every cell of the
stand-in node says the same words. The window draws a cell it comes to from
nothing, so words drawn after the ask are the shown cell's, and the gate's
having finished keeps a late one of its own from being read as theirs. More
shows follow, turn about between the gate and that cell, each asked by a
process of its own once the window's record says it is on the cell asked for
before and has drawn its whole screen, each held to have gone to that window
and to have its cell's screen drawn, and the daemon's journal is held to name
that window's process for each and to say each was answered in no longer
than its asker waited on it.

Then a line to say is asked of the daemon for that window, as a launcher
whose press brought no cell would ask one. It holds that the daemon passed
it to the window, that the window answered it said, that the line's words
reached its terminal after the ask, and that the daemon's journal names the
window and its process for the line, says how long it was answered in and
holds none of its words.

What it measures is written to TIMES and said on standard output, each in
milliseconds: how long after the window was started the daemon listed it,
and listed it on its cell; from the first show asked to its answer, to the
line that says so, to the daemon listing it on the cell, and to the cell's
screen drawn, its first words to its last; the least, middle and most of the
shows that followed; the least, middle and most of every show's screen
drawn; and from the line asked to its words on the terminal. How busy the
host was over the minute before is said first.

One time is held to a bound: a show's screen drawn, from the ask to its
cell's last words, which is the wait he would feel at a press. The least of
them all is held to fifty milliseconds, stretched by how busy the host is as
the last show ends. It is the least that is held since a builder is as loaded
as its neighbours make it: any one show may wait its turn behind them, and
the quickest of twenty-one is what the programs themselves take, so a wait
added to every show fails this and a busy neighbour doesn't. The rest are a
baseline to read. A show the daemon or the window gives up on by a clock of
its own still fails this, however long the host is given.

A show is the person's own press, and the daemon reads who asked from the
process the kernel names and those that started it. A session runs this as
often as a builder does, so each show is asked by a process started with none
of a session's names, by a process that then ends, as the daemon's own cases
ask theirs. The daemon is started the same way: it is what asks the window
for each show it passes on, and his is started by systemd, which no session
started. So that a builder holds this as a session's run does, the walk is
run by a process started carrying each of a session's names, since the
daemon reads what a process was started with: an asker that kept any of
them, or a daemon whose starter stayed, is then refused, and the walk fails.
Last, a show asked by a process the walk starts and stays for, which carries
them all, is held to be refused as not the person's, so the names are known
to be ones the daemon as installed refuses.
"""

import contextlib
import fcntl
import functools
import json
import os
import pty
import re
import select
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
from typing import IO, TYPE_CHECKING, Any, NamedTuple

from vm_helpers import busyness, pace

if TYPE_CHECKING:
    from collections.abc import Callable

# What a command a pi session ran carries in its environment.
A_SESSION_S = ("PI_BASH_CALL", "SUBAGENT_SUPERVISOR", "SUBAGENT_RUN_ID")
# Names the process that started one and then ended, which an asker waits
# to have been left by before it asks.
LEFT_BY = "OSTIOLES_CHECK_LEFT_BY"
# systemd's program that listens on a socket and hands it to a command.
HANDS = "systemd-socket-activate"
# How long an idle builder may take over any one step before the check
# says what it was waiting for and fails.
PATIENCE = 20.0
# The cell the window opens on and the one it is asked to show, by the
# addresses the stand-in node holds them at. The second asks nothing of
# him and points him at no look, so the window's line says where it came
# from once it shows, as it does while it opens.
GATE, SHOWN = "GATE01", "LAUNCH"
# The code a show is refused by where a session's process asked it.
NOT_HIS = "not-the-persons"
# What the window's line says of a show, opening and once shown.
FROM_OUTSIDE = "from outside"
# Words the stand-in cell writes first as it is joined, and those it
# writes last, which the window draws once it shows the cell.
CELL_SAYS, CELL_ENDS = "the gate reads the room", "38 cents"
# How many shows follow the first.
MORE = 20
# How a line of the daemon's journal ends for an ask it answered: in how
# long, in milliseconds.
ANSWERED_IN = r"; answered in ([0-9.]+) ms$"
# The line the window is asked to say, which no cell and no line of the
# window's own says.
LINE = "Reopen brought no cell"
# How long a show's screen may take to draw from its ask, in milliseconds,
# on an idle host: a wait past it is one he feels at a press.
FELT = 50.0
# The most letters the kernel takes in a socket's name.
LONGEST = 107
# What a terminal is told that isn't a letter it draws.
ESCAPES = re.compile(rb"\x1b\[[0-?]*[ -/]*[@-~]|\x1b[\]P_^][^\x07\x1b]*(?:\x07|\x1b\\)|\x1b.")


def now() -> float:
    """Read the machine's one clock, in milliseconds, the same in every process."""
    return time.monotonic_ns() / 1e6


def asks(at: str, ask: str) -> None:
    """Ask the daemon at `at` the one `ask`, as JSON, once left by what started this."""
    left_by = int(os.environ[LEFT_BY])
    while os.getppid() == left_by:
        # Its starter ends at once, so this is looked for often.
        time.sleep(0.0005)
    with socket.socket(socket.AF_UNIX) as stream:
        stream.connect(at)
        asked = now()
        stream.sendall(ask.encode() + b"\n")
        answer = stream.makefile().readline()
        answered = now()
    print(json.dumps({"asked": asked, "answered": answered, "answer": json.loads(answer)}))


def leaves(said: str, command: list[str]) -> None:
    """Start `command` with none of a session's names, write its process to `said`, and end."""
    clean = {name: value for name, value in os.environ.items() if name not in A_SESSION_S}
    clean[LEFT_BY] = str(os.getpid())
    Path(said).write_text(str(subprocess.Popen(command, env=clean).pid))


class Answered(NamedTuple):
    """An ask the daemon answered: when it was asked and answered, and what it said."""

    asked: float
    answered: float
    answer: dict[str, Any]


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
        # When the daemon first said anything here, which is its answer.
        self.answered: float | None = None
        threading.Thread(target=self.read, daemon=True).start()

    def read(self) -> None:
        """Keep each record the daemon tells, with when it came, until it hangs up."""
        # A daemon that ends hangs up or is cut off, and either ends the watch.
        with contextlib.suppress(OSError):
            for line in self.stream.makefile():
                self.answered = self.answered or now()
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
        # The daemon, no child of this, held by a descriptor of its process
        # from when its starter has said its number: the number alone could
        # be another's once it ended.
        self.daemon: int | None = None
        self.drawn: Drawn | None = None
        self.watch: Watch | None = None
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
        told = self.watch.told[-12:] if self.watch else []
        watched = "\n".join(f"{key} on {shows}" for _, key, shows in told)
        # Said again last, for a log read by its end.
        return (
            f"{what}\n"
            f"the daemon told its journal:\n{daemon}\n"
            f"the daemon told the check's watch, last:\n{watched}\n"
            f"the window told its journal:\n{window}\n"
            f"the window's terminal ends:\n{terminal}\n"
            f"what failed, again: {what}"
        )

    def lost(self) -> str | None:
        """Name a program of the walk that has ended, where one has."""
        for name, one in self.children:
            if one.poll() is not None:
                return f"{name} ended, with {one.returncode}"
        # Its descriptor reads as ready once the process has ended.
        if self.daemon is not None and select.select([self.daemon], [], [], 0)[0]:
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
        hands = shutil.which(HANDS)
        if hands is None:
            sys.exit(f"{HANDS}, which hands the daemon its socket, is on no path here")
        # It listens, and becomes the daemon at the first to connect, as a
        # unit's socket starts its service: a daemon that listened on a
        # socket of its own making would leave that first one unanswered.
        # Of its surroundings the daemon is given the one named here and
        # the few that program always passes on.
        handing = [hands, f"--listen={self.at}", "--setenv=XDG_RUNTIME_DIR"]
        serving = [*handing, ostioles, str(self.at)]
        # What it tells the journal, kept from the check's own lines.
        with (self.home / "journal").open("w") as journal:
            process, _ = self.left(
                [*serving, "--windows", windows],
                subprocess.DEVNULL,
                journal,
                XDG_RUNTIME_DIR=str(self.runtime),
            )
        try:
            self.daemon = os.pidfd_open(process)
        except OSError as wrong:
            sys.exit(self.failed(f"the daemon, process {process}, couldn't be held: {wrong}"))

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

    def asked(self, ask: dict[str, object]) -> Answered:
        """Ask the daemon `ask` as a program of his would, and give when and what it answered."""
        asking = [sys.executable, __file__, "--asks", str(self.at), json.dumps({"id": 1} | ask)]
        _, said = self.left(asking, subprocess.PIPE)
        try:
            came = json.loads(said)
        except ValueError:
            sys.exit(self.failed(f"the asker of {ask} said no answer: {said!r}"))
        return Answered(float(came["asked"]), float(came["answered"]), dict(came["answer"]))

    def shown(self, address: str, by: str) -> Show:
        """Ask the daemon for a show of `address` as his press would, held to the window `by`."""
        came = self.asked({"ask": "show", "address": address})
        window = came.answer.get("shown", {})
        if window.get("state") not in ("shown", "opening"):
            sys.exit(self.failed(f"a show of {address} was answered {came.answer}"))
        if window.get("window") != by:
            sys.exit(self.failed(f"a show of {address} went to {window.get('window')}, not {by}"))
        return Show(came.asked, came.answered, window["state"])

    def draws(self, address: str, drawn: Drawn, asked: float) -> float:
        """Give when the screen of the cell at `address`, shown as `asked`, was drawn whole."""
        began = self.until(
            f"the first words of {address} drawn", functools.partial(drawn.said, CELL_SAYS, asked)
        )
        return self.until(
            f"the last words of {address} drawn", functools.partial(drawn.said, CELL_ENDS, began)
        )

    def says(self, drawn: Drawn, key: str, process: int) -> float:
        """Ask the daemon to say `LINE` in the window `key`, and give how long its row took."""
        came = self.asked({"ask": "say", "window": key, "words": LINE})
        if came.answer != {"id": 1, "said": {"window": key}}:
            sys.exit(self.failed(f"a line to say in {key} was answered {came.answer}"))
        on_row = self.until(
            "the line's words on its terminal", functools.partial(drawn.said, LINE, came.asked)
        )
        journal = (self.home / "journal").read_text()
        told = rf'a line for "{key}" asked by .* was said in "{key}", asked of process {process}'
        told += ANSWERED_IN
        if len(re.findall(told, journal, re.MULTILINE)) != 1:
            sys.exit(self.failed(f"the daemon's journal doesn't say once: {told}"))
        if LINE in journal:
            sys.exit(self.failed("the daemon's journal holds the words of the line"))
        return on_row - came.asked

    def refuses(self, address: str) -> None:
        """Hold that a show of `address` is refused a process that carries a session's names."""
        ask = json.dumps({"id": 1, "ask": "show", "address": address})
        asking = [sys.executable, __file__, "--asks", str(self.at), ask]
        # Started by this and stayed for, so it and its starter both carry
        # them; it waits to be left by nothing.
        carrying = os.environ | {LEFT_BY: "0"}
        patience = PATIENCE * pace(busyness())
        try:
            ran = subprocess.run(
                asking, stdout=subprocess.PIPE, env=carrying, check=True, timeout=patience
            )
            answer = json.loads(ran.stdout)["answer"]
        except (subprocess.SubprocessError, ValueError) as wrong:
            sys.exit(self.failed(f"a session's own ask of a show got no answer: {wrong}"))
        if answer.get("error", {}).get("code") != NOT_HIS:
            sys.exit(self.failed(f"a session's own ask of a show was answered {answer}"))

    def end(self) -> None:
        """End each program the walk started, the last started first."""
        for _, one in reversed(self.children):
            one.kill()
            one.wait()
        if self.daemon is not None:
            # No child of this to wait for: what it was left to buries it.
            with contextlib.suppress(ProcessLookupError):
                signal.pidfd_send_signal(self.daemon, signal.SIGKILL)
            os.close(self.daemon)
        self.heard.close()


def walked(walk: Walk, ostioles: str, ostiole: str, node: str, command: list[str]) -> list[str]:
    """Run the node, the daemon and the window, ask the shows, and give what each step took."""
    busy = busyness()
    nodes = walk.home / "node"
    standing_in = subprocess.Popen([sys.executable, node, str(nodes), *command])
    walk.children.append(("the node", standing_in))
    walk.until("the node's socket", lambda: nodes.exists() or None)
    walk.serve(ostioles)
    watch = walk.watch = walk.until("the daemon's socket to listen", lambda: watching(walk.at))
    # The watch is the first to connect, so its answer is the daemon's on
    # the socket it was handed, held before any window is there to time.
    walk.until("the daemon to answer on the socket it was handed", lambda: watch.answered)

    process, drawn, started = walk.opens(ostiole, nodes)
    key = f"window:{process}"
    listed = walk.until("the window in the daemon's list", lambda: watch.first(key, None))
    on_gate = walk.until("the window on the gate", lambda: watch.first(key, GATE))
    # Every cell here says the same words, so the gate's are let finish:
    # those drawn after a show is asked are then the cell's it shows.
    walk.until("the gate's whole screen on its terminal", lambda: drawn.said(CELL_ENDS, started))
    if drawn.said(FROM_OUTSIDE, started) is not None:
        sys.exit(walk.failed("its line spoke of outside before any show"))

    first = walk.shown(SHOWN, key)
    asked = first.asked
    said_so = walk.until("its line to say it came", lambda: drawn.said(FROM_OUTSIDE, asked))
    on_cell = walk.until(
        "the daemon to list it on the cell shown", lambda: watch.first(key, SHOWN, asked)
    )
    drew = walk.draws(SHOWN, drawn, asked)
    on, since, more, draws = SHOWN, asked, [], [drew - asked]
    for turn in range(MORE):
        walk.until(f"the window on {on}", functools.partial(watch.first, key, on, since))
        on = (GATE, SHOWN)[turn % 2]
        more.append(walk.shown(on, key))
        since = more[-1].asked
        # Its screen is let finish, so no late word of it is the next's.
        draws.append(walk.draws(on, drawn, since) - since)
    took = sorted(one.took for one in more)
    draws.sort()
    if draws[0] > (felt := FELT * pace(now := busyness())):
        # Said with the rest of what was drawn and how busy the host
        # read, so a red run is told from a slower daemon on sight.
        middle = statistics.median(draws)
        sys.exit(
            walk.failed(
                f"no show's screen was drawn in {felt:.1f} ms: {draws[0]:.1f} ms at the least, "
                f"{middle:.1f} ms in the middle and {draws[-1]:.1f} ms at the most, with "
                f"{now:.2f} tasks ready to run for each processor"
            )
        )
    journal = (walk.home / "journal").read_text()
    passed = rf'in "{key}", asked of process {process}{ANSWERED_IN}'
    answered_in = [float(one) for one in re.findall(passed, journal, re.MULTILINE)]
    if len(answered_in) != 1 + MORE:
        said = f"the daemon journalled {len(answered_in)} shows to {key}, of {1 + MORE} asked"
        sys.exit(walk.failed(f"{said}, with how long each was answered in"))
    # The daemon has an ask after its asker began it, and has let it go
    # before its asker reads the answer.
    for one, show in zip(answered_in, [first, *more], strict=True):
        if one > show.took:
            said = f"the daemon says it answered a show in {one} ms"
            sys.exit(walk.failed(f"{said} that its asker had answered in {show.took:.2f} ms"))
    if not walk.journalled:
        sys.exit(walk.failed("the window's journal, told to come here, said nothing here"))
    # After the shows are counted, since its journal line ends as theirs do.
    on_row = walk.says(drawn, key, process)
    walk.refuses(SHOWN)
    spread = f"{took[0]:.1f} ms at the least, {statistics.median(took):.1f} ms in the middle"
    drawing = f"{draws[0]:.1f} ms at the least, {statistics.median(draws):.1f} ms in the middle"
    return [
        f"over the minute before, the host had {busy:.2f} tasks ready to run for each processor",
        f"the daemon listed the window {listed - started:.1f} ms after it was started",
        f"the daemon listed it on the gate {on_gate - started:.1f} ms after it was started",
        f"the first show was answered {first.took:.1f} ms after it was asked, as {first.state}",
        f"its window's line said it came from outside {said_so - asked:.1f} ms after it was asked",
        f"the daemon listed it on the cell {on_cell - asked:.1f} ms after it was asked",
        f"the cell's screen was drawn, to its last words, {drew - asked:.1f} ms after it was asked",
        f"{MORE} shows more were each answered in {spread} and {took[-1]:.1f} ms at the most",
        f"each show's screen was drawn in {drawing} and {draws[-1]:.1f} ms at the most",
        f"a line to say was on its window's row {on_row:.1f} ms after it was asked",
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
    elif sys.argv[1] == "--leaves":
        leaves(sys.argv[2], sys.argv[3:])
    elif lacks := {name: "1" for name in A_SESSION_S if name not in os.environ}:
        # The walk is to be what a session's command is, by every name one
        # carries, on a builder too, which runs no session: what it starts
        # to ask a show is then proved clear of each. The daemon reads what
        # a process was started with, so the walk is one started with them.
        again = [sys.executable, *sys.argv]
        sys.exit(subprocess.run(again, env=os.environ | lacks, check=False).returncode)
    else:
        main()
