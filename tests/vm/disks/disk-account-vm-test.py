"""A Btrfs disk's account, counted by the machine's guard from the disk's own trees, in a VM.

disk-account.nix, beside this, runs this through pytest inside the driver (tests/lib/vm_pytest.py),
and its opening comment says what the test proves. The tests share one layout of /home, laid once:
two work trees that are subvolumes and one that is a folder, a quest's scratch, a file of the
account's own and a swap file, each of bytes that don't compress, so what each takes on the disk
is its size.
"""

from __future__ import annotations

import json
from datetime import timedelta
from typing import TYPE_CHECKING, Any

import pytest
from vm_helpers import as_account

if TYPE_CHECKING:
    from test_driver.machine import BaseMachine

# The guard, on the machine's path.
GUARD = "/run/current-system/sw/bin/disk-guard"
# Where the machine's guard keeps what it counted, for any account to read.
KEPT = "/var/lib/disk-guard/account.json"
MIB = 1 << 20
# The subvolumes the layout makes of /home: its first, two work trees and the swap file's.
SUBVOLUMES = 4
# The most a count reads once a tree was written to: that tree, and the first subvolume, where
# the home's own state is written at any time.
CHANGED = 2
# How long the guard may take to count a small disk, or to beat: a few of its steps.
SOON = timedelta(minutes=3)


def held(said: dict[str, Any], name: str) -> dict[str, Any]:
    """Give the class an account names so."""
    found: dict[str, Any] = next(held for held in said["classes"] if held["name"] == name)
    return found


def item(said: dict[str, Any], name: str, thing: str) -> tuple[int, int]:
    """Give what one thing of a class holds: its own bytes, and those it shares."""
    found = next(item for item in held(said, name)["items"] if item["name"] == thing)
    return found["own_bytes"], found["shared_bytes"]


def counted(machine: BaseMachine) -> dict[str, Any]:
    """Count /home as root, once what was written is on the disk, and give its account."""
    machine.succeed("sync -f /home")
    said: dict[str, Any] = json.loads(machine.succeed(f"{GUARD} account --count --json /home"))
    return said


def last_count(machine: BaseMachine) -> dict[str, Any]:
    """Give what the machine's guard keeps of its last count of /home."""
    kept: list[dict[str, Any]] = json.loads(machine.succeed(f"cat {KEPT}"))
    assert len(kept) == 1, kept
    return kept[0]


@pytest.fixture(scope="module")
def laid_out(machine: BaseMachine) -> BaseMachine:
    """Give the machine with /home laid out as the module's opening says."""
    machine.wait_for_unit("multi-user.target")
    machine.succeed("loginctl enable-linger joel")
    machine.wait_for_unit("user@1000.service")
    as_account(
        machine,
        "mkdir -p trees/plain scratch/quest-1/deep"
        " && btrfs subvolume create trees/a && btrfs subvolume create trees/b"
        " && head -c 8M /dev/urandom > trees/a/big"
        " && cp --reflink=always trees/a/big trees/b/copy"
        " && head -c 4M /dev/urandom > trees/b/own"
        " && head -c 2M /dev/urandom > trees/plain/file"
        " && head -c 3M /dev/urandom > scratch/quest-1/deep/out"
        " && head -c 1M /dev/urandom > notes",
    )
    # A swap file in a subvolume of its own, as a workstation's is.
    machine.succeed(
        "btrfs subvolume create /home/swap"
        " && btrfs filesystem mkswapfile --size 64m /home/swap/swapfile"
        " && swapon /home/swap/swapfile"
    )
    return machine


def test_an_account_says_a_btrfs_disks_own_lines_which_sum_to_it(laid_out: BaseMachine) -> None:
    """An account says a mounted Btrfs disk's own lines, which sum to the disk."""
    said = json.loads(as_account(laid_out, f"{GUARD} account --json /home"))
    pool = said["btrfs"]
    assert pool["devices_bytes"] == 4 << 30, said
    assert sum(line["bytes"] for line in said["lines"]) == pool["devices_bytes"], said
    assert 0 < pool["metadata"]["stored_bytes"] < pool["metadata"]["chunks_bytes"], said
    assert said["free_bytes"] <= pool["data"]["empty_bytes"] + pool["unallocated_bytes"], said
    words = as_account(laid_out, f"{GUARD} account /home")
    assert "only a balance hands those chunks back" in words, words


def test_the_machines_guard_counts_a_btrfs_disk_by_itself(laid_out: BaseMachine) -> None:
    """The machine's guard counts its Btrfs disk from its own unit and journals what it read."""
    laid_out.wait_until_succeeds(f"jq -e 'length == 1' {KEPT}", timeout=SOON)
    walked = 'select(.event == "walk" and .step == "account")'
    journal = "/var/lib/disk-guard/journal.jsonl"
    laid_out.wait_until_succeeds(f"jq -e '{walked} | .seconds >= 0' {journal}", timeout=SOON)
    said = json.loads(as_account(laid_out, f"{GUARD} account --json /home"))
    assert said["counted_at"] is not None, said
    assert laid_out.succeed("stat -c %a /var/lib/disk-guard/account").strip() == "700"


def test_each_tree_and_quest_is_counted_in_what_only_it_holds_and_what_it_shares(
    laid_out: BaseMachine,
) -> None:
    """Counted when asked, each tree, quest and class holds what the test laid in it."""
    said = counted(laid_out)
    assert item(said, "work trees", "a") == (0, 8 * MIB), said
    assert item(said, "work trees", "b") == (4 * MIB, 8 * MIB), said
    assert item(said, "work trees", "plain") == (2 * MIB, 0), said
    trees = held(said, "work trees")
    assert (trees["own_bytes"], trees["shared_bytes"]) == (14 * MIB, 0), said
    assert trees["made_by"] == "the test", said
    assert item(said, "quests' scratch", "quest-1") == (3 * MIB, 0), said
    assert held(said, "swap files")["own_bytes"] == 64 * MIB, said
    # The account's notes, and what its guard and its manager keep in the home.
    assert MIB <= held(said, "rest of home")["own_bytes"] < 8 * MIB, said
    assert said["shared_between_classes_bytes"] == 0, said
    own = sum(held["own_bytes"] for held in said["classes"])
    assert own + said["uncounted_bytes"] == said["divided_bytes"], said
    assert said["uncounted_bytes"] < 2 * MIB, said
    words = as_account(laid_out, f"{GUARD} account /home")
    for line in (
        "THE LARGEST IN EACH",
        "work trees: b",
        "quests' scratch: quest-1",
        "counted them at",
    ):
        assert line in words, words


def test_a_subvolume_nothing_changed_isnt_read_again_and_one_written_to_is(
    laid_out: BaseMachine,
) -> None:
    """A second count reads only what changed, and deleting a copy makes the run its tree's own."""
    counted(laid_out)
    counted(laid_out)
    again = last_count(laid_out)
    assert again["subvolumes"] == SUBVOLUMES, again
    assert again["read"] < CHANGED, again
    as_account(laid_out, "head -c 1M /dev/urandom > trees/b/more && rm trees/b/copy")
    said = counted(laid_out)
    assert 1 <= last_count(laid_out)["read"] <= CHANGED, last_count(laid_out)
    assert item(said, "work trees", "b") == (5 * MIB, 0), said
    assert item(said, "work trees", "a") == (8 * MIB, 0), said
    # Put back as it was laid, for whichever test runs next.
    as_account(laid_out, "rm trees/b/more && cp --reflink=always trees/a/big trees/b/copy")


def test_only_root_counts_a_disk_and_reads_the_runs_kept(laid_out: BaseMachine) -> None:
    """An account may neither count the disk nor read the runs the count keeps."""
    counted(laid_out)
    refused = as_account(laid_out, f"{GUARD} account --count /home 2>&1", succeed=False)
    assert "only root can read a disk's trees" in refused, refused
    as_account(laid_out, "ls /var/lib/disk-guard/account", succeed=False)
    kept = laid_out.succeed("find /var/lib/disk-guard/account -name '*.runs' | wc -l").strip()
    assert int(kept) >= SUBVOLUMES, kept


def test_the_accounts_guard_keeps_the_days_most_swap_in_use(laid_out: BaseMachine) -> None:
    """The account's guard keeps the day's most swap in use, which its account then says."""
    laid_out.wait_for_unit("disk-guard.service", "joel")
    kept = "/home/joel/.local/state/disk-guard/swap.json"
    laid_out.wait_until_succeeds(f"test -s {kept}", timeout=SOON)
    said = json.loads(as_account(laid_out, f"{GUARD} account --json /home"))
    assert len(said["swap_peaks"]) == 1, said
    assert said["swap_peaks"][0]["used_bytes"] >= 0, said
    assert said["swap_files"][0]["bytes"] == 64 * MIB - 4096, said
