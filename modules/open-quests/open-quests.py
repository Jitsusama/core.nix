"""Write what every open quest leaves open, and none of its documents, for a ledger elsewhere.

The ledger of open work runs on another machine, which is given only some quests to read. This
runs where the quests are kept and writes, for each quest that hasn't ended, its id, title,
status, priority, parent, when it last moved, the seats its record names, and each unticked line
of its README and its documents that haven't ended: the line's number, the heading it sits under
and its words, cut at 600 characters. It writes no other word of any document.

    open-quests write --quests FOLDER --into FOLDER [--seen FILE]

It reads files alone and asks no node anything. With `--seen`, a file it has read at its size and
time isn't read again, so a pass after the first reads only what moved.

What it writes is `open-quests.json`, the index, and beside it `open-quests-00.json` and on, each
a list of quests, a quest a line, and each part under 200 KiB so a machine sent only small files
is sent every one. The index names each part with its size and SHA-256 and is written last, each
file by a rename, so a reader that checks the parts against the index never takes a pass half
written. `open-quests-ended.json` lists the ids of the quests that have ended, which the index
names the same way, so a reader can tell a quest that ended from one this machine never held.

Two things are held back, each for what it keeps:

- A quest marked `documents: home` keeps its documents where they are, so it gets its id, status
  and priority and a count of its open lines, never its title or a line. That mark is the
  person's word that its text goes nowhere.
- A line holding something shaped like a secret (a private key, a token by how it opens, a signed
  web token, an address carrying a password) is counted and its words withheld, so a key pasted
  into a plan isn't copied to another machine.
"""

import argparse
import contextlib
import datetime as dt
import hashlib
import json
import os
import pathlib
import re
import sys
from typing import Any

Json = dict[str, Any]

ENDED = {"concluded", "retired"}
FOLDERS = ("plans", "research", "briefs", "reports")
MOST = 600
PART = 200 * 1024 - 4
INDEX = "open-quests.json"
ENDED_LIST = "open-quests-ended.json"
VERSION = 1

FIELD = re.compile(r"^([A-Za-z][A-Za-z0-9_]*):[ \t]*(.*)$")
BOX = re.compile(r"^\s*- \[ \] (.*)")
BULLET = re.compile(r"^\s*- ")
SEAT = re.compile(r"^  - id:\s*(\S+)")
SEAT_FIELD = re.compile(r"^\s+(status|hostId):\s*(\S+)")
SECRET = re.compile(
    r"-----BEGIN [A-Z ]*PRIVATE KEY"
    r"|\b(?:sk|ghp|gho|ghs|ghu|github_pat|glpat|shpat|shpss|xox[abeprs])[-_][A-Za-z0-9_-]{16,}"
    r"|\bAKIA[0-9A-Z]{16}\b"
    r"|\bya29\.[A-Za-z0-9_-]{20,}"
    r"|\beyJ[A-Za-z0-9_-]{8,}\.eyJ[A-Za-z0-9_-]{8,}\."
    r"|://[^\s/:@]+:[^\s/@]+@"
)
WITHHELD = "it holds something shaped like a secret"


def front(text: str) -> tuple[list[str], int]:
    """Give the lines of a document's front matter, and the line its body starts on."""
    lines = text.split("\n")
    if not lines or lines[0].strip() != "---":
        return [], 0
    for at in range(1, len(lines)):
        if lines[at].strip() == "---":
            return lines[1:at], at + 1
    return [], 0


def fields(head: list[str]) -> dict[str, str]:
    """Give the front matter's own fields by name: those on one line at its left edge."""
    found: dict[str, str] = {}
    for line in head:
        field = FIELD.match(line)
        if field:
            found.setdefault(field.group(1), field.group(2).strip().strip("\"'"))
    return found


def seats(head: list[str]) -> list[Json]:
    """Give the sessions a quest's record names and doesn't call ended: where each ran and stands.

    This is the record's word, which a session that died without closing leaves standing, so a
    reader proves each against the machine's own list of sessions.
    """
    found: list[Json] = []
    within = False
    for line in head:
        if FIELD.match(line):
            within = line.startswith("sessions:")
            continue
        if not within:
            continue
        if SEAT.match(line):
            found.append({})
            continue
        field = SEAT_FIELD.match(line)
        if field and found:
            found[-1].setdefault("host" if field.group(1) == "hostId" else "status", field.group(2))
    return [seat for seat in found if seat.get("status") not in ENDED | {"ended"}]


def title(lines: list[str], body: int) -> str:
    """Give a document's first heading."""
    for line in lines[body:]:
        if line.startswith("# "):
            return line[2:].strip()
    return ""


def open_lines(lines: list[str], body: int) -> list[Json]:
    """Give each unticked box of a document, with the lines carrying it on and its heading."""
    found: list[Json] = []
    heading = ""
    for at in range(body, len(lines)):
        line = lines[at]
        if line.startswith("## "):
            heading = re.sub(r"[^\w &]", "", line[3:]).strip()
        box = BOX.match(line)
        if not box:
            continue
        said = [box.group(1).strip()]
        for more in lines[at + 1 :]:
            if not more.strip() or BULLET.match(more) or more.startswith("#"):
                break
            said.append(more.strip())
        whole = " ".join(said)
        item: Json = {"line": at + 1, "heading": heading}
        if SECRET.search(whole):
            item["withheld"] = WITHHELD
        else:
            item["text"] = whole[:MOST]
            if len(whole) > MOST:
                item["cut"] = True
        found.append(item)
    return found


def read(path: pathlib.Path) -> Json | None:
    """Read what one document says of itself and leaves open, or None where it can't be read."""
    try:
        text = path.read_text(encoding="utf-8", errors="replace")
    except OSError:
        return None
    head, body = front(text)
    lines = text.split("\n")
    named = fields(head)
    return {
        "fields": {
            name: named[name]
            for name in (
                "id",
                "kind",
                "parent",
                "status",
                "priority",
                "rank",
                "updated",
                "stage",
                "documents",
            )
            if name in named
        },
        "title": title(lines, body),
        "seats": seats(head) if path.name == "README.md" else [],
        "items": open_lines(lines, body),
    }


class Seen:
    """What each file held when last read, kept so a file that hasn't moved isn't read again."""

    def __init__(self, path: pathlib.Path | None) -> None:
        """Take what the last pass kept, or nothing where it kept none that can be read."""
        self.path = path
        self.was: Json = {}
        self.now: Json = {}
        self.read_now = 0
        if path is None:
            return
        with contextlib.suppress(OSError, ValueError):
            kept = json.loads(path.read_text(encoding="utf-8"))
            if isinstance(kept, dict) and kept.get("version") == VERSION:
                self.was = kept.get("files", {})

    def of(self, path: pathlib.Path) -> Json | None:
        """Give what a file holds, and its time, reading it only where its size or time moved."""
        try:
            stat = path.stat()
        except OSError:
            return None
        mark = [stat.st_size, stat.st_mtime_ns]
        kept = self.was.get(str(path))
        if kept and kept["mark"] == mark:
            self.now[str(path)] = kept
            return {**kept["holds"], "moved": stat.st_mtime}
        holds = read(path)
        if holds is None:
            return None
        self.read_now += 1
        self.now[str(path)] = {"mark": mark, "holds": holds}
        return {**holds, "moved": stat.st_mtime}

    def keep(self) -> None:
        """Write down what this pass read, for the next."""
        if self.path is None:
            return
        self.path.parent.mkdir(parents=True, exist_ok=True)
        lay(self.path, json.dumps({"version": VERSION, "files": self.now}).encode())


def lay(path: pathlib.Path, holds: bytes) -> None:
    """Write a file whole or not at all."""
    new = path.with_name(f".{path.name}.new")
    new.write_bytes(holds)
    new.replace(path)


def stamp(seconds: float) -> str:
    """Write a time to the minute, in UTC."""
    at = dt.datetime.fromtimestamp(seconds, dt.UTC)
    return at.strftime("%Y-%m-%dT%H:%MZ")


def journeyed(folder: pathlib.Path) -> float:
    """Give when a quest's Journey was last written, or 0 where it has none."""
    moved = 0.0
    with contextlib.suppress(OSError):
        moved = (folder / "JOURNEY.md").stat().st_mtime
    with contextlib.suppress(OSError):
        for entry in os.scandir(folder / "attachments" / "journey"):
            moved = max(moved, entry.stat().st_mtime)
    return moved


def documents(folder: pathlib.Path) -> list[pathlib.Path]:
    """Give a quest's documents: the files of its plans, research, briefs and reports."""
    found: list[pathlib.Path] = []
    for name in FOLDERS:
        with contextlib.suppress(OSError):
            found.extend(
                pathlib.Path(entry.path)
                for entry in os.scandir(folder / name)
                if entry.name.endswith(".md") and entry.is_file()
            )
    return sorted(found)


def quest(folder: pathlib.Path, seen: Seen) -> Json | None:
    """Give one quest's line, its id alone where it has ended, or None where it has no README."""
    readme = seen.of(folder / "README.md")
    if readme is None:
        return None
    said = readme["fields"]
    if said.get("status") in ENDED:
        return {"id": said.get("id") or folder.name, "ended": True}
    line: Json = {"id": said.get("id") or folder.name}
    line.update(
        {
            name: said[name]
            for name in ("kind", "status", "priority", "parent", "rank", "updated")
            if name in said
        }
    )
    moved = max(readme["moved"], journeyed(folder))
    shown: list[Json] = []
    ended = 0
    if readme["items"]:
        shown.append({"name": "README.md", "stage": "readme", "items": readme["items"]})
    for path in documents(folder):
        holds = seen.of(path)
        if holds is None:
            continue
        moved = max(moved, holds["moved"])
        if not holds["items"]:
            continue
        stage = holds["fields"].get("stage", "")
        if stage in ENDED:
            ended += len(holds["items"])
            continue
        shown.append(
            {"name": f"{path.parent.name}/{path.name}", "stage": stage, "items": holds["items"]}
        )
    line["moved"] = stamp(moved)
    count = sum(len(document["items"]) for document in shown)
    if said.get("documents") == "home":
        # Its documents stay home: no title and no line, only how much it leaves open.
        return {**line, "home": True, "open": count}
    line["title"] = readme["title"]
    line["seats"] = readme["seats"]
    line["open"] = count
    if ended:
        line["left_at_an_end"] = ended
    line["documents"] = shown
    return line


def parts(lines: list[bytes]) -> list[list[bytes]]:
    """Split the quests' lines into parts, each as large as a part may be and no larger."""
    found: list[list[bytes]] = [[]]
    size = 0
    for line in lines:
        if found[-1] and size + len(line) + 2 > PART:
            found.append([])
            size = 0
        found[-1].append(line)
        size += len(line) + 2
    return found


def write(quests: pathlib.Path, into: pathlib.Path, seen: Seen) -> Json:
    """Read every quest and lay the parts, then the index that names them."""
    found: list[Json] = []
    ended: list[str] = []
    with os.scandir(quests) as entries:
        folders = sorted(
            entry.name for entry in entries if entry.name.startswith("QEST-") and entry.is_dir()
        )
    for name in folders:
        line = quest(quests / name, seen)
        if line is None:
            continue
        if line.get("ended"):
            ended.append(line["id"])
        else:
            found.append(line)
    into.mkdir(parents=True, exist_ok=True)
    named: list[Json] = []
    encoded = [
        json.dumps(line, ensure_ascii=False, separators=(",", ":")).encode() for line in found
    ]
    for at, part in enumerate(parts(encoded)):
        holds = b"[\n" + b",\n".join(part) + b"\n]\n"
        name = f"open-quests-{at:02d}.json"
        lay(into / name, holds)
        named.append(
            {
                "name": name,
                "bytes": len(holds),
                "quests": len(part),
                "sha256": hashlib.sha256(holds).hexdigest(),
            }
        )
    gone = json.dumps(ended, separators=(",", ":")).encode() + b"\n"
    lay(into / ENDED_LIST, gone)
    index: Json = {
        "version": VERSION,
        "at": stamp(dt.datetime.now(dt.UTC).timestamp()),
        "quests": len(found),
        "ended": len(ended),
        "ended_list": {
            "name": ENDED_LIST,
            "bytes": len(gone),
            "sha256": hashlib.sha256(gone).hexdigest(),
        },
        "with_open_lines": sum(1 for line in found if line["open"]),
        "open_lines": sum(line["open"] for line in found),
        "kept_home": sum(1 for line in found if line.get("home")),
        "withheld": sum(
            1
            for line in found
            for document in line.get("documents", [])
            for item in document["items"]
            if "withheld" in item
        ),
        "files_read": seen.read_now,
        "parts": named,
    }
    lay(into / INDEX, json.dumps(index, indent=1).encode() + b"\n")
    # A part a longer pass laid that this one didn't, or one under the name parts first went by:
    # the index no longer names it.
    kept = {part["name"] for part in named}
    for entry in os.scandir(into):
        if re.fullmatch(r"open-quests-\d+\.jsonl?", entry.name) and entry.name not in kept:
            with contextlib.suppress(OSError):
                pathlib.Path(entry.path).unlink()
    seen.keep()
    return index


def main() -> int:
    """Run the one thing it does, and say what it wrote."""
    asked = argparse.ArgumentParser(
        prog="open-quests", description=(__doc__ or "").split("\n", maxsplit=1)[0]
    )
    does = asked.add_subparsers(dest="does", required=True)
    writes = does.add_parser("write", help="read the quests and write what each leaves open")
    writes.add_argument(
        "--quests", type=pathlib.Path, required=True, help="the folder the quests are kept in"
    )
    writes.add_argument(
        "--into", type=pathlib.Path, required=True, help="the folder the index and its parts go in"
    )
    writes.add_argument(
        "--seen",
        type=pathlib.Path,
        help="a file to keep what was read in, so only what moved is read again",
    )
    told = asked.parse_args()
    if not told.quests.is_dir():
        print(
            f"open-quests: {told.quests} is no folder, so there are no quests to read",
            file=sys.stderr,
        )
        return 1
    index = write(told.quests, told.into, Seen(told.seen))
    print(
        f"{index['quests']} open quests, {index['with_open_lines']} of them with "
        f"{index['open_lines']} open lines, in {len(index['parts'])} parts; "
        f"{index['kept_home']} kept home, {index['withheld']} lines withheld, "
        f"{index['files_read']} files read"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
