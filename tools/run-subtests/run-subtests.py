"""Run some of a VM test's subtests, in seconds rather than minutes.

A VM test's driver builds in seconds once its machines are built. Every VM
test hands its tests to pytest inside the driver (tests/lib/vm_pytest.py),
so this builds the check's driver and runs its script in a runtime folder of
its own, so two runs at once don't share the driver's network switch or
machine state, with pytest told which tests to pick. That folder holds the
machines' disks, gigabytes each, so outside a Nix build it lies on a disk,
in the person's cache folder, never in their runtime folder, which is
memory: `runtime_folder` says where, what a run that begins removes from
it, and when it refuses to begin.

    run-subtests [options] <check> [<words>...]

Each test whose name holds any of the words runs, a word's spaces read as
underscores, after only the fixtures it asks for. With none, pytest lists
the tests, which boots nothing, and it says it ran none, since it still exits
0. The pictures are kept in the folder it prints at the end. A check whose
script doesn't hand its tests to pytest is refused, as having none to pick.

With --there, all of it is built elsewhere: nix-offload builds the flake's
`subtests` for the check and words where the VM can run (subtests.nix),
which runs this same program on the check's driver there, and copies the
pictures back. An nix-offload that can't take that runs it here.

A check the net holds in quarantine on origin's main (its own file in
tools/merge-net/quarantine/, or the one file it was) still runs, but its failure is said and
blocks nothing: the run exits 0. An entry naming subtests excuses only a run
built elsewhere whose every failed subtest it names, as the net judges one.
A test may have several entries, each owned by the PR that broke what it
lists, and they are read together, each failure said with its own owner.
"""

import argparse
import ast
import contextlib
import fcntl
import hashlib
import json
import os
import platform
import re
import shlex
import shutil
import stat
import subprocess
import sys
import tempfile
import time
from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING, NamedTuple, cast

if TYPE_CHECKING:
    from collections.abc import Iterable, Iterator, Sequence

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
# None is a failure, as FAILED says. The last is the status a program
# ends with to be started on another machine instead, where it is run with
# needs (mycelium/protocol/the-socket.md), which room is and kept machines
# aren't: those are on this machine alone.
HELD = 69
NOWHERE = 73
LATER = 75

# What a run that ran and failed exits with: pytest's and nix's own failure,
# and Nix's for a build that failed. Anything else, such as nix-offload's 75
# when no builder took it, means nothing ran, so nothing failed that a
# quarantine could excuse: between 01:30 and 04:15 on 8 November runs that
# never ran read as passing.
FAILED = frozenset({1, 100})

# What a word may hold to be matched against a pytest test's name, as
# pytest's -k reads a name, so no word is read as more of the expression.
KEYWORD = re.compile(r"[A-Za-z0-9_ -]+")
# What a check's name may hold to be said as one from a file anything may
# have written: no control byte, and nothing a terminal reads as its own.
CHECK_NAME = re.compile(r"[A-Za-z0-9._-]+")
# The words -k reads as its own, which a word may not be alone.
OPERATORS = frozenset({"and", "or", "not"})

# What subtests.nix says of a check that isn't a VM test, and so has no
# subtests: its evaluation fails, which must never read as the check failing.
NOT_A_VM_TEST = "isn't a VM test, so it has no subtests"
# What this program says, inside the build too, of a VM test whose script
# doesn't hand its tests to pytest: that build fails having run no test, which
# must never read as the check failing either.
NOT_HANDED_TO_PYTEST = "doesn't hand its tests to pytest"
# Either refusal, read from what the build elsewhere said.
REFUSALS = (NOT_A_VM_TEST, NOT_HANDED_TO_PYTEST)

# What nix-offload says of subtests that passed at the commit already, naming
# the folder it kept them in (its main.rs, Kept::unpassed), which it copies
# nothing from when it's the folder asked for. It opens a line of its own, so
# a build's log, whose lines open with the build's name, can't say it.
SERVED = re.compile(
    r"nix-offload: these subtests passed at \S+ already, so they "
    r"aren't run again; their pictures are copied from (?P<kept>.+), and "
    r"`(?P<forget>nix-offload passed forget \S+)` has them run again"
)

# The main the net's quarantine list is read from, so a branch can't
# quarantine its own failure.
MAIN = "refs/remotes/origin/main"
# The program reading that list as every Rust reader does, with their rule
# and their parser (modules/quarantine-list), which run-subtests.nix puts in
# place of this word as it builds the tool, so no copy of either is kept here.
QUARANTINE_AT = "@quarantineAt@"

# A failed pytest test as a build's log says it, read as merge-net's
# subtests.rs reads it: by its function's name, its parameters dropped,
# FAILED or, for one that erred in a fixture, ERROR, and only at the start
# of pytest's own line, past what Nix puts before it, so a guest's echoed
# FAILED names none.
FAILED_TEST = re.compile(r"(?:\s*> |[^ ]+?> )?(?:FAILED|ERROR) \S*::(test_\w+)")

# A test pytest collects as its quiet listing says it, by its file and,
# past the first `::`, its name, parameters and all, which may hold a space,
# as `test_typed[the password]` does.
COLLECTED = re.compile(r"\S+?\.py::(?P<test>\S.*)")
# What pytest is told to list a check's tests with, booting nothing.
LISTING = "--collect-only --quiet"


@dataclass(frozen=True)
class Options:
    """What the command line asked for."""

    check: str
    words: list[str]
    flake: str
    out: Path | None
    interactive: bool
    keep_machine_state: bool
    driver: Path | None = None
    there: bool = False


def pytest_driven(script: str) -> bool:
    """Say whether the script hands its tests to pytest, through vm_pytest.run."""
    return any(
        isinstance(statement, ast.Expr)
        and isinstance(statement.value, ast.Call)
        and isinstance(statement.value.func, ast.Attribute)
        and isinstance(statement.value.func.value, ast.Name)
        and statement.value.func.value.id == "vm_pytest"
        and statement.value.func.attr == "run"
        for statement in ast.parse(script).body
    )


def selecting(words: Sequence[str]) -> str:
    """Give the pytest options that pick the tests whose names hold any of the words.

    A test's name is its function's, so a word's spaces are read as underscores.
    A word starting with a dash is refused wherever it stands, since as the
    first pytest would take it for an option of its own rather than -k's
    expression. A dash inside one is kept, as a parameter's id may hold one.
    """
    keywords = ["_".join(word.split()) for word in words]
    for word, keyword in zip(words, keywords, strict=True):
        if (
            not KEYWORD.fullmatch(word)
            or not keyword
            or keyword.lower() in OPERATORS
            or keyword.startswith("-")
        ):
            message = f"{word!r} can't be matched against a test's name"
            raise ValueError(message)
    return "-k " + shlex.quote(" or ".join(keywords))


def nix(*arguments: str) -> str:
    """Run nix, the one on the path, and give what it printed."""
    # The nix run is the person's own, with their settings, so it's found
    # on the path rather than pinned; what it's given is theirs too.
    return subprocess.run(  # noqa: S603
        # Found on the path, as said above, and run with the person's own words.
        ["nix", *arguments],  # noqa: S607
        check=True,
        stdout=subprocess.PIPE,
        text=True,
    ).stdout.strip()


def build_driver(flake: str, check: str) -> Path:
    """Build the check's driver, for this machine's system."""
    system = nix("eval", "--raw", "--impure", "--expr", "builtins.currentSystem")
    target = f"{flake}#checks.{system}.{check}.driver"
    print(f"building {target}", file=sys.stderr)
    return Path(nix("build", "--no-link", "--print-out-paths", target))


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
        # mkdtemp makes a new folder only its owner can enter, so /tmp is safe.
        fallback = build if 0 < len(build) <= LONGEST_RUNTIME_BASE else "/tmp"  # noqa: S108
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


def run(driver: Path, script: str, out: Path, options: Options, pytest: str = "") -> int:
    """Run the script on the driver, its pictures kept in out, pytest given those options.

    A listing given a folder, as the build for --there is, keeps the names of
    the tests pytest collects there too, for the run that asked, unless it
    is at the person's terminal, fails or names none.
    """
    with runtime_folder(
        options.check, keep=options.keep_machine_state, boots=pytest != LISTING
    ) as (runtime, locks):
        script_path = runtime / "test-script.py"
        script_path.write_text(script)
        command = [
            str(driver / "bin" / "nixos-test-driver"),
            "--test-script",
            str(script_path),
            "--output_directory",
            str(out),
        ]
        if options.interactive:
            command.append("--interactive")
        if options.keep_machine_state:
            command.append("--keep-machine-state")
        # A failing test is reported by its status, not raised.
        environment = {**os.environ, "XDG_RUNTIME_DIR": str(runtime)}
        if pytest:
            # After any the person set, so theirs hold too.
            given = os.environ.get("PYTEST_ADDOPTS", "")
            environment["PYTEST_ADDOPTS"] = f"{given} {pytest}".strip()
        # A list left from an earlier listing is never taken for this one's.
        listed = out / "subtests"
        if pytest == LISTING and options.out is not None:
            listed.unlink(missing_ok=True)
        # A listing at the person's own terminal, as -I makes one, keeps its
        # output theirs.
        if pytest != LISTING or options.out is None or options.interactive:
            # The driver is the one the check built, given the person's own words.
            return subprocess.run(  # noqa: S603
                command,
                env=environment,
                pass_fds=locks,
                check=False,
            ).returncode
        # Echoed line by line, the driver unbuffered, since the build's log
        # is the listing's only other copy, and kept only from a listing
        # that passed.
        environment["PYTHONUNBUFFERED"] = "1"
        names: list[str] = []
        # The same driver, run the same way, with its output read for the names.
        with subprocess.Popen(  # noqa: S603
            command,
            env=environment,
            pass_fds=locks,
            stdout=subprocess.PIPE,
            text=True,
            errors="replace",
        ) as running:
            for line in running.stdout or ():
                sys.stdout.write(line)
                sys.stdout.flush()
                if (found := COLLECTED.fullmatch(line.strip())) is not None:
                    names.append(found["test"])
        if running.returncode != 0:
            return running.returncode
        # pytest fails a listing that collects nothing, so one that passes
        # naming none was written in another shape, as a -v of the person's
        # own makes it, and an empty list would read as a test with none.
        if not names:
            print(
                f"run-subtests: {options.check}'s listing passed but named no test as "
                "pytest's quiet listing does, so none is kept; pytest options given as well, "
                f"such as -v, change its shape; build the whole test with {whole(options)}",
                file=sys.stderr,
            )
            return 1
        listed.write_text("".join(f"{name}\n" for name in names))
        return 0


def arguments(argv: Sequence[str]) -> Options:
    """Read what the command line asks for."""
    parser = argparse.ArgumentParser(
        prog="run-subtests",
        description="Run some of a VM test's subtests on its driver.",
    )
    parser.add_argument("check", help="the VM test, e.g. vm-desktop-starts-clean")
    parser.add_argument("words", nargs="*", help="words a subtest's name holds")
    parser.add_argument("--flake", help="the flake, . by default")
    parser.add_argument("--out", type=Path, help="where the pictures go, a new folder by default")
    parser.add_argument(
        "-I",
        "--interactive",
        action="store_true",
        help="a Python prompt once the script has run, machines up",
    )
    parser.add_argument(
        "-K",
        "--keep-machine-state",
        action="store_true",
        help="keep the machines' disks for the check's next run, seven days unwritten at most",
    )
    parser.add_argument(
        "--there",
        action="store_true",
        help="build and run it where nix-offload builds, the pictures copied back",
    )
    parser.add_argument("--driver", type=Path, help="the check's driver, already built")
    parsed = parser.parse_args(argv)
    if parsed.there and (parsed.interactive or parsed.keep_machine_state):
        parser.error("--there runs no prompt and keeps no machines")
    loaded = another_tree()
    if parsed.flake is None and loaded is not None:
        parser.error(
            f"the shell loaded is {loaded}'s, but this runs in {Path.cwd()}, whose code it "
            f"would test; cd to {loaded}, or name the one meant with --flake"
        )
    return Options(
        check=parsed.check,
        words=parsed.words,
        flake=parsed.flake or ".",
        out=parsed.out,
        interactive=parsed.interactive,
        keep_machine_state=parsed.keep_machine_state,
        driver=parsed.driver,
        there=parsed.there,
    )


def another_tree() -> Path | None:
    """Give the folder whose shell direnv loaded, when this folder isn't in it.

    `direnv exec TREE run-subtests` loads TREE's shell and stays where it is,
    so from the main checkout it tests main: on 8 November runs meant for
    branches did, and their passes were kept at main's commit.
    """
    loaded = os.environ.get("DIRENV_DIR", "").removeprefix("-")
    if not loaded:
        return None
    folder = Path(loaded).resolve()
    return None if Path.cwd().resolve().is_relative_to(folder) else folder


def nix_string(text: str) -> str:
    """Write text as a Nix string, which reads JSON's escapes but not `${`."""
    return json.dumps(text).replace("${", "\\${")


def failed_tests(lines: Iterable[str]) -> frozenset[str]:
    """Give the pytest tests a build's log says failed, by their functions' names."""
    return frozenset(
        found.group(1) for line in lines if (found := FAILED_TEST.match(line)) is not None
    )


class Offloaded(NamedTuple):
    """What nix-offload did: its status, and what its errors said."""

    status: int
    # Whether the check was refused as having no subtests to pick.
    refused: bool
    # nix-offload's word that it served a pass kept from before, naming its
    # folder and the command that has it run again.
    served: re.Match[str] | None
    # The tests the build says failed.
    failed: frozenset[str]


def there(options: Options) -> tuple[int, frozenset[str]] | None:
    """Have nix-offload build and run it elsewhere, or None when it can't.

    It gives the build's status and the tests its log says failed.

    nix-offload refuses arguments it doesn't know with USAGE, as one too old
    for --apply and --out does, and one that isn't installed can't be run.
    """
    system = nix("eval", "--raw", "--impure", "--expr", "builtins.currentSystem")
    words = " ".join(nix_string(word) for word in options.words)
    apply = f"subtests: subtests {{ check = {nix_string(options.check)}; words = [ {words} ]; }}"
    flake = options.flake
    if ":" not in flake:
        flake = str(Path(flake).resolve())
    out = options.out or Path(tempfile.mkdtemp(prefix=f"{options.check}."))
    out.mkdir(parents=True, exist_ok=True)
    # A list left in a folder used before isn't this build's, so it's moved
    # out of the way. It goes back when nix-offload wrote no list of its own,
    # so neither a failed run nor a pass kept in this very folder loses it;
    # but not beside a pass copied from elsewhere, whose kept folder's list
    # comes with it. Ctrl-C puts it back too, though beside such a copy if
    # nix-offload had begun one; a signal that ends Python unhandled, as
    # SIGTERM does, loses it. Either way a served pass is shown with the list
    # its kept folder holds now, which a later listing into that folder, of
    # another check or commit, may have replaced: nix-offload keeps no mark
    # of whose list it is.
    listed = out / "subtests"
    before = listed.read_text() if listed.exists() else None
    command = ["nix-offload", "there", "-L", "--out", str(out), "--apply", apply]
    print(f"building {options.check}'s subtests where nix-offload builds", file=sys.stderr)
    ran = None
    wrote = False
    try:
        listed.unlink(missing_ok=True)
        ran = offloaded([*command, flake, f"legacyPackages.{system}.subtests"])
    except FileNotFoundError:
        return None
    finally:
        wrote = listed.exists()
        if before is not None and not wrote and not copied(ran, out):
            listed.write_text(before)
    status, refused, served, failed = ran
    if refused:
        print(
            f"run-subtests: {options.check} has no subtests to pick; "
            f"build it whole with {whole(options)}",
            file=sys.stderr,
        )
        return USAGE, frozenset()
    if status == USAGE:
        return None
    # A listing takes no pictures; the build keeps the names it collected, so
    # one served from what's built already lists them too.
    shown = wrote or (served is not None and kept_in(served, out) and listed.exists())
    names = listed.read_text() if shown else ""
    if options.words:
        say_pictures(out, options.check)
    elif names.strip():
        print(names, end="")
    elif status == 0:
        # The build keeps a listing's names or fails, so one passing with
        # none brought back listed nothing the person can see.
        print(nameless(options, served), file=sys.stderr)
        return 1, failed
    return status, failed


def copied(ran: Offloaded | None, out: Path) -> bool:
    """Say whether nix-offload copied into `out` a pass it kept in another folder."""
    return ran is not None and ran.served is not None and not kept_in(ran.served, out)


def kept_in(served: re.Match[str], out: Path) -> bool:
    """Say whether the pass nix-offload served was kept in `out` itself."""
    return Path(served["kept"]).resolve() == out.resolve()


def nameless(options: Options, served: re.Match[str] | None) -> str:
    """Say that a listing passed elsewhere with no names, and how to see the test run."""
    if served is None:
        said = "passed elsewhere but brought back no names"
    else:
        said = (
            f"was served from a pass kept in {served['kept']}, which holds no names; "
            f"`{served['forget']}` has it listed again"
        )
    return (
        f"run-subtests: {options.check}'s listing {said}, so none are shown; "
        f"build the whole test with {whole(options)}"
    )


def offloaded(command: list[str]) -> Offloaded:
    """Run nix-offload, showing its errors as they come and reading what they say."""
    refused = False
    served = None
    said: list[str] = []
    # The command is nix-offload's, made here from the check and the person's words.
    # A VM's log can carry bytes no text reads, which mustn't end the run.
    with subprocess.Popen(  # noqa: S603
        command, stderr=subprocess.PIPE, text=True, errors="replace"
    ) as running:
        for line in running.stderr or ():
            sys.stderr.write(line)
            refused = refused or any(refusal in line for refusal in REFUSALS)
            served = SERVED.match(line) or served
            said.append(line)
    return Offloaded(running.returncode, refused, served, failed_tests(said))


def say_pictures(out: Path, check: str) -> None:
    """Say where the run's pictures are, or that it took none.

    A check shoots only as its gallery: on 5 November a passing run of
    vm-desktop-looks brought back an empty folder, read as pictures lost.
    """
    if any(entry.name != "subtests" for entry in out.iterdir()):
        print(f"pictures: {out}", file=sys.stderr)
        return
    gallery = "" if check.endswith(".gallery") else f"; {check}.gallery takes them, if it has one"
    print(f"no pictures: the subtests run took none{gallery}", file=sys.stderr)


def quarantined(flake: str, check: str) -> list[dict[str, object]]:
    """Give origin main's quarantine entries for the check, none when it holds none.

    A gallery, `vm-a.gallery`, is held with its test. The list is read by
    quarantine-at, as every Rust reader reads it, so a main without it
    quarantines nothing, and a list that doesn't read, or a test's file the
    net would refuse, is said so and quarantines nothing either, as the net
    then holds none.
    """
    folder = "." if ":" in flake else flake
    test = check.split(".", maxsplit=1)[0]
    try:
        # quarantine-at is the tool's own, put in place as it builds.
        read = subprocess.run(  # noqa: S603
            [QUARANTINE_AT, folder, MAIN], check=False, capture_output=True, text=True
        )
    except OSError as error:
        print(f"run-subtests: quarantine-at doesn't run: {error}", file=sys.stderr)
        return []
    if read.returncode != 0:
        print(f"run-subtests: {read.stderr.strip()}", file=sys.stderr)
        return []
    # serde_json wrote it, so Python's json reads it as the net did.
    entries: object = json.loads(read.stdout)
    if not isinstance(entries, list):
        return []
    return [
        cast("dict[str, object]", entry)
        for entry in entries
        if isinstance(entry, dict) and entry.get("test") == test
    ]


def excused(held: list[dict[str, object]], failed: frozenset[str]) -> bool:
    """Say whether a test's quarantine entries excuse a run in which those tests failed.

    A whole entry excuses any failure. Entries naming subtests excuse a run
    only when they name every test that failed between them, and never a
    run that names none, such as one that timed out or ran here, as
    merge-net judges it.
    """
    if any(listed_subtests(entry) is None for entry in held):
        return True
    return bool(failed) and not unlisted(held, failed)


def unlisted(held: list[dict[str, object]], failed: frozenset[str]) -> frozenset[str]:
    """Give the tests that failed which no entry names."""
    left = failed
    for entry in held:
        left -= listed_subtests(entry) or frozenset()
    return left


def listed_subtests(held: dict[str, object]) -> frozenset[str] | None:
    """Give the subtests a quarantine entry names, or None for a whole entry."""
    listed = held.get("subtests")
    if not isinstance(listed, list):
        return None
    return frozenset(name for name in cast("list[object]", listed) if isinstance(name, str))


def said(held: list[dict[str, object]], failed: frozenset[str]) -> str:
    """Say why a failure in those tests blocks nothing, with each one's owner.

    A whole entry is said alone; otherwise each entry holding a test that
    failed is said with those tests, so each owner reads what is theirs.
    """

    def why(entry: dict[str, object]) -> str:
        reason = entry.get("reason") or "no reason given"
        owner = f"; #{entry['owner_pr']} owns it" if entry.get("owner_pr") else ""
        return f"({reason}{owner})"

    for entry in held:
        if listed_subtests(entry) is None:
            return f"main quarantines it {why(entry)}"
    each = [
        f"{', '.join(sorted(met))} {why(entry)}"
        for entry in held
        if (met := failed & (listed_subtests(entry) or frozenset()))
    ]
    return f"main quarantines {' and '.join(each)}"


def blocking(options: Options, status: int, failed: frozenset[str]) -> int:
    """Give the run's status, a failure main's quarantine excuses read as none.

    Inside a build, given its driver, the status is the build's own, and
    the run that sent it there reads the list. A listing runs no test, so
    one failing, here or in that build, is never a failure to excuse.
    """
    if status not in FAILED or options.driver is not None or not options.words:
        return status
    held = quarantined(options.flake, options.check)
    if not held:
        return status
    if not excused(held, failed):
        named = ", ".join(sorted(unlisted(held, failed)))
        print(
            f"run-subtests: {options.check} failed in {named or 'no test its log names'}, "
            "which main's quarantine doesn't excuse, so it blocks",
            file=sys.stderr,
        )
        return status
    print(
        f"run-subtests: {options.check} failed, but {said(held, failed)}, so it blocks nothing",
        file=sys.stderr,
    )
    return 0


def main(argv: Sequence[str]) -> int:
    """List a check's subtests, or run those the words name."""
    options = arguments(argv)
    status = listed_or_ran(options)
    # A listing exits 0 having run nothing, so one asked for as a run would
    # pass unseen: on 15 November a session ran fifteen tests so. The build
    # a --there run makes lists with a driver given, and says nothing.
    if not options.words and status == 0 and options.driver is None:
        print(ran_none(options), file=sys.stderr)
    return status


def ran_none(options: Options) -> str:
    """Say that a listing ran no subtest, and how to run some or all."""
    return (
        f"run-subtests: listed {options.check}'s subtests and ran none; name words from them "
        f"to run those, or build the whole test with {whole(options)}"
    )


def whole(options: Options) -> str:
    """Give the command that builds the whole check from its flake, for this machine's system."""
    machine = {"arm64": "aarch64"}.get(platform.machine(), platform.machine())
    system = f"{machine}-{platform.system().lower()}"
    # Quoted, so it can be pasted as it's said whatever the flake's path holds.
    target = shlex.quote(f"checks.{system}.{options.check}")
    return f"nix-offload there {shlex.quote(options.flake)} {target}"


def listed_or_ran(options: Options) -> int:
    """List a check's subtests, or run those the words name, here or elsewhere."""
    # Before anything is built, here or elsewhere, since a build refusing
    # a word fails having run no test, which a quarantine would excuse.
    try:
        selecting(options.words)
    except ValueError as error:
        print(f"run-subtests: {error}", file=sys.stderr)
        return USAGE
    if options.there:
        built = there(options)
        if built is not None:
            return blocking(options, *built)
        print("nix-offload can't build it elsewhere, so it runs here", file=sys.stderr)
    # A run here shows its output as it comes and reads none of it, so it
    # names no failed test.
    return blocking(options, ran(options), frozenset())


def ran(options: Options) -> int:
    """List a check's subtests, or run those the words name, here, and give the status."""
    driver = options.driver or build_driver(options.flake, options.check)
    script = (driver / "test-script").read_text()
    if not pytest_driven(script):
        print(
            f"run-subtests: {options.check}'s script {NOT_HANDED_TO_PYTEST} "
            f"(tests/lib/vm_pytest.py), so it has none to pick; build it whole with "
            f"{whole(options)}",
            file=sys.stderr,
        )
        return USAGE
    try:
        return run_pytest(driver, script, options)
    except CantBeginError as unbegun:
        print(f"run-subtests: {unbegun}", file=sys.stderr)
        return unbegun.status


def run_pytest(driver: Path, script: str, options: Options) -> int:
    """List a check's tests, or run those the words name.

    A selection naming no test fails the run, as vm_pytest makes it.
    """
    if not options.words and options.out is not None:
        options.out.mkdir(parents=True, exist_ok=True)
        return run(driver, script, options.out, options, LISTING)
    if not options.words:
        out = Path(tempfile.mkdtemp(prefix=f"{options.check}."))
        try:
            return run(driver, script, out, options, LISTING)
        finally:
            shutil.rmtree(out, ignore_errors=True)
    chosen = selecting(options.words)
    print(f"running the tests pytest picks with {chosen}", file=sys.stderr)
    out = options.out or Path(tempfile.mkdtemp(prefix=f"{options.check}."))
    out.mkdir(parents=True, exist_ok=True)
    try:
        status = run(driver, script, out, options, chosen)
    except CantBeginError:
        # A run that never began took no pictures, so it leaves no folder for them.
        if options.out is None:
            shutil.rmtree(out, ignore_errors=True)
        raise
    print(f"pictures: {out}", file=sys.stderr)
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
