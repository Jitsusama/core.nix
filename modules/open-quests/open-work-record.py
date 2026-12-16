"""Write the record of open work on the machine that keeps the quests: what no live cell holds.

open-quests writes, each hour, what every open quest of this machine leaves open, and what
each quest that ended lately left unticked. This reads that list, asks each realm's node
which cells are there, and writes the record of open work as plain text, the file the
open-work page, the launcher's row and `open-work` read:

    open-work-record write --list FOLDER --into FILE --node PROGRAM --realm NAME [--realm NAME]
                           [--words FILE] [--counts FILE]

So the record is a reading of the machine's own state, written by a timer with no session
keeping it: a record a cell kept stopped the day that cell did.

A cell holds its quest while it is up to take a turn: standing `moving`, `quiet`, `needs-you`,
`stuck` or `paused`, as its node says it. One `dormant` or `unreachable` holds nothing, and
the record says which it is and where. The record lists, in this order:

- each open quest that leaves lines open with no live cell on it, under how it is marked:
  driving or active, queued, then on the bench or someday;
- each quest that ended in the list's three weeks leaving lines unticked that nobody has
  spoken for;
- each open quest its owner put down, by the words kept of it, counted apart;
- each quest still marked open that leaves no line open and has no live cell on it, or on
  any quest under it: nothing in its record says whether it is done or was dropped.

A quest whose documents stay home is counted by its id, with none of its words.

`--counts` names a file the same figures go in as JSON, for a program that judges them: when
the pass ran, how many items in how many quests no live cell holds, how many of them are of
quests marked driving or active, and what is counted apart. It is laid after the record, so
one that is there says a record was written.

`--words` names a file of what was said of a quest by whoever answers for it, which no file
of the quest's own holds: `{"quests": {ID: {"as": HOW, "said": WORDS, "cell": ADDRESS}}}`.
`taken` with a `cell` gives an open quest to that cell while it is live; a list of cells that
carry it between them gives it to them while every one is live, since the lines of one that
is not are then nobody's. `rests` lists an
open quest as put down by its owner. `closed`, `done`, `taken` and `rests` each settle what
an ended quest left, which then is counted and not listed. Any other word, as `named`, is
shown beside its quest and settles nothing. The file is whatever a session wrote, so it is
read as data alone: a word shaped otherwise is left out and counted, and a file that can't
be read is said in the record, which is then written without it.

The list's folder is one another machine has a hand in. Every file is read through no link,
as a plain file under a bound, and each part against the size and SHA-256 its index names,
so a list caught half laid is refused. Every word shown has its control and format
characters left out. The record is written whole or not at all, through no link.

A pass that can't read the list whole, or can't ask a node, or is told of no session by one,
writes nothing and fails: the record that stands keeps saying what it said, and its page
says how old it is. A record that named every quest unheld because a node was down for a
minute would be worse than an old one.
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

# The index is a few kilobytes and a part under 200 KiB; a file past this is neither.
MOST_READ = 4 * 1024 * 1024
# The words kept of quests are a few hundred lines.
MOST_WORDS = 1024 * 1024
# A list names a few parts; one naming more than this is no list.
MOST_PARTS = 64
# The seconds a node may take to say its cells; it answers in under one.
NODE_WAIT = 30
# The record's lines are written this wide, as `open-work` sets them again to a terminal.
WIDTH = 100
# How many of a quest's open lines are shown, and how much of each.
MOST_SHOWN = 3
MOST_OF_A_LINE = 240
MOST_OF_A_WORD = 600
ENDS = "End of the record."
INDEX = "open-quests.json"
QUEST = re.compile(r"QEST-\d{8}-[0-9A-Z]{6}")
PART = re.compile(r"open-quests-(?:left-)?[ab]-\d\d+\.json")
ADDRESS = re.compile(r"[0-9A-Z]{4,12}")
MACHINE = re.compile(r"[A-Za-z0-9][A-Za-z0-9._-]{0,63}")
REALM = re.compile(r"[a-z][a-z0-9-]{0,31}")
STAMP = "%Y-%m-%dT%H:%MZ"
# How a node says a cell stands that is up to take a turn.
UP = {"moving", "quiet", "needs-you", "stuck", "paused"}
# The words that settle what an ended quest left.
SETTLES = {"closed", "done", "taken", "rests"}
HIDDEN = {"Cc", "Cf", "Cs", "Co", "Cn", "Zl", "Zp"}
SPACE = re.compile(r"\s+")
# How a quest is marked, in the order the record lists them.
MARKS = ("driving", "active", "queued", "bench", "someday")
MOVING = {"driving", "active"}


class UnwrittenError(Exception):
    """Why no record is written, in words for whoever reads the unit's log."""


@dataclass(frozen=True)
class Cell:
    """A session as its node says it: its address, how it stands, where, and on which quest."""

    name: str
    standing: str
    machine: str
    quest: str

    @property
    def up(self) -> bool:
        """Whether it is there to take a turn."""
        return self.standing in UP


@dataclass
class Record:
    """What a pass found, each quest under what the record says of it."""

    at: str
    listed_at: str
    sessions: int = 0
    held: list[Json] = field(default_factory=list)
    unheld: list[Json] = field(default_factory=list)
    rests: list[Json] = field(default_factory=list)
    home: list[Json] = field(default_factory=list)
    left: list[Json] = field(default_factory=list)
    settled: list[Json] = field(default_factory=list)
    quiet: list[Json] = field(default_factory=list)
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
    except ValueError as fault:
        why = f"{name} holds no JSON: {fault}"
        raise UnwrittenError(why) from fault


def part(folder: pathlib.Path, named: object) -> list[Json]:
    """Read one part of the list as its index names it: its size, its SHA-256, its quests."""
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
    if not isinstance(lines, list) or len(lines) != named.get("quests"):
        why = f"{name} holds other than the quests the list's index counts"
        raise UnwrittenError(why)
    return [line for line in lines if isinstance(line, dict) and its_quest(line.get("id"))]


def its_quest(value: object) -> TypeIs[str]:
    """Say whether a value is a quest's id."""
    return isinstance(value, str) and QUEST.fullmatch(value) is not None


def parts(folder: pathlib.Path, named: object) -> list[Json]:
    """Read every part a list of them names."""
    if not isinstance(named, list) or len(named) > MOST_PARTS:
        why = "the list's index names its parts in no shape a list has"
        raise UnwrittenError(why)
    return [line for one in named for line in part(folder, one)]


def listed(folder: pathlib.Path) -> tuple[str, list[Json], list[Json]]:
    """Read the list whole: when it was written, each open quest, and each that ended lately."""
    index = parsed(raw(folder / INDEX, MOST_READ), INDEX)
    if not isinstance(index, dict) or not isinstance(index.get("at"), str):
        why = f"{INDEX} is no index of a list"
        raise UnwrittenError(why)
    left = index.get("left")
    ended = parts(folder, left.get("parts")) if isinstance(left, dict) else []
    return index["at"], parts(folder, index.get("parts")), ended


def cell(line: object) -> Cell | None:
    """Read one line a node said as a session on a quest, or as nothing."""
    if not isinstance(line, dict) or line.get("kind") != "cell" or line.get("type") != "session":
        return None
    name, standing, machine = line.get("name"), line.get("standing"), line.get("machine")
    if not (isinstance(name, str) and ADDRESS.fullmatch(name)):
        return None
    if not (isinstance(machine, str) and MACHINE.fullmatch(machine)):
        return None
    if not isinstance(standing, str):
        return None
    quest = line.get("quest")
    return Cell(name, plain(standing), machine, quest if its_quest(quest) else "")


def asked(node: str, realm: str) -> list[Cell]:
    """Ask a realm's node which sessions are there, or say why it couldn't be asked."""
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
    cells = []
    for written in said.stdout.splitlines():
        with contextlib.suppress(ValueError):
            found = cell(json.loads(written))
            if found:
                cells.append(found)
    if not cells:
        why = f"{realm}'s node lists no session, so who is live can't be told"
        raise UnwrittenError(why)
    return cells


def words(path: pathlib.Path | None) -> tuple[dict[str, Json], str]:
    """Read what was said of quests, with why it couldn't be read or how many were left out."""
    if path is None or not os.path.lexists(path):
        # None is kept yet, which is nothing to say.
        return {}, ""
    try:
        kept = parsed(raw(path, MOST_WORDS), path.name)
    except UnwrittenError as why:
        return {}, f"What was said of quests couldn't be read, so none of it is here: {why}."
    quests = kept.get("quests") if isinstance(kept, dict) else None
    if not isinstance(quests, dict):
        return {}, "What was said of quests is in no shape this reads, so none of it is here."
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
    count = quest.get("open")
    return count if isinstance(count, int) and not isinstance(count, bool) and count > 0 else 0


def short(quest: str) -> str:
    """Give the part of a quest's id a person says."""
    return quest.rsplit("-", 1)[-1]


def day(stamp: object) -> str:
    """Say a time of the list's as its day, or nothing for one that is no time."""
    if not isinstance(stamp, str):
        return ""
    try:
        return dt.datetime.strptime(stamp, STAMP).replace(tzinfo=dt.UTC).strftime("%a %-d %b")
    except ValueError:
        return ""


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
    return all(isinstance(one, str) and one in answers for one in cells)


def judged(
    found: Record, quests: list[Json], cells: list[Cell], said: dict[str, Json]
) -> dict[str, list[Cell]]:
    """Put each open quest under what the record says of it, and give the cells by quest."""
    on: dict[str, list[Cell]] = {}
    for one in cells:
        on.setdefault(one.quest, []).append(one)
    live = {quest: [one for one in there if one.up] for quest, there in on.items()}
    answers = {one.name for one in cells if one.up}
    children = under(quests)
    for quest in quests:
        word = said.get(quest["id"], {})
        if not open_lines(quest):
            if not live_below(quest["id"], children, live):
                found.quiet.append(quest)
        elif live.get(quest["id"]) or carried(word, answers):
            found.held.append(quest)
        elif quest.get("home"):
            found.home.append(quest)
        elif word.get("as") == "rests":
            found.rests.append(quest)
        else:
            found.unheld.append(quest)
    return on


def ended(found: Record, left: list[Json], said: dict[str, Json]) -> None:
    """Put each quest that ended with lines left under whether anyone has spoken for them."""
    for quest in left:
        if not open_lines(quest):
            continue
        settles = said.get(quest["id"], {}).get("as") in SETTLES
        (found.settled if settles else found.left).append(quest)


def order(quest: Json) -> tuple[int, str, str]:
    """Order quests by how they are marked, then the last touched first."""
    mark = marked(quest)
    moved = quest.get("moved")
    at = MARKS.index(mark) if mark in MARKS else len(MARKS)
    # The last touched first: a later time sorts ahead, so its characters are turned about.
    back = "".join(chr(0x7F - ord(c)) for c in moved) if isinstance(moved, str) else "~"
    return at, back, quest["id"]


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


def items(quest: Json) -> list[str]:
    """Give a quest's open lines as the list holds them, each cut to what is shown."""
    lines = []
    for document in quest.get("documents") or []:
        for item in document.get("items") or [] if isinstance(document, dict) else []:
            text = plain(item.get("text")) if isinstance(item, dict) else ""
            if not text:
                text = f"(a line withheld: {plain(item.get('withheld')) or 'no reason given'})"
            if len(text) > MOST_OF_A_LINE:
                text = text[:MOST_OF_A_LINE].rsplit(" ", 1)[0] + " (and more)"
            lines.append(text)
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
    return "; ".join(f"its cell {one.name} is {one.standing} on {one.machine}" for one in there[:3])


def said_of(quest: Json, said: dict[str, Json]) -> list[str]:
    """Give what was said of a quest by whoever answers for it, where anything was."""
    word = plain(said.get(quest["id"], {}).get("said"))[:MOST_OF_A_WORD]
    return [wrap(f"Said of it: {word}", "    ", "    ")] if word else []


def titled(quest: Json, about: str, said: dict[str, Json]) -> list[str]:
    """Give a quest's first lines in the record: its title and what is said of it."""
    return ["", heading(quest), wrap(about, "    ", "    "), *said_of(quest, said)]


def block(quest: Json, about: str, said: dict[str, Json], most: int | None) -> list[str]:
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
    lines = ["", f"{title}: {tally(quests)}"]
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


def head(found: Record) -> list[str]:
    """Give the record's first lines, which its page and its command read, and what it is."""
    moving = [quest for quest in found.unheld if marked(quest) in MOVING]
    home = (
        f"Not counted, and not dropped: {tally(found.home)} of quests whose documents are kept "
        f"home, with no live cell: {', '.join(short(quest['id']) for quest in found.home)}."
    )
    notes = [
        (
            f"Written {found.at} by the machine that keeps the quests, from its list of "
            f"{found.listed_at} and what its nodes said of {counted(found.sessions, 'session')}."
        ),
        (
            "An item has no live owner when no cell is on its quest that is up to take a turn, "
            "and no live cell is kept as saying it carries it. "
            f"{tally(found.held)} are held by a live cell and are not listed."
        ),
        home if found.home else "",
        *found.notes,
    ]
    return [
        f"OPEN WORK WITH NO LIVE OWNER: {tally(found.unheld)}",
        f"DRIVING OR ACTIVE AMONG THEM: {tally(moving)}",
        f"ENDED WITH LINES LEFT AND NO OWNER: {tally(found.left)}",
        f"STILL MARKED OPEN WITH NOBODY ON THEM AND NOTHING LEFT: {len(found.quiet)} quests",
        "",
        *(wrap(note, "", "") for note in notes if note),
    ]


def left_part(found: Record, said: dict[str, Json]) -> list[str]:
    """Give what quests that ended lately left unticked, and how much of it is settled."""
    lines = []
    if found.left:
        lines += [
            "",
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
        lines += block(quest, about, said, None)
    if found.settled:
        lines += ["", wrap(f"Ended with lines left and settled: {tally(found.settled)}.", "", "")]
    return lines


def rests_part(found: Record, said: dict[str, Json]) -> list[str]:
    """Give the open quests their owners put down, which are counted apart."""
    if not found.rests:
        return []
    lines = ["", f"PUT DOWN BY ITS OWNER: {tally(found.rests)}"]
    for quest in sorted(found.rests, key=order):
        lines += titled(quest, f"{open_lines(quest)} open, {marked(quest)}", said)
    return lines


def quiet_part(found: Record, on: dict[str, list[Cell]], said: dict[str, Json]) -> list[str]:
    """Give the quests still marked open that leave nothing written and that no cell is on."""
    if not found.quiet:
        return []
    lines = [
        "",
        f"STILL MARKED OPEN WITH NOBODY ON THEM AND NOTHING LEFT: {len(found.quiet)} quests",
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


def text(found: Record, on: dict[str, list[Cell]], said: dict[str, Json]) -> str:
    """Give the record whole, as the plain text its readers take."""
    by_mark: dict[str, list[Json]] = {"moving": [], "queued": [], "later": []}
    for quest in found.unheld:
        mark = marked(quest)
        by_mark["moving" if mark in MOVING else "queued" if mark == "queued" else "later"].append(
            quest
        )
    lines = [
        *head(found),
        *section("DRIVING OR ACTIVE", by_mark["moving"], on, said),
        *section("QUEUED", by_mark["queued"], on, said),
        *section("ON THE BENCH, SOMEDAY OR UNMARKED", by_mark["later"], on, said),
        *left_part(found, said),
        *rests_part(found, said),
        *quiet_part(found, on, said),
        "",
        ENDS,
    ]
    return "\n".join(lines) + "\n"


def pair(quests: list[Json]) -> Json:
    """Give how many items in how many quests, as numbers."""
    return {"items": sum(open_lines(quest) for quest in quests), "quests": len(quests)}


def counts(found: Record, now: dt.datetime) -> Json:
    """Give the record's figures as the file a program reads holds them."""
    by_mark = dict.fromkeys((*MARKS, "unmarked"), 0)
    for quest in found.unheld:
        by_mark[marked(quest)] += open_lines(quest)
    unheld = pair(found.unheld)
    return {
        "at": now.strftime("%Y-%m-%dT%H:%M:%SZ"),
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
        "held": pair(found.held),
        "apart": {"put down": pair(found.rests), "kept home": pair(found.home)},
        "ended_with_lines_left": {"no_owner": pair(found.left), "settled": pair(found.settled)},
        "marked_open_with_nobody_and_nothing_left": len(found.quiet),
        "sessions": found.sessions,
    }


def lay(path: pathlib.Path, holds: bytes) -> None:
    """Write a file whole or not at all, through a file of this pass's own and no link."""
    new = path.with_name(f".{path.name}.{os.getpid()}.new")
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


def write(told: argparse.Namespace) -> Record:
    """Make one pass: read the list, ask the nodes, and lay the record."""
    listed_at, quests, left = listed(told.list)
    cells = [one for realm in told.realm for one in asked(told.node, realm)]
    said, note = words(told.words)
    now = dt.datetime.now(dt.UTC)
    written = now.strftime("%a %-d %b %Y %H:%M UTC")
    found = Record(at=written, listed_at=listed_at, sessions=len(cells), notes=[note])
    on = judged(found, quests, cells, said)
    ended(found, left, said)
    lay(told.into, text(found, on, said).encode())
    if told.counts:
        lay(told.counts, json.dumps(counts(found, now), indent=1).encode() + b"\n")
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
    if not all(REALM.fullmatch(realm) for realm in told.realm):
        print("open-work-record: a realm is named in no shape a realm's name has", file=sys.stderr)
        return 2
    try:
        found = write(told)
    except UnwrittenError as why:
        print(f"open-work-record: no record is written: {why}", file=sys.stderr)
        return 1
    except OSError as why:
        print(f"open-work-record: the record can't be written: {why}", file=sys.stderr)
        return 1
    print(
        f"{tally(found.unheld)} with no live owner, {tally(found.held)} held, "
        f"{tally(found.left)} left by quests that ended, {len(found.quiet)} quests quiet, "
        f"of {counted(found.sessions, 'session')}"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
