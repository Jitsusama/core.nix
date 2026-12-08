"""Write what every open quest leaves open, and none of its documents, for a reader elsewhere.

A record of open work is kept on another machine, which is given only some quests to read. This
runs where the quests are kept and writes, for each quest that hasn't ended, its id, title,
status, priority, parent, when it last moved, the sessions its record calls active, and each
unticked line of its README and its documents that haven't ended: the line's number, the heading
it sits under and its words, cut at 600 characters. It writes no other word of any document.

    open-quests write --quests FOLDER --into FOLDER [--seen FILE]

It reads files alone and asks no node anything. With `--seen`, a file it has read as it stands
isn't read again, so a pass after the first reads only what moved; what it kept is read by the
program that wrote it alone, so a change to what is withheld reaches every file at once.

What it writes is `open-quests.json`, the index, and beside it `open-quests-a-00.json` and on,
each a list of quests, a quest a line, and each part under 200 KiB so a machine sent only small
files is sent every one. A pass lays its parts under the letter the standing index doesn't name,
`a` or `b`, then the index, and leaves the other letter's standing until the next pass lays over
them: the index a reader finds names whole parts for as long as it stands, and one caught
copying the folder as the index turns still finds the parts it read of. The index names each
part with its size and SHA-256, so a reader holding a folder half sent refuses it and keeps its
last. One pass writes at a time, and one that finds no quest where a list stands leaves it be.
`open-quests-ended-a.json` lists the ids of the quests that have ended, named the same way, so a
reader can tell a quest that ended from one this machine never held. A quest whose README can't
be read is named in the index's `unread` and said on stderr, never left out unsaid.

A quest is its folder: its id is the folder's name, whatever its README claims, and a link is
never followed, to a file or to a folder, so no quest lists another's lines. What is held back,
each for what it keeps:

- A quest whose README names `documents` anywhere in its front matter keeps its documents
  where they are, so it gets its id, status and priority and a count of its open lines, never
  its title or a line. `documents: home` is the person's word that its text goes nowhere, and
  any other word or spelling there is read the same way, as is a README whose front matter
  can't be read.
- A title or line holding something shaped like a secret (a private key, a token by how it
  opens, a signed web token, an address carrying a password, a password or key assigned) is
  counted and its words withheld, so a key pasted into a plan isn't copied to another machine.
  A heading so shaped is left blank, a field so shaped left out, and a document so named
  counted as unread. The shapes are a list, so a secret of no known shape still goes out.
- A title or line goes out without the characters that show as nothing or steer a terminal.
- A quest with more open lines than a part holds lists those that fit and counts the rest.

The words it lists are whatever a session wrote in a plan. A reader shows and counts them, and
takes none as an instruction.
"""

import argparse
import contextlib
import datetime as dt
import fcntl
import hashlib
import json
import os
import pathlib
import re
import stat
import sys
import unicodedata
from typing import Any

Json = dict[str, Any]

ENDED = {"concluded", "retired"}
FOLDERS = ("plans", "research", "briefs", "reports")
MOST = 600
MOST_OF_A_TITLE = 200
MOST_SEATS = 50
# A README or a plan past this is no document a person wrote, and is not read.
MOST_READ = 16 * 1024 * 1024
MOST_OF_A_ROOM = 1024 * 1024
# A part's own marks take 5 bytes about one quest's line and 3 more than is counted about many.
PART = 200 * 1024 - 6
INDEX = "open-quests.json"
VERSION = 2

QUEST = re.compile(r"QEST-\d{8}-[0-9A-Z]{6}")
DOCUMENT = re.compile(r"[A-Za-z0-9][A-Za-z0-9._-]{0,120}\.md")
ROOM = re.compile(r"sessions-from-([A-Za-z0-9][A-Za-z0-9._-]{0,120})\.json")
SESSION = re.compile(r"[0-9A-Za-z][0-9A-Za-z-]{3,63}")
# What a field of the front matter may say to be passed on: a word, a date, an id.
PLAIN = re.compile(r"[A-Za-z0-9][A-Za-z0-9 ._:+-]{0,63}")
# `documents` as a field, however it is spelled: quoted, indented, spaced, or inside braces.
KEPT_HOME = re.compile(r"(?i)documents[\"']?\s*:")
OURS = re.compile(r"\.?open-quests[-.].+\.(?:jsonl?|new)")
FIELD = re.compile(r"^([A-Za-z][A-Za-z0-9_]*):[ \t]*(.*)$")
BOX = re.compile(r"^\s*- \[ \] (.*)")
BULLET = re.compile(r"^\s*- ")
FENCE = re.compile(r"^ {0,3}(`{3,}|~{3,})(.*)$")
SEAT = re.compile(r"^  - id:\s*(\S+)")
SEAT_FIELD = re.compile(r"^\s+(status|hostId):\s*(\S+)")
SECRET = re.compile(
    r"-----BEGIN [A-Z ]*PRIVATE KEY"
    r"|AGE-SECRET-KEY-1"
    r"|\b(?:sk|rk|ghp|gho|ghs|ghu|ghr|github_pat|glpat|shpat|shpss|shpca|shppa|xox[abeprs]|xapp)"
    r"[-_][A-Za-z0-9_-]{16,}"
    r"|\b(?:ops|npm|hf|tskey|dop_v1)[-_][A-Za-z0-9_-]{30,}"
    r"|\bA[KS]IA[0-9A-Z]{16}\b"
    r"|\bAIza[A-Za-z0-9_-]{30,}"
    r"|\bya29\.[A-Za-z0-9_-]{20,}"
    r"|\beyJ[A-Za-z0-9_-]{8,}\.eyJ[A-Za-z0-9_-]{8,}\."
    r"|://[^\s/:@]*:[^\s@]+@"
    r"|(?i:\bbearer\s+[A-Za-z0-9._~+/-]{20,})"
    # A name assigned: alone, or joined to others by a mark (DB_PASSWORD, client-secret-v2).
    r"|(?i:(?<![A-Za-z0-9])(?:[A-Za-z0-9]+[_-])*"
    r"(?:pass(?:word|wd)?|secret|token|api[_-]?key|access[_-]?key)(?:[_-][A-Za-z0-9]+)*"
    r"[\"']?\s*[:=]\s*[\"']?[^\s\"']{8,})"
    # The same joined by a capital (dbPassword, clientSecret).
    r"|\b[a-z][A-Za-z0-9]*(?:Pass(?:word|wd)|Secret|Token|ApiKey|AccessKey)[A-Za-z0-9]*"
    r"[\"']?\s*[:=]\s*[\"']?[^\s\"']{8,}"
)
WITHHELD = "it holds something shaped like a secret"
NO_PLAIN_FILE = "it is no plain file"
NO_QUESTS = "it holds no quest now, and a list of none would take the place of the last"
BUSY = "another pass is writing it"
NAMED_AS_ONE = "its name holds something shaped like a secret"


class UnreadError(Exception):
    """A file that is there and can't be read as a document, with why."""


class UnwrittenError(Exception):
    """A list that isn't written, with why, leaving the last as it stands."""


def folder_itself(path: pathlib.Path) -> bool:
    """Say whether a path is a folder and no link to one."""
    try:
        return stat.S_ISDIR(path.lstat().st_mode)
    except OSError:
        return False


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


def sessions(head: list[str]) -> list[Json]:
    """Give each session a quest's README names: its id, how it stands and where it ran."""
    found: dict[str, Json] = {}
    within = False
    last: Json = {}
    for line in head:
        if FIELD.match(line):
            within = line.startswith("sessions:")
            continue
        if not within:
            continue
        seat = SEAT.match(line)
        if seat:
            # An older README may name one session twice, and the last is how it stands.
            named = seat.group(1).strip("\"'")
            last = found[named] = {"id": named}
            continue
        field = SEAT_FIELD.match(line)
        if field and last:
            name = "host" if field.group(1) == "hostId" else "status"
            last.setdefault(name, field.group(2).strip("\"'"))
    return list(found.values())


def room(path: pathlib.Path, machine: str) -> tuple[list[Json], list[str]]:
    """Give the sessions a room keeps beside a README, and the README's own it took out."""
    try:
        kept = json.loads(contents(path, MOST_OF_A_ROOM))
    except UnreadError, ValueError, RecursionError:
        return [], []
    if not isinstance(kept, dict):
        return [], []
    # A file of another shape says nothing, and costs neither its quest nor the pass.
    said, took = kept.get("sessions"), kept.get("gone")
    held = [
        {"id": seat["id"], "status": seat.get("status"), "host": machine}
        for seat in (said if isinstance(said, list) else [])
        if isinstance(seat, dict) and isinstance(seat.get("id"), str)
    ]
    return held, [
        gone for gone in (took if isinstance(took, list) else []) if isinstance(gone, str)
    ]


def seats(folder: pathlib.Path, own: list[Json]) -> list[Json]:
    """Give the sessions a quest's record calls active, each room's laid over the README's.

    A room writes no session into a README it shares, and keeps its own beside it in
    `attachments/sessions-from-<machine>.json`, with the README's it took out. This is the
    record's word, which a session that died without closing leaves standing, so a reader
    proves each against the machine's own list of sessions.

    What a room took out is of the README's own entries, and never a session another room
    holds: taken in the order of the files' names, one room's list would take out another's
    live session, or not, by how the two rooms were named.
    """
    names: list[str] = []
    if folder_itself(folder / "attachments"):
        with contextlib.suppress(OSError):
            names = sorted(entry.name for entry in os.scandir(folder / "attachments"))
    held: dict[str, Json] = {}
    taken: set[str] = set()
    for name in names:
        named = ROOM.fullmatch(name)
        if not named:
            continue
        holds, gone = room(folder / "attachments" / name, named.group(1))
        taken.update(gone)
        held.update({seat["id"]: seat for seat in holds if seat["id"] not in gone})
    found = {seat["id"]: seat for seat in own if seat["id"] not in taken} | held
    active = [
        {"id": seat["id"], "host": seat.get("host", "")}
        for seat in found.values()
        if seat.get("status") == "active"
        and SESSION.fullmatch(seat["id"])
        and PLAIN.fullmatch(seat.get("host") or "nowhere")
    ]
    return active[:MOST_SEATS]


def contents(path: pathlib.Path, most: int) -> str:
    """Read a plain file of no more than so much, following no link and waiting on no pipe."""
    try:
        opened = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    except OSError as why:
        raise UnreadError(why.strerror or str(why)) from why
    with os.fdopen(opened, "rb") as file:
        found = os.fstat(file.fileno())
        if not stat.S_ISREG(found.st_mode):
            raise UnreadError(NO_PLAIN_FILE)
        if found.st_size > most:
            past = f"it is {found.st_size} bytes, past the {most} a document may be"
            raise UnreadError(past)
        try:
            return file.read(most + 1).decode("utf-8", errors="replace")
        except OSError as why:
            raise UnreadError(why.strerror or str(why)) from why


def shown(words: str, most: int) -> tuple[str, bool]:
    """Give words as they may go out, cut to their most, or none and that they were withheld."""
    if SECRET.search(words):
        return "", True
    plain = "".join(
        " " if mark == "\t" else mark
        for mark in words
        if mark == "\t" or unicodedata.category(mark) not in {"Cc", "Cf"}
    )
    return plain[:most], False


def title(lines: list[str], body: int) -> str:
    """Give a document's first heading."""
    for line in lines[body:]:
        if line.startswith("# "):
            return line[2:].strip()
    return ""


def carried(first: str, lines: list[str], after: int) -> str:
    """Give a box's words whole: its own line's and those of the lines after that carry it on."""
    said = [first.strip()]
    for at in range(after, len(lines)):
        more = lines[at]
        if not more.strip() or BULLET.match(more) or more.startswith("#") or FENCE.match(more):
            break
        said.append(more.strip())
    return " ".join(said)


def opens(line: str) -> tuple[str, int] | None:
    """Give the mark and length of the fence a line opens, or None where it opens none.

    A line of prose that starts with code in backticks holds another backtick, and is no fence.
    """
    fence = FENCE.match(line)
    if not fence or (fence.group(1)[0] == "`" and "`" in fence.group(2)):
        return None
    return fence.group(1)[0], len(fence.group(1))


def closes(line: str, mark: str, length: int) -> bool:
    """Say whether a line closes a fence: its own mark, as long at least, and no word after."""
    fence = FENCE.match(line)
    return bool(
        fence
        and fence.group(1)[0] == mark
        and len(fence.group(1)) >= length
        and not fence.group(2).strip()
    )


def fenced(lines: list[str], body: int) -> set[int]:
    """Give the lines of a document that sit in a fenced block, its fences among them.

    A fence closes only at its own mark, as long at least, with no word after it, so a stray
    mark of another kind above a block pairs with nothing. A fence nothing closes fences
    nothing: hiding the rest of a plan behind one stray mark would lose the work under it,
    where listing an example costs a line.
    """
    inside: set[int] = set()
    at = body
    while at < len(lines):
        opened = opens(lines[at])
        if opened:
            end = next((to for to in range(at + 1, len(lines)) if closes(lines[to], *opened)), None)
            if end is not None:
                inside.update(range(at, end + 1))
                at = end
        at += 1
    return inside


def open_lines(lines: list[str], body: int) -> list[Json]:
    """Give each unticked box of a document, with the lines carrying it on and its heading.

    A box inside a fenced block is an example of one, and is no work left open.
    """
    found: list[Json] = []
    heading = ""
    inside = fenced(lines, body)
    for at in range(body, len(lines)):
        line = lines[at]
        if at in inside:
            continue
        if line.startswith("## "):
            heading, _ = shown(line[3:], MOST)
            heading = re.sub(r"[^\w &]", "", heading).strip()[:MOST_OF_A_TITLE]
        box = BOX.match(line)
        if not box:
            continue
        whole = carried(box.group(1), lines, at + 1)
        words, withheld = shown(whole, MOST)
        item: Json = {"line": at + 1, "heading": heading}
        if withheld:
            item["withheld"] = WITHHELD
        else:
            item["text"] = words
            if len(whole) > MOST:
                item["cut"] = True
        found.append(item)
    return found


def read(path: pathlib.Path) -> Json:
    """Read what one document says of itself and leaves open."""
    whole = contents(path, MOST_READ)
    head, body = front(whole)
    lines = whole.split("\n")
    named = fields(head)
    heading, withheld = shown(title(lines, body), MOST_OF_A_TITLE)
    return {
        "fields": {
            name: named[name]
            for name in ("kind", "parent", "status", "priority", "rank", "updated", "stage")
            if PLAIN.fullmatch(named.get(name, "")) and not SECRET.search(named[name])
        },
        # `documents` named at all, however spelled, or no field to say there is none.
        "home": any(KEPT_HOME.search(line) for line in head) or not named,
        "torn": not named,
        "title": heading,
        "title_withheld": withheld,
        "sessions": sessions(head) if path.name == "README.md" else [],
        "items": open_lines(lines, body),
    }


class Seen:
    """What each file held when last read, kept so a file that hasn't moved isn't read again."""

    def __init__(self, path: pathlib.Path | None) -> None:
        """Take what the last pass kept, where this same program wrote it and it can be read."""
        self.path = path
        self.was: Json = {}
        self.now: Json = {}
        self.read_now = 0
        # What it kept is what this program made of each file, so another program's is no use.
        self.program = hashlib.sha256(pathlib.Path(__file__).read_bytes()).hexdigest()
        if path is None:
            return
        with contextlib.suppress(OSError, ValueError, RecursionError):
            kept = json.loads(path.read_text(encoding="utf-8"))
            files = kept.get("files") if isinstance(kept, dict) else None
            if isinstance(files, dict) and kept.get("program") == self.program:
                self.was = files

    def of(self, path: pathlib.Path) -> Json | None:
        """Give what a file holds, and its time, or None where there is no such file.

        It is read only where its size, its times or the file itself moved: ticking a box
        leaves its size as it was. A file named like a secret is not read: its name would go out.
        """
        if SECRET.search(path.name):
            raise UnreadError(NAMED_AS_ONE)
        try:
            found = path.lstat()
        except FileNotFoundError:
            return None
        except OSError as why:
            raise UnreadError(why.strerror or str(why)) from why
        mark = [found.st_size, found.st_mtime_ns, found.st_ctime_ns, found.st_ino]
        kept = self.was.get(str(path))
        if isinstance(kept, dict) and kept.get("mark") == mark and "holds" in kept:
            self.now[str(path)] = kept
            return {**kept["holds"], "moved": found.st_mtime}
        holds = read(path)
        self.read_now += 1
        self.now[str(path)] = {"mark": mark, "holds": holds}
        return {**holds, "moved": found.st_mtime}

    def keep(self) -> None:
        """Write down what this pass read, for the next, where the account alone reads it."""
        if self.path is None:
            return
        self.path.parent.mkdir(parents=True, exist_ok=True, mode=0o700)
        kept = {"program": self.program, "files": self.now}
        lay(self.path, json.dumps(kept).encode(), 0o600)


def lay(path: pathlib.Path, holds: bytes, mode: int = 0o644) -> None:
    """Write a file whole or not at all, through a file of this pass's own and no link."""
    new = path.with_name(f".{path.name}.{os.getpid()}.new")
    with contextlib.suppress(FileNotFoundError):
        new.unlink()
    opened = os.open(new, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW, mode)
    try:
        with os.fdopen(opened, "wb") as file:
            file.write(holds)
        new.replace(path)
    except BaseException:
        # A write that failed leaves no half of itself for the next hour, or for a sender.
        with contextlib.suppress(OSError):
            new.unlink()
        raise


def stamp(seconds: float) -> str:
    """Write a time to the minute, in UTC, or nothing for a time no calendar holds."""
    try:
        at = dt.datetime.fromtimestamp(seconds, dt.UTC)
    except ValueError, OverflowError, OSError:
        return ""
    return at.strftime("%Y-%m-%dT%H:%MZ")


def journeyed(folder: pathlib.Path) -> float:
    """Give when a quest's Journey was last written, or 0 where it has none."""
    moved = 0.0
    with contextlib.suppress(OSError):
        moved = (folder / "JOURNEY.md").lstat().st_mtime
    days = folder / "attachments" / "journey"
    if folder_itself(folder / "attachments") and folder_itself(days):
        with contextlib.suppress(OSError):
            for entry in os.scandir(days):
                moved = max(moved, entry.stat(follow_symlinks=False).st_mtime)
    return moved


def documents(folder: pathlib.Path) -> list[pathlib.Path]:
    """Give a quest's documents: the files of its plans, research, briefs and reports."""
    found: list[pathlib.Path] = []
    for name in FOLDERS:
        if not folder_itself(folder / name):
            # A link to a folder is another quest's documents, or anything else it can read.
            continue
        with contextlib.suppress(OSError):
            found.extend(
                pathlib.Path(entry.path)
                for entry in os.scandir(folder / name)
                if DOCUMENT.fullmatch(entry.name) and entry.is_file(follow_symlinks=False)
            )
    return sorted(found)


def left_open(folder: pathlib.Path, seen: Seen) -> tuple[list[Json], int, int, float]:
    """Give a quest's documents that leave lines open, and when the newest of them moved.

    With them go how many lines its ended documents leave, and how many it couldn't read.
    """
    listed: list[Json] = []
    ended = unread = 0
    moved = 0.0
    for path in documents(folder):
        try:
            holds = seen.of(path)
        except UnreadError as why:
            print(f"open-quests: {path} is not counted: {why}", file=sys.stderr)
            unread += 1
            continue
        if holds is None:
            continue
        moved = max(moved, holds["moved"])
        stage = holds["fields"].get("stage", "")
        if stage in ENDED:
            ended += len(holds["items"])
        elif holds["items"]:
            name = f"{path.parent.name}/{path.name}"
            listed.append({"name": name, "stage": stage, "items": holds["items"]})
    return listed, ended, unread, moved


def quest(folder: pathlib.Path, seen: Seen) -> Json | None:
    """Give one quest's line, its id alone where it has ended, or None where it has no README.

    Its id is its folder's name: the folder is the fact, and an `id` in its README a claim.
    """
    readme = seen.of(folder / "README.md")
    if readme is None:
        return None
    said = readme["fields"]
    if said.get("status") in ENDED:
        return {"id": folder.name, "ended": True}
    line: Json = {"id": folder.name}
    line.update(
        {
            name: said[name]
            for name in ("kind", "status", "priority", "parent", "rank", "updated")
            if name in said
        }
    )
    listed, ended, unread, moved = left_open(folder, seen)
    if readme["items"]:
        listed.insert(0, {"name": "README.md", "stage": "readme", "items": readme["items"]})
    line["moved"] = stamp(max(moved, readme["moved"], journeyed(folder)))
    line["open"] = sum(len(document["items"]) for document in listed)
    if unread:
        line["unread_documents"] = unread
    if readme["home"]:
        # Its documents stay home: no title and no line, only how much it leaves open.
        return {**line, "home": True} | ({"torn": True} if readme["torn"] else {})
    line["title"] = readme["title"]
    if readme["title_withheld"]:
        line["title_withheld"] = WITHHELD
    line["seats"] = seats(folder, readme["sessions"])
    if ended:
        line["left_at_an_end"] = ended
    line["documents"] = listed
    return line


def encoded(line: Json) -> bytes:
    """Write a quest's line as a part holds it."""
    return json.dumps(line, ensure_ascii=False, separators=(",", ":")).encode()


def fitted(line: Json) -> bytes:
    """Give a quest's line no larger than a part: the lines that fit, and a count of the rest."""
    whole = encoded(line)
    if len(whole) <= PART:
        return whole
    kept: list[Json] = []
    listed = 0
    room = PART - len(encoded({**line, "documents": [], "unlisted": line["open"]}))
    for document in line["documents"]:
        room -= len(encoded({**document, "items": []})) + 1
        if room < 0:
            break
        kept.append({**document, "items": []})
        for item in document["items"]:
            room -= len(encoded(item)) + 1
            if room < 0:
                break
            kept[-1]["items"].append(item)
            listed += 1
        if room < 0:
            break
    return encoded({**line, "documents": kept, "unlisted": line["open"] - listed})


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


def letter(into: pathlib.Path) -> str:
    """Give the letter the standing index's parts don't go by, for this pass's to go by."""
    try:
        index = json.loads(contents(into / INDEX, MOST_OF_A_ROOM))
    except UnreadError, ValueError, RecursionError:
        return "a"
    named = index.get("parts") if isinstance(index, dict) else None
    names = [part.get("name") for part in named or [] if isinstance(part, dict)]
    standing = any(isinstance(name, str) and name.startswith("open-quests-a-") for name in names)
    return "b" if standing else "a"


def every(quests: pathlib.Path, seen: Seen) -> tuple[list[Json], list[str], list[str]]:
    """Read every quest: the lines of the open, and the ids of the ended and of the unread."""
    found: list[Json] = []
    ended: list[str] = []
    unread: list[str] = []
    with os.scandir(quests) as entries:
        folders = sorted(
            entry.name
            for entry in entries
            if QUEST.fullmatch(entry.name) and entry.is_dir(follow_symlinks=False)
        )
    for name in folders:
        try:
            line = quest(quests / name, seen)
        except (UnreadError, OSError, ValueError) as why:
            # One quest that can't be read costs the list that quest, and says so.
            print(f"open-quests: {name} is not listed: {why}", file=sys.stderr)
            unread.append(name)
            continue
        if line is None:
            continue
        if line.get("ended"):
            ended.append(name)
        else:
            found.append(line)
    return found, ended, unread


def laid(path: pathlib.Path, holds: bytes) -> Json:
    """Lay one file of the list, and give what the index says of it."""
    lay(path, holds)
    return {"name": path.name, "bytes": len(holds), "sha256": hashlib.sha256(holds).hexdigest()}


def write(quests: pathlib.Path, into: pathlib.Path, seen: Seen) -> Json:
    """Read every quest and lay what each leaves open, one pass at a time."""
    found, ended, unread = every(quests, seen)
    if not (found or ended or unread) and os.path.lexists(into / INDEX):
        # Quests that all went at once are a folder gone astray, not work all done.
        none = f"{quests}: {NO_QUESTS}"
        raise UnwrittenError(none)
    into.mkdir(parents=True, exist_ok=True)
    held = os.open(into, os.O_RDONLY | os.O_DIRECTORY)
    try:
        try:
            fcntl.flock(held, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError as why:
            busy = f"{into}: {BUSY}"
            raise UnwrittenError(busy) from why
        return listed(into, (found, ended, unread), seen)
    finally:
        os.close(held)


def listed(into: pathlib.Path, read_: tuple[list[Json], list[str], list[str]], seen: Seen) -> Json:
    """Lay the parts of what was read under the letter free for them, then the index."""
    found, ended, unread = read_
    goes_by = letter(into)
    named: list[Json] = []
    for at, part in enumerate(parts([fitted(line) for line in found])):
        holds = b"[\n" + b",\n".join(part) + b"\n]\n"
        name = f"open-quests-{goes_by}-{at:02d}.json"
        named.append({**laid(into / name, holds), "quests": len(part)})
    gone = json.dumps(ended, separators=(",", ":")).encode() + b"\n"
    index: Json = {
        "version": VERSION,
        "at": stamp(dt.datetime.now(dt.UTC).timestamp()),
        "quests": len(found),
        "ended": len(ended),
        "ended_list": laid(into / f"open-quests-ended-{goes_by}.json", gone),
        "unread": unread,
        "unread_documents": sum(line.get("unread_documents", 0) for line in found),
        "with_open_lines": sum(1 for line in found if line["open"]),
        "open_lines": sum(line["open"] for line in found),
        "kept_home": sum(1 for line in found if line.get("home")),
        "withheld": sum(
            1
            for line in found
            for document in line.get("documents", [])
            for item in document["items"]
            if "withheld" in item
        )
        + sum(1 for line in found if "title_withheld" in line),
        "files_read": seen.read_now,
        "parts": named,
    }
    lay(into / INDEX, json.dumps(index, indent=1).encode() + b"\n")
    # What goes: a part of this letter a longer pass laid, one under a name parts first went by,
    # and what a pass that was stopped left half written. The other letter's stand until the
    # next pass lays over them, so one copying the folder as the index turned finds them whole.
    kept = {part["name"] for part in named} | {index["ended_list"]["name"]}
    other = "b" if goes_by == "a" else "a"
    last = re.compile(rf"open-quests-(?:ended-{other}|{other}-\d\d)\.json")
    for entry in os.scandir(into):
        if OURS.fullmatch(entry.name) and entry.name not in kept and not last.fullmatch(entry.name):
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
    try:
        index = write(told.quests, told.into, Seen(told.seen))
    except UnwrittenError as why:
        print(f"open-quests: no list is written: {why}", file=sys.stderr)
        return 1
    except OSError as why:
        where = "" if told.into.is_dir() else f" ({told.into} is not there and can't be made)"
        print(f"open-quests: the list can't be written: {why}{where}", file=sys.stderr)
        return 1
    print(
        f"{index['quests']} open quests, {index['with_open_lines']} of them with "
        f"{index['open_lines']} open lines, in {len(index['parts'])} parts; "
        f"{index['kept_home']} kept home, {index['withheld']} lines withheld, "
        f"{len(index['unread'])} quests and {index['unread_documents']} documents unread, "
        f"{index['files_read']} files read"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
