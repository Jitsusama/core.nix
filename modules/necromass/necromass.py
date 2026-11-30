"""Write a necromass for every pi session that has ended on this machine, and count a day's.

A necromass is what a cell leaves when it ends, one JSON line a program can read: which cell it
was, its hypha, when it was born and ended, how it ended, its turns, what it ate beside what its
part was expected to eat, what it landed, where its tip was, what it learnt and left undone in
its own words, and where its log lies. The humus is the folder of all of them, a file a day for
each machine, `<humus>/<machine>/<day>.jsonl`, by the day the cell ended.

A sweep reads the session logs and writes a line for each session that has ended and has none
yet. A session has ended when its log hasn't been written for a while, it isn't parked, no pi
host's roster holds it, and either its presence on the mesh or the harness's record says it
ended, or neither names a pi still running in this boot. One that neither knows at all has
ended once its log has been quiet a day, and so has one whose presence came from another
machine, unless that presence says so sooner. Dormancy isn't an end, so a parked session is
left alone. A session resumed and ended again gets a newer line, and a reader takes the newest
for a session. A log already read at its size isn't read again, so a sweep after the first is
cheap.
A session forked from another counts only its own entries, not the parent's it began with,
and names the parent as `before`.

The program fills everything but the cell's own words from three places: the log, the
harness's record of the session (its hypha and how it closed) and its presence (its address,
its landings and its trees, kept a month). The cell's words are its last act, a line in its
last message,

    necromass: {"learnt": ["..."], "undone": ["..."]}

which the sweep lifts, five lines of what it learnt and three left undone at most. A cell that
died with no last act still gets its line, with none.
"""

from __future__ import annotations

import argparse
import json
import math
import os
import re
import socket
import sys
import time
from dataclasses import dataclass, field
from datetime import UTC, datetime, timedelta
from functools import cached_property
from pathlib import Path
from typing import TYPE_CHECKING, NoReturn

if TYPE_CHECKING:
    from collections.abc import Iterator

HELP = """\
necromass  what each ended cell leaves, and a day's count

EXAMPLES
  necromass                  today: cells ended against
                             those that left a necromass
  necromass sweep            write one for every session
                             ended without, then count
  necromass count --day 2026-11-29
                             another day's count
  necromass count --json     the count, for a machine

COMMANDS
  count                      a day's count (the default)
  sweep                      write the missing, then count

OPTIONS
  --day <YYYY-MM-DD>         the day counted; today's unsaid
  --sessions <folder>        pi's session logs
  --state <folder>           the harness's state
  --humus <folder>           where every necromass is kept
  --machine <name>           this machine, as its lines say
  --settled <minutes>        how long a log goes unwritten
                             before its session has ended
  --format text|json         the form; --json is json
  -h, --help                 this
  --version                  its version

EXIT
  0 done, with any log it couldn't read said on stderr
  1 the humus couldn't be read or written
  64 asked wrongly · 66 the session logs aren't there
"""

# The line's own version, raised when a field changes what it means.
VERSION = 1
# The exits, from the one table every command keeps (docs/commands.md).
FAILED = 1
USAGE = 64
NOT_FOUND = 66
# How many lines of its own a cell's necromass carries at most.
LEARNT_AT_MOST = 5
UNDONE_AT_MOST = 3
# How far into a line its entry's own time is looked for, when the line is a tool's result
# nothing waits on: a message opens with its type, ids and time, and a result can run to
# megabytes that say nothing a necromass keeps.
OPENING = 400
# How far a record's close may sit before the log's last write and still be that write's
# close: the harness closes a session a moment after pi's last entry, never a minute before.
SLACK = timedelta(minutes=1)
# The reasons a record closes for that end its session's pi.
ENDS = frozenset({"quit", "signalled", "died"})
# How long a session must be quiet to have ended when nothing on this machine can say
# whether it runs, in seconds: a day.
UNKNOWN_QUIET = 24 * 3600.0
# How long a line of a cell's own words may run, in characters.
LINE_AT_MOST = 300

# How a tool's result opens, as pi writes a message: nowhere else does a line say so this
# early, whatever it quotes further in.
RESULT = '"message":{"role":"toolResult"'
STAMPED = re.compile(r'"timestamp":"([^"]+)"')
OWN_WORDS = re.compile(r"^necromass:\s*(\{.*\})\s*$", re.MULTILINE)
DOLLARS = re.compile(r"\$\s?(\d+(?:\.\d+)?)")
# The tree the work tool says it acted on: alone on its answer's first line after its mark,
# or as where a commit was recorded.
TREE_SAID = re.compile(r"\A\S (\S+)$|\bin (\S+) at [0-9a-f]{7,40}\b", re.MULTILINE)


def within(value: object, *keys: str) -> object:
    """Step into an object by `keys`, giving what sits there or nothing."""
    for key in keys:
        if not isinstance(value, dict):
            return None
        value = value.get(key)
    return value


def words(value: object) -> str | None:
    """Give a value when it's text."""
    return value if isinstance(value, str) else None


def figure(value: object) -> float:
    """Read a value as a number, nought when it isn't one a sum or a size can be."""
    if isinstance(value, bool) or not isinstance(value, int | float):
        return 0.0
    try:
        read = float(value)
    except OverflowError:
        return 0.0
    return read if math.isfinite(read) else 0.0


def each(value: object) -> list[object]:
    """Give a value's items when it's a list, none otherwise."""
    return value if isinstance(value, list) else []


def said(content: object) -> str:
    """Join the text of a message's content, which is text or blocks some of which are."""
    if isinstance(content, str):
        return content
    return "\n".join(text for block in each(content) if (text := words(within(block, "text"))))


def read_json(path: Path) -> object:
    """Read what a JSON file holds, or nothing when it isn't there or isn't whole."""
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except OSError:
        return None
    except ValueError:
        return None


def moment(stamp: object) -> datetime | None:
    """Read a log's or a record's time, in this machine's zone."""
    if not isinstance(stamp, str):
        return None
    try:
        return datetime.fromisoformat(stamp).astimezone()
    except ValueError:
        return None


def written(stamp: datetime | None) -> str | None:
    """Say a time as a line says it, to the second."""
    return stamp.isoformat(timespec="seconds") if stamp else None


def still_there(pid: int) -> bool:
    """Say whether a process is still there, by asking to signal it with nothing."""
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    except OSError:
        return True
    return True


def change(named: object) -> str | None:
    """Name a change as a landing does, `repository#number`, without its owner."""
    return named.rsplit("/", 1)[-1] if isinstance(named, str) and "#" in named else None


@dataclass
class Tip:
    """Where a cell last worked: the tree, its branch and the last commit it made."""

    tree: str | None = None
    branch: str | None = None
    commit: str | None = None

    def _at(self, tree: str | None) -> None:
        """Move to a tree, leaving behind the branch and commit of the one before."""
        if tree and tree != self.tree:
            self.tree, self.branch, self.commit = tree, None, None

    def asked(self, arguments: object) -> None:
        """Take the tree and branch a call of the work tool names."""
        self._at(words(within(arguments, "tree")))
        branch = words(within(arguments, "branch")) or words(within(arguments, "name"))
        self.branch = branch or self.branch

    def answered(self, text: str, details: object) -> None:
        """Take what the work tool answered: the tree it acted on, and a commit it made."""
        if tree := TREE_SAID.search(text):
            self._at(tree[1] or tree[2])
        self.commit = words(within(details, "commit")) or self.commit


@dataclass
class Reading:
    """What a session's log says of it, taken a line at a time."""

    folder: str | None = None
    born: str | None = None
    parent: str | None = None
    last: str | None = None
    title: str | None = None
    hypha: str | None = None
    turns: int = 0
    eaten: float = 0.0
    expected: float | None = None
    opened: bool = False
    landings: list[str] = field(default_factory=list)
    tip: Tip = field(default_factory=Tip)
    own: object = None
    # The calls whose results say something, by id: the tool called, and what it was asked.
    waiting: dict[str, tuple[str, object]] = field(default_factory=dict)

    def take(self, line: str) -> None:
        """Read one line of the log. One cut short says nothing, and the rest still does."""
        if RESULT in line[:OPENING] and not any(call in line for call in self.waiting):
            stamped = STAMPED.search(line[:OPENING])
            if stamped and not self._copied(stamped[1]):
                self.last = stamped[1]
            return
        try:
            entry = json.loads(line)
        except ValueError:
            return
        kind = within(entry, "type")
        stamp = words(within(entry, "timestamp"))
        if kind == "session" and self.born is None:
            self.folder = words(within(entry, "cwd"))
            self.born = stamp
            self.parent = words(within(entry, "parentSession"))
        if self._copied(stamp):
            return
        self.last = stamp or self.last
        if kind == "session_info":
            self.title = words(within(entry, "name")) or self.title
        elif kind == "custom":
            # An extension's own model call, off the agent's loop, ate too.
            self.eaten += figure(within(entry, "data", "usage", "cost", "total"))
            if within(entry, "customType") == "quest-workflow":
                self.hypha = words(within(entry, "data", "questId")) or self.hypha
        elif kind == "message":
            self._message(within(entry, "message"))
        else:
            # A compaction, a branch's summary and a usage entry each ate too.
            self.eaten += figure(within(entry, "usage", "cost", "total"))

    def _copied(self, stamp: str | None) -> bool:
        """Say whether an entry is the parent's, copied in when the session was forked.

        pi starts a forked session's log with a copy of its parent's entries, at their own
        times, under a header stamped after them all. They are counted once, by the parent.
        """
        return bool(self.parent and self.born and stamp and stamp < self.born)

    def _message(self, message: object) -> None:
        role = within(message, "role")
        if role == "assistant":
            self._assistant(message)
        elif role == "toolResult":
            self._result(message)
        elif role == "user" and not self.opened:
            # A spore says what its part may eat; any other first message says nothing of it.
            self.opened = True
            spore = said(within(message, "content"))
            if "SPORE" in spore and (dollars := DOLLARS.search(spore)):
                self.expected = float(dollars[1])

    def _assistant(self, message: object) -> None:
        self.turns += 1
        self.eaten += figure(within(message, "usage", "cost", "total"))
        for block in each(within(message, "content")):
            call = words(within(block, "id"))
            tool = words(within(block, "name"))
            if within(block, "type") == "toolCall" and call and tool:
                self._call(call, tool, within(block, "arguments"))
            elif own := OWN_WORDS.search(words(within(block, "text")) or ""):
                try:
                    self.own = json.loads(own[1])
                except ValueError:
                    continue

    def _call(self, call: str, tool: str, arguments: object) -> None:
        merges = tool == "review_offer" and within(arguments, "action") == "merge"
        if merges or tool == "work":
            self.waiting[call] = (tool, arguments)

    def _result(self, message: object) -> None:
        tool, asked = self.waiting.pop(words(within(message, "toolCallId")) or "", ("", None))
        details = within(message, "details")
        # A tool that refuses says why under `error`, and its result isn't an error.
        if within(message, "isError") is True or within(details, "error") is not None:
            return
        if tool == "work":
            self.tip.asked(asked)
            self.tip.answered(said(within(message, "content")), details)
        elif tool and within(details, "ok") is True:
            merged = change(within(details, "change"))
            self.landings += [merged] if merged and merged not in self.landings else []


def read_log(path: Path) -> Reading:
    """Everything a log says of its session."""
    reading = Reading()
    with path.open(encoding="utf-8", errors="replace") as log:
        for line in log:
            reading.take(line)
    return reading


@dataclass(frozen=True)
class Places:
    """Where the program reads and writes, and what it calls the machine."""

    sessions: Path
    state: Path
    humus: Path
    machine: str
    settled: float
    proc: Path

    @property
    def lines(self) -> Path:
        """Give the machine's own part of the humus."""
        return self.humus / self.machine

    @cached_property
    def roots(self) -> list[Path]:
        """Give where the harness keeps its state, a realm at a time.

        The machine's own realm keeps it at the root, and each further realm keeps its
        presences and records in a folder of its own under `realms`.
        """
        return [self.state, *sorted((self.state / "realms").glob("*"))]

    def record(self, session: str) -> object:
        """Read the harness's record of a session, if a realm keeps one."""
        for root in self.roots:
            record = read_json(root / "quest-workflow/sessions" / f"{session}.json")
            if record is not None:
                return record
        return None

    def marked(self, session: str) -> bool:
        """Say whether a park left its own mark for a session."""
        return any(
            (root / "park-workflow/parked" / f"{session}.json").exists() for root in self.roots
        )

    def kept(self, folder: str) -> list[Path]:
        """List the files every realm keeps in a folder of its state."""
        return [path for root in self.roots for path in sorted((root / folder).glob("*.json"))]

    def logs(self, now: float) -> Iterator[tuple[Path, os.stat_result]]:
        """Every log that has settled: not written for as long as a session may pause."""
        for log in sorted(self.sessions.glob("*/*.jsonl")):
            try:
                found = log.stat()
            except OSError:
                continue
            if now - found.st_mtime >= self.settled:
                yield log, found


@dataclass
class Standing:
    """How the machine's sessions stand now, read once a run."""

    places: Places
    now: float
    presences: dict[str, object] = field(default_factory=dict)
    hosted: set[str] = field(default_factory=set)
    # Whether a host's roster couldn't be read, as one caught mid-rewrite can't.
    torn: bool = False
    boot: str = ""

    @classmethod
    def read(cls, places: Places, now: float) -> Standing:
        """Read every presence, every pi host's roster and the boot's id."""
        standing = cls(places, now)
        for path in places.kept("mesh-workflow/presence"):
            presence = read_json(path)
            session = words(within(presence, "session"))
            # Where two files speak for a session, this machine's own outranks one the
            # mesh mirrored from another.
            if session and (session not in standing.presences or standing.here(presence)):
                standing.presences[session] = presence
        for path in places.kept("host-rosters"):
            roster = read_json(path)
            standing.torn = standing.torn or roster is None
            for held in each(within(roster, "sessions")):
                if session := words(within(held, "sessionId")):
                    standing.hosted.add(session)
        try:
            standing.boot = (places.proc / "sys/kernel/random/boot_id").read_text().strip()
        except OSError:
            standing.boot = ""
        return standing

    def here(self, presence: object) -> bool:
        """Say whether a presence is this machine's own, not one mirrored from another."""
        return words(within(presence, "machine")) in {None, self.places.machine}

    def _runs(self, pid: object, boot: object) -> bool:
        """Whether the process a presence or a record names still runs a session.

        It does when it's a pi of this boot. A pi host holds only what its roster lists,
        which `hosted` already answers, so a host counts only while a roster is torn and
        can't rule the session out. Where the boot can't be read, as off Linux, a pid that
        is still there is taken to be the one named, since nothing says otherwise.
        """
        if isinstance(pid, bool) or not isinstance(pid, int) or pid <= 0:
            return False
        if not self.boot:
            return still_there(pid)
        if boot != self.boot:
            return False
        process = self.places.proc / str(pid)
        try:
            pi = (process / "comm").read_bytes().strip() == b"pi"
            host = b"/scripts/pi-host.ts" in (process / "cmdline").read_bytes()
        except OSError:
            return False
        return pi or (host and self.torn)

    def _lives(self, presence: object, record: object, last_write: float) -> bool:
        """Whether a session nothing says has ended may still be running."""
        if presence is None and record is None:
            # Nothing of the harness's vouches for it either way, so only a day's quiet
            # ends it, rather than every pause of a pi the mesh never knew.
            return self.now - last_write < UNKNOWN_QUIET
        if not self.here(presence):
            # A presence the mesh mirrored from another machine: its session lives there,
            # its pid and boot are that machine's, and only its own word or a day's quiet
            # of the log kept here ends it.
            return self.now - last_write < UNKNOWN_QUIET
        owner = within(presence, "owner")
        process = within(record, "process")
        return self._runs(within(owner, "pid"), within(owner, "bootId")) or self._runs(
            within(process, "pid"), within(process, "bootToken")
        )

    def of(self, session: str, last_write: float) -> str:
        """Say how a session stands: `live`, `dormant` or `ended`.

        A roster holding it means a host runs it or will resume it. Parked is dormant,
        by its presence, its record's last close or the park's own mark. It ended when
        its presence says so, or its record closed since its last write for a reason that
        ends its pi. Otherwise it lives while anything that vouches for it still runs: a
        swap closes a record and may leave its pi running the session.
        """
        presence = self.presences.get(session)
        record = self.places.record(session)
        closed = moment(within(record, "closedAt"))
        wrote = datetime.fromtimestamp(last_write, UTC)
        reason = within(record, "endReason") if closed and closed + SLACK >= wrote else None
        # A presence's word that it ended is held to the same rule as a record's close: one
        # from before the log's last write is from before a resume.
        said = moment(within(presence, "ended"))
        gone = (said is not None and said + SLACK >= wrote) or (
            within(presence, "state") == "ended"
        )
        if session in self.hosted:
            return "live"
        parked = within(presence, "state") == "parked" or reason == "parked"
        if parked or self.places.marked(session):
            return "dormant"
        if gone or reason in ENDS:
            return "ended"
        return "live" if self._lives(presence, record, last_write) else "ended"


def session_of(log: Path) -> str:
    """Name the session a log is, by its name: `<when it began>_<its id>.jsonl`."""
    return log.stem.split("_", 1)[-1]


def ending(
    reading: Reading, record: object, presence: object
) -> tuple[str, str | None, str | None]:
    """How a cell ended, the harness's reason for it, and when.

    It landed when it merged a change. It was lost when the harness kept a record of it that
    shows it died, or shows no close since its last write. Anything else isn't known: it
    closed on purpose having landed nothing, or the harness kept no record of it at all.
    """
    reason = words(within(record, "endReason"))
    closed = moment(within(record, "closedAt"))
    last = moment(reading.last)
    if closed is None or (last is not None and closed + SLACK < last):
        reason, closed = None, None
    said = moment(within(presence, "ended"))
    if said is not None and last is not None and said + SLACK < last:
        said = None
    ended = written(closed or said or last)
    if reading.landings:
        return "landed", reason, ended
    if record is not None and reason in {None, "died"}:
        return "lost", reason, ended
    return "unknown", reason, ended


def landed(reading: Reading, presence: object) -> tuple[list[str], list[str]]:
    """List what a cell landed, and the plan items it ticked, from its presence then its log.

    A presence keeps each landing a month: a change merged carries where it is, and a plan's
    item ticked doesn't. The log's own merges stand in once the presence is gone.
    """
    changes: list[str] = []
    ticked: list[str] = []
    for landing in each(within(presence, "landings")):
        ref = words(within(landing, "ref"))
        merged = within(landing, "url") is not None or within(landing, "commit") is not None
        if ref and ref not in changes + ticked:
            (changes if merged else ticked).append(ref)
    changes += [merged for merged in reading.landings if merged not in changes]
    return changes, ticked


def tip(reading: Reading, presence: object) -> dict[str, str | None]:
    """Where a cell's tip was: what its log last named, then its presence's last tree."""
    trees = each(within(presence, "trees"))
    # The presence speaks for the log's tree only where it holds that tree: a branch or a
    # commit of another tree isn't this one's.
    named = [tree for tree in trees if within(tree, "key") == reading.tip.tree]
    held = (named or [None])[-1] if reading.tip.tree else (trees or [None])[-1]
    return {
        "tree": reading.tip.tree or words(within(held, "key")) or reading.folder,
        "branch": reading.tip.branch or words(within(held, "branch")),
        "commit": reading.tip.commit or words(within(held, "commit")),
    }


def own_lines(own: object, named: str, at_most: int) -> list[str]:
    """Take a cell's own lines under a name, as many and as long as a necromass keeps."""
    lines = [line for line in each(within(own, named)) if isinstance(line, str)]
    return [line[:LINE_AT_MOST] for line in lines[:at_most]]


def necromass(
    log: Path, found: os.stat_result, places: Places, standing: Standing
) -> dict[str, object]:
    """Make the line for the session whose log this is, as it was found."""
    reading = read_log(log)
    # The log's name says which session it is, as every lookup of it is keyed.
    session = session_of(log)
    record = places.record(session)
    presence = standing.presences.get(session)
    hypha = words(within(record, "quest")) or reading.hypha or words(within(presence, "quest"))
    addresses = each(within(presence, "addresses"))
    reading.landings, ticked = landed(reading, presence)
    how, reason, ended = ending(reading, record, presence)
    return {
        "v": VERSION,
        # The address it went by: its presence's, its hypha's, or its id's end.
        "cell": words(addresses[0] if addresses else None)
        or (hypha.rsplit("-", 1)[-1] if hypha else session[-8:].upper()),
        "session": session,
        "machine": places.machine,
        "hypha": hypha,
        # The session it was forked from, the only forebear a log names.
        "before": session_of(Path(reading.parent)) if reading.parent else None,
        "born": written(moment(reading.born)),
        "ended": ended,
        "how": how,
        "end_reason": reason,
        "turns": reading.turns,
        "eaten_usd": round(reading.eaten, 2),
        "expected_usd": reading.expected,
        "landings": reading.landings,
        "ticked": ticked,
        "tip": tip(reading, presence),
        "learnt": own_lines(reading.own, "learnt", LEARNT_AT_MOST),
        "undone": own_lines(reading.own, "undone", UNDONE_AT_MOST),
        "title": reading.title or words(within(presence, "title")),
        "log": str(log),
        # The size it was found at, which the next run holds it against: a log that grew
        # while it was read is read again.
        "log_bytes": found.st_size,
    }


def already(places: Places) -> dict[str, set[int]]:
    """Each log the humus has a line for, with every size it was read at."""
    read: dict[str, set[int]] = {}
    for day in sorted(places.lines.glob("*.jsonl")):
        # A line a crash cut short, even mid-character, says nothing, and the rest still do.
        with day.open(encoding="utf-8", errors="replace") as lines:
            for line in lines:
                try:
                    kept = json.loads(line)
                except ValueError:
                    continue
                if (log := words(within(kept, "log"))) is not None:
                    read.setdefault(log, set()).add(int(figure(within(kept, "log_bytes"))))
    return read


def keep(day: Path, line: str) -> None:
    """Add a line to a day of the humus, on a line of its own."""
    day.parent.mkdir(parents=True, exist_ok=True)
    with day.open("ab+") as kept:
        # A line a crash cut short has no end, and the next would be lost in it.
        if kept.seek(0, os.SEEK_END):
            kept.seek(-1, os.SEEK_END)
            if kept.read(1) != b"\n":
                kept.write(b"\n")
        kept.write(line.encode("ascii") + b"\n")


def sweep(
    places: Places, standing: Standing, read: dict[str, set[int]], now: float
) -> tuple[int, list[str]]:
    """Write a line for each ended session without one: how many, and the logs unread.

    `read` is what the humus already holds, and gains each line written.
    """
    wrote = 0
    unread: list[str] = []
    for log, found in places.logs(now):
        if found.st_size in read.get(str(log), ()):
            continue
        try:
            if standing.of(session_of(log), found.st_mtime) != "ended":
                continue
            line = necromass(log, found, places, standing)
            kept = json.dumps(line, ensure_ascii=True)
        # Whatever one log holds, it costs that log's line and no other's: a sweep that
        # stopped at it would stop there every run.
        except Exception as why:  # noqa: BLE001
            unread.append(f"{log}: {type(why).__name__}: {why}")
            continue
        ended = moment(line["ended"]) or datetime.fromtimestamp(found.st_mtime, UTC).astimezone()
        keep(places.lines / f"{ended.date().isoformat()}.jsonl", kept)
        read.setdefault(str(log), set()).add(found.st_size)
        wrote += 1
    return wrote, unread


def count(
    places: Places, standing: Standing, read: dict[str, set[int]], day: str, now: float
) -> dict[str, object]:
    """Count a day's cells ended, by each log's last write, against those with a line."""
    ended = 0
    without: list[dict[str, str]] = []
    for log, found in places.logs(now):
        if datetime.fromtimestamp(found.st_mtime, UTC).astimezone().date().isoformat() != day:
            continue
        if standing.of(session_of(log), found.st_mtime) != "ended":
            continue
        ended += 1
        if found.st_size not in read.get(str(log), ()):
            without.append({"session": session_of(log), "log": str(log)})
    return {
        "schema": "necromass.count/1",
        "day": day,
        "machine": places.machine,
        "ended": ended,
        "written": ended - len(without),
        "without": without,
    }


def in_words(counted: dict[str, object]) -> str:
    """Say a count as a person reads it, each line saying what it's of."""
    cells = "cell" if counted["ended"] == 1 else "cells"
    where = f"{counted['day']} on {counted['machine']}"
    lines = [f"{where}: {counted['ended']} {cells} ended, {counted['written']} left a necromass"]
    lines += [
        f"without  {within(cell, 'session')}  {within(cell, 'log')}"
        for cell in each(counted["without"])
    ]
    if "wrote" in counted:
        lines.append(f"wrote  {counted['wrote']}, {len(each(counted['unread']))} logs unread")
    return "\n".join(lines)


def fail(code: int, what: str, why: str, attempt: str | None = None) -> NoReturn:
    """End saying what failed, why, and what to try, in that order."""
    print(f"x {what}\n  {why}", file=sys.stderr)
    if attempt:
        print(f"  try  {attempt}", file=sys.stderr)
    sys.exit(code)


class Asked(argparse.ArgumentParser):
    """The command line, answering help and a wrong ask as every command here does."""

    def format_help(self) -> str:
        """Give the help as written above, rather than argparse's own."""
        return HELP

    def error(self, message: str) -> NoReturn:
        """End a wrong ask with the usage exit."""
        fail(USAGE, "necromass was asked wrongly", message, "necromass --help")


def a_day(named: str) -> str:
    """Read a day as the humus names its files, or a wrong ask."""
    return datetime.strptime(named, "%Y-%m-%d").replace(tzinfo=UTC).date().isoformat()


def asked(arguments: list[str]) -> argparse.Namespace:
    """Read what the command line asks for."""
    home = Path.home()
    state = Path(os.environ.get("XDG_STATE_HOME") or home / ".local/state")
    ask = Asked(prog="necromass")
    ask.add_argument("command", nargs="?", choices=["count", "sweep"], default="count")
    ask.add_argument("--day", type=a_day)
    ask.add_argument("--sessions", type=Path, default=home / ".pi/agent/sessions")
    ask.add_argument("--state", type=Path, default=state / "pi/agentic-harness.pi")
    ask.add_argument("--humus", type=Path, default=state / "humus")
    # The bare name, as the mesh's presences name a machine: a Mac dresses its own with
    # `.local` or a domain.
    ask.add_argument("--machine", default=socket.gethostname().split(".", 1)[0])
    ask.add_argument("--settled", type=float, default=30.0)
    ask.add_argument("--proc", type=Path, default=Path("/proc"), help=argparse.SUPPRESS)
    ask.add_argument("--format", choices=["text", "json"], default="text")
    ask.add_argument("--json", dest="format", action="store_const", const="json")
    ask.add_argument("--version", action="version", version=f"necromass {VERSION}")
    return ask.parse_args(arguments)


def main(arguments: list[str]) -> int:
    """Sweep or count, as asked, and say the day's count."""
    ask = asked(arguments)
    places = Places(ask.sessions, ask.state, ask.humus, ask.machine, ask.settled * 60, ask.proc)
    if not places.sessions.is_dir():
        fail(NOT_FOUND, "the session logs aren't there", str(places.sessions))
    now = time.time()
    standing = Standing.read(places, now)
    try:
        read = already(places)
    except OSError as why:
        fail(FAILED, "the humus couldn't be read", str(why))
    wrote = 0
    unread: list[str] = []
    if ask.command == "sweep":
        try:
            wrote, unread = sweep(places, standing, read, now)
        except OSError as why:
            fail(FAILED, "a necromass couldn't be written", str(why))
    day = ask.day or datetime.fromtimestamp(now, UTC).astimezone().date().isoformat()
    counted = count(places, standing, read, day, now)
    if ask.command == "sweep":
        counted |= {"wrote": wrote, "unread": unread}
    print(json.dumps(counted, ensure_ascii=True) if ask.format == "json" else in_words(counted))
    # A log that couldn't be read is said, and tried again next run; it doesn't fail the run.
    for log in unread:
        print(f"unread  {log}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
