"""The queue heavy work waits in: a few at once on the machine, and none while it is loaded.

A session or a test run builds and tests in a tree, which a shared machine bears only a few
of. Each takes a turn before it starts: one of a few places, held by a lock on a file every
trial of this account shares, so two trials run no more between them than one may. A turn
isn't given while the machine's one-minute load or the disk its work lies on is over what the
trial allows; work that waits past the trial's patience is left unmade for the next run,
never set aside, since nothing was wrong with it.
"""

from __future__ import annotations

import fcntl
import os
import shutil
import tempfile
import time
from contextlib import contextmanager
from pathlib import Path
from typing import TYPE_CHECKING

from trial_says import note

if TYPE_CHECKING:
    from collections.abc import Iterator
    from typing import IO

    from trial_work import Heavy

# How long a wait sleeps before it looks at the machine again.
LOOK_SECONDS = float(os.environ.get("TRIAL_LOOK_SECONDS", "15"))


class HeldError(Exception):
    """Heavy work that waited past the trial's patience, with what it waited on."""


def places() -> Path:
    """Give the folder whose files are the places heavy work holds, shared by the account."""
    runtime = os.environ.get("XDG_RUNTIME_DIR") or tempfile.gettempdir()
    folder = Path(runtime) / "trial-heavy"
    folder.mkdir(parents=True, exist_ok=True)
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


def _place(heavy: Heavy) -> IO[str] | None:
    """Take a free place, giving the open file that holds it, or none where all are taken."""
    for number in range(heavy.at_once):
        file = (places() / f"place-{number}").open("w")
        try:
            fcntl.flock(file, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            file.close()
            continue
        return file
    return None


@contextmanager
def turn(heavy: Heavy, label: str) -> Iterator[None]:
    """Hold a place for heavy work once the machine can bear it, or give up past patience."""
    began = time.monotonic()
    said = ""
    while True:
        why = busy(heavy)
        file = None if why else _place(heavy)
        if file is not None:
            break
        why = why or f"{heavy.at_once} heavy runs are under way on this machine"
        if time.monotonic() - began >= heavy.hold_minutes * 60:
            raise HeldError(why)
        if why != said:
            note(f"{label} waits: {why}")
            said = why
        time.sleep(LOOK_SECONDS)
    try:
        yield
    finally:
        # Closing the file gives the place up, as its lock goes with it.
        file.close()
