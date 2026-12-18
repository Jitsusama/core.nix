"""The account's whole shell on a nested niri, for checks that type into the launcher.

modules/quickshell/checks/helpers.nix's launcherOnNiri runs a file of tests
through pytest inside tests/lib/nested-niri.sh, in the build sandbox: the shell's
own QML on niri's real surfaces, typed at through wtype, in seconds rather than
a machine booted for it. wtype's keys reach the surface holding the keyboard,
the launcher's, but never niri's binds, so what a bind runs
is run instead, and nothing of a machine's is here: no battery, backlight,
system services or other programs, only the machine daemon over the sandbox's
own /proc when the check gives it as MACHINE, the programs daemon over the
entries here when it gives that as PROGRAMS, warp holding WARP's link when it
gives that as WARP, and the meaning daemon's stand-in when it gives that as
MEANING. A case needing any of those stays in the desktop's VM tests
(tests/desktop/); one that only types and reads the launcher comes here. The
helpers keep desktop_session.Desktop's names, so a case moves between the two
with few words changed: keys are pressed on the shell, since there's no machine.

Long because it's the one fixture every launcher-on-niri check shares, the
shell's start and the journal's reading among it, so a split would only send
each check to two files for the same start.
"""

from __future__ import annotations

import contextlib
import functools
import json
import os
import signal
import subprocess
import time
import warnings
from datetime import timedelta
from pathlib import Path
from typing import TYPE_CHECKING, Any, cast

import pytest

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator

Json = dict[str, Any]


class ShowingError(RuntimeError):
    """The launcher's showing call answered what threw in the shell, or nothing to read.

    Never an AssertionError, which the waits that press again or judge a miss catch as time
    running out and would press past, as tests/desktop/heard.py's reader says of its own. The
    wrappers that add what they saw catch it beside AssertionError and raise it again as itself.
    """


class LostKeyWarning(UserWarning):
    """A close pressed again an Escape the launcher never took, and went on.

    A warning, since pytest lists those under a run that passed, where what a passing case
    prints is thrown away: a close that only passed by pressing again says so in the check's
    log, with what niri held, so a run of greens can be told from a run of rescues.
    """


# How long the shell may take to start, and what a wait allows by default.
STARTING = timedelta(seconds=60)
WAITING = timedelta(seconds=30)
# How often what the launcher shows is asked again while a wait has heard nothing, and the
# pause between two keys typed, as the desktop test's keys are.
POLL = 0.05
# How long a launcher opened for something Joel didn't ask drops his keys, in seconds, from
# its opening by the wall clock (Prompt.qml's linkQuiet).
LINK_QUIET = 0.7
# How long an Escape has to show in the launcher before it's asked whether it took it, and
# pressed again if not. The keys can go a moment after the launcher read them as held: a
# closing's letting go reaches niri only with the card's next commit, so an opening straight
# after a close reads them from before (launcher/KeysHeld.js). Far longer than a key's way
# through a builder at its usual load. One only slower than this lands with its second, which
# at rest in normal does nothing and under an ask steps out of it (Launcher.qml's onRested),
# a step the close was about to take by :q anyway.
LOST_AFTER = timedelta(seconds=5)
KEY_PACE_MS = 50
# Far enough to take the pointer to the screen's top left corner from anywhere on it.
TO_THE_CORNER = -10000
# The modes the launcher's line types in: the find, and insert while a row asks for words.
TYPING = ("find", "insert")
# How many of the rows it made last a place names by key (Provider.qml's tallyKept).
LATELY_KEPT = 16
# How long a place makes no row before an opening's work is taken as done: many frames.
SETTLED = 0.5
# What the shell warns of at each try of a socket nothing serves: a case that runs no daemon
# filled forty of its log's last sixty lines with it, so its end said little of the launcher.
UNSERVED = "QLocalSocket::ServerNotFoundError"

# How long wtype waits on sway's display before its key, in milliseconds, for niri to have
# taken the keyboard sway's seat gained with it.
SEAT_SETTLES_MS = 500

# QEMU's names for the keys the desktop's tests press, as wtype's arguments.
KEYS = {
    "ret": ["-k", "Return"],
    "esc": ["-k", "Escape"],
    "tab": ["-k", "Tab"],
    "spc": ["-k", "space"],
    "backspace": ["-k", "BackSpace"],
    "left": ["-k", "Left"],
    "right": ["-k", "Right"],
    "up": ["-k", "Up"],
    "down": ["-k", "Down"],
    "ctrl-left": ["-M", "ctrl", "-k", "Left", "-m", "ctrl"],
    "ctrl-i": ["-M", "ctrl", "-k", "i", "-m", "ctrl"],
    "ctrl-o": ["-M", "ctrl", "-k", "o", "-m", "ctrl"],
    "ctrl-r": ["-M", "ctrl", "-k", "r", "-m", "ctrl"],
    "ctrl-t": ["-M", "ctrl", "-k", "t", "-m", "ctrl"],
    "ctrl-u": ["-M", "ctrl", "-k", "u", "-m", "ctrl"],
    "ctrl-y": ["-M", "ctrl", "-k", "y", "-m", "ctrl"],
    "ctrl-bracketright": ["-M", "ctrl", "-k", "bracketright", "-m", "ctrl"],
}


class Shell:
    """The account's shell, started on the nested niri, and what a test does with it."""

    def __init__(self, folder: Path, logs: Path) -> None:
        """Hold the shell's folder and the folder its log goes in."""
        self.folder = folder
        self.log = logs / "shell.log"
        self.process: subprocess.Popen[bytes] | None = None
        # Where the log stood as the shell last started, so a wait for what it says once a
        # start is done reads that start's alone, past a restart.
        self.launched = 0
        # What the shell said of the bound it made a place by as it started, before any case
        # asked it for another (launch).
        self.making_shipped = ""
        self.daemons: dict[str, subprocess.Popen[bytes]] = {}

    def start(self) -> None:
        """Start the shell, and wait until its launcher answers, closed."""
        # Machine's answers come from the machine daemon, over the sandbox's own /proc, on the
        # socket the account's systemd would hold for it, saying its rows in the words the check
        # gives as MACHINE_WORDS.
        if "MACHINE" in os.environ:
            self.machine()
        # The windows come from the windows daemon, hearing this niri as the account's does, and
        # the screens' rows with them, in the words the check gives as WINDOWS_WORDS.
        if "WINDOWS" in os.environ:
            self.windows_daemon()
        # Programs' rows come from the programs daemon, over the desktop entries this niri's
        # environment names, given the lists the check gives as PROGRAMS_SOURCES.
        if "PROGRAMS" in os.environ:
            self.daemon("programs", os.environ["PROGRAMS"], os.environ["PROGRAMS_SOURCES"])
        # For You's looks come from the to-do daemon, watching the folder the harness writes them
        # in and settling each as Joel acts on it, as the account's does.
        if "TO_DO" in os.environ:
            self.to_do()
        # WARP's link comes from warp, asking the check's stand-in warp-cli.
        if "WARP" in os.environ:
            self.daemon("warp", os.environ["WARP"])
        # The home network comes from the eero daemon's stand-in, on the socket the daemon keeps,
        # holding the contract's three-node network and the rows the daemon serves of it
        # (tests/desktop/stand-ins/stand-in-eero.py).
        if "EERO" in os.environ:
            socket = Path(os.environ["XDG_RUNTIME_DIR"]) / "eero" / "socket"
            given = [os.environ["EERO_NETWORK"], os.environ["EERO_ROWS"]]
            self.daemon("eero", os.environ["EERO"], *given, socket=socket)
        # Meanings come from the meaning daemon's stand-in, given what a test writes that each
        # text means in meaning-means.json, since no model loads here
        # (tests/desktop/stand-ins/stand-in-meaning.py).
        if "MEANING" in os.environ:
            means = Path(os.environ["XDG_RUNTIME_DIR"]) / "meaning-means.json"
            self.daemon("meaning", os.environ["MEANING"], str(means))
        # The clipboard's history, the store's own when the check gives it as CLIPBOARD, run as
        # its unit runs it, so the launcher's copies and pastes go through it, its rows said in
        # the launcher's words the check gives as CLIPBOARD_WORDS, and Emoji's rows served from
        # the list it gives as CLIPBOARD_EMOJI, where it gives one.
        if "CLIPBOARD" in os.environ:
            self.history("wb")
        self.launch("wb")

    def history(self, mode: str) -> None:
        """Start the clipboard's history on its socket, its log written anew or gone on with.

        A socket left by one that was killed is taken away first, as its unit's socket is made
        anew, so one started again binds it (`history_lost`). Where the check gives
        CLIPBOARD_FILES, a name, its copies are kept as files in the runtime folder under
        that name, as its unit keeps them, so one started again takes them up.
        """
        socket = Path(os.environ["XDG_RUNTIME_DIR"]) / "clipboard-history.sock"
        socket.unlink(missing_ok=True)
        emoji = os.environ.get("CLIPBOARD_EMOJI")
        files = os.environ.get("CLIPBOARD_FILES")
        kept = str(Path(os.environ["XDG_RUNTIME_DIR"]) / files) if files else ""
        with (self.log.parent / "clipboard-history.log").open(mode) as log:
            self.daemons["clipboard-history"] = subprocess.Popen(
                [
                    os.environ["CLIPBOARD"],
                    "--socket",
                    str(socket),
                    "--vocabulary",
                    os.environ["CLIPBOARD_WORDS"],
                    *(["--emoji", emoji] if emoji else []),
                    *(["--files", kept] if kept else []),
                ],
                stdout=log,
                stderr=subprocess.STDOUT,
            )

    def restart(self, while_down: Callable[[], None] | None = None) -> None:
        """End the shell alone and start it again, as a switch restarts its unit.

        Its daemons go on running, as their own units do through a switch that leaves them be,
        and its log goes on where it was, so a mark made before still reads what came after.
        `while_down` runs once it has ended, before it starts, to change what it reads as it
        starts with no write of its own racing it.
        """
        assert self.process is not None, "the shell was never started"
        self.process.terminate()
        self.process.wait(timeout=10)
        if while_down is not None:
            while_down()
        self.launch("ab")
        # smithay keeps one keymap active for the seat and sends a virtual keyboard's only when
        # it differs from that one, while a keyboard made since is given the seat's own: the
        # restarted shell would read wtype's next word, if it's the last one typed, by the
        # seat's keymap, "agents" as "123456". A key of another keymap first makes the word's
        # keymap new again, as a key Joel presses does on his keyboard. F24 does nothing here.
        subprocess.run(["wtype", "-k", "F24"], check=True)

    def unshared(self) -> None:
        """Wait until the shell knows nothing sees the screen, which it can't till niri says.

        Until then the first chord opens home, and a kept place it doesn't list afresh, whole, and
        each after it draws what that one kept (Wanted.js's opensKept and keptPlaceListed), so a
        case timing a kept chord waits for this first, after
        each start; a restart doesn't, since some cases act before the shell has made its spots.
        The log's tail says why copies hide, a cast seen or niri yet to say.
        """
        assert "shared" in self.showing(), "the launcher doesn't say whether the screen's shared"
        deadline = time.monotonic() + STARTING.total_seconds()
        while self.showing().get("shared") is not False:
            assert time.monotonic() < deadline, f"the screen never read unshared:\n{self.tail()}"
            time.sleep(POLL * 2)

    def launch(self, mode: str) -> None:
        """Start the shell alone, its log opened in this mode, and wait until it answers, closed."""
        # What a lab gives the shell besides, as QS_GIVEN: `--debug 3768` opens it to Qt's
        # profiler (modules/quickshell/tests/launcher-keys-lab-on-niri.py).
        given = os.environ.get("QS_GIVEN", "").split()
        with self.log.open(mode) as log:
            self.launched = self.log.stat().st_size
            process = subprocess.Popen(
                ["qs", "-p", str(self.folder), *given],
                stdout=log,
                stderr=subprocess.STDOUT,
            )
        self.process = process
        deadline = time.monotonic() + STARTING.total_seconds()
        status: int | None = None
        said = ""
        while time.monotonic() < deadline:
            # A shell that exited never answers, so its log is said at once rather than after
            # the whole of STARTING.
            if process.poll() is not None:
                exited = f"the shell exited {process.returncode} before it answered closed"
                failed = f"{exited}:\n{self.tail()}"
                raise AssertionError(failed)
            status, said = self.execute(self.ipc("showing"))
            # An answer that came empty, says what threw or says nothing of open, as one may while
            # the shell's objects still load, isn't yet one: the wait goes on, and fails saying
            # it, how the call last exited and the log.
            with contextlib.suppress(ValueError):
                shown = json.loads(said) if status == 0 else None
                if isinstance(shown, dict) and "threw" not in shown and shown.get("open") is False:
                    # A place still being made as it opens is bounded by a time (Steady.js's
                    # making), which no case may hang on: it's off for every case but the one
                    # that holds it, which sets the bound far out. What the shell went by
                    # until now is kept, for that case to hold it ships switched on.
                    self.making_shipped = self.as_account(self.ipc("makingWithin", "0")).strip()
                    return
            time.sleep(POLL * 2)
        last = f"last exiting {status} and saying {said!r}"
        failed = f"the shell never answered closed, {last}:\n{self.tail()}"
        raise AssertionError(failed)

    def daemon(self, name: str, program: str, *given: str, socket: Path | None = None) -> None:
        """Start a daemon on the socket the account's systemd would hold for it, its log beside.

        One that keeps a socket of its own, as eero's does, is given it.
        """
        daemons = Path(os.environ["XDG_RUNTIME_DIR"]) / "daemons"
        daemons.mkdir(mode=0o700, exist_ok=True)
        socket = socket or daemons / f"{name}.sock"
        # Appended to, so one started again after a case stood in keeps what it said before.
        with (self.log.parent / f"{name}.log").open("ab") as log:
            self.daemons[name] = subprocess.Popen(
                [program, str(socket), *given],
                stdout=log,
                stderr=subprocess.STDOUT,
            )

    def to_do(self) -> None:
        """Start the to-do daemon the check gives as TO_DO, over the looks folder, with no to-do.

        The folder is made first, since a case writes its looks there once the shell is up. It
        serves what a receptors' folder keeps too (`receptors`), as the account's does, which
        holds nothing until a case writes an items file there.
        """
        state = Path(os.environ.get("XDG_STATE_HOME") or Path.home() / ".local/state")
        looks = state / "pi/agentic-harness.pi/looks"
        looks.mkdir(parents=True, exist_ok=True)
        own = self.log.parent / "to-do"
        (own / "waiting").mkdir(parents=True, exist_ok=True)
        daemons = Path(os.environ["XDG_RUNTIME_DIR"]) / "daemons"
        daemons.mkdir(mode=0o700, exist_ok=True)
        given = [own / "waiting", own / "verdicts.json", own / "signins", own / "core.git"]
        with (self.log.parent / "to-do.log").open("ab") as log:
            self.daemons["to-do"] = subprocess.Popen(
                [
                    os.environ["TO_DO"],
                    *map(str, given),
                    "--follower",
                    "none",
                    "--systemctl",
                    "none",
                    "--socket",
                    str(daemons / "to-do.sock"),
                    "--looks",
                    str(looks),
                    "--settled",
                    str(own / "settled.json"),
                    "--caught",
                    str(self.receptors()),
                ],
                stdout=log,
                stderr=subprocess.STDOUT,
            )

    def receptors(self) -> Path:
        """Give the receptors' folder the to-do daemon serves what was caught from, made."""
        folder = self.log.parent / "to-do" / "receptors"
        folder.mkdir(parents=True, exist_ok=True)
        return folder

    def machine(self) -> None:
        """Start the machine daemon the check gives as MACHINE, in MACHINE_WORDS' words."""
        words = os.environ.get("MACHINE_WORDS")
        self.daemon("machine", os.environ["MACHINE"], *(["--words", words] if words else []))

    def windows_daemon(self) -> None:
        """Start the windows daemon the check gives as WINDOWS, in WINDOWS_WORDS' words."""
        words = os.environ.get("WINDOWS_WORDS")
        self.daemon("windows", os.environ["WINDOWS"], *(["--words", words] if words else []))

    def daemon_stopped(self, name: str, socket: Path | None = None) -> None:
        """Stop the daemon started as `name`, so a case may stand in on its socket.

        One that keeps a socket of its own, as spend-watch does, is given it.
        """
        process = self.daemons.pop(name, None)
        if process is not None:
            process.terminate()
            process.wait(timeout=10)
        socket = socket or Path(os.environ["XDG_RUNTIME_DIR"]) / "daemons" / f"{name}.sock"
        socket.unlink(missing_ok=True)

    def stop(self) -> None:
        """End the shell, and fail saying which never ended and what the shell last logged.

        One still running after 10 s is killed, and the rest are still ended, so a slow end
        neither leaves processes behind it nor fails with no word of why.
        """
        lingered: list[str] = []
        for process in (self.process, *self.daemons.values()):
            if process is None:
                continue
            process.terminate()
            try:
                process.wait(timeout=10)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait()
                lingered.append(str(process.args))
        assert not lingered, f"still running 10 s after asked to end: {lingered}\n{self.tail()}"

    def tail(self) -> str:
        """Give the end of the shell's log, to say why a wait failed.

        Its warnings of a socket nothing serves (UNSERVED) are counted, not listed.
        """
        lines = self.log.read_text(errors="replace").splitlines()
        said = [line for line in lines if UNSERVED not in line]
        unserved = f"and {len(lines) - len(said)} warnings of a socket nothing serves"
        return "\n".join([*said[-60:], unserved])

    def ipc(self, *words: str) -> str:
        """Give the command that calls the launcher's IPC with these words."""
        return " ".join(["qs", "-p", str(self.folder), "ipc", "call", "launcher", *words])

    def execute(self, command: str) -> tuple[int, str]:
        """Run a command in the nested session, and give how it exited and what it printed."""
        done = subprocess.run(
            ["bash", "-c", command],
            capture_output=True,
            text=True,
            check=False,
        )
        return done.returncode, done.stdout

    def as_account(self, command: str) -> str:
        """Run a command in the nested session, failing as it fails, and give what it printed."""
        status, said = self.execute(command)
        assert status == 0, f"{command!r} exited {status}: {said}"
        return said

    def click(self, x: int, y: int) -> None:
        """Click the left button at a point on the screen, through a virtual pointer (WLRCTL).

        It's taken to the top left corner first, so the point is the same from wherever the
        last click left it.
        """
        wlrctl = os.environ["WLRCTL"]
        self.as_account(f"{wlrctl} pointer move {TO_THE_CORNER} {TO_THE_CORNER}")
        self.as_account(f"{wlrctl} pointer move {x} {y}")
        self.as_account(f"{wlrctl} pointer click left")

    def showing(self) -> Json:
        """Give what the launcher shows, from its showing call, failing as a read that threw.

        A read that throws in the shell answers what threw (launcher/Held.js's answered) at exit
        0, an answer once came empty (vm-desktop-looks, 2026-11-22), and a call the shell never
        took exits other than 0. Each fails as ShowingError naming it, which no wait presses
        past and the wrappers that add what they saw carry, rather than as a missing field's
        KeyError, a bare JSON error or the AssertionError a failed command gives.
        """
        status, said = self.execute(self.ipc("showing"))
        if status != 0:
            message = f"the launcher's showing exited {status}: {said!r}"
            raise ShowingError(message)
        if not said.strip():
            message = "the launcher's showing answered nothing"
            raise ShowingError(message)
        try:
            shown = cast("Json", json.loads(said))
        except ValueError as unread:
            message = f"the launcher's showing answered {said!r}, not what it shows"
            raise ShowingError(message) from unread
        if "threw" in shown:
            message = f"the launcher's showing threw: {shown['threw']}"
            raise ShowingError(message)
        return shown

    def made(self) -> Json:
        """Give what each place has made since the shell started (Provider.qml's tally)."""
        return cast("Json", json.loads(self.as_account(self.ipc("made"))))

    def searching(self, place: str) -> str:
        """Say how the place's search of its daemon stands (ReadyRows.qml's searchState)."""
        return self.as_account(self.ipc("searching", place))

    def rows_made(self, place: str) -> int:
        """Give how many rows the place has made since the shell started."""
        return int(self.made()["rows"][place])

    def made_lately(self, place: str) -> str:
        """Say the last rows the place made, each marked shut or walked as the launcher was."""
        return ", ".join(self.made()["lately"][place]) or "none"

    def made_since(self, place: str, before: int) -> list[str]:
        """Give the keys of the rows the place made after it had made `before`, oldest first.

        Each whole, spaces and all, as an emoji's name holds them: only the marks Provider.qml
        writes after it, shut and then walked, are taken off.
        """
        rows = self.rows_made_since(place, before)
        return [row.removesuffix(" walked").removesuffix(" shut") for row in rows]

    def rows_made_since(self, place: str, before: int) -> list[str]:
        """Give the rows the place made after it had made `before`, whole, marked shut or walked."""
        made = self.made()
        count = int(made["rows"][place]) - before
        lately = made["lately"][place]
        assert count <= LATELY_KEPT, f"{place} made {count} rows: {', '.join(lately)}"
        return list(lately[-count:]) if count else []

    def made_settled(self, place: str) -> None:
        """Wait until the place has made no row for a while, the opening's work done."""
        deadline = time.monotonic() + 10
        made, still_since = self.rows_made(place), time.monotonic()
        while time.monotonic() - still_since < SETTLED:
            assert time.monotonic() < deadline, f"{place} never stopped making rows"
            time.sleep(0.1)
            now = self.rows_made(place)
            if now != made:
                made, still_since = now, time.monotonic()

    def mark(self) -> int:
        """Mark how far the shell's log has reached."""
        return self.log.stat().st_size

    def said_since(self, mark: int) -> tuple[list[str], int]:
        """Give each report the shell has made since the mark, and the mark they end at.

        A report is a line ending report[what] (modules/quickshell/Report.qml); a line still
        being written is left for the next read.
        """
        with self.log.open("rb") as log:
            log.seek(mark)
            written = log.read()
        whole = written[: written.rfind(b"\n") + 1]
        reports = []
        for line in whole.decode(errors="replace").splitlines():
            start = line.find("report[")
            if start >= 0 and line.endswith("]"):
                reports.append(line[start + len("report[") : -1])
        return reports, mark + len(whole)

    def reported(
        self,
        prefix: str,
        test: Callable[[str], object],
        since: int,
        timeout: timedelta = WAITING,
    ) -> None:
        """Wait until a report made after the mark starts with the prefix and passes the test."""
        deadline = time.monotonic() + timeout.total_seconds()
        while time.monotonic() < deadline:
            reports, since = self.said_since(since)
            if any(said.startswith(prefix) and test(said[len(prefix) :]) for said in reports):
                return
            time.sleep(POLL)
        failed = f"the shell never reported {prefix!r} as wanted:\n{self.tail()}"
        raise AssertionError(failed)

    def reported_after(
        self,
        first: str,
        prefix: str,
        test: Callable[[str], object],
        since: int,
        timeout: timedelta = WAITING,
    ) -> list[str]:
        """Wait, once the shell reports `first`, for a report passing the test, and give each since.

        The mark is taken before what makes the shell report `first`, and what follows it is
        read from the log, so a report made soon after can't fall behind a mark taken only
        once `first` was read: a held test process then waited for one already made. Given
        are the reports from `first` to the one that passed, that one last.
        """
        deadline = time.monotonic() + timeout.total_seconds()
        while time.monotonic() < deadline:
            reports = self.said_since(since)[0]
            after = reports[reports.index(first) + 1 :] if first in reports else []
            for at, said in enumerate(after):
                if said.startswith(prefix) and test(said[len(prefix) :]):
                    return after[: at + 1]
            time.sleep(POLL)
        came = first in self.said_since(since)[0]
        missed = f"{prefix!r} as wanted after {first!r}" if came else f"{first!r} at all"
        failed = f"the shell never reported {missed}:\n{self.tail()}"
        raise AssertionError(failed)

    @contextlib.contextmanager
    def told(self, what: str, timeout: timedelta = WAITING) -> Iterator[None]:
        """Wait, after what's done inside it, for the shell to report exactly this."""
        since = self.mark()
        yield
        self.reported(what, lambda rest: rest == "", since, timeout)

    @contextlib.contextmanager
    def frozen(self) -> Iterator[None]:
        """Hold the shell stopped while what's done inside it runs, then let it go on.

        What niri sends it meanwhile waits in its socket, so it's all heard in one turn of its
        loop as it goes on, as the desktop test's frozen unit is.
        """
        assert self.process is not None, "the shell isn't started"
        self.process.send_signal(signal.SIGSTOP)
        try:
            yield
        finally:
            self.process.send_signal(signal.SIGCONT)

    def launcher_until(self, test: Callable[[Json], object], timeout: timedelta = WAITING) -> None:
        """Wait until what the launcher shows passes the test.

        Each change the launcher reports is tested as it comes, so a state it passes through is
        seen, and it's asked again now and then besides. One that never comes says the shell's
        last lines, as the waits on its reports do: a red said only what the card last showed, and
        why it showed that was found by a second run made to print them.
        """
        since = self.mark()
        deadline = time.monotonic() + timeout.total_seconds()
        shown = self.showing()
        while not test(shown):
            if time.monotonic() >= deadline:
                failed = f"the launcher never showed what's wanted: {shown}\n{self.tail()}"
                raise AssertionError(failed)
            reports, since = self.said_since(since)
            for said in reports:
                if said.startswith("showing ") and test(json.loads(said[len("showing ") :])):
                    return
            time.sleep(POLL)
            shown = self.showing()

    def send_key(self, key: str) -> None:
        """Press a key by QEMU's name for it, as the desktop's tests do; a letter is itself."""
        self.as_account(" ".join(["wtype", *KEYS.get(key, ["-k", key])]))

    def press_as_him(self, key: str) -> None:
        """Press a key as Joel's own keyboard does, for what must hear that he typed.

        niri takes a key typed on its own display as a program's, which keeps the seat awake
        and wakes nobody (programs-wake-no-idle-seat.patch), so the shell never hears it once
        the seat is idle. This one is typed on the display of the sway niri is nested in,
        whose window niri is, and reaches niri as its own keyboard's.

        sway's seat has a keyboard only while wtype is there, and niri asks for it once sway
        says so, so wtype waits before the key for niri to have it: pressed at once, the key
        went to nobody and a cat asleep stayed so (2026-12-18).
        """
        under = os.environ["NESTED_UNDER"]
        pressed = " ".join(["wtype", "-s", str(SEAT_SETTLES_MS), *KEYS.get(key, ["-k", key])])
        self.as_account(f"WAYLAND_DISPLAY={under} {pressed}")

    def send_chars(self, text: str) -> None:
        """Type the text, a key at a time, at the desktop test's pace."""
        subprocess.run(["wtype", "-d", str(KEY_PACE_MS), "--", text], check=True)

    def take_notices(self) -> None:
        """Open the notices in the launcher, by what Super+N runs, as wtype never reaches it."""
        self.as_account(os.environ["TAKE_NOTICES"])

    def notices_gone(self, timeout: timedelta = WAITING) -> None:
        """Wait until the arrival line shows nothing, its layer kept mapped off the screen."""
        shows = f"qs -p {self.folder} ipc call notices shows"
        deadline = time.monotonic() + timeout.total_seconds()
        while time.monotonic() < deadline:
            status, said = self.execute(shows)
            if status == 0 and not said.strip():
                return
            time.sleep(POLL)
        failed = f"the notices never went:\n{self.tail()}"
        raise AssertionError(failed)

    def launcher_ready(self) -> None:
        """Wait until the launcher is open, holds the keys and has found what its fill left.

        A kept opening's fill joins and searches a frame after it (Launcher.qml's fillFound), so
        a row or a count read before then is the kept card's.
        """
        self.until_or_niri_says(
            lambda shown: shown["open"] and shown["keys"] and not shown["finding"]
        )

    def with_niris_side(self, said: object) -> str:
        """Add to a failure what niri holds of each layer and which window it has focused.

        Whether the launcher's ask for the keys reached niri, or another surface or a window
        has them, which the launcher's own word for the keys can't tell: it's the card's, and
        can stand from the opening before (launcher/KeysHeld.js).
        """
        _, layers = self.execute("niri msg layers")
        _, window = self.execute("niri msg focused-window")
        return f"{said}\nniri's layers:\n{layers}\nniri's focused window:\n{window}"

    def until_or_niri_says(self, test: Callable[[Json], object]) -> None:
        """Wait on what the launcher shows where a miss may be the keys', saying niri's side.

        Once in a loaded run it stood open without them for the whole wait (2026-11-11), and a
        key sent to one that hasn't them moves nothing, so a failure says what niri holds.
        """
        try:
            self.launcher_until(test)
        except (AssertionError, ShowingError) as failed:
            message = self.with_niris_side(failed)
            raise type(failed)(message) from failed

    def launcher_closed(self) -> None:
        """Wait until the launcher has closed."""
        self.launcher_until(lambda shown: not shown["open"], timedelta(seconds=10))

    def launcher_left_closed(self) -> None:
        """Close the launcher if a test left it open, so the next test starts as every test does.

        While its card is still opening the launcher doesn't yet say it's open, so the opening is
        waited out first. One that never ends is unopened by a toggle, and then closed if it had
        already opened, as the launcher's own shut does; the wait's failure is still said. This
        was margin-cat-on-niri-test.py's alone, so a case anywhere else that failed mid-opening
        left the launcher to open for the next (core.nix#7026's round, 2026-11-27). A launcher
        neither opening nor open, as nearly every case leaves it, is read once.
        """
        shown = self.showing()
        if not (shown["opening"] or shown["open"]):
            return
        try:
            self.launcher_until(lambda shown: not shown["opening"])
        finally:
            try:
                if self.showing()["opening"]:
                    print("the launcher was left opening, so it's unopened for the next test")
                    self.as_account(self.ipc("toggle"))
                    self.launcher_until(lambda shown: not shown["opening"], timedelta(seconds=10))
            finally:
                if self.showing()["open"]:
                    print("the launcher was left open, so it's closed for the next test")
                    self.as_account(self.ipc("toggle"))
                    self.launcher_closed()

    def normal(self) -> None:
        """Put the launcher's line in normal mode, by Escape from the find, and wait for it."""
        if self.showing()["mode"] == "normal":
            return
        self.send_key("esc")
        self.launcher_until(lambda shown: shown["mode"] == "normal")

    def on_find(self) -> None:
        """Put the launcher's line back to typing, by A, at the end of what's typed.

        It types on the find, or in insert while a row asks for words, as a password.
        """
        if self.showing()["mode"] in TYPING:
            return
        self.send_chars("A")
        self.launcher_until(lambda shown: shown["mode"] in TYPING)

    def shut_or_keyed(self) -> Json:
        """Give what the launcher shows once it's shut, or open and holding the keys.

        One still opening says it isn't open yet, and isn't shut either, so it's waited out:
        read as shut, a close would leave it to open over the next case. Only what it's asked
        now is judged, never what it reported on the way as launcher_until does, since this
        is how it stands, not something it passes through. What's given is the read that
        passed, since one made after it may already differ, and a launcher already holding
        the keys costs no read more than it did, which a close inside a link's quiet can't
        spare (agents-on-niri-test.py's LINK_TRIES). One that never gets the keys fails here
        saying what niri holds, with no key sent.
        """
        deadline = time.monotonic() + WAITING.total_seconds()
        while True:
            shown = self.showing()
            if shown["keys"] or not (shown["open"] or shown["opening"]):
                return shown
            if time.monotonic() >= deadline:
                message = f"the launcher neither shut nor got the keys: {shown}"
                raise AssertionError(self.with_niris_side(message))
            time.sleep(POLL)

    def close_launcher(self) -> int:
        """Press Escape until normal is at rest, then close the launcher by :q, as Joel does.

        Escape gives normal from the find, lets the key list go if it's shown, and cancels a
        count or a key begun, but never closes (Joel, 2026-11-05: "fuck escape quitting"), so
        :q does, from any depth.

        A launcher opened to say something Joel didn't ask for, as a Go To's why it couldn't
        go (Launcher.qml's toldHere), drops every key for its first LINK_QUIET, so a key it
        dropped is counted as an answer and sent again once that's over, never left to wait on
        a move it can't make. Such a launcher opens on the find, so the first key is always
        Escape, and :q follows only an Escape it took, past the quiet: a :q never lands inside
        one while links open on the find or in insert (#7157's first round, 3 and 17). It says
        how many it sent again, since closing lets the quiet's count go and nothing after the
        close can read it.

        A launcher says it's open before niri has given it the keys: of 83 closes after a link,
        44 read it open without them (2026-12-05). A key pressed then goes to whatever held
        them, so nothing here moves and the wait after it runs out. So each key waits until
        the launcher holds them (shut_or_keyed), and is judged by that same read.

        An Escape can be lost even so, where the keys it read were the last opening's
        (LOST_AFTER): the net's failures of a link's close at ef1e02f5, 9d111d0d and d0285794
        each ended 30 s on, the card up on the find and reading the keys as held, with nothing
        moved or dropped. So an Escape the launcher says it never took is pressed again, with
        a LostKeyWarning saying what niri held then, and the failure of a launcher that never
        closes counts those. One it took that moved nothing isn't, as in the drawer's keys,
        where Escape does nothing and another would do no more: that waits as it always did.
        Nor is :q, which typed twice would type into whatever the first left open. Each
        failure says what niri holds, since the launcher's own word for the keys can't.
        """

        def where(shown: Json) -> tuple[object, ...]:
            return (
                shown["open"],
                shown["mode"],
                len(shown["held"]),
                shown.get("listing"),
                shown.get("command") is not None,
                shown["operator"] or shown["counted"] or shown["begun"],
                shown["quietDropped"],
            )

        def moved(was: tuple[object, ...], shown: Json) -> bool:
            return where(shown) != was

        again = 0
        lost = 0
        for _ in range(12):
            before = self.shut_or_keyed()
            was = where(before)
            if not was[0]:
                return again
            _, mode, _, listing, commanding, pending, dropped = was
            if mode == "normal" and not (listing or commanding or pending):
                self.send_chars(":q")
                self.send_key("ret")
                self.until_or_niri_says(functools.partial(moved, was))
            else:
                self.send_key("esc")
                try:
                    self.launcher_until(functools.partial(moved, was), LOST_AFTER)
                except AssertionError:
                    after = self.showing()
                    if after["taken"] == before["taken"] and not moved(was, after):
                        lost += 1
                        message = "an Escape the launcher never took is pressed again"
                        warnings.warn(self.with_niris_side(message), LostKeyWarning, stacklevel=2)
                        continue
                    # Taken, so what it does is the launcher's: the wait every key gets.
                    self.until_or_niri_says(functools.partial(moved, was))
            # Closing lets the count go to 0, so only a launcher still open says a drop.
            now = self.showing()
            if now["open"] and now["quietDropped"] != dropped:
                again += 1
                time.sleep(LINK_QUIET)
        still = self.showing()
        message = f"the launcher was still open after 12 keys, {lost} it never took: {still}"
        raise AssertionError(self.with_niris_side(message))

    def type_in(self, text: str, selecting: str = "") -> None:
        """Type into the launcher, and wait until it holds every letter, Return's row settled.

        In normal mode it goes back to typing first, at the end of what's typed.
        """
        self.on_find()
        self.send_chars(text)

        def holds(shown: Json) -> object:
            row = shown["selected"]
            name = row["name"].lower() if row else ""
            settled = row is None or row["settled"]
            return shown["typed"].endswith(text) and settled and selecting.lower() in name

        self.launcher_until(holds)

    def answer(self, typed: str) -> None:
        """Open the launcher, once it's closed, and ask it what's typed."""
        self.launcher_until(lambda shown: not shown["open"])
        self.as_account(self.ipc("toggle"))
        self.launcher_ready()
        self.type_in(typed)

    def step_in(self, key: str = "ret") -> None:
        """Press a key that steps into the selected row, and wait until the launcher holds it.

        Return goes in, from the find or normal alike.
        """
        before = len(self.showing()["held"])
        self.send_key(key)
        self.launcher_until(lambda shown: len(shown["held"]) > before)

    def down_to(self, name: str) -> None:
        """Move the selection to the row named, and wait until it's there."""
        shown = self.showing()
        rows = shown["rows"]
        selected = (shown["selected"] or {}).get("name")
        steps = rows.index(name) - (rows.index(selected) if selected in rows else 0)
        for _ in range(abs(steps)):
            self.send_key("down" if steps > 0 else "up")
        self.launcher_until(lambda shown: (shown["selected"] or {}).get("name") == name)

    def windows(self) -> list[Json]:
        """Give every window niri lists."""
        return cast("list[Json]", json.loads(self.as_account("niri msg --json windows")))

    def opened(self, title: str, app: str = "", running: str = "sleep 3600") -> Json:
        """Open a window with this title, as this app's if one's named, running this.

        It's given once niri lists it. It's foot's, which draws without a GPU, where the
        desktop's machine opens a kitty.
        """
        carrying = f"--app-id '{app}' " if app else ""
        self.as_account(f"niri msg action spawn -- foot {carrying}--title '{title}' {running}")
        deadline = time.monotonic() + STARTING.total_seconds()
        while time.monotonic() < deadline:
            titled = [window for window in self.windows() if window["title"] == title]
            if titled:
                return titled[0]
            time.sleep(POLL * 2)
        failed = f"no window titled {title!r} opened"
        raise AssertionError(failed)

    def close(self, window: Json) -> None:
        """Close a window niri listed."""
        self.as_account(f"niri msg action close-window --id {window['id']}")

    def copied(self) -> str:
        """Give what the clipboard holds, and nothing while it holds nothing."""
        # wl-paste says "Nothing is copied" and exits 1 the moment before a
        # copy lands, so a wait for the copy reads that as not yet rather
        # than failing on it (2026-11-09, Passwords' copy on a busy builder).
        # Any other failure is the clipboard's own, and fails.
        done = subprocess.run(
            ["wl-paste", "--no-newline"],
            capture_output=True,
            text=True,
            check=False,
        )
        if done.returncode == 0:
            return done.stdout
        assert "Nothing is copied" in done.stderr, f"wl-paste failed: {done.stderr}"
        return ""

    def held_still(self, span: float = 0.5, timeout: timedelta = timedelta(seconds=10)) -> bool:
        """Say whether the launcher's layout holds still for half a second before the time is up.

        There's no screen to compare here, so what's compared is where it lays out each word.
        """
        deadline = time.monotonic() + timeout.total_seconds()
        last, since = "", time.monotonic()
        while time.monotonic() < deadline:
            now = self.as_account(self.ipc("laidOut"))
            if now != last:
                last, since = now, time.monotonic()
            elif time.monotonic() - since >= span:
                return True
            time.sleep(POLL)
        return False

    def frames(self) -> int:
        """Give how many frames the launcher has drawn since the shell started."""
        return int(self.as_account(self.ipc("frames")))

    def drawn_held_still(self) -> int:
        """Count the frames the open launcher draws in three seconds left still.

        What the last key moved draws first, its glide and a drawer it opened, so the count
        begins once a second passes with no frame, or after ten. A launcher that keeps drawing,
        as a blinking caret would, never settles, and is counted anyway: Joel's caret blinks
        for 15 s after a key, as his kitty's does, so the check holds it steady
        (jitsusama.quickshell.caret.fade). The foot's clock may
        turn its minute in the three seconds, once.
        """
        began = self.frames()
        settling = time.monotonic() + 10
        while time.monotonic() < settling:
            time.sleep(1)
            settled, began = began, self.frames()
            if began == settled:
                break
        time.sleep(3)
        return self.frames() - began


# How long the rows weighed must hold still before a count of them is read.
WEIGHED_STILL = 1.0
# How long no key is said presented before every key pressed counts as shown: a key's frame
# comes within a few, and its record a moment after.
PRESENTED_STILL = timedelta(milliseconds=500)


def keys_presented_settled(shell: Shell) -> list[Json]:
    """Give the keys the launcher said presented, once no more have come for PRESENTED_STILL."""
    deadline = time.monotonic() + WAITING.total_seconds()
    presented = json.loads(shell.as_account(shell.ipc("keysPresented")))
    still = time.monotonic()
    while time.monotonic() - still < PRESENTED_STILL.total_seconds():
        assert time.monotonic() < deadline, f"keys kept being presented: {presented}"
        time.sleep(POLL)
        now = json.loads(shell.as_account(shell.ipc("keysPresented")))
        if len(now) != len(presented):
            presented, still = now, time.monotonic()
    return cast("list[Json]", presented)


def weighed_held_still(shell: Shell, timeout: float = 10.0) -> int:
    """Give how many rows the launcher has weighed, once that holds still for WEIGHED_STILL."""
    deadline = time.monotonic() + timeout
    last: int = shell.showing()["weighed"]
    since = time.monotonic()
    while time.monotonic() - since < WEIGHED_STILL:
        assert time.monotonic() < deadline, f"the rows weighed never held still: {last}"
        time.sleep(0.1)
        now = shell.showing()["weighed"]
        if now != last:
            last, since = now, time.monotonic()
    return last


def searched(shell: Shell) -> int:
    """Give how many searches of what's typed the launcher has run."""
    return int(shell.as_account(shell.ipc("searched")).strip())


# What the shell says once it has warmed every source and kept home and each chord's place
# (Launcher.qml's warmNext), what it says once it has then drawn those places ahead or found
# it can't (placesAheadEnd), and how long a case waits for both.
WARMED_SAID = "places kept as the shell started"
PLACES_DRAWN_SAID = "launcher: places drawn ahead after home, "
WARMED = timedelta(seconds=30)


def warmed(shell: Shell) -> None:
    """Wait until the shell has warmed its sources and kept and drawn each chord's place.

    Warming is put off by each opening until the launcher has been shut a second and a half,
    so after the openings before it, it runs inside a shut case's own counts: each place it
    keeps is a search, and a row of every source is made. The places' drawing after it puts
    each one's kept rows in the shut card for two frames, so it's waited out too.
    """
    deadline = time.monotonic() + WARMED.total_seconds()
    while not all(
        said.encode() in shell.log.read_bytes()[shell.launched :]
        for said in (WARMED_SAID, PLACES_DRAWN_SAID)
    ):
        assert time.monotonic() < deadline, f"the shell never finished warming:\n{shell.tail()}"
        time.sleep(POLL)


# What the shell says once an opening was usable, about a second after it opened
# (Launcher.qml's feltPace), and how long the keys lab waits for it, in seconds.
USABLE_SAID = b"launcher: opening usable"
USABLE = 4.0


def usable_said(shell: Shell, since: int) -> None:
    """Wait until the shell has said, since the mark, when its opening was usable.

    Given up on after USABLE: an opening never usable says so in other words, which the keys
    lab prints where it's asked to (LAB_HEARD).
    """
    deadline = time.monotonic() + USABLE
    while time.monotonic() < deadline:
        with shell.log.open("rb") as log:
            log.seek(since)
            if USABLE_SAID in log.read():
                return
        time.sleep(POLL)


def placed(said: str) -> Json | None:
    """Give where a margin cat's report says it sits, or None where it says nowhere.

    A report is the screen's name, where it sits or nowhere, and the column it saw under it
    (modules/margin-cat/MarginCatScreen.qml's say), as both of the cat's tests on niri read it.
    """
    _, rest = said.split(" ", 1)
    at, _ = rest.split(" over ", 1)
    return None if at == "nowhere" else cast("Json", json.loads(at))


# How long the keys rest on a column before the margin cat walks there, in seconds, as the
# cat's checks set it for their shells (cat.rests in modules/quickshell/checks/margin.nix; the
# laptop's is MarginCat.RESTS, a third of a second), which both of the cat's tests on niri
# race or wait out.
RESTS = 2.0
# How long before the keys rest a case that must beat them sends its keys back by, for the
# shell to hear them on a loaded builder.
SPARE = 0.5
# How far, in ms, the shell's date of a scroll or a column's move may fall before the keys that
# set it off were sent, both read from the one wall clock. niri says how long ago it began to a
# fraction of a millisecond, but the shell's clock, which it takes that from, reads in whole
# ones, up to one short; the other is room for the clocks' reads on either side.
CLOCKED = 2


def layout_now(shell: Shell, window: Json) -> Json:
    """Give where niri lays this window out now, its target as it slides there.

    Both of the cat's tests on niri read it, to say where its window is going.
    """
    return cast("Json", next(one for one in shell.windows() if one["id"] == window["id"])["layout"])


def logged_since(shell: Shell, mark: int) -> str:
    """Give what the shell's log says since the mark, whole lines only.

    Its own lines, as a journal's are, which `said_since` leaves out for the reports alone.
    """
    with shell.log.open("rb") as log:
        log.seek(mark)
        written = log.read()
    return written[: written.rfind(b"\n") + 1].decode(errors="replace")


def notices_daemon() -> int:
    """Give the notices daemon's process, started by modules/quickshell/tests/notices-beside.sh."""
    for named in Path("/proc").glob("[0-9]*/comm"):
        with contextlib.suppress(OSError):
            if named.read_text().strip() == "notices":
                return int(named.parent.name)
    failed = "no notices daemon runs beside the shell"
    raise AssertionError(failed)


@contextlib.contextmanager
def stopped(process: int) -> Iterator[None]:
    """Hold a process stopped while what's done inside it runs, and let it go on after."""
    os.kill(process, signal.SIGSTOP)
    try:
        yield
    finally:
        os.kill(process, signal.SIGCONT)


def notices_stopped() -> contextlib.AbstractContextManager[None]:
    """Hold the notices daemon stopped while what's done inside it runs, so it answers late."""
    return stopped(notices_daemon())


def history_stopped(shell: Shell) -> contextlib.AbstractContextManager[None]:
    """Hold the clipboard's history stopped while what's done inside runs, so it answers late."""
    return stopped(shell.daemons["clipboard-history"].pid)


@contextlib.contextmanager
def history_lost(shell: Shell) -> Iterator[None]:
    """Hold the clipboard's history stopped while what's done inside runs, then lose it there.

    As a crash takes it with an ask unanswered and its unit brings it back: stopped, it answers
    nothing asked inside; killed where it stands, every ask the shell awaited of it ends
    unanswered; and started anew, the shell asks again at its hello. It's killed and started
    even where what's inside fails, so no later case finds it stopped.
    """
    history = shell.daemons["clipboard-history"]
    os.kill(history.pid, signal.SIGSTOP)
    try:
        yield
    finally:
        history.kill()
        history.wait(timeout=10)
        shell.history("ab")


def niri_pid(socket: str) -> int:
    """Give the pid of the niri listening at `socket`, which niri names niri.<display>.<pid>.sock.

    Read from the name rather than found among /proc's processes, since the shell's commands
    come and go throughout, and one ending between the listing and its reading failed a case.
    """
    return int(Path(socket).name.split(".")[-2])


def niri_held() -> contextlib.AbstractContextManager[None]:
    """Hold the nested niri stopped while what's done inside it runs, so it answers no frame."""
    held = niri_pid(os.environ["NIRI_SOCKET"])
    named = Path(f"/proc/{held}/comm").read_text().strip()
    assert named == "niri", f"NIRI_SOCKET names {held}, which is {named}, not niri"
    return stopped(held)


@contextlib.contextmanager
def cat_rests_held(shell: Shell) -> Iterator[None]:
    """Hold the margin cat's rest on the keys from running out while what's done inside runs.

    A case whose keys must come back before they rest on another column waits then on what
    niri does, never racing the rest; let go, the rest runs whole from then
    (modules/margin-cat/MarginCat.qml's holdRests).
    """
    cat = f"qs -p {shell.folder} ipc call cat holdRests"
    shell.as_account(f"{cat} true")
    try:
        yield
    finally:
        shell.as_account(f"{cat} false")


def laid_whole(path: Path, text: str) -> None:
    """Write a file whole, renamed into place as the harness writes a look (its writeWhole).

    The shell hears a look's folder, not each file, so a file written over in place goes
    unheard, and one made in place may be read before its text is in it.
    """
    laid = path.with_name(f"{path.name}.laying")
    laid.write_text(text)
    laid.rename(path)


def installed(count: int) -> None:
    """Install that many programs as desktop entries, where the shell and its daemon find them.

    A lab gives Programs as many as Joel's this way, before the shell starts.
    """
    data = Path(os.environ.get("XDG_DATA_HOME") or Path.home() / ".local/share")
    applications = data / "applications"
    applications.mkdir(parents=True, exist_ok=True)
    for nth in range(count):
        (applications / f"lab-program-{nth}.desktop").write_text(
            f"[Desktop Entry]\nType=Application\nName=Lab Program {nth}\nExec=true\n"
        )


def started() -> Shell:
    """Start the shell in the folder the check gives, logging where it says."""
    shell = Shell(Path(os.environ["SHELL_FOLDER"]).resolve(), Path(os.environ["LOGS"]))
    shell.start()
    return shell


@contextlib.contextmanager
def running() -> Iterator[Shell]:
    """Give the shell, started, and stop it once done with, as a test file's fixture does."""
    shell = started()
    try:
        yield shell
    finally:
        shell.stop()


@pytest.fixture(scope="module")
def shell() -> Iterator[Shell]:
    """Give the shell, started once for the cases of a file that names this its `shell`."""
    with running() as started_once:
        yield started_once


@pytest.fixture(autouse=True)
def launcher_closed_after(shell: Shell) -> Iterator[None]:
    """Close the launcher after each case of a file that names this, so one failing fails alone.

    Closed after the case rather than in it, a cleanup that fails is said as the case's teardown
    and never takes the place of the case's own failure.
    """
    yield
    shell.launcher_left_closed()
