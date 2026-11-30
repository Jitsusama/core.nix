"""Write a necromass for every pi session that has ended on this machine, and count a day's.

A necromass is what a cell leaves when it ends, one JSON line a program can read: which cell it
was, its hypha, when it was born and ended, how it ended, its turns, what it ate beside what its
part was expected to eat, what it landed, where its tip was, what it learnt and left undone in
its own words, and where its log lies. The humus is the folder of all of them, a file a day for
each machine, `<humus>/<machine>/<day>.jsonl`, by the day the cell ended.

A sweep reads the session logs and writes a line for each session that has ended and has none
yet. A session has ended when its log hasn't been written for a while, it isn't parked, no pi
host's roster holds it, and its presence on the mesh either says it ended or names an owner
that isn't a pi or a pi host running in this boot. Dormancy isn't an end, so a parked session
is left alone. A session resumed and ended again gets a newer line, and a reader takes the
newest for a session. A log already read at its size isn't read again, so a sweep after the
first is cheap.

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
import os
import re
import socket
import sys
import time
from dataclasses import dataclass, field
from datetime import UTC, datetime, timedelta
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
  0 done · 1 a log couldn't be read, or a line written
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
    """Read a value as a number, nought when it isn't one."""
    if isinstance(value, bool) or not isinstance(value, int | float):
        return 0.0
    return float(value)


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


def change(named: object) -> str | None:
    """Name a change as a landing does, `repository#number`, without its owner."""
    return named.rsplit("/", 1)[-1] if isinstance(named, str) and "#" in named else None


@dataclass
class Tip:
    """Where a cell last worked: the tree, its branch and the last commit it made."""

    tree: str | None = None
    branch: str | None = None
    commit: str | None = None

    def asked(self, arguments: object) -> None:
        """Take the tree and branch a call of the work tool names."""
        self.tree = words(within(arguments, "tree")) or self.tree
        branch = words(within(arguments, "branch")) or words(within(arguments, "name"))
        self.branch = branch or self.branch

    def answered(self, text: str, details: object) -> None:
        """Take what the work tool answered: the tree it acted on, and a commit it made."""
        if tree := TREE_SAID.search(text):
            self.tree = tree[1] or tree[2]
        self.commit = words(within(details, "commit")) or self.commit


@dataclass
class Reading:
    """What a session's log says of it, taken a line at a time."""

    session: str | None = None
    folder: str | None = None
    born: str | None = None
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
    # The calls whose results say something, by id, each with the tool that was called.
    waiting: dict[str, str] = field(default_factory=dict)

    def take(self, line: str) -> None:
        """Read one line of the log. One cut short says nothing, and the rest still does."""
        if '"role":"toolResult"' in line and not any(call in line for call in self.waiting):
            if stamped := STAMPED.search(line[:OPENING]):
                self.last = stamped[1]
            return
        try:
            entry = json.loads(line)
        except ValueError:
            return
        self.last = words(within(entry, "timestamp")) or self.last
        kind = within(entry, "type")
        if kind == "session" and self.session is None:
            self.session = words(within(entry, "id"))
            self.folder = words(within(entry, "cwd"))
            self.born = words(within(entry, "timestamp"))
        elif kind == "session_info":
            self.title = words(within(entry, "name")) or self.title
        elif kind == "custom" and within(entry, "customType") == "quest-workflow":
            self.hypha = words(within(entry, "data", "questId")) or self.hypha
        elif kind == "message":
            self._message(within(entry, "message"))
        else:
            # A compaction, a branch's summary and a usage entry each ate too.
            self.eaten += figure(within(entry, "usage", "cost", "total"))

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
        if tool == "review_offer" and within(arguments, "action") == "merge":
            self.waiting[call] = tool
        elif tool == "work":
            self.tip.asked(arguments)
            self.waiting[call] = tool

    def _result(self, message: object) -> None:
        tool = self.waiting.pop(words(within(message, "toolCallId")) or "", None)
        details = within(message, "details")
        text = said(within(message, "content"))
        # A tool that refuses says why under `error`, in words opening with its refusal's
        # mark, and its result isn't an error.
        refused = within(details, "error") is not None or text.startswith("⊘")
        if tool is None or within(message, "isError") is True or refused:
            return
        if tool == "work":
            self.tip.answered(text, details)
        elif within(details, "ok") is True and (merged := change(within(details, "change"))):
            self.landings += [merged] if merged not in self.landings else []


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

    def record(self, session: str) -> object:
        """Read the harness's record of a session, if it keeps one."""
        return read_json(self.state / "quest-workflow/sessions" / f"{session}.json")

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
    presences: dict[str, object] = field(default_factory=dict)
    hosted: set[str] = field(default_factory=set)
    boot: str = ""

    @classmethod
    def read(cls, places: Places) -> Standing:
        """Read every presence, every pi host's roster and the boot's id."""
        standing = cls(places)
        for path in (places.state / "mesh-workflow/presence").glob("*.json"):
            presence = read_json(path)
            if session := words(within(presence, "session")):
                standing.presences[session] = presence
        for path in (places.state / "host-rosters").glob("*.json"):
            for held in each(within(read_json(path), "sessions")):
                if session := words(within(held, "sessionId")):
                    standing.hosted.add(session)
        try:
            standing.boot = (places.proc / "sys/kernel/random/boot_id").read_text().strip()
        except OSError:
            standing.boot = ""
        return standing

    def _runs(self, presence: object) -> bool:
        """Whether a presence's owner is a pi, or a pi host, running in this boot."""
        pid = within(presence, "owner", "pid")
        if not isinstance(pid, int) or within(presence, "owner", "bootId") != self.boot:
            return False
        process = self.places.proc / str(pid)
        try:
            if (process / "comm").read_text().strip() == "pi":
                return True
            return b"/scripts/pi-host.ts" in (process / "cmdline").read_bytes()
        except OSError:
            return False

    def of(self, session: str, last_write: float) -> str:
        """How a session stands: `live`, `dormant` or `ended`."""
        presence = self.presences.get(session)
        record = self.places.record(session)
        closed = moment(within(record, "closedAt"))
        wrote = datetime.fromtimestamp(last_write, UTC)
        parked = within(record, "endReason") == "parked" and closed and closed + SLACK >= wrote
        marked = self.places.state / "park-workflow/parked" / f"{session}.json"
        if session in self.hosted:
            return "live"
        if within(presence, "state") == "parked" or parked or marked.exists():
            return "dormant"
        if within(presence, "ended") is None and self._runs(presence):
            return "live"
        return "ended"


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
    ended = written(closed or moment(within(presence, "ended")) or last)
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
    held = trees[-1] if trees else None
    return {
        "tree": reading.tip.tree or words(within(held, "key")) or reading.folder,
        "branch": reading.tip.branch or words(within(held, "branch")),
        "commit": reading.tip.commit or words(within(held, "commit")),
    }


def necromass(log: Path, places: Places, standing: Standing) -> dict[str, object]:
    """Make the line for the session whose log this is."""
    reading = read_log(log)
    session = reading.session or session_of(log)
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
        "before": None,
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
        "learnt": [line for line in each(within(reading.own, "learnt")) if isinstance(line, str)][
            :LEARNT_AT_MOST
        ],
        "undone": [line for line in each(within(reading.own, "undone")) if isinstance(line, str)][
            :UNDONE_AT_MOST
        ],
        "title": reading.title or words(within(presence, "title")),
        "log": str(log),
        "log_bytes": log.stat().st_size,
    }


def already(places: Places) -> dict[str, int]:
    """Each log the humus has a line for, with the size it was last read at."""
    read: dict[str, int] = {}
    for day in sorted(places.lines.glob("*.jsonl")):
        for line in day.read_text(encoding="utf-8").splitlines():
            try:
                kept = json.loads(line)
            except ValueError:
                continue
            if (log := words(within(kept, "log"))) is not None:
                read[log] = max(read.get(log, 0), int(figure(within(kept, "log_bytes"))))
    return read


def sweep(places: Places, standing: Standing, now: float) -> tuple[int, list[str]]:
    """Write a line for each ended session without one: how many, and the logs unread."""
    read = already(places)
    wrote = 0
    unread: list[str] = []
    for log, found in places.logs(now):
        if read.get(str(log)) == found.st_size:
            continue
        if standing.of(session_of(log), found.st_mtime) != "ended":
            continue
        try:
            line = necromass(log, places, standing)
        except OSError as why:
            unread.append(f"{log}: {why}")
            continue
        ended = moment(line["ended"]) or datetime.fromtimestamp(found.st_mtime, UTC).astimezone()
        places.lines.mkdir(parents=True, exist_ok=True)
        with (places.lines / f"{ended.date().isoformat()}.jsonl").open(
            "a", encoding="utf-8"
        ) as day:
            day.write(json.dumps(line, ensure_ascii=False) + "\n")
        wrote += 1
    return wrote, unread


def count(places: Places, standing: Standing, day: str, now: float) -> dict[str, object]:
    """Count a day's cells ended, by each log's last write, against those with a line."""
    read = already(places)
    ended = 0
    without: list[dict[str, str]] = []
    for log, found in places.logs(now):
        if datetime.fromtimestamp(found.st_mtime, UTC).astimezone().date().isoformat() != day:
            continue
        if standing.of(session_of(log), found.st_mtime) != "ended":
            continue
        ended += 1
        if read.get(str(log)) != found.st_size:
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
    ask.add_argument("--machine", default=socket.gethostname())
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
    standing = Standing.read(places)
    wrote = 0
    unread: list[str] = []
    if ask.command == "sweep":
        try:
            wrote, unread = sweep(places, standing, now)
        except OSError as why:
            fail(FAILED, "a necromass couldn't be written", str(why))
    day = ask.day or datetime.fromtimestamp(now, UTC).astimezone().date().isoformat()
    counted = count(places, standing, day, now)
    if ask.command == "sweep":
        counted |= {"wrote": wrote, "unread": unread}
    print(json.dumps(counted, ensure_ascii=False) if ask.format == "json" else in_words(counted))
    for log in unread:
        print(f"unread  {log}", file=sys.stderr)
    return FAILED if unread else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
