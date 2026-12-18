"""Run open-work-record over a list as open-quests lays one and a stand-in node, for checks.nix.

Each case lays a list in a folder, says what the node of each realm answers, runs the program
as its unit does, and reads the record it writes and the figures beside it. One case has
open-quests itself lay the list, so the two programs are held to one shape. Long because
every case is one thing the record says or one thing a pass refuses, each run against the
command as it is built, over the one stand-in list and node laid here.

usage: open-work-record-test.py OPEN-WORK-RECORD OPEN-QUESTS
"""

from __future__ import annotations

import datetime as dt
import hashlib
import json
import os
import re
import subprocess
import sys
import tempfile
from dataclasses import dataclass
from pathlib import Path
from typing import Any

Json = dict[str, Any]

# The seconds a pass may take here; it takes under one.
LONGEST = 30
ENDS = "End of the record.\n"
# The record's first two lines, as the page that shows it reads them (../open-work-page.py).
COUNTS = re.compile(r"OPEN WORK WITH NO LIVE OWNER: ([0-9]{1,9}) items? in ([0-9]{1,9}) hyphae?")
AMONG = re.compile(r"APICAL OR VEGETATIVE AMONG THEM: ([0-9]{1,9}) items? in ([0-9]{1,9}) hyphae?")
# Where `open-work` ends the opening it shows: an empty line, then a line at the margin that
# opens with a figure and a full stop (../open-work/src/record.rs, `opens_a_part`).
OPENS_A_PART = re.compile(r"\n\n[0-9]+\. ")
WIDTH = 100
UNWRITTEN = "open-work-record: no record is written: "
# How a pass ends that was asked in words it doesn't take.
MISUSED = 2
STAMP = "%Y-%m-%dT%H:%MZ"
NOW = dt.datetime.now(dt.UTC)
# When the lists here say they were written: ten minutes back, as a pass finds one.
LISTED = (NOW - dt.timedelta(minutes=10)).strftime(STAMP)
# A node as the cases stand one in: it answers a realm with the lines of that realm's file,
# fails as a node that is down does where a file says it is, and keeps how it was asked.
NODE = """#!{python}
import pathlib, sys
here = pathlib.Path(__file__).parent
realm = sys.argv[2]
with (here / "asked").open("a") as asked:
    asked.write(" ".join(sys.argv[1:]) + "\\n")
if (here / f"down-{{realm}}").exists():
    sys.exit("the node of " + realm + " is not there")
sys.stdout.write((here / f"cells-{{realm}}").read_text())
"""


def quest(short: str, lines: int = 0, **more: object) -> Json:
    """Give an open quest's line as the list holds one, leaving so many lines open."""
    items = [
        {"line": at, "heading": "Plan", "text": f"Line {at} of {short}."} for at in range(lines)
    ]
    return {
        "id": f"QEST-20260101-{short}",
        "status": "active",
        "priority": "active",
        "moved": "2026-01-05T10:00Z",
        "open": lines,
        "title": f"The Hypha {short}",
        "seats": [],
        "documents": [{"name": "README.md", "stage": "readme", "items": items}] if lines else [],
        **more,
    }


def session(name: str, on: str, standing: str = "quiet", machine: str = "desk") -> Json:
    """Give a session as a node says one, on the quest of a short name."""
    return {
        "kind": "cell",
        "type": "session",
        "name": name,
        "standing": standing,
        "machine": machine,
        "quest": f"QEST-20260101-{on}",
    }


def told(to: str, text: str) -> Json:
    """Give a line the person said to a session on the quest of a short name."""
    return {
        "at": "2026-01-05T10:00:00.000Z",
        "session": "0000",
        "address": "SESS01",
        "machine": "desk",
        "quest": f"QEST-20260101-{to}",
        "how": "typed",
        "text": text,
    }


def ago(minutes: int) -> str:
    """Give the time so many minutes back, as a node says when a cell went out of reach."""
    # By the clock as the case runs, since a pass weighs it against the clock as it runs.
    now = dt.datetime.now(dt.UTC)
    return (now - dt.timedelta(minutes=minutes)).isoformat().replace("+00:00", "Z")


@dataclass(frozen=True)
class Kept:
    """A folder a list is laid in, the node standing in beside it, and the program."""

    program: str
    lister: str
    root: Path

    @property
    def folder(self) -> Path:
        """Give the folder the list is in, which the record goes in too."""
        return self.root / "ledger"

    @property
    def record(self) -> Path:
        """Give the file a pass writes the record in."""
        return self.folder / "open-work.txt"

    @property
    def figures(self) -> Path:
        """Give the file a pass writes the record's figures in."""
        return self.folder / "open-work-counts.json"

    @property
    def words(self) -> Path:
        """Give the file of what was said of quests."""
        return self.folder / "open-work-words.json"

    def part(self, name: str, lines: list[Json], counts: str = "quests") -> Json:
        """Lay one part of a list, and give how its index names it."""
        holds = json.dumps(lines).encode()
        (self.folder / name).write_bytes(holds)
        return {
            "name": name,
            "bytes": len(holds),
            "sha256": hashlib.sha256(holds).hexdigest(),
            counts: len(lines),
        }

    def lists(
        self,
        quests: list[Json],
        left: list[Json] | None = None,
        lines: list[Json] | None = None,
        **more: object,
    ) -> Json:
        """Lay a list of open quests, of those that ended lately and of lines said."""
        self.folder.mkdir(exist_ok=True)
        said: Json = {"there": False}
        if lines is not None:
            named = self.part("open-quests-lines-a-00.json", lines, "lines")
            said = {"there": True, "parts": [named]}
        index = {
            "version": 2,
            "at": LISTED,
            "quests": len(quests),
            "unread": [],
            "unread_documents": 0,
            "parts": [self.part("open-quests-a-00.json", quests)],
            "left": {
                "more": 0,
                "unread_documents": 0,
                "parts": [self.part("open-quests-left-a-00.json", left or [])],
            },
            "lines": said,
            **more,
        }
        self.indexed(index)
        return index

    def indexed(self, index: Json) -> None:
        """Lay a list's index as given."""
        (self.folder / "open-quests.json").write_text(json.dumps(index))

    def node_says(self, cells: list[Json], realm: str = "home") -> None:
        """Have a realm's node answer with these cells, a line each."""
        node = self.root / "node"
        node.write_text(NODE.format(python=sys.executable))
        node.chmod(0o755)
        said = "".join(json.dumps(cell) + "\n" for cell in cells)
        (self.root / f"cells-{realm}").write_text(said)

    def said(self, quests: Json) -> None:
        """Keep what was said of quests, by their short names."""
        kept = {f"QEST-20260101-{short}": word for short, word in quests.items()}
        self.words.write_text(json.dumps({"quests": kept}))

    def run(self, *realms: str) -> subprocess.CompletedProcess[str]:
        """Run a pass, as its unit does, asking the node of each realm named."""
        asks = [word for realm in realms or ("home",) for word in ("--realm", realm)]
        places = ["--list", str(self.folder), "--into", str(self.record)]
        beside = ["--words", str(self.words), "--counts", str(self.figures)]
        return subprocess.run(
            [self.program, "write", *places, "--node", str(self.root / "node"), *asks, *beside],
            capture_output=True,
            text=True,
            check=False,
            timeout=LONGEST,
        )

    def written(self, *realms: str) -> str:
        """Run a pass that writes a whole record, and give it."""
        ran = self.run(*realms)
        assert (ran.returncode, ran.stderr) == (0, ""), ran.stderr
        record = self.record.read_text()
        assert record.endswith(f"\n\n{ENDS}"), "the record doesn't end as a whole one does"
        return record

    def refused(self, why: str, *realms: str) -> None:
        """Run a pass that writes nothing and fails saying why."""
        before = self.record.read_bytes() if self.record.exists() else None
        self.figures.unlink(missing_ok=True)
        ran = self.run(*realms)
        assert ran.returncode == 1, ran.stdout
        assert ran.stdout == ""
        assert ran.stderr.startswith(UNWRITTEN + why), ran.stderr
        after = self.record.read_bytes() if self.record.exists() else None
        assert after == before, "a pass that failed changed the record"
        assert not self.figures.exists(), "a pass that failed wrote figures"


def prose(record: str) -> str:
    """Give a record's words on one line, so a sentence is found wherever it was wrapped."""
    return " ".join(record.split())


def counted(record: str) -> tuple[tuple[int, int], tuple[int, int]]:
    """Give what a record's first two lines count, as its page reads them."""
    first, second = record.split("\n")[:2]
    whole, part = COUNTS.fullmatch(first), AMONG.fullmatch(second)
    assert whole, first
    assert part, second
    return (int(whole[1]), int(whole[2])), (int(part[1]), int(part[2]))


def a_quest_no_cell_is_on_is_listed_with_what_it_leaves_open(kept: Kept) -> None:
    # The second goes by the prefix a quest's id is to take, and is a quest all the same.
    renamed = quest("BBBBBB", 1, priority="bench", id="HYPH-20260101-BBBBBB")
    kept.lists([quest("AAAAAA", 2), renamed])
    kept.node_says([session("ELSEWH", "ZZZZZZ")])
    record = kept.written()
    assert counted(record) == ((3, 2), (2, 1))
    assert "\n\n1. APICAL OR VEGETATIVE: 2 items in 1 hypha\n" in record
    assert (
        "\n  The Hypha AAAAAA  [AAAAAA]\n"
        "    2 open, vegetative, last touched Mon 5 Jan, no cell is on it\n"
        "    - Line 0 of AAAAAA.\n"
        "    - Line 1 of AAAAAA.\n"
    ) in record
    assert "\n\n2. SCLEROTIAL, LATENT OR UNMARKED: 1 item in 1 hypha\n" in record
    said = f"from its list of {LISTED} and what its nodes said of 1 session."
    assert said in prose(record)


def the_opening_ends_where_the_first_part_is_headed_by_its_figure(kept: Kept) -> None:
    kept.lists([quest("AAAAAA", 1)], [quest("BBBBBB", 1, ended=True)])
    kept.node_says([session("ELSEWH", "ZZZZZZ")])
    record = kept.written()
    opening = OPENS_A_PART.split(record)[0]
    assert opening.count("\n") < record.count("\n"), "the record reads as all opening"
    assert "Written " in opening
    assert "[AAAAAA]" not in opening, "the opening `open-work` shows runs into the list"
    assert [found.strip() for found in OPENS_A_PART.findall(record)] == ["1.", "2."]


def a_cell_up_to_take_a_turn_holds_its_quest(kept: Kept) -> None:
    ups = ["moving", "quiet", "needs-you", "stuck", "paused"]
    names = ["AAAAAA", "BBBBBB", "CCCCCC", "DDDDDD", "EEEEEE"]
    kept.lists([quest(name, 1) for name in names])
    kept.node_says([session(name, name, up) for name, up in zip(names, ups, strict=True)])
    record = kept.written()
    assert counted(record) == ((0, 0), (0, 0))
    held = "5 items in 5 hyphae are held by a live cell on their hypha and are not listed."
    assert held in prose(record)
    assert "[AAAAAA]" not in record


def a_cell_dormant_or_long_out_of_reach_holds_nothing_and_is_said(kept: Kept) -> None:
    names = ("AAAAAA", "BBBBBB", "CCCCCC", "DDDDDD", "EEEEEE", "FFFFFF", "GGGGGG", "HHHHHH")
    kept.lists([quest(name, 1) for name in (*names, "IIIIII", "JJJJJJ")])
    far = session("BBBBBB", "BBBBBB", "unreachable", "cloud-7")
    # As a node says a cell that parked before its machine went out of reach: a dormant
    # cell, in the minute its machine's node starts again.
    napped = session("FFFFFF", "FFFFFF", "unreachable", "laptop") | {"parked": True}
    long_napped = session("JJJJJJ", "JJJJJJ", "unreachable", "cloud-9") | {"parked": True}
    kept.node_says(
        [
            session("AAAAAA", "AAAAAA", "dormant", "laptop"),
            far | {"unreachable_since": ago(31)},
            session("CCCCCC", "CCCCCC", "unreachable") | {"unreachable_since": ago(29)},
            session("DDDDDD", "DDDDDD", "unreachable"),
            session("EEEEEE", "EEEEEE", "unreachable") | {"unreachable_since": "at no time"},
            napped | {"unreachable_since": ago(1)},
            long_napped | {"unreachable_since": ago(31)},
            session("GGGGGG", "GGGGGG", "paused") | {"parked": True},
            # Out of reach since an hour ahead of this clock, as a clock put right leaves one.
            session("HHHHHH", "HHHHHH", "unreachable") | {"unreachable_since": ago(-60)},
            # Since five minutes ahead, as two clocks a little apart say of a cell just gone.
            session("IIIIII", "IIIIII", "unreachable") | {"unreachable_since": ago(-5)},
            session("ELSEWH", "ZZZZZZ"),
        ]
    )
    record = kept.written()
    assert counted(record) == ((6, 6), (6, 6))
    assert record.split("\n")[4] == "OPEN WORK WHOSE CELL IS DORMANT: 2 items in 2 hyphae"
    listed, dormant = record.split("ITS CELL IS DORMANT: 2 items in 2 hyphae\n")
    assert "[FFFFFF]" not in listed, "a dormant cell a minute out of reach has an owner"
    assert "its cell FFFFFF is unreachable and parked on laptop\n" in dormant
    assert "its cell JJJJJJ is unreachable and parked on cloud-9\n" in listed
    assert "its cell GGGGGG is paused and parked on desk\n" in record
    assert "[HHHHHH]" in record, "a cell out of reach since a time yet to come holds nothing"
    assert "[IIIIII]" not in record, "a mark a few minutes ahead of this clock still holds"
    assert "last touched Mon 5 Jan, its cell AAAAAA is dormant on laptop\n" in record
    assert "last touched Mon 5 Jan, its cell BBBBBB is unreachable on cloud-7\n" in record
    assert "[CCCCCC]" not in record, "a cell a minute out of reach holds its hypha"
    assert "[DDDDDD]" in record
    assert "[EEEEEE]" in record


def what_a_dormant_cell_leaves_open_is_counted_apart_from_what_has_no_owner(kept: Kept) -> None:
    quests = [
        quest("AAAAAA", 2, priority="driving"),
        quest("BBBBBB", 3, priority="bench"),
        quest("CCCCCC", 1, priority="driving"),
        quest("DDDDDD", 4),
        quest("EEEEEE", 5),
        quest("FFFFFF", 1),
    ]
    said = [
        told("AAAAAA", "Said to a hypha whose cell is dormant."),
        told("CCCCCC", "Said to a hypha no cell is on."),
    ]
    kept.lists(quests, lines=said)
    kept.said(
        {
            "DDDDDD": {"as": "taken", "cell": ["HOLDER", "ASLEEP"], "said": "Two carry it."},
            "EEEEEE": {"as": "rests"},
            "FFFFFF": {"as": "taken", "cell": ["ASLEEP", "NOBODY"]},
        }
    )
    kept.node_says(
        [
            session("AAAAAA", "AAAAAA", "dormant", "cloud-7"),
            session("BBBBBB", "BBBBBB", "dormant", "laptop"),
            session("EEEEEE", "EEEEEE", "dormant"),
            session("HOLDER", "ZZZZZZ"),
            session("ASLEEP", "YYYYYY", "dormant"),
        ]
    )
    record = kept.written()
    assert counted(record) == ((2, 2), (2, 2)), "only what no cell is on, awake or dormant"
    opening = record.split("\n")
    assert opening[4] == "OPEN WORK WHOSE CELL IS DORMANT: 9 items in 3 hyphae"
    assert opening[5] == "APICAL OR VEGETATIVE AMONG THOSE: 6 items in 2 hyphae"
    apart = (
        "A dormant cell parked where its node can wake it, and takes no turn until a "
        "question, a hold or an answer is put to it"
    )
    assert apart in prose(record)
    assert "\n\n2. ITS CELL IS DORMANT: 9 items in 3 hyphae\n" in record
    assert (
        "\n  The Hypha AAAAAA  [AAAAAA]\n"
        "    2 open, apical, last touched Mon 5 Jan, its cell AAAAAA is dormant on cloud-7\n"
        "    - Line 0 of AAAAAA.\n"
    ) in record
    unowned, dormant = record.split("\n\n2. ITS CELL IS DORMANT: ")
    dormant = dormant.split("\n\n3. ")[0]
    for name in ("AAAAAA", "BBBBBB", "DDDDDD"):
        assert f"[{name}]" not in unowned, f"{name} is counted with what has no owner"
        assert f"[{name}]" in dormant, f"{name} is not listed with its dormant cell"
    assert "    Said of it: Two carry it.\n" in dormant, "one a dormant cell helps carry"
    assert "[FFFFFF]" in unowned, "one of its carriers is no cell at all"
    assert "[EEEEEE]" not in unowned + dormant, "one its owner put down stays put down"
    assert "\n\n3. SAID TO A HYPHA NO LIVE CELL HOLDS NOW: 1 line\n" in record
    assert "Said to a hypha whose cell is dormant." not in record
    figures = json.loads(kept.figures.read_text())
    assert figures["open_work_cell_dormant"].pop("means"), "the figure says what it counts"
    assert figures["open_work_cell_dormant"] == {"count": 9, "quests": 3, "driving_or_active": 6}
    unowned_and_asked = ("open_work_no_live_owner", "asks_no_live_owner")
    assert [figures[figure]["count"] for figure in unowned_and_asked] == [2, 1]


def a_quest_one_live_cell_of_two_is_on_is_held(kept: Kept) -> None:
    kept.lists([quest("AAAAAA", 1)])
    kept.node_says([session("AAAAAA", "AAAAAA", "dormant"), session("LANE01", "AAAAAA", "moving")])
    assert counted(kept.written()) == ((0, 0), (0, 0))


def a_quest_a_live_cell_is_kept_as_carrying_is_held_while_that_cell_lives(kept: Kept) -> None:
    kept.lists([quest("AAAAAA", 1), quest("BBBBBB", 1), quest("CCCCCC", 1), quest("DDDDDD", 3)])
    kept.said(
        {
            "AAAAAA": {"as": "taken", "cell": "HOLDER", "said": "HOLDER said it carries it."},
            "BBBBBB": {"as": "taken", "cell": "ASLEEP", "said": "ASLEEP said it carries it."},
            "CCCCCC": {"as": "taken", "cell": "NOBODY"},
            "DDDDDD": {"as": "taken", "cell": "holder"},
        }
    )
    kept.node_says([session("Holder", "ZZZZZZ"), session("ASLEEP", "YYYYYY", "dormant")])
    record = kept.written()
    assert counted(record) == ((1, 1), (1, 1))
    assert record.split("\n")[4] == "OPEN WORK WHOSE CELL IS DORMANT: 1 item in 1 hypha"
    assert "[AAAAAA]" not in record
    assert "    Said of it: ASLEEP said it carries it.\n" in record
    by_word = (
        "4 items in 2 hyphae are held by no cell on them, only by a live cell kept as carrying "
        "them: AAAAAA, DDDDDD."
    )
    assert by_word in prose(record)
    assert "0 items in 0 hyphae are held by a live cell on their hypha" in prose(record)
    figures = json.loads(kept.figures.read_text())
    assert figures["held"] == {"items": 0, "quests": 0}
    assert figures["held_by_word"] == {"items": 4, "quests": 2}


def a_quest_kept_as_carried_by_several_cells_is_held_while_every_one_lives(kept: Kept) -> None:
    kept.lists([quest("AAAAAA", 2), quest("BBBBBB", 2), quest("CCCCCC", 1), quest("DDDDDD", 1)])
    kept.said(
        {
            "AAAAAA": {"as": "taken", "cell": ["HOLDER", "SECOND"]},
            "BBBBBB": {"as": "taken", "cell": ["HOLDER", "ASLEEP"]},
            "CCCCCC": {"as": "taken", "cell": []},
            "DDDDDD": {"as": "taken", "cell": ["HOLDER", 7]},
        }
    )
    kept.node_says(
        [
            session("HOLDER", "ZZZZZZ"),
            session("SECOND", "YYYYYY", "quiet"),
            session("ASLEEP", "XXXXXX", "dormant"),
        ]
    )
    record = kept.written()
    assert counted(record) == ((2, 2), (2, 2))
    assert record.split("\n")[4] == "OPEN WORK WHOSE CELL IS DORMANT: 2 items in 1 hypha"
    assert "[AAAAAA]" not in record
    assert "[BBBBBB]" in record


def a_hypha_whose_own_record_seats_a_live_cell_is_held_while_that_cell_lives(kept: Kept) -> None:
    one, two, gone = (f"0000000{n}-0000-7000-8000-000000000000" for n in "123")
    kept.lists(
        [
            quest("AAAAAA", 2, seats=[{"id": one, "host": "desk"}]),
            quest("BBBBBB", 1, seats=[{"id": two, "host": "desk"}]),
            quest("CCCCCC", 1, seats=[{"id": gone, "host": "desk"}]),
            quest("DDDDDD", 1, seats=[{"id": two}, {"id": one}]),
            quest("EEEEEE", 1, seats=[7, {"id": 7}, {"host": "desk"}, {"id": ""}]),
            quest("FFFFFF", 1, seats="none"),
        ]
    )
    kept.node_says(
        [
            {**session("HOLDER", "ZZZZZZ"), "id": one},
            {**session("ASLEEP", "YYYYYY", "dormant"), "id": two},
            # One that says no id is no seat's, and one parked runs no longer.
            session("NAMELESS", "XXXXXX"),
            {**session("PARKED", "WWWWWW"), "id": gone, "parked": True},
        ]
    )
    record = kept.written()
    assert counted(record) == ((3, 3), (3, 3))
    assert record.split("\n")[4] == "OPEN WORK WHOSE CELL IS DORMANT: 1 item in 1 hypha"
    for shown in ("[CCCCCC]", "[EEEEEE]", "[FFFFFF]", "[BBBBBB]"):
        assert shown in record, shown
    assert "[AAAAAA]" not in record
    assert "[DDDDDD]" not in record
    by_seat = (
        "3 items in 2 hyphae are held by no cell on them, only by a live cell kept as carrying "
        "them: AAAAAA, DDDDDD."
    )
    assert by_seat in prose(record)
    figures = json.loads(kept.figures.read_text())
    assert figures["held_by_word"] == {"items": 3, "quests": 2}
    assert figures["open_work_cell_dormant"]["count"] == 1


def a_hypha_tied_to_one_a_live_cell_is_on_is_held_while_that_cell_lives(kept: Kept) -> None:
    def tie(cause: str, to: str) -> Json:
        return {"cause": cause, "to": f"QEST-20260101-{to}"}

    kept.lists(
        [
            # A carrier says what it carries in its own record, and the carried says nothing.
            quest("CARRIR", ties=[tie("nourishes", "AAAAAA"), tie("nourishes", "UNSEEN")]),
            quest("AAAAAA", 2),
            quest("BBBBBB", 1, ties=[tie("draws", "FEEDER")]),
            quest("CCCCCC", 1, ties=[tie("fuses", "SLEEPR")]),
            # To nourish a hypha is not to be carried by it, and a tie to one no cell is on,
            # or whose cell runs no longer, holds nothing.
            quest("DDDDDD", 1, ties=[tie("nourishes", "CARRIR")]),
            quest("EEEEEE", 1, ties=[tie("draws", "NOCELL")]),
            quest("FFFFFF", 1),
            quest("GONERS", ties=[tie("nourishes", "FFFFFF")]),
            quest("HHHHHH", 1, ties=[7, {"cause": "draws"}, {"cause": "draws", "to": "FEEDER"}]),
            quest("IIIIII", 1, ties="none"),
            quest("JJJJJJ", 1, ties=[tie("admires", "FEEDER")]),
        ]
    )
    kept.node_says(
        [
            session("HOLDER", "CARRIR"),
            session("FEEDS", "FEEDER"),
            session("ASLEEP", "SLEEPR", "dormant"),
            {**session("PARKED", "GONERS"), "parked": True},
        ]
    )
    record = kept.written()
    assert counted(record) == ((6, 6), (6, 6))
    assert record.split("\n")[4] == "OPEN WORK WHOSE CELL IS DORMANT: 1 item in 1 hypha"
    for shown in ("[DDDDDD]", "[EEEEEE]", "[FFFFFF]", "[HHHHHH]", "[IIIIII]", "[JJJJJJ]"):
        assert shown in record, shown
    assert "[CCCCCC]" in record
    assert "[AAAAAA]" not in record
    assert "[BBBBBB]" not in record
    by_tie = (
        "3 items in 2 hyphae are held by no cell on them, only by a live cell kept as carrying "
        "them: AAAAAA (CARRIR nourishes it), BBBBBB (it draws from FEEDER)."
    )
    assert by_tie in prose(record)
    figures = json.loads(kept.figures.read_text())
    assert figures["held_by_word"] == {"items": 3, "quests": 2}
    assert figures["held_by_tie"] == {"items": 3, "quests": 2}
    assert figures["open_work_cell_dormant"]["count"] == 1


def a_quest_its_owner_put_down_is_listed_apart_and_not_counted(kept: Kept) -> None:
    kept.lists([quest("AAAAAA", 4), quest("BBBBBB", 1)])
    kept.said({"AAAAAA": {"as": "rests", "said": "Its owner put it down until the spring."}})
    kept.node_says([session("ELSEWH", "ZZZZZZ")])
    record = kept.written()
    assert counted(record) == ((1, 1), (1, 1))
    assert (
        "\n\n2. PUT DOWN BY ITS OWNER: 4 items in 1 hypha\n\n"
        "  The Hypha AAAAAA  [AAAAAA]\n"
        "    4 open, vegetative\n"
        "    Said of it: Its owner put it down until the spring.\n"
    ) in record
    assert "Line 0 of AAAAAA" not in record


def a_quest_whose_documents_stay_home_is_counted_by_its_id_alone(kept: Kept) -> None:
    home = {"id": "QEST-20260101-HHHHHH", "status": "active", "open": 7, "home": True}
    kept.lists([home, quest("AAAAAA", 1)])
    kept.node_says([session("ELSEWH", "ZZZZZZ")])
    record = kept.written()
    assert counted(record) == ((1, 1), (1, 1))
    assert (
        "Not counted, and not dropped: 7 items in 1 hypha of hyphae whose documents are kept "
        "home, with no live cell: HHHHHH."
    ) in prose(record)


def an_ended_quest_s_lines_are_listed_until_someone_speaks_for_them(kept: Kept) -> None:
    first = ("AAAAAA", "BBBBBB", "CCCCCC", "DDDDDD", "EEEEEE", "FFFFFF", "HHHHHH", "IIIIII")
    names = (*first, "KKKKKK")
    left = [
        quest(name, 2, ended=True, status="concluded", moved="2026-01-04T08:00Z") for name in names
    ]
    left.append(quest("GGGGGG", 0, ended=True, status="concluded"))
    left.append(quest("JJJJJJ", 12, ended=True, status="concluded"))
    kept.lists([], left)
    kept.said(
        {
            "BBBBBB": {"as": "closed", "said": "Closed on his word."},
            "CCCCCC": {"as": "done"},
            "DDDDDD": {"as": "taken"},
            "EEEEEE": {"as": "rests"},
            "FFFFFF": {"as": "named", "said": "Put to two cells, neither has answered."},
            "HHHHHH": {"as": "taken", "cell": "ASLEEP", "said": "ASLEEP took its lines."},
            "IIIIII": {"as": "taken", "cell": "HOLDER"},
            "KKKKKK": {"as": "taken", "cell": "NOBODY", "said": "NOBODY took its lines."},
        }
    )
    kept.node_says([session("HOLDER", "ZZZZZZ"), session("ASLEEP", "YYYYYY", "dormant")])
    record = kept.written()
    assert counted(record) == ((0, 0), (0, 0))
    assert record.split("\n")[2] == "ENDED WITH LINES LEFT AND NO OWNER: 18 items in 4 hyphae"
    assert "\n\n1. ENDED WITH LINES LEFT AND NO OWNER: 18 items in 4 hyphae\n" in record
    assert (
        "\n  The Hypha AAAAAA  [AAAAAA]\n"
        "    2 left, was vegetative, ended Sun 4 Jan\n"
        "    - Line 0 of AAAAAA.\n"
        "    - Line 1 of AAAAAA.\n"
    ) in record
    assert "    Said of it: Put to two cells, neither has answered.\n" in record
    assert "    Said of it: NOBODY took its lines.\n" in record, "a taker that is gone holds none"
    assert "    - Line 9 of JJJJJJ.\n      and 2 more\n" in record
    settled = "ENDED WITH LINES LEFT THAT A KEPT WORD SETTLES: 12 items in 6 hyphae"
    assert f"{settled[0]}{settled[1:].lower()}, listed last with the word." in prose(record)
    unowned, worded = record.split(f"\n\n2. {settled}\n")
    assert "[KKKKKK]" in unowned
    assert "    Said of it: ASLEEP took its lines.\n" in worded, "a dormant taker holds them still"
    for name in ("BBBBBB", "CCCCCC", "DDDDDD", "EEEEEE", "HHHHHH", "IIIIII"):
        assert f"[{name}]" not in unowned, f"{name}'s lines are settled by a word"
        assert f"[{name}]" in worded, f"{name} is named with the word that settles it"
    assert (
        "\n  The Hypha BBBBBB  [BBBBBB]\n"
        "    2 left, kept as closed\n"
        "    Said of it: Closed on his word.\n"
    ) in worded
    assert "[GGGGGG]" not in record, "an ended hypha that left nothing is in no part"


def lines_a_seal_put_to_cells_are_settled_while_a_message_reaches_each(kept: Kept) -> None:
    def sealed(name: str, put: object) -> Json:
        ended = quest(name, 2, ended=True, status="concluded", moved="2026-01-04T08:00Z")
        return ended | {"put": put}

    kept.lists(
        [],
        [
            sealed("AAAAAA", {"to": ["ASKERS"], "as": "ab12cd34"}),
            sealed("BBBBBB", {"to": ["askers", "ASLEEP"]}),
            sealed("CCCCCC", {"to": ["ASKERS", "NOBODY"], "as": "ab12cd35"}),
            sealed("DDDDDD", {"to": []}),
            sealed("EEEEEE", {"to": "ASKERS"}),
            sealed("FFFFFF", ["ASKERS"]),
            sealed("GGGGGG", {"to": ["NOBODY"]}),
            sealed("HHHHHH", {"to": ["ASKERS"], "as": "not an id"}),
        ],
    )
    kept.said(
        {
            "GGGGGG": {"as": "closed", "said": "Closed on his word."},
            "HHHHHH": {"as": "named", "said": "Told to a cell that has not answered."},
        }
    )
    kept.node_says([session("ASKERS", "ZZZZZZ"), session("ASLEEP", "YYYYYY", "dormant")])
    record = kept.written()
    assert record.split("\n")[2] == "ENDED WITH LINES LEFT AND NO OWNER: 8 items in 4 hyphae"
    settled = "ENDED WITH LINES LEFT THAT A KEPT WORD SETTLES: 8 items in 4 hyphae"
    unowned, worded = record.split(f"\n\n2. {settled}\n")
    for name in ("CCCCCC", "DDDDDD", "EEEEEE", "FFFFFF"):
        assert f"[{name}]" in unowned, f"{name}'s lines were put to no cell a message reaches"
    assert "    2 left, put to ASKERS at its seal (ab12cd34)\n" in worded
    assert "    2 left, put to ASKERS and ASLEEP at its seal\n" in worded
    assert "    2 left, kept as closed\n" in worded, "a word kept of it is said before its seal's"
    assert (
        "    2 left, put to ASKERS at its seal\n"
        "    Said of it: Told to a cell that has not answered.\n"
    ) in worded, "a word that settles nothing leaves the seal's to settle it"
    figures = json.loads(kept.figures.read_text())["ended_with_lines_left"]
    assert figures["no_owner"] == {"items": 8, "quests": 4}
    assert figures["settled"] == {"items": 8, "quests": 4}
    assert figures["put_at_seal"] == {"items": 6, "quests": 3}


def what_the_person_said_to_a_quest_no_live_cell_holds_is_listed(kept: Kept) -> None:
    quests = [quest("AAAAAA", 1), quest("BBBBBB", 1), quest("CCCCCC"), quest("DDDDDD", 1)]
    quests.append(quest("EEEEEE"))
    said = [
        told("BBBBBB", "Said to a hypha a cell is on."),
        told("AAAAAA", "Please \x1b[31mdo the thing."),
        told("CCCCCC", "word " * 80),
        told("DDDDDD", "Said to a hypha a live cell is kept as carrying."),
        told("EEEEEE", "Said to a hypha a live cell carries that leaves nothing open."),
        # A time no clock of this machine's can say, which is shown as no time and ends no pass.
        told("AAAAAA", "Said at the calendar's edge.") | {"at": "9999-12-31T23:59:59-10:00"},
        {"at": 7, "quest": "no quest at all", "text": "Said to nothing listed."},
    ]
    kept.lists(quests, lines=said)
    taken = {"as": "taken", "cell": "BBBBBB"}
    kept.said({"DDDDDD": taken, "EEEEEE": taken})
    kept.node_says([session("BBBBBB", "BBBBBB")])
    record = kept.written()
    carried = "only by a live cell kept as carrying them: DDDDDD, EEEEEE."
    assert carried in prose(record), "a hypha a live cell carries is that cell's, lines or none"
    assert record.split("\n")[3].rsplit(": ", 1)[-1] == "1 hypha"
    assert "\n\n2. SAID TO A HYPHA NO LIVE CELL HOLDS NOW: 3 lines\n" in record
    assert (
        "\n  Mon 5 Jan 10:00 UTC, to SESS01, on The Hypha AAAAAA  [AAAAAA]\n"
        "    - Please [31mdo the thing.\n"
    ) in record
    assert (
        "\n  At no time the list tells, to SESS01, on The Hypha AAAAAA  [AAAAAA]\n"
        "    - Said at the calendar's edge.\n"
    ) in record
    assert "word word (and more)\n" in record
    assert "Said to a hypha a" not in record
    asks = json.loads(kept.figures.read_text())["asks_no_live_owner"]
    assert asks.pop("means"), "the figure of what was said says what it counts"
    assert asks == {"count": 3, "target": 0, "as_of": LISTED[:10]}
    kept.lists(quests)
    record = kept.written()
    assert "SAID TO A HYPHA" not in record
    unread = "What the person said these last days is in no list here, so no line of it is read."
    assert unread in prose(record)
    assert "asks_no_live_owner" not in json.loads(kept.figures.read_text())


def a_quest_marked_open_with_nothing_left_and_nobody_near_is_listed(kept: Kept) -> None:
    kept.lists(
        [
            quest("AAAAAA", priority="queued", moved="2026-01-02T00:00Z"),
            quest("BBBBBB"),
            quest("CCCCCC"),
            quest("KIDKID", parent="QEST-20260101-CCCCCC"),
            quest("GRANDK", parent="QEST-20260101-KIDKID"),
            quest("DDDDDD"),
            quest("ASLEEP"),
            # Two that name each other as parent: a pass that followed them would never end.
            quest("LOOPAA", parent="QEST-20260101-LOOPBB"),
            quest("LOOPBB", parent="QEST-20260101-LOOPAA"),
        ]
    )
    kept.node_says(
        [
            session("BBBBBB", "BBBBBB"),
            session("GRANDK", "GRANDK"),
            session("ASLEEP", "ASLEEP", "dormant", "laptop"),
        ]
    )
    record = kept.written()
    assert record.split("\n")[3] == (
        "STILL MARKED OPEN WITH NOBODY ON THEM AND NOTHING LEFT: 5 hyphae"
    )
    quiet = "    primordial, last touched Fri 2 Jan, no cell is on it\n"
    assert f"\n  The Hypha AAAAAA  [AAAAAA]\n{quiet}" in record
    assert "last touched Mon 5 Jan, its cell ASLEEP is dormant on laptop\n" in record
    assert "[DDDDDD]" in record
    for held in ("BBBBBB", "CCCCCC", "KIDKID", "GRANDK"):
        assert f"[{held}]" not in record, f"{held} has a live cell on it or under it"
    kept.lists([quest("AAAAAA")])
    assert kept.written().split("\n")[3].rsplit(": ", 1)[-1] == "1 hypha"


def quests_are_listed_by_their_mark_then_the_last_touched_first(kept: Kept) -> None:
    kept.lists(
        [
            quest("SOMEDY", 1, priority="someday"),
            quest("QUEUED", 1, priority="queued"),
            quest("NOTIME", 1, priority="active", moved="caf\u00e9"),
            quest("OLDER1", 1, priority="active", moved="2026-01-01T00:00Z"),
            quest("NEWER1", 1, priority="active", moved="2026-01-03T00:00Z"),
            quest("DRIVEN", 1, priority="driving", moved="2025-12-01T00:00Z"),
            quest("ODDONE", 1, priority="soonish"),
        ]
    )
    kept.node_says([session("ELSEWH", "ZZZZZZ")])
    record = kept.written()
    order = re.findall(r"\[([A-Z0-9]{6})\]", record)
    assert order == ["DRIVEN", "NEWER1", "OLDER1", "NOTIME", "QUEUED", "SOMEDY", "ODDONE"]
    assert counted(record) == ((7, 7), (4, 4))
    assert "    1 open, unmarked, last touched Mon 5 Jan, no cell is on it\n" in record
    assert "    1 open, vegetative, no cell is on it\n" in record


def a_quest_shows_three_lines_and_counts_the_rest(kept: Kept) -> None:
    long = quest("AAAAAA", 5)
    long["documents"][0]["items"][0]["text"] = "word " * 80
    long["documents"][0]["items"][1] = {"line": 2, "withheld": "it holds a secret's shape"}
    # What is in no shape a document or a line has is passed over, and ends no pass.
    long["documents"] = ["no document", {"items": "no lines"}, {"items": [7]}, *long["documents"]]
    kept.lists([long, quest("BBBBBB", 1, documents="no documents")])
    kept.node_says([session("ELSEWH", "ZZZZZZ")])
    record = kept.written()
    assert "    - Line 2 of AAAAAA.\n      and 2 more\n" in record
    assert "Line 3 of AAAAAA" not in record
    assert "word word (and more)\n" in record
    assert "    - (a line withheld: it holds a secret's shape)\n" in record
    touched = "    1 open, vegetative, last touched Mon 5 Jan, no cell is on it\n"
    assert f"{touched}      and 1 more\n" in record
    assert [line for line in record.split("\n") if len(line) > WIDTH] == []


def words_are_shown_without_what_steers_a_terminal_or_turns_a_line(kept: Kept) -> None:
    steered = quest("AAAAAA", 1, title="A \x1b[31mred\x1b[0m title\u202e turned\nabout")
    steered["documents"][0]["items"][0]["text"] = "Line\twith\x07a bell\u2028and a break"
    kept.lists([steered])
    # A control of the second set, a mark that shows as nothing, and half a pair.
    odd = "said\x1b]0;x\x07 so\x9b far\u200band\ud800 on"
    kept.said({"AAAAAA": {"as": "named", "said": odd}})
    kept.node_says(
        [session("ELSEWH", "ZZZZZZ"), session("AAAAAA", "AAAAAA", "dor\x1bmant", "a\u202emachine")]
    )
    record = kept.written()
    assert "  A [31mred [0m title turned about  [AAAAAA]\n" in record
    assert "    - Line with a bell and a break\n" in record
    assert "    Said of it: said ]0;x so far and on\n" in record
    assert "its cell AAAAAA is dor mant on a machine\n" in record
    assert re.findall(r"[\x00-\x09\x0b-\x1f\x7f-\x9f\u200b-\u200f\u2028-\u202e]", record) == []


def the_figures_are_written_beside_the_record_for_a_program(kept: Kept) -> None:
    kept.lists(
        [
            quest("AAAAAA", 2, priority="driving"),
            quest("BBBBBB", 3, priority="queued"),
            quest("CCCCCC", 4, priority="bench"),
            quest("DDDDDD", 5),
            quest("EEEEEE", 6),
            quest("FFFFFF"),
            quest("IIIIII", 7),
            quest("JJJJJJ", 8, priority="someday"),
            quest("KKKKKK", 9, priority="soonish"),
        ],
        [quest("GGGGGG", 1, ended=True), quest("HHHHHH", 2, ended=True)],
        [told("AAAAAA", "An ask.")],
    )
    kept.said({"EEEEEE": {"as": "rests"}, "HHHHHH": {"as": "closed"}})
    kept.node_says(
        [
            session("DDDDDD", "DDDDDD"),
            session("CCCCCC", "CCCCCC", "dormant"),
            session("ELSEWH", "ZZZZZZ"),
        ]
    )
    ran = kept.run()
    assert ran.stdout == (
        "29 items in 5 hyphae with no live owner, 4 items in 1 hypha whose cell is dormant, "
        "5 items in 1 hypha held, 1 item in 1 hypha left by hyphae that ended, "
        "1 hypha quiet, of 3 sessions\n"
    )
    figures = json.loads(kept.figures.read_text())
    ran_at = figures.pop("at")
    assert re.fullmatch(r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ", ran_at), f"{ran_at!r} is no time"
    for figure in ("open_work_no_live_owner", "open_work_cell_dormant", "asks_no_live_owner"):
        assert figures.pop(figure).pop("means"), f"{figure} says what it counts"
    assert json.loads(kept.figures.read_text())["open_work_no_live_owner"] | {"means": ""} == {
        "count": 29,
        "quests": 5,
        "target": 0,
        "driving_or_active": 9,
        "queued": 3,
        "bench_or_someday": 17,
        "means": "",
    }
    assert json.loads(kept.figures.read_text())["open_work_cell_dormant"] | {"means": ""} == {
        "count": 4,
        "quests": 1,
        "driving_or_active": 0,
        "means": "",
    }
    assert figures == {
        "list_at": LISTED,
        "quests_unread": 0,
        "held": {"items": 5, "quests": 1},
        "held_by_word": {"items": 0, "quests": 0},
        "held_by_tie": {"items": 0, "quests": 0},
        "apart": {"put_down": {"items": 6, "quests": 1}, "kept_home": {"items": 0, "quests": 0}},
        "ended_with_lines_left": {
            "no_owner": {"items": 1, "quests": 1},
            "settled": {"items": 2, "quests": 1},
            "put_at_seal": {"items": 0, "quests": 0},
        },
        "marked_open_with_nobody_and_nothing_left": 1,
        "sessions": 3,
    }


def what_the_list_left_unread_is_said_and_counted(kept: Kept) -> None:
    unread = ["QEST-20260101-UNREAD", "QEST-20260102-UNREAD"]
    index = kept.lists([quest("AAAAAA", 1)], lines=[], unread=unread, unread_documents=1)
    index["left"] |= {"more": 3, "unread_documents": 4}
    # What the list says it left out of the person's lines, as open-quests.py counts it.
    index["lines"] |= {"left_out": 6, "unread": 1, "torn": 9}
    kept.indexed(index)
    kept.node_says([session("ELSEWH", "ZZZZZZ")])
    short = (
        "The list left 2 hyphae unread, 5 documents cut short, 3 ended hyphae it had no room "
        "for, 6 lines the person said it had no room for, 1 file of the person's lines unread, "
        "so this record is short of them."
    )
    assert short in prose(kept.written())
    assert json.loads(kept.figures.read_text())["quests_unread"] == len(unread)
    kept.lists([quest("AAAAAA", 1)])
    assert "The list left" not in kept.written()


def every_realm_named_is_asked_and_their_cells_taken_together(kept: Kept) -> None:
    kept.lists([quest("AAAAAA", 1), quest("BBBBBB", 1)])
    kept.node_says([session("AAAAAA", "AAAAAA")], "home")
    kept.node_says([session("BBBBBB", "BBBBBB")], "2nd_away")
    # A realm joined that no session is in yet is a node that answers with none.
    kept.node_says([{"kind": "cell", "type": "machine", "name": "desk"}], "unused")
    assert counted(kept.written("home", "2nd_away", "unused")) == ((0, 0), (0, 0))
    asked = (kept.root / "asked").read_text().split("\n")
    assert asked[:3] == [
        "--realm home cells --all --output json",
        "--realm 2nd_away cells --all --output json",
        "--realm unused cells --all --output json",
    ]


def a_node_that_cant_be_asked_or_says_too_little_writes_nothing(kept: Kept) -> None:
    kept.lists([quest("AAAAAA", 1)])
    kept.node_says([session("AAAAAA", "AAAAAA")])
    before = kept.written()
    kept.node_says([session("BBBBBB", "BBBBBB")], "away")
    (kept.root / "down-away").touch()
    down = "away's node couldn't say its cells: the node of away is not there"
    kept.refused(down, "home", "away")
    (kept.root / "down-away").unlink()
    machine = {"kind": "cell", "type": "machine", "name": "desk"}
    kept.node_says([machine], "home")
    kept.node_says([machine], "away")
    kept.refused("no node lists a session, so who is live can't be told", "home", "away")
    questless = session("AAAAAA", "AAAAAA") | {"quest": None}
    # As a node that came to say a session's quest under another word would.
    kept.node_says([questless, questless | {"on": "QEST-20260101-AAAAAA"}])
    kept.node_says([questless | {"quest": "no quest's id"}], "away")
    kept.refused("the nodes list 3 sessions and name no hypha on any", "home", "away")
    # As a node just started says every cell elsewhere: out of reach since its last link.
    gone = {"unreachable_since": ago(600)}
    there = [session(name, name, "unreachable", f"cloud-{name}") | gone for name in ("B", "C")]
    kept.node_says([session("AAAAAA", "AAAAAA"), *there])
    unseen = "the nodes see no session on 2 other machines they list, so who holds what there"
    kept.refused(unseen)
    (kept.root / "node").unlink()
    kept.refused("home's node couldn't be asked: ")
    assert kept.record.read_text() == before


def a_session_said_oddly_still_holds_its_quest_and_one_with_no_standing_is_counted(
    kept: Kept,
) -> None:
    names = ("AAAAAA", "BBBBBB", "CCCCCC", "DDDDDD", "EEEEEE")
    kept.lists([quest(name, 1) for name in names])
    kept.node_says([session("BBBBBB", "BBBBBB")])
    nowhere = session("DDDDDD", "DDDDDD", "dormant")
    del nowhere["machine"]
    odd = [
        "not json at all",
        json.dumps([1, 2]),
        "[" * 200_000,
        json.dumps(session("an address in no shape one has!", "AAAAAA")),
        json.dumps(session("abcdef", "CCCCCC", "dormant")),
        json.dumps(nowhere),
        json.dumps({**session("EEEEEE", "EEEEEE"), "type": "machine"}),
        json.dumps({**session("EEEEEE", "EEEEEE"), "standing": 7}),
    ]
    with (kept.root / "cells-home").open("a") as said:
        said.write("\n".join(odd) + "\n")
    record = kept.written()
    assert counted(record) == ((1, 1), (1, 1))
    assert record.split("\n")[4] == "OPEN WORK WHOSE CELL IS DORMANT: 2 items in 2 hyphae"
    assert "[AAAAAA]" not in record, "a live session holds its hypha whatever its address"
    assert "last touched Mon 5 Jan, its cell ABCDEF is dormant on desk\n" in record
    assert "last touched Mon 5 Jan, its cell DDDDDD is dormant\n" in record
    assert "what its nodes said of 4 sessions." in prose(record)
    assert "1 session a node listed in no shape this reads, and left out." in prose(record)


def a_list_caught_half_laid_is_refused(kept: Kept) -> None:
    kept.node_says([session("ELSEWH", "ZZZZZZ")])
    kept.lists([quest("AAAAAA", 1)])
    part = kept.folder / "open-quests-a-00.json"
    # The same length and another word: only the part's SHA-256 tells it from the one named.
    part.write_text(part.read_text().replace("Line 0", "Line 1"))
    kept.refused("open-quests-a-00.json is not the part the list's index names")
    kept.lists([quest("AAAAAA", 1)])
    part.write_text(part.read_text() + " ")
    kept.refused("open-quests-a-00.json is not the part the list's index names")
    index = kept.lists([quest("AAAAAA", 1)])
    index["parts"][0]["quests"] = 2
    kept.indexed(index)
    kept.refused("open-quests-a-00.json holds other than the hyphae the list's index counts")
    index = kept.lists([quest("AAAAAA", 1)])
    index["parts"][0]["name"] = "../elsewhere.json"
    kept.indexed(index)
    kept.refused("the list's index names '../elsewhere.json', which is no part's name")
    index = kept.lists([quest("AAAAAA", 1)], lines=[told("AAAAAA", "An ask.")])
    index["lines"]["parts"][0]["lines"] = 2
    kept.indexed(index)
    kept.refused("open-quests-lines-a-00.json holds other than the lines the list's index counts")
    (kept.folder / "open-quests.json").write_text("{")
    kept.refused("open-quests.json holds no JSON: ")
    (kept.folder / "open-quests.json").unlink()
    kept.refused("open-quests.json can't be read: ")


def a_list_in_another_shape_or_of_another_time_is_refused(kept: Kept) -> None:
    kept.node_says([session("ELSEWH", "ZZZZZZ")])
    index = kept.lists([quest("AAAAAA", 1)])
    del index["left"]
    kept.indexed(index)
    kept.refused("open-quests.json names no list of the hyphae that ended")
    kept.lists([quest("AAAAAA", 1)], version=3)
    kept.refused("open-quests.json is no index of a list in the shape this reads")
    kept.lists([quest("AAAAAA", 1)], at="\x1b[31m2026")
    kept.refused("open-quests.json names no time its list was written")
    old = (NOW - dt.timedelta(hours=2, minutes=5)).strftime(STAMP)
    kept.lists([quest("AAAAAA", 1)], at=old)
    kept.refused(f"the list is of {old}, over two hours old, and a record made now would read")
    ahead = (NOW + dt.timedelta(minutes=15)).strftime(STAMP)
    kept.lists([quest("AAAAAA", 1)], at=ahead)
    kept.refused(f"the list is of {ahead}, ahead of this clock, and a record made now would")
    kept.lists([quest("AAAAAA", 1) | {"open": 10**30}])
    kept.refused("the list counts more than any list holds, so its figures can't be trusted")
    kept.lists([quest("AAAAAA", 1)], at=(NOW - dt.timedelta(minutes=110)).strftime(STAMP))
    assert counted(kept.written()) == ((1, 1), (1, 1))


def a_part_that_is_a_link_or_no_plain_file_is_not_read(kept: Kept) -> None:
    kept.node_says([session("ELSEWH", "ZZZZZZ")])
    kept.lists([quest("AAAAAA", 1)])
    part = kept.folder / "open-quests-a-00.json"
    aside = kept.root / "aside.json"
    part.rename(aside)
    part.symlink_to(aside)
    kept.refused("open-quests-a-00.json can't be read: ")
    part.unlink()
    os.mkfifo(part)
    kept.refused("open-quests-a-00.json is no plain file")
    part.unlink()
    part.mkdir()
    kept.refused("open-quests-a-00.json is no plain file")


def words_that_are_there_and_cant_be_read_end_the_pass(kept: Kept) -> None:
    kept.lists([quest("AAAAAA", 1)])
    kept.node_says([session("ELSEWH", "ZZZZZZ")])
    assert "said of hyphae" not in kept.written(), "words nobody kept yet are nothing to say"
    kept.said({"AAAAAA": {"as": "rests"}})
    assert counted(kept.written()) == ((0, 0), (0, 0))
    # Read without its words, the quest its owner put down would be counted as nobody's.
    kept.words.write_text("{")
    kept.refused("open-work-words.json holds no JSON: ")
    kept.words.write_text("[" * 200_000)
    kept.refused("open-work-words.json holds no JSON: ")
    kept.words.write_text(json.dumps([1]))
    kept.refused("open-work-words.json holds what was said of hyphae in no shape this reads")
    kept.words.unlink()
    (kept.root / "elsewhere").write_text(json.dumps({"quests": {}}))
    kept.words.symlink_to(kept.root / "elsewhere")
    kept.refused("open-work-words.json can't be read: ")
    kept.words.unlink()
    kept.said({"AAAAAA": {"as": "rests"}, "BBBBBB": "mine", "CCCCCC": {"as": 4}})
    record = kept.written()
    assert "2 words said of hyphae left out, in no shape this reads." in prose(record)
    assert counted(record) == ((0, 0), (0, 0))


def a_link_laid_where_the_record_goes_is_replaced_and_never_written_through(kept: Kept) -> None:
    kept.lists([quest("AAAAAA", 1)])
    kept.node_says([session("ELSEWH", "ZZZZZZ")])
    elsewhere = kept.root / "elsewhere"
    elsewhere.write_text("as it was")
    kept.record.symlink_to(elsewhere)
    # What a pass that was stopped left half written, which the next clears.
    (kept.folder / ".open-work.txt.new").symlink_to(elsewhere)
    (kept.folder / ".open-work-counts.json.new").write_text("half")
    kept.written()
    assert not kept.record.is_symlink(), "the record is a file of its own, the link gone"
    assert elsewhere.read_text() == "as it was"
    assert sorted(laid.name for laid in kept.folder.iterdir()) == [
        "open-quests-a-00.json",
        "open-quests-left-a-00.json",
        "open-quests.json",
        "open-work-counts.json",
        "open-work.txt",
    ]


def of_what_the_person_said_the_newest_lines_are_shown_and_the_rest_counted(kept: Kept) -> None:
    said = [
        told("AAAAAA", f"Line {at} said.") | {"at": f"2026-01-05T10:{at // 60:02}:{at % 60:02}Z"}
        for at in range(205)
    ]
    # Laid newest first, so the newest shown are found by their times and not their order.
    kept.lists([quest("AAAAAA", 1)], lines=said[::-1])
    kept.node_says([session("ELSEWH", "ZZZZZZ")])
    record = kept.written()
    assert "\n\n2. SAID TO A HYPHA NO LIVE CELL HOLDS NOW: 205 lines\n" in record
    assert "  Shown are the newest 200; not shown, 5 earlier lines.\n" in record
    assert "    - Line 4 said.\n" not in record
    assert "    - Line 5 said.\n" in record
    assert "    - Line 204 said.\n" in record
    assert json.loads(kept.figures.read_text())["asks_no_live_owner"]["count"] == len(said)


def a_record_larger_than_its_readers_take_is_not_laid(kept: Kept) -> None:
    kept.lists([quest("AAAAAA", 1)])
    kept.node_says([session("ELSEWH", "ZZZZZZ")])
    kept.written()
    # Four thousand quests with nothing left and nobody on them, each under a long title.
    many = [quest(f"Q{at:05}", title=f"{at} " + "word " * 46) for at in range(4000)]
    kept.lists(many)
    kept.refused("the record would hold ")


def figures_that_cant_be_written_are_said_beside_a_record_that_was(kept: Kept) -> None:
    kept.lists([quest("AAAAAA", 1)])
    kept.node_says([session("ELSEWH", "ZZZZZZ")])
    kept.figures.mkdir()
    ran = kept.run()
    said = "open-work-record: the record is written, its figures are not: "
    assert (ran.returncode, ran.stdout) == (1, ""), ran.stderr
    assert ran.stderr.startswith(said), ran.stderr
    assert kept.record.read_text().endswith(f"\n\n{ENDS}"), "the record is whole all the same"
    assert list(kept.figures.iterdir()) == [], "nothing is laid where the figures go"
    left = [laid.name for laid in kept.folder.iterdir() if laid.name.endswith(".new")]
    assert left == [], "a pass that failed left what it was writing"


def a_list_the_lists_own_program_wrote_is_read(kept: Kept) -> None:
    quests = kept.root / "quests"
    front = "---\nid: {id}\nkind: quest\nparent: null\nstatus: active\npriority: driving\n---\n"
    held, unread, over = "QEST-20260101-LISTED", "QEST-20260102-UNREAD", "QEST-20260103-ENDED0"
    (quests / held).mkdir(parents=True)
    body = "# A Hypha the List Wrote\n\n## Next\n\n- [ ] Say who carries it\n"
    (quests / held / "README.md").write_text(front.format(id=held) + body)
    # One that ended leaving a line.
    (quests / over).mkdir()
    left = "# A Hypha That Ended\n\n## Next\n\n- [ ] Left when it ended\n"
    ended = front.format(id=over).replace("status: active", "status: concluded")
    (quests / over / "README.md").write_text(ended + left)
    # One line the person typed to a session on the listed quest, as the harness keeps it.
    typed = NOW - dt.timedelta(minutes=5)
    line = {
        "at": typed.strftime("%Y-%m-%dT%H:%M:%SZ"),
        "session": "01234567-89ab-4cde-8f01-23456789abcd",
        "address": "SESS01",
        "machine": "laptop",
        "quest": held,
        "how": "typed",
        "words": "Who carries this now?",
    }
    lines = kept.root / "own-lines"
    lines.mkdir()
    (lines / f"{typed:%Y-%m-%d}-from-laptop.jsonl").write_text(json.dumps(line) + "\n")
    # One whose README is a pipe, which the list names as unread and never waits on.
    (quests / unread).mkdir()
    os.mkfifo(quests / unread / "README.md")
    kept.folder.mkdir()
    places = ["--quests", str(quests), "--into", str(kept.folder), "--lines", str(lines)]
    asks = [kept.lister, "write", *places]
    laid = subprocess.run(asks, capture_output=True, text=True, check=False, timeout=LONGEST)
    assert laid.returncode == 0, laid.stderr
    kept.node_says([session("ELSEWH", "ZZZZZZ")])
    record = kept.written()
    assert counted(record) == ((1, 1), (1, 1))
    assert "\n  A Hypha the List Wrote  [LISTED]\n    1 open, apical, last touched " in record
    assert "    - Say who carries it\n" in record
    assert "The list left 1 hypha unread, so this record is short of them." in prose(record)
    assert record.split("\n")[2] == "ENDED WITH LINES LEFT AND NO OWNER: 1 item in 1 hypha"
    assert "\n  A Hypha That Ended  [ENDED0]\n" in record
    assert "    - Left when it ended\n" in record
    assert " SAID TO A HYPHA NO LIVE CELL HOLDS NOW: 1 line\n" in record
    assert ", to SESS01, on A Hypha the List Wrote  [LISTED]\n" in record
    assert "    - Who carries this now?\n" in record
    figures = json.loads(kept.figures.read_text())
    assert (figures["quests_unread"], figures["asks_no_live_owner"]["count"]) == (1, 1)


def a_realm_named_in_no_shape_a_realm_has_is_refused_unasked(kept: Kept) -> None:
    kept.lists([quest("AAAAAA", 1)])
    kept.node_says([session("ELSEWH", "ZZZZZZ")])
    # A name the program's own reading of its words takes, so the refusal is the realm's.
    ran = kept.run("home", "home/../x")
    assert ran.returncode == MISUSED
    assert ran.stderr == "open-work-record: 'home/../x' is no realm's name\n"
    assert not kept.record.exists(), "no record is written for a realm of no shape"
    assert not (kept.root / "asked").exists(), "no node is asked for a realm of no shape"


def main() -> None:
    """Run every case against the program named, each over a folder of its own."""
    cases = [
        a_quest_no_cell_is_on_is_listed_with_what_it_leaves_open,
        the_opening_ends_where_the_first_part_is_headed_by_its_figure,
        a_cell_up_to_take_a_turn_holds_its_quest,
        a_cell_dormant_or_long_out_of_reach_holds_nothing_and_is_said,
        what_a_dormant_cell_leaves_open_is_counted_apart_from_what_has_no_owner,
        a_quest_one_live_cell_of_two_is_on_is_held,
        a_quest_a_live_cell_is_kept_as_carrying_is_held_while_that_cell_lives,
        a_quest_kept_as_carried_by_several_cells_is_held_while_every_one_lives,
        a_hypha_whose_own_record_seats_a_live_cell_is_held_while_that_cell_lives,
        a_hypha_tied_to_one_a_live_cell_is_on_is_held_while_that_cell_lives,
        a_quest_its_owner_put_down_is_listed_apart_and_not_counted,
        a_quest_whose_documents_stay_home_is_counted_by_its_id_alone,
        an_ended_quest_s_lines_are_listed_until_someone_speaks_for_them,
        lines_a_seal_put_to_cells_are_settled_while_a_message_reaches_each,
        what_the_person_said_to_a_quest_no_live_cell_holds_is_listed,
        a_quest_marked_open_with_nothing_left_and_nobody_near_is_listed,
        quests_are_listed_by_their_mark_then_the_last_touched_first,
        a_quest_shows_three_lines_and_counts_the_rest,
        words_are_shown_without_what_steers_a_terminal_or_turns_a_line,
        the_figures_are_written_beside_the_record_for_a_program,
        what_the_list_left_unread_is_said_and_counted,
        every_realm_named_is_asked_and_their_cells_taken_together,
        a_node_that_cant_be_asked_or_says_too_little_writes_nothing,
        a_session_said_oddly_still_holds_its_quest_and_one_with_no_standing_is_counted,
        a_list_caught_half_laid_is_refused,
        a_list_in_another_shape_or_of_another_time_is_refused,
        a_part_that_is_a_link_or_no_plain_file_is_not_read,
        words_that_are_there_and_cant_be_read_end_the_pass,
        a_link_laid_where_the_record_goes_is_replaced_and_never_written_through,
        of_what_the_person_said_the_newest_lines_are_shown_and_the_rest_counted,
        a_record_larger_than_its_readers_take_is_not_laid,
        figures_that_cant_be_written_are_said_beside_a_record_that_was,
        a_list_the_lists_own_program_wrote_is_read,
        a_realm_named_in_no_shape_a_realm_has_is_refused_unasked,
    ]
    for case in cases:
        with tempfile.TemporaryDirectory() as root:
            case(Kept(sys.argv[1], sys.argv[2], Path(root)))
        print(f"ok  {case.__name__}")


if __name__ == "__main__":
    main()
