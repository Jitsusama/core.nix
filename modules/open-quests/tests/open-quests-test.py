"""Run open-quests over quests as the harness keeps them, for checks.nix.

Each case builds a folder of quests, a README and documents each, runs the program as its
timer does, and reads the index and the parts it wrote.

usage: open-quests-test.py OPEN-QUESTS
"""

from __future__ import annotations

import hashlib
import json
import os
import subprocess
import sys
import tempfile
from dataclasses import dataclass
from pathlib import Path
from typing import Any

Json = dict[str, Any]

# How large a part may be, and how long a line's words may run before they are cut.
PART = 200 * 1024
MOST = 600
OPEN = "QEST-20261201-OPENED"
ENDED = "QEST-20261202-ENDED0"
HOME = "QEST-20261203-ATHOME"


@dataclass(frozen=True)
class Kept:
    """A folder of quests, the folder a pass writes into, and the program that writes it."""

    program: str
    root: Path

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

    def run(self, *more: str) -> subprocess.CompletedProcess[str]:
        """Run a pass, as the timer does."""
        asked = [self.program, "write", "--quests", str(self.quests), "--into", str(self.into)]
        return subprocess.run([*asked, *more], capture_output=True, text=True, check=False)

    def index(self) -> Json:
        """Read the index a pass wrote."""
        index: Json = json.loads((self.into / "open-quests.json").read_text())
        return index

    def listed(self) -> dict[str, Json]:
        """Read every quest the parts hold, by its id, each part checked against the index."""
        found: dict[str, Json] = {}
        for part in self.index()["parts"]:
            holds = (self.into / part["name"]).read_bytes()
            assert len(holds) == part["bytes"] <= PART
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


def an_open_quests_unticked_lines_are_listed(kept: Kept) -> None:
    kept.quest(
        OPEN,
        readme(
            OPEN, "A Quest Left Open", "## Next", "", "- [ ] Say who carries it", priority="driving"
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
        "A Quest Left Open",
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
    kept.quest(OPEN, readme(OPEN, "Still Open"))
    kept.quest(ENDED, readme(ENDED, "Over", "- [ ] Never done", status="concluded"))
    kept.quest("QEST-20261204-RETIRE", readme("QEST-20261204-RETIRE", "Dropped", status="retired"))
    (kept.quests / "not-a-quest").mkdir()
    assert kept.run().returncode == 0
    assert list(kept.listed()) == [OPEN]
    index = kept.index()
    assert (index["quests"], index["ended"]) == (1, 2)
    ended = (kept.into / index["ended_list"]["name"]).read_bytes()
    assert hashlib.sha256(ended).hexdigest() == index["ended_list"]["sha256"]
    assert json.loads(ended) == [ENDED, "QEST-20261204-RETIRE"]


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
    )
    assert kept.run().returncode == 0
    quest = kept.listed()[HOME]
    assert (quest["home"], quest["open"], quest["priority"]) == (True, 2, "queued")
    assert "title" not in quest
    assert "documents" not in quest
    written = b"".join(path.read_bytes() for path in kept.into.iterdir())
    assert b"rivate" not in written
    assert kept.index()["kept_home"] == 1


def any_word_for_documents_keeps_a_quest_home(kept: Kept) -> None:
    nested = readme(HOME, "A Private Matter", "- [ ] A private line").replace(
        "status: active\n", "status: active\ndocuments:\n  keep: home\n", 1
    )
    kept.quest(HOME, nested)
    kept.quest(OPEN, readme(OPEN, "A Private Word", "- [ ] A private line", documents="Local"))
    # No front matter to say its documents may go: it is held to the same.
    kept.quest(ENDED, "# A Private Tear\n\n- [ ] A private line\n")
    assert kept.run().returncode == 0
    listed = kept.listed()
    assert [(quest["home"], quest["open"]) for quest in listed.values()] == [(True, 1)] * 3
    assert listed[ENDED]["torn"], "a README with no front matter it can read is marked torn"
    written = b"".join(path.read_bytes() for path in kept.into.iterdir())
    assert b"rivate" not in written


def a_line_shaped_like_a_secret_is_withheld(kept: Kept) -> None:
    secrets = [
        "the key is -----BEGIN OPENSSH PRIVATE KEY----- b3BlbnNzaC1rZXk",
        "use ghp_abcdefghijklmnopqrstuvwxyz0123456789 to push",
        "fetch https://someone:hunter2@example.com/repo.git",
        "bearer eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.abc",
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
    ]
    lines = [f"- [ ] {secret}" for secret in secrets]
    kept.quest(
        OPEN,
        readme(OPEN, "Holds a Key", *lines, "- [ ] a plain line about a secret"),
        plans__PLAN_1=plan("build", "## Rotate password=hunter6hunter6", "", "- [ ] 1. Do it"),
    )
    kept.quest(HOME, readme(HOME, "Log in with password: hunter7hunter7", "- [ ] 1. Plain"))
    assert kept.run().returncode == 0
    said, planned = kept.listed()[OPEN]["documents"]
    assert planned["items"] == [{"line": 9, "heading": "", "text": "1. Do it"}]
    titled = kept.listed()[HOME]
    assert (titled["title"], "title_withheld" in titled) == ("", True)
    items = said["items"]
    assert [sorted(item) for item in items[:-1]] == [["heading", "line", "withheld"]] * len(secrets)
    assert items[-1]["text"] == "a plain line about a secret"
    assert kept.index()["withheld"] == len(secrets) + 1
    written = b"".join(path.read_bytes() for path in kept.into.iterdir())
    leaked = [secret for secret in secrets if max(secret.split(), key=len).encode() in written]
    assert leaked == []
    assert b"hunter" not in written
    assert b"ghp_" not in written


def a_long_line_is_cut_and_says_so(kept: Kept) -> None:
    kept.quest(OPEN, readme(OPEN, "Runs Long", "- [ ] " + "word " * 400, "- [ ] short"))
    assert kept.run().returncode == 0
    long, short = kept.listed()[OPEN]["documents"][0]["items"]
    assert (len(long["text"]), long["cut"]) == (MOST, True)
    assert "cut" not in short


def a_box_inside_a_fence_is_no_open_line(kept: Kept) -> None:
    body = ["## Shape", "", "```markdown", "## An Example", "- [ ] an example", "```"]
    # A fence nothing closes hides nothing under it.
    after = ["- [ ] 1. Real", "~~~", "- [ ] 2. Under a stray mark"]
    kept.quest(OPEN, readme(OPEN, "Shows a Shape", *body, *after))
    assert kept.run().returncode == 0
    assert kept.listed()[OPEN]["documents"][0]["items"] == [
        {"line": 15, "heading": "Shape", "text": "1. Real"},
        {"line": 17, "heading": "Shape", "text": "2. Under a stray mark"},
    ]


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
        ],
        "gone": ["01a20a2d"],
    }
    (folder / "attachments" / "sessions-from-room-7.json").write_text(json.dumps(room))
    (folder / "attachments" / "sessions-from-torn.json").write_text("{")
    assert kept.run().returncode == 0
    assert kept.listed()[OPEN]["seats"] == [
        {"id": "01a1f4ec", "host": "a-machine"},
        {"id": "01a20a2b", "host": "42"},
        {"id": "01a2f00d", "host": "room-7"},
    ]


def many_quests_go_in_parts_no_larger_than_one_may_be(kept: Kept) -> None:
    lines = [f"- [ ] {at}. " + "a line of some length " * 20 for at in range(40)]
    names = [f"QEST-20261205-{at:06d}" for at in range(30)]
    for name in names:
        kept.quest(name, readme(name, "One of Many", *lines))
    # A part a longer pass left, and one under the name parts first went by.
    kept.into.mkdir()
    for stale in ("-09.json", "-00.jsonl", "-ended.json", "-b-07.json"):
        (kept.into / f"open-quests{stale}").write_text("[]")
    (kept.into / ".open-quests-a-00.json.4242.new").write_text("[")
    (kept.into / ".open-quests.json.4242.new").write_text("{")
    (kept.into / "another-file.json").write_text("{}")
    # Each pass lays its parts under the letter the last didn't, and takes the last's away.
    for letter in ("a", "b", "a"):
        assert kept.run().returncode == 0
        assert list(kept.listed()) == names
        index = kept.index()
        parts = [part["name"] for part in index["parts"]]
        assert len(parts) > 1
        astray = [name for name in parts if not name.startswith(f"open-quests-{letter}-")]
        assert astray == []
        assert sorted(path.name for path in kept.into.iterdir()) == sorted(
            [*parts, "another-file.json", f"open-quests-ended-{letter}.json", "open-quests.json"]
        )


def a_pass_that_stops_midway_leaves_the_last_list_whole(kept: Kept) -> None:
    kept.quest(OPEN, readme(OPEN, "Listed Twice", "- [ ] 1. First"))
    assert kept.run().returncode == 0
    kept.quest(OPEN, readme(OPEN, "Listed Twice", "- [ ] 1. First", "- [ ] 2. Second"))
    # The next pass can lay its parts and not what follows them.
    in_the_way = kept.into / "open-quests-ended-b.json"
    (in_the_way / "held").mkdir(parents=True)
    assert kept.run().returncode != 0
    assert kept.listed()[OPEN]["open"] == 1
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
    kept.quest("QEST-short", readme("QEST-short", "No Quest's Name", "- [ ] 1. Not listed"))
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
    assert listed[OPEN]["open"] == 1
    assert kept.index()["unread"] == ["QEST-20261207-LINKS0", "QEST-20261207-PIPED0"]
    assert "QEST-20261207-PIPED0 is not listed: it is no plain file" in ran.stderr
    assert "QEST-20261207-LINKS0 is not listed: " in ran.stderr


def a_document_that_cant_be_read_is_counted_as_unread(kept: Kept) -> None:
    folder = kept.quest(
        OPEN, readme(OPEN, "Half Read", "- [ ] 1. Here"), plans__PLAN_1=plan("build")
    )
    # More than a document may be, as a file with nothing in it but its length.
    with (folder / "plans" / "PLAN_1.md").open("wb") as file:
        file.truncate(16 * 1024 * 1024 + 1)
    ran = kept.run()
    assert ran.returncode == 0
    assert (kept.listed()[OPEN]["open"], kept.listed()[OPEN]["unread_documents"]) == (1, 1)
    assert kept.index()["unread_documents"] == 1
    assert "PLAN_1.md is not counted: " in ran.stderr


def no_quests_to_read_is_a_failure_that_writes_nothing(kept: Kept) -> None:
    ran = kept.run()
    assert ran.returncode == 1
    assert "is no folder" in ran.stderr
    assert not kept.into.exists(), "a pass with no quests to read writes no folder"


def main() -> None:
    """Run every case against the program named, each over a folder of its own."""
    cases = [
        an_open_quests_unticked_lines_are_listed,
        a_quest_with_nothing_open_is_listed_with_none,
        an_ended_quest_is_named_by_its_id_alone,
        a_quest_is_its_folder_whatever_its_readme_claims,
        an_ended_documents_lines_are_counted_apart,
        a_quest_kept_home_says_only_how_much_it_leaves_open,
        any_word_for_documents_keeps_a_quest_home,
        a_line_shaped_like_a_secret_is_withheld,
        a_long_line_is_cut_and_says_so,
        a_box_inside_a_fence_is_no_open_line,
        a_quest_larger_than_a_part_lists_what_fits,
        a_quests_seats_are_the_sessions_its_record_calls_active,
        many_quests_go_in_parts_no_larger_than_one_may_be,
        a_pass_that_stops_midway_leaves_the_last_list_whole,
        only_a_file_that_moved_is_read_again,
        a_quest_moved_when_its_newest_file_did,
        what_cant_be_read_is_said_and_costs_only_itself,
        a_document_that_cant_be_read_is_counted_as_unread,
        no_quests_to_read_is_a_failure_that_writes_nothing,
    ]
    for case in cases:
        with tempfile.TemporaryDirectory() as root:
            case(Kept(sys.argv[1], Path(root)))
        print(f"ok  {case.__name__}")


if __name__ == "__main__":
    main()
