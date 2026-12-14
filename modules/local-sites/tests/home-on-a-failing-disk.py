"""Runs a program on a disk that fails it, for the cases of the home's builder.

No build can fill a disk, mount one read-only or make one fail for a test, so
this stands in for the disk at the places a program meets it, and runs the
program as it would run alone. Its first word says what fails:

- `full`: each file made is made, and the program is handed /dev/full in its
  place, so what it writes fails by the kernel's own refusal, as a write to a
  disk with no room does, and the file stands empty for the program to take
  away. Only where the system has that device; elsewhere the word is refused.
- `ACT=ERRNO`, `ACT=ERRNO:WHICH` or `ACT=ERRNO:WHICH:FOLDER`: an act fails
  by the errno named, as `make=EROFS`. The acts are `make`, opening a file
  to make it, which then isn't made; `write`, the write of a file made,
  after a good open; `open`, opening a file that isn't being made, a folder
  among them, which Python does of its own files too, so it is always said
  with WHICH; `read`, the read of any file opened to read, after a good
  open; `take`, taking a file away; `move`, moving one over another; and
  `found`, making a folder. WHICH is the one such act that fails, the
  others going through: a number, the third say, or the end of the path
  the act is on, as `read=EIO:wren/index.html`, whether the act names the
  whole path or only the file in a folder it holds open. FOLDER is the end
  of the path of a folder that, once open, answers as on another device
  than it is, as one a filesystem is mounted at does: `make=ENOSPC:8:wren`.
  Where it ends `?`, that folder can't be asked what it is on at all.
- `readonly`: the folder is on a read-only mount, as the system says it:
  nothing is the account's to write, the mount's flag says why, and every
  making, taking away and moving is refused before the system looks at what
  is there, a file that isn't there among them.
- `held=FILE`: nothing fails, and the program's first move waits, having made
  FILE.at, until FILE is there, so a second program can run whole between
  the first's making of a copy and its moving of it.

Whatever else the program does goes through as ever.

usage: home-on-a-failing-disk.py <full|ACT=ERRNO[:WHICH[:FOLDER]]|readonly|held=FILE>
<program> [...]
"""

import errno
import io
import os
import runpy
import sys
import time
from pathlib import Path
from types import SimpleNamespace
from typing import IO, TYPE_CHECKING, Any, Self
from unittest import mock

if TYPE_CHECKING:
    from collections.abc import Callable

USAGE = (
    "usage: home-on-a-failing-disk.py <full|ACT=ERRNO[:WHICH[:FOLDER]]|readonly|held=FILE>"
    " <program> [...]"
)
ACTS = ("make", "write", "open", "read", "take", "move", "found")
# The system's own ways, which whatever isn't failing still goes by.
OPEN, UNLINK, REPLACE, STATVFS, ACCESS = os.open, os.unlink, os.replace, os.statvfs, os.access
MKDIR, FSTAT = os.mkdir, os.fstat
# Python's own way of opening a file, by whatever words its caller hands it.
BY_PYTHON: Callable[..., IO[Any]] = io.open
# The device every write to fails as a write to a disk with no room, where a system has one.
FULL = Path("/dev/full")
# How long a held move waits to be let go, in seconds, before it goes on alone.
HELD = 30.0

type Named = str | os.PathLike[str]


class Failing:
    """A file opened well whose every read and write fails, as a failing disk's does."""

    def __init__(self, file: IO[Any], fault: OSError) -> None:
        """Keep the file, to close it, and the fault each read and write fails by."""
        self.file, self.fault = file, fault

    def __enter__(self) -> Self:
        """Give itself, as a file does."""
        return self

    def __exit__(self, *_: object) -> None:
        """Close the file, as a file does."""
        self.file.close()

    def fileno(self) -> int:
        """Give the file's number, for whoever asks what it is."""
        return self.file.fileno()

    def read(self, *_: object) -> bytes:
        """Fail the read."""
        raise self.fault

    def write(self, *_: object) -> int:
        """Fail the write."""
        raise self.fault


class Disk:
    """The disk a program runs on, failing as its word says."""

    def __init__(self, word: str) -> None:
        """Read the word: what fails, by which errno, and which one such act where it says."""
        act, _, how = word.partition("=")
        fault, _, rest = how.partition(":")
        self.which, _, self.apart = rest.partition(":")
        self.act, self.fault, self.held = act, 0, Path(how) if act == "held" else None
        if act in ACTS and isinstance(getattr(errno, fault, None), int):
            self.fault = getattr(errno, fault)
        elif word == "readonly":
            self.fault = errno.EROFS
        elif not (self.held or (word == "full" and FULL.exists())):
            sys.exit(USAGE)
        # How many of the act there have been, and each file open, by its number.
        self.met, self.files = 0, dict[int, tuple[str, bool]]()

    def due(self, act: str, path: Named) -> OSError | None:
        """Give the fault an act on a path is to fail by, or None where it goes through."""
        mounted = self.act == "readonly" and act in {"make", "take", "move"}
        if act != self.act and not mounted:
            return None
        self.met += 1
        named = os.fspath(path)
        if self.which and self.which != str(self.met) and not named.endswith(self.which):
            return None
        return OSError(self.fault, os.strerror(self.fault), named)

    def open(self, path: Named, flags: int, mode: int = 0o777, *, dir_fd: int | None = None) -> int:
        """Open a file as the system does, but for one being made on a disk that fails that."""
        making = bool(flags & os.O_CREAT)
        if fault := self.due("make" if making else "open", path):
            raise fault
        if making and self.act == "full":
            os.close(OPEN(path, flags, mode, dir_fd=dir_fd))
            return OPEN(FULL, os.O_WRONLY)
        file = OPEN(path, flags, mode, dir_fd=dir_fd)
        self.files[file] = os.fspath(path), making
        return file

    def fstat(self, file: int) -> os.stat_result | SimpleNamespace:
        """Say what an open file is, but of the folder the word sets apart.

        That one answers as on another device, or fails the asking where the word says so.
        """
        found = FSTAT(file)
        path, _ = self.files.get(file, ("", False))
        if not self.apart or not path.endswith(self.apart.removesuffix("?")):
            return found
        if self.apart.endswith("?"):
            raise OSError(errno.EIO, os.strerror(errno.EIO), path)
        return SimpleNamespace(st_dev=found.st_dev + 1, st_mode=found.st_mode)

    def found(self, path: Named, mode: int = 0o777) -> None:
        """Make a folder as the system does, on a disk that may fail that."""
        if fault := self.due("found", path):
            raise fault
        MKDIR(path, mode)

    def by_python(self, file: int | Named, mode: str = "r", *more: object) -> IO[Any] | Failing:
        """Open a file as Python does, and hand back one that fails where its act is due."""
        opened = BY_PYTHON(file, mode, *more, opener=self.open)
        path, making = self.files.pop(opened.fileno(), (str(file), False))
        act = "write" if making else "read" if "r" in mode and "+" not in mode else ""
        fault = self.due(act, path) if act else None
        return Failing(opened, fault) if fault else opened

    def take(self, path: Named, *, dir_fd: int | None = None) -> None:
        """Take a file away as the system does, on a disk that may fail that."""
        if fault := self.due("take", path):
            raise fault
        UNLINK(path, dir_fd=dir_fd)

    def move(self, path: Named, onto: Named, **folders: int | None) -> None:
        """Move a file over another as the system does, once let go, where that doesn't fail.

        The folders are the open ones the two are named in, where they are.
        """
        if self.held:
            self.held.with_name(self.held.name + ".at").touch()
            until = time.monotonic() + HELD
            while not self.held.exists() and time.monotonic() < until:
                time.sleep(0.01)
            self.held = None
        if fault := self.due("move", onto):
            raise fault
        REPLACE(path, onto, **folders)

    def access(self, path: Named, mode: int) -> bool:
        """Say whether a path is the account's, which nothing on a read-only mount is to write."""
        if self.act == "readonly" and mode & os.W_OK:
            return False
        return ACCESS(path, mode)

    def statvfs(self, path: Named) -> SimpleNamespace:
        """Say how a path's mount is mounted, as read-only where the word says so."""
        found = STATVFS(path)
        flag = found.f_flag | (os.ST_RDONLY if self.act == "readonly" else 0)
        return SimpleNamespace(f_flag=flag)


if __name__ == "__main__":
    if not sys.argv[2:]:
        sys.exit(USAGE)
    disk = Disk(sys.argv[1])
    # The program is handed its own words and finds what it imports beside itself.
    sys.argv = sys.argv[2:]
    sys.path[0] = str(Path(sys.argv[0]).parent)
    # Each way a program meets its disk: the system's calls, and Python's own opening.
    by_system = mock.patch.multiple(
        os,
        open=disk.open,
        unlink=disk.take,
        replace=disk.move,
        access=disk.access,
        statvfs=disk.statvfs,
        mkdir=disk.found,
        fstat=disk.fstat,
    )
    with by_system, mock.patch.object(io, "open", disk.by_python):
        runpy.run_path(sys.argv[0], run_name="__main__")
