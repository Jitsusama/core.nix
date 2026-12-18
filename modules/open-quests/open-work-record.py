"""Write the record of open work on the machine that keeps the quests: what no live cell holds.

open-quests writes, each hour, what every open quest of this machine leaves open, what each
quest that ended lately left unticked, and what the person said these last days. This reads
that list, asks each realm's node which cells are there, and writes the record of open work
as plain text, the file the open-work page, the launcher's row and `open-work` read:

    open-work-record write --list FOLDER --into FILE --node PROGRAM --realm NAME [--realm NAME]
                           [--words FILE] [--counts FILE]

So the record is a reading of the machine's own state, written after each list with no
session keeping it: a record a cell kept stopped the day that cell did.

This file says who holds what and lays the files. What it reads, and how each thing read
is held to its shape, is record_list.py beside it; how the record is worded is record_text.py.

A cell holds its quest while it is up to take a turn: standing `moving`, `quiet`, `needs-you`,
`stuck` or `paused`, in the words its node counts a standing by. One `dormant` parked where
its node can wake it: it takes no turn until a question, a hold or an answer is put to it, as
a session rests that had no turn for half an hour. It holds nothing, and what it leaves open
is not nobody's either, so its hypha's lines are counted and listed apart from both, as work
whose cell is dormant; so are those of a hypha kept as carried by cells every one of which
is live or dormant, one of them dormant.

A cell that carries a hypha beside its own says so by a tie its own hypha keeps, written
with the hypha tool: `nourishes` to the hypha it carries. The list passes on each tie a
record keeps. So a hypha no cell is on is held, as one kept as carried, while a hypha that
keeps `nourishes` to it has a cell up to take a turn, or while it keeps `draws` or `fuses`
to a hypha that has one; where the cells on every such hypha are dormant it is listed with
those whose cell is dormant, and the record names the tie that holds each. A tie is the
claim of the hypha that keeps it and outlives the carrying, so it holds only while a cell is
on the carrier: one whose carrier ended, or has no cell, is nobody's again. A tie reaches
one hypha and no further: a hypha carried by one that is itself only carried is not held.

A session that works in a hypha beside the one its node names is seated in that hypha's
record (`session-attach`), and the list passes on each session a record calls active. So a
hypha no cell is on is held the same way while a session its own record seats is a cell up
to take a turn, whatever hypha that cell is on; where every such cell is dormant it is
listed with those whose cell is dormant. A seat is the record's word alone, which a session
that died leaves standing: one whose session no node lists, or lists as parked, holds
nothing. Neither needs a file a session lays, so both hold when no cell keeps one.
One `unreachable` is a cell this node can't see now, which says nothing of how it stands
where it runs: it holds its quest for half an hour from when it went out of reach, so a
machine a minute off the network names nothing unheld, and holds nothing after that. One
its node says parked holds nothing however it stands, with one case apart: a cell that
parked before its machine went out of reach is a dormant one whose machine's node is
starting again, so for that same half hour it is listed with the dormant, as it was. The
record says which a cell is and where.

The record opens with its counts and what it was read from. Its parts follow, each headed at
the margin by a figure, as `1. APICAL OR VEGETATIVE: ...`, which is where `open-work` ends the
opening it shows. In this order:

- each open quest that leaves lines open with no cell on it, live or dormant, under its
  growth as the hypha tool says it: apical or vegetative, primordial, then sclerotial or
  latent;
- each open quest that leaves lines open whose cell is dormant;
- each quest that ended in the list's three weeks leaving lines unticked that nobody has
  spoken for, with ten of its lines and a count of the rest;
- each line the person said these last days to a session on a quest no live cell holds
  now, which may be an ask nobody carries;
- each open quest its owner put down, by the words kept of it, counted apart;
- each quest that ended leaving lines a kept word settles, with that word, or lines its
  seal put to cells a message still reaches, with those cells, so it can be weighed;
- each quest still marked open that leaves no line open and has no live cell on it, or on
  any quest under it: nothing in its record says whether it is done or was dropped.

A quest whose documents stay home is counted by its id, with none of its words. What the
list says it left unread, cut short or had no room for is said in the opening, since the
record is short of it.

`--counts` names a file the same figures go in as JSON, for a program that judges them: when
the pass ran, how many items in how many quests no cell holds, live or dormant, how many of
them are of quests marked apical or vegetative, the same of quests whose cell is dormant, how
many lines were said to a quest nobody holds, how many quests the list left unread, and what
is counted apart: `held_by_word` counts every hypha held only by a cell kept as carrying it,
and `held_by_tie` those of them a tie holds, and `put_at_seal` counts the ended hyphae
settled by their seal alone. It is laid after the record, so one that is there says a record
was written.

`--words` names a file of what was said of a quest by whoever answers for it, which no file
of the quest's own holds: `{"quests": {ID: {"as": HOW, "said": WORDS, "cell": ADDRESS}}}`.
`taken` with a `cell` gives an open quest, with lines left or none, to that cell while it
is live; a list of cells that carry it between them gives it to them while every one is
live, since the lines of one that is not are then nobody's. A cell is named by the address
its node lists it under now, in whatever realm was asked: one that has since taken a newer
address holds nothing by its old. Such a quest is counted apart from one a cell is on, and
named, so a word that holds it can be weighed. `rests` lists an open quest as put down by its owner.
`closed`, `done`, `taken` and `rests` each settle what an ended quest left, which then is
counted apart and listed last with the word: a taker carries those lines in a plan of its
own quest, where they are weighed as that quest's, so `taken` with no `cell` settles them,
and with one it settles them while every cell named is live. Any other word, as `named`, is
shown beside its quest and settles nothing. An ended quest no such word settles is settled
by its own seal where the list says the seal `put` its lines to cells and a message reaches
every one of them, live or dormant; one of them gone, the lines are nobody's again. The
file is whatever a session wrote, so it is read as data alone, and a word shaped otherwise
is left out and counted.

The list's folder is one another machine has a hand in. Every file is read through no link,
as a plain file under a bound, and each part against the size and SHA-256 its index names,
so a list caught half laid is refused. Every word shown has its control and format
characters left out. The record is written whole or not at all, through no link.

A pass writes nothing and fails, saying why, where the list can't be read whole or is of a
shape this doesn't read; where the list is more than two hours old, since a record made
from it would be dated now and read as new; where the record would be larger than its
readers take; where the words kept of quests are there and can't be read, since every quest
they hold would then be counted as nobody's; where a node can't be asked; where the nodes
together list no session, or list sessions and name no quest on any; and where they list
sessions on other machines and see none of them, as a node just started or off the network
does. The record that stands keeps saying what it said, and its page says how old it is. A
record that named every quest unheld because a node was down for a minute would be worse
than an old one.
"""

import argparse
import contextlib
import datetime as dt
import json
import os
import pathlib
import re
import sys

from record_list import (
    MARKS,
    STAMP,
    TIES,
    Cell,
    Json,
    Listed,
    UnwrittenError,
    asked,
    counted,
    its_quest,
    listed,
    marked,
    open_lines,
    plain,
    put_to,
    seated,
    tied,
    words,
)
from record_text import MOST_RECORD, MOVING, Record, short, short_of, tally, text

# A realm's name as the node takes one. It is handed to the node as a word of its own, so
# one that opens with a dash, which the node would read as a flag, is none.
REALM = re.compile(r"[A-Za-z0-9_][A-Za-z0-9_-]{0,63}")
# The words that settle what an ended quest left.
SETTLES = {"closed", "done", "taken", "rests"}


class FiguresError(Exception):
    """Why the record's figures are not beside a record that was written."""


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


def carriers(quests: list[Json]) -> dict[str, dict[str, str]]:
    """Give, for each hypha a tie says is carried, the hyphae that carry it, each by its cause.

    A hypha that keeps `nourishes` to another carries that one; one that keeps `draws` or
    `fuses` to another is carried by it. A tie a hypha keeps to itself says nothing.
    """
    found: dict[str, dict[str, str]] = {}
    for quest in quests:
        for cause, to in tied(quest):
            held, by = (to, quest["id"]) if cause == "nourishes" else (quest["id"], to)
            if held != by:
                found.setdefault(held, {}).setdefault(by, cause)
    return found


def by_tie(ties: dict[str, str], among: list[Cell]) -> str:
    """Say the tie by which a cell among these carries a hypha, or nothing where none does."""
    on = {one.quest for one in among if one.quest}
    said = [TIES[cause].format(short(by)) for by, cause in sorted(ties.items()) if by in on]
    return said[0] if said else ""


def named_ties(
    worded: list[Json], carry: dict[str, dict[str, str]], among: list[Cell]
) -> dict[str, str]:
    """Give the tie that holds each hypha a tie holds, in words, by the hypha's id."""
    said = {quest["id"]: by_tie(carry.get(quest["id"], {}), among) for quest in worded}
    return {quest: tie for quest, tie in said.items() if tie}


def kept(quest: Json, word: Json, among: list[Cell], ties: dict[str, str]) -> bool:
    """Say whether cells among these carry a hypha: by a word kept of it, a seat or a tie."""
    names = {one.name for one in among if one.name}
    sessions = {one.session for one in among if one.session}
    seat = not sessions.isdisjoint(seated(quest))
    return carried(word, names) or seat or bool(by_tie(ties, among))


def reached(cells: list[Cell]) -> set[str]:
    """Give the addresses a message reaches: those of cells that are live or dormant."""
    return {one.name for one in cells if (one.up or one.dormant) and one.name}


def judged(
    found: Record, quests: list[Json], cells: list[Cell], said: dict[str, Json]
) -> dict[str, list[Cell]]:
    """Put each open quest under what the record says of it, and give the cells by quest."""
    on: dict[str, list[Cell]] = {}
    for one in cells:
        on.setdefault(one.quest, []).append(one)
    live = {quest: [one for one in there if one.up] for quest, there in on.items()}
    asleep = {quest for quest, there in on.items() if any(one.dormant for one in there)}
    answers = [one for one in cells if one.up]
    wakes = [one for one in cells if one.up or one.dormant]
    children = under(quests)
    carry = carriers(quests)
    for quest in quests:
        word = said.get(quest["id"], {})
        ties = carry.get(quest["id"], {})
        if not open_lines(quest):
            # One with nothing left that a live cell is kept as carrying is that cell's.
            if not live_below(quest["id"], children, live):
                (found.worded if kept(quest, word, answers, ties) else found.quiet).append(quest)
        elif live.get(quest["id"]):
            found.held.append(quest)
        elif kept(quest, word, answers, ties):
            found.worded.append(quest)
        elif quest.get("home"):
            found.home.append(quest)
        elif word.get("as") == "rests":
            found.rests.append(quest)
        elif quest["id"] in asleep or kept(quest, word, wakes, ties):
            found.dormant.append(quest)
        else:
            found.unheld.append(quest)
    found.tied = named_ties(found.worded, carry, answers)
    return on


def sealed_to(quest: Json, answers: set[str]) -> str:
    """Say the cells a hypha's seal put its lines to, where a message reaches every one."""
    to, message = put_to(quest)
    if not to or not answers.issuperset(to):
        return ""
    names = " and ".join(filter(None, (", ".join(to[:-1]), to[-1])))
    return f"put to {names} at its seal" + (f" ({message})" if message else "")


def ended(found: Record, left: list[Json], cells: list[Cell], said: dict[str, Json]) -> None:
    """Put each quest that ended with lines left under whether anyone has spoken for them.

    A word kept of it speaks first. Where none settles its lines, its seal may: the hypha
    tool puts what a hypha leaves unticked to the cell that asked for it and to those that
    hold it, and those cells hold the lines while a message reaches every one of them.
    """
    answers = reached(cells)
    for quest in left:
        if not open_lines(quest):
            continue
        word = said.get(quest["id"], {})
        # A taker named holds the lines only while a message reaches it, live or dormant.
        gone = word.get("as") == "taken" and "cell" in word and not carried(word, answers)
        settles = word.get("as") in SETTLES and not gone
        put = "" if settles else sealed_to(quest, answers)
        if put:
            found.put[quest["id"]] = put
        (found.settled if settles or put else found.left).append(quest)


def unheld_asks(found: Record, lines: list[Json] | None, on: dict[str, list[Cell]]) -> None:
    """Keep what the person said to a session on a quest that no live cell holds now."""
    if lines is None:
        return
    holding = {quest for quest, there in on.items() if any(one.up for one in there)}
    # One whose cell is dormant heard the line in a turn of its own before it parked.
    holding |= {quest["id"] for quest in (*found.worded, *found.dormant)}
    asks = [line for line in lines if its_quest(line.get("quest")) and line["quest"] not in holding]
    found.asks = sorted(asks, key=lambda line: plain(line.get("at")))


def pair(quests: list[Json]) -> Json:
    """Give how many items in how many quests, as numbers."""
    return {"items": sum(open_lines(quest) for quest in quests), "quests": len(quests)}


def counts(found: Record, kept: Listed, now: dt.datetime) -> Json:
    """Give the record's figures as the file a program reads holds them."""
    by_mark = dict.fromkeys((*MARKS, "unmarked"), 0)
    for quest in found.unheld:
        by_mark[marked(quest)] += open_lines(quest)
    unheld = pair(found.unheld)
    dormant = pair(found.dormant)
    asks = {
        "asks_no_live_owner": {
            "count": len(found.asks or []),
            "target": 0,
            "as_of": kept.at.strftime("%Y-%m-%d"),
            "means": "lines the person said in the list's last days to a session on a hypha "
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
            "means": "open lines of open hyphae that no cell is on, up to take a turn or "
            "dormant, and no such cell is kept as carrying, leaving out those put down by "
            "their owner",
        },
        "open_work_cell_dormant": {
            "count": dormant["items"],
            "quests": dormant["quests"],
            "driving_or_active": sum(
                open_lines(quest) for quest in found.dormant if marked(quest) in MOVING
            ),
            "means": "open lines of open hyphae that no cell up to take a turn holds, and "
            "whose own cell, or one of the cells kept as carrying them, is dormant: parked "
            "where its node wakes it for a question, a hold or an answer put to it",
        },
        # No figure is written where the list holds no lines of the person's: none said is
        # not none read.
        **(asks if found.asks is not None else {}),
        "quests_unread": found.unread,
        "held": pair(found.held),
        "held_by_word": pair(found.worded),
        "held_by_tie": pair([quest for quest in found.worded if quest["id"] in found.tied]),
        "apart": {"put_down": pair(found.rests), "kept_home": pair(found.home)},
        "ended_with_lines_left": {
            "no_owner": pair(found.left),
            "settled": pair(found.settled),
            "put_at_seal": pair([quest for quest in found.settled if quest["id"] in found.put]),
        },
        "marked_open_with_nobody_and_nothing_left": len(found.quiet),
        "sessions": found.sessions,
    }


def lay(path: pathlib.Path, holds: bytes) -> None:
    """Write a file whole or not at all, through a file of its own and no link."""
    # One name, so what a pass that was stopped left there is cleared by the next. A pass
    # is one at a time, as a unit's runs are: one made by hand beside the unit's could move
    # the other's half-written file into place.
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
        why = f"the nodes list {counted(len(cells), 'session')} and name no hypha on any"
        raise UnwrittenError(why)
    # A node that has just started, or is off the network, sees no machine but its own and
    # dates each cell elsewhere as gone since their last link, which may be days: every
    # quest held elsewhere would be written as nobody's.
    seen = {one.machine for one in cells if one.reached}
    unseen = {one.machine for one in cells} - seen
    if unseen and len(seen) <= 1:
        why = (
            f"the nodes see no session on {counted(len(unseen), 'other machine')} they list, "
            "so who holds what there can't be told"
        )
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
    record = text(found, kept, on, said).encode()
    if len(record) > MOST_RECORD:
        why = f"the record would hold {len(record)} bytes, more than its readers take"
        raise UnwrittenError(why)
    lay(told.into, record)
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
        "--words", type=pathlib.Path, help="a file of what was said of hyphae, where one is kept"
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
        f"{tally(found.unheld)} with no live owner, "
        f"{tally(found.dormant)} whose cell is dormant, "
        f"{tally([*found.held, *found.worded])} held, "
        f"{tally(found.left)} left by hyphae that ended, "
        f"{counted(len(found.quiet), 'hypha')} quiet, of {counted(found.sessions, 'session')}"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
