"""The machine making the call summarizer's room out of its idle cache, in a virtual machine.

summarizer-room.nix, beside this, runs this through pytest inside the driver
(tests/lib/vm_pytest.py), and its opening comment says what stands in for the model. Each test
fills the machine's memory with the cache of its own reads first, under a floor or under none,
takes away the mark of the round before it, and reads the journal only from its own start, so
any test runs alone with `-k` and in any order.
"""

from __future__ import annotations

import datetime as dt
import re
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
# Where the machine is asked for the smaller model's room, and that model's stand-in.
SMALLER_SOCKET = "/run/summarizer-room-smaller.sock"
SMALLER_MODEL = "/var/lib/stand-in-smaller"
# The files whose cache fills the machine's memory: on its disk, so reading one fills file cache.
FILES = "/var/lib/summarizer-room"
FILLS = ("one", "two", "three", "four", "five")
FILL = 700 * MIB
# A file whose cache a floor keeps while the room is made of the rest.
KEPT = 256 * MIB
# The tree of groups, and the group at its top a floor keeps, where its floor holds against the
# machine.
GROUPS = "/sys/fs/cgroup"
FLOORED = f"{GROUPS}/kept.slice"
# What the making says before each ask, its journal, and whether one runs.
ASKS = "asks for "
MAKINGS = ("'summarizer-room@*'", "'summarizer-room-smaller@*'")
JOURNAL = f"journalctl -b -q -u {' -u '.join(MAKINGS)} -o cat --no-pager"
RUNNING = f"systemctl list-units --no-legend --state=active,activating {' '.join(MAKINGS)}"
# How many connections the machine's socket has taken.
TAKEN = "systemctl show summarizer-room.socket --property=NAccepted --value"
# More connections than systemd lets a socket take in two seconds before it holds it to a limit.
FLOOD = 400
# How long a unit may take to start, read its files, or end.
APPEARING = dt.timedelta(seconds=120)
# Asks the machine as the summarizer does, printing each line it says, and hangs up after as
# many lines as it's told, or at the making's own end where that is none. A machine that says
# nothing for two minutes has failed it.
CLIENT = """
import socket, sys
asked = socket.socket(socket.AF_UNIX)
asked.settimeout(120)
asked.connect(sys.argv[1])
for count, line in enumerate(asked.makefile(), 1):
    print(line, end="", flush=True)
    if count == int(sys.argv[2]):
        break
asked.close()
"""
# Connects as often as it's told and hangs up each time, as fast as it can.
FLOODER = """
import socket, sys
for _ in range(int(sys.argv[2])):
    asked = socket.socket(socket.AF_UNIX)
    asked.connect(sys.argv[1])
    asked.close()
"""


class Room:
    """The machine's memory, and its room's making as an account asks for it."""

    def __init__(self, machine: BaseMachine, values: dict[str, Any]) -> None:
        """Act on that machine, running the values' programs."""
        self.machine = machine
        self.bash, self.bin, self.python = values["bash"], values["bin"], values["python"]
        self.model, self.smaller = int(values["model"]), int(values["smaller"])
        self.cursor = ""

    def free(self) -> int:
        """Give the memory no program or cache holds, in bytes."""
        said = self.machine.succeed("grep '^MemFree:' /proc/meminfo").split()
        return int(said[1]) * 1024

    def counted(self, group: str, file: str, name: str) -> int:
        """Give a named figure from one of a group's files."""
        find = f'$1 == "{name}" {{ print $2 }}'
        return int(self.machine.succeed(f"awk {shlex.quote(find)} {group}/{file}"))

    def asking(self, hangs_up_after: int = 0, at: str = SOCKET) -> str:
        """Give the command that asks the machine for the room and prints each line it said."""
        return f"{self.python} -c {shlex.quote(CLIENT)} {at} {hangs_up_after}"

    def asks(
        self, account: str = "alice", *, hangs_up_after: int = 0, at: str = SOCKET
    ) -> list[str]:
        """Ask the machine for the room as that account, and give each line it said."""
        ask = shlex.quote(self.asking(hangs_up_after, at))
        return self.machine.succeed(f"su - {account} -c {ask}").splitlines()

    def taken(self) -> int:
        """Give how many connections the machine's socket has taken."""
        return int(self.machine.succeed(TAKEN))

    def emptied(self) -> None:
        """Leave no cache of the tests' files, no unit of theirs, no making and no round's mark."""
        # Each by itself: asked for both, systemd stops neither where one isn't loaded.
        for unit in ("keeps", "fills"):
            self.machine.execute(f"systemctl stop {unit}.service")
        self.ended()
        self.machine.succeed(f"rm -f {STAMP}; sync; echo 1 > /proc/sys/vm/drop_caches")
        # What a making says from here on is this test's own.
        self.cursor = vm_helpers.journal_cursor(
            self.machine.succeed("journalctl -b --lines=1 --show-cursor --output=cat")
        )

    def said(self) -> str:
        """Give what the makings wrote in the journal since the machine was last emptied."""
        self.machine.succeed("journalctl --sync")
        # journalctl fails where it finds no entry, which is an answer here: nothing was said.
        _, said = self.machine.execute(f"{JOURNAL} --after-cursor={shlex.quote(self.cursor)}")
        return said

    def fills(self, *names: str, twice: bool = False) -> None:
        """Have a unit under no floor read those files and end, their cache left in no group.

        Read twice, the kernel takes their cache for used and keeps it on its active list.
        """
        paths = " ".join([f"{FILES}/{name}" for name in names] * (2 if twice else 1))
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
        self.machine.wait_until_fails(f"{RUNNING} | grep -q .", timeout=APPEARING)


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
    machine.succeed(
        f"mkdir -p {SMALLER_MODEL}"
        f" && {made.bin}/truncate -s {made.smaller} {SMALLER_MODEL}/model.bin"
    )
    for name, size in [*((name, FILL) for name in FILLS), ("kept", KEPT)]:
        machine.succeed(f"{made.bin}/head -c {size} /dev/zero > {FILES}/{name}")
    return made


def test_an_account_outside_the_administrators_cant_ask(room: Room) -> None:
    """An account outside the machine's administrators can't connect, and nothing is started."""
    room.emptied()
    before = room.taken()
    refused = room.machine.fail(f"su - bob -c {shlex.quote(room.asking())} 2>&1")
    assert "Permission denied" in refused, refused
    after = room.taken()
    assert after == before, f"the socket took a connection from bob: {before} to {after}"
    assert room.said() == "", f"a making ran for an account that may not ask: {room.said()}"


def test_a_room_only_floored_cache_could_make_is_asked_for_nothing(room: Room) -> None:
    """Where every group's cache is under a floor, nothing is asked and the cache stays."""
    room.emptied()
    # All but one of the files: what fits in the machine's memory with room to spare.
    room.keeps(4 * GIB, *FILLS[1:])
    held, free = room.counted(FLOORED, "memory.stat", "file"), room.free()
    assert free < room.model, f"the machine is free enough with its memory filled: {free}"
    said = room.asks()
    assert len(said) == 1, f"the machine said more than how it ended: {said}"
    assert said[0].startswith("short "), said
    assert said[0].endswith("so none is asked for"), said
    after = room.counted(FLOORED, "memory.stat", "file")
    assert held - after < 8 * MIB, f"cache under a floor went, nothing asked: {held} to {after}"
    room.machine.fail(f"test -e {STAMP}")


def test_the_room_is_made_of_cache_no_floor_keeps_and_a_floors_cache_stays(room: Room) -> None:
    """The room is made a step at a time of cache under no floor, and a floor's cache stays.

    The cache was read twice with room to hold it all, so the kernel's older lists keep it as
    active: a making that counted idle cache by the inactive list alone would find the room
    out of reach.
    """
    room.emptied()
    room.keeps(GIB, "kept")
    # All but one of the files: read twice, none is let go between its two reads.
    room.fills(*FILLS[1:], twice=True)
    held, taken = (
        room.counted(FLOORED, "memory.stat", "file"),
        room.counted(FLOORED, "memory.events", "low"),
    )
    free = room.free()
    assert free < room.model, f"the machine is free enough with its memory filled: {free}"
    inactive = room.counted(GROUPS, "memory.stat", "inactive_file")
    assert free + inactive < room.model, (
        f"the inactive list alone could make the room: {inactive} with {free} free"
    )
    said = room.asks()
    assert said[-1] == "made", said
    steps = said[:-1]
    assert len(steps) > 1, f"a room over a step short was made in under two asks: {said}"
    assert all(step.startswith(ASKS) for step in steps), said
    assert room.free() >= room.model, f"the room said made isn't free: {room.free()}"
    after = room.counted(FLOORED, "memory.stat", "file")
    assert held - after < 8 * MIB, f"cache under a floor went with the rest: {held} to {after}"
    counted = room.counted(FLOORED, "memory.events", "low")
    assert counted == taken, f"a floor was taken from across the making: {taken} to {counted}"
    room.machine.succeed(f"test -e {STAMP}")
    weighed = re.search(r"of the (\d+) MiB of idle cache above the floors", room.said())
    assert weighed, f"the making didn't say the idle cache it weighed: {room.said()}"
    assert int(weighed[1]) * MIB > inactive, (
        f"the making weighed {weighed[1]} MiB idle, no more than the inactive list's {inactive}"
    )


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
    assert said[0].startswith("rested a round asked for its room "), said
    assert room.free() < room.model, "cache was given to a round turned back"


def test_the_smaller_models_room_is_made_at_its_own_socket_and_rests_the_larger(
    room: Room,
) -> None:
    """The smaller model's socket makes a room of that model's size, and the larger's rests.

    The two sockets keep one round's time: the machine gives its idle cache once in ten
    minutes, whichever model the round was for.
    """
    room.emptied()
    room.fills(*FILLS)
    free = room.free()
    assert free < room.smaller, f"the machine is free enough with its memory filled: {free}"
    said = room.asks(at=SMALLER_SOCKET)
    assert said[-1] == "made", said
    assert room.free() >= room.smaller, f"the room said made isn't free: {room.free()}"
    sized = re.search(r"the summarizer makes its room of (\d+) MiB", room.said())
    assert sized, f"the making didn't say the room it makes: {room.said()}"
    assert int(sized[1]) * MIB == room.smaller + GIB, (
        f"the smaller's socket made a room of {sized[1]} MiB, not its own model's"
    )
    after = room.asks()
    assert len(after) == 1, f"the larger's round was begun within ten minutes of one: {after}"
    assert after[0].startswith("rested a round asked for its room "), after


def test_the_asking_ends_when_whoever_asked_hangs_up(room: Room) -> None:
    """A summarizer ended mid-round is asked no more for: the round ends at the step under way.

    The round it left asked, and marked anew a stamp an hour old: the next rests for it.
    """
    room.emptied()
    room.machine.succeed(f"mkdir -p $(dirname {STAMP}) && touch -d '1 hour ago' {STAMP}")
    room.fills(*FILLS)
    said = room.asks(hangs_up_after=1)
    assert [step.startswith(ASKS) for step in said] == [True], said
    room.ended()
    journal = room.said()
    assert "nobody waits for its room any more" in journal, journal
    assert room.free() < room.model, f"a room nobody waited for was made: {room.free()}"
    after = room.asks()
    assert len(after) == 1, f"a round was begun after one cut short: {after}"
    assert after[0].startswith("rested a round asked for its room "), after


def test_a_second_asker_is_hung_up_on_while_a_round_is_made(room: Room) -> None:
    """One making runs at a time: whoever connects during a round hears nothing and is let go."""
    room.emptied()
    room.fills(*FILLS)
    first, second = "/run/first-asker", "/run/second-asker"
    # The second asks as root, with no login between it and the round under way.
    room.machine.succeed(
        f"su - alice -c {shlex.quote(room.asking())} > {first} &"
        f" for _ in $(seq 400); do {RUNNING} | grep -q . && break; sleep 0.05; done;"
        f" {room.asking()} > {second}; wait"
    )
    heard = room.machine.succeed(f"cat {first}").splitlines()
    assert heard[-1:] == ["made"], f"the first asker's room wasn't made: {heard}"
    beside = room.machine.succeed(f"cat {second}")
    assert beside == "", f"a second asker was answered while a round was made: {beside}"
    rounds = room.said().count("the summarizer makes its room")
    assert rounds == 1, f"{rounds} rounds were begun for two askers at once: {room.said()}"


def test_a_flood_of_connections_leaves_the_socket_taking_asks(room: Room) -> None:
    """Connections past systemd's limit slow the socket and don't fail it: the next is answered."""
    room.emptied()
    flood = f"{room.python} -c {shlex.quote(FLOODER)} {SOCKET} {FLOOD}"
    room.machine.succeed(f"su - alice -c {shlex.quote(flood)}")
    # An ask that lands while the flood's last connections are let go is hung up on as any
    # second asker is; with no cache filled, the first that is heard finds the room free.
    said: list[str] = []
    for _ in range(60):
        said = room.asks()
        if said:
            break
        room.machine.succeed("sleep 1")
    assert said == ["made"], f"the socket answered otherwise after a flood: {said}"
    room.machine.succeed("systemctl is-active summarizer-room.socket")
