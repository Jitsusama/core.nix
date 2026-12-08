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


def a_line_shaped_like_a_secret_is_withheld(kept: Kept) -> None:
    secrets = [
        "the key is -----BEGIN OPENSSH PRIVATE KEY----- b3BlbnNzaC1rZXk",
        "use ghp_abcdefghijklmnopqrstuvwxyz0123456789 to push",
        "fetch https://someone:hunter2@example.com/repo.git",
        "bearer eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.abc",
    ]
    lines = [f"- [ ] {secret}" for secret in secrets]
    kept.quest(OPEN, readme(OPEN, "Holds a Key", *lines, "- [ ] a plain line about a secret"))
    assert kept.run().returncode == 0
    items = kept.listed()[OPEN]["documents"][0]["items"]
    assert [sorted(item) for item in items[:-1]] == [["heading", "line", "withheld"]] * len(secrets)
    assert items[-1]["text"] == "a plain line about a secret"
    assert kept.index()["withheld"] == len(secrets)
    written = b"".join(path.read_bytes() for path in kept.into.iterdir())
    assert not any(secret.split()[-1].encode() in written for secret in secrets[:1])
    assert b"hunter2" not in written
    assert b"ghp_" not in written


def a_long_line_is_cut_and_says_so(kept: Kept) -> None:
    kept.quest(OPEN, readme(OPEN, "Runs Long", "- [ ] " + "word " * 400, "- [ ] short"))
    assert kept.run().returncode == 0
    long, short = kept.listed()[OPEN]["documents"][0]["items"]
    assert (len(long["text"]), long["cut"]) == (MOST, True)
    assert "cut" not in short


def a_quests_seats_are_those_its_record_hasnt_ended(kept: Kept) -> None:
    sessions = """sessions:
  - id: 01a1f4ec
    status: active
    process:
      hostId: a-machine
  - id: 01a20a2b
    status: ended
  - id: 01a20a2c
    status: detached
    process:
      hostId: another
budget: none
  - id: not-a-seat"""
    text = readme(OPEN, "Seated").replace("status: active\n", f"status: active\n{sessions}\n", 1)
    kept.quest(OPEN, text)
    assert kept.run().returncode == 0
    assert kept.listed()[OPEN]["seats"] == [
        {"status": "active", "host": "a-machine"},
        {"status": "detached", "host": "another"},
    ]


def many_quests_go_in_parts_no_larger_than_one_may_be(kept: Kept) -> None:
    lines = [f"- [ ] {at}. " + "a line of some length " * 20 for at in range(40)]
    names = [f"QEST-20261205-{at:06d}" for at in range(30)]
    for name in names:
        kept.quest(name, readme(name, "One of Many", *lines))
    # A part a longer pass left, and one under the name parts first went by.
    kept.into.mkdir()
    (kept.into / "open-quests-09.json").write_text("[]")
    (kept.into / "open-quests-00.jsonl").write_text("")
    (kept.into / "another-file.json").write_text("{}")
    assert kept.run().returncode == 0
    assert list(kept.listed()) == names
    parts = [part["name"] for part in kept.index()["parts"]]
    assert len(parts) > 1
    assert sorted(path.name for path in kept.into.iterdir()) == sorted(
        [*parts, "another-file.json", "open-quests-ended.json", "open-quests.json"]
    )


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
    # What it kept and can't read costs a pass nothing but the reading.
    Path(seen[1]).write_text("{")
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


def what_cant_be_read_costs_only_itself(kept: Kept) -> None:
    kept.quest(OPEN, readme(OPEN, "Whole", "- [ ] 1. Here"))
    (kept.quests / "QEST-20261206-NOREAD").mkdir(parents=True)
    (kept.quests / "QEST-20261207-BINARY").mkdir()
    (kept.quests / "QEST-20261207-BINARY" / "README.md").write_bytes(b"\xff\xfe\n- [ ] torn\n")
    assert kept.run().returncode == 0
    listed = kept.listed()
    assert listed[OPEN]["open"] == 1
    assert "QEST-20261206-NOREAD" not in listed
    assert listed["QEST-20261207-BINARY"]["open"] == 1


def no_quests_to_read_is_a_failure_that_writes_nothing(kept: Kept) -> None:
    ran = kept.run()
    assert ran.returncode == 1
    assert "is no folder" in ran.stderr
    assert not kept.into.exists()


def main() -> None:
    """Run every case against the program named, each over a folder of its own."""
    cases = [
        an_open_quests_unticked_lines_are_listed,
        a_quest_with_nothing_open_is_listed_with_none,
        an_ended_quest_is_named_by_its_id_alone,
        an_ended_documents_lines_are_counted_apart,
        a_quest_kept_home_says_only_how_much_it_leaves_open,
        a_line_shaped_like_a_secret_is_withheld,
        a_long_line_is_cut_and_says_so,
        a_quests_seats_are_those_its_record_hasnt_ended,
        many_quests_go_in_parts_no_larger_than_one_may_be,
        only_a_file_that_moved_is_read_again,
        a_quest_moved_when_its_newest_file_did,
        what_cant_be_read_costs_only_itself,
        no_quests_to_read_is_a_failure_that_writes_nothing,
    ]
    for case in cases:
        with tempfile.TemporaryDirectory() as root:
            case(Kept(sys.argv[1], Path(root)))
        print(f"ok  {case.__name__}")


if __name__ == "__main__":
    main()
