"""Say the guard's lists of marks, and its cases of them, as the bar's cases read them.

The disk guard's notices say a writer's name between quotation marks
(modules/disk-guard/src/notices.rs), by three lists it keeps: the marks
that read as the one closing a quotation (`closes_a_quotation`), the
accents drawn upon the character before them (`sits_upon`) and the
spaces narrower than a letter (`parts_no_marks`). The bar's disk piece
says a frozen writer's name the same way by lists of its own
(pieces/DiskWords.js), since it is no part of the guard. This reads the
guard's three out of its source, and the names its own cases of a run
of marks hold with what each is said as
(modules/disk-guard/tests/guard/notices_plain.rs), and writes them as a
library the piece's cases import (tests/disk-words.qml), so the two
can't come apart with nothing failing.

It reads each function and the table whole or not at all. A function
worded another way than the three it knows, a character or a string
written a way it doesn't read, or anything beside them that it would
have to pass over fails it, saying what it couldn't read: a mark added
to the guard beside its list is then never left out of what the piece
is held to.

Usage: guard-marks.py NOTICES.RS NOTICES_PLAIN.RS GUARD-MARKS.JS
"""

import re
import sys
from pathlib import Path

# A character as Rust writes one in these lists: by its number, a
# quotation mark or a backslash escaped, or as itself.
ONE = r"'(?:\\u\{([0-9a-fA-F_]+)\}|\\(['\"\\])|([^\\'\n]))'"

# A character, or a range of them by its first and its last.
SPAN = re.compile(ONE + r"(?:\s*\.\.=\s*" + ONE + r")?")

# What a `matches!` over `c` lists, which holds no bracket of its own.
LISTED = r"matches!\(\s*c,\s*([^()]*?),?\s*\)"

# The three ways the guard words a list, each the whole of its function:
# the list alone, the list beside what takes no room, which the piece
# asks by itself, and the list less one character.
ALONE = re.compile(LISTED)
BESIDE_NO_ROOM = re.compile(r"takes_no_room\(c\)\s*\|\|\s*" + LISTED)
LESS_ONE = re.compile(r"let accents = " + LISTED + r";\s*accents && c != (" + ONE + r")")

# A string as Rust writes one in the guard's cases.
STRING = r'"((?:[^"\\\n]|\\u\{[0-9a-fA-F_]+\}|\\["\'\\])*)"'

# A case of the guard's: a name, and what is said between the marks.
CASE = re.compile(r"\(\s*" + STRING + r",\s*" + STRING + r",?\s*\),?")

# One character of a string, escaped or as itself.
WITHIN = re.compile(r"\\u\{([0-9a-fA-F_]+)\}|\\(.)|(.)", re.DOTALL)

# The guard's test of a run of marks, and the table it opens with.
RUNS = "a_writer_s_name_closes_its_quotation_with_no_mark_made_of_two_characters"
TABLE = re.compile(r"for \(name, said\) in \[(.*?)\]\s*\{", re.DOTALL)


class Unread(SystemExit):
    """What of the guard's source wasn't read, said as this fails."""

    def __init__(self, what: str) -> None:
        """Say `what` wasn't read."""
        super().__init__(f"guard-marks.py can't read {what}")


def code(number: str, escaped: str, plain: str) -> int:
    """Give the number of a character Rust wrote one of three ways."""
    return int(number.replace("_", ""), 16) if number else ord(escaped or plain)


def worded(source: str, opening: str, closing: str, what: str) -> str:
    """Give the words from `opening` to `closing`, less the lines that are comments."""
    begins = source.find(opening)
    ends = source.find(closing, begins)
    if begins < 0 or ends < 0:
        gone = f"{what}: it isn't where it was"
        raise Unread(gone)
    body = source[begins + len(opening) : ends]
    return re.sub(r"^\s*//.*$", "", body, flags=re.MULTILINE).strip()


def spans(items: str, name: str) -> set[int]:
    """Read the characters `items` lists, each a character or a range."""
    codes: set[int] = set()
    for item in items.split("|"):
        found = SPAN.fullmatch(item.strip())
        if found is None:
            odd = f"{item.strip()!r} in the guard's {name}"
            raise Unread(odd)
        first = code(*found.groups()[:3])
        last = code(*found.groups()[3:]) if any(found.groups()[3:]) else first
        codes.update(range(first, last + 1))
    return codes


def listed(source: str, name: str, shape: re.Pattern[str]) -> list[tuple[int, int]]:
    """Read the ranges the guard's function `name` lists, worded as `shape`."""
    body = worded(source, f"\nfn {name}(c: char) -> bool {{\n", "\n}\n", f"the guard's {name}")
    found = shape.fullmatch(body)
    if found is None:
        reworded = f"the guard's {name}, which is worded another way than it was: {body!r}"
        raise Unread(reworded)
    out = {code(*found.groups()[2:5])} if shape is LESS_ONE else set()
    codes = sorted(spans(found.group(1), name) - out)
    ranges: list[tuple[int, int]] = []
    for at in codes:
        if ranges and ranges[-1][1] == at - 1:
            ranges[-1] = (ranges[-1][0], at)
        else:
            ranges.append((at, at))
    return ranges


def numbers(string: str) -> list[int]:
    """Give the characters of a Rust string's words, by their numbers."""
    return [code(*one) for one in WITHIN.findall(string)]


def cases(source: str) -> list[tuple[list[int], list[int]]]:
    """Read the names the guard's test of a run holds and what each is said as."""
    test = worded(source, f"\nfn {RUNS}() {{\n", "\n}\n", f"the guard's case {RUNS}")
    table = TABLE.search(test)
    if table is None:
        tableless = f"the table {RUNS} opens with"
        raise Unread(tableless)
    rows = table.group(1).strip()
    left = CASE.sub("", rows).strip()
    if left or not rows:
        odd = f"{left!r} in the table {RUNS} opens with"
        raise Unread(odd)
    return [(numbers(name), numbers(said)) for name, said in CASE.findall(rows)]


def said(name: str, ranges: list[tuple[int, int]]) -> str:
    """Write a function of the library, `name`, that answers `ranges`."""
    pairs = ", ".join(f"[{first:#x}, {last:#x}]" for first, last in ranges)
    return f"function {name}() {{\n    return [{pairs}];\n}}\n"


def told(rows: list[tuple[list[int], list[int]]]) -> str:
    """Write the library's function that answers the guard's cases, by number."""
    pairs = ",\n        ".join(f"[{name}, {said}]" for name, said in rows)
    return f"function cases() {{\n    return [\n        {pairs}\n    ];\n}}\n"


def main() -> None:
    """Write the guard's three lists and its cases as a library."""
    source = Path(sys.argv[1]).read_text(encoding="utf-8")
    tests = Path(sys.argv[2]).read_text(encoding="utf-8")
    Path(sys.argv[3]).write_text(
        ".pragma library\n"
        + said("closes", listed(source, "closes_a_quotation", ALONE))
        + said("upon", listed(source, "sits_upon", LESS_ONE))
        + said("narrow", listed(source, "parts_no_marks", BESIDE_NO_ROOM))
        + told(cases(tests)),
        encoding="utf-8",
    )


if __name__ == "__main__":
    main()
