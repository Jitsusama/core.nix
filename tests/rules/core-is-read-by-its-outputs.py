"""Check that a repository reads core.nix by its outputs, or waits.

    core-is-read-by-its-outputs TREE SETTINGS

A machine repository may rely on the names of core's outputs and never on its
file paths (docs/architecture.md, The Library's Interface): a line of Nix
reading a file inside the input, as `"${core}/modules/calls/package.nix"`
does, breaks when core moves that file, and shows something core gives no
output for. TREE is the repository's tree. SETTINGS is a JSON file of:

    inputs   what the repository's flake calls core, each name it takes it by
    waiting  how many such lines each file held before the rule

A line counts when it follows an input by a path, as `${core}/`, `core +
"/` or `core.outPath` do, the `+` on its own line or the next, the input
bare or through `toString` or its `sourceInfo`; a comment's line doesn't.
A path built another way is unseen, as one through a name the input was
bound to, so `inputs` lists every name core goes by. A file holding more
than it waits with fails, and one holding fewer fails until its count is
lowered, so a count only falls. Every failure is printed before the check
exits 1.
"""

import json
import re
import sys
from pathlib import Path


def reads(inputs: list[str]) -> re.Pattern[str]:
    """Give what finds a path into one of `inputs` in Nix."""
    named = "|".join(re.escape(name) for name in inputs)
    # An input may be reached through a set, as `inputs.core` is, and its
    # source through `sourceInfo`.
    reached = rf"(?<![\w'-])(?:[\w'-]+\.)*(?:{named})(?:\.sourceInfo)?"
    spliced = rf"\$\{{\s*(?:toString\s+)?{reached}(?:\.outPath)?\s*\}}"
    return re.compile(
        rf"{spliced}(?:\"\s*\+\s*\")?/"
        rf"|{reached}(?:\.outPath)?\s*\+\s*\"/"
        rf"|{reached}\.outPath(?![\w'-])"
    )


def lines_reading(text: str, found: re.Pattern[str]) -> list[int]:
    """Give the number of each line of `text`, comments aside, that reads inside an input.

    A read laid over two lines, its `+` on the second, is the first's.
    """
    code = "\n".join("" if line.lstrip().startswith("#") else line for line in text.splitlines())
    return sorted({code.count("\n", 0, match.start()) + 1 for match in found.finditer(code)})


def counted(lines: int) -> str:
    """Say a count of lines."""
    return "1 line" if lines == 1 else f"{lines} lines"


def judge(tree: Path, inputs: list[str], waiting: dict[str, int]) -> tuple[list[str], int]:
    """Give each failure, and how many lines read inside an input."""
    found = reads(inputs)
    holding: dict[str, list[int]] = {}
    for path in sorted(tree.rglob("*.nix")):
        if ".git" in path.relative_to(tree).parts or not path.is_file():
            continue
        lines = lines_reading(path.read_text(errors="replace"), found)
        if lines:
            holding[path.relative_to(tree).as_posix()] = lines
    said: list[str] = []
    for file, lines in holding.items():
        waits = waiting.get(file, 0)
        at = ", ".join(str(line) for line in lines)
        if len(lines) > waits:
            said.append(
                f"{file} reads inside core.nix by a path on {counted(len(lines))} ({at}), "
                f"{len(lines) - waits} more than it waits with: a repository built on core "
                "reads it by its outputs, so ask core for an output giving what the line "
                "reads, as a need to whoever holds that module there, and read that."
            )
        elif len(lines) < waits:
            said.append(
                f"{file} waits with {counted(waits)} reading inside core.nix but holds "
                f"{len(lines)}: lower its count on the waiting list to that."
            )
    said.extend(
        f"{file} waits with {counted(waits)} reading inside core.nix but holds none: "
        "take it off the waiting list."
        for file, waits in sorted(waiting.items())
        if file not in holding
    )
    return said, sum(len(lines) for lines in holding.values())


def main() -> None:
    """Say each file reading inside core past what it waits with, and each waiting for less."""
    try:
        tree, given = (Path(arg) for arg in sys.argv[1:])
    except ValueError:
        sys.exit("usage: core-is-read-by-its-outputs TREE SETTINGS")
    settings = json.loads(given.read_text())
    said, lines = judge(tree, settings["inputs"], settings["waiting"])
    for line in said:
        print(line, file=sys.stderr)
    print(f"{counted(lines)} of Nix read inside core.nix by a path.")
    sys.exit(1 if said else 0)


if __name__ == "__main__":
    main()
