"""Bring home the necromass of each cell that ended on a machine this one made.

A machine another made keeps its own session logs and, where it sweeps, its own humus, which
goes with it when it is given back. So the machine that made it writes each of its ended
cells' lines here, under that machine's name, `<humus>/<machine>/<day>.jsonl`, where the
humus outlives it: it asks the machine which logs it holds, fetches each ended one it has no
line for, with the harness's record and presence of its session, and has `necromass write`
make the line of it, told where the log lies there. The log is read and let go; only its
line is kept.

Everything is asked over the node's run, `mycelium run --need machine=<name>`, of the
machine's own login, with the one script beside this, far.sh. So no program is laid on the
machine, and one made before this was written is read like any other. A run asked from a
hold is held by the node to 8,192 bytes, its whole command, that script among its words; one
a unit of the account's asks isn't, and this holds itself to the same wherever it runs. So
the script goes without its comments and what is asked about many sessions goes in as many
runs as it takes.

A line written is laid back, once, in the humus of the machine its cell ended on, where the
next cell on its quest there reads it as it starts: that machine's own line, in its own
folder, and never another's. It goes as one word of the same run that finds whether the
machine holds it already, so a line that run has no room for isn't laid, and neither is one
for a machine gone out of reach by then; each is said in that pass and never tried again.

What a machine answers is a stranger's text. A log is taken only by a name pi gives one, a
size and a time only as digits, a record only as base64, and none of it reaches a shell
here; a log longer than `--longest` is passed over and said, and what it holds past the size
it was listed at is refused before it is held, so nothing it sends swells in memory. Its
line is filed under its own machine's folder alone, as that machine's word, and what it
chose of the words said here is said with nothing a terminal acts on.

A session has ended there when the node here lists it as running nowhere, its log has settled,
and one of three holds: the harness's record it kept closed since the log's last write for a
reason that ends its pi, the node itself said it ended or went, or the log has been quiet a
day. One parked is dormant and is left. One that moved gets no line where it left: a session
the node still runs elsewhere, one whose log this machine holds, any but the longest copy of
a log among the machines a pass reads, and one the humus has a line for under another
machine at that length or longer. Only the second is kept for good, being this machine's own
word; the rest are another machine's, and are judged again each pass. So a machine that
lists a longer log under another's session keeps that session's line unwritten for as long
as it does, and a pass of machines named compares those alone, and the humus.

`--leaving` is for a machine about to be let go, which takes its logs with it: every log
there gets its line now, a parked session's and one nothing says has ended too, and so does
a session still running there, whose line names who let the machine go where `--by` says.
Nothing is laid back on it.

`watch` is how it runs unasked: it gathers from every machine as it starts and once a day,
which is the fail-safe for an end the node never told, and whenever the node says a session
on another machine has ended or gone it gathers from that machine alone, once that log has
had time to settle. Each ask of a machine counts there as use, which holds an empty machine
from being let go for a while, so a machine nothing ended on is asked nothing between the
daily passes. The settle is ten minutes unless said, inside the time a node keeps an empty
machine it made; a session that ends on a machine let go sooner leaves no line. Nothing here
starts a session or asks anything of a person.

Long because it is a command with no build and no library, the one file its package runs, as
necromass is beside it, so asking a machine, judging an end, filing what is passed over and
watching the node can't be files of their own.
"""

from __future__ import annotations

import argparse
import base64
import binascii
import contextlib
import itertools
import json
import os
import re
import select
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
    from collections.abc import Generator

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
  necromass-gather once --leaving a-machine
                             every log there, as before
                             it is let go for good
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
  --by <who>                 --leaving: who lets them go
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
    written, or a program it runs couldn't be
  64 asked wrongly
"""

VERSION = 1
FAILED = 1
USAGE = 64

# A log as pi names one, beneath its sessions folder or one folder down: when it began, then
# its session's id. Nothing else a machine lists is taken for a log.
SESSION = r"[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}"
STAMP = r"\d{4}-\d\d-\d\dT\d\d-\d\d-\d\d-\d{3}Z"
LOG = re.compile(rf"(?:[A-Za-z0-9_-][A-Za-z0-9._-]*/)?{STAMP}_({SESSION})\.jsonl")
LISTED = re.compile(r"log (\d{1,15}) (\d{1,12}) (\S+)")
BEGAN = re.compile(r'"timestamp":"(\d{4}-\d\d-\d\dT[\d:.]{8,15}(?:Z|[+-]\d\d:\d\d))"')
PARENT = re.compile(rf'"parentSession":"[^"\\]*_({SESSION})\.jsonl"')
FOLDER = re.compile(r"home (/[A-Za-z0-9._/-]+)")
CLOCK = re.compile(r"now (\d{1,12})")
ABOUT = re.compile(rf"about ({SESSION})")
KEPT = re.compile(r"(sessions|presence) ([A-Za-z0-9+/=]*)")
FOUND = re.compile(r"log (\d{1,15}) (\d{1,12})")
# A day's file of the humus, as necromass names one.
DAY = re.compile(r"\d{4}-\d\d-\d\d\.jsonl")
# A machine's name, which is a folder of the humus and a word to the node, never more.
MACHINE = re.compile(r"[A-Za-z0-9][A-Za-z0-9._-]*")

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
# The longest line a machine's answer may hold: a record of a megabyte, as base64.
LINE_AT_MOST = 2 << 20
# The most logs a machine's listing may name, far past what one has held.
LISTED_AT_MOST = 20_000
# The most of a machine's own words said on one line here.
SAID_AT_MOST = 200
# The most bytes the node carries as one run's command at its worker socket, where a session
# in a hold asks, its words joined by spaces; a run past it is refused before it leaves. A
# unit of the account's asks at the node's own socket, which refuses nothing at that size,
# and holds itself to this all the same: one number, the smaller road's. So each ask is
# counted as the node counts it, the script included, and what wouldn't fit one run is asked
# in more or not at all. A line laid back goes as one word of one run, the only way in a run
# has, so it has what that run's other words leave of this.
RUN_AT_MOST = 8192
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
UNSENT = "unsent"
FOR_GOOD = frozenset({MOVED, TOO_LONG, UNREAD})
# What became of a line written, on the machine its cell ended on: laid back there, held
# there already, or neither.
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


def fail(code: int, what: str, why: str, attempt: str | None = None) -> NoReturn:
    """End saying what failed, why, and what to try, in that order."""
    print(f"x {what}\n  {why}", file=sys.stderr)
    if attempt:
        print(f"  try  {attempt}", file=sys.stderr)
    sys.exit(code)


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


@dataclass
class About:
    """What a machine kept of a session: its record, its presence, and a park's mark."""

    record: bytes | None = None
    presence: bytes | None = None
    parked: bool = False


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
    # Whether the machines named are being let go, and who lets them go.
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
class From:
    """What a pass did with one machine: each of its logs, or why it wasn't reached."""

    machine: str
    reached: bool
    why: str | None = None
    logs: list[Became] = field(default_factory=list)


def outcome(words: list[str], seconds: float, whose: str) -> subprocess.CompletedProcess[str]:
    """Run to its end one of the two programs this is given, and give what it said."""
    try:
        return subprocess.run(  # noqa: S603 a program named to this, its words checked here
            words, capture_output=True, text=True, errors="replace", check=False, timeout=seconds
        )
    except (OSError, subprocess.TimeoutExpired) as why:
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
        session: words(within(row, "machine")) or "a machine unnamed"
        for row in (rows if isinstance(rows, list) else [])
        if (session := words(within(row, "id"))) and within(row, "state") != "ended"
    }


def held_here(sessions: Path) -> set[str]:
    """Name each session this machine holds a log of, which its own sweep answers for."""
    logs = [*sessions.glob("*.jsonl"), *sessions.glob("*/*.jsonl")]
    return {found.group(1) for log in logs if (found := LOG.fullmatch(log.name))}


def carried(command: list[str]) -> int:
    """Count a run's command as the node does: its words' bytes, joined by spaces."""
    return len(" ".join(command).encode())


def spare(script: str) -> str:
    """Give a script without its comments and blank lines, which no run need carry."""
    lines = [line for line in script.splitlines() if line.strip()]
    return "".join(f"{line}\n" for line in lines if not line.lstrip().startswith("#"))


def far(ask: Ask, machine: str, within_seconds: float, *asked: str) -> Generator[str]:
    """Ask a machine one thing of far.sh, and give each line it answers before its `end`.

    It is out of reach where the run fails, runs past its time, or ends without saying so.
    """
    words_sent = [ask.mycelium, "run", "--need", f"machine={machine}", "--"]
    words_sent += ["sh", "-c", ask.script, "far", *asked]
    try:
        run = subprocess.Popen(  # noqa: S603 the node's own command, with words checked here
            words_sent, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE
        )
    except OSError as why:
        fail(FAILED, "the node's command couldn't be run", f"{ask.mycelium}: {why}")
    late = threading.Timer(within_seconds, run.kill)
    late.start()
    ended = False
    try:
        if run.stdout is None:
            raise UnreachedError(SILENT)
        while line := run.stdout.readline(LINE_AT_MOST):
            if not line.endswith(b"\n"):
                raise UnreachedError(CUT_SHORT)
            said = line[:-1].decode("ascii", errors="replace")
            if said == "end":
                ended = True
                break
            yield said
    finally:
        run.kill()
        late.cancel()
        _, complaint = run.communicate()
    if not ended:
        complained = complaint.decode(errors="replace").strip().splitlines()
        raise UnreachedError(plain(complained[-1]) if complained else UNENDED)


def listed(ask: Ask, machine: str) -> Listing:
    """Ask a machine which logs it holds."""
    listing = Listing("", 0)
    for line in far(ask, machine, ASKED_WITHIN, "lists"):
        if found := FOLDER.fullmatch(line):
            listing.folder = found.group(1)
        elif found := CLOCK.fullmatch(line):
            listing.now = int(found.group(1))
        elif (found := LISTED.fullmatch(line)) and (named := LOG.fullmatch(found.group(3))):
            size, written = int(found.group(1)), int(found.group(2))
            if len(listing.logs) >= LISTED_AT_MOST:
                raise UnreachedError(OVERLISTED)
            listing.logs.append(Log(found.group(3), named.group(1), size, written))
        # What follows a log's line is of its header: when it began, and what it carries on.
        elif listing.logs and (found := BEGAN.fullmatch(line)):
            listing.logs[-1] = replace(listing.logs[-1], began=found.group(1))
        elif listing.logs and (found := PARENT.fullmatch(line)):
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
    """Ask a machine what it kept of each of these sessions, in as many runs as that takes."""
    kept: dict[str, About] = {}
    of: About | None = None
    lines = (far(ask, machine, ASKED_WITHIN, "about", *run) for run in in_runs(ask, sessions))
    for line in itertools.chain.from_iterable(lines):
        if found := ABOUT.fullmatch(line):
            # Only of a session asked about, so it says no more than was asked for.
            of = kept.setdefault(found.group(1), About()) if found.group(1) in sessions else None
        elif of is not None and line == "parked":
            of.parked = True
        elif of is not None and (found := KEPT.fullmatch(line)):
            try:
                held = base64.b64decode(found.group(2), validate=True)
            except binascii.Error:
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
    lines = far(ask, machine, SENT_WITHIN, "bytes", log.name, str(log.size))
    first = next(lines, "")
    found = FOUND.fullmatch(first)
    if found is None:
        lines.close()
        return "it is gone from there" if first == "gone" else "the machine sent no log"
    if int(found.group(1)) < log.size or (int(found.group(1)) > log.size and not ask.leaving):
        lines.close()
        return "it has been written since it was listed"
    reader = zstd.ZstdDecompressor()
    took = 0
    try:
        with into.open("wb") as kept:
            for line in lines:
                # Never more than a byte past what it listed, so a line that would swell
                # past that is refused before it is held.
                sent = base64.b64decode(line, validate=True)
                piece = reader.decompress(sent, log.size - took + 1)
                took += len(piece)
                if took > log.size or not (reader.needs_input or reader.eof):
                    return "the machine sent more than the log it listed"
                kept.write(piece)
    # A frame that ended before the machine stopped sending is no log of that size either.
    except (binascii.Error, zstd.ZstdError, EOFError) as why:
        return f"what the machine sent couldn't be read: {plain(str(why))}"
    finally:
        lines.close()
    if took != log.size:
        return "the machine sent less than the log it listed"
    os.utime(into, (log.written, log.written))
    return None


def has_ended(log: Log, kept: About, now: int, told: frozenset[str]) -> tuple[str, str] | None:
    """Say why a log's session hasn't ended, as what becomes of it and why, or nothing.

    The record's close, where it is from before the log's last write, is from before a
    resume and says nothing of this end. One the node said ended has, though nothing it kept
    says so, as one that died before it could write does.
    """
    try:
        record = json.loads(kept.record) if kept.record else None
    except ValueError, RecursionError:
        record = None
    closed = moment(within(record, "closedAt"))
    since = closed is not None and closed + SLACK >= log.written
    reason = words(within(record, "endReason")) if since else None
    if kept.parked or reason == "parked":
        return DORMANT, "it is parked, which is no end"
    if reason in ENDS or log.session in told or now - log.written >= UNKNOWN_QUIET:
        return None
    return UNSETTLED, "nothing says it ended, and its log was written within a day"


@dataclass
class Roster:
    """The logs of one machine passed over for good, each at the size it was judged at."""

    path: Path
    kept: dict[str, dict[str, object]] = field(default_factory=dict)
    changed: bool = False

    @classmethod
    def read(cls, path: Path) -> Roster:
        """Read what is kept of a machine, which is nothing before its first pass."""
        roster = cls(path)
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
        return (did, why or "") if one.get("bytes") == log.size and did in FOR_GOOD else None

    def keep(self, log: Log, did: str, why: str) -> None:
        """Keep what became of a log, where it is for good."""
        if did in FOR_GOOD:
            self.kept[log.file] = {"bytes": log.size, "did": did, "why": why}
            self.changed = True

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
    here: set[str]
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
        if log.session in self.here:
            return MOVED, "this machine holds its log, and writes its line"
        # What runs on a machine being let go ends with it, and gets its line.
        if log.session in self.runs and not (self.leaving and self.runs[log.session] == machine):
            return LIVES, f"the node lists it on {self.runs[log.session]}"
        if (longer := self.longest[log.session][2]) != machine:
            return MOVED, f"a longer copy of its log lies on {longer}"
        for other, size in sorted(self.lined.get(log.session, {}).items()):
            if other != machine and size >= log.size:
                return MOVED, f"the humus has its line from {other}, where its log was as long"
        return None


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


@dataclass(frozen=True)
class Brought:
    """A log as it was fetched: where it lay, and where it and its records lie here."""

    machine: str
    lies: str
    log: Path
    state: Path


def write(ask: Ask, here: Brought, ended_by: str | None = None) -> tuple[str, str, Line | None]:
    """Have necromass write a fetched log's line, and say what became of it, why, and it."""
    asked = [ask.necromass, "write", str(here.log), "--machine", here.machine]
    asked += ["--state", str(here.state)]
    asked += ["--humus", str(ask.humus), "--lies", here.lies, "--format", "json"]
    asked += ["--ended-by", ended_by] if ended_by else []
    wrote = outcome(asked, SENT_WITHIN, "necromass")
    if wrote.returncode != 0:
        said = wrote.stderr.strip().splitlines()
        # Only a log it couldn't read is the log's own fault; the rest fails the pass.
        if wrote.returncode == FAILED and said and said[0] == "x the log couldn't be read":
            unread = " ".join(line.strip() for line in said[1:]) or "necromass said no more"
            return UNREAD, unread, None
        fail(FAILED, "necromass couldn't write a line", "\n  ".join(said) or "it said nothing")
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


def lay_back(ask: Ask, machine: str, log: Log, line: Line) -> tuple[str, str]:
    """Lay a line back, once, in the humus of the machine its cell ended on.

    It says whether the line lies there now, and how, in words that name the log where it
    doesn't: nothing lays that one again.
    """
    asked = ["lay", machine, line.day, log.file, str(log.size)]
    # What the run has left for the line, which goes as base64: three bytes in each four.
    left = RUN_AT_MOST - carried(["sh", "-c", ask.script, "far", *asked, ""])
    if len(line.text) > (room := max(left, 0) // 4 * 3):
        size = f"{len(line.text)} bytes, past the {room} its run has room for"
        return UNLAID, f"not laid back there, the line of {log.file} being {size}"
    sent = base64.b64encode(line.text.encode("ascii")).decode("ascii")
    try:
        said = list(far(ask, machine, ASKED_WITHIN, *asked, sent))
    except UnreachedError as why:
        unreached = f"the line of {log.file}, the machine out of reach: {why}"
        return UNLAID, f"not laid back there, {unreached}"
    if said == [LAID]:
        return LAID, "laid back there"
    if said == [HELD]:
        return HELD, "held there already"
    return UNLAID, f"not laid back there, the line of {log.file}, the machine not saying it was"


@dataclass
class Far:
    """One machine reached in a pass: what it listed, and what its logs are fetched into."""

    ask: Ask
    machine: str
    listing: Listing
    scratch: Path
    # What became of each line written, on the machine itself, by its log's name.
    laid: dict[str, str]

    def bring(self, log: Log, kept: About, ended_by: str | None = None) -> tuple[str, str]:
        """Fetch one ended log, write its line, lay it back there, and let the log go."""
        ask = self.ask
        if log.size > ask.longest:
            return TOO_LONG, f"its log is {log.size} bytes, past the {ask.longest} a pass fetches"
        state = self.scratch / "state"
        brought = self.scratch / "sessions/brought" / log.file
        brought.parent.mkdir(parents=True, exist_ok=True)
        files = [brought]
        try:
            if why := fetch(ask, self.machine, log, brought):
                return UNSENT, why
            records = {"quest-workflow/sessions": kept.record}
            records["mesh-workflow/presence"] = kept.presence
            for folder, held in records.items():
                if held is not None:
                    files.append(state / folder / f"{log.session}.json")
                    files[-1].parent.mkdir(parents=True, exist_ok=True)
                    files[-1].write_bytes(held)
            lies = f"{self.listing.folder}/{log.name}"
            here = Brought(self.machine, lies, brought, state)
            did, why, line = write(ask, here, ended_by)
            # A machine being let go takes its humus with it.
            if line is None or ask.leaving:
                return did, why
            self.laid[log.name], back = lay_back(ask, self.machine, log, line)
            return did, f"{why}, {back}"
        finally:
            for file in files:
                file.unlink(missing_ok=True)


def judged(
    ask: Ask, machine: str, listing: Listing, known: Known, roster: Roster
) -> tuple[dict[str, tuple[str, str]], list[Log]]:
    """Say what becomes of each log by what is known here, and give those left to fetch."""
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
            if log.session in known.here:
                roster.keep(log, *passed)
        elif listing.now - log.written < ask.settled:
            became[log.name] = (UNSETTLED, "its log was written too lately to have ended")
        elif ask.at_most and len(ended) >= ask.at_most:
            became[log.name] = (LATER, f"a pass fetches {ask.at_most} from a machine")
        else:
            ended.append(log)
    return became, ended


def gathered(
    ask: Ask, machine: str, listing: Listing, known: Known, stubs: list[Log]
) -> list[Became]:
    """Gather one machine's ended logs, and say what became of each log it holds."""
    roster = Roster.read(ask.state / f"{machine}.json")
    became, ended = judged(ask, machine, listing, known, roster)
    back: dict[str, str] = {}
    try:
        kept = about(ask, machine, [log.session for log in ended])
        with tempfile.TemporaryDirectory(prefix="necromass-gather-", dir=ask.state) as root:
            reached = Far(ask, machine, listing, Path(root), back)
            laid(stubs, reached.scratch / "sessions/beside")
            for log in ended:
                of = kept.get(log.session, About())
                # On a machine being let go every log has ended, and what still ran there
                # was ended by whoever lets it go.
                lives = None if ask.leaving else has_ended(log, of, listing.now, ask.told)
                by = ask.by if log.session in known.runs else None
                became[log.name] = lives or reached.bring(log, of, by)
                roster.keep(log, *became[log.name])
    except UnreachedError as why:
        for log in ended:
            became.setdefault(log.name, (UNSENT, f"the machine went out of reach: {why}"))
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
    listings: dict[str, Listing] = {}
    machines: list[From] = []
    for machine in made(ask):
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
        machines.append(From(machine, reached=True, logs=logs))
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
        missed = f", {unlaid} not laid back there" if unlaid else ""
        said.append(f"{one.machine}  {len(one.logs)} logs, {wrote} lines written{missed}")
    return "\n".join(said) if said else "no machine this one made"


def tell(ask: Ask, machines: list[From]) -> None:
    """Print a pass's answer in the form asked for, at once."""
    if ask.as_json:
        answer = {"schema": "necromass.gathered/1", "machines": [asdict(one) for one in machines]}
        print(json.dumps(answer, ensure_ascii=True), flush=True)
    else:
        print(in_words(machines), flush=True)


class Node:
    """The node's interface, watched for sessions that end on other machines."""

    def __init__(self, path: Path) -> None:
        """Dial the node and ask it to tell each session's state and machine as they move."""
        self.where: dict[str, str] = {}
        self.unread = b""
        self.link = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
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

    def ended_on(self, wait: float) -> set[tuple[str, str]]:
        """Wait at most this long, and give each session that ended or went, by its machine.

        It raises where the node hung up, so whoever watches dials again.
        """
        readable, _, _ = select.select([self.link], [], [], max(wait, 0.0))
        if not readable:
            return set()
        heard = self.link.recv(1 << 16)
        if not heard:
            raise ConnectionError(HUNG_UP)
        *whole, self.unread = (self.unread + heard).split(b"\n")
        ended: set[tuple[str, str]] = set()
        for line in whole:
            ended |= self._ends_said(line)
        return ended

    def _ends_said(self, line: bytes) -> set[tuple[str, str]]:
        """Read one answer of the watch, and give each end it tells: the machine, the session."""
        try:
            answer = json.loads(line)
        except ValueError, RecursionError:
            return set()
        ended: set[tuple[str, str]] = set()
        # The first answer holds every session as it stands, which a pass has just read, and
        # each after it only what moved: a session's machine is said once and when it moves.
        for record in _each(within(answer, "records")) + _each(within(answer, "changed")):
            key = words(within(record, "key"))
            if key and (on := words(within(record, "machine"))):
                self.where[key] = on
            if key in self.where and within(record, "state") == "ended":
                ended.add((self.where[key], key.removeprefix("session:")))
        for gone in _each(within(answer, "gone")):
            if isinstance(gone, str) and gone in self.where:
                ended.add((self.where.pop(gone), gone.removeprefix("session:")))
        return ended


def _each(value: object) -> list[object]:
    """Give a list's items, or none where it isn't one."""
    return value if isinstance(value, list) else []


def watch(ask: Ask) -> NoReturn:
    """Gather as it starts, as the node tells of an end elsewhere, and once a day."""
    if ask.node is None:
        fail(USAGE, "necromass-gather was asked wrongly", "watch takes --node, the node's socket")
    # When a pass of every machine is due: now, then a day after each.
    due = time.monotonic()
    # Each end the node told of, by when its log has settled: its machine and its session.
    ends: list[tuple[float, str, str]] = []
    node: Node | None = None
    while True:
        now = time.monotonic()
        if due <= now:
            tell(ask, gather(ask))
            due = time.monotonic() + DAILY
            continue
        if ripe := [end for end in ends if end[0] <= now]:
            ends = [end for end in ends if end[0] > now]
            # From the machines it ended on alone, since an ask holds a machine from going;
            # one that is none of this machine's is asked nothing, and nothing is said of it.
            where = sorted({machine for _, machine, _ in ripe})
            told = frozenset(session for _, _, session in ripe)
            if machines := gather(replace(ask, machines=where, told=told)):
                tell(ask, machines)
            continue
        wait = min([due, *(at for at, _, _ in ends)]) - now
        try:
            node = node or Node(ask.node)
            heard = node.ended_on(wait)
            # Once its log has settled, and a little past for the two clocks.
            settles = time.monotonic() + ask.settled + min(ask.settled, SLACK)
            ends += [(settles, machine, session) for machine, session in sorted(heard)]
        except OSError as why:
            print(f"the node isn't watched: {why}", file=sys.stderr, flush=True)
            if node is not None:
                node.close()
            node = None
            # Nothing but the node's coming back ends this wait, and it says nothing of when:
            # the passes due still come due meanwhile.
            time.sleep(min(DIALS_AGAIN, max(wait, 0.0)))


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
    ask.add_argument("--by")
    ask.add_argument("--node", type=Path)
    ask.add_argument("--mycelium", default="mycelium")
    ask.add_argument("--necromass", default="necromass")
    ask.add_argument("--format", choices=["text", "json"], default="text")
    ask.add_argument("--json", dest="format", action="store_const", const="json")
    ask.add_argument("--version", action="version", version=f"necromass-gather {VERSION}")
    read = ask.parse_args(arguments)
    if read.command == "watch" and read.machines:
        ask.error("watch gathers from every machine this one made, and takes none by name")
    if read.leaving and (read.command != "once" or not read.machines):
        ask.error("--leaving is of machines named to `once`, since it ends what runs on them")
    if read.by and not read.leaving:
        ask.error("--by says who lets a machine go, so it goes with --leaving")
    try:
        script = spare((Path(__file__).resolve().parent / "far.sh").read_text(encoding="utf-8"))
    except OSError as why:
        fail(FAILED, "what a machine is asked couldn't be read", str(why))
    return Ask(
        read.command,
        read.machines,
        read.humus,
        read.state,
        read.sessions,
        read.made_by,
        # A machine being let go is read whole and now.
        0.0 if read.leaving else read.settled * 60,
        0 if read.leaving else read.at_most,
        read.longest << 20,
        read.node,
        read.mycelium,
        read.necromass,
        as_json=read.format == "json",
        script=script,
        leaving=read.leaving,
        by=read.by,
    )


def main(arguments: list[str]) -> int:
    """Gather once, or watch and gather as sessions end."""
    ask = asked(arguments)
    if ask.command == "watch":
        watch(ask)
    tell(ask, gather(ask))
    return 0


if __name__ == "__main__":
    # A reader that closed, as `head` does, ends it quietly.
    with contextlib.suppress(BrokenPipeError):
        sys.exit(main(sys.argv[1:]))
