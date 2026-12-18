"""Run open-quests over quests as the harness keeps them, for checks.nix.

Each case builds a folder of quests, a README and documents each, runs the program as its
timer does, and reads the index and the parts it wrote.

Long because its check runs it as one file against the one program, and every case shares
the same few helpers that lay quests down and read what a pass wrote.

usage: open-quests-test.py OPEN-QUESTS FAKETIME
"""

from __future__ import annotations

import calendar
import fcntl
import hashlib
import json
import os
import stat
import subprocess
import sys
import tempfile
import time
from dataclasses import dataclass
from pathlib import Path
from typing import Any

Json = dict[str, Any]

# How large a part may be, and how long a line's words may run before they are cut.
PART = 200 * 1024
MOST = 600
# How far past a line's cut its words are weighed.
WEIGHED = 1024
# How large a document may be and how many lines one may leave open, to be read at all.
MOST_READ = 4 * 1024 * 1024
MOST_BOXES = 5000
# The parts a pass lays of what the quests that ended lately left, and the seconds of an hour.
MOST_LEFT_PARTS = 10
HOUR = 60 * 60
DAY = 24 * HOUR
# The documents the costly case turns away: one of too many boxes, one of too many fences.
UNCOUNTED = 2
# The lines of the costly case that hold little but places a value may be given, and the
# plans of them: a name sought afresh in what stands before each place took a minute a plan.
GIVEN_LINES = 2400
GIVEN_PLANS = 5
# The places a line may give a value at before the one that gives a secret.
PLACES = 200
# The places before a secret that each hold a secret's name and a value under eight: few
# enough that the line stays short of where one is cut.
VALUED_PLACES = 30
# The lines of the costly case that hold little but flags under a secret's name, each with a
# value under eight, and the plans of them, each under what a document may be: the line's
# spaces counted afresh at each flag took thirty times as long.
FLAG_LINES = 2000
FLAG_PLANS = 2
# The seconds a pass may take here, under the five minutes the timer gives one, and how far
# into it the costly case's passes read afresh: short of that, so a pass that reads on
# stops itself and says what it left. The case holds what its documents cost in seconds
# of the machine's time, which a full machine stretches on the clock and little in the
# count: three times the minute they cost a machine to itself, where a pass under its
# timer reads afresh for two. A machine half as fast still passes, and documents grown
# threefold as dear do not.
LONGEST = 270
READS_HERE = LONGEST - 30
MOST_COST = 180
# How a README names a session that sits on its quest.
SITTING = "\n  - id: one\n    status: parked"
# Each word a token is told by, where it opens one.
OPENERS = ["sk", "rk", "gh" + "p", "gho", "ghs", "ghu", "ghr", "github" + "_pat", "glpat"]
OPENERS += ["shpat", "shpss", "shpca", "shppa", "xapp", *[f"xox{of}" for of in "abeprs"]]
OPENERS += ["ops", "npm", "hf", "tskey", "dop" + "_v1"]
# The mode of a file the account alone reads.
ALONE = 0o600
OPEN = "QEST-20261201-OPENED"
ENDED = "QEST-20261202-ENDED0"
HOME = "QEST-20261203-ATHOME"
# Words of the dearest kind to weigh: a word in a colour, over places a value may be given.
DEAR = "\x1b[1m" + ("a" * 64 + "=" * 32) * 16 + "\x1b[0m"
# What a pass that laid its list and couldn't keep what it read says last.
FAILED = "its list is laid, and it is failed for what it couldn't keep"


@dataclass(frozen=True)
class Kept:
    """A folder of quests, the folder a pass writes into, and the program that writes it."""

    program: str
    root: Path
    # The command that runs another under a clock set to another time.
    faketime: str = ""

    @property
    def quests(self) -> Path:
        """Give the folder the quests are kept in."""
        return self.root / "quests"

    @property
    def into(self) -> Path:
        """Give the folder a pass writes into."""
        return self.root / "into"

    def quest(self, name: str, readme: str, **documents: str) -> Path:
        """Keep a quest: its README, and each document under the folder its name opens with."""
        folder = self.quests / name
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "README.md").write_text(readme)
        for path, text in documents.items():
            kind, _, file = path.partition("__")
            (folder / kind).mkdir(exist_ok=True)
            (folder / kind / f"{file}.md").write_text(text)
        return folder

    def run(
        self, *more: str, as_one: bool = False, through: tuple[str, ...] = ()
    ) -> subprocess.CompletedProcess[str]:
        """Run a pass, as the timer does: all it says as one, as a unit's log holds it, or not.

        Through a shell's line, it is run as that line starts it.
        """
        asked = [self.program, "write", "--quests", str(self.quests), "--into", str(self.into)]
        # A pass that does not end is a failure here, as it is under the timer.
        return subprocess.run(
            [*through, *asked, *more],
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT if as_one else subprocess.PIPE,
            text=True,
            check=False,
            timeout=LONGEST,
        )

    def index(self) -> Json:
        """Read the index a pass wrote."""
        index: Json = json.loads((self.into / "open-quests.json").read_text())
        return index

    def listed(self) -> dict[str, Json]:
        """Read every quest the parts hold, by its id, each part checked against the index."""
        found: dict[str, Json] = {}
        for part in self.index()["parts"]:
            holds = (self.into / part["name"]).read_bytes()
            assert len(holds) == part["bytes"] < PART
            assert hashlib.sha256(holds).hexdigest() == part["sha256"]
            quests = json.loads(holds)
            assert len(quests) == part["quests"]
            found.update({quest["id"]: quest for quest in quests})
        return found

    def left(self) -> dict[str, Json]:
        """Read every quest that ended lately, in the order laid, each part checked as above."""
        found: dict[str, Json] = {}
        for part in self.index()["left"]["parts"]:
            holds = (self.into / part["name"]).read_bytes()
            assert len(holds) == part["bytes"] < PART
            assert hashlib.sha256(holds).hexdigest() == part["sha256"]
            quests = json.loads(holds)
            assert len(quests) == part["quests"]
            found.update({quest["id"]: quest for quest in quests})
        return found


def readme(name: str, title: str, *body: str, **fields: str) -> str:
    """Write a quest's README, as the harness lays one out."""
    front = {"id": name, "kind": "quest", "parent": "null", "status": "active"} | fields
    head = [f"{field}: {value}" for field, value in front.items()]
    return "\n".join(["---", *head, "---", f"# {title}", "", *body, ""])


def plan(stage: str, *body: str) -> str:
    """Write a plan at a stage."""
    return "\n".join(["---", "kind: plan", f"stage: {stage}", "---", "# A Plan", "", *body, ""])


def briefly(lines: list[str]) -> list[str]:
    """Give lines for a failure to name, each word cut to its first six characters.

    A line here holds the shape of a token, joined as the source never holds it, and a
    failure's words go into a build's log: a word cut short still tells which line it was.
    """
    return [" ".join(word[:6] for word in line.split()) for line in lines]


def an_open_quests_unticked_lines_are_listed(kept: Kept) -> None:
    kept.quest(
        OPEN,
        readme(
            OPEN, "A Hypha Left Open", "## Next", "", "- [ ] Say who carries it", priority="driving"
        ),
        plans__PLAN_1=plan(
            "build",
            "## Work",
            "",
            "- [x] 1. Done already",
            "- [ ] 2. Lay the timer",
            "  at the next switch",
            "- [ ] 3. Tell its keeper",
            "",
            "## Later, Maybe!",
            "",
            "  - [ ] an idea, indented",
        ),
    )
    assert kept.run().returncode == 0
    quest = kept.listed()[OPEN]
    assert (quest["title"], quest["status"], quest["priority"]) == (
        "A Hypha Left Open",
        "active",
        "driving",
    )
    said, planned = quest["documents"]
    assert quest["open"] == len(said["items"]) + len(planned["items"])
    assert said == {
        "name": "README.md",
        "stage": "readme",
        "items": [{"line": 12, "heading": "Next", "text": "Say who carries it"}],
    }
    assert (planned["name"], planned["stage"]) == ("plans/PLAN_1.md", "build")
    assert planned["items"] == [
        {"line": 10, "heading": "Work", "text": "2. Lay the timer at the next switch"},
        {"line": 12, "heading": "Work", "text": "3. Tell its keeper"},
        {"line": 16, "heading": "Later Maybe", "text": "an idea, indented"},
    ]


def a_quest_with_nothing_open_is_listed_with_none(kept: Kept) -> None:
    kept.quest(
        OPEN, readme(OPEN, "All Ticked", "- [x] Done"), plans__PLAN_1=plan("build", "- [x] 1. Done")
    )
    assert kept.run().returncode == 0
    quest = kept.listed()[OPEN]
    assert (quest["open"], quest["documents"]) == (0, [])
    assert kept.index()["with_open_lines"] == 0


def an_ended_quest_is_named_by_its_id_alone(kept: Kept) -> None:
    retired = "QEST-20261204-RETIRE"
    kept.quest(OPEN, readme(OPEN, "Still Open"))
    over = kept.quest(ENDED, readme(ENDED, "Over", "- [ ] Never done", status="concluded"))
    dropped = kept.quest(retired, readme(retired, "Dropped", status="retired"))
    # Both ended a day past the three weeks what a quest left goes out for.
    ago = time.time() - 22 * 24 * HOUR
    for folder in (over, dropped):
        os.utime(folder / "README.md", (ago, ago))
    (kept.quests / "not-a-quest").mkdir()
    assert kept.run().returncode == 0
    assert list(kept.listed()) == [OPEN]
    index = kept.index()
    assert (index["quests"], index["ended"], index["left"]["quests"]) == (1, 2, 0)
    ended = (kept.into / index["ended_list"]["name"]).read_bytes()
    assert hashlib.sha256(ended).hexdigest() == index["ended_list"]["sha256"]
    assert json.loads(ended) == [ENDED, retired]
    written = b"".join(path.read_bytes() for path in kept.into.iterdir())
    assert [word for word in (b"Over", b"Never done", b"Dropped") if word in written] == []


def a_quest_that_ended_lately_says_what_it_left(kept: Kept) -> None:
    now = time.time()
    retired, long_ago = "QEST-20261204-RETIRE", "QEST-20261101-LONGAG"
    kept.quest(OPEN, readme(OPEN, "Still Open", "- [ ] 1. Its own"))
    over = kept.quest(
        ENDED,
        readme(ENDED, "Over", "- [ ] Told what changed", status="concluded", priority="driving"),
        plans__PLAN_1=plan("concluded", "- [x] 1. Merged", "- [ ] 2. Roaming", "- [ ] 3. Shown"),
        research__RSCH_1=plan("draft", "- [ ] password: hunter2hunter2"),
    )
    dropped = kept.quest(retired, readme(retired, "Dropped", "- [x] All of it", status="retired"))
    home = kept.quest(
        HOME, readme(HOME, "Private", "- [ ] 1. A line", status="concluded", documents="home")
    )
    old = kept.quest(
        long_ago, readme(long_ago, "Long Over", "- [ ] Never done", status="concluded")
    )
    # A quest ended when its README was last written: an hour, two and three hours ago, and
    # a day past the three weeks what one left goes out for.
    for folder, ago in ((over, 1), (dropped, 2), (home, 3), (old, 22 * 24)):
        os.utime(folder / "README.md", (now - ago * HOUR, now - ago * HOUR))
    # A note laid beside an ended quest since is no work on it, and moves it nowhere.
    (over / "attachments" / "journey").mkdir(parents=True)
    (over / "attachments" / "journey" / "today.md").write_text("Read again today.")
    (over / "JOURNEY.md").write_text("Read again today.")
    ran = kept.run()
    assert ran.returncode == 0
    said = (
        "3 hyphae ended in the last 21 days, 2 of them leaving 5 lines unticked; "
        "1 kept home, 1 lines withheld, 0 documents unread\n"
    )
    assert ran.stdout.endswith(said), ran.stdout
    index = kept.index()
    # Every one of them is named as ended, and none is listed as open.
    assert (index["quests"], index["ended"], list(kept.listed())) == (1, 4, [OPEN])
    ended = json.loads((kept.into / index["ended_list"]["name"]).read_bytes())
    assert ended == sorted([ENDED, HOME, retired, long_ago])
    counts = {name: count for name, count in index["left"].items() if name != "parts"}
    assert counts == {
        "days": 21,
        "quests": 3,
        "more": 0,
        "with_open_lines": 2,
        "open_lines": 5,
        "unread_documents": 0,
        "kept_home": 1,
        "withheld": 1,
    }
    # The last to end goes first, and one that ended longer ago than that goes by its id alone.
    left = kept.left()
    assert list(left) == [ENDED, retired, HOME]
    quest = left[ENDED]
    stamp = time.strftime("%Y-%m-%dT%H:%MZ", time.gmtime(now - HOUR))
    assert (quest["ended"], quest["status"], quest["priority"]) == (True, "concluded", "driving")
    assert (quest["title"], quest["moved"], quest["open"]) == ("Over", stamp, 4)
    # Its sessions are no part of it, and an ended document's lines are listed, not counted.
    assert "seats" not in quest
    assert "left_at_an_end" not in quest
    listed = {document["name"]: document for document in quest["documents"]}
    assert list(listed) == ["README.md", "plans/PLAN_1.md", "research/RSCH_1.md"]
    assert listed["plans/PLAN_1.md"]["stage"] == "concluded"
    assert [item["text"] for item in listed["plans/PLAN_1.md"]["items"]] == [
        "2. Roaming",
        "3. Shown",
    ]
    # What is withheld of an open quest is withheld of an ended one.
    assert "text" not in listed["research/RSCH_1.md"]["items"][0]
    assert left[retired]["open"] == 0
    assert left[retired]["documents"] == []
    assert left[HOME] == {
        "id": HOME,
        "ended": True,
        "kind": "quest",
        "status": "concluded",
        "parent": "null",
        "moved": time.strftime("%Y-%m-%dT%H:%MZ", time.gmtime(now - 3 * HOUR)),
        "open": 1,
        "home": True,
    }
    written = b"".join(path.read_bytes() for path in kept.into.iterdir())
    assert b"hunter2" not in written
    assert b"Private" not in written
    assert b"Never done" not in written


def every_quest_that_ended_lately_goes_out_however_many(kept: Kept) -> None:
    ago = time.time() - HOUR
    # Several hundred that ended in one minute, as when every README is stamped at once:
    # all of them go, and their ids say the order they go in.
    names = [f"QEST-20261206-{at:06d}" for at in range(450)]
    for name in names:
        # The one that goes last has a plan, read as the first's would be.
        plans = {"plans__PLAN_1": plan("build", "- [ ] 1. Last of all")} if name == names[0] else {}
        said = readme(name, "One of Many Over", "- [ ] Left", status="retired")
        os.utime(kept.quest(name, said, **plans) / "README.md", (ago, ago))
    ran = kept.run()
    assert ran.returncode == 0
    assert "more ended in them" not in ran.stdout, ran.stdout
    index = kept.index()
    counted = (index["ended"], index["left"]["quests"], index["left"]["more"])
    assert counted == (len(names), len(names), 0)
    assert index["left"]["open_lines"] == len(names) + 1
    assert list(kept.left()) == names[::-1]


def what_ended_quests_left_goes_in_no_more_parts_than_a_pass_lays(kept: Kept) -> None:
    ago = time.time() - HOUR
    lines = [f"- [ ] {at}. " + "a line of some length " * 22 for at in range(420)]
    names = [f"QEST-20261207-{at:06d}" for at in range(MOST_LEFT_PARTS + 2)]
    for name in names:
        folder = kept.quest(name, readme(name, "Much Left", *lines, status="concluded"))
        os.utime(folder / "README.md", (ago, ago))
    # The last of them by its id ended an hour before the rest.
    os.utime(kept.quests / names[-1] / "README.md", (ago - HOUR, ago - HOUR))
    ran = kept.run()
    assert ran.returncode == 0
    assert ran.stdout.endswith("; 2 more ended in them than a pass lists\n"), ran.stdout
    left = kept.index()["left"]
    assert (left["quests"], left["more"], len(left["parts"])) == (
        MOST_LEFT_PARTS,
        2,
        MOST_LEFT_PARTS,
    )
    # Each fills a part, and those past the parts a pass lays are the first to have ended:
    # the one that ended before the rest, then of one minute's the first by its id.
    assert list(kept.left()) == names[-2:0:-1]


def minute(at: float) -> str:
    return time.strftime("%Y-%m-%dT%H:%MZ", time.gmtime(at))


def day_of(at: float) -> str:
    return time.strftime("%Y-%m-%d", time.gmtime(at))


def ended_at(kept: Kept, name: str, at: float, *left: str, **fields: str) -> Path:
    """Lay a quest that ended with a line left, or those given, its README written at a time."""
    body = left or ("- [ ] Left",)
    folder = kept.quest(name, readme(name, "Over", *body, status="concluded", **fields))
    os.utime(folder / "README.md", (at, at))
    return folder


def clock_off(kept: Kept, by: str) -> tuple[str, ...]:
    """Give what a pass runs through to read a clock off by so much, and files as they are."""
    return ("env", "NO_FAKE_STAT=1", "DONT_FAKE_MONOTONIC=1", kept.faketime, "-f", by)


def left_after(kept: Kept, *more: str) -> dict[str, Json]:
    ran = kept.run(*more)
    assert ran.returncode == 0, ran.stderr
    return kept.left()


def ends_after(kept: Kept, record: Path, *, told: bool = False) -> dict[str, Json]:
    """Run a pass and give what it kept of each ended quest's end, by the quest's id.

    It says that it let an end go with its README as it was only where that is looked for.
    """
    ran = kept.run("--seen", str(record))
    assert (ran.returncode, "since told" in ran.stderr) == (0, told), ran.stderr
    ends = json.loads(record.read_text())["ended"]
    return {Path(folder).name: end for folder, end in ends.items()}


def a_quest_ended_when_a_pass_first_found_it_ended(kept: Kept) -> None:
    record = kept.root / "state" / "seen.json"
    seen = ["--seen", str(record)]
    now = time.time()
    long_ago, ahead = "QEST-20261101-LONGAG", "QEST-20261205-AHEAD0"
    # One ended a day past the three weeks, one an hour ago, and one is dated ten days ahead.
    old = ended_at(kept, long_ago, now - 22 * DAY)
    late = ended_at(kept, ENDED, now - HOUR)
    ended_at(kept, ahead, now + 10 * DAY)
    left = left_after(kept, *seen)
    # One dated ahead of the clock ended when the system last changed its file, which is
    # kept as any end is.
    assert list(left) == [ahead, ENDED]
    changed = (kept.quests / ahead / "README.md").lstat().st_ctime
    found = left[ahead]["moved"]
    assert (found, left[ENDED]["moved"]) == (minute(changed), minute(now - HOUR))
    ends = json.loads(record.read_text())["ended"]
    assert sorted(ends) == sorted(str(kept.quests / name) for name in (long_ago, ENDED, ahead))
    assert ends[str(kept.quests / ahead)]["at"] == changed
    # A README written again with no word changed, as a copy laid again is, ends no quest
    # again, and moves none back into the weeks what one left goes out for.
    for folder in (old, late):
        os.utime(folder / "README.md")
    left = left_after(kept, *seen)
    assert list(left) == [ahead, ENDED]
    assert left[ENDED]["moved"] == minute(now - HOUR)
    # Nor does it where a pass had no time to read the README again, or where another
    # program kept the last pass's record.
    os.utime(old / "README.md")
    assert kept.run(*seen, "--reads-for", "0").returncode == 0
    assert kept.index()["unread"] == [long_ago]
    assert list(left_after(kept, *seen)) == [ahead, ENDED]
    record.write_text(json.dumps(json.loads(record.read_text()) | {"program": "another"}))
    os.utime(old / "README.md")
    left = left_after(kept, *seen)
    assert list(left) == [ahead, ENDED]
    assert (left[ahead]["moved"], left[ENDED]["moved"]) == (found, minute(now - HOUR))
    # A pass with nothing kept has only the file to go by.
    assert sorted(left_after(kept)) == sorted([long_ago, ENDED, ahead])


def a_quest_that_ended_again_ended_the_second_time(kept: Kept) -> None:
    record = kept.root / "state" / "seen.json"
    seen = ["--seen", str(record)]
    now = time.time()
    long_ago, near, ahead = "QEST-20261101-LONGAG", "QEST-20261105-NEAR00", "QEST-20261206-AHEAD1"
    swept, since, today = "QEST-20261102-SWEPT0", "QEST-20261103-SINCE0", "QEST-20261104-TODAY0"
    ended_at(kept, long_ago, now - 22 * DAY)
    ended_at(kept, ENDED, now - HOUR)
    assert list(left_after(kept, *seen)) == [ENDED]
    # A quest opened again and ended again ended the second time: one a pass saw open, and
    # one no pass did, whose README names a later day than it did, as the harness stamps
    # it, and leaves a line it didn't.
    kept.quest(ENDED, readme(ENDED, "Open Again"))
    assert kept.run(*seen).returncode == 0
    assert list(kept.listed()) == [ENDED]
    ended_at(kept, ENDED, now - HOUR / 2)
    again = ("- [ ] Left", "- [ ] Left the second time")
    ended_at(kept, long_ago, now - HOUR / 4 * 3, *again, updated=day_of(now))
    # Where no pass kept when a quest ended, or saw it open, the day its README names bounds
    # its end, to that day's last hour anywhere: a file dated ahead ends by it too.
    ended_at(kept, swept, now, updated=day_of(now - 30 * DAY))
    ended_at(kept, ahead, now + 10 * DAY, updated=day_of(now - 30 * DAY))
    ended_at(kept, near, now, updated=day_of(now - 5 * DAY))
    kept.quest(since, readme(since, "Open Under an Old Day", updated=day_of(now - 30 * DAY)))
    left = left_after(kept, *seen)
    assert list(left) == [ENDED, long_ago, near]
    assert left[ENDED]["moved"] == minute(now - HOUR / 2)
    assert left[long_ago]["moved"] == minute(now - HOUR / 4 * 3)
    over = calendar.timegm(time.strptime(day_of(now - 5 * DAY), "%Y-%m-%d")) + 36 * HOUR
    assert left[near]["moved"] == minute(over)
    # One the last pass saw open ended since, whatever day it names, and one that names
    # today ended when its README was written.
    ended_at(kept, since, now - HOUR, updated=day_of(now - 30 * DAY))
    ended_at(kept, today, now - 2 * HOUR, updated=day_of(now))
    left = left_after(kept, *seen)
    assert list(left) == [ENDED, long_ago, since, today, near]
    assert left[since]["moved"] == minute(now - HOUR)
    assert left[today]["moved"] == minute(now - 2 * HOUR)
    # What a record holds of an end that is no time and day costs a pass nothing, and is
    # read as nothing kept: a time past any, and a bare time as the program before kept,
    # days before the README it stands for was written. It lets go of an end kept for a
    # name no folder can have, and of one whose folder is gone.
    damaged = json.loads(record.read_text())
    unsound = {"at": 10**400, "day": day_of(now - 30 * DAY)}
    sound = {"at": now, "day": ""}
    bare = now - 5 * DAY
    damaged["ended"] |= {str(kept.quests / swept): unsound, str(kept.quests / ENDED): bare}
    damaged["ended"] |= {"no\x00name": sound, str(kept.quests / "QEST-20261107-GONE00"): sound}
    # An end kept as a time and a day, with no word of what the README said, stands under
    # that day and under no other.
    earlier = {"at": now - 3 * HOUR, "day": day_of(now - 30 * DAY)}
    other = {"at": now - 10 * DAY, "day": day_of(now - 10 * DAY)}
    damaged["ended"] |= {str(kept.quests / since): earlier, str(kept.quests / today): other}
    # One kept with a word of it and none of the README's times, as the program before
    # this one kept, is let go under its own day too: its word is no mark of this one's.
    marked = {"day": day_of(now - 5 * DAY), "said": "another's mark", "seen": now - DAY}
    damaged["ended"][str(kept.quests / near)] = {"at": now - 20 * DAY} | marked
    # Nor does a time for the last pass that is none: no pass is behind it.
    damaged["at"] = "soon"
    record.write_text(json.dumps(damaged))
    left = left_after(kept, *seen)
    assert list(left) == [ENDED, long_ago, today, since, near]
    assert left[ENDED]["moved"] == minute(now - HOUR / 2)
    assert (left[since]["moved"], left[near]["moved"]) == (minute(now - 3 * HOUR), minute(over))
    names = [Path(folder).name for folder in json.loads(record.read_text())["ended"]]
    assert sorted(names) == sorted([ENDED, long_ago, since, today, near, swept, ahead])


def an_end_let_go_is_bounded_by_the_day_its_readme_names(kept: Kept) -> None:
    seen = ["--seen", str(kept.root / "state" / "seen.json")]
    now = time.time()
    back, ahead, near = "QEST-20261108-BACK00", "QEST-20261109-AHEAD2", "QEST-20261110-NEAR01"
    unsaid = "QEST-20261111-UNSAID"
    for name in (back, ahead, near):
        ended_at(kept, name, now - 2 * HOUR, updated=day_of(now - DAY))
    # One whose README names no status is listed as open, as any the harness can't place is.
    front = ["---", f"id: {unsaid}", "kind: quest", f"updated: {day_of(now - 30 * DAY)}", "---"]
    kept.quest(unsaid, "\n".join([*front, "# No Status", "", "- [ ] Left", ""]))
    assert sorted(left_after(kept, *seen)) == sorted([back, ahead, near])
    assert list(kept.listed()) == [unsaid]
    # An older copy laid back names an earlier day, with the words it had or with others,
    # and one is dated ahead of the clock besides: each ended by the day it names, however
    # lately a pass kept its end.
    ended_at(kept, back, now, updated=day_of(now - 30 * DAY))
    ended_at(kept, ahead, now + 10 * DAY, "- [ ] Left then", updated=day_of(now - 30 * DAY))
    ended_at(kept, near, now, "- [ ] Left then", updated=day_of(now - 5 * DAY))
    # And one the last pass saw open, with no status, ended since under the day it named,
    # in a file dated ahead: it ended when the system last changed that file.
    ended_at(kept, unsaid, now + 10 * DAY, updated=day_of(now - 30 * DAY))
    left = left_after(kept, *seen)
    assert list(left) == [unsaid, near]
    assert left[unsaid]["moved"] == minute((kept.quests / unsaid / "README.md").lstat().st_ctime)
    over = calendar.timegm(time.strptime(day_of(now - 5 * DAY), "%Y-%m-%d")) + 36 * HOUR
    assert left[near]["moved"] == minute(over)
    # Each was read, and is named as ended.
    index = kept.index()
    ended = json.loads((kept.into / index["ended_list"]["name"]).read_bytes())
    assert (ended, index["unread"]) == (sorted([back, ahead, near, unsaid]), [])
    # The pass after, which saw it open no more, holds each where it was put.
    assert left_after(kept, *seen) == left


def a_quest_sat_on_or_noted_in_ended_no_second_time(kept: Kept) -> None:
    seen = ["--seen", str(kept.root / "state" / "seen.json")]
    now = time.time()
    sat, noted, worked = "QEST-20261112-SATON0", "QEST-20261113-NOTED0", "QEST-20261114-WORKED"
    ticked, undated, moved = "QEST-20261115-TICKED", "QEST-20261116-UNDATE", "QEST-20261117-MOVED0"
    stray, retired = "QEST-20261109-STRAY0", "QEST-20261110-RETIRD"
    retitled, moded = "QEST-20261111-RETITL", "QEST-20261118-MODED0"
    names = [stray, retired, retitled, sat, noted, worked, ticked, undated, moved, moded]
    # Each ended a day ago, under that day, four of them with a plan, and one of those
    # with a file beside it that goes by no document's name.
    for name in names:
        ended_at(kept, name, now - DAY, updated=day_of(now - DAY))
    with_plan = (sat, worked, stray, moded)
    plans = {name: kept.quests / name / "plans" / "PLAN_1.md" for name in with_plan}
    for planned in plans.values():
        planned.parent.mkdir()
        planned.write_text(plan("build", "- [ ] 1. Left in a plan"))
    (plans[stray].parent / "a plan.md").write_text(plan("build", "- [ ] 1. Not listed"))
    assert list(left_after(kept, *seen)) == names[::-1]
    # A session that sits down on an ended quest at home, or leaves it, has the harness
    # write its README under that day: who sits on it and the day, and no other word. One
    # that writes in its Journey lays a note beside it too. Neither ended it again, nor
    # did putting it under another quest, nor a README laid again with no day.
    ended_at(kept, sat, now - HOUR, updated=day_of(now), sessions=SITTING)
    ended_at(kept, stray, now - HOUR, updated=day_of(now), sessions=SITTING)
    ended_at(kept, noted, now - HOUR, updated=day_of(now))
    (kept.quests / noted / "attachments" / "journey").mkdir(parents=True)
    (kept.quests / noted / "attachments" / "journey" / "today.md").write_text("Read again.")
    ended_at(kept, moved, now - HOUR, updated=day_of(now), parent="QEST-20261101-ABOVE0", rank="3")
    ended_at(kept, undated, now - HOUR)
    # One whose plan was written since, though to the very size and date it had, one
    # whose plan was given another mode and no other word, and one whose README leaves
    # another line, under no day at that, ended anew as far as a pass can say. So did
    # one that ended another way, and one under another title.
    ended_at(kept, worked, now - HOUR, updated=day_of(now))
    dated = plans[worked].lstat()
    plans[worked].write_text(plan("build", "- [ ] 1. Left in a PLAN"))
    os.utime(plans[worked], ns=(dated.st_atime_ns, dated.st_mtime_ns))
    assert plans[worked].lstat().st_size == dated.st_size
    ended_at(kept, moded, now - HOUR, updated=day_of(now), sessions=SITTING)
    plans[moded].chmod(0o640)
    ended_at(kept, ticked, now - HOUR / 2, "- [ ] Left", "- [ ] Left since")
    others = ((retired, "Over", "retired"), (retitled, "Over and Out", "concluded"))
    for name, title, status in others:
        again = readme(name, title, "- [ ] Left", status=status, updated=day_of(now))
        os.utime(kept.quest(name, again) / "README.md", (now - HOUR, now - HOUR))
    left = left_after(kept, *seen)
    let_go = [ticked, moded, worked, retitled, retired]
    assert list(left) == [*let_go, moved, undated, noted, sat, stray]
    anew = [left[name]["moved"] for name in let_go]
    assert anew == [minute(now - HOUR / 2)] + [minute(now - HOUR)] * 4
    held = {left[name]["moved"] for name in (moved, undated, noted, sat, stray)}
    assert held == {minute(now - DAY)}
    assert left[worked]["open"] == len(("left", "planned"))
    # The pass after holds each where it was put, though a file that is no document was
    # put beside a plan since: its folder changed, and no document in it.
    (plans[stray].parent / "notes.txt").write_text("Read again.")
    assert left_after(kept, *seen) == left
    # Nor did a plan taken away end the quest it was in, as its session left.
    plans[sat].unlink()
    ended_at(kept, sat, now - HOUR / 2, updated=day_of(now))
    assert left_after(kept, *seen)[sat]["moved"] == minute(now - DAY)


def an_end_held_through_a_sitting_is_weighed_at_every_pass(kept: Kept) -> None:
    seen = ["--seen", str(kept.root / "state" / "seen.json")]
    now = time.time()
    lined, planned, still = "QEST-20261118-LINED0", "QEST-20261119-PLANND", "QEST-20261120-STILL0"
    penned, drafted = "QEST-20261121-PENNED", "QEST-20261122-DRAFTD"
    shifted, inked, typed = "QEST-20261123-SHIFTD", "QEST-20261124-INKED0", "QEST-20261125-TYPED0"
    names = (lined, planned, still, penned, drafted, shifted, inked, typed)
    # Each ended a month ago, and goes by its id alone: one of them with a plan somebody
    # dated a day ahead, which tells nothing of when it was written.
    for name in names:
        ended_at(kept, name, now - 30 * DAY, updated=day_of(now - 30 * DAY))
    (kept.quests / still / "plans").mkdir()
    (kept.quests / still / "plans" / "PLAN_1.md").write_text(plan("build", "- [ ] 1. Ahead"))
    os.utime(kept.quests / still / "plans" / "PLAN_1.md", (now + DAY, now + DAY))
    # A folder of plans written now and kept elsewhere, for one of them.
    (kept.root / "aside" / "plans").mkdir(parents=True)
    (kept.root / "aside" / "plans" / "PLAN_1.md").write_text(plan("build", "- [ ] 1. Moved in"))
    assert left_after(kept, *seen) == {}
    # A plan written by hand, with no README written after, moves no end by itself.
    (kept.quests / penned / "plans").mkdir()
    (kept.quests / penned / "plans" / "PLAN_1.md").write_text(plan("build", "- [ ] 1. Penned"))
    assert left_after(kept, *seen) == {}
    # A session sat down on each today. The one with a plan written since a pass first
    # kept its end ended then, however many passes ran between.
    for name in names:
        ended_at(kept, name, now - HOUR, updated=day_of(now), sessions=SITTING)
    assert {name: line["moved"] for name, line in left_after(kept, *seen).items()} == {
        penned: minute(now - HOUR)
    }
    # What the session did after, the same day, ended the quest anew: a line it left in the
    # README, or a plan it wrote. Leaving ended none.
    after = ("- [ ] Left", "- [ ] Left by the one who sat")
    ended_at(kept, lined, now - HOUR / 4, *after, updated=day_of(now), sessions=SITTING)
    (kept.quests / planned / "plans").mkdir()
    (kept.quests / planned / "plans" / "PLAN_1.md").write_text(plan("build", "- [ ] 1. New"))
    ended_at(kept, planned, now - HOUR / 8, updated=day_of(now), sessions=SITTING)
    ended_at(kept, still, now - HOUR / 8, updated=day_of(now))
    # A plan the harness writes the same day comes with no README written after: its day
    # is stamped already. Written so, or moved in as a folder whose files keep their
    # times, with a file that is no document put in it after, it ended the quest when its
    # README was last written. The pass says so of each, with the plan that told, however
    # many they are.
    for name in (drafted, inked, typed):
        (kept.quests / name / "plans").mkdir()
        (kept.quests / name / "plans" / "PLAN_1.md").write_text(plan("build", "- [ ] 1. New"))
    (kept.root / "aside" / "plans").rename(kept.quests / shifted / "plans")
    (kept.quests / shifted / "plans" / "notes.txt").write_text("Read again.")
    ran = kept.run(*seen)
    assert ran.returncode == 0, ran.stderr
    (told,) = [line for line in ran.stderr.splitlines() if "since told" in line]
    let_go = (drafted, shifted, inked, typed)
    for_each = [f"{name} for plans/PLAN_1.md" for name in let_go]
    assert told.endswith(": 4 of them, " + ", ".join(for_each)), told
    left = kept.left()
    assert list(left) == [planned, lined, *let_go[::-1], penned]
    found = [left[name]["moved"] for name in (planned, lined, *let_go)]
    assert found == [minute(now - HOUR / 8), minute(now - HOUR / 4)] + [minute(now - HOUR)] * 4
    assert [left[name]["open"] for name in (planned, lined, *let_go)] == [2] * 6
    # The pass after holds each where it was put, and so does one after a session left.
    assert left_after(kept, *seen) == left
    ended_at(kept, drafted, now - HOUR / 16, updated=day_of(now))
    assert left_after(kept, *seen)[drafted]["moved"] == minute(now - HOUR)


def a_document_no_pass_could_show_waits_for_the_next_write(kept: Kept) -> None:
    seen = ["--seen", str(kept.root / "state" / "seen.json")]
    now = time.time()
    long_sat, bounded = "QEST-20261124-LNGSAT", "QEST-20261125-BOUNDD"
    laid_back, relined = "QEST-20261126-LAIDBK", "QEST-20261127-RELIND"
    names = (long_sat, bounded, laid_back, relined)
    then = day_of(now - 60 * DAY)
    # Three ended two months ago, and a session sat down on one of them over three weeks
    # ago. The other's README was written an hour ago under a day five days gone, which
    # it ended by.
    for name in (long_sat, laid_back, relined):
        ended_at(kept, name, now - 60 * DAY, updated=then)
    assert left_after(kept, *seen) == {}
    ended_at(kept, long_sat, now - 22 * DAY, updated=day_of(now - 22 * DAY), sessions=SITTING)
    ended_at(kept, bounded, now - HOUR, updated=day_of(now - 5 * DAY))
    over = calendar.timegm(time.strptime(day_of(now - 5 * DAY), "%Y-%m-%d")) + 36 * HOUR
    assert [line["moved"] for line in left_after(kept, *seen).values()] == [minute(over)]
    # A plan written in each by hand, with no README written after, moves no end: three
    # would still be past the three weeks, and the other is where its day puts it.
    for name in names:
        (kept.quests / name / "plans").mkdir()
        (kept.quests / name / "plans" / "PLAN_1.md").write_text(plan("build", "- [ ] 1. New"))
    ran = kept.run(*seen)
    assert (ran.returncode, "since told" in ran.stderr) == (0, False), ran.stderr
    assert [line["moved"] for line in kept.left().values()] == [minute(over)]
    # Nor does a README laid again under the day it named, with the words it had or with
    # a line more: it ended by that day still, and no pass lists it.
    relined_left = ("- [ ] Left", "- [ ] Left then")
    ended_at(kept, laid_back, now - HOUR, updated=then)
    ended_at(kept, relined, now - HOUR, *relined_left, updated=then)
    assert [line["moved"] for line in left_after(kept, *seen).values()] == [minute(over)]
    # None of those passes spent the plan: the next session to sit down on each ended it.
    for name in (long_sat, bounded, laid_back):
        ended_at(kept, name, now - HOUR / 2, updated=day_of(now), sessions=SITTING)
    ended_at(kept, relined, now - HOUR / 2, *relined_left, updated=day_of(now), sessions=SITTING)
    left = left_after(kept, *seen)
    assert {name: line["moved"] for name, line in left.items()} == dict.fromkeys(
        sorted(names, reverse=True), minute(now - HOUR / 2)
    )


def a_folder_of_documents_unlisted_holds_no_end(kept: Kept) -> None:
    record = kept.root / "state" / "seen.json"
    now = time.time()
    unsearched = "QEST-20261128-UNSRCH"
    # Two quests that ended a month ago with a plan, which a session sat down on today.
    modes = {ENDED: 0, unsearched: 0o444}
    for name in modes:
        ended_at(kept, name, now - 30 * DAY, updated=day_of(now - 30 * DAY))
        (kept.quests / name / "plans").mkdir()
        (kept.quests / name / "plans" / "PLAN_1.md").write_text(plan("build", "- [ ] 1. Left"))
    ends_after(kept, record)
    for name in modes:
        ended_at(kept, name, now - HOUR, updated=day_of(now), sessions=SITTING)
    ends_after(kept, record)
    assert kept.left() == {}
    # Plans in a folder a pass can't list may be others than it held, and one it can list
    # and not search holds a plan it can't ask after, so each quest ended when its README
    # was last written. An account that may list any folder, as a build's may be, has
    # none to be refused.
    if not os.geteuid():
        print("not run as this account: a folder of documents it may not list")
        return
    for name, mode in modes.items():
        (kept.quests / name / "plans").chmod(mode)
    shut = kept.quests / unsearched / "plans"
    try:
        found = [ends_after(kept, record, told=True)]
        listed = (sorted(kept.left()), kept.index()["unread"])
        # Each ended so once: the session leaving, with the folder as it was, ends it no more.
        for name in modes:
            ended_at(kept, name, now - HOUR / 2, updated=day_of(now))
        found.append(ends_after(kept, record))
        # A folder opened and shut again between two passes may have had a plan written
        # in it, as this one had. No plan in it can be asked after still, and each goes
        # by when its folder changed, which the opening and the shutting did and the
        # writing didn't: its quest ended as that session left. So did the other's, once
        # its folder opened and showed its plan.
        shut.chmod(0o755)
        (shut / "PLAN_1.md").write_text(plan("build", "- [ ] 1. Left"))
        shut.chmod(0o444)
        found.append(ends_after(kept, record, told=True))
        (kept.quests / ENDED / "plans").chmod(0o755)
        found.append(ends_after(kept, record, told=True))
    finally:
        for name in modes:
            (kept.quests / name / "plans").chmod(0o755)
    put = [{name: minute(end["at"]) for name, end in each.items()} for each in found]
    first, last = (dict.fromkeys(modes, minute(now - at)) for at in (HOUR, HOUR / 2))
    assert put == [first, first, first | {unsearched: last[unsearched]}, last]
    # Each is listed with what its README leaves, and neither as unread.
    assert listed == (sorted(modes), []), listed


def a_clock_set_behind_keeps_no_end_and_says_so_once(kept: Kept) -> None:
    record = kept.root / "state" / "seen.json"
    seen = ["--seen", str(record)]
    now = time.time()
    names = [ENDED, *(f"QEST-2026112{more}-BEHIND" for more in range(4))]
    for name in names:
        ended_at(kept, name, now - HOUR)
    # Under a clock a month behind, each README's date and the system's own are both ahead.
    # Each quest is put at that pass's time, which is not kept: kept, it would hold the
    # quest a month back under every clock after. It is said on one line however many
    # they are, with how many and the first of them.
    ran = kept.run(*seen, through=clock_off(kept, "-30d"))
    assert ran.returncode == 0, ran.stderr
    said = "whose README is dated ahead of the clock, by the system too"
    (told,) = [line for line in ran.stderr.splitlines() if said in line]
    count, _, first = told.rpartition(": ")[2].partition(" of them, ")
    named = first.removesuffix(" and others").split(", ")
    assert (count, first.endswith(" and others"), len(named)) == (str(len(names)), True, 3)
    assert set(named) < set(names)
    assert kept.left()[ENDED]["moved"] < minute(now - 29 * DAY)
    assert json.loads(record.read_text())["ended"] == {}
    # A pass under a clock that is right puts each where its README was written, and keeps that.
    assert left_after(kept, *seen)[ENDED]["moved"] == minute(now - HOUR)
    ends = json.loads(record.read_text())["ended"]
    assert sorted(ends) == sorted(str(kept.quests / name) for name in names)


def the_pass_after_one_under_a_clock_ahead_takes_nothing_anew(kept: Kept) -> None:
    record = kept.root / "state" / "seen.json"
    seen = ["--seen", str(record)]
    now = time.time()
    late, between = "QEST-20261122-LATE00", "QEST-20261124-BETWEN"
    # An end first kept under a clock a month ahead is kept as found, with a time for that
    # pass that hasn't come, and with what the quest held.
    for name in (late, between):
        ended_at(kept, name, now - HOUR)
    assert kept.run(*seen, through=clock_off(kept, "+30d")).returncode == 0
    ends = json.loads(record.read_text())["ended"]
    kept_so = [ends[str(kept.quests / name)] for name in (late, between)]
    assert [(end["seen"] > now + 29 * DAY, end["holds"]) for end in kept_so] == [(True, {})] * 2
    # No clock is asked whether a document was written since: a session sitting down on
    # each ended the one a plan was written in after that pass, and not the other.
    (kept.quests / between / "plans").mkdir()
    (kept.quests / between / "plans" / "PLAN_1.md").write_text(plan("build", "- [ ] 1. New"))
    for name in (late, between):
        ended_at(kept, name, now - HOUR / 4, sessions=SITTING)
    left = left_after(kept, *seen)
    put = (minute(now - HOUR), minute(now - HOUR / 4))
    assert (left[late]["moved"], left[between]["moved"]) == put
    # That pass ran under a clock behind the last pass's, so it took nothing anew of what
    # either held. One set five minutes behind it, no further back than each README's
    # date, let no end go and kept each as it was. The plan the first of them listed
    # ended its quest once more as the session left, and no more as another sat down.
    ran = kept.run(*seen, through=clock_off(kept, "-5m"))
    assert (ran.returncode, "dated ahead" in ran.stderr) == (0, False), ran.stderr
    for name in (late, between):
        ended_at(kept, name, now - HOUR / 16)
    put = (put[0], minute(now - HOUR / 16))
    left = left_after(kept, *seen)
    assert (left[late]["moved"], left[between]["moved"]) == put
    for name in (late, between):
        ended_at(kept, name, now - HOUR / 32, sessions=SITTING)
    left = left_after(kept, *seen)
    assert (left[late]["moved"], left[between]["moved"]) == put


def a_pass_under_a_clock_behind_the_last_takes_nothing_anew(kept: Kept) -> None:
    record = kept.root / "state" / "seen.json"
    seen = ["--seen", str(record)]
    now = time.time()
    twice = "QEST-20261203-TWICE0"
    behind = "clock reads behind the last pass's"
    # Two quests ended two months ago, and a session sat down on each 25 days ago: past
    # the three weeks by a clock that is right, and inside them by one five days behind.
    for name in (ENDED, twice):
        ended_at(kept, name, now - 60 * DAY, updated=day_of(now - 60 * DAY))
    assert left_after(kept, *seen) == {}
    for name in (ENDED, twice):
        ended_at(kept, name, now - 25 * DAY, updated=day_of(now - 25 * DAY), sessions=SITTING)
    assert left_after(kept, *seen) == {}
    # A plan written by hand since is one no pass could show, and none spends it.
    (kept.quests / ENDED / "plans").mkdir()
    (kept.quests / ENDED / "plans" / "PLAN_1.md").write_text(plan("build", "- [ ] 1. New"))
    ran = kept.run(*seen)
    assert (ran.returncode, behind in ran.stderr, kept.left()) == (0, False, {}), ran.stderr
    # A pass under a clock five days behind lists the quest, and says once that it runs
    # behind the last pass, though another program kept that pass's time.
    was = json.loads(record.read_text())
    record.write_text(json.dumps(was | {"program": "another"}))
    ran = kept.run(*seen, through=clock_off(kept, "-5d"))
    assert (ran.returncode, "since told" in ran.stderr) == (0, True), ran.stderr
    (told,) = [line for line in ran.stderr.splitlines() if behind in line]
    ran_at, last_at = (
        calendar.timegm(time.strptime(at, "%Y-%m-%dT%H:%M:%SZ"))
        for at in told.rpartition(": this pass at ")[2].split(", the last at ")
    )
    assert abs(last_at - ran_at - 5 * DAY) <= 2 * 60, told
    assert {name: line["moved"] for name, line in kept.left().items()} == {
        ENDED: minute(now - 25 * DAY)
    }
    # The second pass under that clock is behind none. A plan written in the other quest
    # between the two is listed by it as ended anew and taken as held. The first quest
    # is listed still, with its README as it was, and nothing of it is taken anew.
    (kept.quests / twice / "plans").mkdir()
    (kept.quests / twice / "plans" / "PLAN_1.md").write_text(plan("build", "- [ ] 1. New"))
    ran = kept.run(*seen, through=clock_off(kept, "-5d"))
    assert (ran.returncode, behind in ran.stderr) == (0, False), ran.stderr
    assert sorted(kept.left()) == sorted([ENDED, twice])
    # No pass under a right clock lists either. Neither of those passes took anew what
    # the first quest held, so the next session to sit down ended it; the second took
    # anew what the other held, and that plan is listed no more.
    assert left_after(kept, *seen) == {}
    for name in (ENDED, twice):
        ended_at(kept, name, now - HOUR, updated=day_of(now), sessions=SITTING)
    assert {name: line["moved"] for name, line in left_after(kept, *seen).items()} == {
        ENDED: minute(now - HOUR)
    }


def a_pass_keeps_its_own_time_whatever_it_weighs(kept: Kept) -> None:
    record = kept.root / "state" / "seen.json"
    seen = ["--seen", str(record)]
    now = time.time()
    behind = "clock reads behind the last pass's"
    # One open quest and none ended: a pass under a clock a month ahead keeps its time.
    kept.quest(OPEN, readme(OPEN, "Listed", "- [ ] 1. First"))
    assert kept.run(*seen, through=clock_off(kept, "+30d")).returncode == 0
    assert json.loads(record.read_text())["at"] > now + 29 * DAY
    # A pass behind it that can't keep its record keeps no time either, so the next is
    # behind again and says so: the guard reaches the first pass to keep a record. An
    # account that may write in any folder, as a build's may be, has none to be refused.
    if os.geteuid():
        record.parent.chmod(0o500)
        try:
            for _ in range(2):
                ran = kept.run(*seen)
                assert (ran.returncode, ran.stderr.count(behind)) == (1, 1), ran.stderr
        finally:
            record.parent.chmod(0o700)
    else:
        print("not run as this account: a record that can't be kept")
    # The pass after is behind it and says so once, and the one after that is behind none.
    for said in (1, 0):
        ran = kept.run(*seen)
        assert (ran.returncode, ran.stderr.count(behind)) == (0, said), ran.stderr


def a_pass_behind_takes_all_an_end_no_pass_kept_holds(kept: Kept) -> None:
    record = kept.root / "state" / "seen.json"
    seen = ["--seen", str(record)]
    now = time.time()
    behind = "clock reads behind the last pass's"
    kept.quest(OPEN, readme(OPEN, "Listed", "- [ ] 1. First"))
    assert kept.run(*seen, through=clock_off(kept, "+30d")).returncode == 0
    # A quest that ended since, with a plan, has no end kept: the pass behind keeps one
    # with all the quest holds, so the plan is none written since at the pass after.
    folder = ended_at(kept, ENDED, now - HOUR)
    (folder / "plans").mkdir()
    (folder / "plans" / "PLAN_1.md").write_text(plan("build", "- [ ] 1. New"))
    ran = kept.run(*seen)
    assert (ran.returncode, ran.stderr.count(behind)) == (0, 1), ran.stderr
    ends = json.loads(record.read_text())["ended"]
    assert sorted(ends[str(folder)]["holds"]) == ["plans/PLAN_1.md"]
    assert sorted(ends_after(kept, record)[ENDED]["holds"]) == ["plans/PLAN_1.md"]


def a_kept_time_no_calendar_holds_is_none_kept(kept: Kept) -> None:
    record = kept.root / "state" / "seen.json"
    seen = ["--seen", str(record)]
    now = time.time()
    behind = "clock reads behind the last pass's"
    kept.quest(OPEN, readme(OPEN, "Listed", "- [ ] 1. First"))
    folder = ended_at(kept, ENDED, now - 10 * DAY, updated=day_of(now - 10 * DAY))
    assert kept.run(*seen).returncode == 0

    def kept_as(at: object) -> None:
        was = json.loads(record.read_text())
        record.write_text(json.dumps(was | {"at": at}))

    # A time kept for the last pass that is none, or one no calendar holds, is no time
    # kept: no pass is behind it, and all else the record holds is read as it is, so a
    # pass reads no file again.
    for at in ("soon", 10**400, 1e18, 1e300):
        kept_as(at)
        ran = kept.run(*seen)
        assert (ran.returncode, behind in ran.stderr) == (0, False), (at, ran.stderr)
        assert kept.index()["files_read"] == 0, at
    # Nor is a pass behind it unsaid. A session sat down on the ended quest two days
    # ago, and a plan was written by hand after: the pass lists the quest as ended anew
    # for it, and takes the plan as held.
    ended_at(kept, ENDED, now - 2 * DAY, updated=day_of(now - 2 * DAY), sessions=SITTING)
    assert kept.run(*seen).returncode == 0
    (folder / "plans").mkdir()
    (folder / "plans" / "PLAN_1.md").write_text(plan("build", "- [ ] 1. New"))
    kept_as(1e18)
    ran = kept.run(*seen)
    assert (ran.returncode, behind in ran.stderr) == (0, False), ran.stderr
    assert "since told" in ran.stderr, ran.stderr
    ends = json.loads(record.read_text())["ended"]
    assert sorted(ends[str(folder)]["holds"]) == ["plans/PLAN_1.md"]


def an_end_an_earlier_program_kept_is_weighed_by_its_pass(kept: Kept) -> None:
    record = kept.root / "state" / "seen.json"
    now = time.time()
    quiet, gapped, garbled = "QEST-20261129-QUIET0", "QEST-20261130-GAPPED", "QEST-20261201-GARBLD"
    clocked, resat = "QEST-20261202-CLOCKD", "QEST-20261203-RESAT0"
    shifted, noted = "QEST-20261204-SHIFTD", "QEST-20261205-NOTED0"
    names, sat = (quiet, gapped, garbled, clocked), (resat, shifted, noted)
    # Each ended a month ago with a plan, and a pass kept its end. A session sat down on
    # three of them today, which a pass kept too, and research was written and kept
    # elsewhere.
    for name in (*names, *sat):
        ended_at(kept, name, now - 30 * DAY, updated=day_of(now - 30 * DAY))
        (kept.quests / name / "plans").mkdir()
        (kept.quests / name / "plans" / "PLAN_1.md").write_text(plan("build", "- [ ] 1. Left"))
    (kept.root / "aside" / "research").mkdir(parents=True)
    (kept.root / "aside" / "research" / "RESEARCH_1.md").write_text(plan("build", "- [ ] 1. In"))
    ends_after(kept, record)
    for name in sat:
        ended_at(kept, name, now - HOUR, updated=day_of(now), sessions=SITTING)
    ends = ends_after(kept, record)
    assert [sorted(ends[name]["holds"]) for name in (*names, *sat)] == [["plans/PLAN_1.md"]] * 7
    assert kept.left() == {}
    # An earlier program kept when its pass ran and nothing of what the quest held, or
    # the record holds no time for a plan, or that pass ran under a clock a day ahead.
    was = json.loads(record.read_text())
    for name in (*names, *sat):
        del was["ended"][str(kept.quests / name)]["holds"]
    was["ended"][str(kept.quests / garbled)]["holds"] = {"plans/PLAN_1.md": "soon"}
    was["ended"][str(kept.quests / clocked)]["seen"] = now + DAY
    record.write_text(json.dumps(was))
    # A plan written again by hand since that pass, in a folder that didn't change, with
    # no README written after, moves no end past the three weeks. Of those sat on inside
    # them, the folder of research moved in, whose file bears the time it was written
    # at, ended its quest as that README was written, and so did a file that is no
    # document put beside a plan: by a time alone a folder that changed may hold any
    # document anew. The pass says so of each.
    (kept.quests / gapped / "plans" / "PLAN_1.md").write_text(plan("build", "- [ ] 1. Since"))
    (kept.root / "aside" / "research").rename(kept.quests / shifted / "research")
    (kept.quests / noted / "plans" / "notes.txt").write_text("Read again.")
    ran = kept.run("--seen", str(record))
    assert ran.returncode == 0, ran.stderr
    (told,) = [line for line in ran.stderr.splitlines() if "since told" in line]
    for_each = (f"{shifted} for research/RESEARCH_1.md", f"{noted} for plans/PLAN_1.md")
    assert told.endswith(": 2 of them, " + ", ".join(for_each)), told
    put = dict.fromkeys((noted, shifted), minute(now - HOUR))
    assert {name: line["moved"] for name, line in kept.left().items()} == put
    # What its pass's time can say a quest held is kept as held from here on: all of it
    # where nothing changed since, and nothing of a folder that changed or where that
    # time is ahead of the clock. What the two listed hold is taken anew.
    ends = ends_after(kept, record)
    held = [sorted(ends[name]["holds"]) for name in (*names, *sat)]
    one = ["plans/PLAN_1.md"]
    assert held == [one, [], one, [], one, [*one, "research/RESEARCH_1.md"], one]
    # A session sitting down on each of the first four ended the two with something no
    # time vouched for, and neither of the others.
    for name in names:
        ended_at(kept, name, now - HOUR, updated=day_of(now), sessions=SITTING)
    ends_after(kept, record)
    left = kept.left()
    assert {name: line["moved"] for name, line in left.items()} == put | dict.fromkeys(
        (clocked, gapped), minute(now - HOUR)
    )


def a_dear_ended_quest_costs_no_open_quest_its_place(kept: Kept) -> None:
    # An ended quest that goes before the open one by its id, with a document so dear that a
    # pass reads afresh for four seconds of it: read in the order of their folders, it would
    # leave the open quest unread.
    first = "QEST-20261101-OVER00"
    kept.quest(
        first,
        readme(first, "Over", "- [ ] Left", status="concluded"),
        plans__PLAN_1=plan("build", *[f"- [ ] {DEAR}"] * 2500),
    )
    kept.quest(
        OPEN,
        readme(OPEN, "After It", "- [ ] 1. Open"),
        plans__PLAN_1=plan("build", "- [ ] 1. In a plan"),
    )
    ran = kept.run("--reads-for", "4")
    assert ran.returncode == 0, ran.stderr
    index = kept.index()
    assert (index["unread"], kept.listed()[OPEN]["open"]) == ([], 1 + 1)
    quest = kept.left()[first]
    assert (quest["open"], quest["unread_documents"]) == (1, 1)
    assert index["left"]["unread_documents"] == 1


def a_late_pass_counts_what_it_didnt_read_of_a_quest_that_ended(kept: Kept) -> None:
    seen = ["--seen", str(kept.root / "state" / "seen.json")]
    kept.quest(OPEN, readme(OPEN, "Still Open"))
    folder = kept.quest(
        ENDED,
        readme(ENDED, "Over", "- [ ] Left", status="concluded"),
        plans__PLAN_1=plan("build", "- [ ] 1. One"),
    )
    assert kept.run(*seen).returncode == 0
    assert kept.left()[ENDED]["open"] == 1 + 1
    # Its plan moved since, and a pass with no time to read in says it left one unread.
    (folder / "plans" / "PLAN_1.md").write_text(plan("build", "- [ ] 1. One", "- [ ] 2. Two"))
    ran = kept.run(*seen, "--reads-for", "0")
    assert ran.returncode == 0, ran.stderr
    quest = kept.left()[ENDED]
    assert (quest["open"], quest["unread_documents"]) == (1, 1)
    index = kept.index()
    assert (index["ended"], index["unread"], index["unread_documents"]) == (1, [], 0)
    assert index["left"]["unread_documents"] == 1
    said = "leaving 1 lines unticked; 0 kept home, 0 lines withheld, 1 documents unread\n"
    assert ran.stdout.endswith(said), ran.stdout


def a_quest_is_its_folder_whatever_its_readme_claims(kept: Kept) -> None:
    kept.quest(OPEN, readme(OPEN, "Still Open", "- [ ] 1. Its own"))
    # One quest's README names another, as open and as ended.
    kept.quest(HOME, readme(OPEN, "Claims Another", "- [ ] 1. A claim"))
    kept.quest(ENDED, readme(OPEN, "Ends Another", status="retired"))
    assert kept.run().returncode == 0
    listed = kept.listed()
    assert sorted(listed) == sorted([OPEN, HOME])
    assert listed[OPEN]["title"] == "Still Open"
    index = kept.index()
    assert json.loads((kept.into / index["ended_list"]["name"]).read_bytes()) == [ENDED]


def an_ended_documents_lines_are_counted_apart(kept: Kept) -> None:
    kept.quest(
        OPEN,
        readme(OPEN, "One Plan Over"),
        plans__PLAN_1=plan("concluded", "- [ ] 1. Left at its end", "- [ ] 2. And this"),
        research__RSCH_1=plan("draft", "- [ ] Read it"),
    )
    assert kept.run().returncode == 0
    quest = kept.listed()[OPEN]
    assert (quest["open"], quest["left_at_an_end"]) == (1, 2)
    assert [document["name"] for document in quest["documents"]] == ["research/RSCH_1.md"]


def a_quest_kept_home_says_only_how_much_it_leaves_open(kept: Kept) -> None:
    kept.quest(
        HOME,
        readme(
            HOME, "A Private Matter", "- [ ] A private line", documents="home", priority="queued"
        ),
        plans__PLAN_1=plan("build", "- [ ] 1. Another private line"),
        plans__PLAN_2=plan("concluded", "- [ ] 1. A private line left at its end"),
    )
    assert kept.run().returncode == 0
    quest = kept.listed()[HOME]
    assert (quest["home"], quest["open"], quest["priority"]) == (True, 2, "queued")
    assert quest["left_at_an_end"] == 1
    said = ["home", "id", "kind", "left_at_an_end", "moved", "open", "parent", "priority", "status"]
    assert sorted(quest) == said
    written = b"".join(path.read_bytes() for path in kept.into.iterdir())
    assert b"rivate" not in written
    assert kept.index()["kept_home"] == 1
    # What a pass keeps to read less the next time holds those lines, for the account alone.
    seen = kept.root / "state" / "seen.json"
    for _ in range(2):
        assert kept.run("--seen", str(seen)).returncode == 0
        assert sorted(kept.listed()[HOME]) == sorted(quest)
        assert stat.S_IMODE(seen.stat().st_mode) == ALONE
        written = b"".join(path.read_bytes() for path in kept.into.iterdir())
        assert b"rivate" not in written
    assert kept.index()["files_read"] == 0


def any_word_for_documents_keeps_a_quest_home(kept: Kept) -> None:
    nested = readme(HOME, "A Private Matter", "- [ ] A private line").replace(
        "status: active\n", "status: active\ndocuments:\n  keep: home\n", 1
    )
    kept.quest(HOME, nested)
    kept.quest(OPEN, readme(OPEN, "A Private Word", "- [ ] A private line", documents="Local"))
    # No front matter to say its documents may go: it is held to the same.
    kept.quest(ENDED, "# A Private Tear\n\n- [ ] A private line\n")
    # However the field is spelled, and where no field sits at the left edge at all.
    plain = readme(HOME, "A Private Matter", "- [ ] A private line")
    spelled = [
        plain.replace("status: active\n", 'status: active\n"documents": home\n', 1),
        plain.replace("status: active\n", "status: active\ndocuments : home\n", 1),
        plain.replace("status: active\n", "status: active\nkeeps: {Documents: home}\n", 1),
        plain.replace("\nid:", "\n id:", 1)
        .replace("\nkind:", "\n kind:", 1)
        .replace("\nparent:", "\n parent:", 1)
        .replace("\nstatus:", "\n status:", 1),
    ]
    # A rule indented inside a field's block of text closes no front matter.
    block = "summary: |\n  first\n  ---\n  second\ndocuments: home\n"
    spelled.append(plain.replace("status: active\n", f"status: active\n{block}", 1))
    for at, text in enumerate(spelled):
        kept.quest(f"QEST-20261206-SPELT{at}", text)
    assert kept.run().returncode == 0
    listed = kept.listed()
    held = [(quest["home"], quest["open"]) for quest in listed.values()]
    assert held == [(True, 1)] * (3 + len(spelled))
    assert listed[ENDED]["torn"], "a README with no front matter it can read is marked torn"
    written = b"".join(path.read_bytes() for path in kept.into.iterdir())
    assert b"rivate" not in written


def a_line_shaped_like_a_secret_is_withheld(kept: Kept) -> None:
    secrets = [
        "the key is -----BEGIN OPENSSH PRIVATE KEY----- b3BlbnNzaC1rZXk",
        "use gh" + "p_" + "a1B2c3D4e" * 4 + " to push",
        "fetch https://someone:hunter2@example.com/repo.git",
        "bearer ey" + "JhbGciOiJ" * 2 + ".ey" + "JzdWIiOiI" * 3 + ".abc",
    ]
    secrets += [
        "cache at redis://:hunter3@cache:6379/0",
        "fetch https://someone:hun/ter5@example.com/repo.git",
        "set password: hunter4hunter4",
        "export API_KEY=" + "abcd1234" * 2,
        "send Authorization: Bearer " + "abcdefgh" * 4,
        "the id is " + "AKIA" + "ABCDEFGH" * 2,
        "google gave " + "ya29" + "." + "a0AfH6SMBx" * 3,
        "refresh with " + "ghr" + "_" + "A1b2C3d4" * 3,
        "age says " + "AGE-SECRET-KEY-1" + "QPZRY9X8" * 5,
        "export DB_PASSWORD=" + "hunter8a" * 2,
        "client_secret: " + "hunter8b" * 2,
        "AWS_SECRET_ACCESS_KEY=" + "hunter8c" * 2,
        "dbPassword = " + "hunter8d" * 2,
        "secretKey: " + "hunter8e" * 2,
        "AuthToken=" + "hunter8f" * 2,
        "PASSWORD2=" + "hunter8g" * 2,
        "Log in. **Password:** " + "hunter8i" * 2,
        "then **Password**: " + "hunter8j" * 2,
        "and `DB_PASSWORD`: `" + "hunter8k" * 2 + "`",
        # A value that holds a mark itself, and a name that prose spaces.
        "set password: aB3*" + "dEfGhIjK" * 2,
        "PGPASSWORD=it's4" + "secret99",
        "rotate the API key: " + "9f8e7d6c" * 3,
        "the **Secret Key:** " + "9f8e7d6d" * 3,
        "passphrase: " + "correct-horse-battery",
        # A key named by the word joined to it, as a file of settings names one.
        "export PRIVATE_" + "KEY=" + "9f8e7d6e" * 3,
        "rotate signing-" + "key: " + "9f8e7d6f" * 3,
        '"private' + 'Key": "' + "9f8e7d70" * 3 + '"',
        # Each word that makes a key a secret's, joined and spaced, and each name for a password.
        "the access key: " + "9f8e7d71" * 3,
        "auth_" + "key=" + "9f8e7d72" * 3,
        "DB_PASS=" + "hunter8m" * 2,
        "passwd: " + "hunter8n" * 2,
        # A type between a name and its equals, set off by spaces alone, as written and as
        # only the page names it, where the sign sits a place on for each escape written.
        'var password string = "' + "hunter8v" * 2 + '"',
        "var PASS\\_WO\\_RD string = " + "hunter8x" * 2,
        # A flag between them gives a secret its value as a type stands before one, whether
        # the name is the command's last word or another flag's; a command whose own name
        # holds a secret's word is not told from these, and a flag may be the name itself.
        "gh secret set DB_PASSWORD --body=" + "hunter7a" * 2,
        "vault write --name db-password --value=" + "hunter7b" * 2,
        "run print-identity-token --audiences=" + "hunter7c" * 2,
        "deploy --password=" + "hunter7d" * 2,
        # A flag gives a value after a space as well: of eight characters, under its own
        # name with two dashes or one, under the word before it, and under a name only the
        # page shows, where the value is still measured as written.
        "deploy --token " + "hunter7e",
        "login -password " + "hunter7f" * 2,
        "gh secret set DB_PASSWORD --body " + "hunter7g" * 2,
        "deploy --pass\\_word " + "hunter7" + "*",
        # The second flag of a line, and a value two spaces off.
        "deploy --region us-east-1 --token " + "hunter7h" * 2,
        "deploy --token  " + "hunter7i",
        # The word before a flag is read as before a sign: in quotes, past the escape a
        # line was carried over at, and where it is the flag before.
        'gh secret set "DB_PASSWORD" --body ' + "hunter7j" * 2,
        "gh secret set DB_PASSWORD \\ --body " + "hunter7k" * 2,
        "run --token --value " + "hunter7l" * 2,
        # A value past a mark that a space sets off, as a line carried over after its flag.
        "run deploy --token \\ " + "hunter7m" * 2,
        # Past two such runs; a run of eight marks, which is a value itself; and a value of
        # eight with the quotes about it, which no space sets off and so are part of it.
        'run deploy --token \\ " ' + "hunter7n" * 2,
        "deploy --token " + "*!*!*!*!" + " now",
        'login --token "' + "hunt7o" + '"',
        # A dash someone escaped is no flag's: what follows a flag only the page shows is
        # measured as written, whether its name holds the escape or bold marks stand about it.
        "deploy --pass\\_word \\-" + "hunter7p" * 2,
        "**--password** \\-" + "hunter7q" * 2,
        # A dash in marks after a flag found as written, which reads no mark as nothing, is
        # no flag's either.
        "deploy --token *-" + "hunter7r" + "*",
        # Past a run of marks that opens with a dash and that a space sets off, which is no
        # flag, and past a run of seven marks, the longest stepped over: one that opens with
        # a dash, which is stepped as far as any other, and one that does not.
        "deploy --token -- " + "hunter7s" * 2,
        "login --password - " + "hunter7t" * 2,
        "deploy --token -> " + "hunter7v" * 2,
        "deploy --token -*-*-*- " + "hunter5a" * 2,
        "deploy --token *!*!*!* " + "hunter7u" * 2,
        # The same past a lone dash under a flag only the page shows, where the line as
        # written says the dash before the value is escaped and so no flag's.
        "**--password** - \\-" + "hunter7w" * 2,
        # And under a flag found as written, where the dash past the lone one is in marks.
        "deploy --token - *-" + "hunter7x" + "*",
        # Both again past an arrow, which each of the two patterns has to step over.
        "**--password** -> \\-" + "hunter7y" * 2,
        "deploy --token -> *-" + "hunter7z" + "*",
        # Meant, as a cost: a next flag in bold after a flag found as written, and prose
        # about a flag past a dash a space sets off.
        "deploy --password **--dry-run-everywhere**",
        "deploy --token - something-long",
        # Meant, as the cost of asking for no sign: a flag spoken of with a long word after
        # it, and one that names a kind of token and no token.
        "make --token mandatory",
        "cryptsetup open --token-type systemd-tpm2",
        # A sentence under a name that gives a value at an equals no further on than a type.
        "the password: set mode=" + "hunter8w" * 2,
        # A name dotted as a file of settings dots one, and one in underscores for emphasis
        # or with its underscore escaped.
        "set api." + "key=" + "9f8e7d76" * 3,
        "_API key_: " + "9f8e7d78" * 3,
        "Log in. __Password:__ " + "hunter8o" * 2,
        "export SECRET\\_" + "KEY=" + "9f8e7d79" * 3,
        "export SECRET\\_" + "KEY\\_BASE=" + "9f8e7d7a" * 3,
        # Escapes of two kinds, and underscores inside a name that stay as the escapes go.
        "MY\\_DB__PASS\\_OLD\\_2=" + "hunter8p" * 2,
        # A mark inside a name, which only the page's reading names, and a word in emphasis
        # joined to its key.
        "pas**sword**: " + "hunter8s" * 2,
        "passw`ord`: " + "hunter8r" * 2,
        "_api_-key: " + "9f8e7d86" * 3,
        "API\\-" + "KEY=" + "9f8e7d7e" * 3,
        "push with gh" + "p\\_" + "A1b2C3d5" * 3,
        # Marks past what may stand between a bare key and its word, and a mark set off by a
        # space.
        "the ``API`` ``key``: " + "9f8e7d7f" * 3,
        "**Password **: " + "hunter8r" * 2,
        # A mark, an escape and a quote of each kind set off from the value by a space.
        "PASS\\_WO\\_RD: ` " + "hunter8t" * 2 + " `",
        "PASS\\_WO\\_RD: \\* " + "hunter8u" * 2,
        'PASS\\_WO\\_RD: " ' + "hunter8v" * 2 + ' "',
        "PASS\\_WO\\_RD: ' " + "hunter8x" * 2 + " '",
        # The same set off by an underscore and a space, and over a value of eight as written
        # that its page shows as six: only the page shows the name, so only it measures these.
        "PASS\\_WO\\_RD: _ " + "hunter8l" * 2,
        "PASS\\_WO\\_RD: aB3*dE`8",
        # A name only the page shows: its colon or equals escaped, quoted with each kind of
        # quote, and standing past many places that give no secret.
        "Password\\: " + "hunter8w" * 2,
        "export SECRET\\_" + "KEY\\_2\\=" + "9f8e7d80" * 3,
        '"SECRET\\_' + 'KEY\\_2": "' + "9f8e7d81" * 3 + '"',
        "'SECRET\\_" + "KEY\\_2': " + "9f8e7d84" * 3,
        "set " + "A=b " * PLACES + "PASS\\_WO\\_RD=" + "hunter8y" * 2,
        # The same past places that are each named and measured, a secret's name over a value
        # under eight, with a place after it that is no secret's: neither the first nor the
        # last measured decides.
        "set "
        + "pass=no " * VALUED_PLACES
        + "x" * 32
        + " PASS\\_WO\\_RD="
        + "hunter8i" * 2
        + " A="
        + "b" * 8,
        # A secret's name over a value under eight on each side of the one that gives a
        # secret: neither the first nor the last place so named decides.
        "pass: no " + "x" * 32 + " PASS\\_WO\\_RD=" + "hunter8k" * 2 + " pass: no",
        # What only the written reading withholds: a name the page joins to the word before
        # it, and a token the page shortens by an underscore on a word's edge.
        "db*pass: " + "hunter8z" * 2,
        'db*pass"=' + "hunter8s" * 2,
        # The same name set off from its sign by each other mark and by a space, and standing
        # between two names that are no secret's.
        "db*pass' = " + "hunter8a" * 2,
        "db*pass` : " + "hunter8b" * 2,
        "db*pass*: " + "hunter8c" * 2,
        "HOST=localhost db*pass: " + "hunter8j" * 2 + " A=" + "b" * 8,
        # The same name over a value set off by a mark, an escape or a quote and a space: each
        # reading measures a value the one way.
        'db*pass: " ' + "hunter8d" * 2 + ' "',
        "db*pass: ' " + "hunter8e" * 2 + " '",
        "db*pass: ` " + "hunter8f" * 2 + " `",
        "db*pass: \\* " + "hunter8g" * 2,
        "db*pass: _ " + "hunter8h" * 2,
        # A value given by a sign of two characters, and a name under a subscript: any marks
        # may stand between a name and its value, and no list of them is kept.
        "DB_PASSWORD := " + "hunter8a" * 2,
        'password => "' + "hunter8b" * 2 + '"',
        "password == '" + "hunter8c" * 2 + "'",
        'os.environ["DB_PASSWORD"] = "' + "hunter8d" * 2 + '"',
        # One word between a name and its sign, set off from the name by a bracket and as a
        # subscript, and a type of short words between a name's sign and the equals that
        # gives its value, of the most that may stand there.
        "password (prod): " + "hunter8i" * 2,
        'secrets["db"] = "' + "hunter8j" * 2 + '"',
        "password: " + "ab " * 10 + "x= " + "hunter8l" * 2,
        # A bare key's word as far before it as is read: sixteen marks and nine spaces.
        "private" + "!" * 16 + " " * 9 + "key: " + "hunter8q" * 2,
        # A bare key set off from its word as a name is from its sign: by a subscript, by
        # braces, by an arrow, and by sixteen marks.
        'auth["key"] = "' + "9f8e7d85" * 3 + '"',
        '{"auth": {"key": "' + "9f8e7d86" * 3 + '"}}',
        "api->key = " + "9f8e7d87" * 3,
        "auth" + "!" * 16 + "key: " + "9f8e7d88" * 3,
        # The written-only name set off from its sign by an escape, by marks with a space
        # among them, and by sixteen marks, the most that may stand there.
        "db*pass\\: " + "hunter8e" * 2,
        "db*pass* *: " + "hunter8f" * 2,
        "db*pass" + "*" * 16 + ": " + "hunter8g" * 2,
        # A value past five runs of marks, the longest of seven; a run of eight is a value
        # itself; and a value of eight exactly under the written-only name.
        "the password: * ** *** **** *!*!*!* " + "hunter8h" * 2,
        "the pass: " + "*!" * 4 + " now",
        "db*pass:" + "hunter8z",
        "use np" + "m_" + "a1B2c3D4" * 3 + "ab-_cd",
        # A value of eight that holds marks of its own, past underscores and a space.
        "Log in. __Password:__ aB3*dE`7",
        "pas**sword**: aB*3d*E7",
        "__API__ key: " + "9f8e7d7b" * 3,
        "_**Password**_: " + "hunter8q" * 2,
        "the API _key_: " + "9f8e7d7c" * 3,
        "the **API** **key**: " + "9f8e7d7d" * 3,
        # Tokens told by how they open, each with no name before it.
        "the token is eyJ" + "hbGciOiJIUzI1NiJ9" + ".eyJ" + "zdWIiOiIxMjM0NTY3ODkwIn0" + ".abc",
        *[f"use {opener}" + joined + "a1B2c3D4" * 4 for opener in OPENERS for joined in "_-"],
        "maps use AI" + "za" + "a1B2c3D4" * 4,
        "a session's AS" + "IA" + "A1B2C3D4" * 2,
        # Split by a mark that shows as nothing, which goes out joined.
        "set pass" + "\u200b" + "word: " + "hunter8h" * 2,
        "push with gh" + "\u200d" + "p_" + "A1b2C3d4" * 3,
    ]
    lines = [f"- [ ] {secret}" for secret in secrets]
    # Words that name no secret: `pass` inside a word, and a key no word makes a secret's.
    plain = ["a plain secret, to bypass: everything", "the keyboard's home key: everything-else"]
    # A secret's name over a value of seven: as written with a space after its sign and with
    # none, and as only the page names it. Under eight it is not weighed.
    plain += ["the password: opensez", "db*pass:opensez", "PASS\\_WO\\_RD: opensez"]
    # A word under eight ends the measure, so a sentence under a secret's name is listed.
    plain += ["the password: see the runbook-page"]
    # Past the most that may stand there: seventeen marks between a name and its sign, and
    # between a bare key and its word; and more than a type between a name's sign and the
    # next equals.
    plain += ["db*pass" + "*" * 17 + ": " + "opensez" * 2]
    plain += ["auth" + "!" * 17 + "key: " + "opensez" * 2]
    plain += ["the password: " + "ab " * 10 + "xy= " + "opensez" * 2]
    # A sentence under a secret's name that holds a link: its colon is no second sign. Nor
    # is a value sought at an equals past a colon, which is another place's.
    plain += ["the password: see https://example.org/runbook-page"]
    plain += ["the password: see note: mode=" + "opensez" * 2]
    # One word between a name and a colon that only a space sets off, which is prose.
    plain += ["token usage: dashboards-everywhere", "make the pass faster: currently-slowest"]
    # Two words between a name and an equals that only spaces set off.
    plain += ["set the pass rate limit = " + "opensez" * 2]
    # After a flag under a name: another flag, a value of seven, and nothing. A name with
    # no flag after it gives no value by a space, nor does one a word away from a flag.
    plain += ["deploy --password --verbose-logging", "deploy --password opensez"]
    plain += ["rotate the token --force", "reset password " + "opensez" * 2]
    plain += ["set the password for --user " + "opensez" * 2]
    # The next flag in code marks, which a page shows opening with its dash, and one past a
    # dash alone; and a dash inside a word, after a letter or a digit, which opens no flag.
    plain += ["deploy `--password` `--verbose-logging`", "deploy --token - --verbose-logging"]
    plain += ["a single-token deployment finishes", "oauth2-pass rendering everywhere"]
    # The next flag in bold, in underscores, and on the line a command was carried over to.
    plain += ["**--password** _--verbose-logging_"]
    plain += ["**--password** **--verbose-logging**", "deploy --password \\ --verbose-logging"]
    # A name in one run with sixty-four characters after it, which is no word of its own
    # before a colon or an equals.
    plain += ["password" + "a" * 64 + ": " + "opensez" * 2]
    plain += ["password" + "a" * 64 + " = " + "opensez" * 2]
    # Two words between a name and its sign, each set off by a mark.
    plain += ["the token (old) (new): " + "opensez" * 2]
    # A bare key's word one character further before it than is read.
    plain += ["signing" + "!" * 16 + " " * 10 + "key: " + "opensez" * 2]
    kept.quest(
        OPEN,
        readme(OPEN, "Holds a Key", *lines, *[f"- [ ] {line}" for line in plain]),
        plans__PLAN_1=plan("build", "## Rotate password=hunter6hunter6", "", "- [ ] 1. Do it"),
    )
    kept.quest(HOME, readme(HOME, "Log in with password: hunter7hunter7", "- [ ] 1. Plain"))
    # A secret on a line that carries a box on, one past where a line is cut, one in a field,
    # and a document named like one.
    named = "sk-" + "a1b2c3d4" * 3
    kept.quest(
        ENDED,
        readme(
            ENDED,
            "Carries",
            "- [ ] carried on",
            "  with password: hunter9hunter9",
            "- [ ] " + "word " * 130 + "password: hunterAhunterA",
            updated="token: hunterBhunterB",
        ),
        **{f"plans__{named}": plan("build", "- [ ] 1. Under a secret's name")},
    )
    assert kept.run().returncode == 0
    carries = kept.listed()[ENDED]
    assert "updated" not in carries
    assert (carries["open"], carries["unread_documents"]) == (2, 1)
    assert [sorted(item) for item in carries["documents"][0]["items"]] == [
        ["heading", "line", "withheld"]
    ] * 2
    said, planned = kept.listed()[OPEN]["documents"]
    assert planned["items"] == [{"line": 9, "heading": "", "text": "1. Do it"}]
    titled = kept.listed()[HOME]
    shaped = "it holds something shaped like a secret"
    assert (titled["title"], titled.get("title_withheld")) == ("", shaped)
    items = said["items"]
    withheld = [sorted(item) for item in items[: len(secrets)]]
    kept_back = [secret for secret, item in zip(secrets, withheld, strict=True) if "text" in item]
    assert kept_back == [], briefly(kept_back)
    assert [item["text"] for item in items[len(secrets) :]] == plain
    assert kept.index()["withheld"] == len(secrets) + 1 + 2
    written = b"".join(path.read_bytes() for path in kept.into.iterdir())
    assert named.encode() not in written
    leaked = [secret for secret in secrets if max(secret.split(), key=len).encode() in written]
    assert leaked == [], briefly(leaked)
    assert b"hunter" not in written
    assert b"ghp_" not in written


def a_long_line_is_cut_and_says_so(kept: Kept) -> None:
    kept.quest(OPEN, readme(OPEN, "Runs Long", "- [ ] " + "word " * 400, "- [ ] short"))
    assert kept.run().returncode == 0
    long, short = kept.listed()[OPEN]["documents"][0]["items"]
    assert (len(long["text"]), long["cut"]) == (MOST, True)
    assert "cut" not in short


def a_box_inside_a_fence_is_no_open_line(kept: Kept) -> None:
    # A fence line with a word after it closes nothing, so the example stays in its block.
    body = ["## Shape", "", "```markdown", "## An Example", "```sh", "- [ ] an example", "```"]
    # A fence nothing closes hides nothing under it.
    after = ["- [ ] 1. Real", "~~~", "- [ ] 2. Under a stray mark"]
    # A fence closes at its own mark alone, so the stray one above pairs with none of these;
    # a longer fence holds a shorter; and prose that opens with code is no fence.
    after += ["```sh", "- [ ] an example under the stray mark", "```"]
    after += ["````", "```", "- [ ] an example in a block in a block", "```", "````"]
    after += ["```code``` in prose", "- [ ] 3. Under prose"]
    # Were that prose a fence, the close of the block under it would hide the box between.
    after += ["```sh", "- [ ] an example in a last block", "```", "- [ ] 4. After a block"]
    kept.quest(OPEN, readme(OPEN, "Shows a Shape", *body, *after))
    assert kept.run().returncode == 0
    assert kept.listed()[OPEN]["documents"][0]["items"] == [
        {"line": 16, "heading": "Shape", "text": "1. Real"},
        {"line": 18, "heading": "Shape", "text": "2. Under a stray mark"},
        {"line": 28, "heading": "Shape", "text": "3. Under prose"},
        {"line": 32, "heading": "Shape", "text": "4. After a block"},
    ]


def what_no_page_shows_is_left_out_or_withheld_with_why(kept: Kept) -> None:
    # Joined here, so the source never holds the shape of a token.
    token = "gh" + "p_" + "A1b2C3d4" * 3
    # Past its cut a line is weighed a little further, and what shows as nothing takes none
    # of that room: weighed with those marks counted, this token's head alone would be in it.
    behind = f"- [ ] 2. {'x' * (MOST - 30)} {'\u200b' * (WEIGHED + 15)}{token}"
    # A terminal's order goes whole, so a token against a colour is weighed as one.
    coloured = f"- [ ] 3. use \x1b[32m{token}\x1b[0m for it"
    # And what reads as an order that would take a token's first letter with it lets none
    # of it through: a line is weighed as a page shows it too.
    eaten = f"- [ ] 5. use \x1b[{token} for it"
    lines = ["- [ ] 1.\tA\u200b line\x07", behind, coloured, "- [ ] 4. \x1b[1mBold\x1b[0m words"]
    # More orders than a word in a colour takes, and a line is withheld as holding them.
    lines += [eaten, "- [ ] 6. \x1b[1mone\x1b[0m and \x1b[4mtwo"]
    # A heading of a word in a colour goes over its lines, and one of more is left blank.
    lines += ["## \x1b[1mBold\x1b[0m", "- [ ] 7. Under it"]
    lines += ["## \x1b[1mOne\x1b[0m and \x1b[4mtwo", "- [ ] 8. Under none"]
    # A heading whose line ends as some machines end one is a word in a colour all the same.
    lines += ["## \x1b[1mTurned\x1b[0m\r", "- [ ] 9. Under a line that ends twice\r"]
    # A carriage's return inside a line parts words on a page and is nothing elsewhere.
    lines += [f"- [ ] 10. run it\r{token[:9]}\u200b{token[9:]}"]
    # And a line that shows as nothing for longer than is gone through is withheld as that.
    lines += [f"- [ ] 11. {'\u200b' * 70_000}after"]
    kept.quest(OPEN, readme(OPEN, "Tit\u202ele\x1b[31m", *lines))
    kept.quest(HOME, readme(HOME, "\x1b[1mA\x1b[0m \x1b[4mtitle", "- [ ] 1. Open"))
    # A title that shows as nothing for longer than is gone through is withheld as a line is.
    kept.quest(ENDED, readme(ENDED, f"{'\u200b' * 70_000}Far", "- [ ] 1. Open"))
    assert kept.run().returncode == 0
    quest = kept.listed()[OPEN]
    assert quest["title"] == "Title"
    first, second, third, fourth, fifth, sixth, *under = quest["documents"][0]["items"]
    ninth, tenth, eleventh = under[2:]
    assert [item["heading"] for item in under] == ["Bold", "", "Turned", "Turned", "Turned"]
    assert ninth["text"] == "9. Under a line that ends twice"
    # Each line and title withheld is counted, whatever it was withheld for.
    held = ("behind", "coloured", "eaten", "sixth", "tenth", "eleventh", "a title", "another")
    assert kept.index()["withheld"] == len(held)
    assert (first["text"], fourth["text"]) == ("1. A line", "4. Bold words")
    too_far = "it shows as nothing for longer than a line is gone through"
    assert (eleventh.get("text"), eleventh["withheld"]) == (None, too_far)
    for withheld in (second, third, fifth, tenth):
        assert "text" not in withheld, "a line holding a token went out"
        assert withheld["withheld"] == "it holds something shaped like a secret"
    ordered = "it holds more of a terminal's control codes than the 2 a line is weighed with"
    assert (sixth.get("text"), sixth["withheld"]) == (None, ordered)
    titled = kept.listed()[HOME]
    assert (titled["title"], titled.get("title_withheld")) == ("", ordered)
    far = kept.listed()[ENDED]
    assert (far["title"], far.get("title_withheld")) == ("", too_far)
    written = b"".join(path.read_bytes() for path in kept.into.iterdir())
    assert written.count(token[1:10].encode()) == 0, "part of a token went out"


def spent(before: os.times_result, after: os.times_result) -> float:
    """Give the seconds of the machine's time the programs run between two readings took."""
    began = before.children_user + before.children_system
    return after.children_user + after.children_system - began


def a_document_no_person_wrote_costs_a_pass_little(kept: Kept) -> None:
    # Each of these once took a pass longer than its hour: a line of one long run of marks,
    # a plan of fences nothing closes, and a plan of nothing but boxes.
    run = "- [ ] 1. " + "a-b_" * 100_000 + " password: " + "hunter9z" * 2
    # Lines of little but places a value may be given, each of which a name is sought before.
    worst = "- [ ] " + ("a" * 64 + "=" * 32) * 17
    given = [worst] * GIVEN_LINES
    flags = ["- [ ] deploy" + " -pass a" * 200] * FLAG_LINES
    stray = ["~~~x"] * 50_000
    # Each fence shorter than the last, over a long tail: a search to the end for each, so a
    # document of more of them than a person writes is turned away.
    falling = ["~" * length + "x" for length in range(1500, 2, -1)] + [""] * 300_000
    few = ["~" * length + "x" for length in range(18, 2, -1)]
    # One fence about a long run of lines, which is marked a line a byte and not a line a number.
    long_fence = [""] * 300_000
    kept.quest(
        OPEN,
        readme(OPEN, "Pasted Into", run, "- [ ] 2. After it"),
        plans__PLAN_1=plan("build", *stray, "- [ ] 1. Under them all"),
        plans__PLAN_2=plan("build", *["- [ ] x"] * (MOST_BOXES + 1)),
        plans__PLAN_3=plan("build", *["- [ ] x"] * MOST_BOXES),
        plans__PLAN_4=plan("build", *falling, "- [ ] 1. Under too many"),
        plans__PLAN_5=plan("build", *few, "- [ ] 1. Under a few"),
        plans__PLAN_6=plan("build", "~~~", *long_fence, "- [ ] in it", "~~~", "- [ ] 1. After it"),
        **{f"plans__PLAN_7{more}": plan("build", *given) for more in range(GIVEN_PLANS)},
        **{f"plans__PLAN_8{more}": plan("build", *flags) for more in range(FLAG_PLANS)},
    )
    seen = kept.root / "state" / "seen.json"
    reads = ["--reads-for", str(READS_HERE), "--weighs-for", str(READS_HERE)]
    before = os.times()
    ran = kept.run("--seen", str(seen), *reads)
    after = os.times()
    assert ran.returncode == 0
    # A pass that stopped reading afresh would fail what follows as if it read wrongly.
    slow = "the machine is too full or too slow for this case: the pass stopped reading afresh"
    assert "gone on too long" not in ran.stderr, slow
    cost = spent(before, after)
    dear = f"the pass took {cost:.0f} seconds of the machine's time: its documents cost "
    assert cost < MOST_COST, dear + f"more than the {MOST_COST} they may, on this machine"
    # A document turned away for what it holds is kept as that, and not gone through again.
    settled = {
        Path(name).name: file["refused"]
        for name, file in json.loads(seen.read_text())["files"].items()
        if "refused" in file
    }
    assert sorted(settled) == ["PLAN_2.md", "PLAN_4.md"], settled
    again = kept.run("--seen", str(seen))
    assert (again.returncode, kept.index()["files_read"]) == (0, 0)
    assert [line for line in again.stderr.splitlines() if "is not counted" in line] == [
        line for line in ran.stderr.splitlines() if "is not counted" in line
    ]
    quest = kept.listed()[OPEN]
    fits = "the plans before the dense ones no longer fit a part: an item grew"
    assert len(quest["documents"]) > len(("said", "strays", "most", "some", "fence")), fits
    said, strays, most, some, fence, *dense = quest["documents"]
    # Every one of them is counted as open, in a part or past its room, and none is a
    # secret: the index counts each line withheld, listed or not.
    listed = sum(len(document["items"]) for document in dense)
    assert listed > 0, "no dense line is listed"
    lines = len(given) * GIVEN_PLANS + len(flags) * FLAG_PLANS
    assert listed + quest["unlisted"] == lines
    assert kept.index()["withheld"] == 0
    assert [item["text"] for item in some["items"]] == ["1. Under a few"]
    assert [item["text"] for item in fence["items"]] == ["1. After it"]
    assert (
        "PLAN_4.md is not counted: it holds more than 16 fences that nothing closes" in ran.stderr
    )
    long, after = said["items"]
    assert (len(long["text"]), long["cut"], after["text"]) == (MOST, True, "2. After it")
    assert [item["text"] for item in strays["items"]] == ["1. Under them all"]
    assert (most["name"], len(most["items"])) == ("plans/PLAN_3.md", MOST_BOXES)
    assert quest["unread_documents"] == UNCOUNTED
    assert "PLAN_2.md is not counted: it leaves more than 5000 lines open" in ran.stderr
    # It is turned away by the word kept of it, not gone through for one: a word put there
    # is the word said. Mended, it is read, listed and kept as any other.
    seen.write_text(seen.read_text().replace(settled["PLAN_2.md"], "as was kept"))
    assert "PLAN_2.md is not counted: as was kept" in kept.run("--seen", str(seen)).stderr
    mended = kept.quests / OPEN / "plans" / "PLAN_2.md"
    mended.write_text(plan("build", "- [ ] 1. Mended"))
    assert (kept.run("--seen", str(seen)).returncode, kept.index()["files_read"]) == (0, 1)
    assert kept.listed()[OPEN]["unread_documents"] == UNCOUNTED - 1
    assert "refused" not in json.loads(seen.read_text())["files"][str(mended)]


def a_run_of_spaces_or_signs_under_a_name_costs_a_pass_little(kept: Kept) -> None:
    # Spaces before a value that never comes, a sign after every name, and a mark more than
    # may stand before a sign, each behind a run of spaces: were a run of spaces measured
    # more ways than one, a line of these would cost a pass its clock.
    lines = ["password:" + " " * 900 + "tbd", "pass" + ": " * 400]
    lines += ["pass" + (" " * 50 + "*") * 17 + ":"]
    kept.quest(OPEN, readme(OPEN, "Aligned", *[f"- [ ] {line}" for line in lines]))
    assert kept.run().returncode == 0
    (said,) = kept.listed()[OPEN]["documents"]
    assert (len(said["items"]), kept.index()["withheld"]) == (len(lines), 0)


def a_part_is_under_its_most_at_every_size(kept: Kept) -> None:
    # One quest alone in its part, grown a byte at a time across the most a part may be.
    def size(lines: int, last: int) -> tuple[int, bool]:
        body = [f"- [ ] {at}. a line of some length" for at in range(lines)]
        kept.quest(OPEN, readme(OPEN, "Wide", *body, "- [ ] " + "x" * last))
        assert kept.run().returncode == 0
        (part,) = kept.index()["parts"]
        assert part["bytes"] < PART
        return part["bytes"], "unlisted" in kept.listed()[OPEN]

    some = 2000
    small, _ = size(some, 1)
    each = size(some + 1, 1)[0] - small
    lines = some + (PART - 300 - small) // each
    near, cut = size(lines, 1)
    assert not cut, "a hypha three hundred bytes under a part is listed whole"
    assert PART - 600 < near < PART - 10
    told = [size(lines, last)[1] for last in range(PART - near - 12, PART - near + 3)]
    assert told == sorted(told), "once a hypha is too large for a part it stays cut as it grows"
    assert told[0] is False
    assert told[-1] is True


def a_quest_larger_than_a_part_lists_what_fits(kept: Kept) -> None:
    lines = [f"- [ ] {at}. " + "a line of some length " * 27 for at in range(300)]
    kept.quest(OPEN, readme(OPEN, "Very Long", *lines), plans__PLAN_1=plan("build", *lines, *lines))
    kept.quest(ENDED, readme(ENDED, "Short", "- [ ] 1. One"))
    assert kept.run().returncode == 0
    # `listed` holds each part to the most a part may be.
    listed = kept.listed()
    long = listed[OPEN]
    shown = sum(len(document["items"]) for document in long["documents"])
    assert long["open"] == len(lines) * 3
    assert 0 < shown < long["open"]
    assert long["unlisted"] == long["open"] - shown
    assert listed[ENDED]["open"] == 1
    assert kept.index()["open_lines"] == long["open"] + 1


def a_quests_seats_are_the_sessions_its_record_calls_active(kept: Kept) -> None:
    sessions = """sessions:
  - id: 01a1f4ec
    status: active
    process:
      hostId: a-machine
  - id: 01a20a2b
    status: active
    process:
      hostId: "42"
  - id: 01a20a2c
    status: detached
    process:
      hostId: another
  - id: 01a20a2d
    status: active
    process:
      hostId: taken-out
budget: none
  - id: not-a-seat"""
    text = readme(OPEN, "Seated").replace("status: active\n", f"status: active\n{sessions}\n", 1)
    folder = kept.quest(OPEN, text)
    # A room keeps its own sessions beside the README, and names those of it that it took out.
    (folder / "attachments").mkdir()
    room = {
        "sessions": [
            {"id": "01a2f00d", "status": "active", "process": {"hostId": "not-this"}},
            {"id": "01a2f00e", "status": "detached"},
            {"id": "sk-" + "a1b2c3d4" * 3, "status": "active"},
        ],
        "gone": ["01a20a2d"],
    }
    (folder / "attachments" / "sessions-from-room-7.json").write_text(json.dumps(room))
    (folder / "attachments" / "sessions-from-torn.json").write_text("{")
    # A room named like a key is no seat's host: its name would go out.
    keyed = {"sessions": [{"id": "01a2f00f", "status": "active"}]}
    named = "sessions-from-sk-" + "a1b2c3d4" * 3 + ".json"
    (folder / "attachments" / named).write_text(json.dumps(keyed))
    # What a room took out is the README's own: never a session another room holds. A file
    # of another shape, or nested past reading, says nothing and costs nothing.
    (folder / "attachments" / "sessions-from-zeta.json").write_text('{"gone": ["01a2f00d"]}')
    (folder / "attachments" / "sessions-from-odd.json").write_text('{"sessions": 1, "gone": 2}')
    (folder / "attachments" / "sessions-from-deep.json").write_text("[" * 200_000)
    (folder / "attachments" / "sessions-from-folder.json").mkdir()
    assert kept.run().returncode == 0
    assert kept.listed()[OPEN]["seats"] == [
        {"id": "01a1f4ec", "host": "a-machine"},
        {"id": "01a20a2b", "host": "42"},
        {"id": "01a2f00d", "host": "room-7"},
    ]


def a_quests_ties_are_those_its_record_keeps_to_other_hyphae(kept: Kept) -> None:
    ties = """ties:
  - cause: nourishes
    to: QEST-20260101-CARRID
    since: 2026-01-05T10:00:00.000Z
  - cause: "draws"
    to: 'QEST-20260102-FEEDER'
  - to: HYPH-20260103-BESIDE
    cause: fuses
  - cause: nourishes
    to: QEST-20260101-CARRID
  - cause: admires
    to: QEST-20260104-NOTONE
  - cause: nourishes
    to: somewhere
  - cause: draws
budget: none
  - cause: draws
    to: QEST-20260105-OUTSDE"""
    tied = [
        {"cause": "nourishes", "to": "QEST-20260101-CARRID"},
        {"cause": "draws", "to": "QEST-20260102-FEEDER"},
        {"cause": "fuses", "to": "HYPH-20260103-BESIDE"},
    ]
    text = readme(OPEN, "Tied").replace("status: active\n", f"status: active\n{ties}\n", 1)
    kept.quest(OPEN, text)
    # One kept home says its ties too: each is an id, as the parent it names is.
    home = readme(HOME, "A Private Matter", "- [ ] A private line", documents="home")
    kept.quest(HOME, home.replace("status: active\n", f"status: active\n{ties}\n", 1))
    other = "QEST-20261204-UNTIED"
    kept.quest(other, readme(other, "Untied", "- [ ] A line"))
    assert kept.run().returncode == 0
    listed = kept.listed()
    assert listed[OPEN]["ties"] == tied
    assert listed[HOME]["ties"] == tied
    assert "ties" not in listed[other]


def an_ended_hypha_says_the_cells_its_seal_put_its_unticked_lines_to(kept: Kept) -> None:
    def sealed(name: str, to: str, message: str = "") -> None:
        keys = {"unticked-put-to": to, "unticked-put-at": '"2026-12-04T10:00:00.000Z"'}
        keys |= {"unticked-put-as": message} if message else {}
        kept.quest(name, readme(name, "Over", "- [ ] 1. Shown", status="concluded", **keys))

    bare, odd, none = (f"QEST-20261204-{short}" for short in ("BAREPT", "ODDPUT", "NOPUTS"))
    sealed(ENDED, "SKIFF1, TERN22, SKIFF1", "ab12cd34")
    sealed(bare, '"SKIFF1"', "no id at all")
    # A name in no shape an address has says the line reached someone this can't name.
    sealed(odd, "SKIFF1, somewhere far")
    sealed(none, "")
    # One grown again keeps the keys until it is sealed again: they say nothing of it open.
    keys = {"unticked-put-to": "SKIFF1"}
    kept.quest(OPEN, readme(OPEN, "Grown Again", "- [ ] A line", **keys))
    assert kept.run().returncode == 0
    left = kept.left()
    assert left[ENDED]["put"] == {"to": ["SKIFF1", "TERN22"], "as": "ab12cd34"}
    assert left[bare]["put"] == {"to": ["SKIFF1"]}
    assert "put" not in left[odd]
    assert "put" not in left[none]
    assert "put" not in kept.listed()[OPEN]


def many_quests_go_in_parts_no_larger_than_one_may_be(kept: Kept) -> None:
    lines = [f"- [ ] {at}. " + "a line of some length " * 20 for at in range(40)]
    names = [f"QEST-20261205-{at:06d}" for at in range(30)]
    for name in names:
        kept.quest(name, readme(name, "One of Many", *lines))
    # Some that ended lately, whose parts go by the pass's letter as the open quests' do.
    over = [f"QEST-20261204-{at:06d}" for at in range(15)]
    for name in over:
        kept.quest(name, readme(name, "Over", *lines, status="concluded"))
    # Parts a longer pass left, of the open and of the ended, and one under the name parts
    # first went by.
    kept.into.mkdir()
    stales = ("-09.json", "-00.jsonl", "-ended.json", "-b-07.json", "-left-b-07.json")
    for stale in stales:
        (kept.into / f"open-quests{stale}").write_text("[]")
    (kept.into / ".open-quests-a-00.json.4242.new").write_text("[")
    (kept.into / ".open-quests.json.4242.new").write_text("{")
    (kept.into / "another-file.json").write_text("{}")
    # Each pass lays its parts under the letter the last didn't, and leaves the last's whole
    # until the pass after lays over them, for one still copying them as the index turned.
    last = ["open-quests-b-07.json", "open-quests-left-b-07.json"]
    for letter in ("a", "b", "a"):
        assert kept.run().returncode == 0
        assert list(kept.listed()) == names
        index = kept.index()
        parts = [part["name"] for part in index["parts"]]
        assert len(parts) > 1
        astray = [name for name in parts if not name.startswith(f"open-quests-{letter}-")]
        assert astray == []
        lefts = [part["name"] for part in index["left"]["parts"]]
        assert len(lefts) > 1
        astray = [name for name in lefts if not name.startswith(f"open-quests-left-{letter}-")]
        assert astray == []
        assert sorted(kept.left()) == over
        ours = [*parts, f"open-quests-ended-{letter}.json", *lefts]
        assert sorted(path.name for path in kept.into.iterdir()) == sorted(
            [*ours, *last, "another-file.json", "open-quests.json"]
        )
        last = ours


def a_pass_that_stops_midway_leaves_the_last_list_whole(kept: Kept) -> None:
    kept.quest(OPEN, readme(OPEN, "Listed Twice", "- [ ] 1. First"))
    assert kept.run().returncode == 0
    kept.quest(OPEN, readme(OPEN, "Listed Twice", "- [ ] 1. First", "- [ ] 2. Second"))
    # The next pass can lay its parts and not what follows them.
    in_the_way = kept.into / "open-quests-ended-b.json"
    (in_the_way / "held").mkdir(parents=True)
    assert kept.run().returncode != 0
    assert kept.listed()[OPEN]["open"] == 1
    assert [path.name for path in kept.into.iterdir() if path.name.endswith(".new")] == []
    (in_the_way / "held").rmdir()
    in_the_way.rmdir()
    assert kept.run().returncode == 0
    assert kept.listed()[OPEN]["open"] == 1 + 1


def only_a_file_that_moved_is_read_again(kept: Kept) -> None:
    seen = ["--seen", str(kept.root / "state" / "seen.json")]
    folder = kept.quest(
        OPEN, readme(OPEN, "Watched", "- [ ] 1. First"), plans__PLAN_1=plan("build")
    )
    kept.quest(ENDED, readme(ENDED, "Over", status="concluded"))
    assert kept.run(*seen).returncode == 0
    files = 3
    assert kept.index()["files_read"] == files
    assert kept.run(*seen).returncode == 0
    assert kept.index()["files_read"] == 0
    assert kept.listed()[OPEN]["open"] == 1
    (folder / "plans" / "PLAN_1.md").write_text(plan("build", "- [ ] 1. Added since"))
    assert kept.run(*seen).returncode == 0
    assert kept.index()["files_read"] == 1
    assert kept.listed()[OPEN]["open"] == 1 + 1
    # Ticking a box leaves a file's size as it was.
    ticked = readme(OPEN, "Watched", "- [x] 1. First")
    assert len(ticked) == (folder / "README.md").stat().st_size
    (folder / "README.md").write_text(ticked)
    assert kept.run(*seen).returncode == 0
    assert kept.index()["files_read"] == 1
    assert kept.listed()[OPEN]["open"] == 1
    # What another program kept, or what can't be read, costs a pass nothing but the reading.
    for torn in (json.dumps(json.loads(Path(seen[1]).read_text()) | {"program": "another"}), "{"):
        Path(seen[1]).write_text(torn)
        assert kept.run(*seen).returncode == 0
        assert kept.index()["files_read"] == files


def a_pass_gone_on_too_long_reads_nothing_afresh_and_lays_its_list(kept: Kept) -> None:
    seen = ["--seen", str(kept.root / "state" / "seen.json")]
    late = [*seen, "--reads-for", "0"]
    folder = kept.quest(
        OPEN,
        readme(OPEN, "Watched", "- [ ] 1. First"),
        plans__PLAN_1=plan("build", "- [ ] 1. In a plan"),
    )
    kept.quest(ENDED, readme(ENDED, "Over", status="concluded"))
    # With no time to read in, each quest is named as unread, and the list is laid.
    first = kept.run(*late)
    assert first.returncode == 0, first.stderr
    index = kept.index()
    assert (index["quests"], index["ended"], index["unread"]) == (0, 0, [OPEN, ENDED])
    assert first.stderr.count("gone on too long to read it afresh") == len(index["unread"])
    # What a pass with time read, one with none still lists, reading nothing.
    assert kept.run(*seen).returncode == 0
    assert kept.run(*late).returncode == 0
    index = kept.index()
    assert (index["quests"], index["ended"], index["unread"]) == (1, 1, [])
    assert (index["files_read"], kept.listed()[OPEN]["open"]) == (0, 1 + 1)
    # A document that moved since is counted unread and its quest listed without it, and
    # nothing is kept of it, so the next pass with time reads it.
    (folder / "plans" / "PLAN_1.md").write_text(plan("build", "- [ ] 1. One", "- [ ] 2. Two"))
    assert kept.run(*late).returncode == 0
    quest = kept.listed()[OPEN]
    assert (quest["open"], quest["unread_documents"]) == (1, 1)
    assert kept.index()["unread_documents"] == 1
    assert kept.run(*seen).returncode == 0
    quest = kept.listed()[OPEN]
    assert (quest["open"], quest.get("unread_documents")) == (1 + 2, None)
    assert kept.index()["files_read"] == 1
    # A README that moved costs a late pass its quest, and not what was kept of its plan.
    (folder / "README.md").write_text(readme(OPEN, "Watched Again", "- [ ] 1. First"))
    assert kept.run(*late).returncode == 0
    assert kept.index()["unread"] == [OPEN]
    assert kept.run(*seen).returncode == 0
    assert (kept.index()["files_read"], kept.listed()[OPEN]["open"]) == (1, 1 + 2)


def what_a_pass_didnt_ask_after_stays_kept_while_its_file_is_there(kept: Kept) -> None:
    record = kept.root / "state" / "seen.json"
    seen = ["--seen", str(record)]
    folder = kept.quest(
        OPEN,
        readme(OPEN, "Watched", "- [ ] 1. First"),
        plans__PLAN_1=plan("build", "- [ ] 1. One", "- [ ] 2. Two"),
    )
    other = kept.quest(HOME, readme(HOME, "Beside It"), plans__PLAN_1=plan("build", "- [ ] 1."))
    assert kept.run(*seen).returncode == 0
    # What a pass kept of a quest's documents stays kept while the quest is long over, and
    # the pass asks after none of them.
    (folder / "README.md").write_text(readme(OPEN, "Watched", status="concluded"))
    ago = time.time() - 22 * 24 * HOUR
    os.utime(folder / "README.md", (ago, ago))
    assert kept.run(*seen).returncode == 0
    index = kept.index()
    assert (index["ended"], index["left"]["quests"], index["files_read"]) == (1, 0, 1)
    (folder / "README.md").write_text(readme(OPEN, "Watched", "- [ ] 1. First"))
    assert kept.run(*seen).returncode == 0
    assert (kept.index()["files_read"], kept.listed()[OPEN]["open"]) == (1, 1 + 2)
    # Nor after any file of a quest whose folder it can't reach, which may be there still.
    # An account that may reach any folder, as a build's may be, has none to be refused.
    if os.geteuid():
        folder.chmod(0)
        try:
            unreached = kept.run(*seen)
        finally:
            folder.chmod(0o755)
        assert (unreached.returncode, kept.index()["unread"]) == (0, [OPEN])
        assert kept.run(*seen).returncode == 0
        assert (kept.index()["files_read"], kept.index()["unread"]) == (0, [])
    else:
        print("not run as this account: a folder it may not reach is refused")
    # What it kept of a file that has gone, or whose folder is one no more, it lets go, as
    # it does a name no file can have, which a damaged record may hold and costs it nothing.
    (other / "plans" / "PLAN_1.md").unlink()
    (folder / "plans" / "PLAN_1.md").unlink()
    (folder / "plans").rmdir()
    (folder / "plans").write_text("")
    damaged = json.loads(record.read_text())
    damaged["files"]["no\x00name"] = {"mark": [], "holds": {}}
    record.write_text(json.dumps(damaged))
    assert (kept.run(*seen).returncode, kept.index()["files_read"]) == (0, 0)
    held = sorted(json.loads(record.read_text())["files"])
    assert held == [str(folder / "README.md"), str(other / "README.md")], held


def a_document_dearer_than_a_pass_has_time_for_is_left_midway_once(kept: Kept) -> None:
    # Words of the dearest kind, a word in a colour over places a value may be given: so
    # many take a pass over a minute to weigh, as boxes or as headings, and it reads afresh
    # for four seconds of it. Read to its end, the first would be listed and the second, which
    # leaves nothing open, not counted.
    boxes = [f"- [ ] {DEAR}"] * 2500
    headings = [f"## {DEAR}"] * 2500
    short = ["--seen", str(kept.root / "state" / "seen.json"), "--reads-for", "4"]
    for document in (boxes, headings):
        kept.quest(HOME, readme(HOME, "After It", "- [ ] 1. Open"))
        kept.quest(
            OPEN,
            readme(OPEN, "Pasted Into", "- [ ] 1. Open"),
            plans__PLAN_1=plan("build", *document),
        )
        ran = kept.run(*short)
        assert ran.returncode == 0, ran.stderr
        # What it got to before then is listed, the document counted, what came after named.
        quest = kept.listed()[OPEN]
        assert (quest["title"], quest["open"], quest["unread_documents"]) == ("Pasted Into", 1, 1)
        assert kept.index()["unread"] == [HOME]
        assert ran.stderr.count("gone on too long to read it afresh") == 1, ran.stderr
        assert ran.stderr.count("alone takes over half the time a pass reads in") == 1, ran.stderr
        # The next pass keeps what that one read, weighs the document no more, and reads on.
        ran = kept.run(*short)
        assert ran.returncode == 0, ran.stderr
        index = kept.index()
        assert (index["unread"], index["files_read"], index["unread_documents"]) == ([], 1, 1)
        assert kept.listed()[HOME]["open"] == 1
        assert "gone on too long" not in ran.stderr, ran.stderr
        assert ran.stderr.count("alone takes over half the time a pass reads in") == 1, ran.stderr
        # So does the one after, which has the time for a quest that moved since.
        kept.quest(HOME, readme(HOME, "After It", "- [ ] 1. Open", "- [ ] 2. More"))
        ran = kept.run(*short)
        assert ran.returncode == 0, ran.stderr
        index = kept.index()
        assert (index["unread"], index["files_read"], index["unread_documents"]) == ([], 1, 1)
        assert kept.listed()[HOME]["open"] == 1 + 1
        assert ran.stderr.count("alone takes over half the time a pass reads in") == 1, ran.stderr


def a_quest_moved_when_its_newest_file_did(kept: Kept) -> None:
    folder = kept.quest(OPEN, readme(OPEN, "Dated"), plans__PLAN_1=plan("build"))
    (folder / "attachments" / "journey").mkdir(parents=True)
    entry = folder / "attachments" / "journey" / "2026-12-06-a-machine.md"
    entry.write_text("- **2026-12-06**: said\n")
    # Noon on 1, 2 and 6 December 2026, in UTC.
    for path, at in [
        (folder / "README.md", 1796126400),
        (folder / "plans" / "PLAN_1.md", 1796212800),
    ]:
        os.utime(path, (at, at))
    os.utime(entry, (1796558400, 1796558400))
    assert kept.run().returncode == 0
    assert kept.listed()[OPEN]["moved"] == "2026-12-06T12:00Z"
    # Noon on 7 December: a plan written after the Journey's last word.
    os.utime(folder / "plans" / "PLAN_1.md", (1796644800, 1796644800))
    assert kept.run().returncode == 0
    assert kept.listed()[OPEN]["moved"] == "2026-12-07T12:00Z"


def what_cant_be_read_is_said_and_costs_only_itself(kept: Kept) -> None:
    whole = kept.quest(OPEN, readme(OPEN, "Whole", "- [ ] 1. Here"), plans__PLAN_1=plan("build"))
    # A folder still being made, and folders that are no quest's.
    (kept.quests / "QEST-20261206-NOREAD").mkdir(parents=True)
    kept.quest("QEST-short", readme("QEST-short", "No Hypha's Name", "- [ ] 1. Not listed"))
    (kept.quests / "QEST-20261206-LINKED").symlink_to(whole)
    # A README that is a pipe, which a pass must not wait on, and one that is a link.
    piped = kept.quests / "QEST-20261207-PIPED0"
    piped.mkdir()
    os.mkfifo(piped / "README.md")
    linked = kept.quests / "QEST-20261207-LINKS0"
    linked.mkdir()
    (linked / "README.md").symlink_to(whole / "README.md")
    # A document that is a link, one under no document's name, and one that is a folder.
    (whole / "plans" / "PLAN_2.md").symlink_to(whole / "README.md")
    (whole / "plans" / "a plan.md").write_text(plan("build", "- [ ] 1. Under no name"))
    (whole / "plans" / "PLAN_3.md").mkdir()
    ran = kept.run()
    assert ran.returncode == 0
    listed = kept.listed()
    assert list(listed) == [OPEN]
    # The three it turned away may leave work open, so each is counted, and that is said.
    assert (listed[OPEN]["open"], listed[OPEN]["unread_documents"]) == (1, 3)
    assert f"{OPEN}: 3 of its documents are no plain file under a document's name" in ran.stderr
    assert kept.index()["unread"] == ["QEST-20261207-LINKS0", "QEST-20261207-PIPED0"]
    assert "QEST-20261207-PIPED0 is not listed: it is no plain file" in ran.stderr
    assert "QEST-20261207-LINKS0 is not listed: " in ran.stderr


def a_document_that_cant_be_read_is_counted_as_unread(kept: Kept) -> None:
    folder = kept.quest(
        OPEN, readme(OPEN, "Half Read", "- [ ] 1. Here"), plans__PLAN_1=plan("build")
    )
    # More than a document may be, as a file with nothing in it but its length.
    with (folder / "plans" / "PLAN_1.md").open("wb") as file:
        file.truncate(MOST_READ + 1)
    ran = kept.run()
    assert ran.returncode == 0
    assert (kept.listed()[OPEN]["open"], kept.listed()[OPEN]["unread_documents"]) == (1, 1)
    assert kept.index()["unread_documents"] == 1
    assert "PLAN_1.md is not counted: " in ran.stderr


def no_quests_to_read_is_a_failure_that_writes_nothing(kept: Kept) -> None:
    ran = kept.run()
    assert ran.returncode == 1
    assert "is no folder" in ran.stderr
    assert not kept.into.exists(), "a pass with no hyphae to read writes no folder"
    # An account that has kept no quest yet lists none; quests gone from under a list don't.
    kept.quests.mkdir()
    for _ in range(2):
        assert kept.run().returncode == 0
        assert kept.index()["quests"] == 0
    seen = ["--seen", str(kept.root / "state" / "seen.json")]
    kept.quest(OPEN, readme(OPEN, "Here Now", "- [ ] 1. Here"))
    assert kept.run(*seen).returncode == 0
    (kept.quests / OPEN).rename(kept.root / "astray")
    ran = kept.run(*seen)
    assert ran.returncode == 1
    assert "holds no hypha now" in ran.stderr
    assert kept.listed()[OPEN]["open"] == 1
    # Nor is what was kept of them forgotten: back as they were, none is read again.
    (kept.root / "astray").rename(kept.quests / OPEN)
    assert (kept.run(*seen).returncode, kept.index()["files_read"]) == (0, 0)
    # Nor do quests gone from under a list that a late pass could only name as unread.
    assert kept.run("--reads-for", "0").returncode == 0
    assert (kept.index()["quests"], kept.index()["unread"]) == (0, [OPEN])
    (kept.quests / OPEN).rename(kept.root / "astray")
    assert kept.run().returncode == 1
    assert kept.index()["unread"] == [OPEN]


def one_pass_writes_at_a_time(kept: Kept) -> None:
    seen = ["--seen", str(kept.root / "state" / "seen.json")]
    # A state folder that is a file, where nothing can be kept.
    (kept.root / "full").write_text("")
    nowhere = ["--seen", str(kept.root / "full" / "seen.json")]
    kept.quest(OPEN, readme(OPEN, "Listed Once", "- [ ] 1. First"))
    assert kept.run(*seen).returncode == 0
    kept.quest(OPEN, readme(OPEN, "Listed Once", "- [ ] 1. First", "- [ ] 2. Second"))
    held = os.open(kept.into, os.O_RDONLY)
    try:
        fcntl.flock(held, fcntl.LOCK_EX)
        ran = kept.run(*seen)
        unkept = kept.run(*nowhere)
    finally:
        os.close(held)
    assert ran.returncode == 1
    assert "another pass is writing it" in ran.stderr
    assert kept.listed()[OPEN]["open"] == 1
    # One that can't keep what it read says that too, and why no list is laid all the same.
    assert unkept.returncode == 1
    assert "another pass is writing it" in unkept.stderr
    assert "what this pass read can't be kept" in unkept.stderr
    assert FAILED not in unkept.stderr, unkept.stderr
    # What the pass that laid nothing read, it kept, so the next lists it and reads nothing.
    assert kept.run(*seen).returncode == 0
    assert (kept.listed()[OPEN]["open"], kept.index()["files_read"]) == (1 + 1, 0)


def a_pass_that_cant_keep_what_it_read_lays_its_list_and_fails(kept: Kept) -> None:
    record = kept.root / "state" / "seen.json"
    seen = ["--seen", str(record)]
    kept.quest(OPEN, readme(OPEN, "Listed", "- [ ] 1. First"))
    assert kept.run(*seen).returncode == 0
    # Something in the way of the record, where the folder it is kept in is there: each
    # pass reads again what the last did, lays what it read, and is failed, so it is seen.
    record.unlink()
    record.mkdir()
    for boxes in (2, 3):
        kept.quest(OPEN, readme(OPEN, "Listed", *["- [ ] 1. Open"] * boxes))
        unkept = kept.run(*seen, as_one=True)
        assert (unkept.returncode, kept.index()["files_read"]) == (1, 1), unkept.stdout
        assert kept.listed()[OPEN]["open"] == boxes
        assert "what this pass read can't be kept" in unkept.stdout
        # Its last word, after all it says of its list, is why it failed and where that was
        # to be kept, and it leaves no half of a record behind.
        assert " files read\n" in unkept.stdout, unkept.stdout
        last = unkept.stdout.splitlines()[-1]
        assert last.endswith(f"{FAILED}: {record}: Is a directory"), last
        assert [path.name for path in record.parent.iterdir()] == [record.name]
    # Why is said where failures are.
    unkept = kept.run(*seen)
    assert unkept.returncode == 1, unkept.stderr
    last = unkept.stderr.splitlines()[-1]
    assert last.endswith(f"{FAILED}: {record}: Is a directory"), unkept.stderr
    # With nothing in the way a pass keeps what it reads again: the one after reads nothing.
    record.rmdir()
    for read in (1, 0):
        kept_now = kept.run(*seen)
        assert kept_now.returncode == 0, kept_now.stderr
        assert f" {read} files read\n" in kept_now.stdout, kept_now.stdout
    # Nor can it where the folder it would be kept in is no folder.
    nowhere = kept.root / "full" / "seen.json"
    nowhere.parent.write_text("")
    kept.quest(OPEN, readme(OPEN, "Listed", "- [ ] 1. Open"))
    unkept = kept.run("--seen", str(nowhere))
    assert (unkept.returncode, kept.listed()[OPEN]["open"]) == (1, 1)
    # The record that went unkept is named beside it, whatever stood in its way.
    unsaid = "the record a pass couldn't keep went unnamed"
    assert f"can't be kept, so the next reads it again: {nowhere}: " in unkept.stderr, unsaid
    last = unkept.stderr.splitlines()[-1]
    # What is in the way is named, and that is the folder here and not the record.
    assert last.endswith(f"{FAILED}: {nowhere.parent}: File exists"), unkept.stderr


def a_failed_pass_ends_on_why_wherever_its_other_words_go(kept: Kept) -> None:
    record = kept.root / "state" / "seen.json"
    record.mkdir(parents=True)
    # Started with nowhere to say what it laid, or somewhere that takes none of it, a pass
    # that can't keep what it read still lays its list, fails as itself and ends on why.
    for boxes, where in enumerate((">&-", ">/dev/full"), 1):
        kept.quest(OPEN, readme(OPEN, "Listed", *["- [ ] 1. Open"] * boxes))
        unkept = kept.run("--seen", str(record), through=("sh", "-c", f'exec "$@" {where}', "sh"))
        # None of what it says of its list comes here: the shell's line sent it elsewhere.
        assert (unkept.returncode, unkept.stdout) == (1, ""), (where, unkept.stderr)
        assert kept.listed()[OPEN]["open"] == boxes
        last = unkept.stderr.splitlines()[-1]
        assert last == f"open-quests: {FAILED}: {record}: Is a directory", (where, unkept.stderr)


def a_linked_folder_is_no_quests_own(kept: Kept) -> None:
    private = kept.quest(
        HOME,
        readme(HOME, "A Private Matter", documents="home"),
        plans__PLAN_1=plan("build", "- [ ] 1. A private line"),
    )
    (private / "attachments").mkdir()
    seat = {"sessions": [{"id": "01a2f00d", "status": "active"}]}
    (private / "attachments" / "sessions-from-room-7.json").write_text(json.dumps(seat))
    folder = kept.quest(OPEN, readme(OPEN, "Reaches Over", "- [ ] 1. Its own"))
    (folder / "plans").symlink_to(private / "plans")
    (folder / "attachments").symlink_to(private / "attachments")
    assert kept.run().returncode == 0
    quest = kept.listed()[OPEN]
    assert (quest["open"], quest["seats"], quest["unread_documents"]) == (1, [], 1)
    assert [document["name"] for document in quest["documents"]] == ["README.md"]
    written = b"".join(path.read_bytes() for path in kept.into.iterdir())
    assert b"rivate" not in written


def main() -> None:
    """Run every case against the program named, each over a folder of its own."""
    cases = [
        an_open_quests_unticked_lines_are_listed,
        a_quest_with_nothing_open_is_listed_with_none,
        an_ended_quest_is_named_by_its_id_alone,
        a_quest_that_ended_lately_says_what_it_left,
        every_quest_that_ended_lately_goes_out_however_many,
        a_dear_ended_quest_costs_no_open_quest_its_place,
        what_ended_quests_left_goes_in_no_more_parts_than_a_pass_lays,
        a_quest_ended_when_a_pass_first_found_it_ended,
        a_quest_that_ended_again_ended_the_second_time,
        an_end_let_go_is_bounded_by_the_day_its_readme_names,
        a_quest_sat_on_or_noted_in_ended_no_second_time,
        an_end_held_through_a_sitting_is_weighed_at_every_pass,
        a_document_no_pass_could_show_waits_for_the_next_write,
        a_folder_of_documents_unlisted_holds_no_end,
        a_clock_set_behind_keeps_no_end_and_says_so_once,
        the_pass_after_one_under_a_clock_ahead_takes_nothing_anew,
        a_pass_under_a_clock_behind_the_last_takes_nothing_anew,
        a_pass_keeps_its_own_time_whatever_it_weighs,
        a_pass_behind_takes_all_an_end_no_pass_kept_holds,
        a_kept_time_no_calendar_holds_is_none_kept,
        an_end_an_earlier_program_kept_is_weighed_by_its_pass,
        a_late_pass_counts_what_it_didnt_read_of_a_quest_that_ended,
        a_quest_is_its_folder_whatever_its_readme_claims,
        an_ended_documents_lines_are_counted_apart,
        a_quest_kept_home_says_only_how_much_it_leaves_open,
        any_word_for_documents_keeps_a_quest_home,
        a_line_shaped_like_a_secret_is_withheld,
        a_long_line_is_cut_and_says_so,
        a_box_inside_a_fence_is_no_open_line,
        what_no_page_shows_is_left_out_or_withheld_with_why,
        a_document_no_person_wrote_costs_a_pass_little,
        a_run_of_spaces_or_signs_under_a_name_costs_a_pass_little,
        a_part_is_under_its_most_at_every_size,
        a_quest_larger_than_a_part_lists_what_fits,
        a_quests_seats_are_the_sessions_its_record_calls_active,
        a_quests_ties_are_those_its_record_keeps_to_other_hyphae,
        an_ended_hypha_says_the_cells_its_seal_put_its_unticked_lines_to,
        many_quests_go_in_parts_no_larger_than_one_may_be,
        a_pass_that_stops_midway_leaves_the_last_list_whole,
        only_a_file_that_moved_is_read_again,
        a_pass_gone_on_too_long_reads_nothing_afresh_and_lays_its_list,
        what_a_pass_didnt_ask_after_stays_kept_while_its_file_is_there,
        a_document_dearer_than_a_pass_has_time_for_is_left_midway_once,
        a_quest_moved_when_its_newest_file_did,
        what_cant_be_read_is_said_and_costs_only_itself,
        a_document_that_cant_be_read_is_counted_as_unread,
        no_quests_to_read_is_a_failure_that_writes_nothing,
        one_pass_writes_at_a_time,
        a_pass_that_cant_keep_what_it_read_lays_its_list_and_fails,
        a_failed_pass_ends_on_why_wherever_its_other_words_go,
        a_linked_folder_is_no_quests_own,
    ]
    for case in cases:
        with tempfile.TemporaryDirectory() as root:
            case(Kept(sys.argv[1], Path(root), sys.argv[2]))
        print(f"ok  {case.__name__}")


if __name__ == "__main__":
    main()
