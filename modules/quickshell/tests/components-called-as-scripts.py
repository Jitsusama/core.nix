"""Refuse a call on a component's name where the file doesn't import a script by that name.

modules/quickshell/checks/shell.nix runs this over the shell as it's installed. A component and
the script holding its logic share a name, as StartsLeft.qml and StartsLeft.js do, and the
component's own file imports the script by it. A file that makes the component can't, since the
name is the component's there, so `StartsLeft.forgets(one)` in it calls nothing: it throws as it
runs, and only then. qmllint passes it, as the name is a type it knows, and Qt's engine cases
run the scripts alone, so For You's Start Again did nothing at his Return until a VM test pressed
it (2026-12-18). A singleton is called by its name and is left alone, as is a value read with no
call, as an enum's is.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

# A call by a capitalised name that nothing is read off before: `Name.does(`.
CALL = re.compile(r"(?<![\w.])([A-Z]\w*)\.([a-z]\w*)\(")
# The name a file imports something by: `import "Name.js" as Name`.
IMPORTED = re.compile(r"^\s*import\s.*\sas\s+(\w+)\s*$", re.MULTILINE)
# What starts a comment, to the end of its line.
COMMENT = re.compile(r"(^|\s)//.*$")


def components(files: list[Path]) -> set[str]:
    """Name each component among the files, leaving out the singletons."""
    return {file.stem for file in files if "pragma Singleton" not in file.read_text()}


def failures(folder: Path) -> list[str]:
    """Say each call on a component's name in a file that imports nothing by it."""
    files = sorted(folder.rglob("*.qml"))
    made = components(files)
    said = []
    for file in files:
        text = file.read_text()
        imported = set(IMPORTED.findall(text))
        for number, line in enumerate(text.splitlines(), start=1):
            for name, does in CALL.findall(COMMENT.sub("", line)):
                if name in made and name not in imported:
                    said.append(
                        f"{file.relative_to(folder)}:{number} calls {name}.{does}, but {name} "
                        f"is a component there, not a script it imports; call it from "
                        f"{name}.qml, or import the script by another name"
                    )
    return said


def main() -> int:
    """Check the folder given, and say every such call."""
    said = failures(Path(sys.argv[1]))
    for one in said:
        print(one, file=sys.stderr)
    return 1 if said else 0


if __name__ == "__main__":
    sys.exit(main())
