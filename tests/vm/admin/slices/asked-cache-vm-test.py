"""What the kernel answers an account that asks its own slices for idle cache, in a virtual machine.

asked-cache.nix, beside this, runs this through pytest inside the driver (tests/lib/vm_pytest.py),
and its opening comment says whose asks these are and which kernel answers. Each test starts
from the machine with background.slice and agents.slice held open, since a slice's cgroup exists
only while something runs in it, leaves its own files' cache idle in one of them and removes the
files after, their cache with them, so any test runs alone with `-k`. The programs the units run
are asked-cache.nix's, given as the `values` fixture.
"""

from __future__ import annotations

import contextlib
import datetime as dt
from typing import TYPE_CHECKING, Any

import pytest
import vm_helpers

if TYPE_CHECKING:
    from collections.abc import Iterator

    from test_driver.machine import BaseMachine

ACCOUNT = "/sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service"
BACKGROUND = f"{ACCOUNT}/background.slice"
AGENTS = f"{ACCOUNT}/agents.slice"
MIB = 2**20
# Where the tests' files are kept: on the machine's disk, so that reading one fills file cache.
FILES = "/var/lib/asked-cache"
# The file cache a unit leaves idle in a slice before the account asks the slice for some.
IDLE = 64 * MIB
# How long a unit may take to start or to read its file, and its cgroup to go once it has ended.
APPEARING = dt.timedelta(seconds=30)
# What the kernel answers an ask it met only in part.
SHORT = "Resource temporarily unavailable"


class Asked:
    """Alice's slices on the machine, as the kernel counts them and as her own units ask them."""

    def __init__(self, machine: BaseMachine, values: dict[str, Any]) -> None:
        """Act on alice's account on that machine, running the values' programs."""
        self.machine = machine
        self.values = values

    def figure(self, path: str, file: str, name: str) -> int:
        """Give a named figure from one of a cgroup's files."""
        lines = self.machine.succeed(f"cat {path}/{file}").splitlines()
        return int(next(line.split()[1] for line in lines if line.startswith(f"{name} ")))

    def idle_cache(self, path: str) -> int:
        """Give the file cache, in bytes, a cgroup and those inside it hold unused of late."""
        return self.figure(path, "memory.stat", "inactive_file")

    def floor_taken_from(self, path: str) -> int:
        """Give how often memory was taken from under a soft floor in a cgroup or inside it."""
        return self.figure(path, "memory.events", "low")

    @contextlib.contextmanager
    def files(self, *names: str) -> Iterator[None]:
        """Keep a file of the idle size for each name, in no cache, and remove them after."""
        paths = " ".join(f"{FILES}/{name}" for name in names)
        try:
            for name in names:
                self.machine.succeed(f"head -c {IDLE} /dev/urandom > {FILES}/{name}")
            self.machine.succeed("sync && echo 1 > /proc/sys/vm/drop_caches")
            yield
        finally:
            self.machine.succeed(f"systemctl -M alice@ --user stop {' '.join(names)} || true")
            self.machine.succeed(f"rm -f {paths}")

    def read_in(self, slice_of: str, name: str, *, floor: int = 0) -> str:
        """Have a unit of alice's read its file once in the slice, and give the unit's cgroup.

        The file was in no cache, so its pages are charged to the unit and sit unused. With no
        floor the unit ends, its cgroup going with it; with a soft floor it stays, holding them.
        """
        read = f"{self.values['cat']} {FILES}/{name} > /dev/null"
        unit = f"{slice_of}/{name}.service"
        run = f"systemd-run -M alice@ --user --collect --slice={slice_of.rsplit('/', 1)[1]}"
        if floor:
            self.machine.succeed(
                f"{run} --unit={name} -p MemoryLow={floor} {self.values['bash']} -c"
                f" '{read}; exec {self.values['sleep']} infinity'"
            )
            self.machine.wait_until_succeeds(
                f"test $(awk '/^inactive_file / {{ print $2 }}' {unit}/memory.stat)"
                f" -ge {IDLE // 2}",
                timeout=APPEARING,
            )
        else:
            self.machine.succeed(f"{run} --unit={name} --wait {self.values['bash']} -c '{read}'")
            self.machine.wait_until_fails(f"test -e {unit}", timeout=APPEARING)
        return unit

    def ask(self, path: str, size: int, *, succeed: bool = True) -> str:
        """Ask a cgroup for that many bytes of cache and none of programs', as alice's unit.

        A unit of her manager's writes the askers' own bytes, with no line's end, and what the
        kernel answers it comes back.
        """
        run = self.machine.succeed if succeed else self.machine.fail
        return run(
            "systemd-run -M alice@ --user --wait --pipe --quiet --collect --slice=shared.slice"
            f" {self.values['bash']} -c"
            f" \"printf %s '{size} swappiness=0' > {path}/memory.reclaim\" 2>&1"
        )


@pytest.fixture(scope="module")
def asked(machine: BaseMachine, values: dict[str, Any]) -> Asked:
    """Give alice's slices once background.slice and agents.slice are held open."""
    vm_helpers.pace_the_driver({})
    machine.wait_for_unit("user@1000.service")
    # Which kernel answers, and whether it sorts pages by generation, for reading a failure.
    machine.succeed("uname -r >&2; cat /sys/kernel/mm/lru_gen/enabled >&2 || true")
    machine.succeed(f"mkdir -p {FILES}")
    for name in ["background", "agents"]:
        machine.succeed(
            f"systemd-run -M alice@ --user --slice={name}.slice --unit=held-{name}"
            f" {values['sleep']} infinity"
        )
        machine.wait_until_succeeds(
            f"systemctl -M alice@ --user is-active held-{name}.service", timeout=APPEARING
        )
    return Asked(machine, values)


def test_cache_an_ended_unit_left_stays_in_its_slices_count_and_is_given(asked: Asked) -> None:
    """Cache an ended unit left stays in its slice's count, and an ask of the slice is given it."""
    with asked.files("reads-once"):
        asked.read_in(BACKGROUND, "reads-once")
        left = asked.idle_cache(BACKGROUND)
        assert left >= IDLE // 2, f"an ended unit's cache left its slice's count: {left}"
        asked.ask(BACKGROUND, IDLE // 4)
        after = asked.idle_cache(BACKGROUND)
        assert left - after >= IDLE // 8, f"an ask the kernel took gave little: {left} to {after}"


def test_an_ask_for_more_than_is_idle_gives_what_is_and_says_it_fell_short(asked: Asked) -> None:
    """An ask for more cache than is idle gives what is, and says it fell short."""
    with asked.files("reads-short"):
        asked.read_in(BACKGROUND, "reads-short")
        left = asked.idle_cache(BACKGROUND)
        assert left >= IDLE // 2, f"nothing was idle to give: {left}"
        short = asked.ask(BACKGROUND, 8 * IDLE, succeed=False)
        assert SHORT in short, short
        after = asked.idle_cache(BACKGROUND)
        assert after < IDLE // 8, f"an ask met in part left cache idle: {left} to {after}"


def test_a_slices_own_floors_keep_nothing_from_an_ask_of_it(asked: Asked) -> None:
    """A slice's own floors, hard and soft, keep nothing from an ask of it, and aren't counted.

    So whoever asks a slice works out what it holds above its floors first, as the summarizer
    does, since the kernel neither stops at them nor says it went under them.
    """
    with asked.files("reads-under"):
        asked.read_in(AGENTS, "reads-under")
        held, hard, soft = (
            int(asked.machine.succeed(f"cat {AGENTS}/memory.{file}"))
            for file in ("current", "min", "low")
        )
        assert held < min(hard, soft), f"agents.slice holds {held}, over a floor: {hard}, {soft}"
        left, taken = asked.idle_cache(AGENTS), asked.floor_taken_from(AGENTS)
        asked.ask(AGENTS, IDLE // 4)
        after = asked.idle_cache(AGENTS)
        assert left - after >= IDLE // 8, f"its own floor kept a slice's cache: {left} to {after}"
        counted = asked.floor_taken_from(AGENTS)
        assert counted == taken, f"an ask of a slice counted its own floor: {taken} to {counted}"


def test_a_floor_inside_a_slice_keeps_its_cache_until_no_other_is_left(asked: Asked) -> None:
    """A floor inside a slice keeps its cache from an ask of the slice until no other is left.

    Then the kernel takes from under it, and the slice's count of that rises: the summarizer
    reads that count across each ask, and asks a slice no more once it has.
    """
    with asked.files("keeps", "reads-beside"):
        kept = asked.read_in(BACKGROUND, "keeps", floor=4 * IDLE)
        asked.read_in(BACKGROUND, "reads-beside")
        under, taken = asked.idle_cache(kept), asked.floor_taken_from(BACKGROUND)
        asked.ask(BACKGROUND, IDLE // 4)
        after = asked.idle_cache(kept)
        assert under - after < MIB, f"cache under a floor went before other: {under} to {after}"
        counted = asked.floor_taken_from(BACKGROUND)
        assert counted == taken, f"an ask other cache met counted a floor: {taken} to {counted}"
        short = asked.ask(BACKGROUND, 8 * IDLE, succeed=False)
        assert SHORT in short, short
        after = asked.idle_cache(kept)
        assert after < IDLE // 8, f"a soft floor kept cache nothing else could give: {after}"
        counted = asked.floor_taken_from(BACKGROUND)
        assert counted > taken, f"cache taken from under a floor wasn't counted: {counted}"
