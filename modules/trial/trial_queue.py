"""The queue heavy work waits in: a few at once on the machine, and none while it is loaded.

A session or a test run builds and tests in a tree, which a shared machine bears only a few
of. Each takes a turn before it starts: one of a few places, held by a lock on a file every
trial of this account shares, so two trials run no more between them than the one that
allows more may. A turn isn't given while the machine's one-minute load or the disk its work
lies on is over what the trial allows. Work that waits past the trial's patience, or is
still waiting when the run is told to stop, is left unmade for the next run, never set
aside, since nothing was wrong with it. Its patience is counted only while this run holds no
place itself: until then the load it waits on may be this run's own.
"""

from __future__ import annotations

import fcntl
import os
import shutil
import tempfile
import threading
import time
from contextlib import contextmanager
from pathlib import Path
from typing import TYPE_CHECKING

from trial_says import note

if TYPE_CHECKING:
    from collections.abc import Iterator

    from trial_work import Heavy

# How long a wait sleeps before it looks at the machine again.
LOOK_SECONDS = float(os.environ.get("TRIAL_LOOK_SECONDS", "15"))
# Set when the run is told to stop: nothing waiting starts, and sessions under way are ended.
STOP = threading.Event()
# The places this run holds itself, whose work is part of the load a waiting step sees.
HOLDS: list[int] = []


class HeldError(Exception):
    """Heavy work that waited past the trial's patience, with what it waited on."""


def places() -> Path:
    """Give the folder whose files are the places heavy work holds, the account's alone.

    Where the account has no runtime folder, as on a Mac or under cron, it is one under the
    temporary folder named for the account, which another account's must not stand in for.
    So it is where the runtime folder has gone, as it does at the account's last logout
    under a run left to outlive it.
    """
    runtime = os.environ.get("XDG_RUNTIME_DIR")
    spare = Path(tempfile.gettempdir()) / f"trial-heavy-{os.getuid()}"
    folder = Path(runtime) / "trial-heavy" if runtime else spare
    try:
        try:
            folder.mkdir(mode=0o700, parents=True, exist_ok=True)
        except OSError:
            folder = spare
            folder.mkdir(mode=0o700, parents=True, exist_ok=True)
    except OSError as failed:
        why = f"{folder} can't be made, so no place is taken in it: {failed}"
        raise HeldError(why) from failed
    if folder.is_symlink() or folder.stat().st_uid != os.getuid():
        why = f"{folder} isn't this account's own folder, so no place is taken in it"
        raise HeldError(why)
    return folder


def busy(heavy: Heavy) -> str:
    """Say what the machine is too busy with for heavy work to start, nothing where it isn't."""
    load = os.getloadavg()[0]
    if load > heavy.load_most:
        return f"the one-minute load is {load:.0f}, over {heavy.load_most:.0f}"
    heavy.work.mkdir(parents=True, exist_ok=True)
    disk = shutil.disk_usage(heavy.work)
    used = 100 * disk.used / disk.total
    if used > heavy.disk_percent_most:
        return f"the disk is {used:.0f}% full, over {heavy.disk_percent_most:.0f}%"
    return ""


def _place(heavy: Heavy) -> int | None:
    """Take a free place, giving the open file that holds it, or none where all are taken."""
    for number in range(heavy.at_once):
        # Nothing is ever written to a place, and a link laid where one lies isn't followed.
        flags = os.O_RDWR | os.O_CREAT | os.O_NOFOLLOW
        file = os.open(places() / f"place-{number}", flags, 0o600)
        try:
            fcntl.flock(file, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            os.close(file)
            continue
        return file
    return None


@contextmanager
def turn(heavy: Heavy, label: str) -> Iterator[None]:
    """Hold a place for heavy work once the machine can bear it, or give up past patience."""
    began = time.monotonic()
    said = ""
    while True:
        if STOP.is_set():
            why = "the run was stopped before it began"
            raise HeldError(why)
        why = busy(heavy)
        file = None if why else _place(heavy)
        if file is not None:
            break
        if why and HOLDS:
            began = time.monotonic()
        why = why or f"{heavy.at_once} heavy runs are under way on this machine"
        if time.monotonic() - began >= heavy.hold_minutes * 60:
            raise HeldError(why)
        if why != said:
            note(f"{label} waits: {why}")
            said = why
        # A run told to stop is heard at once, not at the next look.
        STOP.wait(LOOK_SECONDS)
    HOLDS.append(file)
    try:
        yield
    finally:
        # Closing the file gives the place up, as its lock goes with it.
        HOLDS.remove(file)
        os.close(file)
