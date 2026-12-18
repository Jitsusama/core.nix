"""What each piece of agents' work is held to once the sorter gives it a cache ceiling, in a VM.

work-cache.nix, beside this, runs this through pytest inside the driver (tests/lib/vm_pytest.py),
and its opening comment says what only a real kernel and the account's own manager show. Each
test starts its own pieces of work, each ending in a sleep of a number of seconds no other test's
does, and stops them after, so any test runs alone with `-k`. The programs the units run are
work-cache.nix's, given as the `values` fixture, with the cache it allows a piece.
"""

from __future__ import annotations

import contextlib
import datetime as dt
import json
import time
from typing import TYPE_CHECKING, Any

import pytest
import vm_helpers

if TYPE_CHECKING:
    from collections.abc import Iterator

    from test_driver.machine import BaseMachine

CGROUPS = "/sys/fs/cgroup"
ACCOUNT = f"{CGROUPS}/user.slice/user-1000.slice/user@1000.service"
JOBS = f"{ACCOUNT}/jobs.slice"
WORK = f"{JOBS}/jobs-work.slice"
FIRST = f"{WORK}/jobs-work-first.slice"
UNRANKED = f"{WORK}/jobs-work-unranked.slice"
BACKGROUND = f"{ACCOUNT}/background.slice"
# The quest work-cache.nix's one tier is headed by.
QUEST = "QEST-20261218-FIRST0"
MIB = 2**20
# Where the tests' files are kept: on the machine's disk, so that reading one fills file cache.
FILES = "/var/lib/work-cache"
# Where the sorter lists the ceilings it gave, and where a hand's file lifts them.
KEPT = "/run/user/1000/jobs-sorter"
OFF = f"{KEPT}/cache-ceilings-off"
# The list for agents' work: each cgroup held has one, named for its slice.
LISTED = f"{KEPT}/cache-ceilings.jobs-work.slice"
# How long a unit, a scope or a ceiling may take to appear, or to go.
APPEARING = dt.timedelta(seconds=30)
# A ceiling a unit declares for itself, under any the sorter would give it.
OWN = 16 * MIB
# How far a figure read a moment after another may have moved.
MOVED = 2 * MIB


class Work:
    """Alice's agents' work on the machine, as the kernel counts each piece."""

    def __init__(self, machine: BaseMachine, values: dict[str, Any]) -> None:
        """Act on alice's account on that machine, running the values' programs."""
        self.machine = machine
        self.bash, self.bin, self.awk = values["bash"], values["bin"], values["awk"]
        self.allowed: int = values["allowedMib"] * MIB
        self.units: list[str] = []

    def read(self, path: str) -> str:
        """Give what the kernel's file holds, without the trailing newline."""
        return self.machine.succeed(f"cat {path}").strip()

    def figure(self, path: str, file: str, name: str) -> int:
        """Give a named figure from one of a cgroup's files."""
        lines = self.read(f"{path}/{file}").splitlines()
        return int(next(line.split()[1] for line in lines if line.startswith(f"{name} ")))

    def own(self, path: str) -> int:
        """Give the memory a piece's programs hold themselves, which only swap takes."""
        return self.figure(path, "memory.stat", "anon") + self.figure(path, "memory.stat", "shmem")

    def cache(self, path: str) -> int:
        """Give the page cache a piece holds."""
        return self.figure(path, "memory.stat", "file") - self.figure(path, "memory.stat", "shmem")

    def piece(self, unit: str, does: str, quest: str | None = None) -> None:
        """Write a shell into pi's cgroup, as pi does, to do that once it's sorted."""
        named = f" -E PI_QUEST={quest}" if quest else ""
        self.units.append(unit)
        self.machine.succeed(
            f"systemd-run -M alice@ --user --slice=jobs.slice --unit={unit}{named}"
            f" --expand-environment=no -p KillMode=process {self.bash} -c"
            f" 'echo $$ > {JOBS}/jobs.service/cgroup.procs;"
            f" until grep -q /work- /proc/$$/cgroup; do {self.bin}/sleep 0.1; done;"
            f" {does}; :'"
        )

    def service(self, unit: str, seconds: int, *properties: str, under: str = WORK) -> str:
        """Start a service straight in a slice, as a session does, and give its cgroup."""
        self.units.append(unit)
        self.machine.succeed(
            f"systemd-run -M alice@ --user --slice={under.rsplit('/', 1)[1]} --unit={unit}"
            f" {' '.join(properties)} {self.bin}/sleep {seconds}"
        )
        return f"{under}/{unit}.service"

    def scope_of(self, seconds: int) -> str:
        """Give the cgroup of the sleep that waits that many seconds, once it runs."""
        found = f"pgrep -xf '{self.bin}/sleep {seconds}'"
        self.machine.wait_until_succeeds(found, timeout=APPEARING)
        return CGROUPS + self.read(f"/proc/$({found})/cgroup").removeprefix("0::")

    def until_held(self, path: str) -> None:
        """Wait until a piece's ceiling stands at the cache it's allowed over its programs'.

        The sorter leaves one a sixteenth of that cache under it and a sixty-fourth over.
        """
        least = self.allowed - self.allowed // 16 - MOVED
        most = self.allowed + self.allowed // 64 + MOVED
        own = f"$({self.awk} '/^(anon|shmem) / {{ own += $2 }} END {{ print own }}' memory.stat)"
        self.machine.wait_until_succeeds(
            f"cd {path} && high=$(cat memory.high) && test $high != max"
            f" && over=$((high - {own})) && test $over -ge {least} && test $over -le {most}",
            timeout=APPEARING,
        )

    def until_lifted(self, path: str) -> None:
        """Wait until a piece has no ceiling."""
        self.machine.wait_until_succeeds(f"grep -qx max {path}/memory.high", timeout=APPEARING)

    def sorter(self, does: str) -> None:
        """Have alice's manager do that to the sorter."""
        self.machine.succeed(f"systemctl -M alice@ --user {does} jobs-sorter.service")

    def said(self, words: str) -> int:
        """Give how many of the sorter's lines in the journal hold those words."""
        journal = "journalctl _SYSTEMD_USER_UNIT=jobs-sorter.service -o cat"
        return int(self.machine.succeed(f"{journal} | grep -c -- '{words}' || true"))

    @contextlib.contextmanager
    def working(self) -> Iterator[None]:
        """Stop each unit the test started once it's done, and take the hand's file away."""
        try:
            yield
        finally:
            started, self.units = " ".join(self.units), []
            try:
                self.machine.succeed(f"rm -f {OFF}")
                self.sorter("start")
            finally:
                # A piece's unit ends as its shell moves, leaving its scope, so its sleep is
                # ended too; a unit already gone is passed by.
                self.machine.succeed(
                    f"systemctl -M alice@ --user stop {started} 2>/dev/null || true;"
                    f" pkill -f '^{self.bin}/sleep 13' || true"
                )


@pytest.fixture(scope="module")
def started(machine: BaseMachine, values: dict[str, Any]) -> Work:
    """Give alice's work once the holders its pieces are written into run, and the sorter."""
    vm_helpers.pace_the_driver({})
    machine.wait_for_unit("user@1000.service")
    for unit in ["awaited", "timed", "jobs", "jobs-sorter"]:
        machine.wait_until_succeeds(
            f"systemctl -M alice@ --user is-active {unit}.service", timeout=APPEARING
        )
    # Before any piece is given a ceiling, a hand's file has its folder to go in.
    machine.wait_until_succeeds(f"test -d {KEPT}", timeout=APPEARING)
    # The one quest the tier is headed by, weighed where pi's sessions keep each quest's, so
    # work naming it gets a slice of that quest's own.
    machine.succeed(
        f"mkdir -p {FILES} && install -d -o alice -m 700 /run/user/1000/jobs"
        f" && echo '{json.dumps({QUEST: 100})}' > /run/user/1000/jobs/quests.json"
    )
    return Work(machine, values)


@pytest.fixture
def work(started: Work) -> Iterator[Work]:
    """Give alice's work for one test, stopping what the test started after."""
    with started.working():
        yield started


def test_each_piece_of_work_is_given_a_ceiling_and_nothing_over_it_is(work: Work) -> None:
    """A quest's slice, a scope for no quest and a session's own service are each given one."""
    work.piece("cache-1301", f"{work.bin}/sleep 1301", QUEST)
    work.piece("cache-1302", f"{work.bin}/sleep 1302")
    service = work.service("cache-1303", 1303)
    quest = f"{FIRST}/jobs-work-first-qest20261218first0.slice"
    in_quest, bare = work.scope_of(1301), work.scope_of(1302)
    assert in_quest.startswith(f"{quest}/work-"), in_quest
    assert bare.startswith(f"{UNRANKED}/work-"), bare
    for piece in [quest, bare, service]:
        work.until_held(piece)
    # The quest's slice is held whole, so the scope inside it has none of its own; and the
    # slices that hold pieces are none themselves.
    for path in [in_quest, FIRST, UNRANKED, WORK]:
        assert work.read(f"{path}/memory.high") == "max", path
    listed = work.read(LISTED).splitlines()
    for piece in [quest, bare, service]:
        assert piece in listed, f"{piece} isn't among {listed}"
    # systemd knows nothing of them, and lays each unit's own settings again as it reloads:
    # whatever that leaves of a ceiling, the sorter's next look has it standing.
    work.machine.succeed("systemctl -M alice@ --user daemon-reload")
    # Two of the sorter's looks pass, so a ceiling the reload took is one it gave again.
    time.sleep(2)
    for piece in [quest, bare, service]:
        work.until_held(piece)


def test_a_piece_reading_past_its_cache_gives_back_its_own_and_is_said(work: Work) -> None:
    """A piece that reads four times the cache it's allowed keeps that much and reads it all.

    The kernel's own memory for the piece counts under its ceiling with its cache, so it keeps
    a little under what it's allowed.
    """
    read = 4 * work.allowed
    work.machine.succeed(
        f"head -c {read} /dev/urandom > {FILES}/burst && sync && echo 1 > /proc/sys/vm/drop_caches"
    )
    said = work.said("met its ceiling")
    # It reads once its ceiling stands, as a piece a look has seen does.
    own_high = f"{CGROUPS}$({work.bin}/cut -d: -f3 /proc/$$/cgroup)/memory.high"
    work.piece(
        "cache-1311",
        f"until ! grep -qx max {own_high}; do {work.bin}/sleep 0.1; done;"
        f" {work.bin}/cat {FILES}/burst > /dev/null; {work.bin}/sleep 1311",
    )
    piece = work.scope_of(1311)
    try:
        held = work.cache(piece)
        assert held <= work.allowed + work.allowed // 64 + MOVED, f"it holds {held} of {read}"
        assert held >= work.allowed // 2, f"it kept {held}, little of what it's allowed"
        assert work.figure(piece, "memory.events", "high") > 0, "it never met its ceiling"
        work.machine.wait_until_succeeds(
            "journalctl _SYSTEMD_USER_UNIT=jobs-sorter.service -o cat | grep -q"
            f" '^{piece.rsplit('/', 1)[1]} met its ceiling and gives back its own from here: it"
            f" holds .* MiB of page cache, of the {work.allowed // MIB} MiB it.s allowed'",
            timeout=APPEARING,
        )
        assert work.said("met its ceiling") == said + 1
    finally:
        work.machine.succeed(f"rm -f {FILES}/burst")


def test_a_ceiling_follows_what_a_pieces_programs_hold_and_goes_with_its_scope(work: Work) -> None:
    """A piece whose shell takes three times its cache of its own is held that far over it."""
    grows = 3 * work.allowed
    # base64 makes four bytes of three, held by the shell, which the sleep isn't the last of.
    work.piece(
        "cache-1321",
        f"held=$({work.bin}/head -c {grows * 3 // 4} /dev/urandom | {work.bin}/base64 -w0);"
        f" {work.bin}/sleep 1321",
    )
    piece = work.scope_of(1321)
    work.until_held(piece)
    held = work.own(piece) + int(work.read(f"{piece}/memory.swap.current"))
    assert held >= grows, f"its shell holds {held} of the {grows} it took"
    # The ceiling was the cgroup's alone, so it goes with the scope, and from the list.
    work.machine.succeed(f"grep -qx {piece} {LISTED}")
    work.machine.succeed(f"pkill -xf '{work.bin}/sleep 1321'")
    work.machine.wait_until_fails(f"test -e {piece}", timeout=APPEARING)
    work.machine.wait_until_fails(f"grep -qx {piece} {LISTED}", timeout=APPEARING)


def test_a_unit_that_declares_its_own_ceiling_keeps_it(work: Work) -> None:
    """A service started with a ceiling of its own keeps it, beside one given the sorter's."""
    own = work.service("cache-1331", 1331, f"-p MemoryHigh={OWN}")
    given = work.service("cache-1332", 1332)
    work.until_held(given)
    assert work.read(f"{own}/memory.high") == str(OWN)
    assert own not in work.read(LISTED).splitlines()


def test_a_unit_of_the_background_slice_is_held_as_a_piece_of_work_is(work: Work) -> None:
    """A background unit is given a ceiling in a list of its own, and a stop lifts it."""
    own = work.service("cache-1361", 1361, f"-p MemoryHigh={OWN}", under=BACKGROUND)
    given = work.service("cache-1362", 1362, under=BACKGROUND)
    work.until_held(given)
    listed = work.read(f"{KEPT}/cache-ceilings.background.slice").splitlines()
    assert given in listed, listed
    assert given not in work.read(LISTED).splitlines()
    work.sorter("stop")
    assert work.read(f"{given}/memory.high") == "max"
    assert work.read(f"{own}/memory.high") == str(OWN)


def test_a_hands_file_lifts_every_ceiling_the_sorter_gave_and_no_other(work: Work) -> None:
    """While the hand's file is there, the sorter's ceilings are off and a new piece gets none."""
    own = work.service("cache-1341", 1341, f"-p MemoryHigh={OWN}")
    given = work.service("cache-1342", 1342)
    work.until_held(given)
    work.machine.succeed(f"touch {OFF}")
    work.until_lifted(given)
    late = work.service("cache-1343", 1343)
    work.machine.wait_until_succeeds(
        "journalctl _SYSTEMD_USER_UNIT=jobs-sorter.service -o cat | grep -q"
        " '^Lifting every cache ceiling until '",
        timeout=APPEARING,
    )
    # Three of the sorter's looks on, the late one is still unheld.
    time.sleep(3)
    assert work.read(f"{late}/memory.high") == "max"
    assert work.read(f"{own}/memory.high") == str(OWN)
    work.machine.succeed(f"rm {OFF}")
    for piece in [given, late]:
        work.until_held(piece)


def test_a_stop_and_a_kill_each_lift_the_ceilings_and_a_start_holds_them_again(work: Work) -> None:
    """A sorter stopped or killed leaves no ceiling it gave, and the next one gives them again."""
    work.piece("cache-1351", f"{work.bin}/sleep 1351", QUEST)
    quest = f"{FIRST}/jobs-work-first-qest20261218first0.slice"
    own = work.service("cache-1352", 1352, f"-p MemoryHigh={OWN}")
    pieces = [quest, work.service("cache-1353", 1353)]
    work.scope_of(1351)
    for piece in pieces:
        work.until_held(piece)
    # The list lies where any program of the account can write: a line added to it for all of
    # agents' work takes no ceiling off that, which the stop has only just laid back.
    work.machine.succeed(f"echo {JOBS} >> {LISTED}")
    work.sorter("stop")
    for piece in pieces:
        assert work.read(f"{piece}/memory.high") == "max", piece
    assert work.read(f"{own}/memory.high") == str(OWN)
    assert work.read(f"{JOBS}/memory.high") != "max", "the stop lifted jobs' own ceiling"
    work.sorter("start")
    for piece in pieces:
        work.until_held(piece)
    # Killed, it can lift nothing itself: its unit does, and starts it again.
    lifts = work.said("cache ceilings listed in")
    work.sorter("kill --signal=KILL")
    work.machine.wait_until_succeeds(
        "test $(journalctl _SYSTEMD_USER_UNIT=jobs-sorter.service -o cat"
        f" | grep -c 'cache ceilings listed in') -gt {lifts}",
        timeout=APPEARING,
    )
    for piece in pieces:
        work.until_held(piece)
    assert work.read(f"{own}/memory.high") == str(OWN)
