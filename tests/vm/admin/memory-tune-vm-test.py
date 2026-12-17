"""The machine's administrators tune the kernel's memory with no password, and no more.

memory-tune.nix, beside this, runs this through pytest inside the driver (tests/lib/vm_pytest.py).
An account in wheel sets the watermarks' spacing, transparent huge pages, the multi-gen LRU,
swappiness, swap's read-ahead, proactive compaction, the free memory floor, defrag_mode,
zswap's shrinker and who makes a huge page's room to a listed value, as an agent measuring
them under load would, outside any session. An account outside wheel can't, and an
administrator can't set a value the rules don't list.
An account holding two thousand pipes still gets a new one at its whole size, and may grow
it, where the kernel's own limit would hand it a small one that can't grow.
An administrator sets how often the root filesystem commits the same way, by a unit that
remounts it: the machine's root here is ext4, which takes the interval by the word Btrfs does.
Each test puts what it changed back as it ends, so any runs alone.
"""

from __future__ import annotations

from typing import TYPE_CHECKING

import pytest

if TYPE_CHECKING:
    from collections.abc import Iterator

    from test_driver.machine import BaseMachine

SCALE = "/proc/sys/vm/watermark_scale_factor"
HUGEPAGES = "/sys/kernel/mm/transparent_hugepage/enabled"
LRU_GEN = "/sys/kernel/mm/lru_gen/enabled"
SWAPPINESS = "/proc/sys/vm/swappiness"
PAGE_CLUSTER = "/proc/sys/vm/page-cluster"
COMPACTION = "/proc/sys/vm/compaction_proactiveness"
MIN_FREE = "/proc/sys/vm/min_free_kbytes"
DEFRAG = "/proc/sys/vm/defrag_mode"
ZSWAP_SHRINKER = "/sys/module/zswap/parameters/shrinker_enabled"
HUGEPAGE_ROOM = "/sys/kernel/mm/transparent_hugepage/defrag"
PIPE_ROOM = "/proc/sys/fs/pipe-user-pages-soft"

# The stand-in that holds pipes open as the account running it, where memory-tune.nix puts it.
PIPES = "/etc/memory-tune/pipes.py"


def start(machine: BaseMachine, account: str, unit: str) -> tuple[int, str]:
    """Start a unit as an account, and give the status and all it said."""
    return machine.execute(f"runuser -u {account} -- systemctl start {unit} 2>&1")


def read(machine: BaseMachine, file: str) -> str:
    """Give a kernel setting as its file says it."""
    return machine.succeed(f"cat {file}").strip()


def new_pipe(machine: BaseMachine, account: str) -> list[str]:
    """Give a new pipe's bytes, as made and as grown, for an account with two thousand open."""
    return machine.succeed(f"runuser -u {account} -- python3 {PIPES} 2000").split()


def chosen(setting: str) -> str:
    """Give the bracketed choice of a setting that lists every choice, as huge pages do."""
    return setting.split("[", 1)[1].split("]", 1)[0]


@pytest.fixture
def reverted(machine: BaseMachine) -> Iterator[BaseMachine]:
    """Give the booted machine, and put every setting back as the test ends."""
    machine.wait_for_unit("multi-user.target")
    scale = read(machine, SCALE)
    hugepages = chosen(read(machine, HUGEPAGES))
    lru_gen = read(machine, LRU_GEN)
    swappiness = read(machine, SWAPPINESS)
    page_cluster = read(machine, PAGE_CLUSTER)
    compaction = read(machine, COMPACTION)
    min_free = read(machine, MIN_FREE)
    defrag = read(machine, DEFRAG)
    zswap_shrinker = read(machine, ZSWAP_SHRINKER)
    hugepage_room = chosen(read(machine, HUGEPAGE_ROOM))
    pipe_room = read(machine, PIPE_ROOM)
    yield machine
    machine.succeed(f"echo {hugepage_room} > {HUGEPAGE_ROOM}")
    machine.succeed(f"sysctl -w fs.pipe-user-pages-soft={pipe_room}")
    machine.succeed(f"echo {zswap_shrinker} > {ZSWAP_SHRINKER}")
    machine.succeed(f"sysctl -w vm.defrag_mode={defrag}")
    machine.succeed(f"sysctl -w vm.min_free_kbytes={min_free}")
    machine.succeed(f"sysctl -w vm.compaction_proactiveness={compaction}")
    machine.succeed(f"sysctl -w vm.page-cluster={page_cluster}")
    machine.succeed(f"sysctl -w vm.swappiness={swappiness}")
    machine.succeed(f"sysctl -w vm.watermark_scale_factor={scale}")
    machine.succeed(f"echo {hugepages} > {HUGEPAGES}")
    machine.succeed(f"echo {lru_gen} > {LRU_GEN}")


def test_an_administrator_spaces_the_watermarks_without_a_password(
    reverted: BaseMachine,
) -> None:
    status, said = start(reverted, "someone", "memory-watermarks@100")
    assert status == 0, said
    assert read(reverted, SCALE) == "100"


def test_an_administrator_chooses_huge_pages_without_a_password(reverted: BaseMachine) -> None:
    status, said = start(reverted, "someone", "memory-hugepages@always")
    assert status == 0, said
    assert chosen(read(reverted, HUGEPAGES)) == "always"


def test_an_administrator_turns_the_multi_gen_lru_on_and_off_over_the_older_ranking_at_boot(
    reverted: BaseMachine,
) -> None:
    assert read(reverted, LRU_GEN) == "0x0000", "the machine booted on the multi-gen LRU"
    for value, off in (("y", False), ("n", True)):
        status, said = start(reverted, "someone", f"memory-lru-gen@{value}")
        left = read(reverted, LRU_GEN)
        assert (status, left == "0x0000") == (0, off), f"@{value} left {left}: {said}"


def test_an_administrator_sets_swappiness_without_a_password(reverted: BaseMachine) -> None:
    status, said = start(reverted, "someone", "memory-swappiness@100")
    assert status == 0, said
    assert read(reverted, SWAPPINESS) == "100", "swappiness wasn't set"


def test_the_machine_boots_swapping_at_60(reverted: BaseMachine) -> None:
    swappiness = read(reverted, SWAPPINESS)
    assert swappiness == "60", f"booted with swappiness at {swappiness}"


def test_an_administrator_sets_swaps_read_ahead_without_a_password(reverted: BaseMachine) -> None:
    status, said = start(reverted, "someone", "memory-page-cluster@3")
    assert status == 0, said
    assert read(reverted, PAGE_CLUSTER) == "3", "page-cluster wasn't set"


def test_an_administrator_sets_proactive_compaction_without_a_password(
    reverted: BaseMachine,
) -> None:
    status, said = start(reverted, "someone", "memory-compaction@60")
    assert status == 0, said
    assert read(reverted, COMPACTION) == "60", "compaction_proactiveness wasn't set"


def test_the_machine_boots_compacting_ahead_at_40(reverted: BaseMachine) -> None:
    compaction = read(reverted, COMPACTION)
    assert compaction == "40", f"booted with compaction_proactiveness at {compaction}"


def test_an_administrator_sets_the_free_memory_floor_without_a_password(
    reverted: BaseMachine,
) -> None:
    status, said = start(reverted, "someone", "memory-min-free@131072")
    assert status == 0, said
    assert read(reverted, MIN_FREE) == "131072", "min_free_kbytes wasn't set"


def test_an_administrator_turns_defrag_mode_on_and_off_without_a_password(
    reverted: BaseMachine,
) -> None:
    for mode in ("1", "0"):
        status, said = start(reverted, "someone", f"memory-defrag-mode@{mode}")
        assert status == 0, said
        assert read(reverted, DEFRAG) == mode, f"defrag_mode wasn't set to {mode}"


def test_the_machine_boots_with_zswaps_shrinker_on(reverted: BaseMachine) -> None:
    shrinker = read(reverted, ZSWAP_SHRINKER)
    assert shrinker == "Y", f"booted with zswap's shrinker at {shrinker}"


def test_an_administrator_turns_zswaps_shrinker_on_and_off_without_a_password(
    reverted: BaseMachine,
) -> None:
    for given, said_back in (("n", "N"), ("y", "Y")):
        status, said = start(reverted, "someone", f"memory-zswap-shrinker@{given}")
        assert status == 0, said
        shrinker = read(reverted, ZSWAP_SHRINKER)
        assert shrinker == said_back, f"zswap's shrinker read {shrinker} after {given}"


def test_an_administrator_defers_a_huge_pages_room_and_puts_it_back_without_a_password(
    reverted: BaseMachine,
) -> None:
    for word in ("defer", "madvise"):
        status, said = start(reverted, "someone", f"memory-thp-defrag@{word}")
        assert status == 0, said
        left = chosen(read(reverted, HUGEPAGE_ROOM))
        assert left == word, f"who makes a huge page's room read {left} after {word}"


def test_a_making_of_room_the_rules_dont_list_needs_a_password(reverted: BaseMachine) -> None:
    before = read(reverted, HUGEPAGE_ROOM)
    status, said = start(reverted, "someone", "memory-thp-defrag@always")
    assert status != 0, said
    assert read(reverted, HUGEPAGE_ROOM) == before, "an unlisted making of room was written"


def test_the_machine_boots_with_room_for_65536_pipes(reverted: BaseMachine) -> None:
    # Not 0, no limit: a program that opens pipes without end still gets small ones.
    room = read(reverted, PIPE_ROOM)
    assert room == "1048576", f"booted with room for {room} pages of an account's pipes"


def test_an_account_with_two_thousand_pipes_gets_a_new_one_whole(reverted: BaseMachine) -> None:
    made, grown = new_pipe(reverted, "other")
    assert made == "65536", f"a new pipe held {made} bytes with two thousand open"
    assert grown == "1048576", f"asked to grow to 1 MiB, it answered {grown}"


def test_the_kernels_own_limit_would_hand_that_account_a_small_pipe(
    reverted: BaseMachine,
) -> None:
    # The ruler measures: at the kernel's 16,384 pages the same account's new pipe is small.
    reverted.succeed("sysctl -w fs.pipe-user-pages-soft=16384")
    made, grown = new_pipe(reverted, "other")
    assert made == "8192", f"a new pipe held {made} bytes at the kernel's own limit"
    assert grown == "refused", f"asked to grow at the kernel's own limit, it answered {grown}"


def test_an_administrator_sets_how_often_the_root_filesystem_commits(
    reverted: BaseMachine,
) -> None:
    # Only a kernel remounting shows the unit's one word reach the mount with the rest kept.
    # The interval stays as the test ends, since nothing else here reads it.
    before = reverted.succeed("findmnt --noheadings --output OPTIONS /").strip().split(",")
    status, said = start(reverted, "someone", "btrfs-commit@120")
    assert status == 0, said
    after = reverted.succeed("findmnt --noheadings --output OPTIONS /").strip().split(",")
    assert "commit=120" in after, f"/ is mounted {after} after the unit ran"
    assert set(before) <= set(after), f"/ lost {set(before) - set(after)} to the remount"


def test_an_account_outside_wheel_is_refused(reverted: BaseMachine) -> None:
    before = read(reverted, SCALE)
    status, said = start(reverted, "other", "memory-watermarks@100")
    assert status != 0, said
    assert read(reverted, SCALE) == before


def test_a_value_the_rules_dont_list_needs_a_password(reverted: BaseMachine) -> None:
    before = read(reverted, SCALE)
    status, said = start(reverted, "someone", "memory-watermarks@3000")
    assert status != 0, said
    assert read(reverted, SCALE) == before


def test_a_defrag_mode_the_rules_dont_list_needs_a_password(reverted: BaseMachine) -> None:
    before = read(reverted, DEFRAG)
    status, said = start(reverted, "someone", "memory-defrag-mode@2")
    assert status != 0, said
    assert read(reverted, DEFRAG) == before, "an unlisted defrag_mode was written"


def test_a_zswap_shrinker_value_the_rules_dont_list_needs_a_password(
    reverted: BaseMachine,
) -> None:
    # It boots on, so a 0 written through would read back changed, as N.
    before = read(reverted, ZSWAP_SHRINKER)
    status, said = start(reverted, "someone", "memory-zswap-shrinker@0")
    assert status != 0, said
    assert read(reverted, ZSWAP_SHRINKER) == before, "an unlisted shrinker value was written"
