"""Where a run's machines lie, and what a run that begins does there.

The driver lays each machine's disks, 3 to 10 GB each, under the runtime
folder it is given, so run-subtests gives it one from here: outside a Nix
build on a disk, in the person's cache folder, never in their own runtime
folder, which is memory that every program of theirs writes to. A cloud
room's, 38 GB, filled with machines' disks on 18 December 2026, and each
program writing there failed. `runtime_folder` gives the folder; the rest
is what it stands on: which folder is a disk's, whose lock says a run is
live, what ended runs and kept machines are cleared, and the statuses a
run that can't begin ends with. run-subtests.nix puts this beside the
program as a module of its Python, and its tests are
run-subtests-folder-test.py.
"""

import contextlib
import fcntl
import hashlib
import os
import re
import shutil
import stat
import sys
import tempfile
import time
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Iterator

# The driver puts its network switch's socket a few names under
# XDG_RUNTIME_DIR, and a socket's path can't pass 108 bytes, so a folder
# longer than this holds no run's runtime folder. A run's folder adds 13
# bytes to it at most, its slash counted, kept machines' as a run's, so the
# driver's own names begin at byte 54 at the latest.
LONGEST_RUNTIME_BASE = 40

# The folder that holds every run's runtime folder outside a Nix build, by
# its name in the person's cache folder. A machine's disks are 3 to 10 GB
# each, and the person's runtime folder is memory that every program of
# theirs writes to: a cloud room's, 38 GB, filled with machines' disks on
# 18 December 2026, and each program writing there failed.
STATE = "run-subtests"
# Where that folder goes when the cache folder can't hold it, with the
# person's number after its name: the temporary folder a reboot keeps,
# which is a disk where /tmp may be memory. The disk guard clears what is
# left in /var/tmp but passes over a name ending in the person's number
# (modules/disk-guard/src/temp.rs, leftovers), so it takes no live machines.
ELSEWHERE = Path("/var/tmp")  # noqa: S108 the folder made there is the person's alone
# Where a build's run lies when the build's own temporary folder is too
# long for the driver's sockets, and the tests' stand-ins when theirs is
# (conftest.py). All may write there, and each makes its folder with mkdtemp.
SHORT_TEMP = "/tmp"  # noqa: S108 mkdtemp makes there a folder only its owner can enter
# The mounts as Linux lists them, where a line's words name its mount
# point, and the filesystems among them that keep their files in memory.
MOUNTS = Path("/proc/self/mountinfo")
MOUNT_POINT = 4
IN_MEMORY = frozenset({"tmpfs", "ramfs"})
# The room a run's machines need free on that disk before they boot.
LEAST_FREE = 30 * 2**30
# How long kept machines stay with nothing writing them, in seconds.
KEPT_FOR = 7 * 24 * 60 * 60
# The file in a check's kept machines' folder that names the check, and the
# most of it that is read.
CHECK = "check"
LONGEST_CHECK = 200

# What a run asked for is refused with, as sysexits.h numbers it.
USAGE = 64
# What a run ends with whose kept machines another run holds, one that found
# no folder on a disk to run in, and one this machine has no room for now.
# None is a failure, as run-subtests.py's FAILED says. The last is the status a program
# ends with to be started on another machine instead, where it is run with
# needs (mycelium/protocol/the-socket.md), which room is and kept machines
# aren't: those are on this machine alone.
HELD = 69
NOWHERE = 73
LATER = 75

# What a check's name may hold to be said as one from a file anything may
# have written: no control byte, and nothing a terminal reads as its own.
CHECK_NAME = re.compile(r"[A-Za-z0-9._-]+")


class CantBeginError(Exception):
    """A run that can't begin: why, and the status it ends with."""

    def __init__(self, why: str, status: int) -> None:
        """Keep why it can't begin, and its status."""
        super().__init__(why)
        self.status = status


def in_a_build() -> bool:
    """Say whether this runs inside a Nix build.

    A build is given its folder as NIX_BUILD_TOP, and so is a shell made
    from a build's environment, as the dev shell is, which is told it is one.
    """
    return "NIX_BUILD_TOP" in os.environ and "IN_NIX_SHELL" not in os.environ


def in_memory(folder: Path) -> bool:
    """Say whether the folder, made yet or not, lies on a filesystem kept in memory.

    It lies on the mount whose point is nearest above it, the last mounted
    there. Where the mounts can't be read this is no Linux, and neither a
    home nor /var/tmp is memory.
    """
    try:
        mounts = MOUNTS.read_text()
    except OSError:
        return False
    where = Path(os.path.realpath(folder))
    kind, depth = "", 0
    for line in mounts.splitlines():
        mount, _, filesystem = line.partition(" - ")
        fields = mount.split()
        if len(fields) <= MOUNT_POINT or not filesystem:
            continue
        # A space in a mount point is written as its octal number.
        named = fields[MOUNT_POINT]
        point = Path(re.sub(r"\\([0-7]{3})", lambda code: chr(int(code[1], 8)), named))
        if where.is_relative_to(point) and len(point.parts) >= depth:
            kind, depth = filesystem.split()[0], len(point.parts)
    return kind in IN_MEMORY


def unfit(folder: Path) -> str | None:
    """Make the folder to hold runs' folders, or say why it can't hold them."""
    if not folder.is_absolute():
        return "names no folder, with no home to find it in"
    if len(os.fsencode(folder)) > LONGEST_RUNTIME_BASE:
        return f"is longer than {LONGEST_RUNTIME_BASE} bytes, too long for the driver's sockets"
    if in_memory(folder):
        return "is kept in memory, which machines' disks would fill"
    try:
        folder.mkdir(mode=0o700, parents=True, exist_ok=True)
        # Not followed, so a link another put where the folder goes isn't taken for it.
        owner = folder.lstat().st_uid
    except OSError as error:
        return f"can't be made ({error.strerror})"
    return None if owner == os.getuid() else "is another's"


def disk_folder() -> Path:
    """Give the folder on a disk that holds runs' folders, made if it wasn't.

    It is the person's cache folder's, or where that is too long or kept in
    memory, one under /var/tmp, said; where neither can hold them the run is
    refused, saying why of each, rather than laid in memory.
    """
    cache = os.environ.get("XDG_CACHE_HOME", "")
    home = Path(cache) if Path(cache).is_absolute() else Path("~/.cache").expanduser()
    passed: list[str] = []
    for folder in (home / STATE, ELSEWHERE / f"{STATE}-{os.getuid()}"):
        why = unfit(folder)
        if why is None:
            if passed:
                print(
                    f"run-subtests: {passed[0]}, so machines are laid in {folder}",
                    file=sys.stderr,
                )
            return folder
        passed.append(f"{folder} {why}")
    message = (
        f"no folder on a disk can hold a run's machines, so nothing ran: {'; '.join(passed)}; "
        "name a short folder on a disk as XDG_CACHE_HOME"
    )
    raise CantBeginError(message, NOWHERE)


def held(folder: Path) -> int | None:
    """Take the folder's lock, or give None when it isn't this run's to take.

    The lock is the kernel's, on the folder itself held open, so it is let
    go when its holder ends however it ends, it can't be taken away apart
    from the folder, and it holds across what each session can see of the
    others' processes, as a look for a living process doesn't. It holds on
    one machine only, so the folders are no place two machines share. A
    live run holds its own; a folder that is gone, a link or closed to this
    account is left to whoever's it is.
    """
    try:
        lock = os.open(folder, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
    except OSError:
        return None
    try:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except OSError:
        os.close(lock)
        return None
    return lock


def on_disk(folder: Path) -> tuple[int, float]:
    """Give the bytes the folder takes on its disk, and the seconds since it was written.

    It was written when any file in it last was, or where it holds none,
    when the folder itself was.
    """
    taken = 0
    written = [folder.stat().st_mtime]
    for parent, _, files in os.walk(folder):
        for name in files:
            with contextlib.suppress(OSError):
                found = (Path(parent) / name).lstat()
                taken += found.st_blocks * 512
                written.append(found.st_mtime)
    return taken, time.time() - max(written[1:] or written)


def gigabytes(taken: int) -> str:
    """Say a count of bytes in gigabytes, or in megabytes under one."""
    return f"{taken / 2**30:.1f} GB" if taken >= 2**30 else f"{taken // 2**20} MB"


def long_ago(seconds: float) -> str:
    """Say a time past in whole days, or in hours within the first day."""
    for unit, length in (("day", 24 * 60 * 60), ("hour", 60 * 60)):
        count = int(seconds // length)
        if count:
            return f"{count} {unit}{'' if count == 1 else 's'}"
    return "under an hour"


def take_stock(base: Path, mine: Path | None) -> None:
    """Remove what ended runs left in the base, and say what kept machines it holds.

    `mine` is the kept machines this run is about to use, which stay.
    """
    for folder in sorted(base.iterdir()):
        if folder.is_symlink() or not folder.is_dir():
            continue
        # A folder that goes as it is looked at, as an ending run's does, or
        # one this account can't read, holds no run up: it stays, said.
        try:
            if folder.name.startswith("run."):
                clear_ended(folder)
            elif folder.name.startswith("vm."):
                say_kept(folder, mine=folder == mine)
        except OSError as error:
            print(
                f"run-subtests: {folder} couldn't be looked over ({error.strerror}), so it stays",
                file=sys.stderr,
            )


def clear_ended(folder: Path) -> None:
    """Remove a run's folder when its run has ended, saying so.

    One whose lock nobody holds was left by a run that ended without
    removing it, as one killed does, and a disk doesn't forget it at a
    reboot as memory did.
    """
    lock = held(folder)
    if lock is None:
        return
    try:
        taken, _ = on_disk(folder)
        print(
            f"run-subtests: removing {folder}, {gigabytes(taken)} left by a run that ended "
            "without removing it",
            file=sys.stderr,
        )
        shutil.rmtree(folder, ignore_errors=True)
    finally:
        os.close(lock)


def kept_folder(base: Path, check: str) -> Path:
    """Give the folder in the base that a check's kept machines live in.

    It is named for a digest of the check's name, so it is as short as a
    run's, 12 bytes, whatever the check is called: a check's name runs to
    75 bytes, which after the base would take a socket's path past what one
    may be. The file CHECK inside says whose it is.
    """
    return base / f"vm.{hashlib.sha256(check.encode()).hexdigest()[:9]}"


def kept_for(folder: Path) -> str:
    """Give the check whose kept machines the folder holds, or its own name if it names none.

    Anything the person runs can write in the cache folder, so the name is
    read only from a plain file, never through a link or from a pipe that
    would hold the run, a short way in, and said only if it reads as a name.
    """
    try:
        named = os.open(folder / CHECK, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    except OSError:
        return folder.name
    try:
        if not stat.S_ISREG(os.fstat(named).st_mode):
            return folder.name
        name = os.read(named, LONGEST_CHECK).decode(errors="replace").strip()
    except OSError:
        return folder.name
    finally:
        os.close(named)
    return name if CHECK_NAME.fullmatch(name) else folder.name


def say_kept(folder: Path, *, mine: bool) -> None:
    """Say what a check's kept machines take and when they were last written.

    They are removed once nothing has written them for seven days, so none
    stays for good; but never those a live run holds, nor this run's own.
    """
    lock = None if mine else held(folder)
    try:
        taken, since = on_disk(folder)
        said = (
            f"run-subtests: {kept_for(folder)}'s kept machines take "
            f"{gigabytes(taken)}, last written {long_ago(since)} ago"
        )
        if lock is None or since <= KEPT_FOR:
            print(
                f"{said}; they are removed once nothing has written them for seven days ({folder})",
                file=sys.stderr,
            )
            return
        print(f"{said}, so they are removed ({folder})", file=sys.stderr)
        shutil.rmtree(folder, ignore_errors=True)
    finally:
        if lock is not None:
            os.close(lock)


def begun(base: Path, check: str, *, keep: bool, boots: bool) -> tuple[Path, int]:
    """Give a run its folder in the base, and the lock it holds on it until it ends.

    One run at a time takes stock of the base and makes its folder, so none
    removes a folder another has made and not yet locked.
    """
    try:
        stock = os.open(base, os.O_RDONLY | os.O_DIRECTORY)
    except OSError as error:
        message = f"{base} can't be opened ({error.strerror}), so nothing ran"
        raise CantBeginError(message, NOWHERE) from error
    try:
        try:
            fcntl.flock(stock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except OSError:
            # Another run may be removing gigabytes; the wait is said, not silent.
            print(
                f"run-subtests: waiting for another run to finish looking over {base}",
                file=sys.stderr,
            )
            fcntl.flock(stock, fcntl.LOCK_EX)
        mine = kept_folder(base, check) if keep else None
        take_stock(base, mine)
        free = shutil.disk_usage(base).free
        if boots and free < LEAST_FREE:
            message = (
                f"{base}'s disk has {gigabytes(free)} free, and a run's machines boot only "
                f"with {gigabytes(LEAST_FREE)} free there, so nothing ran; free room on "
                "that disk, or name a folder on a disk with room as XDG_CACHE_HOME"
            )
            raise CantBeginError(message, LATER)
        if mine is None:
            # A name no kept machines' folder has, whatever the check is called.
            folder = Path(tempfile.mkdtemp(prefix="run.", dir=base))
        else:
            folder = mine
            folder.mkdir(mode=0o700, exist_ok=True)
        lock = held(folder)
        if lock is None:
            message = f"another run holds {check}'s kept machines now ({folder}), so nothing ran"
            raise CantBeginError(message, HELD)
        if mine is not None and not (mine / CHECK).exists():
            (mine / CHECK).write_text(f"{check}\n")
        return folder, lock
    finally:
        os.close(stock)


@contextlib.contextmanager
def runtime_folder(
    check: str, *, keep: bool, boots: bool
) -> Iterator[tuple[Path, tuple[int, ...]]]:
    """Give a short runtime folder for one run, on a disk outside a Nix build.

    Outside a build it is in `disk_folder`'s folder, which holds no run with
    under 30 GB free unless the run boots nothing, as a listing doesn't. Kept
    machines live there in one named for the check, as `kept_folder` names
    it, so the check's next run finds them, until nothing has written them
    for seven days. Otherwise each run has a new one, `run.` and eight
    letters, gone when the run ends, or when the next run begins if this one
    is killed. With the folder comes its lock, for the driver to hold too:
    a driver that outlives this program, as one does whose run is stopped
    by a signal to this alone, keeps its folder until it ends.

    Inside a build nothing of that holds: the folder is a new one under the
    build's own TMPDIR, as short as the build's folder is, or under /tmp,
    gone when the run ends, with no lock, and a build keeps no machines.
    """
    if in_a_build():
        if keep:
            message = "a Nix build keeps no machines"
            raise CantBeginError(message, USAGE)
        # A Nix build has no runtime folder and maybe no /tmp, but a short TMPDIR.
        build = os.environ.get("TMPDIR", "")
        fallback = build if 0 < len(build) <= LONGEST_RUNTIME_BASE else SHORT_TEMP
        folder = Path(tempfile.mkdtemp(prefix="vm.", dir=fallback))
        try:
            yield folder, ()
        finally:
            shutil.rmtree(folder, ignore_errors=True)
        return
    folder, lock = begun(disk_folder(), check, keep=keep, boots=boots)
    try:
        yield folder, (lock,)
    finally:
        # Removed before its lock is let go, so a run beginning that meets it
        # half gone finds it held, and leaves it.
        if not keep:
            shutil.rmtree(folder, ignore_errors=True)
        os.close(lock)
