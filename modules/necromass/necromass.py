"""Write a necromass for every pi session that has ended on this machine, and count a day's.

A necromass is what a cell leaves when it ends, one JSON line a program can read: which cell it
was, its hypha, when it was born and ended, how it ended, its turns, what it ate beside what its
part was expected to eat, what it landed, where its tip was, every tree it worked in or held,
what it learnt and left undone in its own words, and where its log lies. The humus is the
folder of all of them, a file a day for each machine, `<humus>/<machine>/<day>.jsonl`, by the
day the cell ended.

A sweep reads the session logs and writes a line for each session that has ended and has none
yet. A session has ended when its log hasn't been written for a while, it isn't parked, no pi
host's roster holds it, and either its presence on the mesh or the harness's record says it
ended, or neither names a pi still running in this boot. One that neither knows at all has
ended once its log has been quiet a day, and so has one whose presence came from another
machine, unless that presence says so sooner. Dormancy isn't an end, so a parked session is
left alone. A session resumed and ended again gets a newer line, which names the one
before it as `earlier`, and a reader takes the newest for a session. A line is a session's:
the cell it names may be its quest's, which a later session carries on, so a line under a
cell's name never says that cell is gone. A log already read at its
size isn't read again, so a sweep after the first is cheap.
A session forked from another counts only its own entries, not the parent's it began with,
and names the parent as `before`.

A line says how its cell ended in the mycelium's words, or says nothing and gives the reason:

- `septum`: it laid the wall the next cell starts from. A later log names it as its parent,
  having begun once it stopped writing, as a rebuild's does, or it left words of its own.
- `landed`: it merged a change.
- `autolysis`: it ended itself with its work unfinished, on what its own record and the cells
  on its mission told it, and nobody asked it to. The harness keeps a line of such an end in
  the machine's fallow record, which the line's `own_end` holds: how many cells what it held
  was put to and whether as a question to them (`web`) or as a need to the network (`need`),
  the cell that took it up, and whether the person had their say first. `ended_by` is then
  the cell's own address. It outranks every word below but a later log carrying it on, since
  a cell that merged a change and one that left words may each still end unfinished.
- `ended by tending`: whoever tends ended it and it left no words of its own. Its record
  closed on a quit, which a person's or a peer's word or its hypha's end brings, or its log
  holds the ask that ends a session, whose asker `ended_by` names. It opens with `itself`
  where the session sealed its own quest, and with the rule's name where another did.
- `lost`: it went with nobody's word. The harness found its pi gone, or kept a record that
  shows no close since its last write, or its log stops in the middle of a turn that no
  swap of its window cut off.
- `dieback`: the rule dropped it. A session that hasn't ended, parked or held, whose log has
  had no write for thirty days gets its line then, since dormancy that long is an end. Reopened,
  its real end writes a second line.
- nothing, where none of those can be told: `end_reason` then opens with the harness's word
  and says why it doesn't settle how. A signal takes a pi when its window closes, when its
  machine goes down and when a peer ends it, and a record can't say which.

A line's `last_reading` is the last the harness told its session of its own record, kept
with counts alone: when it was said, whether something the person asked for wasn't known to
have reached them (`undelivered`, one or nought) and how much its quest left open. It is read
from the machine's record of readings, a file a UTC day beside the harness's state, on the
machine the log lies on, and is nothing where that record holds none for the session.

`stalled` is the mycelium's word too, and no line says it yet: nothing on a machine ends a
cell for want of growth.

A log from elsewhere, as a cloud machine's cell leaves, gets its line from `write`, which is
told the machine and may be told the cell, the hypha, who asked it to end and when, and
doesn't ask whether the session still runs here. It reads the harness's state only where
it is given one: the state brought from that machine with the log, or that machine's own
where `write` is run there, as gather.py has a machine that keeps its own logs run it, so
each log is read where it lies and only its line leaves. A log brought here only to be
read is told where it lies there, which its line says as its log in place of where it
was read.

A line written again for an end the humus already holds, as each is once by a newer version
of this program, keeps what the older line held that the harness's state has since let go.

The program fills everything but the cell's own words from three places: the log, the
harness's record of the session (its hypha and how it closed) and its presence (its address,
its landings and its trees, kept a month). The cell's words are its last act, a line in its
last message,

    necromass: {"learnt": ["..."], "undone": ["..."]}

which the sweep lifts, five lines of what it learnt and three left undone at most. A cell that
died with no last act still gets its line, with none.

Long because it is a command with no build and no library, the one file its package runs, so
reading a log, judging an end and filing a line can't be files of their own.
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
    from collections.abc import Callable, Iterator
    from typing import BinaryIO

HELP = """\
necromass  what each ended cell leaves, and a day's count

EXAMPLES
  necromass                  today: cells ended, and those
                             that left their own words
  necromass sweep            write one for every session
                             ended without, then count
  necromass count --day 2026-11-29
                             another day's count
  necromass count --json     the count, for a machine
  necromass write <log> --machine <name>
                             the line of a log from
                             elsewhere, as a cloud's

COMMANDS
  count                      a day's cells ended, and
                             those that left their own
                             words (the default)
  sweep                      write the missing, then count
  write <log>                write one log's line, asking
                             nothing of this machine

OPTIONS
  --day <YYYY-MM-DD>         the day counted; today's unsaid
  --sessions <folder>        pi's session logs
  --state <folder>           the harness's state; write
                             reads none unless given it
  --humus <folder>           where every necromass is kept
  --machine <name>           the machine, as its lines say
  --settled <minutes>        how long a log goes unwritten
                             before its session has ended
  --cell <address>           write: the cell's address
  --hypha <id>               write: the hypha it grew on
  --ended-by <who>           write: who asked it to end
  --ended <time>             write: when, where its log's
                             last write isn't it
  --lies <path>              write: where the log lies on
                             its own machine, which its
                             line then says as its log
  --format text|json         the form; --json is json
  -h, --help                 this
  --version                  its version

EXIT
  0 done, with any log it couldn't read said on stderr
  1 the humus couldn't be read or written, or the
    log write was given couldn't be read
  64 asked wrongly · 66 the logs asked for aren't there
"""

# The line's own version, raised when a field changes what it means. The second gave `how`
# the mycelium's words in place of `unknown`, and `end_reason` the reason none fits. The
# third says where a tree is only as the work tool said it: an older line's `path` may be a
# folder above the tree or inside it, so nothing is removed by one. A sweep writes anew
# only the lines it finds a log for, so an older line can stand beside this version's for
# good: whoever removes a tree by a line's `path` reads that line's own `v` first.
VERSION = 3
# The first version whose lines say a tree's path only as the work tool said it.
PATHS_AS_SAID = 3
# What a pi host's command line runs: the harness's .mjs entry, or the .ts one a host
# started before it.
HOST_ENTRIES = (b"/scripts/pi-host.mjs", b"/scripts/pi-host.ts")
# How a cell ended, in the mycelium's words.
LANDED = "landed"
SEPTUM = "septum"
TENDED = "ended by tending"
LOST = "lost"
DIEBACK = "dieback"
AUTOLYSIS = "autolysis"
# Why a record's reason for its close doesn't settle how its cell ended.
UNSETTLED = {
    "signalled": "a signal took its pi between turns, as its window closing, its machine "
    "going down and a peer ending it all do",
    "swapped": "its window went on to another conversation, and no later log names this "
    "one as its parent",
    "vanished": "the harness took it up already running and found it gone, having seen "
    "nothing close it",
    "no record": "the harness kept none of it, and its log stops between turns",
    "no state": "whoever wrote this brought none of the harness's state from the cell's "
    "machine, and its log stops between turns",
    "parked": "it parked to give back its memory, and nothing says what became of it",
}
# How long a session that hasn't ended goes unwritten before the rule drops it, in seconds.
DIEBACK_AFTER = 30 * 86400.0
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
# How far into a log its header is read: it holds a folder and a parent's path, no more.
HEADER_AT_MOST = 65536
# How much of a line is read at once, in characters: more than all but a few lines run to.
PIECE = 1 << 20
# The harness's record of readings, a folder under its state with a file a UTC day, and the
# most a line of it takes with its break: the harness refuses a longer one whole.
READINGS = "readings"
READING_AT_MOST = 1024
# How many days before a session's last write its last reading is looked for, which is as
# far back as the harness says any reader looks.
READING_DAYS = 7
# How much of a day's readings is read, from its end, in bytes: four thousand lines at
# their longest, so a line's eight days of one realm's cost thirty-two megabytes at most,
# and a run reads no day twice. A session with no reading in that much of a longer day
# has none told.
READINGS_AT_MOST = 4 << 20
# The harness's fallow record, kept as the readings are: what it told a session nothing
# flowed to, and the line of each session that then ended itself.
FALLOW = "fallow"
# How long before a log's last write its session's own end may have been written and still
# be this end: the turn that ends it writes the line, then its last words. One written
# longer before was followed by more work, so the session carried on and ended otherwise.
OWN_END_WITHIN = timedelta(minutes=30)
# The custom messages that bring a session work, as the harness names them: a peer's word,
# a digest of several, and a background command's result. Any may carry the ask to end, and
# only a peer's word takes it back: a digest or a result landing in a session's last turn
# says nothing of whether it carries on.
PEERS_WORD = "mesh"
BRINGS_WORK = frozenset({PEERS_WORD, "mesh-glances", "job-results"})

# How a tool's result opens, as pi writes a message: nowhere else does a line say so this
# early, whatever it quotes further in.
RESULT = '"message":{"role":"toolResult"'
STAMPED = re.compile(r'"timestamp":"([^"]+)"')
OWN_WORDS = re.compile(r"^necromass:\s*(\{.*\})\s*$", re.MULTILINE)
DOLLARS = re.compile(r"\$\s?(\d+(?:\.\d+)?)")
# The tree the work tool says it acted on, on its answer's first line after its mark and
# nowhere further in: alone, or as what is on a branch, or as where paths were recorded.
# What an answer quotes below that line names no tree.
# The work tool's actions that cut a tree: only their answers give a tree's key and path.
CUTS = frozenset({"tree", "snapshot"})
HEX = "[0-9a-f]{7,40}"
TREE_SAID = re.compile(
    rf"\A\S (?:(\S+)(?:$| is on \S)|Recorded \d+ paths? in (\S+) at {HEX}\b)", re.MULTILINE
)
# What a merge that went through says it merged, and a change named by where it is.
# It is looked for only where a word starts, so a long run of anything is passed once.
MERGED_SAID = re.compile(r"(?<!\S)(\S+#\d+) merged\b")
PULL = re.compile(r"https?://[^/\s]+/[^/\s]+/([^/\s]+)/pull/(\d+)")
# The ask the harness sends a session it is about to end, naming who ends it: alone at a
# line's start, in a peer's word or the session's own prompt.
END_ASKED = re.compile(r"^This session is being ended \(([^)\n]+)\)\. ", re.MULTILINE)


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
    """Read what a JSON file holds, or nothing when it isn't there or can't be read.

    One nested deeper than this Python follows can't be, like one cut short.
    """
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except OSError:
        return None
    except ValueError, RecursionError:
        return None


def moment(stamp: object) -> datetime | None:
    """Read a log's or a record's time, in this machine's zone.

    A time at the calendar's edge, which nothing can be added to or told in another zone,
    is no time: every use of one here compares it a little either way.
    """
    if not isinstance(stamp, str):
        return None
    try:
        read = datetime.fromisoformat(stamp).astimezone()
        _ = read - SLACK, read + SLACK
    except ValueError, OverflowError:
        return None
    return read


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


def runs_a_host(line: bytes) -> bool:
    """Say whether a command line is a pi host's: a node, its own flags, then a host's entry.

    A node may be named for its version, as node22 is, so any program whose name begins
    with node counts.

    A unit gives each of node's flags its value after `=`, so the first word past them is the
    program node runs; one that names the entry anywhere else, an editor's or a later
    argument, runs no host.
    """
    program, *words = line.split(b"\0")
    if not program.rsplit(b"/", 1)[-1].startswith(b"node"):
        return False
    script = next((word for word in words if not word.startswith(b"-")), b"")
    return script.endswith(HOST_ENTRIES)


def change(named: object) -> str | None:
    """Name a change as a landing does, `repository#number`, without its owner or its host."""
    if not isinstance(named, str):
        return None
    if pull := PULL.search(named):
        return f"{pull[1]}#{pull[2]}"
    return named.rsplit("/", 1)[-1] if "#" in named else None


@dataclass
class Tip:
    """Where a cell last worked: the tree, its branch and the last commit it made."""

    tree: str | None = None
    branch: str | None = None
    commit: str | None = None
    # Every tree it worked in, in the order it first did, each with the branch, the commit,
    # the path and the repository last named there.
    worked: dict[str, dict[str, str | None]] = field(default_factory=dict)
    # The tree each other name stands for: what a call asked by, where its answer named the
    # tree otherwise, as one asked for by a path and answered by its key.
    known: dict[str, str] = field(default_factory=dict)

    def _at(self, tree: str | None) -> None:
        """Move to a tree, leaving behind the branch and commit of the one before."""
        if tree and tree != self.tree:
            self.tree, self.branch, self.commit = tree, None, None

    def _keep(self, said: dict[str, str | None], under: dict[str, str | None]) -> None:
        """Hold what is known of the tree it is in, beside what an earlier stay there said.

        What this stay doesn't say, an earlier one does, then one `under` another name of the
        tree; and the tip is at the branch and commit so held, as it was when it left.
        """
        if self.tree:
            was = self.worked.get(self.tree, {})
            now = {"branch": self.branch, "commit": self.commit} | said
            kept = {name: now[name] or was.get(name) or under.get(name) for name in now}
            self.worked[self.tree] = kept
            self.branch, self.commit = kept["branch"], kept["commit"]

    def asked(self, arguments: object) -> None:
        """Take the tree and branch a call of the work tool names."""
        tree = words(within(arguments, "tree"))
        self._at(self.known.get(tree, tree) if tree else None)
        branch = words(within(arguments, "branch")) or words(within(arguments, "name"))
        self.branch = branch or self.branch

    def answered(self, arguments: object, text: str, details: object) -> None:
        """Take what the work tool answered: the tree it acted on, and a commit it made.

        The tree is held as worked in only here, by the name the answer gives it, so one
        asked for by its path and answered by its key is one tree: what was held under the
        name asked by, and the branch asked for with it, are the answered tree's.

        Where the tree is comes from the answer alone, never from the path asked by, which
        may be a folder inside the tree, nor cut from it at the tree's key, which may be a
        folder above. An answer that cuts a tree gives its key beside its words, which
        names the tree whatever its first line reads, and its path beside that key, which
        is taken where it is whole. Another action's answer may hold a key or a path of its
        own, as a bundle's, so neither is taken from one. A cut's path stands whatever a
        later call asks by. Else the tree's own name says where it is, where the answer
        names it by a path. Whoever removes a tree by this path would remove the wrong
        folder on a guess, so none is made.
        """
        asked = words(within(arguments, "tree"))
        cuts = words(within(arguments, "action")) in CUTS
        key = words(within(details, "key")) if cuts else None
        at = words(within(details, "path")) if key else None
        said = TREE_SAID.search(text)
        named = key or ((said[1] or said[2]) if said else None)
        under: dict[str, str | None] = {}
        if named and named != self.tree:
            self._at(named)
            if asked:
                self.known[asked] = named
                under = self.worked.pop(asked, {})
        branch = words(within(arguments, "branch")) or words(within(arguments, "name"))
        self.branch = branch or self.branch
        self.commit = words(within(details, "commit")) or self.commit
        own = named if named and named.startswith("/") else None
        path = at if at and at.startswith("/") else own
        self._keep({"path": path, "repo": words(within(arguments, "repo"))}, under)

    def held(self, key: str | None) -> str | None:
        """Give the tree a presence's key names.

        A presence names a tree by its folder's last part, which is the tree's name where
        the cell worked in it under that, and else the one tree it asked for by a path that
        ends so. A key that fits several, or none, names only itself.
        """
        if key is None or key in self.worked:
            return key
        names = [*self.known.items(), *((tree, tree) for tree in self.worked)]
        ends = {tree for name, tree in names if name.rsplit("/", 1)[-1] == key}
        return ends.pop() if len(ends) == 1 else key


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
    # Who asked the session to end, by the ask the harness sent it, while nothing since
    # has brought it more to do.
    asked: str | None = None
    # Whether the log stops in the middle of a turn: on a typed word nothing answered, or
    # after a turn that stopped to use a tool, whose results say nothing of whether it went
    # on. A peer's word may wait for the session's next turn, so one unanswered says nothing.
    midway: bool = False
    # The calls whose results say something, by id: the tool called, and what it was asked.
    waiting: dict[str, tuple[str, object]] = field(default_factory=dict)

    def passes(self, line: str) -> bool:
        """Say whether a line is a tool's result that nothing of a necromass waits on."""
        return RESULT in line[:OPENING] and not any(call in line for call in self.waiting)

    def take(self, line: str) -> None:
        """Read one line of the log. One cut short says nothing, and the rest still does."""
        if self.passes(line):
            stamped = STAMPED.search(line[:OPENING])
            if stamped and not self._copied(stamped[1]):
                self.last = stamped[1]
            return
        try:
            entry = json.loads(line)
        # One nested deeper than this Python follows says nothing either.
        except ValueError, RecursionError:
            return
        kind = within(entry, "type")
        stamp = words(within(entry, "timestamp"))
        if kind == "session" and self.born is None:
            self.folder = words(within(entry, "cwd"))
            self.born = stamp
            self.parent = words(within(entry, "parentSession"))
        if not self._copied(stamp):
            self.last = stamp or self.last
            self._entry(kind, entry)

    def _entry(self, kind: object, entry: object) -> None:
        """Take what one of the session's own entries says, by its kind."""
        if kind == "session_info":
            self.title = words(within(entry, "name")) or self.title
        elif kind == "custom":
            # An extension's own model call, off the agent's loop, ate too.
            self.eaten += figure(within(entry, "data", "usage", "cost", "total"))
            if within(entry, "customType") == "quest-workflow":
                self.hypha = words(within(entry, "data", "questId")) or self.hypha
        elif kind == "custom_message":
            # A kind that isn't a word, as a malformed entry's may not be, brings nothing.
            if (brings := words(within(entry, "customType"))) in BRINGS_WORK:
                self._brought(said(within(entry, "content")), takes_back=brings == PEERS_WORD)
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
        elif role == "user":
            self.midway = True
            typed = said(within(message, "content"))
            self._brought(typed, takes_back=True)
            # A spore says what its part may eat; any other first message says nothing of it.
            if not self.opened and "SPORE" in typed and (dollars := DOLLARS.search(typed)):
                # A figure too long to be a number of dollars is none.
                expected = float(dollars[1])
                self.expected = expected if math.isfinite(expected) else None
            self.opened = True

    def _brought(self, text: str, *, takes_back: bool) -> None:
        """Take what a message brought the session: the ask to end, or more to do.

        A typed word or a peer's after the ask, that isn't the ask, takes it back, as the
        harness's own word that the session carries on does.
        """
        if asked := END_ASKED.search(text):
            self.asked = asked[1]
        elif takes_back:
            self.asked = None

    def _assistant(self, message: object) -> None:
        self.turns += 1
        self.midway = within(message, "stopReason") == "toolUse"
        self.eaten += figure(within(message, "usage", "cost", "total"))
        for block in each(within(message, "content")):
            call = words(within(block, "id"))
            tool = words(within(block, "name"))
            if within(block, "type") == "toolCall" and call and tool:
                self._call(call, tool, within(block, "arguments"))
            elif own := OWN_WORDS.search(words(within(block, "text")) or ""):
                try:
                    self.own = json.loads(own[1])
                except ValueError, RecursionError:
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
            self.tip.answered(asked, said(within(message, "content")), details)
        elif tool and within(details, "ok") is True and within(details, "merged") is True:
            # A merge only queued hasn't landed. One that went through says what it merged,
            # and where it doesn't, what was asked for names it.
            told = MERGED_SAID.search(said(within(message, "content")))
            merged = change(told[1] if told else None) or change(within(asked, "change"))
            self.landings += [merged] if merged and merged not in self.landings else []


def read_log(path: Path) -> Reading:
    """Everything a log says of its session, holding no more of it than a piece at a time.

    A tool's result can run to tens of megabytes on one line, and held whole it is most of
    what a sweep holds. Its opening says all a necromass keeps of it, so the rest of a long
    one is passed over as it is read. Any other long line is read whole: a turn's cost is
    at its end.
    """
    reading = Reading()
    with path.open(encoding="utf-8", errors="replace") as log:
        while piece := log.readline(PIECE):
            whole = piece.endswith("\n") or len(piece) < PIECE
            if whole or reading.passes(piece):
                reading.take(piece)
                while not whole and (rest := log.readline(PIECE)):
                    whole = rest.endswith("\n")
                continue
            pieces = [piece]
            while not whole and (rest := log.readline(PIECE)):
                pieces.append(rest)
                whole = rest.endswith("\n")
            reading.take("".join(pieces))
    return reading


def count_of(value: object) -> int | None:
    """Give a value when it's a count as a reading keeps one: a whole number, nought or more."""
    return value if isinstance(value, int) and not isinstance(value, bool) and value >= 0 else None


def reading_of(raw: bytes) -> tuple[str, datetime, dict[str, object]] | None:
    """Read one line of the record of readings: its session, when it was said, what is kept.

    A line that isn't a reading with a session, a time and both counts says nothing.
    """
    try:
        said = json.loads(raw)
    except ValueError, RecursionError:
        return None
    session, at = words(within(said, "session")), within(said, "at")
    when = moment(at)
    undelivered, left = count_of(within(said, "undelivered")), count_of(within(said, "open"))
    if within(said, "kind") != "reading" or not session or when is None:
        return None
    if undelivered is None or left is None:
        return None
    return session, when, {"at": at, "undelivered": undelivered, "open": left}


def own_end_of(raw: bytes) -> tuple[str, datetime, dict[str, object]] | None:
    """Read one line of the fallow record as a session's own end, with what is kept of it.

    A line that isn't an end a session made of itself, with its session, its cell and a
    time, says nothing: the readings that record also holds end nobody. A line saying the
    session carried on after all is read too, as no end, so that the end before it, which
    the session took back, isn't the last the record says of it.
    """
    try:
        said = json.loads(raw)
    except ValueError, RecursionError:
        return None
    session, cell, at = (
        words(within(said, "session")),
        words(within(said, "cell")),
        within(said, "at"),
    )
    when = moment(at)
    if not session or not cell or when is None:
        return None
    if within(said, "kind") == "carried-on":
        return session, when, {"at": at, "carried_on": True}
    if within(said, "kind") != "end" or within(said, "by") != "itself":
        return None
    put_by = within(said, "put_by")
    return (
        session,
        when,
        {
            "at": at,
            "cell": cell,
            "put_to": len(each(within(said, "put_to"))),
            "put_by": put_by if put_by in {"web", "need"} else None,
            "taken_by": words(within(said, "taken_by")),
            "his_say": 1 if within(said, "his_say") == 1 else 0,
        },
    )


@dataclass
class Readings:
    """The machine's record of what the harness told each session of its own record.

    The fallow record is kept the same way, so it is read by this too, told how a line of
    it reads.
    """

    # Each realm's folder of it, a file a UTC day.
    folders: list[Path]
    # How one line reads: its session, when it was said and what is kept of it.
    read: Callable[[bytes], tuple[str, datetime, dict[str, object]] | None] = reading_of
    # Each day read so far: every session's last reading in what was read of it, and
    # whether the day ran longer than is read.
    days: dict[str, tuple[dict[str, tuple[datetime, dict[str, object]]], bool]] = field(
        default_factory=dict
    )

    def day(self, day: str) -> tuple[dict[str, tuple[datetime, dict[str, object]]], bool]:
        """Read a day once a run: each session's last reading, and whether any went unread."""
        if day not in self.days:
            last: dict[str, tuple[datetime, dict[str, object]]] = {}
            cut = False
            for folder in self.folders:
                try:
                    with (folder / f"{day}.jsonl").open("rb") as lines:
                        cut = self.take(lines, last, self.read) or cut
                # A day nothing was said on has no file, and one that can't be read says
                # nothing, which costs a line its reading and nothing else.
                except OSError:
                    continue
            self.days[day] = last, cut
        return self.days[day]

    @staticmethod
    def take(
        lines: BinaryIO,
        last: dict[str, tuple[datetime, dict[str, object]]],
        read_line: Callable[[bytes], tuple[str, datetime, dict[str, object]] | None] = reading_of,
    ) -> bool:
        """Take each session's last reading from a day's end, saying whether its start is unread.

        A line longer than the harness writes one, or cut short, is passed by whole.
        """
        start = max(0, lines.seek(0, os.SEEK_END) - READINGS_AT_MOST)
        lines.seek(start)
        # Where the read starts mid-file its first line is a part of one.
        passing = start > 0
        while piece := lines.readline(READING_AT_MOST):
            whole = piece.endswith(b"\n")
            read = read_line(piece) if whole and not passing else None
            passing = not whole
            if read is None:
                continue
            session, when, kept = read
            # The last is told by when it was said, never by where it stands in the file.
            if session not in last or last[session][0] <= when:
                last[session] = when, kept
        return start > 0

    def last(self, session: str, until: datetime) -> dict[str, object] | None:
        """Give the last reading a session was told, up to the day of its last write.

        A day's file holds what was said on it, so the newest day that names the session
        holds its last. A day too long to read whole that doesn't name it in what was read
        may name it earlier, so no older day's reading is given as the last.
        """
        day = until.astimezone(UTC).date()
        for back in range(READING_DAYS + 1):
            try:
                name = (day - timedelta(days=back)).isoformat()
            except OverflowError:
                return None
            said, cut = self.day(name)
            if session in said:
                return said[session][1]
            if cut:
                return None
        return None


@dataclass(frozen=True)
class Places:
    """Where the program reads and writes, and what it calls the machine."""

    sessions: Path
    # Nothing where whoever brought a log from elsewhere brought no state with it.
    state: Path | None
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
        if self.state is None:
            return []
        return [self.state, *sorted((self.state / "realms").glob("*"))]

    @cached_property
    def readings(self) -> Readings:
        """Give the record of readings, wherever a realm keeps one."""
        return Readings([root / READINGS for root in self.roots])

    @cached_property
    def own_ends(self) -> Readings:
        """Give the ends sessions made of themselves, wherever a realm keeps its fallow record."""
        return Readings([root / FALLOW for root in self.roots], own_end_of)

    def own_end(self, session: str, last: datetime) -> dict[str, object] | None:
        """Give the end a session made of itself, where it is the end its log stops at.

        One written long before the log's last write, or after it, is of another life of
        the session: it carried on past the first, and hasn't reached the second. One the
        session took back, saying after it that it carried on, is no end.
        """
        said = self.own_ends.last(session, last)
        when = moment(within(said, "at"))
        if said is None or when is None or within(said, "carried_on"):
            return None
        return said if when - SLACK <= last <= when + OWN_END_WITHIN else None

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

    @cached_property
    def carried_on(self) -> dict[str, list[str]]:
        """Each session a log names as its parent, with when each log that does began.

        Only each log's header is read, and only once a line is to be written.
        """
        named: dict[str, list[str]] = {}
        for log in sorted(self.sessions.glob("*/*.jsonl")):
            try:
                with log.open(encoding="utf-8", errors="replace") as lines:
                    header = json.loads(lines.readline(HEADER_AT_MOST))
            except OSError, ValueError, RecursionError:
                continue
            parent = words(within(header, "parentSession"))
            began = words(within(header, "timestamp"))
            if parent and began:
                named.setdefault(session_of(Path(parent)), []).append(began)
        return named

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
            line = (process / "cmdline").read_bytes()
        except OSError:
            return False
        return pi or (self.torn and runs_a_host(line))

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
        # A reason that isn't a word, as a malformed record's may not be, is none.
        reason = words(within(record, "endReason")) if closed and closed + SLACK >= wrote else None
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


@dataclass(frozen=True)
class Dropped:
    """A session the rule dropped: when its thirty days were up, and how it stood then."""

    at: datetime
    stood: str


@dataclass(frozen=True)
class Told:
    """What whoever asks for a line knows of its cell that nothing read says.

    Whoever brings a log from elsewhere may know the cell, its hypha, who asked it to end
    and when; a sweep knows when the rule dropped a session that hadn't ended. Either may
    hold the line the humus already has of this end, written while the harness's state
    still said what it has since let go: a presence keeps a landing, a tree and an address
    a month.
    """

    cell: str | None = None
    hypha: str | None = None
    ended_by: str | None = None
    ended: datetime | None = None
    dropped: Dropped | None = None
    before: object = None
    # Where the log lies on its own machine, for one brought here only to be read.
    lies: str | None = None


def ending(
    reading: Reading, record: object, presence: object, before: object
) -> tuple[str | None, datetime | None]:
    """Give the harness's reason for a cell's end, and when it ended.

    A record's close, or a presence's word, from before the log's last write is from before
    a resume and says nothing of this end. Where neither says when, the line the humus held
    of this end `before` does, so one written anew is filed under the same day and stays
    the newest of the two; the log's last entry says it where nothing else does.
    """
    reason = words(within(record, "endReason"))
    closed = moment(within(record, "closedAt"))
    last = moment(reading.last)
    if closed is None or (last is not None and closed + SLACK < last):
        reason, closed = None, None
    said = moment(within(presence, "ended"))
    if said is not None and last is not None and said + SLACK < last:
        said = None
    return reason, closed or said or moment(within(before, "ended")) or last


def rebuilt(reading: Reading, session: str, places: Places) -> bool:
    """Say whether a later log carries a session on.

    One does that names this one as its parent and began once this one had stopped writing,
    as a rebuild's does and a fork left behind doesn't.
    """
    last = moment(reading.last)
    began = [moment(stamp) for stamp in places.carried_on.get(session, [])]
    return any(last is None or (at is not None and at + SLACK >= last) for at in began)


def manner(
    reading: Reading,
    basis: str,
    asker: str | None,
    *,
    carried: bool,
    own: bool,
) -> tuple[str | None, str]:
    """Say how a cell ended, in the mycelium's words, and the reason given for it.

    `basis` is the harness's reason, or that its record shows no close, or that it kept no
    record. Where it doesn't settle how, nothing is said, and the reason says why not. A
    cell that merged a change landed, whatever words it left, unless a later log carries
    it on.
    """
    if carried or (own and not reading.landings):
        return SEPTUM, basis
    if reading.landings:
        return LANDED, basis
    if asker or basis == "quit":
        return TENDED, basis
    if basis in {"died", "no close"}:
        return LOST, basis
    # A window swapped to another conversation cuts a turn off on a person's word.
    if reading.midway and basis != "swapped":
        return LOST, f"{basis}, mid-turn"
    why = UNSETTLED.get(basis, "not a reason this program knows a cell to end for")
    return None, f"{basis}: {why}"


def landed(reading: Reading, presence: object, before: object) -> tuple[list[str], list[str]]:
    """List what a cell landed, and the plan items it ticked, from its presence then its log.

    A presence keeps each landing a month: a change merged carries where it is, and a plan's
    item ticked doesn't. The log's own merges stand in once the presence is gone, and so
    does what a line `before` this one, of the same end, held.
    """
    changes: list[str] = []
    ticked: list[str] = []
    for landing in each(within(presence, "landings")):
        ref = words(within(landing, "ref"))
        merged = within(landing, "url") is not None or within(landing, "commit") is not None
        if ref and ref not in changes + ticked:
            (changes if merged else ticked).append(ref)
    changes += [merged for merged in reading.landings if merged not in changes]
    for name, held in (("landings", changes), ("ticked", ticked)):
        held += [ref for ref in each(within(before, name)) if isinstance(ref, str)]
    return list(dict.fromkeys(changes)), list(dict.fromkeys(ticked))


def tip(reading: Reading, presence: object, before: object) -> dict[str, str | None]:
    """Where a cell's tip was: what its log last named, then its presence's last tree.

    What a line `before` this one, of the same end, said of the tree stands in where
    neither says, its branch and commit only for the tree it named.
    """
    trees = each(within(presence, "trees"))
    was = within(before, "tip")
    # The presence speaks for the log's tree only where it holds that tree: a branch or a
    # commit of another tree isn't this one's.
    named = [tree for tree in trees if within(tree, "key") == reading.tip.tree]
    held = (named or [None])[-1] if reading.tip.tree else (trees or [None])[-1]
    tree = reading.tip.tree or words(within(held, "key")) or words(within(was, "tree"))
    same = was if tree is not None and within(was, "tree") == tree else None
    return {
        "tree": tree or reading.folder,
        "branch": reading.tip.branch
        or words(within(held, "branch"))
        or words(within(same, "branch")),
        "commit": reading.tip.commit
        or words(within(held, "commit"))
        or words(within(same, "commit")),
    }


def derived(hypha: str | None, session: str) -> str:
    """Give the address a cell is known by when nothing says: its hypha's or its id's end."""
    return hypha.rsplit("-", 1)[-1] if hypha else session[-8:].upper()


def unplaced(named: object) -> object:
    """Give what names a tree without where it says the tree is."""
    return named | {"path": None} if isinstance(named, dict) else named


def trees(
    reading: Reading, presence: object, before: object, machine: str
) -> list[dict[str, str | None]]:
    """Every tree a cell worked in or held, each with where it is and what it was at.

    Each has its branch, its commit, its machine, its path and its repository, as far as
    anything says. The log names a tree at each call of the work tool that went through, in
    the order the cell first worked there; its presence names those it held; and a line
    `before` this one, of the same end, those the presence has since let go. Of one tree the
    log's word outranks the presence's, and the presence's the older line's. A tree is on the
    machine its line is of unless whoever named it says another, so a room's trees aren't
    looked for at home. An older line's path is taken only where its version says paths as
    the work tool said them: one from before that may be a guess, and is left unsaid. A
    presence's is never taken: it names a tree by its folder's last part, which may be
    another tree's here, and the harness writes no path there.
    """
    logged = [{**said, "tree": tree} for tree, said in reading.tip.worked.items()]
    as_said = figure(within(before, "v")) >= PATHS_AS_SAID
    held = [unplaced(named) for named in each(within(presence, "trees"))]
    older = [named if as_said else unplaced(named) for named in each(within(before, "trees"))]
    found: dict[str, dict[str, str | None]] = {}
    for named in (*logged, *held, *older):
        tree = words(within(named, "tree")) or reading.tip.held(words(within(named, "key")))
        if tree is None:
            continue
        known = found.setdefault(tree, {"tree": tree})
        for name in ("branch", "commit", "machine", "path", "repo"):
            known[name] = known.get(name) or words(within(named, name))
    return [known | {"machine": known["machine"] or machine} for known in found.values()]


def own_lines(own: object, named: str, at_most: int) -> list[str]:
    """Take a cell's own lines under a name, as many and as long as a necromass keeps."""
    lines = [line for line in each(within(own, named)) if isinstance(line, str)]
    return [line[:LINE_AT_MOST] for line in lines[:at_most]]


def necromass(
    log: Path, found: os.stat_result, places: Places, standing: Standing, told: Told | None = None
) -> dict[str, object]:
    """Make the line for the session whose log this is, as it was found.

    What it is `told` outranks what the log, the record and the presence say, and a session
    the rule dropped ended by dieback when its thirty days were up. Where none of them says,
    what the humus held of this end before does.
    """
    told = told or Told()
    dropped = told.dropped
    before = told.before
    reading = read_log(log)
    # The log's name says which session it is, as every lookup of it is keyed.
    session = session_of(log)
    record = places.record(session)
    presence = standing.presences.get(session)
    hypha = (
        told.hypha
        or words(within(record, "quest"))
        or reading.hypha
        or words(within(presence, "quest"))
        or words(within(before, "hypha"))
    )
    addresses = each(within(presence, "addresses"))
    reading.landings, ticked = landed(reading, presence, before)
    learnt = own_lines(reading.own, "learnt", LEARNT_AT_MOST)
    undone = own_lines(reading.own, "undone", UNDONE_AT_MOST)
    reason, ended = ending(reading, record, presence, before)
    # The end it made of itself, as the machine's fallow record holds it, and otherwise as
    # the line the humus held of this end said, since that record is kept a while only.
    wrote = moment(reading.last) or local(found.st_mtime)
    own_end = places.own_end(session, wrote) or within(before, "own_end")
    asker = (
        told.ended_by
        or reading.asked
        or words(within(own_end, "cell"))
        or words(within(before, "ended_by"))
    )
    # An address the older line only worked out says nothing a hypha learnt since doesn't.
    was = words(within(before, "cell"))
    worked_out = was == derived(words(within(before, "hypha")), session)
    if dropped:
        how: str | None = DIEBACK
        why = f"{dropped.stood}, its log unwritten for thirty days"
        ended = dropped.at
    else:
        unkept = "no state" if places.state is None else "no record"
        basis = reason or ("no close" if record is not None else unkept)
        carried = rebuilt(reading, session, places)
        how, why = manner(reading, basis, asker, carried=carried, own=bool(learnt or undone))
        # One the harness's fallow record says ended itself unfinished did so by autolysis,
        # whatever it merged or said, unless a later log carries it on.
        if own_end is not None and not carried:
            how = AUTOLYSIS
    return {
        "v": VERSION,
        # The address it went by: its presence's, its hypha's, or its id's end.
        "cell": told.cell
        or words(addresses[0] if addresses else None)
        or (None if worked_out else was)
        or derived(hypha, session),
        "session": session,
        "machine": places.machine,
        "hypha": hypha,
        # The session it was forked from, the only forebear a log names.
        "before": session_of(Path(reading.parent)) if reading.parent else None,
        "born": written(moment(reading.born)),
        "ended": written(told.ended or ended),
        "how": how,
        "end_reason": why,
        # Who asked it to end, where the log or whoever wrote this says.
        "ended_by": asker,
        # The last its harness told it of its own record, where the machine's record of
        # readings still holds it, and otherwise as the line the humus held of this end said.
        "last_reading": places.readings.last(session, moment(reading.last) or local(found.st_mtime))
        or within(before, "last_reading"),
        # The end it made of itself with its work unfinished, where it made one.
        "own_end": own_end,
        # The line this session left at an end before this one, which whoever files this
        # names: a session the rule dropped that was reopened, or one resumed.
        "earlier": None,
        "turns": reading.turns,
        "eaten_usd": round(reading.eaten, 2),
        "expected_usd": reading.expected,
        "landings": reading.landings,
        "ticked": ticked,
        "tip": tip(reading, presence, before),
        # What a claim on a tree goes by is the session beside these, and each tree's key.
        "trees": trees(reading, presence, before, places.machine),
        "learnt": learnt,
        "undone": undone,
        "title": reading.title
        or words(within(presence, "title"))
        or words(within(before, "title")),
        "log": told.lies or str(log),
        # The size it was found at, which the next run holds it against: a log that grew
        # while it was read is read again.
        "log_bytes": found.st_size,
    }


# What is held of each line the humus has: what a count and a later line ask of it.
KEPT_OF_A_LINE = frozenset(
    {"v", "ended", "how", "ended_by", "learnt", "undone", "cell", "hypha", "landings"}
    | {"ticked", "tip", "title", "trees", "last_reading", "own_end"}
)


@dataclass
class Kept:
    """What the humus holds of one log."""

    # Its newest line at each size it was read at, the newest of them last, with only what
    # a later line or a count asks of it. A size is an end: the log of a session that went
    # on is longer.
    ends: dict[int, dict[str, object]] = field(default_factory=dict)
    # The sizes read as this version reads a log, which aren't read again: a line an older
    # version wrote is written anew, once, and a reader takes the newer.
    current: set[int] = field(default_factory=set)

    def take(self, line: object) -> None:
        """Take in one of its lines, the newest so far.

        Of two lines of one end, the one a newer version wrote is the newer wherever each
        is filed.
        """
        size = int(figure(within(line, "log_bytes")))
        held = self.ends.pop(size, None)
        if held is not None and figure(held["v"]) > figure(within(line, "v")):
            self.ends[size] = held
            return
        self.ends[size] = {name: within(line, name) for name in KEPT_OF_A_LINE}
        if within(line, "v") == VERSION:
            self.current.add(size)

    def own(self, size: int) -> bool | None:
        """Say whether its line at a size holds words of the cell's own, or nothing with none."""
        if (line := self.ends.get(size)) is None:
            return None
        return bool(each(line["learnt"]) or each(line["undone"]))

    def earlier(self, size: int) -> dict[str, str | None] | None:
        """Name its newest line of an end before the one read at `size`.

        A line read at the same size is of the same end, written by an older version.
        """
        others = [line for at, line in self.ends.items() if at != size]
        if not others:
            return None
        newest = others[-1]
        how = words(newest["how"])
        # The first version's word for what it couldn't tell, which this one leaves unsaid.
        return {"ended": words(newest["ended"]), "how": None if how == "unknown" else how}


def already(places: Places) -> dict[str, Kept]:
    """Each log the humus has a line for, with what it holds of it."""
    read: dict[str, Kept] = {}
    for day in sorted(places.lines.glob("*.jsonl")):
        # A line a crash cut short, even mid-character, says nothing, and the rest still do.
        with day.open(encoding="utf-8", errors="replace") as lines:
            for line in lines:
                try:
                    kept = json.loads(line)
                except ValueError, RecursionError:
                    continue
                if (log := words(within(kept, "log"))) is not None:
                    read.setdefault(log, Kept()).take(kept)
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


def local(at: float) -> datetime:
    """Give a moment the kernel counts in seconds, in this machine's zone."""
    return datetime.fromtimestamp(at, UTC).astimezone()


def fate(
    standing: Standing, log: Path, found: os.stat_result, now: float
) -> tuple[float, str | None] | None:
    """When a session ended, or nothing while it hasn't.

    One that has ended did so at its log's last write. One that hasn't, parked or held, is
    dropped by the rule once its log has gone thirty days unwritten, and is given with how
    it stood then.
    """
    stood = standing.of(session_of(log), found.st_mtime)
    if stood == "ended":
        return found.st_mtime, None
    due = found.st_mtime + DIEBACK_AFTER
    return (due, stood) if due <= now else None


def file(places: Places, line: dict[str, object], fallback: float) -> Path:
    """Add a line to the humus, under the day its cell ended, and give the day's file."""
    ended = moment(line["ended"]) or local(fallback)
    day = places.lines / f"{ended.date().isoformat()}.jsonl"
    keep(day, json.dumps(line, ensure_ascii=True, allow_nan=False))
    return day


def sweep(
    places: Places, standing: Standing, read: dict[str, Kept], now: float
) -> tuple[int, list[str]]:
    """Write a line for each ended session without one: how many, and the logs unread.

    `read` is what the humus already holds, and gains each line written.
    """
    wrote = 0
    unread: list[str] = []
    for log, found in places.logs(now):
        kept = read.setdefault(str(log), Kept())
        if found.st_size in kept.current:
            continue
        try:
            ended = fate(standing, log, found, now)
            if ended is None:
                continue
            at, stood = ended
            dropped = Dropped(local(at), stood) if stood else None
            told = Told(dropped=dropped, before=kept.ends.get(found.st_size))
            line = necromass(log, found, places, standing, told)
            line["earlier"] = kept.earlier(found.st_size)
            # A line that can't be written down costs its log's line like one unread.
            json.dumps(line, ensure_ascii=True, allow_nan=False)
        # Whatever one log holds, it costs that log's line and no other's: a sweep that
        # stopped at it would stop there every run.
        except Exception as why:  # noqa: BLE001
            unread.append(f"{log}: {type(why).__name__}: {why}")
            continue
        file(places, line, at)
        kept.take(line)
        wrote += 1
    return wrote, unread


def count(
    places: Places, standing: Standing, read: dict[str, Kept], day: str, now: float
) -> dict[str, object]:
    """Count a day's cells ended, and of them those that left words of their own.

    A cell ended on the day of its log's last write, or, dropped by the rule, thirty days
    on. Its own words are the learnt and undone lines it wrote as its last act, which the
    line the humus holds for its log, as it now stands, carries or doesn't; a sweep writes
    a line for every ended cell, so lines alone say nothing of what the cells left.
    """
    ended = 0
    own = 0
    without: list[dict[str, str]] = []
    for log, found in places.logs(now):
        days = {local(found.st_mtime + after).date().isoformat() for after in (0, DIEBACK_AFTER)}
        if day not in days:
            continue
        at = fate(standing, log, found, now)
        if at is None or local(at[0]).date().isoformat() != day:
            continue
        ended += 1
        left = read.get(str(log), Kept()).own(found.st_size)
        if left is None:
            without.append({"session": session_of(log), "log": str(log)})
        own += bool(left)
    return {
        "schema": "necromass.count/1",
        "day": day,
        "machine": places.machine,
        "ended": ended,
        "own": own,
        "written": ended - len(without),
        "without": without,
    }


def in_words(counted: dict[str, object]) -> str:
    """Say a count as a person reads it, each line saying what it's of."""
    cells = "cell" if counted["ended"] == 1 else "cells"
    whose = "its" if counted["own"] == 1 else "their"
    where = f"{counted['day']} on {counted['machine']}"
    lines = [f"{where}: {counted['ended']} {cells} ended, {counted['own']} left {whose} own words"]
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


def a_time(named: str) -> datetime:
    """Read a time as a log writes one, or a wrong ask."""
    if (read := moment(named)) is None:
        raise ValueError(named)
    return read


def a_machine(named: str) -> str:
    """Read a machine's name, which is a folder of the humus and never a way out of it."""
    if not named or named.startswith(".") or Path(named).name != named:
        raise ValueError(named)
    return named


def a_place(named: str) -> str:
    """Read where a log lies on its own machine: a whole path, on one line."""
    if not named.startswith("/") or not named.isprintable():
        raise ValueError(named)
    return named


# What only `write` takes, as the command line says each.
OF_WRITE = {"log": "<log>", "cell": "--cell", "hypha": "--hypha", "ended_by": "--ended-by"}
OF_WRITE |= {"ended": "--ended", "lies": "--lies"}


def asked(arguments: list[str]) -> argparse.Namespace:
    """Read what the command line asks for."""
    home = Path.home()
    state = Path(os.environ.get("XDG_STATE_HOME") or home / ".local/state")
    ask = Asked(prog="necromass")
    ask.add_argument("command", nargs="?", choices=["count", "sweep", "write"], default="count")
    ask.add_argument("log", nargs="?", type=Path)
    ask.add_argument("--day", type=a_day)
    ask.add_argument("--sessions", type=Path)
    ask.add_argument("--state", type=Path)
    ask.add_argument("--humus", type=Path, default=state / "humus")
    ask.add_argument("--machine", type=a_machine)
    ask.add_argument("--settled", type=float, default=30.0)
    ask.add_argument("--cell")
    ask.add_argument("--hypha")
    ask.add_argument("--ended-by")
    ask.add_argument("--ended", type=a_time)
    ask.add_argument("--lies", type=a_place)
    ask.add_argument("--proc", type=Path, default=Path("/proc"), help=argparse.SUPPRESS)
    ask.add_argument("--format", choices=["text", "json"], default="text")
    ask.add_argument("--json", dest="format", action="store_const", const="json")
    ask.add_argument("--version", action="version", version=f"necromass {VERSION}")
    read = ask.parse_args(arguments)
    if read.command == "write":
        # A log from elsewhere filed under this machine's name would say it ended here.
        if read.log is None or read.machine is None:
            ask.error("write takes a log and --machine, the machine its cell ran on")
        # Its neighbours are the logs kept beside it, where one carrying it on would be.
        # Its state is what was brought with it, or nothing: this machine's is of other
        # sessions, and would say of this one only that it kept no record.
        read.sessions = read.sessions or read.log.absolute().parent.parent
        return read
    if stray := [said for name, said in OF_WRITE.items() if getattr(read, name) is not None]:
        ask.error(f"{', '.join(stray)} is for write alone")
    read.sessions = read.sessions or home / ".pi/agent/sessions"
    read.state = read.state or state / "pi/agentic-harness.pi"
    # The bare name, as the mesh's presences name a machine: a Mac dresses its own with
    # `.local` or a domain.
    read.machine = read.machine or socket.gethostname().split(".", 1)[0]
    return read


def write(ask: argparse.Namespace, places: Places, standing: Standing) -> int:
    """Write the line of one log from elsewhere, and say where it went.

    Whoever asks says the session has ended, so this machine isn't asked whether it runs:
    its processes and rosters are another machine's. It is written whatever the humus
    holds of the log, and a reader takes the newest.
    """
    log: Path = ask.log.absolute()
    try:
        found = log.stat()
    except OSError as why:
        fail(NOT_FOUND, "the log isn't there", str(why))
    try:
        # The humus knows a log by what its line says it is, which is where it lies.
        kept = already(places).get(ask.lies or str(log), Kept())
    except OSError as why:
        fail(FAILED, "the humus couldn't be read", str(why))
    before = kept.ends.get(found.st_size)
    told = Told(ask.cell, ask.hypha, ask.ended_by, ask.ended, before=before, lies=ask.lies)
    try:
        line = necromass(log, found, places, standing, told)
        line["earlier"] = kept.earlier(found.st_size)
        json.dumps(line, ensure_ascii=True, allow_nan=False)
    # Whatever the log holds, it is said as the one thing that failed, as a sweep says it.
    except Exception as why:  # noqa: BLE001
        fail(FAILED, "the log couldn't be read", f"{log}: {type(why).__name__}: {why}")
    try:
        day = file(places, line, found.st_mtime)
    except OSError as why:
        fail(FAILED, "its necromass couldn't be written", str(why))
    if ask.format == "json":
        answer = {"schema": "necromass.written/1", "into": str(day), "line": line}
        print(json.dumps(answer, ensure_ascii=True))
    else:
        print(f"wrote  {line['session']}  {line['how'] or 'how unsaid'}  {day}")
    return 0


def main(arguments: list[str]) -> int:
    """Sweep, count or write one log's line, as asked."""
    ask = asked(arguments)
    places = Places(ask.sessions, ask.state, ask.humus, ask.machine, ask.settled * 60, ask.proc)
    now = time.time()
    if ask.command == "write":
        return write(ask, places, Standing.read(places, now))
    if not places.sessions.is_dir():
        fail(NOT_FOUND, "the session logs aren't there", str(places.sessions))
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
