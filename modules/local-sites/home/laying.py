"""Lays a file in the sites' folder for the home's builder, and tells whose fault a failure is.

The sites' folder is the sessions' to write, so what stands at a name there
is theirs, and may neither end a build nor stall one nor lead it elsewhere.
Nothing there is read unless it is a plain file, opened through no link and
without waiting, and no more of it than a most (read), so a pipe, a device, a
link or a file that says it is vast costs a line at most. A file is written
as a copy beside it, made new and through no link under a name of the
build's own, and moved over it; a copy that isn't moved is taken away,
whether the build failed there or was stopped, and the copies builds killed
outright left of a file are swept as it is written (write, sweep). What
can't be written, or taken away, is
said in one line and passed over (lay), in the home's own words, so every
system says one line; a build that passed files over says last that each
stays, until when, and what builds it again (stay). A page's strip is put in
place in its file, or why it can't be is said (restrip). A folder the account
may not write is the sessions' too, and ends the build where a file of the
home's own would change (barred); a home already as it would be written is
left as it is, with nothing in the folder touched.

Whose a fault is, is judged in one place (theirs), for a read as for a
write. The sessions' faults are the ones named there: a folder or what is no
plain file at the name, a link, a name too long, a part of the path that is
no folder, and what the account may not read, write over or take away, by
lstat of the name where the fault's number alone can't tell. Every other
fault is the machine's, its disk's or its limits', and is never passed
over: it ends the build as any fault of the machine's does, which ends a
switch, with one line in the home's words said last, naming the file
(judged). home.py, beside this, lays every file of the home's own and each
page's strip by these, and reads every file under the folder by read.
"""

import contextlib
import errno
import glob
import os
import re
import stat
import sys
from typing import TYPE_CHECKING, NamedTuple

from faults import quoted

if TYPE_CHECKING:
    from pathlib import Path

# What the build ends by where what sessions write, the record or the sites'
# folder, is why the home isn't whole: the one failure a switch goes on past,
# since nothing of the machine's is wrong. It is the code sysexits keeps for
# a person's data, never a system's file.
RECORD = os.EX_DATAERR
# The two marks a page's strip sits between, which only that much of it is written by.
OPEN, CLOSE = "<!-- sites strip: home.py writes this -->", "<!-- /sites strip -->"
# The home's own page, which a home is built once it is there.
PAGE = "index.html"
# The faults that can be the sessions', each by what it says of a name in the
# folder or of what stands there. A fault of any other number is the machine's.
SESSIONS = {
    errno.EISDIR: "a folder stands there",
    errno.ENOTEMPTY: "a folder stands there",
    errno.ENOTDIR: "a part of its path is no folder",
    errno.ELOOP: "a link on its path leads back to itself",
    errno.EEXIST: "something stands at its copy's name",
    errno.ENAMETOOLONG: "its name is too long",
    errno.EACCES: "",
    errno.EPERM: "",
}
# What a fault of the machine's is said to be, after the file and the system's word for it.
MENDS = "the machine's to mend (its disk or its limits), and nothing in the folder is at fault."
# How a file under the folder is opened to be read: through no link at its
# name, and without waiting on a pipe nobody writes to.
READ = os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK
# How a copy is made: new, so never one planted there, and through no link.
MAKE = os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW
# The most of a file under the folder that is read, in bytes: a record, which
# holds a row a site, and a page, which a strip is written into. Each is far
# past any the sessions have written, and far under what a build may hold.
MOST_RECORD, MOST_PAGE = 4 << 20, 32 << 20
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


class Theirs(NamedTuple):
    """A fault that is the sessions': why, in the home's words, and what kind it is."""

    why: str
    # Whether it is something standing at a name, which moving it mends.
    stands: bool = True


class StandingError(OSError):
    """What the home itself found standing at a name, said in its own words."""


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


def locked(folder: Path, need: int = os.W_OK | os.X_OK) -> bool:
    """Whether a folder is closed to this account by its mode, which is the sessions' to set.

    A read-only mount closes one too, and is the machine's.
    """
    if os.access(folder, need):
        return False
    with contextlib.suppress(OSError):
        return not os.statvfs(folder).f_flag & os.ST_RDONLY
    return True


def theirs(path: Path, error: OSError, to: str = "write over") -> Theirs | None:
    """Say a fault that is the sessions', in the home's words, or None for the machine's.

    Only a fault that speaks of a name in the folder, or of what stands at
    one, can be theirs. What stands at the name is said by lstat, so every
    system says one line. Being refused is theirs where the folder's mode
    refuses, or where something stands at the name that the account may not
    read, write over or take away; refused with neither, it is the machine's.
    """
    if isinstance(error, StandingError):
        return Theirs(str(error.strerror))
    if error.errno not in SESSIONS:
        return None
    named = error.errno == errno.ENAMETOOLONG
    if said := (None if named else stands(path)) or SESSIONS[error.errno]:
        return Theirs(said, stands=not named)
    return refused(path, to)


def refused(path: Path, to: str) -> Theirs | None:
    """Say whose it is that the account was refused at a name: the sessions', or None."""
    reading = to == "read"
    if locked(path.parent, os.X_OK if reading else os.W_OK | os.X_OK):
        folder = f"the folder it is in isn't this account's to {'read' if reading else 'write'}"
        return Theirs(folder, stands=False)
    if os.path.lexists(path):
        return Theirs(f"what stands there isn't this account's to {to}")
    return None


def judged(path: Path, name: str, error: OSError, to: str = "write over") -> Theirs:
    """Give a fault met at a file as the sessions', or end the build by it as the machine's.

    The machine's is raised again from here, so this is called only while
    the fault is being handled. It takes one line with it, in the home's
    words, which Python says last, after its own: a traceback alone often
    names no file, and tells whoever is switching nothing of whose it is.
    """
    fault = theirs(path, error, to)
    if fault is None:
        if not getattr(error, "__notes__", None):
            said = error.strerror or str(error)
            error.add_note(f"home: {quoted(name)} in the sites' folder: {said}; {MENDS}")
        raise error
    return fault


def read(path: Path, most: int) -> bytes:
    """Read a file under the sites' folder whole, only where it is a plain file no larger than most.

    It is opened only once lstat says so, and judged again once open, since
    what stands at a name can change between the two. Anything else is
    refused in the home's words, and nothing there is refused as the system
    does. A file past the most is refused unread, since one that says it is
    vast, as a sparse one may, would be read into more memory than there is.
    """
    found = path.lstat()
    if stat.S_ISREG(found.st_mode) and found.st_size <= most:
        with os.fdopen(os.open(path, READ), "rb") as file:
            found = os.fstat(file.fileno())
            if stat.S_ISREG(found.st_mode) and len(data := file.read(most + 1)) <= most:
                return data
    if stat.S_ISREG(found.st_mode):
        raise StandingError(errno.EFBIG, f"it is larger than {most >> 20} MB")
    raise StandingError(errno.EINVAL, worded(found.st_mode))


def same(path: Path, data: bytes) -> bool:
    """Whether a plain file of these very bytes stands at a name already.

    Only a plain file of their length is opened at all, so nothing is read
    that could wait or never end, and a file that is no UTF-8 is compared
    as it is. One the sessions keep from being read is one to write over; a
    fault of the machine's met reading it is left to end the build.
    """
    try:
        found = path.lstat()
        sized = stat.S_ISREG(found.st_mode) and found.st_size == len(data)
        return sized and read(path, len(data)) == data
    except FileNotFoundError:
        return False
    except OSError as error:
        if theirs(path, error, "read") is None:
            raise
        return False


def make(fresh: Path, data: bytes) -> None:
    """Make a copy new and write it whole.

    Its name is the build's own number, which a build killed before can
    have left a copy under, so what stands there is taken away once and the
    copy made again. What can't be taken away is said by the copy's name,
    quoted as any name a session chose is, since a page's is part of it.
    """
    try:
        made = os.open(fresh, MAKE, 0o666)
    except FileExistsError:
        try:
            fresh.unlink()
        except OSError as error:
            if said := stands(fresh, f"at its copy's name, {quoted(fresh.name)}"):
                raise StandingError(error.errno, said) from error
            raise
        made = os.open(fresh, MAKE, 0o666)
    with os.fdopen(made, "wb") as copy:
        copy.write(data)


def running(number: int) -> bool:
    """Whether a process of this number may be running, so only one surely gone is not."""
    try:
        os.kill(number, 0)
    except ProcessLookupError:
        return False
    except OSError, OverflowError:
        return True
    return True


def sweep(path: Path) -> None:
    """Take away the copies of a file that builds no longer running left beside it.

    A build killed outright leaves its copy, under its own number, which no
    later build makes its copies by. A copy is taken away only where its
    number is no running process's, so never a copy of a build still going.
    What the sessions keep from being taken away stays, unsaid, since it is
    in no file's way.
    """
    for copy in path.parent.glob(f".{glob.escape(path.name)}.*.new"):
        number = copy.name[len(path.name) + 2 : -len(".new")]
        if number.isascii() and number.isdigit() and not running(int(number)):
            try:
                copy.unlink(missing_ok=True)
            except OSError as error:
                if theirs(copy, error, "take away") is None:
                    raise


def write(path: Path, text: str) -> None:
    """Write a file only when it changes, so a run with nothing new touches nothing.

    It writes a copy beside the file and moves it over, so the server never
    sends a page half written. The copy's name is this build's own, since the
    path unit can start a build beside a switch's, and two writing under one
    name take each other's copy away. A copy that isn't moved is taken
    away, whether its write or its move failed or the build was stopped
    there, so no build that ends leaves one; a file that is written has the
    copies swept that builds killed outright left of it.
    """
    data = text.encode()
    if same(path, data):
        return
    sweep(path)
    fresh = path.with_name(f".{path.name}.{os.getpid()}.new")
    moved = False
    try:
        make(fresh, data)
        fresh.replace(path)
        moved = True
    finally:
        # What stood there and couldn't be taken away stays, and is said.
        if not moved:
            with contextlib.suppress(OSError):
                fresh.unlink()


def gone(path: Path) -> bool:
    """Whether nothing stands at a name, a link that leads nowhere being something."""
    try:
        path.lstat()
    except FileNotFoundError:
        return True
    return False


def current(path: Path, text: str | None) -> bool:
    """Whether a file of the home's own is already as it would be laid, so nothing is to do.

    What the sessions keep from being read is not, and is left to be laid.
    """
    try:
        return gone(path) if text is None else same(path, text.encode())
    except OSError as error:
        judged(path, path.name, error, "read")
        return False


def lay(path: Path, text: str | None) -> Theirs | None:
    """Write a file of the home's own, or take it away where there is no text.

    What stands in the sites' folder in a file's way, a folder of its name
    among them, is no fault of the machine's: it is said in one line, passed
    over and given back, for the build to end by the code it keeps for what
    sessions write, with the rest of the home written. A fault of the
    machine's is left to end the build. A file is taken away only where
    lstat finds one, since a read-only mount refuses to take away even what
    isn't there, and a home with nothing to change must touch nothing.
    """
    try:
        if text is None:
            if not gone(path):
                path.unlink(missing_ok=True)
        else:
            write(path, text)
    except OSError as error:
        done, to = ("taken away", "take away") if text is None else ("written", "write over")
        fault = judged(path, path.name, error, to)
        said = f"home: {path.name} in the sites' folder can't be {done} ({fault.why}): passed over"
        print(said, file=sys.stderr)
        return fault
    return None


def lay_all(root: Path, files: dict[str, str | None]) -> list[Theirs]:
    """Lay each file of the home's own in turn, and give the faults passed over.

    A name with no text is an old script, taken away only once the page that
    no longer loads it is in place.
    """
    barred(root, files)
    passed: list[Theirs] = []
    paged = True
    for name, text in files.items():
        if text is None and not paged:
            continue
        fault = lay(root / name, text)
        if fault:
            passed.append(fault)
            paged = paged and name != PAGE
    return passed


def stay(passed: list[Theirs]) -> None:
    """Say, of a build that passed files over, that each stays so and what builds it again.

    Nothing the path unit watches changes when what stopped a file is
    mended, so the next build is one a person starts. Where each fault is
    something standing at a name, the line says to move what is in the way,
    and never names the folder, which holds the record and every document,
    so nobody reads it as a word to empty that. Where one is not, a name too
    long or a folder the account may not write, nothing is there to move,
    and the line says only that what stops each is to be mended.
    """
    if passed:
        standing = all(fault.stands for fault in passed)
        until = "what is in its way is moved" if standing else "what stops each is mended"
        said = f"home: {len(passed)} passed over, and each stays so until {until}; then {START}."
        print(said, file=sys.stderr)


def served(root: Path) -> bool:
    """Whether a home is built in the sites' folder, by its page."""
    return (root / PAGE).is_file()


def barred(root: Path, files: dict[str, str | None]) -> None:
    """End the build, by RECORD, where a file would change in a folder the account may not write.

    The folder's mode is the sessions' to set, so that is their fault, said
    in one line before anything is written; a read-only mount is the
    machine's, and is left for the first write to meet. The files are
    weighed first: a home already as it would be written needs nothing of
    the folder, so it is no fault there, and the build goes on.
    """
    if not all(current(root / name, text) for name, text in files.items()) and locked(root):
        unwritten = "isn't this account's to write, so nothing was written"
        print(f"home: the sites' folder {unwritten}", file=sys.stderr)
        sys.exit(RECORD)


def restrip(path: Path, name: str, block: str) -> str | None:
    """Write a page's strip into its file where the page is there, or say why it can't be.

    The page goes by the name its row gives it. A fault of the machine's is
    left to end the build.
    """
    try:
        fresh = stripped(read(path, MOST_PAGE).decode("utf-8"), block)
        if fresh is None:
            return "it has no skip link and no <body> on a line of its own for one to follow"
        write(path, fresh)
    except FileNotFoundError, NotADirectoryError:
        return None
    except UnicodeDecodeError:
        return "it isn't UTF-8"
    except OSError as error:
        return f"it can't be read or written ({judged(path, name, error, 'read or write').why})"
    return None
