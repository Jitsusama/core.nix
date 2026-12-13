"""Runs a program on a disk that fails it, for the cases of the home's builder.

No build can fill a disk or mount one read-only for a test, so this stands in
for the disk at the one place a program meets it, where it opens a file to make
it, and runs the program as it would run alone. With `full`, the file is made
and the program is handed /dev/full in its place, so what it writes fails as
the kernel fails a write to a disk with no room, and the file stands empty for
the program to clear away; a system with no /dev/full, as a Mac, makes the file
and then fails its making as with no room, which leaves the program the same
to clear. With an errno's name, EROFS or EIO say, the making itself fails by
it. Whatever else the program opens is opened as ever.

usage: home-on-a-failing-disk.py <full|ERRNO> <program> [<argument> ...]
"""

import errno
import functools
import io
import os
import runpy
import sys
from pathlib import Path
from unittest import mock

USAGE = "usage: home-on-a-failing-disk.py <full|ERRNO> <program> [<argument> ...]"
# The system's own way of opening a file, which a file that isn't being made still goes by.
OPEN = os.open
# The device every write to fails as a write to a disk with no room, where a system has one.
FULL = Path("/dev/full")


def made(how: str, path: str | os.PathLike[str], flags: int, mode: int = 0o777) -> int:
    """Open a file as the system does, but for one being made, which meets the failing disk."""
    if not flags & os.O_CREAT:
        return OPEN(path, flags, mode)
    fault: int = errno.ENOSPC if how == "full" else getattr(errno, how)
    if how == "full":
        os.close(OPEN(path, flags, mode))
        if FULL.exists():
            return OPEN(FULL, os.O_WRONLY)
    raise OSError(fault, os.strerror(fault), os.fspath(path))


if __name__ == "__main__":
    if not sys.argv[2:]:
        sys.exit(USAGE)
    disk = functools.partial(made, sys.argv[1])
    # The program is handed its own words and finds what it imports beside itself.
    sys.argv = sys.argv[2:]
    sys.path[0] = str(Path(sys.argv[0]).parent)
    # Both ways a program opens a file: by the system's call, and by Python's own.
    by_python = functools.partial(io.open, opener=disk)
    with mock.patch.object(os, "open", disk), mock.patch.object(io, "open", by_python):
        runpy.run_path(sys.argv[0], run_name="__main__")
