"""Lays a file in the sites' folder for the home's builder, and says one that won't go.

The sites' folder is the sessions' to write, so what stands there in the way
of a file of the home's own is theirs, and no fault of the machine's. A file
is written as a copy beside it, under a name of the build's own, and moved
over it (write); one of the home's own that can't be written, or taken away,
is said in one line and passed over (lay); and a page's strip is put in place
in its file, or why it can't be is said (restrip). home.py, beside this, lays
every file of the home's own by these, and each page's strip.
"""

import os
import re
import sys
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from pathlib import Path

# What the build ends by where what sessions write, the record or the sites'
# folder, is why the home isn't whole: the one failure a switch goes on past,
# since nothing of the machine's is wrong. It is the code sysexits keeps for
# a person's data, never a system's file.
RECORD = os.EX_DATAERR
# The two marks a page's strip sits between, which only that much of it is written by.
OPEN, CLOSE = "<!-- sites strip: home.py writes this -->", "<!-- /sites strip -->"


def stripped(text: str, block: str) -> str | None:
    """Put a page's strip in place, replacing the old one or putting a new one first.

    A page with no strip yet, no skip link and no <body> on a line of its own
    has nowhere for one to go, and gets None.
    """
    if OPEN in text:
        old = re.escape(OPEN) + ".*?" + re.escape(CLOSE)
        return re.sub(old, lambda _: block, text, flags=re.DOTALL)
    # After the skip link, so it stays the first thing a Tab reaches.
    skip = re.search(r"<a class=\"skip\"[^\n]*\n", text)
    body = text.find("<body>\n")
    if not skip and body < 0:
        return None
    at = skip.end() if skip else body + len("<body>\n")
    return text[:at] + "\n" + block + "\n" + text[at:]


def restrip(path: Path, block: str) -> str | None:
    """Write a page's strip into its file where the page is there, or say why it can't be."""
    try:
        if not path.exists():
            return None
        fresh = stripped(path.read_text(encoding="utf-8"), block)
        if fresh is None:
            return "it has no skip link and no <body> on a line of its own for one to follow"
        write(path, fresh)
    except UnicodeDecodeError:
        return "it isn't UTF-8"
    except OSError as error:
        return f"it can't be read or written ({error.strerror or error})"
    return None


def write(path: Path, text: str) -> None:
    """Write a file only when it changes, so a run with nothing new touches nothing.

    It writes a copy beside the file and renames it over, so the server never
    sends a page half written. The copy's name is this build's own, since the
    path unit can start a build beside a switch's, and two writing under one
    name take each other's copy away. What stands there is compared as bytes,
    so a file that is no UTF-8 is written over rather than read.
    """
    if not path.exists() or path.read_bytes() != text.encode():
        fresh = path.with_name(f".{path.name}.{os.getpid()}.new")
        fresh.write_text(text, encoding="utf-8")
        fresh.replace(path)


def lay(path: Path, text: str | None) -> bool:
    """Write a file of the home's own, or take it away where there is no text, and say if it did.

    The sites' folder is the sessions' to write, so what stands there in a
    file's way, a folder of its name among them, is no fault of the machine's:
    it is said in one line and passed over, for the build to end by RECORD
    with the rest of the home written.
    """
    try:
        if text is None:
            path.unlink(missing_ok=True)
        else:
            write(path, text)
    except OSError as error:
        done, why = "taken away" if text is None else "written", error.strerror or error
        folder = "in the sites' folder"
        print(f"home: {path.name} {folder} can't be {done} ({why}): passed over", file=sys.stderr)
        return False
    return True
