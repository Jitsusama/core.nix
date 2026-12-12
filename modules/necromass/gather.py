"""Bring home the necromass of each cell that ended on a machine this one made.

A machine another made keeps its own session logs and, where it sweeps, its own humus, which
goes with it when it is given back. So the machine that made it writes each of its ended
cells' lines here, under that machine's name, `<humus>/<machine>/<day>.jsonl`, where the
humus outlives it: it asks the machine which logs it holds, fetches each ended one it has no
line for, with the harness's record and presence of its session, and has `necromass write`
make the line of it, told where the log lies there. The log is read and let go; only its
line is kept, and what a gatherer stopped mid-pass left of one is taken away by the next:
a pass holds what it fetches into under a lock, which whoever sees its folder can ask of.

Everything is asked over the node's run, `mycelium run --need machine=<name>`, of the
machine's own login, with the one script beside this, far.sh. So no program is laid on the
machine, and one made before this was written is read like any other. A machine another
made runs what its maker asks as the account its sessions run as, in a fence of its own
choosing, and begins a run that names no folder in the node's home there, which that
account can't enter: so each run is asked to begin in `/tmp`, which any account may, and
the script names each place it reads or writes whole. A fence that lets a run read none of
that account's logs is said by the machine as one, and it is a machine out of reach, never
one with no logs. A run asked from a
hold is held by the node to 8,192 bytes, its whole command, that script among its words; one
a unit of the account's asks isn't, and this holds itself to the same wherever it runs. So
the script goes without its comments and what is asked about many sessions goes in as many
runs as it takes.

A line written is laid back, once, in the humus of the machine its cell ended on, where the
next cell on its quest there reads it as it starts: that machine's own line, in its own
folder, and never another's. It goes packed as one word of the one run that finds whether
the machine holds it already, so a line that run has no room for isn't laid, and neither is
one a machine doesn't say it took, or one necromass wrote without saying what; each is said
in that pass, counted, and never tried again. A line is laid in the pass that writes it or
not at all: one written before this laid any, and one whose gatherer was stopped between
its writing and its laying, lie here alone, unsaid.

What a machine answers is a stranger's text, and which machine made it is its own word
too. A log is taken only by a name pi gives one, a size and a time only as digits, a record
only as base64, and none of it reaches a shell here; a log longer than `--longest` is
passed over and said, what it holds past the size it was listed at is refused, what it
sends is unpacked a megabyte at a time, and what its run complains of is kept only by its
end, so nothing it sends swells in memory or fills a file. Nothing it says ends more than
its own pass: a log that can't be fetched or read is passed over, and said, and a log it
fails to send costs the logs after it nothing unless the next fails too. One necromass
couldn't read is passed over for as long as that necromass is the one run, and one it died
of or ran out of time on after three tries. Its line is filed under its own machine's
folder alone, and what it chose of the words said here is said with nothing a terminal acts
on. So whoever reads the humus weighs a line by the folder it lies under, which is the one
thing of it a made machine doesn't choose: its cell, its hypha, who ended it and what it
learnt are that machine's word.
One machine's word can still colour another's line in a pass that reads both: its headers
are laid beside every fetched log, where one naming a session as its parent makes that
session's end a septum, and a longer copy it lists, once written, keeps the shorter unwritten.

A session has ended there when the node here lists it as running nowhere, its log has settled,
and one of three holds: the harness's record it kept closed since the log's last write for a
reason that ends its pi, the node itself said it ended or went, or the log has been quiet a
day. One parked is dormant and is left. One that moved gets no line where it left: a session
the node still runs elsewhere, one whose log this machine holds as long, any but the longest
copy of a log among the machines a pass reads, and one the humus has a line for under
another machine at that length or longer. A shorter log here is what a session carried from
here left behind, and it ended where it went. Only the second is kept for good, being this
machine's own word; the rest are another machine's, and are judged again each pass. So a
machine that lists a longer log under another's session keeps that session's line unwritten
for as long as it does, and a pass of machines named compares those alone, and the humus.

`--leaving` is for a machine about to be let go for good, which takes its logs with it:
every log there a pass may fetch gets its line now, a parked session's and one nothing says
has ended too, and so does a session still running there, whose line names who let the
machine go, which `--by` says. Nothing is laid back on it. Whatever lets a machine go calls
this before it does, since nothing here can hold one back, and reads how it ends: 0 only
where every machine named was this one's and reached and each log there has its line here
or is one that moved or lives elsewhere, and 75 where one is still owed, each said. It is
owed too where the node lists a log's session as running and names no machine for it, and
where a machine lists no log though the humus holds its lines or the node lists a session
on it: a fence that hides the logs looks no other way. What is owed is worked out before
anything is said, so a reader that closed costs the answer and never how it ends. Whether
the machine goes all the same is its caller's to say. It compares the machines named alone,
so a session carried on to another made machine and ended there, its line not yet home,
gets one more from the shorter log it left; a reader takes a session's newest, which is the
other. So does a session still running where the letting go is then called off.

`watch` is how it runs unasked: it gathers from every machine as it starts and once a day,
which is the fail-safe for an end the node never told, and whenever the node says a session
on another machine has ended or gone it gathers from that machine alone, once that log has
had time to settle. An end whose pass didn't reach its machine or its log is tried twice
more, a settle apart, and then said and left to the daily pass; so is a machine a pass of
them all didn't reach, or left logs of for later. Each ask of a machine counts there as
use, which holds an empty machine from being let go for a while, so a machine nothing ended
on is asked nothing between the daily passes, and a pass that fails is said and tried again
in an hour rather than ending the watch, whose restart would ask them all. One that failed
because the node didn't answer asked no machine anything, and is tried again as soon as the
node is dialled again. The settle is ten minutes unless said, inside the time a node keeps
an empty machine it made; a session that ends on a machine let go sooner leaves no line,
which is said where a pass had named that machine as this one's. An end the watch reaches
is judged by its own machine's logs alone, so a cell a log on another machine carries on is
said to have ended as its record says, not as a septum. Nothing here starts a session or
asks anything of a person.

Long because it is a command with no build and no library, the one file its package runs, as
necromass is beside it, so asking a machine, judging an end, filing what is passed over and
watching the node can't be files of their own.
"""

from __future__ import annotations

import argparse
import base64
import contextlib
import fcntl
import json
import os
import re
import select
import shutil
import signal
import socket
import subprocess
import sys
import tempfile
import threading
import time
from compression import zstd
from dataclasses import asdict, dataclass, field, replace
from datetime import UTC, datetime
from pathlib import Path
from typing import TYPE_CHECKING, NoReturn

if TYPE_CHECKING:
    from collections.abc import Generator, Iterator
    from types import FrameType
    from typing import IO

HELP = """\
necromass-gather  brings home what cells left on
                  machines this one made

EXAMPLES
  necromass-gather           gather once from each
  necromass-gather once a-machine
                             from that one alone
  necromass-gather once --settled 0 --at-most 0
                             every ended log now, as
                             before a machine is stopped
  necromass-gather once --leaving a-machine --by me
                             every log there, as before
                             I let it go for good
  necromass-gather watch --node <socket>
                             gather as sessions end

COMMANDS
  once [<machine>...]        gather now (the default)
  watch                      gather as it starts, as the
                             node says a session ended
                             elsewhere, and once a day

OPTIONS
  --humus <folder>           where every necromass is kept
  --state <folder>           what it keeps of logs passed
                             over for good
  --sessions <folder>        this machine's own pi logs
  --made-by <name>           whose machines; this one's
  --settled <minutes>        how long a log goes unwritten
                             before its session has ended
  --at-most <count>          logs fetched from a machine
                             in one pass, newest first;
                             0 is all of them
  --longest <megabytes>      a log longer is passed over
  --leaving                  once: the machines named are
                             being let go, so every log
                             there has ended
  --by <who>                 --leaving: who lets them go,
                             which it must say
  --node <socket>            watch: the node's interface
  --mycelium <program>       the node's command
  --necromass <program>      what writes a line
  --format text|json         the form; --json is json
  -h, --help                 this
  --version                  its version

EXIT
  0 done, with each machine out of reach and each log
    passed over said
  1 the humus or what it keeps couldn't be read or
    written, or a program it runs couldn't be; watch
    says it and gathers again in an hour
  64 asked wrongly
  75 --leaving: a machine named would take a line
    with it, or wasn't reached or isn't this one's;
    each is said, after what was written. Only 0
    says a machine may go: 1 says nothing of it
"""

VERSION = 1
FAILED = 1
USAGE = 64
OWED = 75

# A log as pi names one, beneath its sessions folder or one folder down: when it began, then
# its session's id. Nothing else a machine lists is taken for a log.
SESSION = r"[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}"
STAMP = r"\d{4}-\d\d-\d\dT\d\d-\d\d-\d\d-\d{3}Z"
# A folder's name is a file name's 255 bytes at most and where logs lie a path's 4,096, so
# no name a machine lists is a word past what a run or a program's arguments carry. A time
# is ten digits at most, which every reader of one here takes: a clock up to the year 2286.
LOG = re.compile(rf"(?:[A-Za-z0-9_-][A-Za-z0-9._-]{{0,254}}/)?{STAMP}_({SESSION})\.jsonl")
LISTED = re.compile(r"log (\d{1,15}) (\d{1,10}) (\S{1,400})")
BEGAN = re.compile(r'"timestamp":"(\d{4}-\d\d-\d\dT[\d:.]{8,15}(?:Z|[+-]\d\d:\d\d))"')
PARENT = re.compile(rf'"parentSession":"[^"\\]*_({SESSION})\.jsonl"')
FOLDER = re.compile(r"home (/[A-Za-z0-9._/-]{1,4095})")
CLOCK = re.compile(r"now (\d{1,10})")
ABOUT = re.compile(rf"about ({SESSION})")
# A record or a presence is the 65,536 bytes far.sh reads of one at most, as base64.
KEPT = re.compile(r"(sessions|presence) ([A-Za-z0-9+/=]{0,87384})")
FOUND = re.compile(r"log (\d{1,15}) (\d{1,10})")
# What a pass fetches into is named so, and held under a lock for as long as its pass goes.
SCRATCH = "necromass-gather-"
# A session as the node's interface keys one.
KEY = re.compile(rf"session:({SESSION})")
# A machine's name, which is a folder of the humus and a word to the node, never more.
MACHINE = re.compile(r"[A-Za-z0-9][A-Za-z0-9._-]*")
# A day's file of the humus, as necromass names one.
DAY = re.compile(r"\d{4}-\d\d-\d\d\.jsonl")
# Who lets a machine go, as a line names them: a word necromass takes for no flag.
WHO = re.compile(r"[A-Za-z0-9][A-Za-z0-9._:@/-]{0,99}")

# The reasons a harness's record closes for that end its pi, as necromass reads them.
ENDS = frozenset({"quit", "signalled", "died"})
# How far apart two clocks' words of one moment may be.
SLACK = 60.0
# How long a log nothing says has ended must be quiet before it has.
UNKNOWN_QUIET = 24 * 3600.0
# How long after one pass the next is due though the node told of no end.
DAILY = 24 * 3600.0
# How long a machine may take to list its logs or say what it kept of some, and to send one.
ASKED_WITHIN = 120.0
SENT_WITHIN = 1800.0
# How long one pass gives one machine before the rest of its logs wait for the next, so one
# that sends slowly holds the others' ends an hour and a fetch at most.
MACHINE_WITHIN = 3600.0
# How long after a pass that failed the next is due: an ask holds a machine from being let
# go, so a failure that stands asks each machine hourly, not as often as a unit restarts.
AGAIN_AFTER = 3600.0
# How many passes an end the node told of is given before it is left to the daily pass: the
# first and two more, a settle apart, for a machine out of reach a moment or a log written
# as it was read.
TRIES = 3
# The longest line a machine's answer may hold: two megabytes of a log, packed, as base64.
LINE_AT_MOST = 2 << 20
# How much of what a machine sent is unpacked at once.
PIECE = 1 << 20
# How much of what a run complained of last is kept for why, and how long what is left of
# it is waited for once the run has ended.
COMPLAINT_AT_MOST = 4096
COMPLAINED_WITHIN = 5.0
# The most logs a machine's listing may name, far past what one has held.
LISTED_AT_MOST = 20_000
# The most of a machine's own words said on one line here.
SAID_AT_MOST = 400
# The most bytes the node carries as one run's command at its worker socket, where a session
# in a hold asks, its words joined by spaces; a run past it is refused before it leaves. A
# unit of the account's asks at the node's own socket, which refuses nothing at that size,
# and holds itself to this all the same: one number, the smaller road's. So each ask is
# counted as the node counts it, the script included, and what wouldn't fit one run is asked
# in more or not at all. A line laid back goes as one word of one run, the only way in a run
# has, so it has what that run's other words leave of this.
RUN_AT_MOST = 8192
# How hard a line laid back is packed, which is as hard as it goes: it is a few thousand
# bytes, packed once, and each byte saved is room in its run.
PACKED = 19
# How long the watch waits before it dials a node that hung up or wasn't there again.
DIALS_AGAIN = 30.0

# What becomes of a log this pass, as the answer says it. Those in FOR_GOOD are kept, and the
# log isn't judged again at that size; one that moved is kept only on this machine's own word.
WROTE = "wrote"
HELD = "held"
LIVES = "lives"
MOVED = "moved"
DORMANT = "dormant"
UNSETTLED = "unsettled"
LATER = "later"
TOO_LONG = "too long"
UNREAD = "unread"
UNWRITTEN = "unwritten"
UNSENT = "unsent"
FOR_GOOD = frozenset({MOVED, UNREAD})
# Those that leave a machine being let go owing no line: it is here, or is no end's.
NONE_OWED = frozenset({WROTE, HELD, MOVED, LIVES})
# Where a session runs that the node lists with no machine: nowhere this can name.
UNNAMED = "a machine unnamed"
# Those an end the node told of is tried again for.
AGAIN = frozenset({UNSENT, UNSETTLED, LATER, UNWRITTEN})
# What became of a line written, on the machine its cell ended on: laid back there, held
# there already (HELD), or neither.
LAID = "laid"
UNLAID = "unlaid"


class UnreachedError(Exception):
    """A machine that didn't answer whole, and why."""


# Why a machine's answer wasn't whole, where it said nothing of why itself.
SILENT = "it gave nothing to read"
CUT_SHORT = "it answered a line too long, or one cut short"
UNENDED = "its answer ended before it said so"
UNPLACED = "it didn't say where its logs lie, or its clock"
OVERLISTED = f"it listed more than {LISTED_AT_MOST} logs"
HUNG_UP = "the node hung up"
FAILING = "its pass failed"
# Why a log this machine holds as long gets no line where it lies.
HERE = "this machine holds its log, and writes its line"
# What necromass says first of a log it couldn't read, and of what is this machine's own to
# mend, the humus; it ends 66 where the log it was given isn't there, which is this
# machine's too. checks.nix holds each to what necromass says.
UNREADABLE = "x the log couldn't be read"
OURS = frozenset({"x the humus couldn't be read", "x its necromass couldn't be written"})
NOT_FOUND = 66


class FailedError(Exception):
    """What a pass can't go on past: what failed, why, and what to try."""

    def __init__(self, code: int, what: str, why: str, attempt: str | None = None) -> None:
        """Keep the exit it ends a command with beside its words."""
        super().__init__(what)
        self.code, self.what, self.why, self.attempt = code, what, why, attempt
        # Whether it failed before any machine was asked anything.
        self.unasked = False

    def say(self) -> None:
        """Say what failed, why, and what to try, in that order."""
        print(f"x {self.what}\n  {self.why}", file=sys.stderr, flush=True)
        if self.attempt:
            print(f"  try  {self.attempt}", file=sys.stderr, flush=True)


def fail(code: int, what: str, why: str, attempt: str | None = None) -> NoReturn:
    """End the pass, or the command asked wrongly, on what failed."""
    raise FailedError(code, what, why, attempt)


def within(value: object, *keys: str) -> object:
    """Follow keys into nested objects, giving nothing where one isn't there."""
    for key in keys:
        if not isinstance(value, dict):
            return None
        value = value.get(key)
    return value


def words(value: object) -> str | None:
    """Give a value if it's text that says something."""
    return value if isinstance(value, str) and value else None


def plain(said: str) -> str:
    """Give words a machine chose as one line's worth, with nothing a terminal acts on."""
    return "".join(mark if mark.isprintable() else "?" for mark in said[:SAID_AT_MOST])


def moment(stamp: object) -> float | None:
    """Read a time the harness wrote, as seconds, or nothing where it isn't one."""
    if not isinstance(stamp, str):
        return None
    try:
        read = datetime.fromisoformat(stamp)
    except ValueError:
        return None
    try:
        return (read if read.tzinfo else read.replace(tzinfo=UTC)).timestamp()
    except OverflowError, OSError:
        return None


@dataclass(frozen=True)
class Log:
    """A log as a machine listed it."""

    # Its name beneath that machine's sessions folder.
    name: str
    session: str
    size: int
    # When it was last written, by that machine's clock.
    written: int
    # When its header says it began, and the session it carries on, where it says either.
    began: str | None = None
    parent: str | None = None

    @property
    def file(self) -> str:
        """Give its own name, without the folder it may lie in."""
        return self.name.rsplit("/", 1)[-1]


@dataclass
class Listing:
    """What a machine holds: where its logs lie, its clock, and each log."""

    folder: str
    now: int
    logs: list[Log] = field(default_factory=list)
    # How many files it listed that aren't named as pi names a log, which are left.
    untaken: int = 0


@dataclass
class About:
    """What a machine kept of a session: its record, its presence, and a park's mark."""

    record: bytes | None = None
    presence: bytes | None = None
    parked: bool = False


@dataclass(frozen=True)
class Paces:
    """How long the watch waits, in seconds, which only a test says otherwise."""

    # Before it dials a node again, and makes again a pass the node didn't answer for.
    dials: float = DIALS_AGAIN
    # After a pass that failed, and after one that didn't, before the next of every machine.
    again: float = AGAIN_AFTER
    daily: float = DAILY


@dataclass
class Ask:
    """What was asked for, and where everything is."""

    command: str
    machines: list[str]
    humus: Path
    state: Path
    sessions: Path
    made_by: str
    settled: float
    at_most: int
    longest: int
    node: Path | None
    mycelium: str
    necromass: str
    as_json: bool
    script: str
    # The sessions the node itself said ended or went, which is word enough of an end.
    told: frozenset[str] = frozenset()
    paces: Paces = Paces()
    # Whether the machines named are being let go for good, and who lets them go.
    leaving: bool = False
    by: str | None = None


@dataclass(frozen=True)
class Became:
    """What became of one log in a pass, and why."""

    log: str
    session: str
    bytes: int
    did: str
    why: str
    # Whether its line was laid back where its cell ended, where one was written.
    laid: str | None = None


@dataclass(frozen=True)
class Line:
    """A line necromass wrote: the day's file it went into, and the line as written."""

    day: str
    text: str


@dataclass(frozen=True)
class Brought:
    """A log as it was fetched: where it lay, and where it and its records lie here."""

    machine: str
    lies: str
    log: Path
    state: Path
    # Who ended its session, where that is whoever lets its machine go.
    ended_by: str | None = None


@dataclass(frozen=True)
class From:
    """What a pass did with one machine: each of its logs, or why it wasn't reached."""

    machine: str
    reached: bool
    why: str | None = None
    logs: list[Became] = field(default_factory=list)
    # How many files it listed that aren't named as a log is.
    untaken: int = 0


def outcome(words: list[str], seconds: float, whose: str) -> subprocess.CompletedProcess[str]:
    """Run to its end one of the two programs this is given, and give what it said.

    One that ran past its time is given as one that failed saying so.
    """
    try:
        return subprocess.run(  # noqa: S603 a program named to this, its words checked here
            words, capture_output=True, text=True, errors="replace", check=False, timeout=seconds
        )
    except subprocess.TimeoutExpired:
        late = f"it took longer than {seconds:.0f} seconds"
        return subprocess.CompletedProcess(words, FAILED, "", late)
    except OSError as why:
        fail(FAILED, f"{whose} couldn't be run", f"{words[0]}: {why}")


def ran(ask: Ask, *asked: str) -> object:
    """Ask the node's command for one of its JSON answers, and give what `Ok` holds."""
    answered = outcome([ask.mycelium, *asked, "-o", "json"], ASKED_WITHIN, "the node's command")
    if answered.returncode != 0:
        said = answered.stderr.strip()
        fail(FAILED, f"the node didn't answer `{' '.join(asked)}`", said or "it said nothing")
    try:
        return within(json.loads(answered.stdout), "Ok")
    except ValueError, RecursionError:
        fail(FAILED, f"the node's answer to `{' '.join(asked)}` wasn't JSON", "nothing was read")


def made(ask: Ask) -> list[str]:
    """Name the machines this one made, or those of them asked for."""
    rows = within(ran(ask, "machines"), "Machines")
    names = [
        name
        for row in (rows if isinstance(rows, list) else [])
        if within(row, "made_by") == ask.made_by
        and (name := words(within(row, "name")))
        and MACHINE.fullmatch(name)
    ]
    return sorted(name for name in names if not ask.machines or name in ask.machines)


def running(ask: Ask) -> dict[str, str]:
    """Give each session the node lists as not ended, with the machine it's on."""
    rows = within(ran(ask, "sessions"), "Sessions")
    return {
        session: plain(words(within(row, "machine")) or UNNAMED)
        for row in (rows if isinstance(rows, list) else [])
        if (session := words(within(row, "id"))) and within(row, "state") != "ended"
    }


def held_here(sessions: Path) -> dict[str, int]:
    """Give each session this machine holds a log of, with its longest log's size here."""
    held: dict[str, int] = {}
    for log in [*sessions.glob("*.jsonl"), *sessions.glob("*/*.jsonl")]:
        if found := LOG.fullmatch(log.name):
            # One gone since it was named is no log this machine holds.
            with contextlib.suppress(OSError):
                held[found.group(1)] = max(log.stat().st_size, held.get(found.group(1), 0))
    return held


def carried(command: list[str]) -> int:
    """Count a run's command as the node does: its words' bytes, joined by spaces."""
    return len(" ".join(command).encode())


def spare(script: str) -> str:
    """Give a script without its comments and blank lines, which no run need carry."""
    lines = [line for line in script.splitlines() if line.strip()]
    return "".join(f"{line}\n" for line in lines if not line.lstrip().startswith("#"))


# Where each run is asked to begin: a folder any account may enter and no fence refuses.
BEGINS_IN = "/tmp"  # noqa: S108 where a run on another machine begins, and no file made here


def far(ask: Ask, machine: str, within_seconds: float, *asked: str) -> Generator[str]:
    """Ask a machine one thing of far.sh, and give each line it answers before its `end`.

    It is out of reach where the run fails, runs past its time, or ends without saying so.
    What the run complains of is read as it comes and only the last of it kept, so one that
    complains at length is never held waiting to be read, and fills nothing here.
    """
    words_sent = [ask.mycelium, "run", "--need", f"machine={machine}", "--folder", BEGINS_IN, "--"]
    words_sent += ["sh", "-c", ask.script, "far", *asked]
    try:
        run = subprocess.Popen(  # noqa: S603 the node's own command, with words checked here
            words_sent, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE
        )
    except OSError as why:
        fail(FAILED, "the node's command couldn't be run", f"{ask.mycelium}: {why}")
    over = threading.Event()

    def stop() -> None:
        """End the run for its time, and keep that it was this that did."""
        over.set()
        run.kill()

    late = threading.Timer(within_seconds, stop)
    late.start()
    complained = bytearray()
    hears = threading.Thread(target=last_of, args=(run.stderr, complained), daemon=True)
    hears.start()
    ended, cut = False, False
    try:
        if run.stdout is None:
            raise UnreachedError(SILENT)
        while line := run.stdout.readline(LINE_AT_MOST):
            cut = not line.endswith(b"\n")
            said = line[:-1].decode("ascii", errors="replace")
            if cut or said == "end":
                ended = not cut
                break
            yield said
    finally:
        run.kill()
        late.cancel()
        run.wait()
    if ended:
        return
    # Whatever the run started may hold its complaints open past its end, and is not waited
    # on for long.
    hears.join(COMPLAINED_WITHIN)
    lines = bytes(complained).decode(errors="replace").strip().splitlines()
    # A run that died mid-line says why itself, where it said anything.
    unended = plain(lines[-1]) if lines else CUT_SHORT if cut else UNENDED
    # Stopped here for its time, which is no word of the machine's.
    if over.is_set():
        unended = f"it took longer than {within_seconds:.0f} seconds"
    raise UnreachedError(unended)


def last_of(complaints: IO[bytes] | None, kept: bytearray) -> None:
    """Read all a run complains of as it comes, keeping only the last of it."""
    if complaints is None:
        return
    with contextlib.suppress(OSError):
        while heard := os.read(complaints.fileno(), 1 << 16):
            kept += heard
            del kept[:-COMPLAINT_AT_MOST]


def listed(ask: Ask, machine: str) -> Listing:
    """Ask a machine which logs it holds."""
    listing = Listing("", 0)
    # Whether the last file it listed was taken for a log, whose header's lines follow it.
    taken = False
    for line in far(ask, machine, ASKED_WITHIN, "lists"):
        if line.startswith("log "):
            found = LISTED.fullmatch(line)
            named = LOG.fullmatch(found.group(3)) if found else None
            taken = found is not None and named is not None
            if found is None or named is None:
                listing.untaken += 1
                continue
            if len(listing.logs) >= LISTED_AT_MOST:
                raise UnreachedError(OVERLISTED)
            size, written = int(found.group(1)), int(found.group(2))
            listing.logs.append(Log(found.group(3), named.group(1), size, written))
        elif found := FOLDER.fullmatch(line):
            listing.folder = found.group(1)
        elif found := CLOCK.fullmatch(line):
            listing.now = int(found.group(1))
        # What follows a log's line is of its header: when it began, and what it carries on.
        # One that follows a file not taken for a log is of no log here.
        elif taken and (found := BEGAN.fullmatch(line)):
            listing.logs[-1] = replace(listing.logs[-1], began=found.group(1))
        elif taken and (found := PARENT.fullmatch(line)):
            listing.logs[-1] = replace(listing.logs[-1], parent=found.group(1))
    if not listing.folder or not listing.now:
        raise UnreachedError(UNPLACED)
    return listing


def in_runs(ask: Ask, sessions: list[str]) -> list[list[str]]:
    """Split sessions over as few asks about them as each fit one run."""
    room = RUN_AT_MOST - carried(["sh", "-c", ask.script, "far", "about"])
    runs: list[list[str]] = []
    left = 0
    for session in sessions:
        # Each goes with the space before it; the first of a run goes whatever it takes,
        # and a run it doesn't fit says so itself.
        if left < len(session) + 1:
            runs.append([])
            left = room
        runs[-1].append(session)
        left -= len(session) + 1
    return runs


def about(ask: Ask, machine: str, sessions: list[str]) -> dict[str, About]:
    """Ask a machine what it kept of each of these sessions, which one run carries."""
    kept: dict[str, About] = {}
    of: About | None = None
    for line in far(ask, machine, ASKED_WITHIN, "about", *sessions):
        if found := ABOUT.fullmatch(line):
            # Only of a session asked about, so it says no more than was asked for.
            of = kept.setdefault(found.group(1), About()) if found.group(1) in sessions else None
        elif of is not None and line == "parked":
            of.parked = True
        elif of is not None and (found := KEPT.fullmatch(line)):
            try:
                held = base64.b64decode(found.group(2), validate=True)
            except ValueError:
                continue
            # The machine's own realm is said first, and outranks a further one's.
            if found.group(1) == "sessions":
                of.record = of.record or held
            else:
                of.presence = of.presence or held
    return kept


def fetch(ask: Ask, machine: str, log: Log, into: Path) -> str | None:
    """Bring a log's bytes as they were listed, or say why they couldn't be.

    It is refused where it has been written since, so its size is no longer what was listed,
    and where what was sent isn't that size whole. A machine being let go is read as it
    stands: a log grown since, as a session still running writes, is taken as it was listed.
    """
    asked = ["bytes", log.name, str(log.size)]
    # A name is bounded where it is read so this never holds; it is counted all the same.
    if carried(["sh", "-c", ask.script, "far", *asked]) > RUN_AT_MOST:
        return "its name is longer than a run carries"
    lines = far(ask, machine, SENT_WITHIN, *asked)
    first = next(lines, "")
    found = FOUND.fullmatch(first)
    grown = found is not None and int(found.group(1)) > log.size and ask.leaving
    if found is None or (int(found.group(1)) != log.size and not grown):
        lines.close()
        unfound = "it is gone from there" if first == "gone" else "the machine sent no log"
        return "it has been written since it was listed" if found else unfound
    reader = zstd.ZstdDecompressor()
    took = 0
    try:
        with into.open("wb") as kept:
            for line in lines:
                for piece in unpacked(reader, base64.b64decode(line, validate=True)):
                    took += len(piece)
                    # Never more than a piece past what it listed, so a line that would
                    # swell past that is refused before it is held.
                    if took > log.size:
                        return "the machine sent more than the log it listed"
                    kept.write(piece)
    # A frame that ended before the machine stopped sending is no log of that size either,
    # and a line that is no base64, a byte past ASCII among them, is no part of one.
    except (ValueError, zstd.ZstdError, EOFError) as why:
        return f"what the machine sent couldn't be read: {plain(str(why))}"
    finally:
        lines.close()
    if took != log.size:
        return "the machine sent less than the log it listed"
    os.utime(into, (log.written, log.written))
    return None


def unpacked(reader: zstd.ZstdDecompressor, sent: bytes) -> Generator[bytes]:
    """Give what a line a machine sent unpacks to, a piece at a time, however far it swells."""
    piece = reader.decompress(sent, PIECE)
    while piece:
        yield piece
        if reader.eof or reader.needs_input:
            return
        piece = reader.decompress(b"", PIECE)


def read(held: bytes | None) -> object:
    """Read what a machine kept of a session as JSON, or nothing where it isn't."""
    try:
        return json.loads(held) if held else None
    except ValueError, RecursionError:
        return None


def has_ended(log: Log, kept: About, now: int, told: frozenset[str]) -> tuple[str, str] | None:
    """Say why a log's session hasn't ended, as what becomes of it and why, or nothing.

    The record's close, where it is from before the log's last write, is from before a
    resume and says nothing of this end. One the node said ended has, though nothing it kept
    says so, as one that died before it could write does. A park is told as necromass tells
    one of this machine's own: by its mark, its presence, or the reason its record closed.
    """
    record = read(kept.record)
    closed = moment(within(record, "closedAt"))
    since = closed is not None and closed + SLACK >= log.written
    reason = words(within(record, "endReason")) if since else None
    parked = kept.parked or within(read(kept.presence), "state") == "parked"
    if parked or reason == "parked":
        return DORMANT, "it is parked, which is no end"
    if reason in ENDS or log.session in told or now - log.written >= UNKNOWN_QUIET:
        return None
    return UNSETTLED, "nothing says it ended, and its log was written within a day"


@dataclass
class Roster:
    """The logs of one machine passed over for good, each at the size it was judged at.

    What necromass made of a log is kept with which necromass it was, and stands only
    while that is the one run: a log it couldn't read for good, and one it died of or ran
    out of time on once it has done so `TRIES` times, since this machine may be why.
    """

    path: Path
    # The necromass a pass runs, as it was named to it: a store path, where a unit runs it.
    by: str
    kept: dict[str, dict[str, object]] = field(default_factory=dict)
    changed: bool = False

    @classmethod
    def read(cls, path: Path, by: str) -> Roster:
        """Read what is kept of a machine, which is nothing before its first pass."""
        roster = cls(path, by)
        try:
            held = json.loads(path.read_text(encoding="utf-8"))
        except FileNotFoundError:
            return roster
        except OSError as why:
            fail(FAILED, "what is kept of a machine's logs couldn't be read", str(why))
        # One torn says nothing, and each log it named is judged again.
        except ValueError, RecursionError:
            return roster
        if isinstance(held, dict):
            roster.kept = {name: one for name, one in held.items() if isinstance(one, dict)}
        return roster

    def of(self, log: Log) -> tuple[str, str] | None:
        """Give what became of a log at this size, where that was for good."""
        one = self.kept.get(log.file, {})
        did, why = words(one.get("did")), words(one.get("why"))
        if one.get("bytes") != log.size or did not in FOR_GOOD | {UNWRITTEN}:
            return None
        if did in {UNREAD, UNWRITTEN} and one.get("by") != self.by:
            return None
        if did == UNWRITTEN and self._tries(log) < TRIES:
            return None
        return did, why or ""

    def _tries(self, log: Log) -> int:
        """Count how often this necromass has failed on a log at this size."""
        one = self.kept.get(log.file, {})
        same = (one.get("bytes"), one.get("did"), one.get("by")) == (log.size, UNWRITTEN, self.by)
        tries = one.get("tries")
        return tries if same and isinstance(tries, int) else 0

    def keep(self, log: Log, did: str, why: str) -> None:
        """Keep what became of a log, where it is for good or counts towards it."""
        if did not in FOR_GOOD | {UNWRITTEN}:
            return
        one: dict[str, object] = {"bytes": log.size, "did": did, "why": why}
        if did in {UNREAD, UNWRITTEN}:
            one["by"] = self.by
        if did == UNWRITTEN:
            one["tries"] = self._tries(log) + 1
        self.changed = self.changed or self.kept.get(log.file) != one
        self.kept[log.file] = one

    def write(self) -> None:
        """Write what is kept, whole, so a reader never finds half of it."""
        if not self.changed:
            return
        try:
            self.path.parent.mkdir(parents=True, exist_ok=True)
            beside = self.path.with_name(f".{self.path.name}.{os.getpid()}")
            beside.write_text(json.dumps(self.kept, ensure_ascii=True, indent=1) + "\n")
            beside.replace(self.path)
        except OSError as why:
            fail(FAILED, "what is kept of a machine's logs couldn't be written", str(why))


def lines_held(humus: Path) -> dict[str, set[tuple[str, int]]]:
    """Give each log the humus has a line for, by its name and size, under each machine."""
    held: dict[str, set[tuple[str, int]]] = {}
    try:
        days = sorted(humus.glob("*/*.jsonl"))
        for day in days:
            # A line a crash cut short says nothing, and the rest still do.
            with day.open(encoding="utf-8", errors="replace") as lines:
                for line in lines:
                    try:
                        kept = json.loads(line)
                    except ValueError, RecursionError:
                        continue
                    log, size = words(within(kept, "log")), within(kept, "log_bytes")
                    if log and isinstance(size, int):
                        held.setdefault(day.parent.name, set()).add((log.rsplit("/", 1)[-1], size))
    except OSError as why:
        fail(FAILED, "the humus couldn't be read", str(why))
    return held


@dataclass
class Known:
    """What this machine knows before it asks any other of one log."""

    runs: dict[str, str]
    # Each session this machine holds a log of, with its longest log's size here.
    here: dict[str, int]
    # Each log the humus has a line for, by its name and size, under each machine.
    held: dict[str, set[tuple[str, int]]]
    # Each session's longest log among the machines reached, by where it lies.
    longest: dict[str, tuple[int, int, str]] = field(default_factory=dict)
    # Each session's longest log the humus has a line for, under each machine.
    lined: dict[str, dict[str, int]] = field(default_factory=dict)
    # Whether the machines asked are being let go, with what still runs there.
    leaving: bool = False

    @classmethod
    def read(cls, ask: Ask, listings: dict[str, Listing]) -> Known:
        """Read the node's sessions, this machine's logs and the humus, and each longest copy."""
        held = lines_held(ask.humus)
        known = cls(running(ask), held_here(ask.sessions), held, leaving=ask.leaving)
        for machine, listing in sorted(listings.items()):
            for log in listing.logs:
                copy = (log.size, log.written, machine)
                if copy > known.longest.get(log.session, (-1, -1, "")):
                    known.longest[log.session] = copy
        for machine, lines in known.held.items():
            for file, size in lines:
                if found := LOG.fullmatch(file):
                    of = known.lined.setdefault(found.group(1), {})
                    of[machine] = max(size, of.get(machine, 0))
        return known

    def passes_over(self, machine: str, log: Log) -> tuple[str, str] | None:
        """Say why a log gets no line where it lies, by what is known here alone."""
        # A session carried from here left a shorter log behind it, which is no word of
        # its end: this machine's sweep answers only for a log as long as the one there.
        if self.here.get(log.session, -1) >= log.size:
            return MOVED, HERE
        # What runs on a machine being let go ends with it, and gets its line.
        if log.session in self.runs and not self.ends(machine, log.session):
            return LIVES, f"the node lists it on {self.runs[log.session]}"
        if (longer := self.longest[log.session][2]) != machine:
            return MOVED, f"a longer copy of its log lies on {longer}"
        for other, size in sorted(self.lined.get(log.session, {}).items()):
            if other != machine and size >= log.size:
                return MOVED, f"the humus has its line from {other}, where its log was as long"
        return None

    def ends(self, machine: str, session: str) -> bool:
        """Say whether a session is one letting this machine go ends: it still runs there."""
        return self.leaving and self.runs.get(session) == machine


def laid(logs: list[Log], folder: Path) -> None:
    """Lay beside a fetched log the header of each log that carries another on.

    `necromass write` reads the headers of the logs beside the one it is given, to say a
    session a later one carries on laid a septum; only these headers are brought for that.
    """
    folder.mkdir(parents=True)
    for log in logs:
        if log.parent and log.began:
            # The parent as a log's name, which is all a header's reader takes of its path.
            parent = f"a_{log.parent}.jsonl"
            header = {"type": "session", "timestamp": log.began, "parentSession": parent}
            (folder / log.file).write_text(json.dumps(header) + "\n")


def write(ask: Ask, here: Brought) -> tuple[str, str, Line | None]:
    """Have necromass write a fetched log's line, and say what became of it, why, and it."""
    asked = [ask.necromass, "write", str(here.log), "--machine", here.machine]
    asked += ["--state", str(here.state)]
    asked += ["--humus", str(ask.humus), "--lies", here.lies, "--format", "json"]
    asked += ["--ended-by", here.ended_by] if here.ended_by else []
    wrote = outcome(asked, SENT_WITHIN, "necromass")
    if wrote.returncode != 0:
        said = wrote.stderr.strip().splitlines()
        # Only the humus and how necromass was asked are this machine's own fault, and fail
        # the pass. Whatever else went wrong went wrong over a log a machine chose, bytes
        # and last write both, so it is that log's and costs no other its line: one
        # necromass says it couldn't read is unread, and one it ran past its time on or
        # died of is unwritten, which this machine may have been why.
        if wrote.returncode in {USAGE, NOT_FOUND} or (said and said[0] in OURS):
            fail(FAILED, "necromass couldn't write a line", "\n  ".join(said) or "unsaid")
        if said and said[0] == UNREADABLE:
            unread = plain(" ".join(line.strip() for line in said[1:]) or "why unsaid")
            return UNREAD, unread, None
        unwritten = plain(said[-1] if said else f"necromass ended {wrote.returncode}")
        return UNWRITTEN, unwritten, None
    try:
        answer = json.loads(wrote.stdout)
    except ValueError, RecursionError:
        answer = None
    line, day = within(answer, "line"), Path(words(within(answer, "into")) or "").name
    how = words(within(line, "how")) or "how unsaid"
    ended = f"{how}, ended {words(within(line, 'ended')) or 'at a time unsaid'}"
    if not isinstance(line, dict) or not DAY.fullmatch(day):
        return WROTE, ended, None
    # As necromass wrote it into the humus, so the line laid back is that line.
    return WROTE, ended, Line(day, json.dumps(line, ensure_ascii=True, allow_nan=False))


def lay_back(ask: Ask, machine: str, log: Log, line: Line | None) -> tuple[str, str]:
    """Lay a line back, once, in the humus of the machine its cell ended on.

    It says whether the line lies there now, and how, in words that name the log where it
    doesn't: nothing lays that one again. What the machine answers is a stranger's, so it
    is taken only as the one word that says the line lies there.
    """
    if line is None:
        unsaid = f"necromass didn't say what it wrote of {log.file}"
        return UNLAID, f"not laid back there: {unsaid}"
    packed = zstd.compress(line.text.encode("ascii"), PACKED)
    asked = ["lay", machine, line.day, log.file, str(log.size)]
    asked.append(base64.b64encode(packed).decode("ascii"))
    if (over := carried(["sh", "-c", ask.script, "far", *asked]) - RUN_AT_MOST) > 0:
        past = f"makes a run {over} bytes past the {RUN_AT_MOST} one carries"
        return UNLAID, f"not laid back there: the line of {log.file} {past}"
    lines = far(ask, machine, ASKED_WITHIN, *asked)
    try:
        said = [next(lines, ""), next(lines, None)]
    except UnreachedError as why:
        # Cut short after `laid`, the line lies there: this says only what was heard.
        unsaid = f"the machine didn't say it took the line of {log.file}, {why}"
        return UNLAID, f"not laid back there: {unsaid}"
    finally:
        lines.close()
    if said == [LAID, None]:
        return LAID, "laid back there"
    if said == [HELD, None]:
        return HELD, "held there already"
    return UNLAID, f"not laid back there: the machine didn't say it took the line of {log.file}"


@dataclass
class Far:
    """One machine reached in a pass: what it listed, and what its logs are fetched into."""

    ask: Ask
    machine: str
    listing: Listing
    scratch: Path
    # Every log the pass's machines listed, whose headers are laid beside the first fetched.
    stubs: list[Log]
    # When this machine's time in the pass is up.
    until: float
    # What becomes of each of its logs, by the log's name there.
    became: dict[str, tuple[str, str]]
    # How many logs it has fetched, or tried to, and how many running it failed to send.
    fetched: int = 0
    missed: int = 0
    # The sessions still running here that letting this machine go ends.
    ends: frozenset[str] = frozenset()
    # What became of each line written, on the machine itself, by its log's name.
    back: dict[str, str] = field(default_factory=dict)

    def later(self) -> str | None:
        """Say why the rest of this machine's logs wait for the next pass, or nothing."""
        if self.ask.at_most and self.fetched >= self.ask.at_most:
            return f"a pass fetches {self.ask.at_most} from a machine"
        if time.monotonic() > self.until:
            return f"a pass gives a machine {MACHINE_WITHIN / 60:.0f} minutes"
        return None

    def judge(self, logs: list[Log], kept: dict[str, About], roster: Roster) -> None:
        """Say what becomes of each of these logs by what the machine kept of its session."""
        for log in logs:
            of = kept.get(log.session, About())
            # On a machine being let go every log has ended.
            leaving = self.ask.leaving
            lives = None if leaving else has_ended(log, of, self.listing.now, self.ask.told)
            if lives is None and (why := self.later()):
                lives = (LATER, why)
            self.became[log.name] = lives or self.bring(log, of)
            roster.keep(log, *self.became[log.name])

    def bring(self, log: Log, kept: About) -> tuple[str, str]:
        """Fetch one ended log, write its line, lay it back there, and let the log go."""
        ask = self.ask
        if not self.fetched:
            laid(self.stubs, self.scratch / "sessions/beside")
        self.fetched += 1
        state = self.scratch / "state"
        brought = self.scratch / "sessions/brought" / log.file
        brought.parent.mkdir(parents=True, exist_ok=True)
        files = [brought]
        try:
            if why := self.sent(log, brought):
                return UNSENT, why
            records = {"quest-workflow/sessions": kept.record}
            records["mesh-workflow/presence"] = kept.presence
            for folder, held in records.items():
                if held is not None:
                    files.append(state / folder / f"{log.session}.json")
                    files[-1].parent.mkdir(parents=True, exist_ok=True)
                    files[-1].write_bytes(held)
            lies = f"{self.listing.folder}/{log.name}"
            # What still ran here was ended by whoever lets the machine go.
            by = ask.by if log.session in self.ends else None
            did, why, line = write(ask, Brought(self.machine, lies, brought, state, by))
            # A machine being let go takes its humus with it.
            if did != WROTE or ask.leaving:
                return did, why
            self.back[log.name], back = lay_back(ask, self.machine, log, line)
            return did, f"{why}, {back}"
        finally:
            for file in files:
                file.unlink(missing_ok=True)

    def sent(self, log: Log, into: Path) -> str | None:
        """Fetch one log, or say why it wasn't sent.

        A run that fails where the ask before it answered is that log's to answer for, one
        too slow to send in its time or cut off as it came; the machine is out of reach
        only where the next fails too.
        """
        try:
            why = fetch(self.ask, self.machine, log, into)
        except UnreachedError as lost:
            self.missed += 1
            if self.missed > 1:
                raise
            return f"the machine didn't send it: {lost}"
        self.missed = 0
        return why


def judged(
    ask: Ask, machine: str, listing: Listing, known: Known, roster: Roster
) -> tuple[dict[str, tuple[str, str]], list[Log]]:
    """Say what becomes of each log by what is known here, and give the rest, newest first.

    Whether one of the rest has ended is the machine's to say of what it kept.
    """
    held = known.held.get(machine, set())
    became: dict[str, tuple[str, str]] = {}
    ended: list[Log] = []
    for log in sorted(listing.logs, key=lambda log: log.written, reverse=True):
        if (log.file, log.size) in held:
            became[log.name] = (HELD, "the humus has its line")
        elif was := roster.of(log):
            became[log.name] = was
        elif passed := known.passes_over(machine, log):
            became[log.name] = passed
            # Kept only on this machine's own word: what another lists is judged each pass.
            if passed == (MOVED, HERE):
                roster.keep(log, *passed)
        # On a machine being let go none is waited on to settle.
        elif not ask.leaving and listing.now - log.written < ask.settled:
            became[log.name] = (UNSETTLED, "its log was written too lately to have ended")
        # Judged each pass by the bound it was given, and asked nothing about.
        elif log.size > ask.longest:
            long = f"its log is {log.size} bytes, past the {ask.longest} a pass fetches"
            became[log.name] = (TOO_LONG, long)
        else:
            ended.append(log)
    return became, ended


@contextlib.contextmanager
def scratch(state: Path) -> Iterator[Path]:
    """Make what a pass fetches into, held under a lock until the pass is done with it."""
    with tempfile.TemporaryDirectory(prefix=SCRATCH, dir=state) as root:
        held = os.open(root, os.O_RDONLY)
        try:
            fcntl.flock(held, fcntl.LOCK_EX)
            yield Path(root)
        finally:
            os.close(held)


def cleared(state: Path) -> None:
    """Take away what a gatherer that was stopped mid-pass left of what it fetched.

    A gatherer that goes on holds its folder's lock, which is asked of the folder itself and
    so answers the same whoever asks, in a fence or out of one. One made a moment ago may
    not have taken its lock yet, and is left for the next pass.
    """
    for left in state.glob(f"{SCRATCH}*"):
        try:
            held = os.open(left, os.O_RDONLY)
        except OSError:
            continue
        try:
            if time.time() - os.fstat(held).st_mtime < SLACK:
                continue
            fcntl.flock(held, fcntl.LOCK_EX | fcntl.LOCK_NB)
            shutil.rmtree(left, ignore_errors=True)
        except OSError:
            continue
        finally:
            os.close(held)


def gathered(
    ask: Ask, machine: str, listing: Listing, known: Known, stubs: list[Log]
) -> list[Became]:
    """Gather one machine's ended logs, and say what became of each log it holds.

    The machine is asked about as many of its logs as one run carries, those are judged and
    the ended fetched, and then the next, so what it kept of sessions is held a run's worth
    at a time and `--at-most` counts only logs fetched.
    """
    roster = Roster.read(ask.state / f"{machine}.json", ask.necromass)
    became, waiting = judged(ask, machine, listing, known, roster)
    until = time.monotonic() + MACHINE_WITHIN
    ends = frozenset(session for session in known.runs if known.ends(machine, session))
    back: dict[str, str] = {}
    try:
        with scratch(ask.state) as root:
            reached = Far(ask, machine, listing, root, stubs, until, became, ends=ends, back=back)
            for run in in_runs(ask, [log.session for log in waiting]):
                logs, waiting = waiting[: len(run)], waiting[len(run) :]
                if why := reached.later():
                    became |= {log.name: (LATER, why) for log in logs}
                else:
                    reached.judge(logs, about(ask, machine, run), roster)
    except UnreachedError as why:
        for log in listing.logs:
            became.setdefault(log.name, (UNSENT, f"the machine went out of reach: {why}"))
    except OSError as why:
        fail(FAILED, "what is fetched of a machine's logs couldn't be written", str(why))
    finally:
        roster.write()
    return [
        Became(log.name, log.session, log.size, *became[log.name], back.get(log.name))
        for log in listing.logs
    ]


def gather(ask: Ask) -> list[From]:
    """Gather once from every machine this one made, and say what was done with each."""
    try:
        ask.state.mkdir(parents=True, exist_ok=True)
    except OSError as why:
        fail(FAILED, "what is kept of machines' logs couldn't be written", str(why))
    cleared(ask.state)
    try:
        names = made(ask)
    except FailedError as failed:
        # The node didn't answer, so no machine was asked anything.
        failed.unasked = True
        raise
    listings: dict[str, Listing] = {}
    machines: list[From] = []
    for machine in names:
        try:
            listings[machine] = listed(ask, machine)
        except UnreachedError as why:
            machines.append(From(machine, reached=False, why=str(why)))
    if not listings:
        return sorted(machines, key=lambda one: one.machine)
    known = Known.read(ask, listings)
    stubs = [log for listing in listings.values() for log in listing.logs]
    for machine, listing in listings.items():
        logs = gathered(ask, machine, listing, known, stubs)
        machines.append(From(machine, reached=True, logs=logs, untaken=listing.untaken))
    return sorted(machines, key=lambda one: one.machine)


def in_words(machines: list[From]) -> str:
    """Say a pass for a person: each line written, what was left and why, then the counts."""
    said: list[str] = []
    for one in machines:
        if not one.reached:
            said.append(f"unreached  {one.machine}  {one.why}")
            continue
        said += [
            f"{log.did}  {log.session}  {one.machine}  {log.why}"
            for log in one.logs
            if log.did not in {HELD, LIVES}
        ]
        wrote = sum(log.did == WROTE for log in one.logs)
        unlaid = sum(log.laid == UNLAID for log in one.logs)
        left = f", {unlaid} not laid back there" if unlaid else ""
        left += f", {one.untaken} files not named as a log is" if one.untaken else ""
        said.append(f"{one.machine}  {len(one.logs)} logs, {wrote} lines written{left}")
    return "\n".join(said) if said else "no machine this one made"


def tell(ask: Ask, machines: list[From]) -> None:
    """Print a pass's answer in the form asked for, at once."""
    if ask.as_json:
        answer = {"schema": "necromass.gathered/1", "machines": [asdict(one) for one in machines]}
        print(json.dumps(answer, ensure_ascii=True), flush=True)
    else:
        print(in_words(machines), flush=True)


def owed(ask: Ask, machines: list[From]) -> list[str]:
    """Say what letting go the machines named would lose, each that still owes a line.

    A session the node lists as running on no machine it names may run on this one, so its
    log is owed; and a machine that lists no log, though the humus holds its lines or the
    node lists a session on it, is one whose logs this run wasn't shown.
    """
    found = {one.machine: one for one in machines}
    said: list[str] = []
    for machine in sorted(set(ask.machines)):
        one = found.get(machine)
        if one is None:
            said.append(f"{machine} is no machine this one made")
        elif not one.reached:
            said.append(f"{machine} wasn't reached")
        elif not one.logs:
            if machine in lines_held(ask.humus) or machine in running(ask).values():
                said.append(f"{machine} lists no log, though one is known of there")
        else:
            if left := sum(log.did not in NONE_OWED for log in one.logs):
                said.append(f"{machine} holds {left} logs with no line here")
            if left := sum(log.did == LIVES and log.why.endswith(UNNAMED) for log in one.logs):
                said.append(f"{machine} holds {left} logs the node lists on no machine it names")
    return said


class RefusedError(ConnectionError):
    """A node that answered the watch with a refusal, and the code it gave."""

    def __init__(self, code: str) -> None:
        """Say it as why the node isn't watched."""
        super().__init__(f"the node refused the watch: {plain(code)}")


@dataclass(frozen=True)
class End:
    """An end the node told of: when its pass is due, where it was, and whose.

    One of no session is a machine a pass of them all didn't finish with.
    """

    due: float
    machine: str
    session: str | None
    # Whether it stood ended as the watch opened, when a pass may have its line already.
    stood: bool = False
    # How many passes it has had.
    tries: int = 0

    @property
    def what(self) -> str:
        """Say what it is."""
        return "an end the node told of" if self.session else "a machine a pass wasn't done with"

    @property
    def whose(self) -> str:
        """Say which it is: the session and where, or the machine."""
        return f"{self.session} on {self.machine}" if self.session else self.machine


class Node:
    """The node's interface, watched for sessions that end on other machines."""

    def __init__(self, path: Path) -> None:
        """Dial the node and ask it to tell each session's state and machine as they move."""
        self.where: dict[str, str] = {}
        # The sessions told as ended, so one that then goes is told once.
        self.told: set[str] = set()
        # Whether the node has answered the watch with what it holds.
        self.watched = False
        self.unread = b""
        self.link = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        # A node that is there and takes no call is one that isn't there.
        self.link.settimeout(DIALS_AGAIN)
        try:
            self.link.connect(str(path))
            watch = {"id": 1, "ask": "watch", "kind": "session", "when": ["state", "machine"]}
            self.link.sendall(json.dumps(watch).encode() + b"\n")
        except OSError:
            self.link.close()
            raise

    def close(self) -> None:
        """Hang up."""
        self.link.close()

    def ended_on(self, wait: float) -> set[tuple[str, str, bool]]:
        """Wait at most this long, and give each session that ended or went, by its machine.

        It raises where the node hung up or refused the watch, so whoever watches dials again.
        """
        readable, _, _ = select.select([self.link], [], [], max(wait, 0.0))
        if not readable:
            return set()
        heard = self.link.recv(1 << 16)
        if not heard:
            raise ConnectionError(HUNG_UP)
        *whole, self.unread = (self.unread + heard).split(b"\n")
        ended: set[tuple[str, str, bool]] = set()
        for line in whole:
            ended |= self._ends_said(line)
        return ended

    def _ends_said(self, line: bytes) -> set[tuple[str, str, bool]]:
        """Read one answer of the watch, and give each end it tells.

        Each is the machine, the session, and whether it stood ended as the watch opened.
        """
        try:
            answer = json.loads(line)
        except ValueError, RecursionError:
            return set()
        if (refused := within(answer, "error")) is not None:
            raise RefusedError(words(within(refused, "code")) or "with no code")
        # The first answer holds every session as it stands, and each after it only what
        # moved: a session's machine is said once and when it moves.
        first = isinstance(within(answer, "records"), list)
        moved = _each(within(answer, "records")) + _each(within(answer, "changed"))
        ended = {end for record in moved if (end := self._ended(record, first=first))}
        ended |= {end for gone in _each(within(answer, "gone")) if (end := self._went(gone))}
        if first and not self.watched:
            self.watched = True
            said = f"the node is watched, and lists {len(self.where)} sessions with a machine"
            print(said, file=sys.stderr, flush=True)
        return ended

    def _ended(self, record: object, *, first: bool) -> tuple[str, str, bool] | None:
        """Keep where a record says its session is, and give its end where it tells one.

        Only of a session keyed as pi names one, on a machine named as one is: what the node
        relays of either may be another machine's word, and is said here.
        """
        key = words(within(record, "key"))
        if key is None or not KEY.fullmatch(key):
            return None
        if (on := words(within(record, "machine"))) and MACHINE.fullmatch(on):
            self.where[key] = on
        state = within(record, "state")
        if key in self.where and state == "ended" and key not in self.told:
            self.told.add(key)
            return self.where[key], key.removeprefix("session:"), first
        # One that runs again may end again, and is told again.
        if state not in {None, "ended"}:
            self.told.discard(key)
        return None

    def _went(self, gone: object) -> tuple[str, str, bool] | None:
        """Forget a session the node no longer lists, and give its end unless it was told."""
        if not isinstance(gone, str) or gone not in self.where:
            return None
        on = self.where.pop(gone)
        if gone in self.told:
            self.told.discard(gone)
            return None
        return on, gone.removeprefix("session:"), False


def _each(value: object) -> list[object]:
    """Give a list's items, or none where it isn't one."""
    return value if isinstance(value, list) else []


def lined(humus: Path) -> dict[str, set[str]]:
    """Name each session the humus has a line for, under each machine."""
    return {
        machine: {found.group(1) for file, _ in lines if (found := LOG.fullmatch(file))}
        for machine, lines in lines_held(humus).items()
    }


def unfinished(one: From | None, session: str | None) -> str | None:
    """Say why a pass left an end's line unwritten for now, or nothing where it is settled.

    Of no session, it says why a pass isn't done with the machine: it wasn't reached, or
    logs of it were left for later or unsent.
    """
    # A machine that is none of this one's was asked nothing, and nothing is said of it.
    if one is None:
        return None
    if not one.reached:
        return f"its machine wasn't reached: {one.why}"
    if session is None:
        return next((log.why for log in one.logs if log.did in {LATER, UNSENT}), None)
    unsettled = (log.why for log in one.logs if log.session == session and log.did in AGAIN)
    return next(unsettled, None)


@dataclass
class Watch:
    """The watch as it goes: when every machine is due, the ends waiting, and the node."""

    ask: Ask
    socket: Path
    # When a pass of every machine is due: at once, then a day after each.
    due: float
    ends: list[End] = field(default_factory=list)
    node: Node | None = None
    # Why the node isn't watched, as last said, so a reason that stands is said once.
    unwatched: str | None = None
    # The machines a pass has named as this one's, so an end on one since let go is said.
    made: set[str] = field(default_factory=set)
    # What a pass the node didn't answer for failed on, as last said, so one that stands
    # while the node is gone is said once.
    unanswered: tuple[str, str] | None = None
    # Whether the last pass of every machine reached none of several, which is said once.
    dark: bool = False

    def step(self) -> None:
        """Make the pass that is due, or wait for the node to tell of an end."""
        now = time.monotonic()
        if self.due <= now:
            machines, after = self.passed(self.ask)
            self.due = time.monotonic() + after
            if machines is not None:
                # A machine it isn't done with is tried as an end is: this pass was the first.
                self.ends = [end for end in self.ends if end.session is not None]
                again = [one.machine for one in machines if unfinished(one, None)]
                self.ends += [End(self.settles(), machine, None, tries=1) for machine in again]
        elif ripe := [end for end in self.ends if end.due <= now]:
            self.ends = [end for end in self.ends if end.due > now]
            self.ends += self.tried(ripe)
        else:
            self.hear(min([self.due, *(end.due for end in self.ends)]) - now)

    def passed(self, ask: Ask) -> tuple[list[From] | None, float]:
        """Gather and say what was done, or say what failed the pass and give nothing.

        With it, how long after this a pass of every machine would be due.
        """
        try:
            machines = gather(ask)
        except FailedError as failed:
            said = (failed.what, failed.why) if failed.unasked else None
            if said is None or said != self.unanswered:
                failed.say()
            self.unanswered = said
            # A node that didn't answer was asked for no machine, so asking it again holds
            # none from being let go.
            return None, ask.paces.dials if failed.unasked else ask.paces.again
        self.unanswered = None
        if machines or not ask.machines:
            tell(ask, machines)
        self.made |= {one.machine for one in machines}
        if not ask.machines:
            self.reaches(machines)
        return machines, ask.paces.daily

    def reaches(self, machines: list[From]) -> None:
        """Say, once while it stands, that a pass of every machine reached none of several.

        One machine out of reach is its own, and said in its pass. Every one of several is
        this machine's to mend, or the node's, so it is said as a failure is, and the watch
        goes on: its restart would ask them all again at once.
        """
        dark = len(machines) > 1 and not any(one.reached for one in machines)
        if dark and not self.dark:
            none = f"x none of the {len(machines)} machines this one made was reached"
            print(
                f"{none}\n  {machines[0].machine}: {machines[0].why}", file=sys.stderr, flush=True
            )
        self.dark = dark

    def settles(self) -> float:
        """Give when a log written now has settled, and a little past for the two clocks."""
        return time.monotonic() + self.ask.settled + min(self.ask.settled, SLACK)

    def tried(self, ripe: list[End]) -> list[End]:
        """Gather from the machines these ends were told on, and give those to try again.

        From those machines alone, since an ask holds a machine from going. An end that
        stood as the watch opened is passed by where the humus has its session's line under
        that machine, which the pass before the watch wrote.
        """
        machines: list[From] | None = []
        try:
            if any(end.stood for end in ripe):
                has = lined(self.ask.humus)
                ripe = [
                    end
                    for end in ripe
                    if not end.stood or end.session not in has.get(end.machine, set())
                ]
        except FailedError as failed:
            failed.say()
            machines = None
        if ripe and machines is not None:
            where = sorted({end.machine for end in ripe})
            told = frozenset(end.session for end in ripe if end.session)
            machines, _ = self.passed(replace(self.ask, machines=where, told=told))
        return self.again(ripe, machines)

    def again(self, ripe: list[End], machines: list[From] | None) -> list[End]:
        """Give the ends whose pass didn't reach the machine or the log, to try once more.

        One that has had its passes is said, and left to the daily pass; so is one whose
        machine a pass had named as this one's and the node names no longer.
        """
        by = {one.machine: one for one in machines or []}
        more: list[End] = []
        for end in ripe:
            why = unfinished(by.get(end.machine), end.session) if machines is not None else FAILING
            if why and end.tries + 1 < TRIES:
                more.append(replace(end, due=self.settles(), stood=False, tries=end.tries + 1))
            elif why:
                said = f"{end.what} is left to the daily pass: {end.whose}, {plain(why)}"
                print(said, file=sys.stderr, flush=True)
            elif end.session and self.let_go(end.machine, machines):
                said = f"{end.what} found its machine let go: {end.whose}"
                print(said, file=sys.stderr, flush=True)
        return more

    def let_go(self, machine: str, machines: list[From] | None) -> bool:
        """Say whether a pass asked for a machine found the node naming it no longer."""
        named = machines is not None and any(one.machine == machine for one in machines)
        return machines is not None and not named and machine in self.made

    def hear(self, wait: float) -> None:
        """Wait at most this long for the node to tell of ends, dialling it where it's gone."""
        try:
            self.node = self.node or Node(self.socket)
            heard = self.node.ended_on(wait)
            if self.node.watched:
                self.unwatched = None
            self.ends += [End(self.settles(), *end) for end in sorted(heard)]
        except OSError as why:
            if str(why) != self.unwatched:
                self.unwatched = str(why)
                print(f"the node isn't watched: {why}", file=sys.stderr, flush=True)
            if self.node is not None:
                self.node.close()
            self.node = None
            # Nothing but the node's coming back ends this wait, and it says nothing of when:
            # the passes due still come due meanwhile.
            time.sleep(min(self.ask.paces.dials, max(wait, 0.0)))


def watch(ask: Ask) -> NoReturn:
    """Gather as it starts, as the node tells of an end elsewhere, and once a day."""
    if ask.node is None:
        fail(USAGE, "necromass-gather was asked wrongly", "watch takes --node, the node's socket")
    watching = Watch(ask, ask.node, time.monotonic())
    while True:
        watching.step()


class Asked(argparse.ArgumentParser):
    """The command line, answering help and a wrong ask as every command here does."""

    def format_help(self) -> str:
        """Give the help as written above, rather than argparse's own."""
        return HELP

    def error(self, message: str) -> NoReturn:
        """End a wrong ask with the usage exit."""
        fail(USAGE, "necromass-gather was asked wrongly", message, "necromass-gather --help")


def a_machine(named: str) -> str:
    """Read a machine's name, which is a folder of the humus and never a way out of it."""
    if not MACHINE.fullmatch(named):
        raise ValueError(named)
    return named


def a_who(named: str) -> str:
    """Read who lets a machine go, which a line names and necromass takes for no flag."""
    if not WHO.fullmatch(named):
        raise ValueError(named)
    return named


def a_count(named: str) -> int:
    """Read a count, which is never less than nothing."""
    if (count := int(named)) < 0:
        raise ValueError(named)
    return count


def asked(arguments: list[str]) -> Ask:
    """Read what the command line asks for."""
    home = Path.home()
    state = Path(os.environ.get("XDG_STATE_HOME") or home / ".local/state")
    ask = Asked(prog="necromass-gather")
    ask.add_argument("command", nargs="?", choices=["once", "watch"], default="once")
    ask.add_argument("machines", nargs="*", type=a_machine)
    ask.add_argument("--humus", type=Path, default=state / "humus")
    ask.add_argument("--state", type=Path, default=state / "necromass/gathered")
    ask.add_argument("--sessions", type=Path, default=home / ".pi/agent/sessions")
    ask.add_argument("--made-by", type=a_machine, default=socket.gethostname().split(".", 1)[0])
    ask.add_argument("--settled", type=float, default=10.0)
    ask.add_argument("--at-most", type=a_count, default=25)
    ask.add_argument("--longest", type=a_count, default=1024)
    ask.add_argument("--leaving", action="store_true")
    ask.add_argument("--by", type=a_who)
    ask.add_argument("--node", type=Path)
    ask.add_argument("--mycelium", default="mycelium")
    ask.add_argument("--necromass", default="necromass")
    ask.add_argument("--format", choices=["text", "json"], default="text")
    ask.add_argument("--json", dest="format", action="store_const", const="json")
    ask.add_argument("--version", action="version", version=f"necromass-gather {VERSION}")
    # A test's alone: how long the watch waits to dial again, after a pass that failed, and
    # between its passes of every machine, in seconds.
    paces = ("--dials-again", DIALS_AGAIN), ("--again-after", AGAIN_AFTER), ("--daily-after", DAILY)
    for pace, unless_said in paces:
        ask.add_argument(pace, type=float, default=unless_said, help=argparse.SUPPRESS)
    read = ask.parse_args(arguments)
    if read.command == "watch" and read.machines:
        ask.error("watch gathers from every machine this one made, and takes none by name")
    if read.leaving and (read.command != "once" or not read.machines):
        ask.error("--leaving is of machines named to `once`, since it ends what runs on them")
    if bool(read.by) != read.leaving:
        ask.error("--by says who lets a machine go: it goes with --leaving, and that with it")
    try:
        script = spare((Path(__file__).resolve().parent / "far.sh").read_text(encoding="utf-8"))
    except OSError as why:
        fail(FAILED, "what a machine is asked couldn't be read", str(why))
    # Named by the program it is, so what is kept of a log it failed on is kept alike
    # whether it was named by a word or by its path.
    found = shutil.which(read.necromass)
    return Ask(
        read.command,
        read.machines,
        read.humus,
        read.state,
        read.sessions,
        read.made_by,
        read.settled * 60,
        # A machine being let go is read whole.
        0 if read.leaving else read.at_most,
        read.longest << 20,
        read.node,
        read.mycelium,
        str(Path(found).resolve()) if found else read.necromass,
        as_json=read.format == "json",
        script=script,
        paces=Paces(read.dials_again, read.again_after, read.daily_after),
        leaving=read.leaving,
        by=read.by,
    )


def stopped(number: int, _frame: FrameType | None) -> NoReturn:
    """End as a signal asks, by the road that lets go of what a pass fetched."""
    sys.exit(128 + number)


def main(arguments: list[str]) -> int:
    """Gather once, or watch and gather as sessions end."""
    signal.signal(signal.SIGTERM, stopped)
    try:
        ask = asked(arguments)
        if ask.command == "watch":
            watch(ask)
        machines = gather(ask)
        # Worked out before anything is said, so no reader that closed decides how this ends.
        said = owed(ask, machines) if ask.leaving else []
        try:
            tell(ask, machines)
        except BrokenPipeError:
            if not said:
                raise
            # Nobody reads the answer, and what is owed is still said, by how this ends.
            os.dup2(os.open(os.devnull, os.O_WRONLY), sys.stdout.fileno())
        if said:
            fail(OWED, "a machine being let go would take a line with it", "\n  ".join(said))
    except FailedError as failed:
        failed.say()
        return failed.code
    return 0


if __name__ == "__main__":
    # A reader that closed, as `head` does, ends it quietly.
    with contextlib.suppress(BrokenPipeError):
        sys.exit(main(sys.argv[1:]))
