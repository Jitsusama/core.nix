"""What the record of open work is read from: the list, the nodes' cells and the words kept.

open-work-record.py says what the record is and when a pass writes none. This is the half
that reads, each thing as data another hand may have laid:

- the list open-quests writes, every file through no link, as a plain file under a bound,
  and each part against the size and SHA-256 its index names, so a list caught half laid,
  of another shape or too old to stand for this hour is refused;
- each realm's node, asked which sessions are there, each read as a cell by how it stands;
- the words kept of quests by whoever answers for them, where a file of them is there.

Each refusal is an UnwrittenError that says why in words for the unit's log.
"""

import datetime as dt
import hashlib
import json
import os
import re
import stat
import subprocess
import unicodedata
from dataclasses import dataclass
from typing import TYPE_CHECKING, Any, TypeIs

if TYPE_CHECKING:
    import pathlib

Json = dict[str, Any]

# The shape of list this reads, as open-quests.py numbers it.
VERSION = 2
# The index is a few kilobytes and a part under 200 KiB; a file past this is neither.
MOST_READ = 4 * 1024 * 1024
# The words kept of quests are a few hundred lines.
MOST_WORDS = 1024 * 1024
# A list names a few parts; one naming more than this is no list.
MOST_PARTS = 64
# A list counts a thousand lines or so; a count past this is no list's, and one long
# enough could not be written as a figure at all.
MOST_COUNTED = 1_000_000
# The seconds a node may take to say its cells; it answers in under one.
NODE_WAIT = 30
# The oldest a list may be, in seconds, and how far ahead of this clock one may be dated.
# The list is written each hour and the record's readers take one two hours old as stopped,
# so a record made from an older list would be dated now and say what was true then.
OLDEST = 2 * 60 * 60
AHEAD = 10 * 60
# How long a cell out of reach holds its quest, in seconds: a machine drops off the network
# for a minute far more often than it goes for good. A node keeps a mark dated up to a day
# ahead of its clock; one further ahead of this clock than a list may be holds nothing.
# A node that starts dates the mark from when the machine was last linked, which may be
# days back, and a cell's line says no later time: so until a link is back a cell there
# reads as long gone. open-work-record.py writes nothing while no other machine is in
# reach; with some links back and some not, a quest held only on a machine not yet
# linked is named unheld until the next pass.
OUT_OF_REACH = 30 * 60
# How much of one line a node or a list said is kept.
MOST_OF_A_LINE = 240
INDEX = "open-quests.json"
# A quest's id, under the prefix it has and the one it is to take.
QUEST = re.compile(r"(?:QEST|HYPH)-\d{8}-[0-9A-Z]{6}")
PART = re.compile(r"open-quests-(?:left-|lines-)?[ab]-\d\d+\.json")
# A cell's address as the node takes one, which it compares without regard to case.
ADDRESS = re.compile(r"[0-9A-Za-z]{1,32}")
# A message's id, as a seal keeps the one that put a hypha's unticked lines to cells.
MESSAGE = re.compile(r"[0-9a-f]{8}")
# A session's id, as open-quests.py passes one on and a node says one of a cell.
SESSION = re.compile(r"[0-9A-Za-z][0-9A-Za-z-]{3,63}")
STAMP = "%Y-%m-%dT%H:%MZ"
# How a node says a cell stands that is up to take a turn: five of the seven words
# mycelium/src/swarm/standing.rs counts a standing by.
UP = {"moving", "quiet", "needs-you", "stuck", "paused"}
# How a node says a cell stands that parked within its reach: an ended session is no cell.
DORMANT = "dormant"
FAR = "unreachable"
HIDDEN = {"Cc", "Cf", "Cs", "Co", "Cn", "Zl", "Zp"}
SPACE = re.compile(r"\s+")
# How a quest is marked, in the order the record lists them.
MARKS = ("driving", "active", "queued", "bench", "someday")
# What the hypha tool says for each mark a record keeps, a copy of the tool's pairs: the
# record is read beside that tool, so it names a hypha's growth by the same words.
# How a tie reads from the hypha it holds, by its cause as the hypha tool writes one; the
# hypha whose cell carries it is named where the braces are.
TIES = {
    "nourishes": "{} nourishes it",
    "draws": "it draws from {}",
    "fuses": "it fuses with {}",
}
SAID = {
    "driving": "apical",
    "active": "vegetative",
    "queued": "primordial",
    "bench": "sclerotial",
    "someday": "latent",
}


class UnwrittenError(Exception):
    """Why no record is written, in words for whoever reads the unit's log."""


@dataclass(frozen=True)
class Cell:
    """A session as its node says it: its address, how it stands, where, and on which quest."""

    name: str
    standing: str
    machine: str
    quest: str
    # Its session's id, by which a hypha's own record names the sessions attached to it.
    session: str
    up: bool
    # Whether it parked where its node can wake it: it takes no turn until a message meant
    # for it comes, so what it leaves open is neither held nor nobody's.
    dormant: bool
    # Whether its node sees it now, however it stands there.
    reached: bool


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
    # What the list left out of the person's lines: lines it had no room for, and files
    # of a day's lines it couldn't read.
    said_left_out: int
    said_unread: int


def plain(value: object) -> str:
    """Give words as one line a page may show: no control or format character, single spaces."""
    if not isinstance(value, str):
        return ""
    shown = "".join(" " if unicodedata.category(c) in HIDDEN else c for c in value)
    return SPACE.sub(" ", shown).strip()


def counted(count: int, noun: str) -> str:
    """Say a count with its noun, in the singular for one; more than one hypha are hyphae."""
    if count == 1:
        return f"{count} {noun}"
    return f"{count} {noun}e" if noun.endswith("hypha") else f"{count} {noun}s"


def raw(path: pathlib.Path, most: int) -> bytes:
    """Read a plain file whole, through no link and under a bound, or say why not."""
    try:
        opened = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    except OSError as fault:
        why = f"{path.name} can't be read: {fault.strerror}"
        raise UnwrittenError(why) from fault
    # It is weighed before it is read as a file: a folder opens, and can't be read as one.
    about = os.fstat(opened)
    if not stat.S_ISREG(about.st_mode) or about.st_size > most:
        os.close(opened)
        plain_file = stat.S_ISREG(about.st_mode)
        why = f"{path.name} is {'larger than such a file is' if plain_file else 'no plain file'}"
        raise UnwrittenError(why)
    with os.fdopen(opened, "rb") as file:
        return file.read(most + 1)[:most]


def parsed(holds: bytes, name: str) -> object:
    """Read a file's JSON, which is whatever it holds, or say that it is none."""
    try:
        found: object = json.loads(holds)
    except (ValueError, RecursionError) as fault:
        # A file nested past what the reader follows is no JSON this reads either.
        why = f"{name} holds no JSON: {fault}"
        raise UnwrittenError(why) from fault
    return found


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
        # The index counts them under `quests`, a field as it was written; they are said as hyphae.
        said = "hyphae" if counts == "quests" else counts
        why = f"{name} holds other than the {said} the list's index counts"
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
    """Give a count the list holds, or none for what is no count, and refuse one past any."""
    if not isinstance(value, int) or isinstance(value, bool) or value <= 0:
        return 0
    if value > MOST_COUNTED:
        why = "the list counts more than any list holds, so its figures can't be trusted"
        raise UnwrittenError(why)
    return value


def so_many(value: object) -> int:
    """Give how many quests the list's index names by their ids, as those it left unread."""
    return len(value) if isinstance(value, list) else 0


def when(stamp: object) -> dt.datetime | None:
    """Read a time as the list writes one, or nothing for what is no time."""
    if not isinstance(stamp, str):
        return None
    try:
        return dt.datetime.strptime(stamp, STAMP).replace(tzinfo=dt.UTC)
    except ValueError:
        return None


def open_lines(quest: Json) -> int:
    """Give how many lines a quest leaves open, as its list counts them."""
    return number(quest.get("open"))


def marked(quest: Json) -> str:
    """Give how a quest is marked, or `unmarked` for a mark this doesn't know."""
    priority = quest.get("priority")
    return priority if priority in MARKS else "unmarked"


def seated(quest: Json) -> set[str]:
    """Give the sessions a hypha's own record calls active, as its list names them."""
    seats = quest.get("seats")
    named = (
        [seat.get("id") for seat in seats if isinstance(seat, dict)]
        if isinstance(seats, list)
        else []
    )
    return {one for one in named if isinstance(one, str) and SESSION.fullmatch(one)}


def tied(quest: Json) -> list[tuple[str, str]]:
    """Give the ties a hypha's own record keeps, as its list names them: a cause and a hypha."""
    ties = quest.get("ties")
    found = []
    for tie in ties if isinstance(ties, list) else []:
        cause, to = (tie.get("cause"), tie.get("to")) if isinstance(tie, dict) else (None, None)
        if isinstance(cause, str) and cause in TIES and its_quest(to):
            found.append((cause, to))
    return found


def put_to(quest: Json) -> tuple[list[str], str]:
    """Give the cells an ended hypha's seal put its unticked lines to, and the message's id.

    The list says both as the hypha's README keeps them. Addresses said in any shape but a
    list of them name nobody, since a list short of a cell would settle that cell's lines.
    """
    put = quest.get("put")
    if not isinstance(put, dict):
        return [], ""
    to = put.get("to")
    if not isinstance(to, list) or not to:
        return [], ""
    if not all(isinstance(one, str) and ADDRESS.fullmatch(one) for one in to):
        return [], ""
    message = put.get("as")
    said = message if isinstance(message, str) and MESSAGE.fullmatch(message) else ""
    return list(dict.fromkeys(one.upper() for one in to)), said


def growth(quest: Json) -> str:
    """Give a hypha's mark as the hypha tool says it, or `unmarked` for one unknown."""
    mark = marked(quest)
    return SAID.get(mark, mark)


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
        why = f"{INDEX} names no list of the hyphae that ended"
        raise UnwrittenError(why)
    lines, short = None, {}
    if isinstance(said, dict) and said.get("there") is True:
        lines, short = parts(folder, said.get("parts"), "lines"), said
    quests = parts(folder, index.get("parts"), "quests")
    ended = parts(folder, left.get("parts"), "quests")
    return Listed(
        at=at,
        quests=[quest for quest in quests if its_quest(quest.get("id"))],
        left=[quest for quest in ended if its_quest(quest.get("id"))],
        lines=lines,
        unread=so_many(index.get("unread")),
        cut_short=number(index.get("unread_documents")) + number(left.get("unread_documents")),
        more=number(left.get("more")),
        said_left_out=number(short.get("left_out")),
        said_unread=number(short.get("unread")),
    )


def lately(since: object, now: dt.datetime) -> bool:
    """Say whether a cell went out of reach so lately that it still holds its quest."""
    if not isinstance(since, str):
        return False
    try:
        at = dt.datetime.fromisoformat(since)
    except ValueError:
        return False
    return at.tzinfo is not None and -AHEAD <= (now - at).total_seconds() < OUT_OF_REACH


def its_session(line: object) -> TypeIs[Json]:
    """Say whether a line a node said is a session's."""
    return isinstance(line, dict) and line.get("kind") == "cell" and line.get("type") == "session"


def cell(line: Json, now: dt.datetime) -> Cell | None:
    """Read a session's line as a cell, or as nothing where it says no standing."""
    name, standing, quest = line.get("name"), line.get("standing"), line.get("quest")
    session = line.get("id")
    if not isinstance(standing, str):
        return None
    # A session holds its quest by how it stands alone. Its address and its machine are
    # only said beside it, so one that names neither in a shape this reads still holds.
    # One its node says parked takes no turn however it stands, as the node's own reading
    # of who lives has it (mycelium/src/networks/doubled.rs): paused and since parked, or
    # parked before its machine went out of reach. That last is a dormant cell in the
    # minute its machine's node starts again, so it is dormant as it was while it went
    # out of reach lately, and holds nothing past that.
    parked = line.get("parked") is True
    far = standing == FAR and lately(line.get("unreachable_since"), now)
    return Cell(
        name=name.upper() if isinstance(name, str) and ADDRESS.fullmatch(name) else "",
        standing=plain(standing)[:MOST_OF_A_LINE] + (" and parked" if parked else ""),
        machine=plain(line.get("machine"))[:MOST_OF_A_LINE],
        quest=quest if its_quest(quest) else "",
        session=session if isinstance(session, str) and SESSION.fullmatch(session) else "",
        up=not parked and (standing in UP or far),
        dormant=far if parked else standing == DORMANT,
        reached=standing != FAR,
    )


def asked(node: str, realm: str, now: dt.datetime) -> tuple[list[Cell], int]:
    """Ask a realm's node which sessions are there, and count those said in no shape read."""
    words = [node, "--realm", realm, "cells", "--all", "--output", "json"]
    try:
        said = subprocess.run(  # noqa: S603 the node's command as told, with words written here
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
        why = f"{path.name} holds what was said of hyphae in no shape this reads"
        raise UnwrittenError(why)
    said = {
        quest: word
        for quest, word in quests.items()
        if its_quest(quest) and isinstance(word, dict) and isinstance(word.get("as"), str)
    }
    out = len(quests) - len(said)
    left_out = f"{counted(out, 'word')} said of hyphae left out, in no shape this reads."
    return said, left_out if out else ""
