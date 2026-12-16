"""Lay the record of open work that another machine sends back as a page of this machine's.

The record of open work is made from the list open-quests writes: by this machine where it
runs a node (open-work-record.py), and otherwise by another machine, which sends it back. Either
way it is plain text, `open-work.txt`, in a folder another machine has a hand in.
This lays that text as one page, so the person opens the record where the pages of this machine
are, and it follows the record with no hand.

    open-work-page lay --from FILE --into FOLDER --kept FILE --count FILE

The text is whatever that machine wrote, so the page is made here and never taken from there:
every character is escaped, the page holds no script and may load nothing, and control and
format characters, which steer a terminal or turn a line about, are left out with the line and
paragraph separators. A page of this machine's can read what its sites read, so a page written
elsewhere would be a way in; text shown as text is not.

It writes `index.html` in the folder, whole or not at all, and only where what it would write
differs from what stands, so a page nobody changed is sent to a browser once. The page says
when the record it shows came to this machine, and once that is over two hours past it says
no whole record has come since, as one that stopped coming still reads as true.

A record ends with the line `End of the record.`, so one caught half-written, or empty, is
told from a whole one. Such a record, one that is a link or no plain file, one larger than a
record is, and one dated before this program or ahead of this machine's clock are each turned
away. The last whole record is kept, with the time it came, in a file of this program's own:
where the record is turned away or gone the page is laid from that, so it shows what it
showed, says why the one sent since can't be shown, and comes to say that none has come
since. Where none was ever kept, the page says that no record can be shown, and why. Where
one was kept and can't be read, the page says that beside it, and the pass fails.

Each pass also writes the count file, for the launcher's row that opens the page: when the
pass ran, how many items the record's first line counts as open with no live owner, and
whether the record has stopped coming. It gives a count only of the record the page shows
with no word against it: none of one that stopped coming, none where a record sent since
was turned away, and none of a first line that doesn't read as that count, so the row says
a figure only where the page would say the same and no more. Beside it, as `active`, goes how
many of those items the record's second line counts as of quests marked driving or active,
both marks together, for what judges the work that should go on apart from what is benched:
none where the first line gave no count, none of a record that writes no such line, and none
of a part that can't be one of that whole. A second line that is there and gives no part is
said on the pass's own line of output, since the file says the same of it as of a record that
never wrote one. A reader holds the key unread where it is absent too, as a file an older
pass wrote has none, and by the file's time and `stopped` as it holds `items`.
"""

import argparse
import contextlib
import datetime as dt
import errno
import html
import json
import os
import pathlib
import re
import stat
import sys
import time
import unicodedata

# The record is a few tens of kilobytes; a file past this is no record, and is not laid.
MOST_READ = 1024 * 1024
PAGE = "index.html"
# The last line of a whole record, as the machine that keeps it writes one.
ENDS = b"End of the record.\n"
# The record is written each hour or oftener; one this many seconds old has stopped coming.
STOPPED = 2 * 60 * 60
# The record's time is when it was written here, or on the machine that sent it where what
# carries it keeps that. Either way one further ahead of this machine's clock than this came
# at no time it tells, and would never read as stopped.
AHEAD = 10 * 60
# The first second of 2020: no record came before this program was written.
EARLIEST = 1_577_836_800
# A record's first line, as the machine that keeps it writes one: what it counts, and how
# many. The launcher's row says the figure as open with no owner, so a line headed otherwise,
# or one that counts in another shape, gives it none.
# A record written before 17 December 2026 counts quests, and is read the same.
COUNTS = re.compile(
    rb"OPEN WORK WITH NO LIVE OWNER: ([0-9]{1,9}) items? in ([0-9]{1,9}) (?:hyphae?|quests?)"
)
# A record's second line, where the machine that keeps it writes one: how many of the first
# line's items are of hyphae marked apical or vegetative, which an older writer called driving
# or active. A line in any other shape gives none, so an older record, which goes straight to
# a blank line, is counted as it was.
AMONG = re.compile(
    rb"(?:APICAL OR VEGETATIVE|DRIVING OR ACTIVE) AMONG THEM: "
    rb"([0-9]{1,9}) items? in ([0-9]{1,9}) (?:hyphae?|quests?)"
)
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


class GoneError(UnlaidError):
    """No record is there, which is no fault of one."""


class KeptUnreadError(UnlaidError):
    """The record can't be shown, and neither can the last one kept, which is there."""

    def __init__(self, why: UnlaidError, unkept: UnlaidError) -> None:
        """Say both faults in one, and keep what ends the kept one's by what it is."""
        super().__init__(f"{why}, and {KEPT_UNREAD}: {unkept}")
        self.ends = ENDED_BY.get(str(unkept), ENDS_UNREAD)


class UntoldError(Exception):
    """Why the count could not be written for the launcher's row."""

    # Why the record is not the page that same pass laid, where it isn't.
    turned: UnlaidError | None = None


class UnkeptError(Exception):
    """The page is laid and the record it shows could not be kept for a later pass."""

    # Why the count could not be written in the same pass, where it couldn't either.
    untold: UntoldError | None = None


NO_PLAIN_FILE = "it is no plain file"
A_LINK = "it is a link, and a record is read through none"
TOO_LARGE = "it is larger than a record of open work is"
NOT_WHOLE = "it does not end as a whole record does"
TOO_EARLY = "it is dated before any record came"
AHEAD_OF_CLOCK = "it is dated ahead of this machine's clock"
# What ends the fault of a kept record that can't be read, by what is there. A whole record
# takes the place of a file or a link and of no folder, where removal is the one end true of
# all that is no plain file. One dated ahead of the clock is whole, so its removal is named
# last, with what it loses: where the date is far off, the clock is no end in reach.
ENDS_UNREAD = "this ends when a whole record is kept in its place or it is removed"
ENDS_NO_FILE = "this ends when it is removed"
ENDS_AHEAD = (
    f"this ends when the clock comes within {AHEAD // 60} minutes of its date or a whole record"
    " is kept in its place; removing it ends this too, and loses the last record"
)
ENDED_BY = {NO_PLAIN_FILE: ENDS_NO_FILE, AHEAD_OF_CLOCK: ENDS_AHEAD}
GONE = "it is not there"
SINCE = " No whole record has come since, so what it says may no longer be so."
UNSHOWN = "One sent since can't be shown"
KEPT_UNREAD = "the last one kept can't be read"
OF_KEPT = "lines of the last record kept"
# This makes no folder: one it could make it could make anywhere it writes.
UNMADE = "the account's tmpfiles rules make it, at a login or by systemd-tmpfiles --user --create"
NONE_CAME = "No record of open work has come to this machine"
NONE_SHOWN = "The record of open work sent to this machine can't be shown"


def record(path: pathlib.Path, now: float) -> tuple[bytes, float]:
    """Read a record as a plain file through no link, whole, and say when it was written."""
    try:
        opened = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
        try:
            about = os.fstat(opened)
            if not stat.S_ISREG(about.st_mode):
                raise UnlaidError(NO_PLAIN_FILE)
            holds = b""
            # A read may give less than was asked, so it is asked until none is left.
            while len(holds) <= MOST_READ and (more := os.read(opened, MOST_READ + 1 - len(holds))):
                holds += more
        finally:
            os.close(opened)
    except FileNotFoundError as why:
        raise GoneError(GONE) from why
    except OSError as why:
        # The kernel's words for a link point at a loop of them, which this is not.
        raise UnlaidError(A_LINK if why.errno == errno.ELOOP else why.strerror) from why
    if len(holds) > MOST_READ:
        raise UnlaidError(TOO_LARGE)
    # The last line whole, and not the same words at the end of a longer line.
    if holds != ENDS and not holds.endswith(b"\n" + ENDS):
        raise UnlaidError(NOT_WHOLE)
    if about.st_mtime < EARLIEST:
        raise UnlaidError(TOO_EARLY)
    if about.st_mtime > now + AHEAD:
        raise UnlaidError(AHEAD_OF_CLOCK)
    return holds, about.st_mtime


def plain(words: str) -> str:
    """Give words without the characters that show as nothing or turn a line about."""
    return "".join(
        letter for letter in words if letter in SHOWN or unicodedata.category(letter) not in HIDDEN
    )


def said(came: float) -> str:
    """Give a time as this machine's clock tells it."""
    return dt.datetime.fromtimestamp(came, tz=dt.UTC).astimezone().strftime("%a %-d %b %Y %H:%M %Z")


def page(holds: bytes, came: float, *, stopped: bool, why: UnlaidError | None) -> bytes:
    """Give the page that shows a record as text, and says when it came."""
    since = SINCE if stopped else ""
    sent = "" if why is None or isinstance(why, GoneError) else f" {UNSHOWN}: {why}."
    told = html.escape(
        # True wherever the record is written: on this machine or on one that sends it.
        f"The record below came {said(came)}.{since}{sent}"
    )
    words = holds.decode("utf-8", errors="replace")
    # A page leaves out a line's end that follows the opening of its block, so one is given
    # it, and a record that opens with an empty line shows it.
    shown = f"<pre>\n{html.escape(plain(words), quote=True)}</pre>\n"
    return f"{HEAD}<p>{told}</p>\n{shown}{FOOT}".encode()


def no_record(why: UnlaidError) -> bytes:
    """Give the page that shows no record, and says why."""
    told = f"{NONE_CAME}." if isinstance(why, GoneError) else f"{NONE_SHOWN}: {why}."
    return f"{HEAD}<p>{html.escape(told)}</p>\n{FOOT}".encode()


def lay(path: pathlib.Path, holds: bytes, at: float | None = None) -> bool:
    """Write a file whole or not at all, through no link, and say whether it changed.

    Given a time, a file written anew is dated at it before it has its name. One whose words
    stand already is left as it is, time and all.
    """
    with contextlib.suppress(OSError):
        about = os.lstat(path)
        if stat.S_ISREG(about.st_mode) and path.read_bytes() == holds:
            return False
    # One name, so what a pass that was stopped left there is cleared by the next; made anew,
    # so a link laid at it is never written through.
    new = path.with_name(f".{path.name}.new")
    with contextlib.suppress(FileNotFoundError):
        new.unlink()
    opened = os.open(new, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o644)
    try:
        with os.fdopen(opened, "wb") as file:
            file.write(holds)
            file.flush()
            if at is not None:
                # Through the handle, so no name is followed to another file.
                os.utime(file.fileno(), (at, at))
        new.replace(path)
    except BaseException:
        # A write that failed leaves no half of itself beside the page.
        with contextlib.suppress(OSError):
            new.unlink()
        raise
    return True


def keep(path: pathlib.Path, holds: bytes, came: float) -> None:
    """Keep a whole record with the time it came, for a pass that is sent none."""
    try:
        # The words and their time in one step, so a pass stopped midway keeps no record
        # dated at the pass; the same words that came again take their new time alone.
        if not lay(path, holds, came):
            os.utime(path, (came, came), follow_symlinks=False)
    except OSError as why:
        raise UnkeptError(why.strerror) from why


def part(second: bytes, items: int, quests: int) -> int | None:
    """Give how many of a record's items its second line counts as driving or active.

    None where the line reads as no such count, or as one that can't be a part of that whole:
    more items or more quests than the whole has, more quests than items, since each quest
    counted holds an item, or items in no quest.
    """
    among = AMONG.fullmatch(second)
    if not among:
        return None
    of_items, of_quests = int(among[1]), int(among[2])
    within = of_items <= items and of_quests <= quests
    true = of_quests <= of_items and bool(of_items) == bool(of_quests)
    return of_items if within and true else None


def counted(holds: bytes) -> tuple[int | None, int | None, bool]:
    """Give a record's count, how many of it are driving or active, and whether that was refused.

    The first is what the record's first line counts, where it reads as that count. The second
    is what its second line counts among them, where the first gave a count. The third is
    whether a second line is there, other than the blank an older record goes straight to or
    the record's end, and gave no part: a line meant as one and not read as one.
    """
    first, second, *_ = [*holds.split(b"\n", maxsplit=2), b"", b""]
    found = COUNTS.fullmatch(first)
    if not found:
        return None, None, False
    items = int(found[1])
    active = part(second, items, int(found[2]))
    return items, active, active is None and second not in (b"", ENDS.rstrip(b"\n"))


def tell(
    path: pathlib.Path,
    now: float,
    counts: tuple[int | None, int | None],
    *,
    stopped: bool,
) -> None:
    """Write when this pass ran, the record's counts where it has them, and whether it stopped."""
    items, active = counts
    said_now = {"heartbeat": int(now), "items": items, "active": active, "stopped": stopped}
    try:
        lay(path, f"{json.dumps(said_now)}\n".encode())
    except OSError as why:
        raise UntoldError(why.strerror) from why


def laid(told: argparse.Namespace, now: float) -> UnlaidError | None:
    """Lay the page of the record, or of the last one kept, and give why the record is not it."""
    turned: UnlaidError | None = None
    try:
        holds, came = record(told.record, now)
    except UnlaidError as why:
        turned = why
        try:
            holds, came = record(told.kept, now)
        except UnlaidError as unkept:
            # None kept is no fault. One kept that can't be read is, and is said beside the
            # record's own, so a record that is gone doesn't pass as one that never came.
            none = why if isinstance(unkept, GoneError) else KeptUnreadError(why, unkept)
            changed = lay(told.into / PAGE, no_record(none))
            print(
                "a page that shows no record is laid" if changed else "the page stands: no record"
            )
            try:
                tell(told.count, now, (None, None), stopped=False)
            except UntoldError as failed:
                failed.turned = none
                raise
            return none
    stopped = now - came > STOPPED
    changed = lay(told.into / PAGE, page(holds, came, stopped=stopped, why=turned))
    lines = f"{holds.count(b'\n')} lines" if turned is None else f"{holds.count(b'\n')} {OF_KEPT}"
    print(f"{lines} laid as a page" if changed else f"the page stands: {lines}")
    if stopped:
        print(f"no whole record has come since {said(came)}, which the page says")
    # A record that is gone is no fault, and the page shows the last one with no word against
    # it; one turned away is said beside it, which a figure alone can't say.
    unsaid = stopped or not (turned is None or isinstance(turned, GoneError))
    # Neither waits on the other: a count that can't be written loses no record, and a record
    # that can't be kept is still counted as the page shows it. Where both fail, both are said.
    untold: UntoldError | None = None
    items, active, refused = (None, None, False) if unsaid else counted(holds)
    if refused:
        print("the record's second line counts no part of its first, so none is said")
    try:
        tell(told.count, now, (items, active), stopped=stopped)
    except UntoldError as why:
        untold = why
    if turned is None:
        try:
            keep(told.kept, holds, came)
        except UnkeptError as unkept:
            unkept.untold = untold
            raise
    if untold is not None:
        untold.turned = turned
        raise untold
    return turned


def uncounted(told: argparse.Namespace, failed: UntoldError) -> str:
    """Say that the count couldn't be written, and why, for the unit's log."""
    return f"open-work-page: the count can't be written at {told.count}: {failed}"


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
    lays.add_argument(
        "--kept",
        type=pathlib.Path,
        required=True,
        help="the file the last whole record is kept in, outside the folder",
    )
    lays.add_argument(
        "--count",
        type=pathlib.Path,
        required=True,
        help="the file the record's count is written in, for the launcher's row",
    )
    told = asked.parse_args()
    uncounts = False
    try:
        why = laid(told, time.time())
    except UnkeptError as failed:
        print(f"open-work-page: the record can't be kept at {told.kept}: {failed}", file=sys.stderr)
        if failed.untold is not None:
            print(uncounted(told, failed.untold), file=sys.stderr)
        return 1
    except UntoldError as failed:
        # The record's own fault that pass is said all the same, below.
        print(uncounted(told, failed), file=sys.stderr)
        uncounts, why = True, failed.turned
    except OSError as failed:
        where = "" if told.into.is_dir() else f" ({told.into} is not there: {UNMADE})"
        print(f"open-work-page: the page can't be written: {failed}{where}", file=sys.stderr)
        return 1
    if why is None:
        return int(uncounts)
    if isinstance(why, GoneError):
        # A record that never came, or came and is gone, has stopped coming, as the page says.
        print(f"no record is at {told.record}")
        return int(uncounts)
    print(f"open-work-page: {told.record} can't be read: {why}", file=sys.stderr)
    if isinstance(why, KeptUnreadError):
        print(f"open-work-page: the last one kept is {told.kept}: {why.ends}", file=sys.stderr)
    return 1


if __name__ == "__main__":
    sys.exit(main())
