"""Say the guard's lists of marks as the bar's cases read them.

The disk guard's notices say a writer's name between quotation marks
(modules/disk-guard/src/notices.rs), by three lists it keeps: the marks
that read as the one closing a quotation (`closes_a_quotation`), the
accents drawn upon the character before them (`sits_upon`) and the
spaces narrower than a letter (`parts_no_marks`). The bar's disk piece
says a frozen writer's name the same way by lists of its own
(pieces/DiskWords.js), since it is no part of the guard. This reads the
guard's three out of its source and writes them as a library the piece's
cases import (tests/disk-words.qml), which hold the piece to each
character of them, so the two can't come apart with nothing failing.

It fails, saying which, where a list isn't found or reads as empty, so a
guard that words its lists another way fails the check and passes
nothing by.

Usage: guard-marks.py NOTICES.RS GUARD-MARKS.JS
"""

import re
import sys
from pathlib import Path

# A character as Rust writes one, by its number, escaped or as itself.
ONE = r"'(?:\\u\{([0-9a-f]+)\}|\\(.)|([^\\]))'"

# A character, or a range of them by its first and its last.
SPAN = re.compile(ONE + r"(?:\s*\.\.=\s*" + ONE + r")?")

# The characters a function's `matches!` lists.
LISTED = re.compile(r"matches!\(\s*c,(.*?)\)", re.DOTALL)

# A character a function leaves out of what it lists.
LEFT_OUT = re.compile(r"c != " + ONE)


def code(number: str, escaped: str, plain: str) -> int:
    """Give the number of a character Rust wrote one of three ways."""
    return int(number, 16) if number else ord(escaped or plain)


def listed(source: str, name: str) -> list[tuple[int, int]]:
    """Read the ranges the guard's function `name` lists, less what it leaves out."""
    begins = source.find(f"\nfn {name}(c: char) -> bool {{\n")
    ends = source.find("\n}\n", begins)
    found = LISTED.search(source[begins:ends]) if begins >= 0 and ends >= 0 else None
    if found is None:
        missing = f"the guard's {name} lists nothing this reads: is it still a matches!?"
        raise SystemExit(missing)
    spans = [
        (code(*span[:3]), code(*span[3:]) if any(span[3:]) else code(*span[:3]))
        for span in SPAN.findall(found.group(1))
    ]
    out = {code(*one) for one in LEFT_OUT.findall(source[begins:ends])}
    codes = sorted({at for first, last in spans for at in range(first, last + 1)} - out)
    if not codes:
        empty = f"the guard's {name} lists no character"
        raise SystemExit(empty)
    ranges: list[tuple[int, int]] = []
    for at in codes:
        if ranges and ranges[-1][1] == at - 1:
            ranges[-1] = (ranges[-1][0], at)
        else:
            ranges.append((at, at))
    return ranges


def said(name: str, ranges: list[tuple[int, int]]) -> str:
    """Write a function of the library, `name`, that answers `ranges`."""
    pairs = ", ".join(f"[{first:#x}, {last:#x}]" for first, last in ranges)
    return f"function {name}() {{\n    return [{pairs}];\n}}\n"


def main() -> None:
    """Write the guard's three lists as a library."""
    source = Path(sys.argv[1]).read_text(encoding="utf-8")
    Path(sys.argv[2]).write_text(
        ".pragma library\n"
        + said("closes", listed(source, "closes_a_quotation"))
        + said("upon", listed(source, "sits_upon"))
        + said("narrow", listed(source, "parts_no_marks")),
        encoding="utf-8",
    )


if __name__ == "__main__":
    main()
