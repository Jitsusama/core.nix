"""Check that every folder's rules are short enough to say to a session whole.

    every-rules-file-can-be-said-whole TREE WAITING

A folder's rules, its AGENTS.md, are read by every session that works there,
before it does anything else, so each line added to one is paid for by all of
them, every time. The harness hands a session the rules of a tree it takes
whole up to 16 KB, and past that tells it they are "too long to say here"
(harness/lib/internal/session/repo-rules.ts, RULES_INLINE_LIMIT). Rules grow a
correction at a time and nothing takes one out, so this reads TREE for each
file a session takes rules from, by the names the harness takes them from, and
fails on one past that limit. It counts bytes where the harness counts
characters, so a file this passes is never one the harness finds too long.

What a session must hold to stays in the rules. What explains how the thing
works belongs in the folder's README.md or under docs/, which a session reads
when its work needs them, and a rule whose reason has gone is taken out.

WAITING is JSON naming, for each file past the limit before the rule, its size
in whole kilobytes, rounded up, while it's shortened. A file grown past its
figure fails; one a kilobyte or more under it fails until the figure is
lowered, so a figure only falls, and adding to a waiting file means taking as
much out of it. Every failure is printed before the check exits 1.
"""

import json
import os
import sys
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Iterator

# The names the harness takes a folder's rules from.
NAMES = {"AGENTS.override.md", "AGENTS.md", "AGENTS.MD", "CLAUDE.md", "CLAUDE.MD"}
# The most the harness says whole, in bytes.
MOST = 16 * 1024
KILOBYTE = 1024
# What to do about a file that's too long, said after what is wrong with it.
WAY = (
    "keep what a session must hold to, move what explains how it works to the folder's "
    "README.md or docs/, and take out each rule whose reason has gone."
)


def rules_files(tree: Path) -> Iterator[tuple[str, int]]:
    """Give each rules file of the tree with its size in bytes."""
    for folder, folders, files in os.walk(tree):
        folders[:] = sorted(name for name in folders if name != ".git")
        for name in sorted(NAMES.intersection(files)):
            path = Path(folder) / name
            if path.is_file() and not path.is_symlink():
                yield path.relative_to(tree).as_posix(), path.stat().st_size


def kilobytes(size: int) -> int:
    """Give a size in whole kilobytes, rounded up."""
    return -(-size // KILOBYTE)


def main() -> None:
    """Say each rules file too long to say whole, grown past its figure or shrunk under it."""
    try:
        tree, waiting_file = (Path(arg) for arg in sys.argv[1:])
    except ValueError:
        sys.exit("usage: every-rules-file-can-be-said-whole TREE WAITING")
    waiting: dict[str, int] = json.loads(waiting_file.read_text())
    sizes = dict(rules_files(tree))
    long = {path: kilobytes(size) for path, size in sizes.items() if size > MOST}
    said: list[str] = []
    for path, size in sorted(long.items()):
        if path not in waiting:
            said.append(
                f"{path} is {size} KB, past the {kilobytes(MOST)} KB a session is told whole: {WAY}"
            )
        elif size > waiting[path]:
            said.append(
                f"{path} is {size} KB and waits at {waiting[path]} KB, which only falls: to add "
                f"to it, take as much out. {WAY[0].upper()}{WAY[1:]}"
            )
        elif size < waiting[path]:
            said.append(
                f"{path} waits at {waiting[path]} KB but is {size} KB: lower its figure on the "
                "waiting list to that."
            )
    said.extend(
        f"{path} waits at {figure} KB but "
        + ("can be said whole now" if path in sizes else "is gone")
        + ": take it off the waiting list."
        for path, figure in sorted(waiting.items())
        if path not in long
    )
    for failure in said:
        print(failure, file=sys.stderr)
    files = f"{len(sizes)} rules file{'' if len(sizes) == 1 else 's'}"
    print(f"{files}, {len(long)} too long to say whole, {sum(long.values())} KB between them.")
    sys.exit(1 if said else 0)


if __name__ == "__main__":
    main()
