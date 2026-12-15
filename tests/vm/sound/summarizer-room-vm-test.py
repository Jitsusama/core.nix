"""The machine making the call summarizer's room out of its idle cache, in a virtual machine.

summarizer-room.nix, beside this, runs this through pytest inside the driver
(tests/lib/vm_pytest.py), and its opening comment says what stands in for the model. Each test
fills the machine's memory with the cache of its own reads first, under a floor or under none,
and takes away the mark of the round before it, so any test runs alone with `-k`.
"""

from __future__ import annotations

import datetime as dt
import shlex
from typing import TYPE_CHECKING, Any

import pytest
import vm_helpers

if TYPE_CHECKING:
    from test_driver.machine import BaseMachine

MIB = 2**20
GIB = 2**30
# Where the machine is asked, and the file that keeps when a round last asked for cache.
SOCKET = "/run/summarizer-room.sock"
STAMP = "/run/summarizer-room/asked"
# The stand-in for the model, which summarizer-room.nix names to the machine.
MODEL = "/var/lib/stand-in-model"
# The files whose cache fills the machine's memory: on its disk, so reading one fills file cache.
FILES = "/var/lib/summarizer-room"
FILLS = ("one", "two", "three", "four", "five")
FILL = 700 * MIB
# A file whose cache a floor keeps while the room is made of the rest.
KEPT = 256 * MIB
# The group a floor keeps, at the top of the tree, where its floor holds against the machine.
FLOORED = "/sys/fs/cgroup/kept.slice"
# What the making says before each ask, and its journal.
ASKS = "asks for "
JOURNAL = "journalctl -b -u 'summarizer-room@*' -o cat --no-pager"
# How long a unit may take to start, read its files, or end.
APPEARING = dt.timedelta(seconds=120)
# Asks the machine as the summarizer does, printing each line it says, and hangs up after as
# many lines as it's told, or at the making's own end where that is none.
CLIENT = """
import socket, sys
asked = socket.socket(socket.AF_UNIX)
asked.connect(sys.argv[1])
for count, line in enumerate(asked.makefile(), 1):
    print(line, end="", flush=True)
    if count == int(sys.argv[2]):
        break
asked.close()
"""


class Room:
    """The machine's memory, and its room's making as an account asks for it."""

    def __init__(self, machine: BaseMachine, values: dict[str, Any]) -> None:
        """Act on that machine, running the values' programs."""
        self.machine = machine
        self.bash, self.bin, self.python = values["bash"], values["bin"], values["python"]
        self.model = int(values["model"])

    def free(self) -> int:
        """Give the memory no program or cache holds, in bytes."""
        said = self.machine.succeed("grep '^MemFree:' /proc/meminfo").split()
        return int(said[1]) * 1024

    def figure(self, path: str, file: str, name: str) -> int:
        """Give a named figure from one of a cgroup's files."""
        lines = self.machine.succeed(f"cat {path}/{file}").splitlines()
        return int(next(line.split()[1] for line in lines if line.startswith(f"{name} ")))

    def asks(self, account: str = "alice", *, hangs_up_after: int = 0) -> list[str]:
        """Ask the machine for the room as that account, and give each line it said."""
        ask = f"{self.python} -c {shlex.quote(CLIENT)} {SOCKET} {hangs_up_after}"
        return self.machine.succeed(f"su - {account} -c {shlex.quote(ask)}").splitlines()

    def emptied(self) -> None:
        """Leave no cache of the tests' files, no unit of theirs, and no round's mark."""
        self.machine.execute("systemctl stop keeps.service fills.service")
        self.machine.succeed(f"rm -f {STAMP}; sync; echo 1 > /proc/sys/vm/drop_caches")

    def fills(self, *names: str) -> None:
        """Have a unit under no floor read those files and end, their cache left in no group."""
        paths = " ".join(f"{FILES}/{name}" for name in names)
        self.machine.succeed(
            "systemd-run --wait --collect --unit=fills --slice=filler.slice"
            f" {self.bash} -c '{self.bin}/cat {paths} > /dev/null'"
        )

    def keeps(self, floor: int, *names: str) -> None:
        """Have a unit read those files and stay, in a group at the top whose floor keeps them."""
        paths = " ".join(f"{FILES}/{name}" for name in names)
        held = sum(FILL if name in FILLS else KEPT for name in names)
        self.machine.succeed(
            f"systemd-run --collect --unit=keeps --slice=kept.slice -p MemoryLow={floor}"
            f" {self.bash} -c '{self.bin}/cat {paths} > /dev/null; exec {self.bin}/sleep infinity'"
        )
        # A floor inside a group keeps nothing from the machine unless the group has one too.
        self.machine.succeed(f"systemctl set-property --runtime kept.slice MemoryLow={floor}")
        self.machine.wait_until_succeeds(
            f"[ $(grep '^file ' {FLOORED}/memory.stat | cut -d' ' -f2) -ge {held - 8 * MIB} ]",
            timeout=APPEARING,
        )

    def ended(self) -> None:
        """Wait until no making runs."""
        running = "systemctl list-units --no-legend --state=active,activating 'summarizer-room@*'"
        self.machine.wait_until_fails(f"{running} | grep -q .", timeout=APPEARING)


@pytest.fixture(scope="module")
def room(machine: BaseMachine, values: dict[str, Any]) -> Room:
    """Give the machine once its socket listens and the tests' files and stand-in are made."""
    vm_helpers.pace_the_driver({})
    machine.wait_for_unit("sockets.target")
    # What an ask of the tree's root gives is one kernel's answer, under the older lists.
    kernel = machine.succeed("uname -r").strip()
    assert kernel.startswith(f"{values['series']}."), (
        f"kernel-series.nix names {values['series']}, and the kernel given this check is {kernel}"
    )
    ranking = machine.succeed("cat /sys/kernel/mm/lru_gen/enabled").strip()
    assert ranking == "0x0000", f"the machine ranks pages by the multi-gen LRU: {ranking}"
    made = Room(machine, values)
    machine.succeed(
        f"mkdir -p {MODEL} {FILES} && {made.bin}/truncate -s {made.model} {MODEL}/model.bin"
    )
    for name, size in [*((name, FILL) for name in FILLS), ("kept", KEPT)]:
        machine.succeed(f"{made.bin}/head -c {size} /dev/zero > {FILES}/{name}")
    return made


def test_an_account_outside_the_administrators_cant_ask(room: Room) -> None:
    """An account outside the machine's administrators can't connect, and nothing is started."""
    refused = room.machine.fail(
        f"su - bob -c {shlex.quote(f'{room.python} -c {shlex.quote(CLIENT)} {SOCKET} 0')} 2>&1"
    )
    assert "Permission denied" in refused, refused
    said = room.machine.succeed(f"{JOURNAL} | grep -c call-transcripts || true").strip()
    assert said == "0", f"a making ran for an account that may not ask: {said} lines"


def test_a_room_only_floored_cache_could_make_is_asked_for_nothing(room: Room) -> None:
    """Where every group's cache is under a floor, nothing is asked and the cache stays."""
    room.emptied()
    # All but one of the files: what fits in the machine's memory with room to spare.
    room.keeps(4 * GIB, *FILLS[1:])
    held, free = room.figure(FLOORED, "memory.stat", "file"), room.free()
    assert free < room.model, f"the machine is free enough with its memory filled: {free}"
    said = room.asks()
    assert len(said) == 1, f"the machine said more than how it ended: {said}"
    assert said[0].startswith("short "), said
    assert said[0].endswith("so none is asked for"), said
    after = room.figure(FLOORED, "memory.stat", "file")
    assert held - after < 8 * MIB, f"cache under a floor went, nothing asked: {held} to {after}"
    room.machine.fail(f"test -e {STAMP}")


def test_the_room_is_made_of_cache_no_floor_keeps_and_a_floors_cache_stays(room: Room) -> None:
    """The room is made a step at a time of cache under no floor, and a floor's cache stays."""
    room.emptied()
    room.keeps(GIB, "kept")
    room.fills(*FILLS)
    held, taken = (
        room.figure(FLOORED, "memory.stat", "file"),
        room.figure(FLOORED, "memory.events", "low"),
    )
    free = room.free()
    assert free < room.model, f"the machine is free enough with its memory filled: {free}"
    said = room.asks()
    assert said[-1] == "made", said
    steps = said[:-1]
    assert len(steps) >= 2, f"a room over a step short was made in under two asks: {said}"
    assert all(step.startswith(ASKS) for step in steps), said
    assert room.free() >= room.model, f"the room said made isn't free: {room.free()}"
    after = room.figure(FLOORED, "memory.stat", "file")
    assert held - after < 8 * MIB, f"cache under a floor went with the rest: {held} to {after}"
    counted = room.figure(FLOORED, "memory.events", "low")
    assert counted == taken, f"a floor was taken from across the making: {taken} to {counted}"
    room.machine.succeed(f"test -e {STAMP}")


def test_a_round_that_asked_is_followed_by_none_for_ten_minutes(room: Room) -> None:
    """Within ten minutes of a round that asked for cache, the next is turned back unasked."""
    room.emptied()
    room.fills(*FILLS)
    assert room.asks()[-1] == "made"
    room.fills(*FILLS)
    free = room.free()
    assert free < room.model, f"the machine is free enough with its memory filled: {free}"
    said = room.asks()
    assert len(said) == 1, f"a round was begun within ten minutes of one: {said}"
    assert said[0].startswith("short a round of asks for its room ended "), said
    assert room.free() < room.model, "cache was given to a round turned back"


def test_the_asking_ends_when_whoever_asked_hangs_up(room: Room) -> None:
    """A summarizer ended mid-round is asked no more for: the round ends at the step under way."""
    room.emptied()
    room.fills(*FILLS)
    said = room.asks(hangs_up_after=1)
    assert len(said) == 1, said
    assert said[0].startswith(ASKS), said
    room.ended()
    journal = room.machine.succeed(JOURNAL)
    assert "nobody waits for its room any more" in journal, journal
    assert room.free() < room.model, f"a room nobody waited for was made: {room.free()}"
