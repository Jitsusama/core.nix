"""How the record of open work reads as text: its opening, its parts and each quest's lines.

open-work-record.py says what the record is and puts each quest under what the record says
of it; record_list.py reads what it is made from. This is the half that words what a pass
found, for the three that read the file: the open-work page, the launcher's row, which
takes its first two lines as counts, and `open-work`, which shows the opening and ends it
at the first part headed at the margin by a figure.

Every line breaks no word, since `open-work` joins lines by a space, so it is a hundred
columns wide at the most but where one word is longer than that; every word shown has
passed through `plain`. A quest shows three of its lines, an ended one ten, each line is
cut at a word, and of what the person said the newest two hundred lines are shown and the
rest counted. The quests a part lists are as many as the list holds, so the record whole is
held under what its readers take where it is laid (open-work-record.py).
"""

import datetime as dt
import textwrap
from dataclasses import dataclass, field

from record_list import (
    MARKS,
    MOST_OF_A_LINE,
    Cell,
    Json,
    Listed,
    counted,
    growth,
    marked,
    open_lines,
    plain,
    when,
)

# The record's lines are written this wide, as `open-work` sets them again to a terminal.
WIDTH = 100
# How many of a quest's open lines are shown, how many of an ended quest's, and how much of
# what was said of one, and how many of the lines the person said.
MOST_SHOWN = 3
MOST_LEFT_SHOWN = 10
MOST_OF_A_WORD = 600
MOST_ASKS_SHOWN = 200
# The record's readers turn one past a mebibyte away (open-work-page.py, open-work).
MOST_RECORD = 1024 * 1024
ENDS = "End of the record."
MOVING = {"driving", "active"}


@dataclass
class Record:
    """What a pass found, each quest under what the record says of it."""

    at: str
    listed_at: str
    sessions: int = 0
    held: list[Json] = field(default_factory=list)
    worded: list[Json] = field(default_factory=list)
    # Of those, the tie that holds each one a tie holds, in words, by its id.
    tied: dict[str, str] = field(default_factory=dict)
    unheld: list[Json] = field(default_factory=list)
    # Those no live cell holds whose own cell, or one that helps carry them, is dormant.
    dormant: list[Json] = field(default_factory=list)
    rests: list[Json] = field(default_factory=list)
    home: list[Json] = field(default_factory=list)
    left: list[Json] = field(default_factory=list)
    settled: list[Json] = field(default_factory=list)
    # Of those, the cells each one's seal put its lines to, in words, by its id.
    put: dict[str, str] = field(default_factory=dict)
    quiet: list[Json] = field(default_factory=list)
    asks: list[Json] | None = None
    unread: int = 0
    notes: list[str] = field(default_factory=list)


def tally(quests: list[Json]) -> str:
    """Say how many items in how many quests, as the record's first lines do."""
    items_ = sum(open_lines(quest) for quest in quests)
    return f"{counted(items_, 'item')} in {counted(len(quests), 'hypha')}"


def short(quest: str) -> str:
    """Give the part of a quest's id a person says."""
    return quest.rsplit("-", 1)[-1]


def carried(quest: Json, tied: dict[str, str]) -> str:
    """Name a hypha a cell carries, with the tie that holds it where one does."""
    tie = tied.get(quest["id"])
    return f"{short(quest['id'])} ({tie})" if tie else short(quest["id"])


def day(stamp: object) -> str:
    """Say a time of the list's as its day, or nothing for one that is no time."""
    at = when(stamp)
    return at.strftime("%a %-d %b") if at else ""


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
    title = plain(quest.get("title"))[:MOST_OF_A_LINE] or "A hypha whose title is kept home"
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
                growth(quest),
                f"last touched {touched}" if touched else "",
                whose(quest, on),
            )
            if word
        )
        lines += block(quest, about, said, MOST_SHOWN)
    return lines


def short_of(found: Record, kept: Listed, away: int) -> list[str]:
    """Say what the record is short of: what the list left out and what a node said unread."""
    unread = f"{counted(kept.unread, 'hypha')} unread" if kept.unread else ""
    cut_short = f"{counted(kept.cut_short, 'document')} cut short" if kept.cut_short else ""
    more = f"{counted(kept.more, 'ended hypha')} it had no room for" if kept.more else ""
    # Of what the person said: without these the asks' figure reads short with no word of it.
    said = (
        f"{counted(kept.said_left_out, 'line')} the person said it had no room for"
        if kept.said_left_out
        else ""
    )
    days = (
        f"{counted(kept.said_unread, 'file')} of the person's lines unread"
        if kept.said_unread
        else ""
    )
    left_out = ", ".join(word for word in (unread, cut_short, more, said, days) if word)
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
    asleep = [quest for quest in found.dormant if marked(quest) in MOVING]
    home = (
        f"Not counted, and not dropped: {tally(found.home)} of hyphae whose documents are kept "
        f"home, with no live cell: {', '.join(short(quest['id']) for quest in found.home)}."
    )
    worded = (
        f"{tally(found.worded)} are held by no cell on them, only by a live cell kept as "
        f"carrying them: {', '.join(carried(quest, found.tied) for quest in found.worded)}."
    )
    notes = [
        (
            f"Written {found.at} by the machine that keeps the hyphae, from its list of "
            f"{found.listed_at} and what its nodes said of {counted(found.sessions, 'session')}."
        ),
        (
            "An item has no live owner when no cell is on its hypha, up to take a turn or "
            "dormant, and no such cell is kept as saying it carries it. "
            f"{tally(found.held)} are held by a live cell on their hypha and are not listed."
        ),
        (
            "A dormant cell parked where its node can wake it, and takes no turn until a "
            "question, a hold or an answer is put to it: what it leaves open is held by no "
            "live cell and is not nobody's, so it is counted apart and listed after what has "
            "no owner."
            if found.dormant
            else ""
        ),
        worded if found.worded else "",
        home if found.home else "",
        (
            f"Ended with lines left that a kept word settles: {tally(found.settled)}, listed "
            "last with the word."
            if found.settled
            else ""
        ),
        *found.notes,
    ]
    return [
        f"OPEN WORK WITH NO LIVE OWNER: {tally(found.unheld)}",
        f"APICAL OR VEGETATIVE AMONG THEM: {tally(moving)}",
        f"ENDED WITH LINES LEFT AND NO OWNER: {tally(found.left)}",
        "STILL MARKED OPEN WITH NOBODY ON THEM AND NOTHING LEFT: "
        + counted(len(found.quiet), "hypha"),
        # After the four lines older readers take by their place.
        f"OPEN WORK WHOSE CELL IS DORMANT: {tally(found.dormant)}",
        f"APICAL OR VEGETATIVE AMONG THOSE: {tally(asleep)}",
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
            "Each of these hyphae ended with a line still unticked, and nothing kept says "
            "whose that line is now.",
            "  ",
            "  ",
        ),
    ]
    for quest in found.left:
        about = f"{open_lines(quest)} left, was {growth(quest)}, ended {day(quest.get('moved'))}"
        lines += block(quest, about, said, MOST_LEFT_SHOWN)
    return lines


def asks_part(found: Record, titles: dict[str, str]) -> list[str]:
    """Give what the person said to a session on a quest that no live cell holds now."""
    if not found.asks:
        return []
    lines = [
        f"SAID TO A HYPHA NO LIVE CELL HOLDS NOW: {counted(len(found.asks), 'line')}",
        wrap(
            "What the person said these last days to a session on a hypha that no live cell "
            "holds now. Each may be an ask nobody carries, or a word that needed no answer.",
            "  ",
            "  ",
        ),
    ]
    earlier = len(found.asks) - MOST_ASKS_SHOWN
    if earlier > 0:
        rest = counted(earlier, "earlier line")
        lines.append(
            wrap(f"Shown are the newest {MOST_ASKS_SHOWN}; not shown, {rest}.", "  ", "  ")
        )
    for line in found.asks[-MOST_ASKS_SHOWN:]:
        try:
            at = dt.datetime.fromisoformat(plain(line.get("at"))).astimezone(dt.UTC)
        except ValueError, OverflowError:
            # A time at the calendar's edge can't be turned to this clock's.
            at = None
        said = at.strftime("%a %-d %b %H:%M UTC") if at else "At no time the list tells"
        title = titles.get(line["quest"]) or "a hypha whose title is kept home"
        to = plain(line.get("address"))[:MOST_OF_A_LINE] or "a session it doesn't name"
        about = f"{said}, to {to}, on {title}  [{short(line['quest'])}]"
        text_ = cut(plain(line.get("text"))) or "(a line whose words the list holds back)"
        lines += ["", wrap(about, "  ", "  "), wrap(text_, "    - ", "      ")]
    return lines


def rests_part(found: Record, said: dict[str, Json]) -> list[str]:
    """Give the open quests their owners put down, which are counted apart."""
    if not found.rests:
        return []
    lines = [f"PUT DOWN BY ITS OWNER: {tally(found.rests)}"]
    for quest in sorted(found.rests, key=order):
        lines += titled(quest, f"{open_lines(quest)} open, {growth(quest)}", said)
    return lines


def settled_part(found: Record, said: dict[str, Json]) -> list[str]:
    """Give the ended quests whose lines a kept word settles, each with that word."""
    if not found.settled:
        return []
    lines = [
        f"ENDED WITH LINES LEFT THAT A KEPT WORD SETTLES: {tally(found.settled)}",
        wrap(
            "Each of these hyphae ended with a line still unticked, and a word kept of it says "
            "whose that line is or that it is closed, or its seal put that line to cells a "
            "message still reaches. None is counted above.",
            "  ",
            "  ",
        ),
    ]
    for quest in found.settled:
        how = plain(said.get(quest["id"], {}).get("as"))[:MOST_OF_A_LINE]
        by = found.put.get(quest["id"]) or f"kept as {how}"
        lines += titled(quest, f"{open_lines(quest)} left, {by}", said)
    return lines


def quiet_part(found: Record, on: dict[str, list[Cell]], said: dict[str, Json]) -> list[str]:
    """Give the quests still marked open that leave nothing written and that no cell is on."""
    if not found.quiet:
        return []
    lines = [
        "STILL MARKED OPEN WITH NOBODY ON THEM AND NOTHING LEFT: "
        + counted(len(found.quiet), "hypha"),
        wrap(
            "Each is marked open, leaves no line open, and has no live cell on it or on any "
            "hypha under it: nothing in its record says whether it is done or was dropped.",
            "  ",
            "  ",
        ),
    ]
    for quest in sorted(found.quiet, key=order):
        touched = day(quest.get("moved"))
        about = f"{growth(quest)}, last touched {touched or 'at no time kept'}, {whose(quest, on)}"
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
        section("APICAL OR VEGETATIVE", by_mark["moving"], on, said),
        section("PRIMORDIAL", by_mark["queued"], on, said),
        section("SCLEROTIAL, LATENT OR UNMARKED", by_mark["later"], on, said),
        section("ITS CELL IS DORMANT", found.dormant, on, said),
        left_part(found, said),
        asks_part(found, titles),
        rests_part(found, said),
        quiet_part(found, on, said),
        settled_part(found, said),
    ]
    lines = head(found)
    # Each part is headed at the margin by its figure, after an empty line: that pair is
    # where `open-work` ends the opening it shows (open-work/src/record.rs).
    for figure, lines_ in enumerate((one for one in parts_ if one), start=1):
        lines += ["", f"{figure}. {lines_[0]}", *lines_[1:]]
    return "\n".join([*lines, "", ENDS]) + "\n"
