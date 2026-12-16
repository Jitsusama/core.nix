"""Write the record of open work on the machine that keeps the quests: what no live cell holds.

open-quests writes, each hour, what every open quest of this machine leaves open, what each
quest that ended lately left unticked, and what the person said these last days. This reads
that list, asks each realm's node which cells are there, and writes the record of open work
as plain text, the file the open-work page, the launcher's row and `open-work` read:

    open-work-record write --list FOLDER --into FILE --node PROGRAM --realm NAME [--realm NAME]
                           [--words FILE] [--counts FILE]

So the record is a reading of the machine's own state, written after each list with no
session keeping it: a record a cell kept stopped the day that cell did.

A cell holds its quest while it is up to take a turn: standing `moving`, `quiet`, `needs-you`,
`stuck` or `paused`, in the words its node counts a standing by. One `dormant` holds nothing.
One `unreachable` is a cell this node can't see now, which says nothing of how it stands
where it runs: it holds its quest for half an hour from when it went out of reach, so a
machine a minute off the network names nothing unheld, and holds nothing after that. The
record says which a cell is and where.

The record opens with its counts and what it was read from. Its parts follow, each headed at
the margin by a figure, as `1. DRIVING OR ACTIVE: ...`, which is where `open-work` ends the
opening it shows. In this order:

- each open quest that leaves lines open with no live cell on it, under how it is marked:
  driving or active, queued, then on the bench or someday;
- each quest that ended in the list's three weeks leaving lines unticked that nobody has
  spoken for, with ten of its lines and a count of the rest;
- each line the person said these last days to a session on a quest no live cell holds
  now, which may be an ask nobody carries;
- each open quest its owner put down, by the words kept of it, counted apart;
- each quest still marked open that leaves no line open and has no live cell on it, or on
  any quest under it: nothing in its record says whether it is done or was dropped.

A quest whose documents stay home is counted by its id, with none of its words. What the
list says it left unread, cut short or had no room for is said in the opening, since the
record is short of it.

`--counts` names a file the same figures go in as JSON, for a program that judges them: when
the pass ran, how many items in how many quests no live cell holds, how many of them are of
quests marked driving or active, how many lines were said to a quest nobody holds, how many
quests the list left unread, and what is counted apart. It is laid after the record, so one
that is there says a record was written.

`--words` names a file of what was said of a quest by whoever answers for it, which no file
of the quest's own holds: `{"quests": {ID: {"as": HOW, "said": WORDS, "cell": ADDRESS}}}`.
`taken` with a `cell` gives an open quest to that cell while it is live; a list of cells that
carry it between them gives it to them while every one is live, since the lines of one that
is not are then nobody's. Such a quest is counted apart from one a cell is on, and named, so
a word that holds it can be weighed. `rests` lists an open quest as put down by its owner.
`closed`, `done`, `taken` and `rests` each settle what an ended quest left, which then is
counted and not listed: a taker carries those lines in a plan of its own quest, where they
are weighed as that quest's, so `taken` with no `cell` settles them, and with one it settles
them while every cell named is live. Any other word, as `named`, is shown beside its quest
and settles nothing. The file is whatever a session wrote, so it is read as data alone, and
a word shaped otherwise is left out and counted.

The list's folder is one another machine has a hand in. Every file is read through no link,
as a plain file under a bound, and each part against the size and SHA-256 its index names,
so a list caught half laid is refused. Every word shown has its control and format
characters left out. The record is written whole or not at all, through no link.

A pass writes nothing and fails, saying why, where the list can't be read whole or is of a
shape this doesn't read; where the list is more than two hours old, since a record made
from it would be dated now and read as new; where the words kept of quests are there and
can't be read, since every quest they hold would then be counted as nobody's; where a node
can't be asked; and where the nodes together list no session, or list sessions and name no
quest on any. The record that stands keeps saying what it said, and its page says how old
it is. A record that named every quest unheld because a node was down for a minute would
be worse than an old one.
"""

import argparse
import contextlib
import datetime as dt
import hashlib
import json
import os
import pathlib
import re
import stat
import subprocess
import sys
import textwrap
import unicodedata
from dataclasses import dataclass, field
from typing import Any, TypeIs

Json = dict[str, Any]

# The shape of list this reads, as open-quests.py numbers it.
VERSION = 2
# The index is a few kilobytes and a part under 200 KiB; a file past this is neither.
MOST_READ = 4 * 1024 * 1024
# The words kept of quests are a few hundred lines.
MOST_WORDS = 1024 * 1024
# A list names a few parts; one naming more than this is no list.
MOST_PARTS = 64
# The seconds a node may take to say its cells; it answers in under one.
NODE_WAIT = 30
# The oldest a list may be, in seconds, and how far ahead of this clock one may be dated.
# The list is written each hour and the record's readers take one two hours old as stopped,
# so a record made from an older list would be dated now and say what was true then.
OLDEST = 2 * 60 * 60
AHEAD = 10 * 60
# How long a cell out of reach holds its quest, in seconds: a machine drops off the network
# for a minute far more often than it goes for good.
OUT_OF_REACH = 30 * 60
# The record's lines are written this wide, as `open-work` sets them again to a terminal.
WIDTH = 100
# How many of a quest's open lines are shown, how many of an ended quest's, and how much of
# each. The record's readers turn one past a mebibyte away, so no part of it is unbounded.
MOST_SHOWN = 3
MOST_LEFT_SHOWN = 10
MOST_OF_A_LINE = 240
MOST_OF_A_WORD = 600
ENDS = "End of the record."
INDEX = "open-quests.json"
QUEST = re.compile(r"QEST-\d{8}-[0-9A-Z]{6}")
PART = re.compile(r"open-quests-(?:left-|lines-)?[ab]-\d\d+\.json")
# A cell's address as the node takes one, which it compares without regard to case.
ADDRESS = re.compile(r"[0-9A-Za-z]{1,32}")
# A realm's name as the node takes one. It is handed to the node as a word of its own, so
# one that opens with a dash, which the node would read as a flag, is none.
REALM = re.compile(r"[A-Za-z0-9_][A-Za-z0-9_-]{0,63}")
STAMP = "%Y-%m-%dT%H:%MZ"
# How a node says a cell stands that is up to take a turn: five of the seven words
# mycelium/src/swarm/standing.rs counts a standing by.
UP = {"moving", "quiet", "needs-you", "stuck", "paused"}
FAR = "unreachable"
# The words that settle what an ended quest left.
SETTLES = {"closed", "done", "taken", "rests"}
HIDDEN = {"Cc", "Cf", "Cs", "Co", "Cn", "Zl", "Zp"}
SPACE = re.compile(r"\s+")
# How a quest is marked, in the order the record lists them.
MARKS = ("driving", "active", "queued", "bench", "someday")
MOVING = {"driving", "active"}


class UnwrittenError(Exception):
    """Why no record is written, in words for whoever reads the unit's log."""


class FiguresError(Exception):
    """Why the record's figures are not beside a record that was written."""


@dataclass(frozen=True)
class Cell:
    """A session as its node says it: its address, how it stands, where, and on which quest."""

    name: str
    standing: str
    machine: str
    quest: str
    up: bool


@dataclass(frozen=True)
class Listed:
    """The list as it was read: when it was written, what it holds and what it left out."""

    at: dt.datetime
    quests: list[Json]
    left: list[Json]
    # What the person said, or None where the account's harness keeps no such lines.
    lines: list[Json] | None
    unread: int
    cut_short: int
    more: int


@dataclass
class Record:
    """What a pass found, each quest under what the record says of it."""

    at: str
    listed_at: str
    sessions: int = 0
    held: list[Json] = field(default_factory=list)
    worded: list[Json] = field(default_factory=list)
    unheld: list[Json] = field(default_factory=list)
    rests: list[Json] = field(default_factory=list)
    home: list[Json] = field(default_factory=list)
    left: list[Json] = field(default_factory=list)
    settled: list[Json] = field(default_factory=list)
    quiet: list[Json] = field(default_factory=list)
    asks: list[Json] | None = None
    unread: int = 0
    notes: list[str] = field(default_factory=list)


def raw(path: pathlib.Path, most: int) -> bytes:
    """Read a plain file whole, through no link and under a bound, or say why not."""
    try:
        opened = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    except OSError as fault:
        why = f"{path.name} can't be read: {fault.strerror}"
        raise UnwrittenError(why) from fault
    with os.fdopen(opened, "rb") as file:
        about = os.fstat(file.fileno())
        if not stat.S_ISREG(about.st_mode):
            why = f"{path.name} is no plain file"
            raise UnwrittenError(why)
        if about.st_size > most:
            why = f"{path.name} is larger than such a file is"
            raise UnwrittenError(why)
        return file.read(most + 1)[:most]


def parsed(holds: bytes, name: str) -> Any:  # noqa: ANN401 a file's JSON is whatever it holds
    """Read a file's JSON, or say that it is none."""
    try:
        return json.loads(holds)
    except (ValueError, RecursionError) as fault:
        # A file nested past what the reader follows is no JSON this reads either.
        why = f"{name} holds no JSON: {fault}"
        raise UnwrittenError(why) from fault


def part(folder: pathlib.Path, named: object, counts: str) -> list[Json]:
    """Read one part of the list as its index names it: its size, its SHA-256, its lines."""
    name = named.get("name") if isinstance(named, dict) else None
    if not isinstance(named, dict) or not isinstance(name, str):
        why = "the list's index names a part in no shape a part has"
        raise UnwrittenError(why)
    if not PART.fullmatch(name):
        why = f"the list's index names {name!r}, which is no part's name"
        raise UnwrittenError(why)
    holds = raw(folder / name, MOST_READ)
    if len(holds) != named.get("bytes") or hashlib.sha256(holds).hexdigest() != named.get("sha256"):
        why = f"{name} is not the part the list's index names"
        raise UnwrittenError(why)
    lines = parsed(holds, name)
    if not isinstance(lines, list) or len(lines) != named.get(counts):
        why = f"{name} holds other than the {counts} the list's index counts"
        raise UnwrittenError(why)
    return [line for line in lines if isinstance(line, dict)]


def its_quest(value: object) -> TypeIs[str]:
    """Say whether a value is a quest's id."""
    return isinstance(value, str) and QUEST.fullmatch(value) is not None


def parts(folder: pathlib.Path, named: object, counts: str) -> list[Json]:
    """Read every part a list of them names."""
    if not isinstance(named, list) or len(named) > MOST_PARTS:
        why = "the list's index names its parts in no shape a list has"
        raise UnwrittenError(why)
    return [line for one in named for line in part(folder, one, counts)]


def number(value: object) -> int:
    """Give a count the list's index holds, or none for what is no count."""
    return value if isinstance(value, int) and not isinstance(value, bool) and value > 0 else 0


def when(stamp: object) -> dt.datetime | None:
    """Read a time as the list writes one, or nothing for what is no time."""
    if not isinstance(stamp, str):
        return None
    try:
        return dt.datetime.strptime(stamp, STAMP).replace(tzinfo=dt.UTC)
    except ValueError:
        return None


def listed(folder: pathlib.Path, now: dt.datetime) -> Listed:
    """Read the list whole, or say why a record can't be made from it."""
    index = parsed(raw(folder / INDEX, MOST_READ), INDEX)
    if not isinstance(index, dict) or index.get("version") != VERSION:
        why = f"{INDEX} is no index of a list in the shape this reads"
        raise UnwrittenError(why)
    at, left, said = when(index.get("at")), index.get("left"), index.get("lines")
    if at is None:
        why = f"{INDEX} names no time its list was written"
        raise UnwrittenError(why)
    behind = (now - at).total_seconds()
    if not -AHEAD <= behind <= OLDEST:
        late = "ahead of this clock" if behind < 0 else "over two hours old"
        why = (
            f"the list is of {at.strftime(STAMP)}, {late}, and a record made now would read as new"
        )
        raise UnwrittenError(why)
    if not isinstance(left, dict):
        why = f"{INDEX} names no list of the quests that ended"
        raise UnwrittenError(why)
    lines = None
    if isinstance(said, dict) and said.get("there") is True:
        lines = parts(folder, said.get("parts"), "lines")
    quests = parts(folder, index.get("parts"), "quests")
    ended = parts(folder, left.get("parts"), "quests")
    return Listed(
        at=at,
        quests=[quest for quest in quests if its_quest(quest.get("id"))],
        left=[quest for quest in ended if its_quest(quest.get("id"))],
        lines=lines,
        unread=number(index.get("unread")),
        cut_short=number(index.get("unread_documents")) + number(left.get("unread_documents")),
        more=number(left.get("more")),
    )


def lately(since: object, now: dt.datetime) -> bool:
    """Say whether a cell went out of reach so lately that it still holds its quest."""
    if not isinstance(since, str):
        return False
    try:
        at = dt.datetime.fromisoformat(since)
    except ValueError:
        return False
    return at.tzinfo is not None and (now - at).total_seconds() < OUT_OF_REACH


def its_session(line: object) -> TypeIs[Json]:
    """Say whether a line a node said is a session's."""
    return isinstance(line, dict) and line.get("kind") == "cell" and line.get("type") == "session"


def cell(line: Json, now: dt.datetime) -> Cell | None:
    """Read a session's line as a cell, or as nothing where it says no standing."""
    name, standing, quest = line.get("name"), line.get("standing"), line.get("quest")
    if not isinstance(standing, str):
        return None
    # A session holds its quest by how it stands alone. Its address and its machine are
    # only said beside it, so one that names neither in a shape this reads still holds.
    return Cell(
        name=name.upper() if isinstance(name, str) and ADDRESS.fullmatch(name) else "",
        standing=plain(standing)[:MOST_OF_A_LINE],
        machine=plain(line.get("machine"))[:MOST_OF_A_LINE],
        quest=quest if its_quest(quest) else "",
        up=standing in UP or (standing == FAR and lately(line.get("unreachable_since"), now)),
    )


def asked(node: str, realm: str, now: dt.datetime) -> tuple[list[Cell], int]:
    """Ask a realm's node which sessions are there, and count those said in no shape read."""
    words = [node, "--realm", realm, "cells", "--all", "--output", "json"]
    try:
        said = subprocess.run(  # noqa: S603 the node's own command, named to this as a path
            words, capture_output=True, check=False, timeout=NODE_WAIT
        )
    except subprocess.TimeoutExpired as fault:
        why = f"{realm}'s node said nothing in {NODE_WAIT} seconds"
        raise UnwrittenError(why) from fault
    except OSError as fault:
        why = f"{realm}'s node couldn't be asked: {fault.strerror}"
        raise UnwrittenError(why) from fault
    if said.returncode:
        told = plain(said.stderr.decode(errors="replace"))[:MOST_OF_A_LINE]
        why = f"{realm}'s node couldn't say its cells: {told}"
        raise UnwrittenError(why)
    cells, away = [], 0
    for written in said.stdout.splitlines():
        try:
            line = json.loads(written)
        except ValueError, RecursionError:
            continue
        if its_session(line):
            found = cell(line, now)
            cells += [found] if found else []
            away += 0 if found else 1
    return cells, away


def words(path: pathlib.Path | None) -> tuple[dict[str, Json], str]:
    """Read what was said of quests, and say how many words were left out."""
    if path is None or not os.path.lexists(path):
        # None is kept yet, which is nothing to say.
        return {}, ""
    # One that is there and can't be read ends the pass: without it every quest a cell is
    # kept as carrying, or an owner put down, would be counted as nobody's for the hour.
    kept = parsed(raw(path, MOST_WORDS), path.name)
    quests = kept.get("quests") if isinstance(kept, dict) else None
    if not isinstance(quests, dict):
        why = f"{path.name} holds what was said of quests in no shape this reads"
        raise UnwrittenError(why)
    said = {
        quest: word
        for quest, word in quests.items()
        if its_quest(quest) and isinstance(word, dict) and isinstance(word.get("as"), str)
    }
    out = len(quests) - len(said)
    left_out = f"{counted(out, 'word')} said of quests left out, in no shape this reads."
    return said, left_out if out else ""


def plain(value: object) -> str:
    """Give words as one line a page may show: no control or format character, single spaces."""
    if not isinstance(value, str):
        return ""
    shown = "".join(" " if unicodedata.category(c) in HIDDEN else c for c in value)
    return SPACE.sub(" ", shown).strip()


def counted(count: int, noun: str) -> str:
    """Say a count with its noun, in the singular for one."""
    return f"{count} {noun}" if count == 1 else f"{count} {noun}s"


def tally(quests: list[Json]) -> str:
    """Say how many items in how many quests, as the record's first lines do."""
    items = sum(open_lines(quest) for quest in quests)
    return f"{counted(items, 'item')} in {counted(len(quests), 'quest')}"


def open_lines(quest: Json) -> int:
    """Give how many lines a quest leaves open, as its list counts them."""
    return number(quest.get("open"))


def short(quest: str) -> str:
    """Give the part of a quest's id a person says."""
    return quest.rsplit("-", 1)[-1]


def day(stamp: object) -> str:
    """Say a time of the list's as its day, or nothing for one that is no time."""
    at = when(stamp)
    return at.strftime("%a %-d %b") if at else ""


def marked(quest: Json) -> str:
    """Give how a quest is marked, or `unmarked` for a mark this doesn't know."""
    priority = quest.get("priority")
    return priority if priority in MARKS else "unmarked"


def under(quests: list[Json]) -> dict[str, list[str]]:
    """Give each quest's children, by the parent each names."""
    children: dict[str, list[str]] = {}
    for quest in quests:
        parent = quest.get("parent")
        if its_quest(parent):
            children.setdefault(parent, []).append(quest["id"])
    return children


def live_below(quest: str, children: dict[str, list[str]], live: dict[str, list[Cell]]) -> bool:
    """Say whether a live cell is on a quest or on any quest under it."""
    seen, level = set[str](), [quest]
    while level:
        if any(live.get(one) for one in level):
            return True
        seen.update(level)
        level = [kid for one in level for kid in children.get(one, []) if kid not in seen]
    return False


def carried(word: Json, answers: set[str]) -> bool:
    """Say whether a quest is kept as carried by cells that are every one live."""
    named = word.get("cell")
    cells = [named] if isinstance(named, str) else named
    if word.get("as") != "taken" or not isinstance(cells, list) or not cells:
        return False
    return all(isinstance(one, str) and one.upper() in answers for one in cells)


def judged(
    found: Record, quests: list[Json], cells: list[Cell], said: dict[str, Json]
) -> dict[str, list[Cell]]:
    """Put each open quest under what the record says of it, and give the cells by quest."""
    on: dict[str, list[Cell]] = {}
    for one in cells:
        on.setdefault(one.quest, []).append(one)
    live = {quest: [one for one in there if one.up] for quest, there in on.items()}
    answers = {one.name for one in cells if one.up and one.name}
    children = under(quests)
    for quest in quests:
        word = said.get(quest["id"], {})
        if not open_lines(quest):
            if not live_below(quest["id"], children, live):
                found.quiet.append(quest)
        elif live.get(quest["id"]):
            found.held.append(quest)
        elif carried(word, answers):
            found.worded.append(quest)
        elif quest.get("home"):
            found.home.append(quest)
        elif word.get("as") == "rests":
            found.rests.append(quest)
        else:
            found.unheld.append(quest)
    return on


def ended(found: Record, left: list[Json], cells: list[Cell], said: dict[str, Json]) -> None:
    """Put each quest that ended with lines left under whether anyone has spoken for them."""
    answers = {one.name for one in cells if one.up and one.name}
    for quest in left:
        if not open_lines(quest):
            continue
        word = said.get(quest["id"], {})
        # A taker named holds the lines only while it lives, as it would an open quest's.
        gone = word.get("as") == "taken" and "cell" in word and not carried(word, answers)
        settles = word.get("as") in SETTLES and not gone
        (found.settled if settles else found.left).append(quest)


def unheld_asks(found: Record, lines: list[Json] | None, on: dict[str, list[Cell]]) -> None:
    """Keep what the person said to a session on a quest that no live cell holds now."""
    if lines is None:
        return
    holding = {quest for quest, there in on.items() if any(one.up for one in there)}
    holding |= {quest["id"] for quest in found.worded}
    asks = [line for line in lines if its_quest(line.get("quest")) and line["quest"] not in holding]
    found.asks = sorted(asks, key=lambda line: plain(line.get("at")))


def order(quest: Json) -> tuple[int, float, str]:
    """Order quests by how they are marked, then the last touched first."""
    moved = when(quest.get("moved"))
    # One touched at no time the list tells goes last of its mark.
    return (
        MARKS.index(marked(quest)) if marked(quest) in MARKS else len(MARKS),
        (-moved.timestamp() if moved else 0.0),
        quest["id"],
    )


def wrap(text: str, lead: str, rest: str) -> str:
    """Wrap words at the record's width, breaking none: `open-work` joins lines by a space."""
    return textwrap.fill(
        text,
        WIDTH,
        initial_indent=lead,
        subsequent_indent=rest,
        break_on_hyphens=False,
        break_long_words=False,
    )


def cut(text: str) -> str:
    """Cut a line to what is shown of one, at a word."""
    if len(text) <= MOST_OF_A_LINE:
        return text
    return text[:MOST_OF_A_LINE].rsplit(" ", 1)[0] + " (and more)"


def items(quest: Json) -> list[str]:
    """Give a quest's open lines as the list holds them, each cut to what is shown."""
    lines = []
    documents = quest.get("documents")
    for document in documents if isinstance(documents, list) else []:
        held = document.get("items") if isinstance(document, dict) else None
        for item in held if isinstance(held, list) else []:
            if not isinstance(item, dict):
                continue
            withheld = f"(a line withheld: {plain(item.get('withheld')) or 'no reason given'})"
            lines.append(cut(plain(item.get("text")) or withheld))
    return lines


def heading(quest: Json) -> str:
    """Give a quest's title line: its title, then the part of its id a person says."""
    title = plain(quest.get("title"))[:MOST_OF_A_LINE] or "A quest whose title is kept home"
    return wrap(f"{title}  [{short(quest['id'])}]", "  ", "  ")


def whose(quest: Json, on: dict[str, list[Cell]]) -> str:
    """Say what cells are on a quest that holds nothing, or that none is."""
    there = on.get(quest["id"], [])
    if not there:
        return "no cell is on it"
    return "; ".join(
        f"its cell {one.name or 'of no address this reads'} is {one.standing}"
        + (f" on {one.machine}" if one.machine else "")
        for one in there[:3]
    )


def said_of(quest: Json, said: dict[str, Json]) -> list[str]:
    """Give what was said of a quest by whoever answers for it, where anything was."""
    word = plain(said.get(quest["id"], {}).get("said"))[:MOST_OF_A_WORD]
    return [wrap(f"Said of it: {word}", "    ", "    ")] if word else []


def titled(quest: Json, about: str, said: dict[str, Json]) -> list[str]:
    """Give a quest's first lines in the record: its title and what is said of it."""
    return ["", heading(quest), wrap(about, "    ", "    "), *said_of(quest, said)]


def block(quest: Json, about: str, said: dict[str, Json], most: int) -> list[str]:
    """Give a quest's lines in the record: its first lines, then its open lines."""
    shown = items(quest)[:most]
    lines = titled(quest, about, said) + [wrap(line, "    - ", "      ") for line in shown]
    more = open_lines(quest) - len(shown)
    return lines + ([f"      and {more} more"] if more > 0 else [])


def section(
    title: str, quests: list[Json], on: dict[str, list[Cell]], said: dict[str, Json]
) -> list[str]:
    """Give one part of the record: the open quests of a mark that no live cell holds."""
    if not quests:
        return []
    lines = [f"{title}: {tally(quests)}"]
    for quest in sorted(quests, key=order):
        touched = day(quest.get("moved"))
        about = ", ".join(
            word
            for word in (
                f"{open_lines(quest)} open",
                marked(quest),
                f"last touched {touched}" if touched else "",
                whose(quest, on),
            )
            if word
        )
        lines += block(quest, about, said, MOST_SHOWN)
    return lines


def short_of(found: Record, kept: Listed, away: int) -> list[str]:
    """Say what the record is short of: what the list left out and what a node said unread."""
    unread = f"{counted(kept.unread, 'quest')} unread" if kept.unread else ""
    cut_short = f"{counted(kept.cut_short, 'document')} cut short" if kept.cut_short else ""
    more = f"{counted(kept.more, 'ended quest')} it had no room for" if kept.more else ""
    left_out = ", ".join(word for word in (unread, cut_short, more) if word)
    return [
        f"The list left {left_out}, so this record is short of them." if left_out else "",
        (
            f"{counted(away, 'session')} a node listed in no shape this reads, and left out."
            if away
            else ""
        ),
        (
            "What the person said these last days is in no list here, so no line of it is read."
            if found.asks is None
            else ""
        ),
    ]


def head(found: Record) -> list[str]:
    """Give the record's first lines, which its page and its command read, and what it is."""
    moving = [quest for quest in found.unheld if marked(quest) in MOVING]
    home = (
        f"Not counted, and not dropped: {tally(found.home)} of quests whose documents are kept "
        f"home, with no live cell: {', '.join(short(quest['id']) for quest in found.home)}."
    )
    worded = (
        f"{tally(found.worded)} are held by no cell on them, only by a live cell kept as "
        f"carrying them: {', '.join(short(quest['id']) for quest in found.worded)}."
    )
    notes = [
        (
            f"Written {found.at} by the machine that keeps the quests, from its list of "
            f"{found.listed_at} and what its nodes said of {counted(found.sessions, 'session')}."
        ),
        (
            "An item has no live owner when no cell is on its quest that is up to take a turn, "
            "and no live cell is kept as saying it carries it. "
            f"{tally(found.held)} are held by a live cell on their quest and are not listed."
        ),
        worded if found.worded else "",
        home if found.home else "",
        f"Ended with lines left and settled: {tally(found.settled)}." if found.settled else "",
        *found.notes,
    ]
    return [
        f"OPEN WORK WITH NO LIVE OWNER: {tally(found.unheld)}",
        f"DRIVING OR ACTIVE AMONG THEM: {tally(moving)}",
        f"ENDED WITH LINES LEFT AND NO OWNER: {tally(found.left)}",
        "STILL MARKED OPEN WITH NOBODY ON THEM AND NOTHING LEFT: "
        + counted(len(found.quiet), "quest"),
        "",
        *(wrap(note, "", "") for note in notes if note),
    ]


def left_part(found: Record, said: dict[str, Json]) -> list[str]:
    """Give what quests that ended lately left unticked that nobody has spoken for."""
    if not found.left:
        return []
    lines = [
        f"ENDED WITH LINES LEFT AND NO OWNER: {tally(found.left)}",
        wrap(
            "Each of these quests ended with a line still unticked, and nothing kept says "
            "whose that line is now.",
            "  ",
            "  ",
        ),
    ]
    for quest in found.left:
        about = f"{open_lines(quest)} left, was {marked(quest)}, ended {day(quest.get('moved'))}"
        lines += block(quest, about, said, MOST_LEFT_SHOWN)
    return lines


def asks_part(found: Record, titles: dict[str, str]) -> list[str]:
    """Give what the person said to a session on a quest that no live cell holds now."""
    if not found.asks:
        return []
    lines = [
        f"SAID TO A QUEST NO LIVE CELL HOLDS NOW: {counted(len(found.asks), 'line')}",
        wrap(
            "What the person said these last days to a session on a quest that no live cell "
            "holds now. Each may be an ask nobody carries, or a word that needed no answer.",
            "  ",
            "  ",
        ),
    ]
    for line in found.asks:
        try:
            at = dt.datetime.fromisoformat(plain(line.get("at"))).astimezone(dt.UTC)
        except ValueError:
            at = None
        said = at.strftime("%a %-d %b %H:%M UTC") if at else "At no time the list tells"
        title = titles.get(line["quest"]) or "a quest whose title is kept home"
        to = plain(line.get("address"))[:MOST_OF_A_LINE] or "a session it doesn't name"
        about = f"{said}, to {to}, on {title}  [{short(line['quest'])}]"
        text = cut(plain(line.get("text"))) or "(a line whose words the list holds back)"
        lines += ["", wrap(about, "  ", "  "), wrap(text, "    - ", "      ")]
    return lines


def rests_part(found: Record, said: dict[str, Json]) -> list[str]:
    """Give the open quests their owners put down, which are counted apart."""
    if not found.rests:
        return []
    lines = [f"PUT DOWN BY ITS OWNER: {tally(found.rests)}"]
    for quest in sorted(found.rests, key=order):
        lines += titled(quest, f"{open_lines(quest)} open, {marked(quest)}", said)
    return lines


def quiet_part(found: Record, on: dict[str, list[Cell]], said: dict[str, Json]) -> list[str]:
    """Give the quests still marked open that leave nothing written and that no cell is on."""
    if not found.quiet:
        return []
    lines = [
        "STILL MARKED OPEN WITH NOBODY ON THEM AND NOTHING LEFT: "
        + counted(len(found.quiet), "quest"),
        wrap(
            "Each is marked open, leaves no line open, and has no live cell on it or on any "
            "quest under it: nothing in its record says whether it is done or was dropped.",
            "  ",
            "  ",
        ),
    ]
    for quest in sorted(found.quiet, key=order):
        touched = day(quest.get("moved"))
        about = f"{marked(quest)}, last touched {touched or 'at no time kept'}, {whose(quest, on)}"
        lines += titled(quest, about, said)
    return lines


def text(found: Record, kept: Listed, on: dict[str, list[Cell]], said: dict[str, Json]) -> str:
    """Give the record whole, as the plain text its readers take."""
    by_mark: dict[str, list[Json]] = {"moving": [], "queued": [], "later": []}
    for quest in found.unheld:
        mark = marked(quest)
        by_mark["moving" if mark in MOVING else "queued" if mark == "queued" else "later"].append(
            quest
        )
    titles = {quest["id"]: plain(quest.get("title"))[:MOST_OF_A_LINE] for quest in kept.quests}
    parts_ = [
        section("DRIVING OR ACTIVE", by_mark["moving"], on, said),
        section("QUEUED", by_mark["queued"], on, said),
        section("ON THE BENCH, SOMEDAY OR UNMARKED", by_mark["later"], on, said),
        left_part(found, said),
        asks_part(found, titles),
        rests_part(found, said),
        quiet_part(found, on, said),
    ]
    lines = head(found)
    # Each part is headed at the margin by its figure, after an empty line: that pair is
    # where `open-work` ends the opening it shows (open-work/src/record.rs).
    for figure, lines_ in enumerate((one for one in parts_ if one), start=1):
        lines += ["", f"{figure}. {lines_[0]}", *lines_[1:]]
    return "\n".join([*lines, "", ENDS]) + "\n"


def pair(quests: list[Json]) -> Json:
    """Give how many items in how many quests, as numbers."""
    return {"items": sum(open_lines(quest) for quest in quests), "quests": len(quests)}


def counts(found: Record, kept: Listed, now: dt.datetime) -> Json:
    """Give the record's figures as the file a program reads holds them."""
    by_mark = dict.fromkeys((*MARKS, "unmarked"), 0)
    for quest in found.unheld:
        by_mark[marked(quest)] += open_lines(quest)
    unheld = pair(found.unheld)
    asks = {
        "asks_no_live_owner": {
            "count": len(found.asks or []),
            "target": 0,
            "as_of": kept.at.strftime("%Y-%m-%d"),
            "means": "lines the person said in the list's last days to a session on a quest "
            "that no live cell holds now, each read by nobody as an ask or as none",
        }
    }
    return {
        "at": now.strftime("%Y-%m-%dT%H:%M:%SZ"),
        "list_at": kept.at.strftime(STAMP),
        "open_work_no_live_owner": {
            "count": unheld["items"],
            "quests": unheld["quests"],
            "target": 0,
            "driving_or_active": by_mark["driving"] + by_mark["active"],
            "queued": by_mark["queued"],
            "bench_or_someday": by_mark["bench"] + by_mark["someday"] + by_mark["unmarked"],
            "means": "open lines of open quests that no cell up to take a turn is on and no "
            "live cell is kept as carrying, leaving out those put down by their owner",
        },
        # No figure is written where the list holds no lines of the person's: none said is
        # not none read.
        **(asks if found.asks is not None else {}),
        "quests_unread": found.unread,
        "held": pair(found.held),
        "held_by_word": pair(found.worded),
        "apart": {"put_down": pair(found.rests), "kept_home": pair(found.home)},
        "ended_with_lines_left": {"no_owner": pair(found.left), "settled": pair(found.settled)},
        "marked_open_with_nobody_and_nothing_left": len(found.quiet),
        "sessions": found.sessions,
    }


def lay(path: pathlib.Path, holds: bytes) -> None:
    """Write a file whole or not at all, through a file of its own and no link."""
    # One name, so what a pass that was stopped left there is cleared by the next.
    new = path.with_name(f".{path.name}.new")
    with contextlib.suppress(FileNotFoundError):
        new.unlink()
    opened = os.open(new, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW, 0o644)
    try:
        with os.fdopen(opened, "wb") as file:
            file.write(holds)
        new.replace(path)
    except BaseException:
        with contextlib.suppress(OSError):
            new.unlink()
        raise


def nodes(told: argparse.Namespace, now: dt.datetime) -> tuple[list[Cell], int]:
    """Ask every realm's node its sessions, or say why who is live can't be told."""
    cells: list[Cell] = []
    away = 0
    for realm in told.realm:
        there, turned = asked(told.node, realm, now)
        cells += there
        away += turned
    # A realm joined and not yet used lists none, which is no fault; all of them listing
    # none is a node that knows too little to name anything unheld.
    if not cells:
        why = "no node lists a session, so who is live can't be told"
        raise UnwrittenError(why)
    # Sessions with no quest among them are a node that says a quest in words this
    # doesn't read: every quest would be written as nobody's.
    if not any(one.quest for one in cells):
        why = f"the nodes list {counted(len(cells), 'session')} and name no quest on any"
        raise UnwrittenError(why)
    return cells, away


def write(told: argparse.Namespace) -> Record:
    """Make one pass: read the list, ask the nodes, and lay the record."""
    now = dt.datetime.now(dt.UTC)
    kept = listed(told.list, now)
    said, note = words(told.words)
    cells, away = nodes(told, now)
    found = Record(
        at=now.strftime("%a %-d %b %Y %H:%M UTC"),
        listed_at=kept.at.strftime(STAMP),
        sessions=len(cells),
        unread=kept.unread,
    )
    on = judged(found, kept.quests, cells, said)
    ended(found, kept.left, cells, said)
    unheld_asks(found, kept.lines, on)
    found.notes = [*short_of(found, kept, away), note]
    lay(told.into, text(found, kept, on, said).encode())
    if told.counts:
        try:
            lay(told.counts, json.dumps(counts(found, kept, now), indent=1).encode() + b"\n")
        except OSError as fault:
            raise FiguresError(fault.strerror or str(fault)) from fault
    return found


def main() -> int:
    """Run the one thing it does, and say what it wrote."""
    asked_ = argparse.ArgumentParser(
        prog="open-work-record", description=(__doc__ or "").split("\n", maxsplit=1)[0]
    )
    does = asked_.add_subparsers(dest="does", required=True)
    writes = does.add_parser("write", help="read the list, ask the nodes and write the record")
    writes.add_argument(
        "--list", type=pathlib.Path, required=True, help="the folder open-quests writes into"
    )
    writes.add_argument("--into", type=pathlib.Path, required=True, help="the record's file")
    writes.add_argument("--node", required=True, help="the node's command, asked for its cells")
    writes.add_argument(
        "--realm", action="append", required=True, help="a realm whose node is asked"
    )
    writes.add_argument(
        "--words", type=pathlib.Path, help="a file of what was said of quests, where one is kept"
    )
    writes.add_argument(
        "--counts", type=pathlib.Path, help="a file the record's figures go in, as JSON"
    )
    told = asked_.parse_args()
    for realm in told.realm:
        if not REALM.fullmatch(realm):
            print(f"open-work-record: {realm!r} is no realm's name", file=sys.stderr)
            return 2
    try:
        found = write(told)
    except UnwrittenError as why:
        print(f"open-work-record: no record is written: {why}", file=sys.stderr)
        return 1
    except OSError as why:
        print(f"open-work-record: the record can't be written: {why}", file=sys.stderr)
        return 1
    except FiguresError as why:
        print(
            f"open-work-record: the record is written, its figures are not: {why}", file=sys.stderr
        )
        return 1
    print(
        f"{tally(found.unheld)} with no live owner, {tally([*found.held, *found.worded])} held, "
        f"{tally(found.left)} left by quests that ended, "
        f"{counted(len(found.quiet), 'quest')} quiet, of {counted(found.sessions, 'session')}"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
