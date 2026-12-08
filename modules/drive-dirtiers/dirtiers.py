"""Name who dirtied the pages the drive later writes, by cgroup and command name.

The block layer charges a write to whoever submits it, and a filesystem that compresses or
checksums submits from its own workers, so most of a drive's writes can be charged to no
slice. A page is dirtied by the task that wrote to it, though, and the kernel says each as
it happens: dirtied.bt counts those by the task's cgroup id and its command's name, for a
few minutes, as root. This turns its counts into the one file an account reads: pages by
cgroup and command name, most first. Nothing here or there reads a file's name, an argument
or what was written.

A count is one dirtying, of a page or of a folio of several where a filesystem keeps its
pages so, and a page dirtied twice before it is written is written once. So the counts say
each dirtier's share of the whole, and no bytes.

dirtiers-as-root.sh runs it twice, as its unit's only work:

    dirtiers.py names CGROUPS
        print every cgroup's id and name, before the count, so one that ends meanwhile
        still has its name

    dirtiers.py lay CGROUPS BEFORE COUNTS SECONDS
        print the file: the tracer's COUNTS, each cgroup named from BEFORE or from the
        tree as it stands now, over the SECONDS the count ran
"""

from __future__ import annotations

import json
import re
import sys
from datetime import UTC, datetime
from pathlib import Path
from typing import NoReturn

# A count as the tracer prints it when it ends: a cgroup's id, a command's name, its pages.
# The name is whatever its process set, up to the kernel's fifteen bytes of it, a line's end
# among them: a process named `a`, a line's end and `@dirtied[1, x` would else read as a
# line of its own, charging its pages to another cgroup. So a count runs from its opening to
# the furthest `]: N` at a line's end that fifteen characters reach, which is its own: no
# two counts are so near that one name could span both.
COUNTED = re.compile(r"^@dirtied\[(\d+), (.{0,15})\]: (\d+)$", re.MULTILINE | re.DOTALL)
# How many dirtiers the file names, most pages first; the rest are summed.
NAMED = 40
# The file's shape, for whoever reads it.
VERSION = 1

FAILED = 1
ASKED_WRONGLY = 64


def fail(code: int, what: str, why: str) -> NoReturn:
    """End saying what failed and why, in that order."""
    print(f"x {what}\n  {why}", file=sys.stderr)
    sys.exit(code)


def cgroups(root: Path) -> dict[int, str]:
    """Name every cgroup under `root` by its id, which is its folder's inode number.

    One that goes while the tree is walked is passed over: nothing can name it now.
    """
    named: dict[int, str] = {}
    for folder, _, _ in root.walk():
        try:
            inode = folder.stat().st_ino
        except OSError:
            continue
        inside = folder.relative_to(root).as_posix()
        named[inode] = "/" if inside == "." else f"/{inside}"
    return named


def named_before(path: Path) -> dict[int, str]:
    """Read the names `names` printed before the count, each id as the number it is."""
    try:
        held = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError) as why:
        fail(FAILED, "the cgroups named before the count couldn't be read", str(why))
    if not isinstance(held, dict):
        fail(FAILED, "the cgroups named before the count couldn't be read", "it is no object")
    return {
        int(inode): name
        for inode, name in held.items()
        if isinstance(name, str) and inode.isascii() and inode.isdecimal()
    }


def counted(said: str) -> tuple[list[tuple[int, str, int]], int]:
    """Read the tracer's counts, and how many of its lines were in no count."""
    rows: list[tuple[int, str, int]] = []
    between: list[str] = []
    read_to = 0
    for found in COUNTED.finditer(said):
        between.append(said[read_to : found.start()])
        rows.append((int(found[1]), found[2], int(found[3])))
        read_to = found.end()
    between.append(said[read_to:])
    unread = sum(1 for part in between for line in part.splitlines() if line.strip())
    return rows, unread


def laid(rows: list[tuple[int, str, int]], names: dict[int, str]) -> dict[str, object]:
    """Sum the counts by cgroup and command, most pages first, naming the first NAMED.

    A cgroup no walk found, made and gone inside the count, has no name: its commands are
    summed under none, so what short-lived work dirtied is still said by command.
    """
    summed: dict[tuple[str | None, str], int] = {}
    for cgroup, command, pages in rows:
        key = (names.get(cgroup), command)
        summed[key] = summed.get(key, 0) + pages
    most = sorted(summed.items(), key=lambda held: (-held[1], held[0][0] or "", held[0][1]))
    named, rest = most[:NAMED], most[NAMED:]
    return {
        "pages": sum(summed.values()),
        "dirtiers": [
            {"cgroup": cgroup, "command": command, "pages": pages}
            for (cgroup, command), pages in named
        ],
        "rest": {"rows": len(rest), "pages": sum(pages for _, pages in rest)},
    }


def lay(root: Path, before: Path, counts: Path, seconds: str) -> dict[str, object]:
    """Make the file: when the count ended, how long it ran, and who dirtied what."""
    if not seconds.isascii() or not seconds.isdecimal() or int(seconds) == 0:
        fail(ASKED_WRONGLY, "the count's length isn't a whole number of seconds", seconds)
    names = named_before(before) | cgroups(root)
    if not names:
        fail(FAILED, "no cgroup could be named", f"nothing is under {root}")
    try:
        # A command's name is any bytes its process chose, so what isn't text is marked.
        said = counts.read_text(encoding="utf-8", errors="replace")
    except OSError as why:
        fail(FAILED, "the tracer's counts couldn't be read", str(why))
    rows, unread = counted(said)
    # Lines and no count among them is a tracer that printed some other way, not an hour
    # in which nothing was dirtied: a file of no pages would read as that.
    if unread and not rows:
        fail(FAILED, "the tracer's counts didn't read", f"none of its {unread} lines is a count")
    return {
        "v": VERSION,
        "at": datetime.now(UTC).isoformat(timespec="seconds"),
        "seconds": int(seconds),
        **laid(rows, names),
        "unread": unread,
    }


def main(arguments: list[str]) -> int:
    """Name the cgroups, or lay the file, as asked."""
    match arguments:
        case ["names", root]:
            print(json.dumps(cgroups(Path(root)), ensure_ascii=True))
        case ["lay", root, before, counts, seconds]:
            held = lay(Path(root), Path(before), Path(counts), seconds)
            print(json.dumps(held, ensure_ascii=True))
        case _:
            fail(
                ASKED_WRONGLY,
                "asked wrongly",
                "it takes `names CGROUPS` or `lay CGROUPS BEFORE COUNTS SECONDS`",
            )
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
