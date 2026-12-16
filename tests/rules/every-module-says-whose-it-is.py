"""Check that every module of a machine repository says whose it is, or waits.

    every-module-says-whose-it-is TREE SETTINGS

A machine repository holds only what is its owner's: a module any machine
could use belongs in core.nix, where every machine takes it. So each module
there says in its opening what of its owner's it holds, by one of the names
the repository gives for its owner's things, and one whose opening names none
is taken for a module any machine could use. TREE is the repository's tree.
SETTINGS is a JSON file of:

    under    the folders whose folders are each a module, from the tree's top
    names    what the owner's things are called, each a regular expression
    whose    the owner, as a failure says it
    openings the files of a module whose opening is read, by name
    waiting  the modules that wait, each with the points it waits on

A module is a folder: a file lying among them is none, and isn't judged. Its
opening is the comment each of its `openings` begins with, or for one ending
`.md` its front matter, where that closes, else its title and first
paragraph. With no name given, or one that matches no words at all, every
opening would say whose it is, so the rule fails before judging any, as it
does given a name that is no regular expression, saying which. The
points a module may wait on are `says`, for one whose opening names nothing
of its owner's, and `holds`, for one a reader found to hold what any machine
could use whatever its opening names, which no check can see: it waits until
it has moved to core.nix or been split. A module that waits on `says` and
says whose it is, or that waits and is gone, fails until it's taken off, so
the list only shrinks. Every failure is printed before the check exits 1.
"""

import json
import re
import sys
from dataclasses import dataclass
from pathlib import Path

POINTS = ("holds", "says")

# What opens a comment that runs to its line's end, and a block's two ends.
LINE = ("#", "//", "--")
BLOCKS = (("/*", "*/"), ('"""', '"""'), ("'''", "'''"))


@dataclass
class Settings:
    """What a repository gives the rule, as SETTINGS holds it."""

    under: list[str]
    names: list[str]
    whose: str
    openings: list[str]
    waiting: dict[str, list[str]]


def comment_opening(text: str) -> str:
    """Give the words of the comment a code file begins with.

    A shebang, blank lines and QML's pragmas may come before it. It ends at
    the first line of code, so a second comment below a blank line is still
    the opening, as a note on what the file takes often follows its header.
    """
    words: list[str] = []
    closes = ""
    for number, raw in enumerate(text.splitlines()):
        line = raw.strip()
        if number == 0 and line.startswith("#!"):
            continue
        if closes:
            before, ended, _ = line.partition(closes)
            words.append(before.lstrip("*"))
            closes = "" if ended else closes
            continue
        block = next((ends for ends in BLOCKS if line.startswith(ends[0])), None)
        if block:
            before, ended, _ = line[len(block[0]) :].partition(block[1])
            words.append(before.lstrip("*"))
            closes = "" if ended else block[1]
        elif line.startswith(LINE):
            words.append(line.lstrip("#/-!"))
        elif line and not line.startswith("pragma "):
            break
    return " ".join(" ".join(words).split())


def note_opening(text: str) -> str:
    """Give the words a note begins with: its front matter, else its title and first paragraph.

    Front matter that never closes is none, or a note opening with a rule
    would have its every word read as its opening.
    """
    lines = text.splitlines()
    closes = (at for at, line in enumerate(lines[1:], 1) if line.strip() == "---")
    closed = next(closes, None) if lines and lines[0].strip() == "---" else None
    if closed is not None:
        return " ".join(" ".join(lines[1:closed]).split())
    words: list[str] = []
    in_paragraph = False
    for line in lines:
        if line.startswith("#") or not line.strip():
            if in_paragraph:
                break
            words.append(line.lstrip("# "))
        else:
            in_paragraph = True
            words.append(line)
    return " ".join(" ".join(words).split())


def openings_of(module: Path, names: list[str]) -> dict[str, str]:
    """Give each of a module's openings that's there, by its file's name."""
    found: dict[str, str] = {}
    for name in names:
        path = module / name
        if path.is_file():
            text = path.read_text(errors="replace")
            found[name] = note_opening(text) if name.endswith(".md") else comment_opening(text)
    return found


def modules_of(tree: Path, under: list[str]) -> tuple[list[str], list[str]]:
    """Give every module under the folders named, and each such folder that isn't there."""
    modules: list[str] = []
    missing: list[str] = []
    for folder in under:
        if not (tree / folder).is_dir():
            missing.append(folder)
            continue
        modules.extend(
            entry.relative_to(tree).as_posix()
            for entry in sorted((tree / folder).iterdir())
            if entry.is_dir() and entry.name != ".git"
        )
    return modules, missing


def judge(tree: Path, settings: Settings) -> tuple[list[str], str]:
    """Give each failure, and a line counting the modules that wait and that say."""
    whose, waiting = settings.whose, settings.waiting
    unread = []
    for name in settings.names:
        try:
            re.compile(name)
        except re.error as wrong:
            unread.append(
                f"the name {name} given for {whose}'s things is no regular expression "
                f"({wrong}): mend it where the check is given its names."
            )
    if unread:
        return unread, "No module was judged."
    named = re.compile("|".join(f"(?:{name})" for name in settings.names))
    if named.search(""):
        idle = (
            f"the names given for {whose}'s things match an opening that says nothing, so "
            "every module would pass: give at least one, and none that matches no words."
        )
        return [idle], "No module was judged."
    modules, missing = modules_of(tree, settings.under)
    said = [f"{folder} is named as a folder of modules, but isn't one." for folder in missing]
    said.extend(
        f"{module} waits on {point}, which is no point: a module waits on {' or '.join(POINTS)}."
        for module, points in sorted(waiting.items())
        for point in points
        if point not in POINTS
    )
    said.extend(
        f"{module} waits but is gone: take it off the waiting list."
        for module in sorted(set(waiting) - set(modules))
    )
    silent = 0
    for module in modules:
        openings = openings_of(tree / module, settings.openings)
        says = any(named.search(words) for words in openings.values())
        waits_to_say = "says" in waiting.get(module, [])
        silent += not says
        if says and waits_to_say:
            said.append(
                f"{module} waits to say whose it is, but its opening names something of "
                f"{whose}'s: take says off its entry on the waiting list."
            )
        elif not says and not waits_to_say:
            lacks = f"none of {', '.join(settings.openings)}, which it lacks"
            read = ", ".join(openings) or lacks
            said.append(
                f"{module} names nothing of {whose}'s in its opening ({read}): a module any "
                "machine could use belongs in core.nix, so put it there, asking whoever "
                f"holds its like there as a need; one that holds something of {whose}'s says "
                "what, in the comment its file opens with."
            )
    counted = (
        f"{len(set(waiting) & set(modules))} of {len(modules)} modules wait, {silent} of them "
        f"naming nothing of {whose}'s."
    )
    return said, counted


def main() -> None:
    """Say each module that names nothing of its owner's, and each that waits for nothing."""
    try:
        tree, given = (Path(arg) for arg in sys.argv[1:])
    except ValueError:
        sys.exit("usage: every-module-says-whose-it-is TREE SETTINGS")
    said, counted = judge(tree, Settings(**json.loads(given.read_text())))
    for line in said:
        print(line, file=sys.stderr)
    print(counted)
    sys.exit(1 if said else 0)


if __name__ == "__main__":
    main()
