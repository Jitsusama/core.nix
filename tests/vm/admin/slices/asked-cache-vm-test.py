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

OVER = "/sys/fs/cgroup/user.slice/user-1000.slice"
ACCOUNT = f"{OVER}/user@1000.service"
BACKGROUND = f"{ACCOUNT}/background.slice"
AGENTS = f"{ACCOUNT}/agents.slice"
MIB = 2**20
# Where the tests' files are kept: on the machine's disk, so that reading one fills file cache.
FILES = "/var/lib/asked-cache"
# The machine ranks pages by the older lists, as the memory module sets it. There about half of
# a file read once counts as inactive (30 of 64 MiB on 14 December 2026, where the multi-gen LRU
# counted all 64) and the count rises across an ask as the kernel moves pages over, so what a
# slice holds and gives is read from its `file` count, and the idle count only as a floor.
# The file cache a unit leaves idle in a slice before the account asks the slice for some.
IDLE = 64 * MIB
# How long a unit may take to start or to read its file, and its cgroup to go once it has ended.
APPEARING = dt.timedelta(seconds=30)
# What the kernel answers an ask it met only in part, and one of a group that isn't the asker's.
SHORT = "Resource temporarily unavailable"
REFUSED = "Permission denied"
# The words that hold an ask to file cache, as the askers write them after the size.
ALONE = " swappiness=0"


class Asked:
    """Alice's slices on the machine, as the kernel counts them and as her own units ask them."""

    def __init__(self, machine: BaseMachine, values: dict[str, Any]) -> None:
        """Act on alice's account on that machine, running the values' programs."""
        self.machine = machine
        self.bash, self.bin = values["bash"], values["bin"]
        self.staying: list[str] = []

    def figure(self, path: str, file: str, name: str) -> int:
        """Give a named figure from one of a cgroup's files."""
        lines = self.machine.succeed(f"cat {path}/{file}").splitlines()
        return int(next(line.split()[1] for line in lines if line.startswith(f"{name} ")))

    def idle_cache(self, path: str) -> int:
        """Give the file cache, in bytes, a cgroup's count says is unused, which the askers read."""
        return self.figure(path, "memory.stat", "inactive_file")

    def cache(self, path: str) -> int:
        """Give the file cache a cgroup and those inside it hold, however the kernel sorts it."""
        return self.figure(path, "memory.stat", "file")

    def programs(self, path: str) -> int:
        """Give the memory, in bytes, the programs in a cgroup hold that is no file's."""
        return self.figure(path, "memory.stat", "anon")

    def floor_taken_from(self, path: str) -> int:
        """Give how often memory was taken from under a soft floor in a cgroup or inside it."""
        return self.figure(path, "memory.events", "low")

    @contextlib.contextmanager
    def files(self, *names: str) -> Iterator[None]:
        """Keep a file of the idle size for each name, in no cache, and remove them after.

        The units that stayed are each stopped with them, and a stop that fails says so, once.
        """
        paths = " ".join(f"{FILES}/{name}" for name in names)
        try:
            for name in names:
                self.machine.succeed(f"head -c {IDLE} /dev/urandom > {FILES}/{name}")
            self.machine.succeed("sync && echo 1 > /proc/sys/vm/drop_caches")
            yield
        finally:
            stayed, self.staying = " ".join(self.staying), []
            try:
                stop = f"systemctl -M alice@ --user stop {stayed}"
                self.machine.succeed(f"test -z '{stayed}' || {stop}")
            finally:
                self.machine.succeed(f"rm -f {paths}")

    def stays(self, slice_of: str, name: str, does: str, *properties: str) -> str:
        """Have a unit of alice's do that in the slice and then sleep, and give its cgroup.

        It is given once a program in it was started as sleep, so what it did before is whole.
        A program's name won't say so, since every tool here is one program under many names.
        """
        unit = f"{slice_of}/{name}.service"
        self.staying.append(name)
        self.machine.succeed(
            f"systemd-run -M alice@ --user --collect --slice={slice_of.rsplit('/', 1)[1]}"
            f" --unit={name} {' '.join(properties)} {self.bash} -c '{does}'"
        )
        self.machine.wait_until_succeeds(
            f"for of in $(cat {unit}/cgroup.procs); do cut -d '' -f1 /proc/$of/cmdline; done"
            " | grep -q '/sleep$'",
            timeout=APPEARING,
        )
        return unit

    def read_in(self, slice_of: str, name: str, *, stays: bool = False, floor: int = 0) -> str:
        """Have a unit of alice's read its file once in the slice, and give the unit's cgroup.

        The file was in no cache, so its pages are charged to the unit and sit unused. The unit
        ends, its cgroup going with it, unless it stays, holding them, under a soft floor or none.
        """
        read = f"{self.bin}/cat {FILES}/{name} > /dev/null"
        if stays:
            sleeps = f"{read}; exec {self.bin}/sleep infinity"
            return self.stays(slice_of, name, sleeps, f"-p MemoryLow={floor}")
        unit = f"{slice_of}/{name}.service"
        self.machine.succeed(
            f"systemd-run -M alice@ --user --collect --slice={slice_of.rsplit('/', 1)[1]}"
            f" --unit={name} --wait {self.bash} -c '{read}'"
        )
        self.machine.wait_until_fails(f"test -e {unit}", timeout=APPEARING)
        return unit

    def holds_in(self, slice_of: str, name: str, size: int) -> str:
        """Have a unit of alice's hold that many bytes of its own in the slice, and give it.

        Its shell holds them, and would become its last command, so the sleep isn't its last.
        """
        held = f"held=$({self.bin}/head -c {size} /dev/urandom | {self.bin}/base64 -w0)"
        return self.stays(slice_of, name, f"{held}; {self.bin}/sleep infinity; :")

    def ask(self, path: str, size: int, *, words: str = ALONE, fails: bool = False) -> str:
        """Ask a cgroup for that many bytes of cache and none of programs', as alice's unit.

        A unit of her manager's writes the askers' own bytes, with no line's end, and what the
        kernel answers it comes back. Without the words the ask is for any memory.
        """
        run = self.machine.fail if fails else self.machine.succeed
        return run(
            "systemd-run -M alice@ --user --wait --pipe --quiet --collect --slice=shared.slice"
            f" {self.bash} -c \"printf %s '{size}{words}' > {path}/memory.reclaim\" 2>&1"
        )


@pytest.fixture(scope="module")
def asked(machine: BaseMachine, values: dict[str, Any]) -> Asked:
    """Give alice's slices once background.slice and agents.slice are held open."""
    vm_helpers.pace_the_driver({})
    machine.wait_for_unit("user@1000.service")
    # The answers are one kernel's, so the check holds its own to the series asked-cache.nix names.
    kernel = machine.succeed("uname -r").strip()
    assert kernel.startswith(f"{values['series']}."), (
        f"asked-cache.nix names {values['series']}, and the kernel it gave this check is {kernel}"
    )
    # They are the older lists' answers too, so the check holds the machine to that ranking.
    ranking = machine.succeed(f"cat /sys/kernel/mm/lru_gen/enabled; mkdir -p {FILES}").strip()
    assert ranking == "0x0000", f"the machine ranks pages by the multi-gen LRU: {ranking}"
    for name in ["background", "agents"]:
        machine.succeed(
            f"systemd-run -M alice@ --user --slice={name}.slice --unit=held-{name}"
            f" {values['bin']}/sleep infinity"
        )
        machine.wait_until_succeeds(
            f"systemctl -M alice@ --user is-active held-{name}.service", timeout=APPEARING
        )
    return Asked(machine, values)


def test_an_account_may_not_ask_a_group_over_its_own(asked: Asked) -> None:
    """An account's unit may not ask a group over its own, so its asks are no root's."""
    refused = asked.ask(OVER, IDLE // 4, fails=True)
    assert REFUSED in refused, refused


def test_cache_an_ended_unit_left_stays_in_its_slices_count_and_is_given(asked: Asked) -> None:
    """Cache an ended unit left stays in its slice's count, and an ask of the slice is given it."""
    with asked.files("reads-once"):
        asked.read_in(BACKGROUND, "reads-once")
        left = asked.cache(BACKGROUND)
        assert left >= IDLE - IDLE // 8, f"an ended unit's cache left its slice's count: {left}"
        asked.ask(BACKGROUND, IDLE // 4)
        after = asked.cache(BACKGROUND)
        assert left - after >= IDLE // 8, f"an ask the kernel took gave little: {left} to {after}"


def test_an_ask_for_more_than_is_idle_gives_what_is_and_says_it_fell_short(asked: Asked) -> None:
    """An ask for more cache than is idle gives what there is, past the idle count, and says so."""
    with asked.files("reads-short"):
        asked.read_in(BACKGROUND, "reads-short")
        idle, held = asked.idle_cache(BACKGROUND), asked.cache(BACKGROUND)
        assert idle >= IDLE // 4, f"the idle count is no floor: {idle} of {held}"
        short = asked.ask(BACKGROUND, 8 * IDLE, fails=True)
        assert SHORT in short, short
        after = asked.cache(BACKGROUND)
        assert held - after >= IDLE - IDLE // 8, f"an ask met in part kept cache: {held} to {after}"
        assert held - after > idle, f"an ask gave no more than was idle: {idle} of {held - after}"


def test_an_ask_for_cache_alone_leaves_what_programs_hold(asked: Asked) -> None:
    """An ask for cache alone, though it falls short, leaves what programs hold of their own.

    The machine has swap to take it to, and an ask without the words takes it there.
    """
    with asked.files("reads-alone"):
        asked.holds_in(BACKGROUND, "holds", IDLE // 2)
        asked.read_in(BACKGROUND, "reads-alone")
        held, cached = asked.programs(BACKGROUND), asked.cache(BACKGROUND)
        assert held >= IDLE // 2, f"a program held little of its own: {held}"
        short = asked.ask(BACKGROUND, 8 * IDLE, fails=True)
        assert SHORT in short, short
        assert cached - asked.cache(BACKGROUND) >= IDLE // 2, "an ask for cache alone gave little"
        after = asked.programs(BACKGROUND)
        assert held - after < MIB, f"an ask for cache alone took programs' own: {held} to {after}"
        asked.ask(BACKGROUND, IDLE // 4, words="")
        after = asked.programs(BACKGROUND)
        assert held - after >= IDLE // 8, f"no swap took what programs hold: {held} to {after}"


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
        left, taken = asked.cache(AGENTS), asked.floor_taken_from(AGENTS)
        asked.ask(AGENTS, IDLE // 4)
        after = asked.cache(AGENTS)
        assert left - after >= IDLE // 8, f"its own floor kept a slice's cache: {left} to {after}"
        counted = asked.floor_taken_from(AGENTS)
        assert counted == taken, f"an ask of a slice counted its own floor: {taken} to {counted}"


def test_a_floor_inside_a_slice_keeps_its_cache_until_no_other_is_left(asked: Asked) -> None:
    """A floor inside a slice keeps its cache from an ask of the slice until no other is left.

    Then the kernel meets the ask from under it and says nothing but in the slice's count of
    that: the summarizer reads that count across each ask, and asks a slice no more once it rose.
    """
    with asked.files("keeps", "reads-beside"):
        kept = asked.read_in(BACKGROUND, "keeps", stays=True, floor=4 * IDLE)
        beside = asked.read_in(BACKGROUND, "reads-beside", stays=True)
        under, other = asked.cache(kept), asked.cache(beside)
        assert min(under, other) >= IDLE - MIB, f"a unit read less than its file: {under}, {other}"
        taken = asked.floor_taken_from(BACKGROUND)
        asked.ask(BACKGROUND, IDLE // 4)
        after, left = asked.cache(kept), asked.cache(beside)
        assert under - after < MIB, f"cache under a floor went before other: {under} to {after}"
        assert other - left >= IDLE // 8, f"a unit with no floor kept its cache: {other} to {left}"
        counted = asked.floor_taken_from(BACKGROUND)
        assert counted == taken, f"an ask other cache met counted a floor: {taken} to {counted}"
        asked.ask(BACKGROUND, left + IDLE // 4)
        after, left = asked.cache(kept), asked.cache(beside)
        assert left < IDLE // 8, f"an ask went under a floor with other cache left: {left}"
        assert under - after >= IDLE // 8, f"a soft floor kept cache an ask needed: {after}"
        counted = asked.floor_taken_from(BACKGROUND)
        assert counted > taken, f"cache taken from under a floor wasn't counted: {counted}"
