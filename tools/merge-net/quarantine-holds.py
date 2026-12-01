"""Say what's wrong with the net's quarantine list, kept as a file for each test.

Run as `quarantine-holds.py <folder> <file>` over the list's folder and the one
file it was. It names, a line each, every file of the folder but its README.md
that isn't named for a test, `<test>.json`, or doesn't hold that test's entries
alone, and at least one, since every reader refuses the whole list over one
such file (merge-net's src/quarantine.rs). It names the one file too where it
still holds an entry while the folder holds a test's file, since readers then
read the folder alone and hold none of the one file's entries. It exits 1
where it names anything. It reads the files as text, where an evaluation
reading them as JSON would stop at the first that doesn't parse, naming none.
"""

import json
import re
import sys
from pathlib import Path

# A test's name as a file carries it: ASCII letters, digits, dots, dashes and
# underscores, not starting with a dot, so no name a shell or a reader would
# split, quote or hide can be one.
NAMED = re.compile(r"[A-Za-z0-9][A-Za-z0-9._-]*\.json")


def read(path: Path) -> tuple[object, str | None]:
    """Give what a file holds as JSON, or why it doesn't read as JSON."""
    try:
        return json.loads(path.read_text(encoding="utf-8")), None
    except json.JSONDecodeError as error:
        return None, f"doesn't parse as JSON, at line {error.lineno} column {error.colno}"
    except UnicodeDecodeError:
        return None, "isn't UTF-8 text"
    except OSError:
        return None, "doesn't read as a file"


def wrong_with(path: Path) -> list[str]:
    """Say what's wrong with one file of the folder, nothing where it holds its test's entries."""
    name = path.name
    if not NAMED.fullmatch(name):
        return [f"{name} isn't named for a test, <test>.json"]
    test = name.removesuffix(".json")
    entries, why = read(path)
    if why is not None:
        return [f"{name} {why}"]
    if not isinstance(entries, list):
        return [f"{name} isn't a list"]
    if not entries:
        return [f"{name} holds no entry: a test taken off has no file"]
    tests = [entry.get("test") if isinstance(entry, dict) else None for entry in entries]
    others = [held for held in tests if held != test]
    return [f"{name} holds an entry for {json.dumps(held)}, not {test}" for held in others]


def wrong(folder: Path, file: Path) -> list[str]:
    """Say what's wrong with the folder's files, and with the one file kept beside them."""
    files = sorted(path for path in folder.iterdir() if path.name != "README.md")
    said = [line for path in files for line in wrong_with(path)]
    tested = any(NAMED.fullmatch(path.name) for path in files)
    if tested and file.exists() and read(file) != ([], None):
        # Every entry moves into the folder in the one commit, so none is held by no reader.
        said.append(
            "quarantine.json still holds entries beside the folder's, so no reader holds them"
        )
    return said


def main(arguments: list[str]) -> int:
    """Say what's wrong with the list the arguments name, giving 1 where anything is."""
    folder, file = arguments
    said = wrong(Path(folder), Path(file))
    for line in said:
        print(line)
    return 1 if said else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
