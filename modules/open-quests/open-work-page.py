"""Lay the record of open work that another machine sends back as a page of this machine's.

The record of open work is kept on another machine, from the list open-quests writes it. That
machine sends the record back as plain text, `open-work.txt`, into a folder it has a hand in.
This lays that text as one page, so the person opens the record where the pages of this machine
are, and it follows the record with no hand.

    open-work-page lay --from FILE --into FOLDER

The text is whatever that machine wrote, so the page is made here and never taken from there:
every character is escaped, the page holds no script and may load nothing, and the characters
that show as nothing or turn a line about are left out. A page of this machine's can read what
its sites read, so a page written elsewhere would be a way in; text shown as text is not.

It writes `index.html` in the folder, whole or not at all, and only where what it would write
differs from what stands, so a page nobody changed is sent to a browser once. The page says
when the record it shows came to this machine, since one that stopped coming still reads as true.
The record is not followed through a link, is read only as a plain file, and one larger than a
record is turned away with the last page standing.
"""

import argparse
import contextlib
import datetime as dt
import html
import os
import pathlib
import stat
import sys
import unicodedata

# The record is a few tens of kilobytes; a file past this is no record, and is not laid.
MOST_READ = 1024 * 1024
PAGE = "index.html"
# Whitespace a page shows as written; every other control and format character is left out.
SHOWN = {"\n", "\t"}
HIDDEN = {"Cc", "Cf", "Zl", "Zp"}
# The page loads nothing and runs nothing, whatever it holds: its one sheet is its own.
HEAD = """<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta http-equiv="Content-Security-Policy"
  content="default-src 'none'; style-src 'unsafe-inline'">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="referrer" content="no-referrer">
<title>Open work</title>
<style>
:root { color-scheme: light dark; }
body { margin: 2rem auto; max-width: 104ch; padding: 0 1rem; }
body { font: 0.9rem/1.5 ui-monospace, monospace; }
pre { margin: 0; white-space: pre-wrap; overflow-wrap: anywhere; font: inherit; }
p { margin: 0 0 1.5rem; opacity: 0.75; }
</style>
</head>
<body>
"""
FOOT = "</body>\n</html>\n"


class UnlaidError(Exception):
    """Why no page is laid, in words for whoever reads the unit's log."""


NO_PLAIN_FILE = "it is no plain file"
TOO_LARGE = "it is larger than a record of open work is"


def record(path: pathlib.Path) -> tuple[str, float]:
    """Read the record as a plain file through no link, and say when it was written."""
    try:
        opened = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    except OSError as why:
        raise UnlaidError(why.strerror or str(why)) from why
    with os.fdopen(opened, "rb") as file:
        about = os.fstat(file.fileno())
        if not stat.S_ISREG(about.st_mode):
            raise UnlaidError(NO_PLAIN_FILE)
        if about.st_size > MOST_READ:
            raise UnlaidError(TOO_LARGE)
        holds = file.read(MOST_READ + 1)
    if len(holds) > MOST_READ:
        raise UnlaidError(TOO_LARGE)
    return holds.decode("utf-8", errors="replace"), about.st_mtime


def plain(words: str) -> str:
    """Give words without the characters that show as nothing or turn a line about."""
    return "".join(
        letter for letter in words if letter in SHOWN or unicodedata.category(letter) not in HIDDEN
    )


def page(words: str, written: float) -> bytes:
    """Give the page that shows words as text, and says when they were written."""
    when = dt.datetime.fromtimestamp(written, tz=dt.UTC).astimezone()
    came = html.escape(when.strftime("%a %-d %b %H:%M %Z"))
    told = f"<p>The record below is kept on another machine, and came to this one {came}.</p>\n"
    shown = f"<pre>{html.escape(plain(words), quote=True)}</pre>\n"
    return (HEAD + told + shown + FOOT).encode()


def lay(path: pathlib.Path, holds: bytes) -> bool:
    """Write a file whole or not at all, through no link, and say whether it changed."""
    with contextlib.suppress(OSError):
        about = os.lstat(path)
        if stat.S_ISREG(about.st_mode) and path.read_bytes() == holds:
            return False
    new = path.with_name(f".{path.name}.{os.getpid()}.new")
    with contextlib.suppress(FileNotFoundError):
        new.unlink()
    opened = os.open(new, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW, 0o644)
    try:
        with os.fdopen(opened, "wb") as file:
            file.write(holds)
        new.replace(path)
    except BaseException:
        # A write that failed leaves no half of itself beside the page.
        with contextlib.suppress(OSError):
            new.unlink()
        raise
    return True


def main() -> int:
    """Run the one thing it does, and say what it laid."""
    asked = argparse.ArgumentParser(
        prog="open-work-page", description=(__doc__ or "").split("\n", maxsplit=1)[0]
    )
    does = asked.add_subparsers(dest="does", required=True)
    lays = does.add_parser("lay", help="lay the record as a page, where it changed")
    lays.add_argument(
        "--from",
        dest="record",
        type=pathlib.Path,
        required=True,
        help="the record of open work, as plain text",
    )
    lays.add_argument(
        "--into", type=pathlib.Path, required=True, help="the folder the page goes in"
    )
    told = asked.parse_args()
    try:
        words, written = record(told.record)
    except UnlaidError as why:
        print(
            f"open-work-page: no page is laid: {told.record} can't be read: {why}",
            file=sys.stderr,
        )
        return 1
    try:
        changed = lay(told.into / PAGE, page(words, written))
    except OSError as why:
        where = "" if told.into.is_dir() else f" ({told.into} is not there)"
        print(f"open-work-page: the page can't be written: {why}{where}", file=sys.stderr)
        return 1
    lines = words.count("\n")
    print(f"{lines} lines laid as a page" if changed else f"the page stands: {lines} lines")
    return 0


if __name__ == "__main__":
    sys.exit(main())
