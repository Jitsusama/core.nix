"""A swap file on Btrfs is cut down where it stands, or grown, and the kernel swaps to it after.

swap-file.nix, beside this, runs this through pytest inside the driver (tests/lib/vm_pytest.py),
and its opening comment says what the test proves. Each test makes the swap file it starts from, as
`btrfs filesystem mkswapfile` makes one when a machine installs, so any runs alone with `-k`. The
machine has 1 GiB of memory, which the sizes asked for are read against. The tests need no value
from Nix.
"""

from __future__ import annotations

from typing import TYPE_CHECKING

import pytest

if TYPE_CHECKING:
    from test_driver.machine import BaseMachine

SWAP = "/swap/swapfile"
MIB = 1024 * 1024
# What the kernel leaves out of a swap file's size for its header, a page.
HEADER = 4096
# How a run ends that was asked for what the machine's configuration can't have.
CONFIG = 78


@pytest.fixture(scope="module")
def disk(machine: BaseMachine) -> BaseMachine:
    """Give the machine once its Btrfs disk is mounted at /swap."""
    machine.wait_for_unit("swap.mount")
    return machine


def made(machine: BaseMachine, size: str) -> None:
    """Make the swap file afresh at a size, not swapped to."""
    # Whatever a test before left: swapped to, there, or neither.
    machine.succeed(f"swapoff {SWAP} 2>/dev/null || true; rm -f {SWAP}")
    machine.succeed(f"btrfs filesystem mkswapfile --size {size} {SWAP}")


def takes(machine: BaseMachine) -> int:
    """Give the bytes the swap file is."""
    return int(machine.succeed(f"stat -c %s {SWAP}"))


def swapped_to(machine: BaseMachine) -> int:
    """Swap to the file, give the bytes the kernel then swaps to, and stop swapping to it."""
    machine.succeed(f"swapon {SWAP}")
    listed = machine.succeed(f"swapon --show=NAME,SIZE --bytes --noheadings {SWAP}").split()
    machine.succeed(f"swapoff {SWAP}")
    assert listed[:1] == [SWAP], f"the kernel lists no swap at {SWAP}: {listed}"
    return int(listed[1])


def free(machine: BaseMachine) -> int:
    """Give the bytes free on the swap file's disk, once what was done is written."""
    machine.succeed("btrfs filesystem sync /swap")
    return int(machine.succeed("df --output=avail -B1 /swap | tail -n 1"))


def test_a_bigger_file_is_cut_down_where_it_stands_and_swapped_to(disk: BaseMachine) -> None:
    """A bigger file is cut down where it stands, the same file, and the kernel swaps to it."""
    made(disk, "2G")
    before = disk.succeed(f"stat -c %i {SWAP}")
    said = disk.succeed(f"swap-file-sized {SWAP} 1536M")
    assert "was cut down" in said, f"it said: {said}"
    assert takes(disk) == 1536 * MIB
    assert disk.succeed(f"stat -c %i {SWAP}") == before, "the file was made again"
    assert swapped_to(disk) == 1536 * MIB - HEADER


def test_a_file_cut_down_gives_its_room_back(disk: BaseMachine) -> None:
    """What's cut off a swap file is free on the disk again."""
    made(disk, "2G")
    before = free(disk)
    # Btrfs keeps whole the extent the new end lands in, 256 MiB at most, so a
    # size no extent ends on gives back what's cut less up to that much.
    disk.succeed(f"swap-file-sized {SWAP} 1500M")
    gained = free(disk) - before
    assert gained >= (548 - 256) * MIB, f"cutting 548 MiB off gave back {gained} bytes"


def test_a_start_cut_short_leaves_swap_and_the_next_finishes(disk: BaseMachine) -> None:
    """With its header written for less and its end left, it swaps, and the next run cuts it."""
    made(disk, "2G")
    # As swap-file-sized leaves it when it's stopped before it cuts the end off.
    disk.succeed(f"mkswap --quiet {SWAP} {1536 * 1024}")
    assert takes(disk) == 2048 * MIB
    assert swapped_to(disk) == 1536 * MIB - HEADER
    disk.succeed(f"swap-file-sized {SWAP} 1536M")
    assert takes(disk) == 1536 * MIB
    assert swapped_to(disk) == 1536 * MIB - HEADER


def test_a_file_in_use_stays_as_it_is(disk: BaseMachine) -> None:
    """A file the kernel swaps to is left alone, and it says what the next start does."""
    made(disk, "2G")
    disk.succeed(f"swapon {SWAP}")
    said = disk.succeed(f"swap-file-sized {SWAP} 1536M")
    disk.succeed(f"swapoff {SWAP}")
    assert "is in use" in said, f"it said: {said}"
    assert "cut down to 1536M" in said, f"it said: {said}"
    assert takes(disk) == 2048 * MIB
    assert swapped_to(disk) == 2048 * MIB - HEADER


def test_a_file_asked_to_be_smaller_than_the_memory_stays(disk: BaseMachine) -> None:
    """A size under the machine's memory, which a hibernation needs, cuts nothing and fails."""
    made(disk, "2G")
    ended, said = disk.execute(f"swap-file-sized {SWAP} 512M")
    assert ended == CONFIG, f"it ended {ended}, saying: {said}"
    assert "less than the memory's" in said, f"it said: {said}"
    assert takes(disk) == 2048 * MIB
    assert swapped_to(disk) == 2048 * MIB - HEADER


def test_a_smaller_file_grows_and_is_swapped_to(disk: BaseMachine) -> None:
    """A smaller file is made again bigger, and the kernel swaps to it."""
    made(disk, "1G")
    said = disk.succeed(f"swap-file-sized {SWAP} 2G")
    assert "grew" in said, f"it said: {said}"
    assert takes(disk) == 2048 * MIB
    assert swapped_to(disk) == 2048 * MIB - HEADER
