"""Lays a file in the sites' folder for the home's builder, and tells whose fault a failure is.

The sites' folder is the sessions' to write, so what stands at a name there
is theirs, and may neither end a build nor stall one nor lead it elsewhere.
Nothing there is read unless it is a plain file, opened through no link and
without waiting (read), so a pipe, a device or a link at a name costs a line
at most. A file is written as a copy beside it, made new and through no link
under a name of the build's own, and moved over it; a copy whose write or
move fails is taken away (write). What can't be written, or taken away, is
said in one line and passed over (lay), in the home's own words where a
folder or what is no plain file stands at the name, as lstat finds it, so
every system says one line (because); a build that passed files over says
last that each stays, and what builds it again (stay). A page's strip is
put in place in its file, or why it can't be is said (restrip). A folder the
account may not write at all is the sessions' too, and ends the build (barred).

The disk is the machine's. No room on it, a read-only mount, a spent quota
and an I/O error are no fault of what sessions write (machines), so they
are never passed over: they end the build as any fault of the machine's
does, which ends a switch. home.py, beside this, lays every file of the
home's own and each page's strip by these, and reads every file under the
folder by read.
"""

import contextlib
import errno
import os
import re
import stat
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
# The faults of a write that are the disk's, and so the machine's.
MACHINES = frozenset({errno.ENOSPC, errno.EROFS, errno.EDQUOT, errno.EIO})
# How a file under the folder is opened to be read: through no link at its
# name, and without waiting on a pipe nobody writes to.
READ = os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK
# How a copy is made: new, so never one planted there, and through no link.
MAKE = os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW
# What builds the home again whatever went wrong, which the step at a switch says too.
START = "`systemctl --user start local-sites-home` builds it again"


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


def machines(error: OSError) -> bool:
    """Whether a fault is the disk's, which is the machine's and never the sessions'."""
    return error.errno in MACHINES


def worded(mode: int, where: str = "there") -> str:
    """Say in the home's words what stands at a name, by its mode, as no plain file."""
    return f"{'a folder' if stat.S_ISDIR(mode) else 'no plain file'} stands {where}"


def stands(path: Path, where: str = "there") -> str | None:
    """Say what stands at a name that no file can be moved over, or None.

    A plain file and a link are each written over, and nothing is no fault.
    """
    try:
        mode = path.lstat().st_mode
    except OSError:
        return None
    return None if stat.S_ISREG(mode) or stat.S_ISLNK(mode) else worded(mode, where)


def because(path: Path, error: OSError) -> str:
    """Say why a name wasn't written or taken away: the home's words, or else the system's."""
    return stands(path) or error.strerror or str(error)


def read(path: Path) -> bytes:
    """Read a file under the sites' folder whole, only where it is a plain file.

    It is opened only once lstat says so, and judged again once open, since
    what stands at a name can change between the two. Anything else is
    refused in the home's words, and nothing there is refused as the system
    does.
    """
    mode = path.lstat().st_mode
    if stat.S_ISREG(mode):
        with os.fdopen(os.open(path, READ), "rb") as file:
            mode = os.fstat(file.fileno()).st_mode
            if stat.S_ISREG(mode):
                return file.read()
    raise OSError(errno.EINVAL, worded(mode))


def same(path: Path, data: bytes) -> bool:
    """Whether a plain file of these very bytes stands at a name already.

    Only a plain file of their length is opened at all, so nothing is read
    that could wait or never end, and a file that is no UTF-8 is compared
    as it is. One that can't be read is one to write over.
    """
    try:
        found = path.lstat()
        return stat.S_ISREG(found.st_mode) and found.st_size == len(data) and read(path) == data
    except OSError:
        return False


def make(fresh: Path, data: bytes) -> None:
    """Make a copy new and write it whole.

    Its name is the build's own number, which a build killed before can
    have left a copy under, so what stands there is taken away once and the
    copy made again. What can't be taken away is said by the copy's name.
    """
    try:
        made = os.open(fresh, MAKE, 0o666)
    except FileExistsError:
        try:
            fresh.unlink()
        except OSError as error:
            if said := stands(fresh, f"at its copy's name, {fresh.name}"):
                raise OSError(error.errno, said) from error
            raise
        made = os.open(fresh, MAKE, 0o666)
    with os.fdopen(made, "wb") as copy:
        copy.write(data)


def write(path: Path, text: str) -> None:
    """Write a file only when it changes, so a run with nothing new touches nothing.

    It writes a copy beside the file and moves it over, so the server never
    sends a page half written. The copy's name is this build's own, since the
    path unit can start a build beside a switch's, and two writing under one
    name take each other's copy away. A copy that can't be written whole or
    moved is taken away, so no failed build leaves one.
    """
    data = text.encode()
    if same(path, data):
        return
    fresh = path.with_name(f".{path.name}.{os.getpid()}.new")
    try:
        make(fresh, data)
        fresh.replace(path)
    except OSError:
        # What stood there and couldn't be taken away stays, and is said.
        with contextlib.suppress(OSError):
            fresh.unlink()
        raise


def lay(path: Path, text: str | None) -> bool:
    """Write a file of the home's own, or take it away where there is no text, and say if it did.

    What stands in the sites' folder in a file's way, a folder of its name
    among them, is no fault of the machine's: it is said in one line and
    passed over, for the build to end by the code it keeps for what sessions
    write, with the rest of the home written. A fault of the disk's is the
    machine's, and is left to end the build.
    """
    try:
        if text is None:
            path.unlink(missing_ok=True)
        else:
            write(path, text)
    except OSError as error:
        if machines(error):
            raise
        done, folder = "taken away" if text is None else "written", "in the sites' folder"
        said = f"home: {path.name} {folder} can't be {done} ({because(path, error)}): passed over"
        print(said, file=sys.stderr)
        return False
    return True


def stay(passed: int) -> None:
    """Say, of a build that passed files over, that each stays so and what builds it again.

    Nothing the path unit watches changes when what was in a file's way
    is moved, so the next build is one a person starts. The line names
    what is in the way and never the folder, which holds the record and
    every document, so nobody reads it as a word to empty that.
    """
    if passed:
        moved = "and each stays so until what is in its way is moved"
        print(f"home: {passed} passed over, {moved}; then {START}.", file=sys.stderr)


def barred(root: Path) -> None:
    """End the build, by RECORD, where this account may not write the sites' folder at all.

    The folder's mode is the sessions' to set, so that is their fault, said
    in one line before anything is written; a read-only mount is the
    machine's, and is left for the first write to meet.
    """
    locked = not os.access(root, os.W_OK | os.X_OK)
    if locked and not os.statvfs(root).f_flag & os.ST_RDONLY:
        unwritten = "isn't this account's to write, so nothing was written"
        print(f"home: the sites' folder {unwritten}", file=sys.stderr)
        sys.exit(RECORD)


def restrip(path: Path, block: str) -> str | None:
    """Write a page's strip into its file where the page is there, or say why it can't be.

    A fault of the disk's is the machine's, and is left to end the build.
    """
    try:
        fresh = stripped(read(path).decode("utf-8"), block)
        if fresh is None:
            return "it has no skip link and no <body> on a line of its own for one to follow"
        write(path, fresh)
    except FileNotFoundError, NotADirectoryError:
        return None
    except UnicodeDecodeError:
        return "it isn't UTF-8"
    except OSError as error:
        if machines(error):
            raise
        return f"it can't be read or written ({because(path, error)})"
    return None
