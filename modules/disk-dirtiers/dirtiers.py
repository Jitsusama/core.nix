"""Name who dirtied the pages the disk later writes, by cgroup and command name.

The block layer charges a write to whoever submits it, and a filesystem that compresses or
checksums submits from its own workers, so most of a disk's writes can be charged to no
slice. A page is dirtied by the task that wrote to it, though, and the kernel says each as
it happens: dirtied.bt counts those by the task's cgroup id and its command's name, for a
few minutes, as root. This turns its counts into the one file an account reads: pages by
cgroup and command name, most first. Nothing here or there reads a file's name, an argument
or what was written: of a file synced, the index's count keeps the number of its folder.

A count is one dirtying, of a page or of a folio of several where a filesystem keeps its
pages so, and a page dirtied twice before it is written is written once. So the counts say
each dirtier's share of the whole, and no bytes.

No task's write dirties a block of a filesystem's index, though, and on Btrfs, which copies
each block of it before changing it, that is most of what the disk is sent. So index.bt
counts beside it who made each block be copied, and where its counts are given the file
says those too, under `index`: blocks copied by tree, cgroup and command, the same blocks
summed by tree alone and by maker alone (the list of every way the three met left a fifth
of a laptop's copies among rows too small to name), blocks copied again before their
commit ended, data extents landed, syncs asked, the same syncs by the folder the file was
in (its tree and the folder's number there, which whoever may read the folder turns into
its path: one daemon syncs many kinds of file), and the tree blocks sent down by device,
by sender, by whether the root cgroup was charged and by whether the write was a synced
one, a commit's or a sync's, or the flusher's ahead of the commit.

dirtiers-as-root.sh runs it twice, as its unit's only work:

    dirtiers.py names CGROUPS
        print every cgroup's id and name, before the count, so one that ends meanwhile
        still has its name

    dirtiers.py lay CGROUPS BEFORE COUNTS SECONDS [INDEX]
        print the file: the tracer's COUNTS, each cgroup named from BEFORE or from the
        tree as it stands now, over the SECONDS the count ran, and with them the index's
        tracer's counts where INDEX is given
"""

from __future__ import annotations

import json
import re
import sys
from collections import Counter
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
# The index's counts as its tracer prints them, one line a count, each its own shape: only a
# command's name, always last among what a count is of, is anything but a number or a yes
# or no, and it is read as a dirtier's is, to the furthest end fifteen characters reach.
INDEXED = re.compile(
    r"^@copied\[(\d+), (true|false), (\d+), (.{0,15})\]: (\d+)$"
    r"|^@landed\[(\d+), (true|false), (\d+)\]: (\d+)$"
    r"|^@again\[(\d+), (true|false)\]: (\d+)$"
    r"|^@extents\[(\d+)\]: (\d+)$"
    r"|^@syncs\[(\d+), (.{0,15})\]: (\d+)$"
    r"|^@synced\[(\d+), (\d+), (\d+), (.{0,15})\]: (\d+)$"
    r"|^@sent\[(\d+), (true|false), (true|false), (.{0,15})\]: (\d+)$"
    r"|^@commits: (\d+)$",
    re.MULTILINE | re.DOTALL,
)
# The trees Btrfs keeps one of, by the id it gives each, and those it numbers down from
# the largest id there is. Any other id from the first subvolume's up is a subvolume's own.
TREES = {
    1: "root",
    2: "extent",
    3: "chunk",
    4: "device",
    7: "checksum",
    9: "uuid",
    10: "free-space",
    11: "block-group",
    2**64 - 6: "log",
    2**64 - 8: "relocation",
    2**64 - 9: "data-relocation",
}
TOP_SUBVOLUME = 5
FIRST_SUBVOLUME = 256
LAST_SUBVOLUME = 2**64 - 256
# How a kernel worker's command opens. Each worker is named for its pool and number, which
# say nothing of whose work it does, so they are counted as the one kind of sender they are.
WORKER = "kworker/"
# How many bits of a device's number are the lesser half, as the kernel packs the two.
MINOR_BITS = 20
# How many dirtiers the file names, most pages first; the rest are summed. Each of the
# index's lists names as many, but for the syncs by folder.
NAMED = 40
# How many folders the syncs by folder name. A folder is named only to be looked up by its
# number, and a writer's syncs fall a few to a folder over many: on a laptop forty rows
# named 359 of a count's 599 syncs and left the other 240 in 161 rows, no folder known.
FOLDERS_NAMED = 250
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


def counts_in(said: str, shape: re.Pattern[str]) -> tuple[list[re.Match[str]], int]:
    """Find each count of `shape` a tracer printed, and how many lines were in no count."""
    found: list[re.Match[str]] = []
    between: list[str] = []
    read_to = 0
    for one in shape.finditer(said):
        between.append(said[read_to : one.start()])
        found.append(one)
        read_to = one.end()
    between.append(said[read_to:])
    unread = sum(1 for part in between for line in part.splitlines() if line.strip())
    return found, unread


def counted(said: str) -> tuple[list[tuple[int, str, int]], int]:
    """Read the tracer's counts, and how many of its lines were in no count."""
    found, unread = counts_in(said, COUNTED)
    return [(int(one[1]), one[2], int(one[3])) for one in found], unread


def tree(of: int) -> str:
    """Name a tree by its id: what Btrfs keeps one of by its name, a subvolume by its id."""
    if of == TOP_SUBVOLUME or FIRST_SUBVOLUME <= of <= LAST_SUBVOLUME:
        return f"subvolume {of}"
    return TREES.get(of, str(of))


def sender(command: str) -> str:
    """Name a command, every kernel worker as the one kind it is."""
    return WORKER.removesuffix("/") if command.startswith(WORKER) else command


def most_first(
    summed: Counter[tuple[object, ...]], of: tuple[str, ...], unit: str, rows: int = NAMED
) -> object:
    """Say one of the index's counts: its sum, its first `rows` most first, the rest summed.

    Each row names what it is a count `of`, in that order, and its count under `unit`.
    """
    most = sorted(summed.items(), key=lambda held: (-held[1], [str(part) for part in held[0]]))
    named, rest = most[:rows], most[rows:]
    return {
        unit: sum(summed.values()),
        "most": [{**dict(zip(of, key, strict=True)), unit: count} for key, count in named],
        "rest": {"rows": len(rest), unit: sum(count for _, count in rest)},
    }


def indexed(said: str, names: dict[int, str]) -> dict[str, object]:
    """Read the index's tracer's counts into what the file says of them.

    A block copied as a file's written data lands is its file's cgroup's and no command's:
    a kernel worker did it. A cgroup no walk found has no name, as among the dirtiers.
    """
    copied: Counter[tuple[object, ...]] = Counter()
    again: Counter[tuple[object, ...]] = Counter()
    extents: Counter[tuple[object, ...]] = Counter()
    syncs: Counter[tuple[object, ...]] = Counter()
    folders: Counter[tuple[object, ...]] = Counter()
    sent: Counter[tuple[object, ...]] = Counter()
    commits = 0
    found, unread = counts_in(said, INDEXED)
    for one in found:
        kind = one[0][1:].partition("[")[0].partition(":")[0]
        *what, count = [part for part in one.groups() if part is not None]
        match kind, what:
            case "copied", [of, node, cgroup, command]:
                key = (tree(int(of)), node == "true", names.get(int(cgroup)), sender(command))
                copied[key] += int(count)
            case "landed", [of, node, cgroup]:
                copied[tree(int(of)), node == "true", names.get(int(cgroup)), None] += int(count)
            case "again", [of, node]:
                again[tree(int(of)), node == "true"] += int(count)
            case "extents", [cgroup]:
                extents[names.get(int(cgroup)),] += int(count)
            case "syncs", [cgroup, command]:
                syncs[names.get(int(cgroup)), command] += int(count)
            case "synced", [of, folder, cgroup, command]:
                key = (tree(int(of)), int(folder), names.get(int(cgroup)), command)
                folders[key] += int(count)
            case "sent", [device, root, synced, command]:
                number = int(device)
                where = f"{number >> MINOR_BITS}:{number & ((1 << MINOR_BITS) - 1)}"
                sent[where, root == "true", synced == "true", sender(command)] += int(count)
            case _:
                # What is left of the shapes: the commits ended, a count of nothing else.
                commits += int(count)
    trees: Counter[tuple[object, ...]] = Counter()
    makers: Counter[tuple[object, ...]] = Counter()
    for (of, _, cgroup, command), blocks in copied.items():
        trees[of,] += blocks
        makers[cgroup, command] += blocks
    return {
        "commits": commits,
        "copied": most_first(copied, ("tree", "node", "cgroup", "command"), "blocks"),
        "trees": most_first(trees, ("tree",), "blocks"),
        "makers": most_first(makers, ("cgroup", "command"), "blocks"),
        "again": most_first(again, ("tree", "node"), "blocks"),
        "extents": most_first(extents, ("cgroup",), "extents"),
        "syncs": most_first(syncs, ("cgroup", "command"), "syncs"),
        "folders": most_first(
            folders, ("tree", "folder", "cgroup", "command"), "syncs", FOLDERS_NAMED
        ),
        "sent": most_first(sent, ("device", "root", "synced", "command"), "blocks"),
        "unread": unread,
    }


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


def lay(
    root: Path, before: Path, counts: Path, seconds: str, index: Path | None
) -> dict[str, object]:
    """Make the file: when the count ended, how long it ran, and who dirtied what.

    Where the index's tracer's counts are given, who made the index be rewritten too.
    """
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
    beside: dict[str, object] = {}
    if index is not None:
        try:
            beside["index"] = indexed(index.read_text(encoding="utf-8", errors="replace"), names)
        except OSError as why:
            fail(FAILED, "the index's tracer's counts couldn't be read", str(why))
    return {
        "v": VERSION,
        "at": datetime.now(UTC).isoformat(timespec="seconds"),
        "seconds": int(seconds),
        **laid(rows, names),
        "unread": unread,
        **beside,
    }


def main(arguments: list[str]) -> int:
    """Name the cgroups, or lay the file, as asked."""
    match arguments:
        case ["names", root]:
            print(json.dumps(cgroups(Path(root)), ensure_ascii=True))
        case ["lay", root, before, counts, seconds, *index] if len(index) <= 1:
            beside = Path(index[0]) if index else None
            held = lay(Path(root), Path(before), Path(counts), seconds, beside)
            print(json.dumps(held, ensure_ascii=True))
        case _:
            fail(
                ASKED_WRONGLY,
                "asked wrongly",
                "it takes `names CGROUPS` or `lay CGROUPS BEFORE COUNTS SECONDS [INDEX]`",
            )
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
