"""What the kernel answers an account that asks its own slices for idle cache, in a virtual machine.

asked-cache.nix, beside this, runs this through pytest inside the driver (tests/lib/vm_pytest.py),
and its opening comment says whose asks these are. Each test starts from the machine with
background.slice and agents.slice held open, since a slice's cgroup exists only while something
runs in it, and leaves its own file's cache idle in one of them, so any test runs alone with `-k`.
The programs the units run are asked-cache.nix's, given as the `values` fixture.
"""

from __future__ import annotations

import datetime as dt
from typing import TYPE_CHECKING, Any

import pytest
import vm_helpers

if TYPE_CHECKING:
    from test_driver.machine import BaseMachine

ACCOUNT = "/sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service"
MIB = 2**20
# The file cache a unit leaves idle in a slice before the account asks the slice for some.
IDLE = 64 * MIB
# How long a unit may take to start, and its cgroup to go once it has ended.
APPEARING = dt.timedelta(seconds=30)


class Asked:
    """Alice's slices on the machine, as her own programs read and ask them."""

    def __init__(self, machine: BaseMachine, values: dict[str, Any]) -> None:
        """Act on alice's account on that machine, running the values' programs."""
        self.machine = machine
        self.values = values

    def as_alice(self, command: str, *, succeed: bool = True) -> str:
        """Run a command as alice, with no privilege, and give what it printed."""
        return vm_helpers.as_account(self.machine, command, account="alice", succeed=succeed)

    def figure(self, path: str, file: str, name: str) -> int:
        """Give a named figure from one of a cgroup's files, as alice reads it."""
        lines = self.as_alice(f"cat {path}/{file}").splitlines()
        return int(next(line.split()[1] for line in lines if line.startswith(f"{name} ")))

    def idle_cache(self, path: str) -> int:
        """Give the file cache, in bytes, a cgroup and those inside it hold unused of late."""
        return self.figure(path, "memory.stat", "inactive_file")

    def leave_idle_cache_in(self, name: str, unit: str) -> str:
        """Have a unit of alice's read a file in the slice and end, and give the slice.

        The file is read once from a cold cache, so its pages are charged to the unit and sit
        unused; the unit's cgroup goes once it has ended.
        """
        self.machine.succeed(
            f"head -c {IDLE} /dev/urandom > /var/tmp/{unit} && sync"
            " && echo 1 > /proc/sys/vm/drop_caches"
        )
        self.machine.succeed(
            f"systemd-run -M alice@ --user --wait --slice={name}.slice --unit={unit}"
            f" {self.values['bash']} -c '{self.values['cat']} /var/tmp/{unit} > /dev/null'"
        )
        slice_of = f"{ACCOUNT}/{name}.slice"
        self.machine.wait_until_fails(f"test -e {slice_of}/{unit}.service", timeout=APPEARING)
        return slice_of

    def ask(self, path: str, size: int, *, succeed: bool = True) -> str:
        """Ask a cgroup, as alice, for that many bytes of its cache and none of its programs'."""
        return self.as_alice(
            f"{{ echo '{size} swappiness=0' > {path}/memory.reclaim; }} 2>&1", succeed=succeed
        )


@pytest.fixture(scope="module")
def asked(machine: BaseMachine, values: dict[str, Any]) -> Asked:
    """Give alice's slices once background.slice and agents.slice are held open."""
    vm_helpers.pace_the_driver({})
    machine.wait_for_unit("user@1000.service")
    for name in ["background", "agents"]:
        machine.succeed(
            f"systemd-run -M alice@ --user --slice={name}.slice --unit=held-{name}"
            f" {values['sleep']} infinity"
        )
        machine.wait_until_succeeds(
            f"systemctl -M alice@ --user is-active held-{name}.service", timeout=APPEARING
        )
    return Asked(machine, values)


def test_an_account_reads_every_figure_its_asking_weighs(asked: Asked) -> None:
    """An account reads every figure its asking weighs, its own groups' and those over it."""
    for group in (ACCOUNT, ACCOUNT.rsplit("/", 1)[0], ACCOUNT.rsplit("/", 2)[0]):
        files = f"{group}/memory.current {group}/memory.min {group}/memory.low"
        held = asked.as_alice(f"cat {files}").split()
        assert all(said.isdigit() or said == "max" for said in held), f"{group} says {held}"
    background = f"{ACCOUNT}/background.slice"
    said = asked.as_alice(f"cat {background}/memory.stat {background}/memory.events")
    named = {line.split()[0] for line in said.splitlines()}
    lacking = {"inactive_file", "file_mapped", "file_dirty", "file_writeback", "low"} - named
    assert not lacking, f"a slice's files don't say {lacking}"


def test_cache_an_ended_unit_left_stays_in_its_slices_count_and_is_given(asked: Asked) -> None:
    """Cache an ended unit left stays in its slice's count, and an ask of the slice is given it."""
    background = asked.leave_idle_cache_in("background", "reads-once")
    left = asked.idle_cache(background)
    assert left >= IDLE // 2, f"an ended unit's cache left its slice's count: {left}"
    asked.ask(background, IDLE // 4)
    after = asked.idle_cache(background)
    assert left - after >= IDLE // 8, f"an ask the kernel took gave little: {left} to {after}"


def test_an_ask_for_more_than_is_idle_gives_what_is_and_says_it_fell_short(asked: Asked) -> None:
    """An ask for more cache than is idle gives what is, and says it fell short."""
    background = asked.leave_idle_cache_in("background", "reads-short")
    short = asked.ask(background, 8 * IDLE, succeed=False)
    assert "Resource temporarily unavailable" in short, short
    left = asked.idle_cache(background)
    assert left < IDLE // 8, f"an ask met in part left cache idle: {left}"


def test_a_slices_own_soft_floor_keeps_nothing_from_an_ask_of_it(asked: Asked) -> None:
    """A slice's own soft floor keeps nothing from an ask of that slice, and isn't counted.

    So whoever asks a slice works out what it holds above its floor first, as the summarizer
    does, since the kernel neither stops at the floor nor says it went under it.
    """
    agents = asked.leave_idle_cache_in("agents", "reads-under")
    held = int(asked.as_alice(f"cat {agents}/memory.current"))
    floor = int(asked.as_alice(f"cat {agents}/memory.low"))
    assert held < floor, f"agents.slice holds {held}, over its soft floor of {floor}"
    left, taken = asked.idle_cache(agents), asked.figure(agents, "memory.events", "low")
    asked.ask(agents, IDLE // 4)
    after = asked.idle_cache(agents)
    assert left - after >= IDLE // 8, f"its own floor kept a slice's cache: {left} to {after}"
    counted = asked.figure(agents, "memory.events", "low")
    assert counted == taken, f"an ask of a slice counted its floor: {taken} to {counted}"
