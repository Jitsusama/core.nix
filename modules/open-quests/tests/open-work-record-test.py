"""Run open-work-record over a list as open-quests lays one and a stand-in node, for checks.nix.

Each case lays a list in a folder, says what the node of each realm answers, runs the program
as its timer does, and reads the record it writes and the figures beside it.

usage: open-work-record-test.py OPEN-WORK-RECORD
"""

from __future__ import annotations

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
COUNTS = re.compile(r"OPEN WORK WITH NO LIVE OWNER: ([0-9]{1,9}) items? in ([0-9]{1,9}) quests?")
AMONG = re.compile(r"DRIVING OR ACTIVE AMONG THEM: ([0-9]{1,9}) items? in ([0-9]{1,9}) quests?")
WIDTH = 100
UNWRITTEN = "open-work-record: no record is written: "
# How a pass ends that was asked in words it doesn't take.
MISUSED = 2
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
        "title": f"The Quest {short}",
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


@dataclass(frozen=True)
class Kept:
    """A folder a list is laid in, the node standing in beside it, and the program."""

    program: str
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

    def part(self, name: str, lines: list[Json]) -> Json:
        """Lay one part of a list, and give how its index names it."""
        holds = json.dumps(lines).encode()
        (self.folder / name).write_bytes(holds)
        return {
            "name": name,
            "bytes": len(holds),
            "sha256": hashlib.sha256(holds).hexdigest(),
            "quests": len(lines),
        }

    def lists(self, quests: list[Json], left: list[Json] | None = None) -> Json:
        """Lay a list of open quests, and of those that ended lately, with its index."""
        self.folder.mkdir(exist_ok=True)
        index = {
            "version": 2,
            "at": "2026-01-06T09:10Z",
            "quests": len(quests),
            "parts": [self.part("open-quests-a-00.json", quests)],
            "left": {"parts": [self.part("open-quests-left-a-00.json", left or [])]},
        }
        (self.folder / "open-quests.json").write_text(json.dumps(index))
        return index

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
        """Run a pass, as the timer does, asking the node of each realm named."""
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
        ran = self.run(*realms)
        assert ran.returncode == 1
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
    kept.lists([quest("AAAAAA", 2), quest("BBBBBB", 1, priority="bench")])
    kept.node_says([session("ELSEWH", "ZZZZZZ")])
    record = kept.written()
    assert counted(record) == ((3, 2), (2, 1))
    assert "\nDRIVING OR ACTIVE: 2 items in 1 quest\n" in record
    assert (
        "\n  The Quest AAAAAA  [AAAAAA]\n"
        "    2 open, active, last touched Mon 5 Jan, no cell is on it\n"
        "    - Line 0 of AAAAAA.\n"
        "    - Line 1 of AAAAAA.\n"
    ) in record
    assert "\nON THE BENCH, SOMEDAY OR UNMARKED: 1 item in 1 quest\n" in record
    said = "from its list of 2026-01-06T09:10Z and what its nodes said of 1 session."
    assert said in prose(record)


def a_cell_up_to_take_a_turn_holds_its_quest(kept: Kept) -> None:
    ups = ["moving", "quiet", "needs-you", "stuck", "paused"]
    names = ["AAAAAA", "BBBBBB", "CCCCCC", "DDDDDD", "EEEEEE"]
    kept.lists([quest(name, 1) for name in names])
    kept.node_says([session(name, name, up) for name, up in zip(names, ups, strict=True)])
    record = kept.written()
    assert counted(record) == ((0, 0), (0, 0))
    assert "5 items in 5 quests are held by a live cell and are not listed." in prose(record)
    assert "[AAAAAA]" not in record


def a_cell_dormant_or_out_of_reach_holds_nothing_and_is_said(kept: Kept) -> None:
    kept.lists([quest("AAAAAA", 1), quest("BBBBBB", 1)])
    kept.node_says(
        [
            session("AAAAAA", "AAAAAA", "dormant", "laptop"),
            session("BBBBBB", "BBBBBB", "unreachable", "cloud-7"),
            session("ELSEWH", "ZZZZZZ"),
        ]
    )
    record = kept.written()
    assert counted(record) == ((2, 2), (2, 2))
    assert "last touched Mon 5 Jan, its cell AAAAAA is dormant on laptop\n" in record
    assert "last touched Mon 5 Jan, its cell BBBBBB is unreachable on cloud-7\n" in record


def a_quest_one_live_cell_of_two_is_on_is_held(kept: Kept) -> None:
    kept.lists([quest("AAAAAA", 1)])
    kept.node_says([session("AAAAAA", "AAAAAA", "dormant"), session("LANE01", "AAAAAA", "moving")])
    assert counted(kept.written()) == ((0, 0), (0, 0))


def a_quest_a_live_cell_is_kept_as_carrying_is_held_while_that_cell_lives(kept: Kept) -> None:
    kept.lists([quest("AAAAAA", 1), quest("BBBBBB", 1), quest("CCCCCC", 1)])
    kept.said(
        {
            "AAAAAA": {"as": "taken", "cell": "HOLDER", "said": "HOLDER said it carries it."},
            "BBBBBB": {"as": "taken", "cell": "ASLEEP", "said": "ASLEEP said it carries it."},
            "CCCCCC": {"as": "taken", "cell": "NOBODY"},
        }
    )
    kept.node_says([session("HOLDER", "ZZZZZZ"), session("ASLEEP", "YYYYYY", "dormant")])
    record = kept.written()
    assert counted(record) == ((2, 2), (2, 2))
    assert "[AAAAAA]" not in record
    assert "    Said of it: ASLEEP said it carries it.\n" in record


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
    assert counted(record) == ((4, 3), (4, 3))
    assert "[AAAAAA]" not in record
    assert "[BBBBBB]" in record


def a_quest_its_owner_put_down_is_listed_apart_and_not_counted(kept: Kept) -> None:
    kept.lists([quest("AAAAAA", 4), quest("BBBBBB", 1)])
    kept.said({"AAAAAA": {"as": "rests", "said": "Its owner put it down until the spring."}})
    kept.node_says([session("ELSEWH", "ZZZZZZ")])
    record = kept.written()
    assert counted(record) == ((1, 1), (1, 1))
    assert (
        "\nPUT DOWN BY ITS OWNER: 4 items in 1 quest\n\n"
        "  The Quest AAAAAA  [AAAAAA]\n"
        "    4 open, active\n"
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
        "Not counted, and not dropped: 7 items in 1 quest of quests whose documents are kept "
        "home, with no live cell: HHHHHH."
    ) in prose(record)


def an_ended_quest_s_lines_are_listed_until_someone_speaks_for_them(kept: Kept) -> None:
    left = [
        quest(name, 2, ended=True, status="concluded", moved="2026-01-04T08:00Z")
        for name in ("AAAAAA", "BBBBBB", "CCCCCC", "DDDDDD", "EEEEEE", "FFFFFF")
    ]
    left.append(quest("GGGGGG", 0, ended=True, status="concluded"))
    kept.lists([], left)
    kept.said(
        {
            "BBBBBB": {"as": "closed", "said": "Closed on his word."},
            "CCCCCC": {"as": "done"},
            "DDDDDD": {"as": "taken"},
            "EEEEEE": {"as": "rests"},
            "FFFFFF": {"as": "named", "said": "Put to two cells, neither has answered."},
        }
    )
    kept.node_says([session("ELSEWH", "ZZZZZZ")])
    record = kept.written()
    assert counted(record) == ((0, 0), (0, 0))
    assert record.split("\n")[2] == "ENDED WITH LINES LEFT AND NO OWNER: 4 items in 2 quests"
    assert (
        "\n  The Quest AAAAAA  [AAAAAA]\n"
        "    2 left, was active, ended Sun 4 Jan\n"
        "    - Line 0 of AAAAAA.\n"
        "    - Line 1 of AAAAAA.\n"
    ) in record
    assert "    Said of it: Put to two cells, neither has answered.\n" in record
    assert "\nEnded with lines left and settled: 8 items in 4 quests.\n" in record
    assert "[BBBBBB]" not in record
    assert "[GGGGGG]" not in record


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
        "STILL MARKED OPEN WITH NOBODY ON THEM AND NOTHING LEFT: 3 quests"
    )
    assert (
        "\n  The Quest AAAAAA  [AAAAAA]\n    queued, last touched Fri 2 Jan, no cell is on it\n"
        in (record)
    )
    assert "last touched Mon 5 Jan, its cell ASLEEP is dormant on laptop\n" in record
    assert "[DDDDDD]" in record
    for held in ("BBBBBB", "CCCCCC", "KIDKID", "GRANDK"):
        assert f"[{held}]" not in record, f"{held} has a live cell on it or under it"


def quests_are_listed_by_their_mark_then_the_last_touched_first(kept: Kept) -> None:
    kept.lists(
        [
            quest("SOMEDY", 1, priority="someday"),
            quest("QUEUED", 1, priority="queued"),
            quest("OLDER1", 1, priority="active", moved="2026-01-01T00:00Z"),
            quest("NEWER1", 1, priority="active", moved="2026-01-03T00:00Z"),
            quest("DRIVEN", 1, priority="driving", moved="2025-12-01T00:00Z"),
            quest("ODDONE", 1, priority="soonish"),
        ]
    )
    kept.node_says([session("ELSEWH", "ZZZZZZ")])
    record = kept.written()
    order = re.findall(r"\[([A-Z0-9]{6})\]", record)
    assert order == ["DRIVEN", "NEWER1", "OLDER1", "QUEUED", "SOMEDY", "ODDONE"]
    assert counted(record) == ((6, 6), (3, 3))
    assert "    1 open, unmarked, last touched Mon 5 Jan, no cell is on it\n" in record


def a_quest_shows_three_lines_and_counts_the_rest(kept: Kept) -> None:
    long = quest("AAAAAA", 5)
    long["documents"][0]["items"][0]["text"] = "word " * 80
    long["documents"][0]["items"][1] = {"line": 2, "withheld": "it holds a secret's shape"}
    kept.lists([long])
    kept.node_says([session("ELSEWH", "ZZZZZZ")])
    record = kept.written()
    assert "    - Line 2 of AAAAAA.\n      and 2 more\n" in record
    assert "Line 3 of AAAAAA" not in record
    assert "word word (and more)\n" in record
    assert "    - (a line withheld: it holds a secret's shape)\n" in record
    assert all(len(line) <= WIDTH for line in record.split("\n"))


def words_are_shown_without_what_steers_a_terminal_or_turns_a_line(kept: Kept) -> None:
    steered = quest("AAAAAA", 1, title="A \x1b[31mred\x1b[0m title\u202e turned\nabout")
    steered["documents"][0]["items"][0]["text"] = "Line\twith\x07a bell\u2028and a break"
    kept.lists([steered])
    kept.said({"AAAAAA": {"as": "named", "said": "said\x1b]0;x\x07 so"}})
    kept.node_says([session("ELSEWH", "ZZZZZZ")])
    record = kept.written()
    assert "  A [31mred [0m title turned about  [AAAAAA]\n" in record
    assert "    - Line with a bell and a break\n" in record
    assert "    Said of it: said ]0;x so\n" in record
    assert not re.search(r"[\x00-\x09\x0b-\x1f\x7f\u2028\u202e]", record)


def the_figures_are_written_beside_the_record_for_a_program(kept: Kept) -> None:
    kept.lists(
        [
            quest("AAAAAA", 2, priority="driving"),
            quest("BBBBBB", 3, priority="queued"),
            quest("CCCCCC", 4, priority="bench"),
            quest("DDDDDD", 5),
            quest("EEEEEE", 6),
            quest("FFFFFF"),
        ],
        [quest("GGGGGG", 1, ended=True), quest("HHHHHH", 2, ended=True)],
    )
    kept.said({"EEEEEE": {"as": "rests"}, "HHHHHH": {"as": "closed"}})
    kept.node_says([session("DDDDDD", "DDDDDD"), session("ELSEWH", "ZZZZZZ")])
    ran = kept.run()
    assert ran.stdout == (
        "9 items in 3 quests with no live owner, 5 items in 1 quest held, "
        "1 item in 1 quest left by quests that ended, 1 quests quiet, of 2 sessions\n"
    )
    figures = json.loads(kept.figures.read_text())
    assert re.fullmatch(r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ", figures.pop("at"))
    assert figures.pop("open_work_no_live_owner").pop("means")
    assert json.loads(kept.figures.read_text())["open_work_no_live_owner"] | {"means": ""} == {
        "count": 9,
        "quests": 3,
        "target": 0,
        "driving_or_active": 2,
        "queued": 3,
        "bench_or_someday": 4,
        "means": "",
    }
    assert figures == {
        "held": {"items": 5, "quests": 1},
        "apart": {"put down": {"items": 6, "quests": 1}, "kept home": {"items": 0, "quests": 0}},
        "ended_with_lines_left": {
            "no_owner": {"items": 1, "quests": 1},
            "settled": {"items": 2, "quests": 1},
        },
        "marked_open_with_nobody_and_nothing_left": 1,
        "sessions": 2,
    }


def every_realm_named_is_asked_and_their_cells_taken_together(kept: Kept) -> None:
    kept.lists([quest("AAAAAA", 1), quest("BBBBBB", 1)])
    kept.node_says([session("AAAAAA", "AAAAAA")], "home")
    kept.node_says([session("BBBBBB", "BBBBBB")], "away")
    assert counted(kept.written("home", "away")) == ((0, 0), (0, 0))
    asked = (kept.root / "asked").read_text().split("\n")
    assert asked[:2] == [
        "--realm home cells --all --output json",
        "--realm away cells --all --output json",
    ]


def a_node_that_cant_be_asked_or_lists_no_session_writes_nothing(kept: Kept) -> None:
    kept.lists([quest("AAAAAA", 1)])
    kept.node_says([session("AAAAAA", "AAAAAA")])
    before = kept.written()
    kept.figures.unlink()
    kept.node_says([session("BBBBBB", "BBBBBB")], "away")
    (kept.root / "down-away").touch()
    kept.refused(
        "away's node couldn't say its cells: the node of away is not there", "home", "away"
    )
    (kept.root / "down-away").unlink()
    kept.node_says([{"kind": "cell", "type": "machine", "name": "desk"}], "away")
    kept.refused("away's node lists no session, so who is live can't be told", "home", "away")
    (kept.root / "node").unlink()
    kept.refused("home's node couldn't be asked: ")
    assert kept.record.read_text() == before


def what_a_node_says_in_no_shape_a_session_has_is_left_out(kept: Kept) -> None:
    kept.lists([quest("AAAAAA", 1), quest("BBBBBB", 1)])
    kept.node_says([session("BBBBBB", "BBBBBB")])
    odd = [
        "not json at all",
        json.dumps([1, 2]),
        json.dumps(session("lower!", "AAAAAA")),
        json.dumps(session("AAAAAA", "AAAAAA", machine="a machine")),
        json.dumps({**session("AAAAAA", "AAAAAA"), "type": "machine"}),
        json.dumps({**session("AAAAAA", "AAAAAA"), "standing": 7}),
    ]
    with (kept.root / "cells-home").open("a") as said:
        said.write("\n".join(odd) + "\n")
    record = kept.written()
    assert counted(record) == ((1, 1), (1, 1))
    assert "what its nodes said of 1 session." in prose(record)


def a_list_caught_half_laid_is_refused(kept: Kept) -> None:
    kept.node_says([session("ELSEWH", "ZZZZZZ")])
    kept.lists([quest("AAAAAA", 1)])
    part = kept.folder / "open-quests-a-00.json"
    part.write_text(part.read_text() + " ")
    kept.refused("open-quests-a-00.json is not the part the list's index names")
    index = kept.lists([quest("AAAAAA", 1)])
    index["parts"][0]["quests"] = 2
    (kept.folder / "open-quests.json").write_text(json.dumps(index))
    kept.refused("open-quests-a-00.json holds other than the quests the list's index counts")
    index = kept.lists([quest("AAAAAA", 1)])
    index["parts"][0]["name"] = "../elsewhere.json"
    (kept.folder / "open-quests.json").write_text(json.dumps(index))
    kept.refused("the list's index names '../elsewhere.json', which is no part's name")
    (kept.folder / "open-quests.json").write_text("{")
    kept.refused("open-quests.json holds no JSON: ")
    (kept.folder / "open-quests.json").unlink()
    kept.refused("open-quests.json can't be read: ")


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


def words_that_cant_be_read_are_said_and_the_record_written_without_them(kept: Kept) -> None:
    kept.lists([quest("AAAAAA", 1)])
    kept.node_says([session("ELSEWH", "ZZZZZZ")])
    assert "said of quests" not in kept.written(), "words nobody kept yet are nothing to say"
    kept.words.write_text("{")
    record = kept.written()
    assert "What was said of quests couldn't be read, so none of it is here:" in prose(record)
    assert counted(record) == ((1, 1), (1, 1))
    kept.words.write_text(json.dumps([1]))
    assert "What was said of quests is in no shape this reads" in prose(kept.written())
    kept.said({"AAAAAA": {"as": "rests"}, "BBBBBB": "mine", "CCCCCC": {"as": 4}})
    (kept.root / "elsewhere").write_text(json.dumps({"quests": {}}))
    record = kept.written()
    assert "2 words said of quests left out, in no shape this reads." in prose(record)
    assert counted(record) == ((0, 0), (0, 0))
    kept.words.unlink()
    kept.words.symlink_to(kept.root / "elsewhere")
    assert "What was said of quests couldn't be read" in prose(kept.written())


def a_link_laid_where_the_record_goes_is_replaced_and_never_written_through(kept: Kept) -> None:
    kept.lists([quest("AAAAAA", 1)])
    kept.node_says([session("ELSEWH", "ZZZZZZ")])
    elsewhere = kept.root / "elsewhere"
    elsewhere.write_text("as it was")
    kept.record.symlink_to(elsewhere)
    kept.written()
    assert not kept.record.is_symlink()
    assert elsewhere.read_text() == "as it was"
    assert sorted(laid.name for laid in kept.folder.iterdir()) == [
        "open-quests-a-00.json",
        "open-quests-left-a-00.json",
        "open-quests.json",
        "open-work-counts.json",
        "open-work.txt",
    ]


def a_realm_named_in_no_shape_a_realm_has_is_refused_unasked(kept: Kept) -> None:
    kept.lists([quest("AAAAAA", 1)])
    kept.node_says([session("ELSEWH", "ZZZZZZ")])
    ran = kept.run("home", "--socket=/elsewhere")
    assert ran.returncode == MISUSED
    assert not kept.record.exists()
    assert not (kept.root / "asked").exists()


def main() -> None:
    """Run every case against the program named, each over a folder of its own."""
    cases = [
        a_quest_no_cell_is_on_is_listed_with_what_it_leaves_open,
        a_cell_up_to_take_a_turn_holds_its_quest,
        a_cell_dormant_or_out_of_reach_holds_nothing_and_is_said,
        a_quest_one_live_cell_of_two_is_on_is_held,
        a_quest_a_live_cell_is_kept_as_carrying_is_held_while_that_cell_lives,
        a_quest_kept_as_carried_by_several_cells_is_held_while_every_one_lives,
        a_quest_its_owner_put_down_is_listed_apart_and_not_counted,
        a_quest_whose_documents_stay_home_is_counted_by_its_id_alone,
        an_ended_quest_s_lines_are_listed_until_someone_speaks_for_them,
        a_quest_marked_open_with_nothing_left_and_nobody_near_is_listed,
        quests_are_listed_by_their_mark_then_the_last_touched_first,
        a_quest_shows_three_lines_and_counts_the_rest,
        words_are_shown_without_what_steers_a_terminal_or_turns_a_line,
        the_figures_are_written_beside_the_record_for_a_program,
        every_realm_named_is_asked_and_their_cells_taken_together,
        a_node_that_cant_be_asked_or_lists_no_session_writes_nothing,
        what_a_node_says_in_no_shape_a_session_has_is_left_out,
        a_list_caught_half_laid_is_refused,
        a_part_that_is_a_link_or_no_plain_file_is_not_read,
        words_that_cant_be_read_are_said_and_the_record_written_without_them,
        a_link_laid_where_the_record_goes_is_replaced_and_never_written_through,
        a_realm_named_in_no_shape_a_realm_has_is_refused_unasked,
    ]
    for case in cases:
        with tempfile.TemporaryDirectory() as root:
            case(Kept(sys.argv[1], Path(root)))
        print(f"ok  {case.__name__}")


if __name__ == "__main__":
    main()
