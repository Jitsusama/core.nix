"""Run open-quests over what the person said to sessions, for checks.nix.

Each case keeps a few quests and a folder of the record the harness writes of each line said,
a file a day, runs the program as its timer does with `--lines`, and reads what the index
says of them and the parts it names. A line here is laid as the harness's own-lines record
writes one (its `keepOwnLine`): the time as JavaScript's `toISOString` gives it, the
session's id, its address, the quest's id or null, the machine, how it came, and the words.

usage: own-lines-test.py OPEN-QUESTS
"""

from __future__ import annotations

import datetime as dt
import hashlib
import json
import os
import resource
import subprocess
import sys
import tempfile
import traceback
from dataclasses import dataclass
from pathlib import Path
from typing import Any

Json = dict[str, Any]

# How large a part may be, how long a line's words may run, how many of a day's lines go
# out, how many days do, and how large a day's file may be to be read.
PART = 200 * 1024
MOST = 600
MOST_SAID = 2000
MOST_SAID_A_PASS = 6000
MOST_SAID_TO_NONE = 600
MOST_DAYS_FILES = 12
MOST_NAMES = 20_000
DAYS_SAID = 3
MOST_OF_A_DAY = 16 * 1024 * 1024
MOST_OF_A_SAID_LINE = 2 * 1024 * 1024
# How far into a line's words a pass goes before it withholds what it has not weighed.
MOST_GONE_THROUGH = 64 * 1024
# How far past a line's cut its words are weighed, where a token past the cut still shows.
WEIGHED = 1024
# The memory a pass may hold in a case, as its unit bounds it.
ROOM = 256 * 1024 * 1024
LONGEST = 120
# The files of the unreadable case that are no day of the record: a link, a folder, one too large.
UNREADABLE = 3
WORKED = "QEST-20261201-WORKED"
PRIVATE = "QEST-20261203-PRIVAT"
OVER = "QEST-20261202-ISOVER"
NEVER = "QEST-20261204-NEVER0"
SESSION = "01a24dd0-5ad8-7104-985d-703a41045d1f"
AT_HOME = "0b35ee1f-6ae9-8215-a96e-814b52156e20"
ON_NONE = "1c46ff20-7bfa-9326-ba7f-925c63267f31"
TO_NONE = "it was said to a session with no quest"


@dataclass(frozen=True)
class Said:
    """Quests, the record of what was said, the folder a pass writes into, and the program."""

    program: str
    root: Path

    @property
    def record(self) -> Path:
        """Give the folder the harness keeps what was said in."""
        return self.root / "own-lines"

    @property
    def into(self) -> Path:
        """Give the folder a pass writes into."""
        return self.root / "into"

    def quest(self, name: str, status: str = "active", more: str = "") -> None:
        """Keep a quest by its README alone, with one line left open."""
        folder = self.root / "quests" / name
        folder.mkdir(parents=True)
        head = f"---\nid: {name}\nkind: quest\nstatus: {status}\n{more}---\n"
        (folder / "README.md").write_text(f"{head}# A Quest\n\n- [ ] 1. Its one line\n")

    def day(self, day: str, *lines: Json | str, machine: str = "laptop") -> Path:
        """Keep a day of what was said: each line as the harness writes it, or as given."""
        self.record.mkdir(exist_ok=True)
        path = self.record / f"{day}-from-{machine}.jsonl"
        written = [line if isinstance(line, str) else json.dumps(line) for line in lines]
        path.write_text("".join(f"{line}\n" for line in written), encoding="utf-8")
        return path

    def run(self, *lines: str, room: int = ROOM) -> subprocess.CompletedProcess[str]:
        """Run a pass as the timer does, in the memory its unit gives it or in less."""
        asked = [self.program, "write", "--quests", str(self.root / "quests")]
        asked += ["--into", str(self.into), *(lines or ("--lines", str(self.record)))]
        return subprocess.run(
            asked,
            capture_output=True,
            text=True,
            check=False,
            timeout=LONGEST,
            preexec_fn=lambda: resource.setrlimit(resource.RLIMIT_DATA, (room, room)),
        )

    def told(self) -> Json:
        """Read what the index says of what was said."""
        index: Json = json.loads((self.into / "open-quests.json").read_text())
        told: Json = index["lines"]
        return told

    def lines(self) -> list[Json]:
        """Read every line the parts hold, in their order, each part checked against the index."""
        found: list[Json] = []
        for part in self.told()["parts"]:
            holds = (self.into / part["name"]).read_bytes()
            assert len(holds) == part["bytes"], f"{part['name']} is not the size the index says"
            assert len(holds) < PART, f"{part['name']} is {len(holds)} bytes, past a part"
            assert hashlib.sha256(holds).hexdigest() == part["sha256"]
            lines = json.loads(holds)
            assert len(lines) == part["lines"]
            found += lines
        return found

    def written(self) -> bytes:
        """Read every byte a pass wrote, the index and each part."""
        return b"".join(path.read_bytes() for path in sorted(self.into.iterdir()))


def day(back: int = 0) -> str:
    """Give the date so many days back, by the clock the program reads."""
    return (dt.datetime.now().astimezone().date() - dt.timedelta(days=back)).isoformat()


DAY = day()


def line(words: object, quest: object = WORKED, how: object = "typed", **other: object) -> Json:
    """Write one line said, as the harness records it."""
    said: Json = {"at": f"{DAY}T14:02:03.456Z", "session": SESSION, "address": "41045D1F"}
    said |= {"quest": quest, "machine": "laptop", "how": how, "words": words}
    return said | other


def what_was_said_to_an_open_quest_is_listed_with_its_words(said: Said) -> None:
    said.quest(WORKED)
    said.day(
        DAY,
        line("Please lay the timer,\nthen tell its keeper.\r\nThanks"),
        line("[Asking from outside] what is left?", how="outside", at=f"{DAY}T15:00:00Z"),
        line("[Answered a look] Keep It", how="look"),
        line("/skill:review-guide the open change", how="skill"),
    )
    done = said.run()
    assert done.returncode == 0, done.stderr
    assert "4 lines said over 1 days, 0 of them withheld; 0 more unsaid" in done.stdout, done.stdout
    first, outside, look, skill = said.lines()
    assert first == {
        "at": f"{DAY}T14:02:03.456Z",
        "session": SESSION,
        "address": "41045D1F",
        "machine": "laptop",
        "quest": WORKED,
        "how": "typed",
        "text": "Please lay the timer, then tell its keeper.  Thanks",
    }
    assert (outside["how"], outside["at"]) == ("outside", f"{DAY}T15:00:00Z")
    assert outside["text"] == "[Asking from outside] what is left?"
    assert (look["how"], look["text"]) == ("look", "[Answered a look] Keep It")
    assert (skill["how"], skill["text"]) == ("skill", "/skill:review-guide the open change")
    told = said.told()
    counts = {name: told[name] for name in told if name != "parts"}
    assert counts == {
        "there": True,
        "days": [DAY],
        "started": 0,
        "torn": 0,
        "left_out": 0,
        "unread": 0,
        "other": 0,
        "kept": {},
        "said": 4,
        "withheld": 0,
    }
    # As the timer runs it, keeping what it read of the quests: the pass after reads no file
    # again and lists the same lines.
    both = ("--lines", str(said.record), "--seen", str(said.root / "seen.json"))
    assert said.run(*both).returncode == 0
    again = said.run(*both)
    assert again.returncode == 0, again.stderr
    index = json.loads((said.into / "open-quests.json").read_text())
    assert (index["files_read"], said.lines()) == (0, [first, outside, look, skill])


def a_line_nobody_typed_is_counted_and_left_out(said: Said) -> None:
    said.quest(WORKED)
    # Nor does one handed to a session with no quest go, as a line typed to one does.
    to_none = line("You are a new seat on no quest", quest=None, how="start", session=ON_NONE)
    said.day(DAY, line("You are a new seat: read the brief", how="start"), to_none, line("Go on"))
    assert said.run().returncode == 0
    assert said.written().count(ON_NONE.encode()) == 0, "the session a start was handed to went out"
    assert [one["text"] for one in said.lines()] == ["Go on"]
    assert (said.told()["started"], said.told()["said"]) == (1 + 1, 1)
    assert said.written().count(b"new seat") == 0


def only_what_was_said_to_an_open_quest_listed_with_its_lines_goes_out(said: Said) -> None:
    said.quest(WORKED)
    said.quest(PRIVATE, more="documents: home\n")
    said.quest(OVER, status="concluded")
    said.day(
        DAY,
        line("unspoken at home", quest=PRIVATE, at=f"{DAY}T03:04:05.678Z", session=AT_HOME),
        line("unspoken once over", quest=OVER),
        line("unspoken to a quest never kept", quest=NEVER),
        line("spoken"),
    )
    assert said.run().returncode == 0
    assert [(one["quest"], one["text"]) for one in said.lines()] == [(WORKED, "spoken")]
    assert said.told()["kept"] == {
        "its quest keeps its documents home": 1,
        "its quest has ended or is not listed": 2,
    }
    written = said.written()
    assert written.count(b"unspoken") == 0, "the words of a line that goes unsaid were written"
    # Nor when it was said, to which session, or to which quest that isn't listed.
    assert written.count(b"03:04:05") == 0, "the time of a line said to a quest kept home went out"
    assert written.count(AT_HOME.encode()) == 0, "the session a line kept home was said to went out"
    assert written.count(NEVER.encode()) == 0, "the id of a quest that isn't listed went out"


def what_was_said_to_no_quest_goes_out_with_no_word_of_it(said: Said) -> None:
    said.quest(WORKED)
    # What is asked of a window on no quest is carried by that window alone: when and to
    # which it was said go out, so a reader elsewhere can tell when that window has gone.
    asked = f"{DAY}T05:06:07.890Z"
    said.day(
        DAY,
        # With a field the harness doesn't write, which goes nowhere either.
        line("unspoken to none", None, "outside", at=asked, session=ON_NONE, note="unspoken too"),
        line("spoken"),
        line("unspoken to none again", quest=None),
    )
    assert said.run().returncode == 0
    # Those with words go first, and then those said to no quest, each the oldest first.
    spoken, first, last = said.lines()
    as_kept = line("", None, "outside", at=asked, session=ON_NONE) | {"withheld": TO_NONE}
    del as_kept["words"]
    assert first == as_kept, first
    assert (spoken["quest"], spoken["text"]) == (WORKED, "spoken")
    assert (last["quest"], last["withheld"], last.get("text")) == (None, TO_NONE, None)
    told = said.told()
    assert (told["said"], told["withheld"], told["kept"]) == (1 + 2, 2, {})
    assert said.written().count(b"unspoken") == 0, "the words of a line said to no quest went out"
    # It has no words to weigh, so a pass gone on too long to weigh one still sends it.
    late = said.run("--lines", str(said.record), "--weighs-for", "0")
    assert (late.returncode, said.lines()) == (0, [first, last]), late.stderr
    assert (said.told()["left_out"], said.told()["withheld"]) == (1, 2)
    # Nor is the clock asked after one: a late pass with no other line leaves none out,
    # and says nothing of having gone on too long.
    said.day(DAY, line("unspoken to none", quest=None), line("unspoken to none again", quest=None))
    late = said.run("--lines", str(said.record), "--weighs-for", "0")
    assert (late.returncode, said.told()["said"], said.told()["left_out"]) == (0, 2, 0)
    assert "too long" not in late.stderr, late.stderr


def a_secret_said_is_withheld_and_a_long_line_is_cut(said: Said) -> None:
    said.quest(WORKED)
    # Joined here, so the source never holds the shape of a token.
    token = "gh" + "p" + "_" + "A1b2C3d4" * 3
    long = "word " * 200
    unseen = "\u200b"
    green = "\x1b[32mgreen\x1b[0m"
    linked = "\x1b]8;;https://example.org\x1b\\linked\x1b]8;;\x07"
    said.day(
        DAY,
        line(f"use {token} for it"),
        line(f"the pass{unseen}word: {'hunter' + '2hunter2'}"),
        line(long),
        line(f"{'x' * (MOST - 2)} {token}"),
        # What shows as nothing takes none of the room a secret past the cut is weighed in:
        # weighed with those marks counted, this token's head alone would be in that room.
        line(f"{'x' * (MOST - 30)} {unseen * (WEIGHED + 15)}{token}"),
        # A terminal's order goes whole, so a token against a colour is weighed as one, and
        # one a colour splits is weighed joined.
        line(f"use \x1b[32m{token}\x1b[0m for it"),
        line(f"use {token[:9]}\x1b[1;31m{token[9:]} for it"),
        # As after the reset a terminal's own tools write, which opens with a shorter order.
        line(f"use \x1b(B\x1b[m{token} for it"),
        # What reads as an order and would take a token's first letter, or a name's sign,
        # with it lets neither through: a line is weighed as a page shows it too.
        line(f"use \x1b[{token} for it"),
        line(f"the password\x1b[={'hunter' + '2hunter2'}"),
        # An order astride the last mark a pass goes through is not taken whole, so the
        # head of a token before it never goes out alone.
        line(f"{unseen * (MOST_GONE_THROUGH - 11)}{token[:8]}\x1b[0m{token[8:]}"),
        # What reads as an order may be words to what shows it, so a line is weighed in
        # every reading: one order may take a token's first letter where another hides
        # the rest, on a page or in a terminal.
        line(f"use \x1b[0m\x1b{token} for it"),
        line(f"use \x1b[{token[:12]}\x1b[0m{token[12:]} for it"),
        # An order's own marks are read as a page shows them, less what shows as nothing.
        line(f"a title \x1b]{token[:9]}{unseen}{token[9:]}\x07 and words"),
        # And a tab in them as the space it shows as, which sets a token off as one.
        line(f"use \x1b]0;a\t{token[0]}\x07{token[1:]} for it"),
        # A mark that is nothing to a terminal sets words apart on a page, in an order or
        # out of one, and one that sets them apart there is nothing elsewhere: both are read.
        line(f"run it\x0c{token}"),
        line(f"use \x1b]0;a\x0b{token[0]}\x07{token[1:]} for it"),
        line(f"use {token[:9]}\x1c{token[9:]} for it"),
        line(f"use \x1b]0;{token[:9]}\x1f{token[9:]}\x07 for it"),
        # Such a mark is a code, counted with the orders, and goes out as nothing.
        line("fed\x0conce \x1b[32mand green"),
        line("fed\x0cthree\x0btimes\x1cover"),
        line("titled \x1b]0;a\x0cb\x0bc\x07 and fed twice in it"),
        line(f"{green} words"),
        line(f"{linked} words"),
        # A line of more orders than a word in a colour takes is withheld as that, however
        # many, since each more doubles its readings: a line of nothing else among them.
        line(f"{green} and {linked} words"),
        line(f"{green} and \x1b[1mbold"),
        line(("\x1b]" + "a=" * 126 + "\x07") * 250),
        # What an order longer than a title or an address would hide are words, and go out.
        line(f"\x1b]{'w' * 300}\x07 after"),
        # And words that show as nothing for longer than a pass goes through are withheld.
        line(f"{unseen * 70_000}{token}"),
        line("y" * MOST),
        line("z" * (MOST + 1)),
        line(f"{'v' * MOST}{unseen}"),
    )
    assert said.run().returncode == 0
    token_said, split, cut, straddles, behind, coloured, recoloured, *rest = said.lines()
    reset, eaten, unsigned, astride, head_eaten, rest_hidden, titled, tabbed, *rest = rest
    fed, fed_in_an_order, parted, parted_in_an_order, fed_once, fed_often, fed_in_it, *rest = rest
    in_green, in_a_link, both, three, all_orders, long_order, far, *rest = rest
    whole, over, whole_as_shown = rest
    secrets = [token_said, split, straddles, behind, coloured, recoloured]
    secrets += [reset, eaten, unsigned, head_eaten, rest_hidden, titled, tabbed]
    secrets += [fed, fed_in_an_order, parted, parted_in_an_order]
    ordered = "it holds more of a terminal's control codes than the 2 a line is weighed with"
    too_far = "it shows as nothing for longer than a line is gone through"
    withheld = [(one, "it holds something shaped like a secret") for one in secrets]
    withheld += [(one, ordered) for one in (both, three, all_orders, fed_often, fed_in_it)]
    withheld += [(one, too_far) for one in (astride, far)]
    for one, reason in withheld:
        assert (one.get("withheld"), one.get("text")) == (reason, None), one
    assert (in_green["text"], in_a_link["text"]) == ("green words", "linked words")
    assert fed_once["text"] == "fedonce and green"
    assert long_order["text"] == f"{'w' * 300} after"
    assert (cut["text"], cut["cut"]) == (long[:MOST], True)
    assert (whole["text"], whole.get("cut")) == ("y" * MOST, None)
    assert (over["text"], over.get("cut")) == ("z" * MOST, True)
    assert (whole_as_shown["text"], whole_as_shown.get("cut")) == ("v" * MOST, None)
    assert said.told()["withheld"] == len(withheld)
    assert said.written().count(token[1:8].encode()) == 0, "part of a token was written"


def a_secret_joined_or_parted_by_what_shows_as_nothing_is_withheld(said: Said) -> None:
    # Joined here, so the source never holds the shape of a token.
    token = "gh" + "p" + "_" + "A1b2C3d4" * 3
    # Each mark that parts words where one thing shows it and is nothing where another does,
    # but a carriage's return, which what was said holds a space for: the quests' cases
    # hold that one.
    parting = "\x0b\x0c\x1c\x1d\x1e\x1f\x85"
    # What may split a token and show as nothing: an unseen mark, such a mark, an order.
    within = ("\u200b", "\x0c", "\x1b[1m")
    # A key that is one only where a word neither runs into it nor out of it.
    key = "AK" + "IA" + "1234567890ABCDEF"
    said.quest(WORKED)
    said.day(
        DAY,
        # A mark that shows as nothing joins a token to the word before it, which is no
        # token by its shape: a line is weighed with a space where such a mark stood too.
        line(f"run it\u200b{token}"),
        line(f"run it\x07{token} now"),
        # As does an order, which a terminal shows as nothing.
        line(f"run it\x1b[0m{token}"),
        # And a mark may part words where an order between two halves of a token is gone.
        line(f"run it\u200b{token[:9]}\x1b[0m{token[9:]}"),
        # Or an order may, alone, where whatever else splits the token is gone.
        *(line(f"run it\x1b[0m{token[:9]}{split}{token[9:]}") for split in within),
        # The second order of a line as the first is, where the word before is in a colour.
        line(f"\x1b[1mrun it\x1b[0m{token[:9]}\u200b{token[9:]}"),
        # And a mark and an order both, where each sets a word apart from one key's end:
        # the one line here that only a space where everything taken out stood withholds.
        line(f"run it\u200b{key}\x1b[0mnow"),
        # Each parting mark is read both ways by itself: here a space, where another mark
        # that shows as nothing splits the token and must be read as gone.
        *(line(f"run it{mark}{token[:9]}\u200b{token[9:]}") for mark in parting),
        # And one a space where another is nothing.
        line(f"run it\x0c{token[:9]}\x1c{token[9:]}"),
        # An order of more such marks than a line is weighed with is turned away before any
        # reading of it is made: each more would double them.
        line("\x1b]" + "\x0c" * 250 + "\x07"),
        # What shows as nothing between two words goes out as nothing, as it shows, the
        # mark a gap is kept as among them.
        line("two\u200bwords\x00here\x01too"),
    )
    assert said.run().returncode == 0
    *secrets, fed_often, joined = said.lines()
    joined_by = ("a mark", "a bell", "an order", "a mark, an order gone", "a second order", "both")
    counted = len(joined_by) + len(within) + len(parting) + len(("one of each",))
    assert len(secrets) == counted
    for one in secrets:
        assert (one.get("withheld"), one.get("text")) == (
            "it holds something shaped like a secret",
            None,
        ), one
    ordered = "it holds more of a terminal's control codes than the 2 a line is weighed with"
    assert (fed_often.get("withheld"), fed_often.get("text")) == (ordered, None)
    assert joined["text"] == "twowordsheretoo"
    assert said.written().count(token[1:8].encode()) == 0, "part of a token was written"


def the_last_days_by_the_clock_go_out(said: Said) -> None:
    said.quest(WORKED)
    for back in range(-3, 7):
        said.day(day(back), line(f"said {back} days back", at=f"{day(back)}T09:00:00.000Z"))
    # A second machine's file of the newest day goes with it.
    said.day(DAY, line("said elsewhere", machine="room-7"), machine="room-7")
    # A name whose day is no date is ahead of every clock, and one before any is long past.
    said.day("9999-99-99", line("said never"))
    said.day("0000-00-00", line("said before any"))
    done = said.run()
    assert done.returncode == 0, done.stderr
    # Today and the two days before, and a day ahead for a record kept under another zone.
    last = range(-1, DAYS_SAID)
    assert said.told()["days"] == sorted(day(back) for back in last)
    texts = sorted(one["text"] for one in said.lines())
    assert texts == sorted([*(f"said {back} days back" for back in last), "said elsewhere"])
    # What is dated further ahead is counted, so a clock set wrong shows; what aged out isn't.
    assert said.told()["unread"] == len([-3, -2, "9999-99-99"])
    assert "3 files of what was said are dated ahead of the clock" in done.stderr, done.stderr


def what_is_no_line_of_the_record_is_counted_and_goes_nowhere(said: Said) -> None:
    said.quest(WORKED)
    # Joined here, so the source never holds the shape of a token.
    token = "gh" + "p" + "_" + "A1b2C3d4" * 3
    torn: list[Json | str] = [
        "astray: not json",
        json.dumps(["astray"]),
        line("astray", how="whispered"),
        line("astray", how=["typed"]),
        line("astray", how={"typed": 1}),
        line("astray", how=None),
        line("astray", address="not an address"),
        line("astray", address="41045D1F astray"),
        line("astray", at="yesterday"),
        line("astray", at=f"{DAY}T14:02:03.456Z astray"),
        line("astray", at=f"{DAY}T14:02:03.456789Z"),
        # Digits of another script, which are no clock's.
        line("astray", at=f"{DAY}T14:02:0\u0663.456Z"),
        {name: value for name, value in line("astray").items() if name != "quest"},
        line("astray", quest="QEST-astray"),
        line("astray", quest=f"{WORKED} astray"),
        line("astray", quest=[WORKED]),
        line("astray", session="a b"),
        line("astray", session="astray-session"),
        line("astray", session=f"{SESSION}-astray"),
        line("astray", machine="../astray"),
        line("astray", machine="laptop astray"),
        # Well shaped as a machine's name, and shaped like a secret.
        line("astray", machine=token),
        # One said to no quest goes out as these alone, and is held to the same shapes.
        line("astray", quest=None, how="whispered"),
        line("astray", quest=None, address="41045D1F astray"),
        line("astray", quest=None, at=f"{DAY}T14:02:03.456Z astray"),
        line("astray", quest=None, session=f"{SESSION}-astray"),
        line("astray", quest=None, machine="laptop astray"),
        line("astray", quest=None, machine=token),
        line(["astray"], quest=None),
        line(["astray"]),
        line("astray " * (MOST_OF_A_SAID_LINE // 7)),
        "[" * 100_000,
    ]
    said.day(DAY, *torn, line("whole"))
    done = said.run()
    assert done.returncode == 0, done.stderr
    assert [one["text"] for one in said.lines()] == ["whole"]
    assert (said.told()["torn"], said.told()["said"]) == (len(torn), 1)
    written = said.written()
    assert written.count(b"astray") == 0, (
        "something of a line that is no line of the record went out"
    )
    assert written.count(token[:12].encode()) == 0, "a token given as a machine's name went out"


def half_a_pair_of_marks_costs_a_pass_nothing(said: Said) -> None:
    said.quest(WORKED)
    # As JavaScript writes half of an emoji a paste was cut through: an escape no file can hold.
    half = json.dumps(line("cut here ")).replace("cut here ", "cut here \\ud83d")
    said.day(DAY, half, line("whole"))
    done = said.run()
    assert done.returncode == 0, done.stderr
    assert [one["text"] for one in said.lines()] == ["cut here ?", "whole"]
    assert said.told()["torn"] == 0


def a_day_is_read_as_the_text_its_bytes_are(said: Said) -> None:
    said.quest(WORKED)
    # Words written as themselves, as the harness writes them, are read as they are.
    wide = json.dumps(line("caf\u00e9 \u2615 \U0001f600"), ensure_ascii=False)
    path = said.day(DAY, wide)
    # And a byte that is no text costs its line only that mark.
    with path.open("ab") as record:
        record.write(json.dumps(line("torn XX here")).encode().replace(b"XX", b"\xff") + b"\n")
    done = said.run()
    assert done.returncode == 0, done.stderr
    texts = ["caf\u00e9 \u2615 \U0001f600", "torn \ufffd here"]
    assert [one["text"] for one in said.lines()] == texts
    assert said.told()["torn"] == 0


def a_days_newest_lines_go_and_the_rest_are_counted(said: Said) -> None:
    said.quest(WORKED)
    # A day of exactly its most goes whole, and of one more leaves its oldest out.
    for over in (0, 1):
        said.day(DAY, *(line(f"line {at}") for at in range(MOST_SAID + over)))
        assert said.run().returncode == 0
        lines = said.lines()
        assert (len(lines), said.told()["left_out"]) == (MOST_SAID, over)
        ends = (f"line {over}", f"line {MOST_SAID + over - 1}")
        assert (lines[0]["text"], lines[-1]["text"]) == ends
    assert len(said.told()["parts"]) > 1, "two thousand lines went in one part"
    # A day at its most, of lines as short as one can be, is read in the room the unit gives:
    # and with a mark in it that makes text of the whole four times its size in memory.
    short = (MOST_OF_A_DAY - 1024) // 3
    said.day(DAY, "\U0001f600\n" + "xy\n" * (short - 2) + json.dumps(line("the newest")))
    # Held as the bytes it is, a day costs a few of itself whatever it says: half the room.
    done = said.run(room=ROOM // 2)
    assert done.returncode == 0, done.stderr[-300:]
    assert [one["text"] for one in said.lines()] == ["the newest"]
    told = said.told()
    assert (told["left_out"], told["torn"]) == (short - MOST_SAID, MOST_SAID - 1)


def a_pass_reads_so_many_files_and_sends_so_many_lines(said: Said) -> None:
    said.quest(WORKED)
    machines = MOST_DAYS_FILES + 2
    for over in (0, 3):
        its_lines_and_those_to_no_quest_go_as_a_pass_has_places(said, machines, over)


def its_lines_and_those_to_no_quest_go_as_a_pass_has_places(
    said: Said, machines: int, over: int
) -> None:
    """Lay more files than a pass reads, with so many lines to no quest over what one sends."""
    # Lines said to no quest, half in the newest file and the rest in the oldest a pass
    # reads, which it comes to with every place for a line with words taken.
    half = MOST_SAID_TO_NONE // 2
    to_none = {
        hour: [
            line("unspoken", quest=None, at=f"{DAY}T{hour}:{n // 60:02d}:{n % 60:02d}.000Z")
            for n in range(count)
        ]
        for hour, count in (("09", over + half), ("10", half))
    }
    in_file = {machines - MOST_DAYS_FILES: to_none["09"], machines - 1: to_none["10"]}
    for at in range(machines):
        name = f"room-{at:02d}"
        with_words = (line(f"{name} line {n}", machine=name) for n in range(600))
        said.day(DAY, *with_words, *in_file.get(at, []), machine=name)
    done = said.run()
    assert done.returncode == 0, done.stderr
    told = said.told()
    # The files past a pass's most are counted unread, and of what the rest hold the newest go.
    assert told["unread"] == machines - MOST_DAYS_FILES
    # One said to no quest takes none of a pass's places for lines with words, nor waits
    # on one: as many of them go from a file read once those places are all taken.
    assert told["said"] == MOST_SAID_A_PASS + MOST_SAID_TO_NONE
    assert told["left_out"] == MOST_DAYS_FILES * 600 - MOST_SAID_A_PASS
    oldest = machines - MOST_SAID_A_PASS // 600
    ends = (f"room-{oldest:02d} line 0", f"room-{machines - 1:02d} line 599")
    lines = said.lines()
    assert (lines[0]["text"], lines[MOST_SAID_A_PASS - 1]["text"]) == ends
    # Of those the newest of the pass go, after the rest, the oldest first, and one before
    # them is counted under why: none is, where there are just as many as go.
    newest = [*to_none["09"][over:], *to_none["10"]]
    assert [one["at"] for one in lines[MOST_SAID_A_PASS:]] == [one["at"] for one in newest]
    counted = {TO_NONE: over} if over else {}
    assert (told["kept"], told["withheld"]) == (counted, MOST_SAID_TO_NONE)
    assert "2 are more than a pass reads" in done.stderr, done.stderr


def a_pass_gone_on_too_long_leaves_lines_out_and_lays_its_list(said: Said) -> None:
    said.quest(WORKED)
    said.day(DAY, line("one"), line("two"), line("as it started", how="start"), "no line")
    late = said.run("--lines", str(said.record), "--weighs-for", "0")
    assert late.returncode == 0, late.stderr
    told = said.told()
    # None is weighed, each is counted as left out, and what costs nothing to count still is.
    assert (told["said"], told["left_out"], said.lines()) == (0, len(("one", "two")), [])
    assert (told["started"], told["torn"], told["days"]) == (1, 1, [DAY])
    assert late.stderr.count("went on too long to weigh every line said") == 1, late.stderr
    # A late pass that had no line to weigh says nothing of the kind, nor does one with time.
    said.day(day(1), line("as it started", how="start"))
    said.day(DAY)
    idle = said.run("--lines", str(said.record), "--weighs-for", "0")
    assert (idle.returncode, said.told()["started"], said.told()["left_out"]) == (0, 1, 0)
    assert "too long" not in idle.stderr, idle.stderr
    said.day(DAY, line("one"), line("two"))
    done = said.run()
    assert (done.returncode, said.told()["said"], said.told()["left_out"]) == (0, 2, 0)
    assert "too long" not in done.stderr, done.stderr


def a_day_that_cant_be_read_is_counted_and_costs_only_itself(said: Said) -> None:
    said.quest(WORKED)
    elsewhere = said.root / "elsewhere.jsonl"
    elsewhere.write_text(json.dumps(line("reached through a link")) + "\n")
    said.day(day(1), line("read"))
    # Each under the newest day, so one that can't be read takes no day's place.
    (said.record / f"{DAY}-from-linked.jsonl").symlink_to(elsewhere)
    (said.record / f"{DAY}-from-folder.jsonl").mkdir()
    with (said.record / f"{DAY}-from-large.jsonl").open("wb") as large:
        large.truncate(MOST_OF_A_DAY + 1)
    # A file under no day's name is none of the record's, and is counted as that.
    (said.record / "notes.jsonl").write_text(json.dumps(line("under another name")) + "\n")
    (said.record / f"{DAY}-from-under_score.jsonl").write_text(json.dumps(line("another")) + "\n")
    # Nor is one whose day is written in another script's digits.
    (said.record / f"{DAY[:-1]}\u0663-from-laptop.jsonl").write_text("{}\n")
    done = said.run()
    assert done.returncode == 0, done.stderr
    assert [one["text"] for one in said.lines()] == ["read"]
    assert (said.told()["unread"], said.told()["other"]) == (UNREADABLE, 3)
    assert done.stderr.count("a day of what was said is not listed") == UNREADABLE
    # A day no file of which was read is none of the days listed.
    assert said.told()["days"] == [day(1)]
    assert "1 lines said over 1 days" in done.stdout, done.stdout
    assert "3 files unread and 3 no day's" in done.stdout, done.stdout


def no_record_yet_is_said_and_fails_nothing(said: Said) -> None:
    said.quest(WORKED)
    done = said.run()
    assert done.returncode == 0, done.stderr
    assert (said.told()["there"], said.told()["said"], said.told()["parts"]) == (False, 0, [])
    assert "no record of what was said is there yet" in done.stdout, done.stdout
    # A pass told of no record says nothing of one.
    done = said.run("--seen", str(said.root / "seen.json"))
    assert done.returncode == 0, done.stderr
    index = json.loads((said.into / "open-quests.json").read_text())
    assert sorted(name for name in index if name == "lines") == []
    assert "said" not in done.stdout, done.stdout


def a_record_that_is_there_and_cant_be_gone_through_is_said_as_that(said: Said) -> None:
    said.quest(WORKED)
    # A link where the folder would be is not followed to one.
    (said.root / "real").mkdir()
    (said.root / "real" / f"{DAY}-from-laptop.jsonl").write_text(json.dumps(line("linked")) + "\n")
    said.record.symlink_to(said.root / "real")
    done = said.run()
    assert done.returncode == 0, done.stderr
    assert (said.told()["there"], said.told()["said"], said.told()["unread"]) == (True, 0, 1)
    why = f"what was said in {said.record} is not all listed: it is no folder of its own"
    assert why in done.stderr, done.stderr
    assert "0 lines said over 0 days" in done.stdout, done.stdout
    # Nor is a link to nowhere, or a file where the folder would be, opened or taken as none.
    for astray in ("nowhere", "a file"):
        said.record.unlink()
        if astray == "a file":
            said.record.write_text(json.dumps(line("in a file")) + "\n")
        else:
            said.record.symlink_to(said.root / astray)
        done = said.run()
        assert done.returncode == 0, done.stderr
        assert (said.told()["there"], said.told()["said"], said.told()["unread"]) == (True, 0, 1)
        assert "not all listed: it is no folder of its own" in done.stderr, done.stderr
    # Nor is a folder this account may not list taken as no record yet. An account that may
    # list any folder, as a build's may be, has no such folder to be refused.
    said.record.unlink()
    said.day(DAY, line("behind a closed door"))
    if os.geteuid():
        said.record.chmod(0)
        try:
            done = said.run()
        finally:
            said.record.chmod(0o700)
        assert done.returncode == 0, done.stderr
        assert (said.told()["there"], said.told()["said"], said.told()["unread"]) == (True, 0, 1)
        assert "is not all listed: Permission denied" in done.stderr, done.stderr
    else:
        print("not run as this account: a folder it may not list is refused")
    # A folder of as many names as a pass goes through is gone through whole, and of one
    # more is said as that: which names were reached is the folder's to say.
    for at in range(MOST_NAMES - 1):
        os.close(os.open(said.record / f"note-{at}", os.O_CREAT | os.O_WRONLY, 0o600))
    done = said.run()
    assert done.returncode == 0, done.stderr
    assert [one["text"] for one in said.lines()] == ["behind a closed door"]
    assert (said.told()["unread"], said.told()["other"]) == (0, MOST_NAMES - 1)
    # With one name more than that, each a day's file of one line, the names reached are
    # read as any are, whichever was not: the newest files of them, and the rest counted.
    one = json.dumps(line("one of many")) + "\n"
    for at in range(MOST_NAMES - 1):
        (said.record / f"note-{at}").write_text(one)
        (said.record / f"note-{at}").rename(said.record / f"{DAY}-from-room-{at}.jsonl")
    (said.record / f"{DAY}-from-one-more.jsonl").write_text(one)
    done = said.run()
    assert done.returncode == 0, done.stderr
    told = said.told()
    counts = (MOST_DAYS_FILES, 1 + MOST_NAMES - MOST_DAYS_FILES, 0)
    assert (told["said"], told["unread"], told["other"]) == counts, told
    assert f"it holds more than {MOST_NAMES} names" in done.stderr, done.stderr


def a_pass_lays_its_parts_under_the_letter_the_last_did_not(said: Said) -> None:
    said.quest(WORKED)
    said.day(DAY, *(line(f"line {at} " + "w" * 500) for at in range(700)))
    assert said.run().returncode == 0
    first = [part["name"] for part in said.told()["parts"]]
    assert len(first) > 1, first
    assert first[0] == "open-quests-lines-a-00.json", first
    said.day(DAY, line("one line now"))
    assert said.run().returncode == 0
    assert [part["name"] for part in said.told()["parts"]] == ["open-quests-lines-b-00.json"]
    # The last pass's parts stand until the next lays over them, for a reader mid-copy.
    standing = sorted(path.name for path in said.into.glob("open-quests-lines-*"))
    assert standing == sorted([*first, "open-quests-lines-b-00.json"])
    assert said.run().returncode == 0
    standing = sorted(path.name for path in said.into.glob("open-quests-lines-*"))
    assert standing == ["open-quests-lines-a-00.json", "open-quests-lines-b-00.json"]
    assert [one["text"] for one in said.lines()] == ["one line now"]


def main() -> None:
    """Run every case against the program named, each over a folder of its own.

    A case lays its lines under the day the clock gave as this began, and the program reads
    the clock itself: where a case fails and midnight has passed since, every case is run
    again, on the day that has come, and that run's end is this one's.
    """
    cases = [
        what_was_said_to_an_open_quest_is_listed_with_its_words,
        a_line_nobody_typed_is_counted_and_left_out,
        only_what_was_said_to_an_open_quest_listed_with_its_lines_goes_out,
        what_was_said_to_no_quest_goes_out_with_no_word_of_it,
        a_secret_said_is_withheld_and_a_long_line_is_cut,
        a_secret_joined_or_parted_by_what_shows_as_nothing_is_withheld,
        the_last_days_by_the_clock_go_out,
        what_is_no_line_of_the_record_is_counted_and_goes_nowhere,
        half_a_pair_of_marks_costs_a_pass_nothing,
        a_day_is_read_as_the_text_its_bytes_are,
        a_days_newest_lines_go_and_the_rest_are_counted,
        a_pass_reads_so_many_files_and_sends_so_many_lines,
        a_pass_gone_on_too_long_leaves_lines_out_and_lays_its_list,
        a_day_that_cant_be_read_is_counted_and_costs_only_itself,
        no_record_yet_is_said_and_fails_nothing,
        a_record_that_is_there_and_cant_be_gone_through_is_said_as_that,
        a_pass_lays_its_parts_under_the_letter_the_last_did_not,
    ]
    for case in cases:
        try:
            with tempfile.TemporaryDirectory() as root:
                case(Said(sys.argv[1], Path(root)))
        except AssertionError:
            if day() == DAY:
                raise
            # Said whole, so a failure that midnight was no cause of leaves its trace.
            traceback.print_exc()
            print(f"midnight passed under {case.__name__}: every case runs again", file=sys.stderr)
            sys.exit(subprocess.run([sys.executable, *sys.argv], check=False).returncode)
        print(f"ok  {case.__name__}")


if __name__ == "__main__":
    main()
