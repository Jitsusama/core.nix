"""Lays a file in the sites' folder for the home's builder, and tells whose fault a failure is.

The sites' folder is the sessions' to write, so what stands at a name there
is theirs, and may neither end a build nor stall one nor lead it elsewhere.
Nothing there is read unless it is a plain file, opened through no link and
without waiting, and no more of it than a most (read), so a pipe, a device, a
link or a file that says it is vast costs a line at most. A file is written
as a copy beside it, made new and through no link under a name of the
build's own, and moved over it; a copy that isn't moved is taken away,
whether the build failed there or was stopped, a build TERM or HUP stops
then saying so in one line and ending as that signal ends a program, once
however many reach it (stopped), and the copies builds
killed outright left of a file are swept as it is written (write, sweep). What
can't be written, or taken away, is
said in one line and passed over (lay), in the home's own words, so every
system says one line; a build that passed files over says last that each
stays, until when, and what builds it again (stay). A page's strip is put in
place in its file, or why it can't be is said (restrip). A folder the account
may not write is the sessions' too, and ends the build where a file of the
home's own would change (barred); a home already as it would be written is
left as it is, with nothing in the folder touched.

Nothing a session puts in the folder may end a build, and a session can
make a fault nobody listed, so the faults that end one are the few the
machine is shown to have made, and only where one is met writing (judged):
no room, a spent quota, a read-only mount, an error of the disk's and the
limits on open files, memory and a file's size (MACHINES), and each only
on the sites' folder's own filesystem, since a session that mounts one at
its site's folder chooses what a page's copy meets there. So every file is
made, moved and taken away through its folder held open, never by a name
looked up again, and that open folder's device is the one compared with
the sites' folder's, itself held open from before the first file is laid
(opened, shared). Such a fault ends the build as any fault of the
machine's does, which ends a switch, with one line in the home's words
said last, naming the file and what builds the home again. Every other
fault is passed over (met), and being refused always is: whose fault a
refusal is can only be looked for after it, in a mode a session may have
changed by then, and no such look ends a build. The faults the home knows
as the sessions' are said in its own words: a folder or what is no plain
file at the name, a link, a name too long, a part of the path that is no
folder, a copy taken away, and what the account may not read, write over
or take away, by lstat of the name where the fault's number alone can't
tell. Any other is said in the system's words: a refusal nothing explains
as one the home can't tell whose it is, a fault of the machine's elsewhere
as not shown to be on the sites' folder's own filesystem, and the rest as
no fault the home knows, so nobody is told that the folder is clean, nor
that the fault is the sessions'. A fault met
reading is never the machine's to end a build by, whatever its number:
what is read is what sessions put there, wherever a link of theirs leads.
home.py, beside this, lays every file of the home's own and each page's
strip by these, and reads every file under the folder by read.
"""

import atexit
import contextlib
import errno
import glob
import os
import re
import signal
import stat
import sys
from typing import TYPE_CHECKING, NamedTuple

from faults import quoted

if TYPE_CHECKING:
    from collections.abc import Iterator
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
# The faults the home knows as the sessions', each by what it says of a name
# in the folder or of what stands there.
SESSIONS = {
    errno.EISDIR: "a folder stands there",
    errno.ENOTEMPTY: "a folder stands there",
    errno.ENOTDIR: "a part of its path is no folder",
    errno.ELOOP: "a link on its path leads back to itself",
    errno.EEXIST: "something stands at its copy's name",
    errno.ENAMETOOLONG: "its name is too long",
    errno.ENOENT: "its copy, or the folder it is in, was taken away meanwhile",
}
# Those of them that are nothing standing at a name, so moving nothing mends them.
NOTHING = frozenset({errno.ENAMETOOLONG, errno.ENOENT})
# Being refused, which is said as the sessions' where the folder's mode or
# what stands at the name says why (refused), and never ends a build.
REFUSED = frozenset({errno.EACCES, errno.EPERM})
# The faults the machine is shown to have made where one is met writing, on
# the sites' folder's own filesystem: no room, a spent quota, a read-only
# mount, an error of the disk's, and the limits on open files, memory and a
# file's size. Each is a state of the machine's there, whoever brought it
# about, and none says anything of a name.
DISK = {errno.ENOSPC, errno.EDQUOT, errno.EROFS, errno.EIO}
MACHINES = frozenset(DISK | {errno.EMFILE, errno.ENFILE, errno.ENOMEM, errno.EFBIG})
# What is said, after the system's own words for it, of a fault that is
# neither: nothing is known of whose it is, and no line says more.
UNKNOWN = "not a fault the home knows"
# What is said of a refusal that neither the folder's mode nor anything
# standing explains, and of a fault of the machine's met in a folder on
# another filesystem than the sites' folder's, or on one that can't be told.
UNTOLD = "and the home can't tell whose fault it is"
APART = "not shown to be on the sites' folder's own filesystem"
# What builds the home again whatever went wrong, which the step at a switch says too.
START = "`systemctl --user start local-sites-home` builds it again"
# What a fault of the machine's is said to be, after the file and the
# system's word for it: no more than is known, and what builds the home
# again, since nothing the path unit watches changes when it is mended.
MENDS = (
    "the machine's to mend (its disk or its limits), not one of the faults the home knows"
    f" as the sessions'; once it is mended, {START}."
)
# What a build a signal stops says of itself, after the signal's name.
UNFINISHED = (
    "before it was done: no file is left half written, though some may be the last"
    f" build's still; {START}."
)
# How a file under the folder is opened to be read: through no link at its
# name, and without waiting on a pipe nobody writes to.
READ = os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK
# How a copy is made: new, so never one planted there, and through no link.
MAKE = os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW
# How a folder is opened for the acts in it to go through: as a folder, and
# only to name files by where a system has that, so that one the account
# may write in but not list still opens.
FOLDER = os.O_RDONLY | os.O_DIRECTORY | getattr(os, "O_PATH", 0)
# The most of a file under the folder that is read, in bytes: a record, which
# holds a row a site, and a page, which a strip is written into. Each is far
# past any the sessions have written, and far under what a build may hold.
MOST_RECORD, MOST_PAGE = 4 << 20, 32 << 20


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


class Passed(NamedTuple):
    """A fault the build passes over: why, in words for a line, and what kind it is."""

    why: str
    # Whether it is something standing at a name, which moving it mends.
    stands: bool = True
    # Whether the home knows it as the sessions'; one it doesn't know is said
    # in the system's words.
    known: bool = True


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


def met(at: Path, error: OSError, to: str) -> Passed:
    """Say a fault met at a name as one to pass over, in words for a line.

    One the home knows as the sessions' is said in its own words, what
    stands at the name by lstat, so every system says one line. Being
    refused is theirs where the folder's mode refuses, or where something
    stands at the name that the account may not read, write over or take
    away. Any other fault is said in the system's words: a refusal that
    nothing there explains as one the home can't tell whose it is, and the
    rest as no fault the home knows, since a session can make one nobody
    listed.
    """
    if isinstance(error, StandingError):
        return Passed(str(error.strerror))
    if error.errno in SESSIONS.keys() | REFUSED:
        nothing = error.errno in NOTHING
        if said := (None if nothing else stands(at)) or SESSIONS.get(error.errno):
            return Passed(said, stands=not nothing)
        if fault := refused(at, to):
            return fault
    whose = UNTOLD if error.errno in REFUSED else UNKNOWN
    return Passed(f"{error.strerror or error}, {whose}", stands=False, known=False)


def refused(at: Path, to: str) -> Passed | None:
    """Say why the account was refused at a name where that is the sessions', or None."""
    reading = to == "read"
    if locked(at.parent, os.X_OK if reading else os.W_OK | os.X_OK):
        folder = f"the folder it is in isn't this account's to {'read' if reading else 'write'}"
        return Passed(folder, stands=False)
    if os.path.lexists(at):
        return Passed(f"what stands there isn't this account's to {to}")
    return None


def shared(folder: int, home: int) -> bool:
    """Whether two open folders are on one filesystem, as the system says of each.

    Each is asked of the open folder, which is the very one the acts went
    through and no session can change, never of a name. Where the system
    won't say of either, they are not shown to be.
    """
    try:
        return os.fstat(folder).st_dev == os.fstat(home).st_dev
    except OSError:
        return False


def judged(
    at: Path, name: str, error: OSError, to: str = "write over", *, ours: bool = True
) -> Passed:
    """Give a fault met writing as one passed over, or end the build by it as the machine's.

    It is judged at the name the act that met it was on, the copy's while
    the copy is made. The machine's is one of MACHINES, met where ours
    says the act was on the sites' folder's own filesystem, and never a
    refusal: no look made after one can show whose it was. It is raised
    again from here, so this is called only while the fault is being
    handled, and takes one line with it, in the home's words, which Python
    says last, after its own: a traceback alone often names no file, and
    tells whoever is switching nothing of whose it is. With no name, the
    file is the sites' folder itself.
    """
    fault = met(at, error, to)
    if fault.known or error.errno not in MACHINES:
        return fault
    if not ours:
        return Passed(f"{error.strerror or error}, {APART}", stands=False, known=False)
    if not getattr(error, "__notes__", None):
        where = f"{quoted(name)} in the sites' folder" if name else "the sites' folder"
        error.add_note(f"home: {where}: {error.strerror or error}; {MENDS}")
    raise error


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
    as it is. One that can't be read, whatever stops it, is one to write
    over, and the write is where a fault is judged.
    """
    try:
        found = path.lstat()
        sized = stat.S_ISREG(found.st_mode) and found.st_size == len(data)
        return sized and read(path, len(data)) == data
    except OSError:
        return False


def make(folder: int, fresh: Path, data: bytes) -> None:
    """Make a copy new, through its folder held open, and write it whole.

    Its name is the build's own number, which a build killed before can
    have left a copy under, so what stands there is taken away once and the
    copy made again. What can't be taken away is said by the copy's name,
    quoted as any name a session chose is, since a page's is part of it;
    one gone by then is no fault, and what stands there again is.
    """
    try:
        made = os.open(fresh.name, MAKE, 0o666, dir_fd=folder)
    except FileExistsError:
        try:
            with contextlib.suppress(FileNotFoundError):
                os.unlink(fresh.name, dir_fd=folder)
        except OSError as error:
            if said := stands(fresh, f"at its copy's name, {quoted(fresh.name)}"):
                raise StandingError(error.errno, said) from error
            raise
        made = os.open(fresh.name, MAKE, 0o666, dir_fd=folder)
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
    One that can't be taken away stays, unsaid, whatever stops it, since it
    is in no file's way: the file's own write is where a fault is judged.
    """
    for copy in path.parent.glob(f".{glob.escape(path.name)}.*.new"):
        number = copy.name[len(path.name) + 2 : -len(".new")]
        if number.isascii() and number.isdigit() and not running(int(number)):
            with contextlib.suppress(OSError):
                copy.unlink()


def write(path: Path, text: str, name: str, folder: int, home: int) -> Passed | None:
    """Write a file only when it changes, so a run with nothing new touches nothing.

    Every act goes through the file's folder, held open, so the folder a
    fault was met in is that one whatever a session does with its name
    meanwhile, and a fault of the machine's counts only where it is on the
    filesystem of the sites' folder, held open too.
    It writes a copy beside the file and moves it over, so the server never
    sends a page half written. The copy's name is this build's own, since the
    path unit can start a build beside a switch's, and two writing under one
    name take each other's copy away. A copy that isn't moved is taken
    away, whether its write or its move failed or the build was stopped
    there, so no build that ends leaves one; a file that is written has the
    copies swept that builds killed outright left of it. A fault met is
    judged at the name its act was on, the copy's until the copy is made
    and the file's as it is moved, by the name the file is said by: one
    passed over is given back, and the machine's ends the build.
    """
    data = text.encode()
    if same(path, data):
        return None
    sweep(path)
    at = fresh = path.with_name(f".{path.name}.{os.getpid()}.new")
    try:
        try:
            make(folder, fresh, data)
            at = path
            os.replace(fresh.name, path.name, src_dir_fd=folder, dst_dir_fd=folder)
        except BaseException:
            # Before the fault is judged, so the copy's name is judged with
            # nothing of the build's own at it. What stood there and couldn't
            # be taken away stays, and is said.
            with contextlib.suppress(OSError):
                os.unlink(fresh.name, dir_fd=folder)
            raise
    except OSError as error:
        return judged(at, name, error, ours=shared(folder, home))
    return None


def within(path: Path, text: str, name: str, home: int) -> Passed | None:
    """Write a page through its own folder, opened first, where the page changes.

    A folder that can't be opened is one whose filesystem isn't shown, so
    whatever stops it is passed over.
    """
    if same(path, text.encode()):
        return None
    try:
        folder = os.open(path.parent, FOLDER)
    except OSError as error:
        return judged(path, name, error, ours=False)
    try:
        return write(path, text, name, folder, home)
    finally:
        os.close(folder)


def unheard(_number: int, _frame: object) -> None:
    """Hear a signal and do nothing, as a build already stopping does with one more."""


def stopped(number: int, _: object) -> None:
    """End a build a signal stops as one that exits, and then as the signal ends a program.

    It first stops heeding TERM and HUP, since two come close together, a
    terminal closing and a shell's word to its jobs, and a second heeded
    while the exit takes the copy away would leave the copy. Each is heard
    and dropped, not set ignored, since Python says a line of its own of a
    signal it took in and then finds ignored. The exit is what takes away
    the copy the build was making (write). Once Python has gone back
    through it, the build says in one line that it was stopped, since
    whoever started it, the home's unit among them, counts that as no
    failure and says nothing; then the signal is put back as the system
    has it and sent again, so they see a program a signal stopped. A line
    that can't be said, as on a terminal that closed, is dropped: the
    signal is sent again all the same, since an exit's code in its place
    would read as a failure.
    """
    for each in (signal.SIGTERM, signal.SIGHUP):
        signal.signal(each, unheard)

    def again() -> None:
        by = signal.Signals(number).name.removeprefix("SIG")
        with contextlib.suppress(OSError):
            print(f"home: stopped by {by} {UNFINISHED}", file=sys.stderr)
        signal.signal(number, signal.SIG_DFL)
        os.kill(os.getpid(), number)

    atexit.register(again)
    sys.exit(128 + number)


def stoppable() -> None:
    """Have TERM and HUP stop the build as stopped does, but for one it was started ignoring.

    A signal the build was started ignoring stays ignored: a switch run so
    as to outlive its terminal must not end at the home's step when that
    closes.
    """
    for each in (signal.SIGTERM, signal.SIGHUP):
        if signal.getsignal(each) != signal.SIG_IGN:
            signal.signal(each, stopped)


def gone(path: Path) -> bool:
    """Whether nothing stands at a name, a link that leads nowhere being something.

    A name that can't be looked at is taken as one something stands at, so
    whoever would take it away meets the fault there, where it is judged.
    """
    try:
        path.lstat()
    except FileNotFoundError:
        return True
    except OSError:
        return False
    return False


def current(path: Path, text: str | None) -> bool:
    """Whether a file of the home's own is already as it would be laid, so nothing is to do.

    What can't be read is not, and is left to be laid.
    """
    return gone(path) if text is None else same(path, text.encode())


def taken(path: Path, home: int) -> Passed | None:
    """Take a file of the home's own away where one stands, and give a fault passed over.

    Only where lstat finds one, since a read-only mount refuses to take away
    even what isn't there, and a home with nothing to change must touch
    nothing. It is taken away through the sites' folder, held open.
    """
    try:
        if not gone(path):
            with contextlib.suppress(FileNotFoundError):
                os.unlink(path.name, dir_fd=home)
    except OSError as error:
        return judged(path, path.name, error, "take away", ours=shared(home, home))
    return None


def lay(path: Path, text: str | None, home: int) -> Passed | None:
    """Write a file of the home's own, or take it away where there is no text.

    What stands in the sites' folder in a file's way, a folder of its name
    among them, is no fault of the machine's: it is said in one line, passed
    over and given back, for the build to end by the code it keeps for what
    sessions write, with the rest of the home written. So is a fault the
    home doesn't know. A fault of the machine's is left to end the build.
    Both go through the sites' folder, held open.
    """
    fault = taken(path, home) if text is None else write(path, text, path.name, home, home)
    if fault:
        done = "taken away" if text is None else "written"
        said = f"home: {path.name} in the sites' folder can't be {done} ({fault.why}): passed over"
        print(said, file=sys.stderr)
    return fault


def lay_all(root: Path, files: dict[str, str | None], home: int) -> list[Passed]:
    """Lay each file of the home's own in turn, and give the faults passed over.

    A name with no text is an old script, taken away only once the page that
    no longer loads it is in place. Each is laid through the sites' folder,
    held open.
    """
    barred(root, files)
    passed: list[Passed] = []
    paged = True
    for name, text in files.items():
        if text is None and not paged:
            continue
        fault = lay(root / name, text, home)
        if fault:
            passed.append(fault)
            paged = paged and name != PAGE
    return passed


def stay(passed: list[Passed]) -> None:
    """Say, of a build that passed files over, that each stays so and what builds it again.

    Nothing the path unit watches changes when what stopped a file is
    mended, so the next build is one a person starts. Where each fault is
    something standing at a name, the line says to move what is in the way,
    and never names the folder, which holds the record and every document,
    so nobody reads it as a word to empty that. Where one is not, a name too
    long, a copy taken away, a folder the account may not write or a fault
    the home doesn't know, nothing is known to be there to move, and the
    line says only that what stops each is to be mended.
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


@contextlib.contextmanager
def opened(root: Path) -> Iterator[int]:
    """Hold the sites' folder open while the home is laid through it, or end the build.

    It is opened once, before any file is laid, so the filesystem a fault of
    the machine's must be on is the one the folder was on then. One that
    can't be opened leaves nothing to lay through: that is said in one line
    and the build ends by RECORD, nothing written, but for a fault the
    machine is shown to have made, which ends the build as the machine's.
    """
    try:
        home = os.open(root, FOLDER)
    except OSError as error:
        why = judged(root, "", error, "read").why
        unopened = f"home: the sites' folder can't be opened ({why}), so nothing was written"
        print(unopened, file=sys.stderr)
        sys.exit(RECORD)
    try:
        yield home
    finally:
        os.close(home)


def founded(root: Path) -> None:
    """Make the sites' folder where there is none, or end the build where it can't be made.

    What stands at its name, or on the way to it, is no fault of the
    machine's, nor is a fault the home doesn't know: it is said in one line
    and the build ends by RECORD, nothing written. So is being refused,
    said as where it was met and as nobody's: the folder the sites' folder
    goes in is no session's to write, so the words for a folder a session
    closed would be untrue of it. A fault the machine is shown to have made
    ends the build as the machine's.
    """
    try:
        root.mkdir(parents=True, exist_ok=True)
    except OSError as error:
        if error.errno in {errno.EEXIST, errno.ENOTDIR}:
            why = "what stands there, or on the way to it, is no folder"
        elif error.errno in REFUSED:
            why = f"{error.strerror or error}, at the folder it goes in or on the way there"
        else:
            why = judged(root, "", error, "make").why
        unmade = f"home: the sites' folder can't be made ({why}), so nothing was written"
        print(unmade, file=sys.stderr)
        sys.exit(RECORD)


def restrip(path: Path, name: str, block: str, home: int) -> str | None:
    """Write a page's strip into its file where the page is there, or say why it can't be.

    The page goes by the name its row gives it. Whatever is met reading it
    is said and passed over, as is what the sessions keep from being
    written; a fault of the machine's met writing, on the filesystem of
    the sites' folder, which is held open, is left to end the build. A
    strip that would take the page past the most of one that is read isn't
    written, since no later build could then read the page.
    """
    unable = "it can't be read or written ({})"
    try:
        fresh = stripped(read(path, MOST_PAGE).decode("utf-8"), block)
    except FileNotFoundError, NotADirectoryError:
        return None
    except UnicodeDecodeError:
        return "it isn't UTF-8"
    except OSError as error:
        return unable.format(met(path, error, "read").why)
    if fresh is None:
        return "it has no skip link and no <body> on a line of its own for one to follow"
    if len(fresh.encode()) > MOST_PAGE:
        return unable.format(f"with its strip it would be larger than {MOST_PAGE >> 20} MB")
    fault = within(path, fresh, name, home)
    return unable.format(fault.why) if fault else None
