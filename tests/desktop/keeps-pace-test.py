"""How the keeps-pace area counts what the builder took from its VM, with no machine to load.

The area times a launcher under load against the load frozen, and each subtest says how much of
the guest's busy time the kernel counted stolen in each turn (keeps_pace.py), so a run that fails
on the net shows whether the builder took the time or the shell spent it. It also reads from the
builder's /proc where the VM's memory lies and under what policy, which each load must pass,
and what the builder's NUMA balancing took under each load; those reads are held here on a
stand-in /proc.
"""

from __future__ import annotations

import math
from pathlib import Path

import pytest
from keeps_pace import (
    BUILDER_LOOP,
    LOOPED,
    PROCESSORS,
    SLOWEST_BUILDER,
    Gauge,
    Hinted,
    Ledger,
    Mapped,
    balancing,
    builders_share,
    every_tick,
    faulted,
    guest_memory,
    hinted,
    holdable,
    looped,
    memory_of,
    minor_faults,
    misplaced,
    placement,
    started_by,
    stretched_bar,
    taken,
    thread_hints,
    threads_of,
    ticks,
)

# A turn's busy ticks, and a builder that ran the guest half of them under load.
BUSY = 1000
HALVED = 2.0
# The VM held to two of the builder's processors on 19 November: stolen and busy ticks under
# load and frozen, and the share they give, the time it ran frozen over the time under load.
HELD_UNDER = (2136, 4760)
HELD_FROZEN = (146, 491)
HELD_SHARE = 1.27
# /proc/stat's first line, for 100 ticks of each field in turn, guests' times included.
STAT = "cpu  100 200 300 400 500 600 700 800 900 1000"
# Its stolen ticks, and its busy ones: user, nice, system, irq, softirq and steal, where idle and
# iowait aren't busy and a guest's time is already in user and nice.
STOLEN = 800
BUSIED = 100 + 200 + 300 + 600 + 700 + 800
# Every tick it counts, idle and iowait with the busy, but not a guest's, already in user and nice.
EVERY = 100 + 200 + 300 + 400 + 500 + 600 + 700 + 800
# A thread's stat line, its name holding a space and a parenthesis, with PF_NO_SETAFFINITY set
# among its flags, the seventh field after the name, and with the flag next to it set instead.
REFUSED = "812 (qemu (io) 1) S 1 812 812 0 -1 69238848 0 0"
ALLOWED = "812 (qemu (io) 1) S 1 812 812 0 -1 35684416 0 0"
# Every tick the ledger's lines below count under load, in two counts, and frozen, idle and
# iowait with the busy.
TICKED_UNDER = 60 + 30 + 10 + 20 + 30
TICKED_FROZEN = 5 + 40
# The guest's clock as the loop began and ended, in seconds, and the time between in ms.
LOOP_STAMPS = "1795163661.100000 1795163661.325500"
LOOP_TOOK = 225.5
# The keys subtest's frozen loops, in ms, as the slowest normal builder ran them at 9c79f541 on
# 20 November, whose middle was 103, and as the slow one did at b508ac2e, whose middle was 145.
NORMAL_LOOPS = (145.0, 174.0, 96.0, 95.0, 201.0, 103.0, 100.0)
SLOW_LOOPS = (156.0, 122.0, 145.0, 109.0, 240.0, 171.0, 127.0)
SLOWED = 145 / BUILDER_LOOP
# What a builder of two nodes said of QEMU's mappings on 4 December, in /proc/<pid>/numa_maps:
# the area's memory under its policy, beside nixpkgs' backend, which QEMU maps and never uses.
PREFERRED = "prefer (many):0"
PLACED_PAGES = {"N0": 666953}
UNUSED_BACKEND = "7ffee7fff000 default file=/memfd:memory-backend-memfd\\040(deleted)"
PLACED_MAPS = (
    "7ffde7ffe000 prefer (many):0 file=/memfd:memory-backend-memfd\\040(deleted) dirty=666953"
    " mapmax=4 active=0 N0=666953 kernelpagesize_kB=4\n"
    f"{UNUSED_BACKEND}\n"
)
# And the same machine's with no policy named, nine of its pages on the second node.
UNPLACED = "default"
UNPLACED_PAGES = {"N0": 659539, "N1": 9}
UNPLACED_MAPS = (
    "7ffee7fff000 default file=/memfd:memory-backend-memfd\\040(deleted) dirty=659548"
    " mapmax=4 active=0 N0=659539 N1=9 kernelpagesize_kB=4\n"
)
# What else QEMU maps that holds pages: its screen's file, its heap and its stack.
OTHER_MAPS = (
    "7ffdb0029000 default file=/memfd:virtio-gpu\\040res\\040(deleted) dirty=1000 active=0"
    " N1=1000 kernelpagesize_kB=4\n"
    "555555559000 default heap anon=4768 dirty=4768 active=0 N0=1071 N1=3697"
    " kernelpagesize_kB=4\n"
    "7ffffffdd000 default stack anon=30 dirty=30 active=0 N0=8 N1=22 kernelpagesize_kB=4\n"
)
# A policy the kernel prints with a flag, which holds an equals sign as the fields do.
FLAGGED_MAPS = (
    "7ffde7ffe000 bind=static:0 file=/memfd:memory-backend-memfd\\040(deleted) dirty=5 N0=5\n"
)
# The virtiofsd beside it, which maps the same file and so reads under the same policy.
SERVED_PAGES = {"N0": 276347}
SERVED_MAPS = (
    "7ffee8000000 prefer (many):0 file=/memfd:memory-backend-memfd\\040(deleted) dirty=276347"
    " mapmax=4 active=0 N0=276347 kernelpagesize_kB=4\n"
)
# The processes of the stand-in /proc: the VM's starter, the QEMU and virtiofsd it started,
# what that virtiofsd started, a QEMU started elsewhere, and a process that ended as it was read.
STARTER = 45
SERVER = 62
SERVERS_OWN = 64
QEMU = 67
STRANGER = 71
ENDED = 80
# A second thread of QEMU, one gone from its folder and named before QEMU's own, a process
# whose name is no text, the flags of a thread the kernel lets be held, and the minor faults
# each planted process says it has taken and its one thread says of itself.
QEMUS_WORKER = 68
QEMUS_GONE = 66
NAMELESS = 90
HOLDABLE = 4194560
FAULTED = 250
THREADS_OWN = 100
# What each planted process says those it waited on took, and a builder's counts among others.
REAPED = 30
HINTS = 4020
MOVED = 7
VMSTAT = f"nr_free_pages 81234\nnuma_hint_faults {HINTS}\nnuma_pages_migrated {MOVED}\npgfault 9\n"
# What the builder's counts stood at before a load, above none as a builder long up reads.
HINTS_BEFORE = 3000
MOVED_BEFORE = 2
VMSTAT_BEFORE = f"numa_hint_faults {HINTS_BEFORE}\nnuma_pages_migrated {MOVED_BEFORE}\n"
# What QEMU's own thread and a worker of its say of balancing before a load, and a thread
# of QEMU's begun under one.
OWN = Hinted(recent=1200, moved=3)
WORKERS = Hinted(recent=77, moved=0)
QEMUS_BEGUN = 70
# One of QEMU's own that is leaving: its line is still read, and nothing else of it.
LEAVING = 69
# The keys bar as the VM test sets it, SLOWER_MOST times the frozen key and MIDDLE_MORE ms, and
# b508ac2e's keys: frozen 24 ms, and 102 under load against an unstretched bar of 98.
KEYS_SLOWER = 2
KEYS_MORE = 50
B508_FROZEN = 24.0
B508_KEYS = 102.0
B508_BAR = 98.0
# At the most a builder stretches it, the keys bar for b508ac2e's frozen key, which stretching
# KEYS_MORE as well would raise to 147, and keys six times as slow as that frozen key.
CAPPED_BAR = 122.0
SIX_TIMES = 6


def stat(stolen: int, busy: int) -> str:
    """Give a /proc/stat first line counting these stolen ticks and these busy ones."""
    return f"cpu  {busy - stolen} 0 0 5000 0 0 0 {stolen} 0 0"


def test_nothing_stolen_gives_a_share_of_one() -> None:
    """A builder stealing nothing in either turn took nothing the guest's weights couldn't."""
    share = builders_share((0, BUSY * 4), (0, BUSY))
    assert share == 1.0, f"nothing stolen gave a share of {share}"


def test_half_stolen_under_load_alone_gives_a_share_of_two() -> None:
    """A builder running the loaded guest half the time it ran the frozen one gives two."""
    share = builders_share((BUSY // 2, BUSY), (0, BUSY))
    assert share == HALVED, f"half the time stolen under load gave a share of {share}"


def test_what_was_stolen_frozen_weighs_against_what_was_under_load() -> None:
    """The held VM's ticks, stolen from both turns, give much less than half stolen would."""
    share = builders_share(HELD_UNDER, HELD_FROZEN)
    assert share is not None, "the held ticks gave no share"
    assert math.isclose(share, HELD_SHARE, abs_tol=0.005), f"the held ticks gave {share}"


def test_the_share_is_never_under_one_nor_over_the_processors() -> None:
    """The load can't speed the builder up, nor split it past the VM's processors."""
    faster = builders_share((0, BUSY), (BUSY // 2, BUSY))
    split = builders_share((BUSY * 9 // 10, BUSY), (0, BUSY))
    starved = builders_share((BUSY, BUSY), (0, BUSY))
    assert faster == 1.0, f"less stolen under load than frozen gave a share of {faster}"
    assert split == PROCESSORS, f"nine in ten ticks stolen under load gave a share of {split}"
    assert starved == PROCESSORS, f"every tick stolen under load alone gave a share of {starved}"


def test_a_turn_with_no_busy_ticks_gives_no_share() -> None:
    """With no busy ticks in a turn there's nothing to weigh, where a 1 would read as nothing."""
    unloaded = builders_share((0, 0), (0, BUSY))
    unfrozen = builders_share((0, BUSY), (0, 0))
    assert unloaded is None, f"no busy ticks under load gave a share of {unloaded}"
    assert unfrozen is None, f"no busy ticks frozen gave a share of {unfrozen}"


def test_every_tick_stolen_in_both_turns_gives_a_share_of_one() -> None:
    """A builder that ran the guest no more frozen than under load took nothing from the load."""
    share = builders_share((BUSY, BUSY), (BUSY, BUSY))
    assert share == 1.0, f"every tick stolen in both turns gave a share of {share}"


def test_stolen_and_busy_ticks_are_read_from_the_kernels_line() -> None:
    """The stolen ticks are steal's, and the busy ones leave out idle, iowait and guests'."""
    stolen, busy = ticks(STAT)
    assert stolen == STOLEN, f"{STAT!r} read as {stolen} stolen ticks"
    assert busy == BUSIED, f"{STAT!r} read as {busy} busy ticks"


def test_every_tick_is_read_from_the_kernels_line() -> None:
    """Every tick is the eight fields' up to steal, leaving out the guests' times they hold."""
    every = every_tick(STAT)
    assert every == EVERY, f"{STAT!r} read as {every} ticks"


def test_each_turn_keeps_every_tick_it_counted_and_a_turning_none() -> None:
    """A turn's every tick weighs its busy ones by the guest's own clock, whatever a read took."""
    ledger = Ledger("cpu  0 0 0 0 0 0 0 0 0 0")
    ledger.count("cpu  60 0 0 30 10 0 0 0 0 0", turn=True)
    ledger.count("cpu  90 0 0 80 10 0 0 0 0 0", turn=None)
    ledger.count("cpu  95 0 0 120 10 0 0 0 0 0", turn=False)
    ledger.turning()
    ledger.count("cpu  100 0 0 200 10 0 0 0 0 0", turn=True)
    ledger.turned()
    ledger.count("cpu  120 0 0 230 10 0 0 0 0 0", turn=True)
    under, frozen = ledger.ticked[True], ledger.ticked[False]
    assert under == TICKED_UNDER, f"under load the ledger kept {under} ticks"
    assert frozen == TICKED_FROZEN, f"frozen the ledger kept {frozen} ticks"


def test_each_count_goes_to_its_own_turn_and_a_turning_to_neither() -> None:
    """Ticks counted under load and frozen land in their turns, and those between, in neither."""
    ledger = Ledger(stat(0, 0))
    ledger.count(stat(10, 100), turn=True)
    ledger.count(stat(40, 400), turn=None)
    ledger.count(stat(45, 450), turn=False)
    ledger.count(stat(65, 650), turn=True)
    assert ledger.turns[True] == (30, 300), f"under load the ledger kept {ledger.turns[True]}"
    assert ledger.turns[False] == (5, 50), f"frozen the ledger kept {ledger.turns[False]}"


def test_a_turn_that_never_finished_keeps_what_follows_in_neither() -> None:
    """A freeze that fails partway leaves the ledger between turns, each count after in neither."""
    ledger = Ledger(stat(0, 0))
    ledger.count(stat(10, 100), turn=True)
    ledger.turning()
    ledger.count(stat(40, 400), turn=True)
    assert ledger.between, "a turn begun and never finished left the ledger out of it"
    assert ledger.turns[True] == (10, 100), f"under load the ledger kept {ledger.turns[True]}"
    ledger.turned()
    ledger.count(stat(45, 450), turn=False)
    assert not ledger.between, "a finished turn left the ledger between turns"
    assert ledger.turns[False] == (5, 50), f"frozen the ledger kept {ledger.turns[False]}"


def test_a_thread_the_kernel_refuses_to_hold_is_told_by_its_flags() -> None:
    """PF_NO_SETAFFINITY in its flags, read past a name holding parentheses, marks it unholdable."""
    assert not holdable(REFUSED), f"{REFUSED!r} read as a thread the kernel lets be held"
    assert holdable(ALLOWED), f"{ALLOWED!r} read as a thread the kernel refuses to hold"


def test_the_ledger_says_each_turns_ticks_and_the_share() -> None:
    """What a subtest says names each turn's stolen and busy ticks, and the share they give."""
    ledger = Ledger(stat(0, 0))
    ledger.count(stat(500, 1000), turn=True)
    ledger.count(stat(500, 2000), turn=False)
    said = ledger.said()
    assert said == (
        "the guest counted 500 of 1000 busy ticks stolen under load, against 0 of 1000 frozen,"
        " a share of 2.00"
    ), f"the ledger said {said!r}"


def test_a_loops_time_is_read_from_the_guests_two_stamps() -> None:
    """The loop's time is its end less its start, in ms, by the guest's one clock."""
    took = looped(LOOP_STAMPS)
    assert math.isclose(took, LOOP_TOOK, abs_tol=0.001), f"{LOOP_STAMPS!r} read as {took} ms"


def test_the_gauge_says_each_turns_loops_and_their_middles() -> None:
    """What a subtest says keeps each kind's loops in the order they ran, and the middle one.

    In order, so a slow loop can be matched to the turn of keys it ended.
    """
    gauge = Gauge()
    for took in (300.4, 250.0, 279.6):
        gauge.add(turn=True, took=took)
    for took in (90.2, 80.0):
        gauge.add(turn=False, took=took)
    said = gauge.said()
    assert said == (
        f"a fixed loop of {LOOPED} rounds took a middle 280 ms under load against 80 ms frozen,"
        " each in the order run under load [300, 250, 280] and frozen [90, 80]"
    ), f"the gauge said {said!r}"


def test_the_gauge_says_none_for_a_turn_it_never_timed() -> None:
    """A kind of turn a failure never reached has no loop, which no time is said for."""
    gauge = Gauge()
    gauge.add(turn=True, took=300.0)
    said = gauge.said()
    assert said == (
        f"a fixed loop of {LOOPED} rounds took a middle 300 ms under load against none frozen,"
        " each in the order run under load [300] and frozen []"
    ), f"the gauge said {said!r}"


def gauged(*, under: tuple[float, ...] = (), frozen: tuple[float, ...] = ()) -> Gauge:
    """Give a gauge that timed these loops under load and these frozen."""
    gauge = Gauge()
    for took in under:
        gauge.add(turn=True, took=took)
    for took in frozen:
        gauge.add(turn=False, took=took)
    return gauge


def test_a_normal_builder_leaves_each_bar_as_it_was() -> None:
    """A builder running the frozen loop no slower than BUILDER_LOOP stretches nothing."""
    slowed = gauged(frozen=NORMAL_LOOPS).slowed()
    assert slowed == 1.0, f"a normal builder stretched each bar {slowed} times"


def test_a_slow_builder_stretches_each_bar_by_its_middle_frozen_loop() -> None:
    """The slow builder b508ac2e failed on stretches each bar by its middle frozen loop."""
    slowed = gauged(frozen=SLOW_LOOPS).slowed()
    assert math.isclose(slowed, SLOWED), f"b508ac2e's builder stretched each bar {slowed} times"


def test_the_middle_of_two_frozen_loops_is_the_lower() -> None:
    """One slow loop of two stretches nothing, as the gauge's said middle is the lower."""
    slowed = gauged(frozen=(BUILDER_LOOP, BUILDER_LOOP * 2)).slowed()
    assert slowed == 1.0, f"one slow loop of two stretched each bar {slowed} times"


def test_a_builder_past_the_slowest_stretches_a_bar_no_further() -> None:
    """A builder slower than SLOWEST_BUILDER times a normal one stretches no bar past that."""
    slowed = gauged(frozen=(BUILDER_LOOP * SLOWEST_BUILDER * 2,)).slowed()
    assert slowed == SLOWEST_BUILDER, f"a builder three times slow stretched each bar {slowed}"


def test_loops_under_load_stretch_no_bar() -> None:
    """Only the frozen loops weigh, since under load the guest's own load may slow them."""
    slowed = gauged(under=(BUILDER_LOOP * 3,) * len(NORMAL_LOOPS), frozen=NORMAL_LOOPS).slowed()
    assert slowed == 1.0, f"slow loops under load stretched each bar {slowed} times"


def test_a_subtest_with_no_frozen_loop_stretches_no_bar() -> None:
    """A failure before the first freeze leaves nothing to weigh, so the bar stays as written."""
    slowed = gauged(under=(BUILDER_LOOP * 3,)).slowed()
    assert slowed == 1.0, f"no frozen loop stretched each bar {slowed} times"


def test_b508ac2es_keys_fail_the_bar_unstretched() -> None:
    """On a normal builder the keys b508ac2e took on its slow one still fail."""
    bar = stretched_bar(B508_FROZEN, KEYS_SLOWER, KEYS_MORE, 1.0)
    assert bar == B508_BAR, f"b508ac2e's keys bar read {bar}, unstretched"
    assert bar < B508_KEYS, f"b508ac2e's keys passed {bar} unstretched"


def test_b508ac2es_keys_pass_the_bar_its_slow_builder_stretched() -> None:
    """The keys b508ac2e failed on its slow builder pass the bar its frozen loops stretched."""
    slowed = gauged(frozen=SLOW_LOOPS).slowed()
    bar = stretched_bar(B508_FROZEN, KEYS_SLOWER, KEYS_MORE, slowed)
    assert bar >= B508_KEYS, f"b508ac2e's keys failed {bar}, stretched {slowed} times"


def test_only_the_frozen_share_of_a_bar_is_stretched() -> None:
    """The fixed ms beside the frozen share stay as written, so a slow builder adds no more."""
    bar = stretched_bar(B508_FROZEN, KEYS_SLOWER, KEYS_MORE, SLOWEST_BUILDER)
    assert math.isclose(bar, CAPPED_BAR), f"the keys bar read {bar} at the most stretch"


def test_keys_six_times_as_slow_fail_on_the_slowest_builder() -> None:
    """At b508ac2e's frozen key, keys six times as slow fail however slow the builder."""
    slowed = gauged(frozen=(BUILDER_LOOP * SLOWEST_BUILDER * 2,)).slowed()
    bar = stretched_bar(B508_FROZEN, KEYS_SLOWER, KEYS_MORE, slowed)
    assert bar < SIX_TIMES * B508_FROZEN, f"keys six times as slow passed {bar}"


def test_the_ledger_says_no_share_for_a_turn_it_never_counted() -> None:
    """A turn a failure never reached has nothing to weigh, which a share of 1 would clear."""
    ledger = Ledger(stat(0, 0))
    ledger.count(stat(500, 1000), turn=True)
    said = ledger.said()
    assert said == (
        "the guest counted 500 of 1000 busy ticks stolen under load, against 0 of 0 frozen,"
        " so no share"
    ), f"the ledger said {said!r}"
    frozen = Ledger(stat(0, 0))
    frozen.count(stat(500, 1000), turn=False)
    said = frozen.said()
    assert said == (
        "the guest counted 0 of 0 busy ticks stolen under load, against 500 of 1000 frozen,"
        " so no share"
    ), f"the ledger said {said!r}"


def test_a_guests_memory_says_its_policy_and_its_pages() -> None:
    """The machine's memory under its policy reads as that policy, with every page it holds."""
    mapped = guest_memory(PLACED_MAPS)
    assert mapped == [Mapped(PREFERRED, PLACED_PAGES)], f"placed memory read as {mapped}"


def test_memory_given_no_policy_reads_as_unplaced() -> None:
    """Without the policy the same memory reads as the default, its pages kept by node."""
    mapped = guest_memory(UNPLACED_MAPS)
    assert mapped == [Mapped(UNPLACED, UNPLACED_PAGES)], f"unplaced memory read as {mapped}"


def test_a_backend_holding_no_page_is_no_memory_of_the_guests() -> None:
    """The backend nixpkgs names and QEMU never uses, default as it is, isn't read as unplaced."""
    mapped = guest_memory(UNUSED_BACKEND)
    assert mapped == [], f"a backend holding no page read as {mapped}"


def test_a_process_mapping_none_of_a_guests_memory_gives_none() -> None:
    """The screen's files, the heap and the stack aren't the guest's memory, pages or not."""
    mapped = guest_memory(OTHER_MAPS)
    assert mapped == [], f"mappings of other things read as {mapped}"


def test_a_policy_with_a_flag_is_read_whole() -> None:
    """A policy printed with an equals sign of its own is kept up to the file, not cut at it."""
    mapped = guest_memory(FLAGGED_MAPS)
    assert mapped == [Mapped("bind=static:0", {"N0": 5})], f"a flagged policy read as {mapped}"


def planted(proc: Path, pid: int, name: str | bytes, parent: int) -> Path:
    """Plant a process in a stand-in /proc, and give its folder.

    It has its stat line and its name, and one thread, its own. The process's line says
    FAULTED minor faults, the eighth field after the name, and its thread's fewer, as when
    threads that took the rest have ended.
    """
    folder = proc / str(pid)
    (folder / "task" / str(pid)).mkdir(parents=True)
    name = name.encode() if isinstance(name, str) else name
    stat = f"{pid} (".encode() + name + f") S {parent} {pid} {pid} 0 -1 {HOLDABLE} ".encode()
    (folder / "stat").write_bytes(stat + f"{FAULTED} {REAPED}".encode())
    (folder / "task" / str(pid) / "stat").write_bytes(stat + f"{THREADS_OWN} 0".encode())
    (folder / "comm").write_bytes(name + b"\n")
    return folder


@pytest.fixture
def proc(tmp_path: Path) -> Path:
    """Give a stand-in /proc holding a VM's processes beside a stranger running another's.

    The starter's name holds a space and a parenthesis, as a name may. It started QEMU and a
    virtiofsd, which started one of its own that ended as it was read, so says nothing it maps.
    """
    (planted(tmp_path, STARTER, "run (the vm)", 1) / "numa_maps").write_text(OTHER_MAPS)
    (planted(tmp_path, QEMU, "qemu-system-x86", STARTER) / "numa_maps").write_text(PLACED_MAPS)
    (planted(tmp_path, SERVER, "virtiofsd", STARTER) / "numa_maps").write_text(SERVED_MAPS)
    planted(tmp_path, SERVERS_OWN, "virtiofsd", SERVER)
    (planted(tmp_path, STRANGER, "qemu-system-x86", 1) / "numa_maps").write_text(UNPLACED_MAPS)
    # What else /proc holds: a file and a folder that name no process, the folder with a line
    # as a process has, and the folder of a process just ended.
    (tmp_path / "uptime").write_text("350735.47 234388.90\n")
    (tmp_path / "self").mkdir()
    (tmp_path / "self" / "stat").write_text(f"{STARTER} (self) S {STARTER} 0 0 0 -1 0 0 0")
    (tmp_path / "sys").mkdir()
    (tmp_path / str(ENDED)).mkdir()
    return tmp_path


def test_a_vms_processes_are_those_its_starter_started(proc: Path) -> None:
    """QEMU, the virtiofsd and what that started are found, and no process started elsewhere."""
    found = sorted(started_by(proc, STARTER))
    assert found == [STARTER, SERVER, SERVERS_OWN, QEMU], f"the starter's processes read {found}"


def test_a_vms_memory_is_read_from_each_process_mapping_it(proc: Path) -> None:
    """Each process mapping the guest's memory says its policy; one mapping none isn't named."""
    mapped = memory_of(proc, STARTER)
    assert mapped == {
        f"qemu-system-x86 ({QEMU})": [Mapped(PREFERRED, PLACED_PAGES)],
        f"virtiofsd ({SERVER})": [Mapped(PREFERRED, SERVED_PAGES)],
    }, f"the VM's memory read as {mapped}"
    wrong = misplaced(mapped)
    assert wrong is None, f"memory under the policy asked for was faulted: {wrong}"


def test_memory_under_no_policy_names_the_process_mapping_it(proc: Path) -> None:
    """A VM whose memory was given no policy is faulted by its process and what it maps."""
    mapped = memory_of(proc, STRANGER)
    wrong = misplaced(mapped)
    named = f"{{'qemu-system-x86 ({STRANGER})': [{Mapped(UNPLACED, UNPLACED_PAGES)!r}]}}"
    assert wrong == f"the machine's memory isn't under the policy asked for, prefer:0: {named}", (
        f"memory under no policy was said as {wrong!r}, of {mapped}"
    )


def test_each_wording_of_the_policy_asked_for_passes() -> None:
    """An older kernel's prefer:0 and a newer one's prefer (many):0 are both the policy."""
    for worded in ("prefer:0", PREFERRED):
        wrong = misplaced({"qemu": [Mapped(worded, PLACED_PAGES)]})
        assert wrong is None, f"the policy worded {worded!r} was faulted: {wrong}"


def test_any_other_policy_is_faulted() -> None:
    """Another node, a policy balancing may move, a starter's interleaving and no word fail."""
    for worded in ("prefer:1", "bind=balancing:0", "interleave:0-1", ""):
        wrong = misplaced({"qemu": [Mapped(worded, PLACED_PAGES)]})
        assert wrong, f"memory under {worded!r} wasn't faulted"


def test_one_mapping_misplaced_beside_one_placed_is_faulted() -> None:
    """A process holding pages under the policy and others under none is named with both."""
    both = [Mapped(PREFERRED, PLACED_PAGES), Mapped(UNPLACED, UNPLACED_PAGES)]
    wrong = misplaced({"qemu": both, "virtiofsd": [Mapped(PREFERRED, SERVED_PAGES)]})
    assert wrong, "a mapping under no policy beside a placed one wasn't faulted"
    assert "'qemu'" in wrong, f"the process holding both wasn't named: {wrong}"
    assert "virtiofsd" not in wrong, f"a process holding placed memory alone was named: {wrong}"


def test_no_memory_found_is_faulted() -> None:
    """Nothing read is no policy shown, so it fails rather than passing with nothing wrong."""
    wrong = misplaced({})
    assert wrong == (
        "the builder's numa_maps show none of the VM's processes holding its memory"
    ), f"no memory found was said as {wrong!r}"


def test_a_builder_saying_nothing_of_nodes_gives_no_memory(proc: Path) -> None:
    """With no numa_maps to read no memory is found, which the test fails on, not passes."""
    for said in proc.glob("*/numa_maps"):
        said.unlink()
    mapped = memory_of(proc, STARTER)
    assert mapped == {}, f"a builder with no numa_maps gave {mapped}"


def test_a_builders_balancing_is_said_as_its_kernel_words_it(proc: Path) -> None:
    """A builder that balances says 1, read bare of its line's end."""
    (proc / "sys/kernel").mkdir()
    (proc / "sys/kernel/numa_balancing").write_text("1\n")
    said = balancing(proc)
    assert said == "1", f"a balancing builder read as {said!r}"


def test_a_builder_that_says_nothing_of_balancing_reads_as_unreadable(proc: Path) -> None:
    """A kernel with no such setting, or a /proc that hides it, is said as that, not as off."""
    said = balancing(proc)
    assert said == "unreadable", f"a builder saying nothing of balancing read as {said!r}"


def test_a_vms_threads_say_whether_the_kernel_holds_them(proc: Path) -> None:
    """Each thread of the VM's processes is found, one the kernel won't hold said as that."""
    worker = proc / str(QEMU) / "task" / str(QEMUS_WORKER)
    worker.mkdir()
    (worker / "stat").write_text(REFUSED)
    threads = threads_of(proc, STARTER)
    assert threads == {
        STARTER: True,
        SERVER: True,
        SERVERS_OWN: True,
        QEMU: True,
        QEMUS_WORKER: False,
    }, f"the VM's threads read {threads}"


def test_a_vms_minor_faults_count_threads_and_processes_that_ended(proc: Path) -> None:
    """Each of the VM's four processes says its own count and what it waited on took.

    Not its threads' own, which lose what ended threads took, nor a stranger's.
    """
    faults = minor_faults(proc, STARTER)
    assert faults == (FAULTED + REAPED) * 4, f"the VM's processes' minor faults read {faults}"


def test_a_builders_hinting_faults_and_pages_moved_are_its_kernels_counts(proc: Path) -> None:
    """The two are read by their whole names from among the kernel's counts.

    A builder with no such file, or one keeping only a count named alike, says nothing,
    which is not none taken.
    """
    assert hinted(proc) is None, f"a builder with no counts read {hinted(proc)}"
    (proc / "vmstat").write_text(f"numa_hint_faults_local {HINTS}\nnuma_pages_migrated 1\n")
    assert hinted(proc) is None, f"a count named alike was read as the faults: {hinted(proc)}"
    (proc / "vmstat").write_text(VMSTAT)
    assert hinted(proc) == (HINTS, MOVED), f"the builder's counts read {hinted(proc)}"


def scheduled(proc: Path, pid: int, thread: int, said: Hinted | None) -> None:
    """Plant a thread's sched in a stand-in /proc, saying what balancing did to it.

    With `said` nothing, as a kernel built without the balancing writes it: neither line.
    """
    folder = proc / str(pid) / "task" / str(thread)
    folder.mkdir(exist_ok=True)
    own = (
        ""
        if said is None
        else f"numa_pages_migrated                          : {said.moved:>20}\n"
        f"total_numa_faults                            : {said.recent:>20}\n"
        "numa_faults node=0 task_private=0 task_shared=0 group_private=0 group_shared=0\n"
    )
    (folder / "sched").write_text(
        f"qemu-system-x86 ({thread}, #threads: 9)\n"
        "nr_switches                                  :                 8112\n" + own
    )


def test_a_vms_threads_each_say_what_balancing_did_to_them(
    proc: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """Each thread's own figures are read from its sched, and only the VM's threads'.

    One whose sched holds neither line, and one that ends as its sched is read, aren't given,
    and the one ending, named before QEMU's own in its folder, ends no read of the rest.
    """
    scheduled(proc, QEMU, QEMU, OWN)
    scheduled(proc, QEMU, QEMUS_WORKER, WORKERS)
    scheduled(proc, STRANGER, STRANGER, OWN)
    scheduled(proc, SERVER, SERVER, None)
    scheduled(proc, QEMU, QEMUS_GONE, OWN)
    ending(monkeypatch, f"/task/{QEMUS_GONE}/sched")
    found = thread_hints(proc, STARTER)
    assert found == {QEMU: OWN, QEMUS_WORKER: WORKERS}, f"the VM's threads read {found}"


def test_a_load_says_what_was_taken_since_it_began(proc: Path) -> None:
    """What a load says as it ends is each count's difference from the read as it began.

    The builder's from counts that stood above none before it. The VM's threads' own only
    for the threads both reads found, two here whose figures differ: one that ended under
    the load takes its figures with it, and one begun under it has none to take from. Their
    pages moved are a difference; their recent faults, which fell here as the kernel's figure
    does, are said as they stood.
    """
    (proc / "vmstat").write_text(VMSTAT_BEFORE)
    scheduled(proc, QEMU, QEMU, OWN)
    scheduled(proc, QEMU, QEMUS_WORKER, WORKERS)
    scheduled(proc, QEMU, QEMUS_GONE, Hinted(recent=500, moved=9))
    before = taken(proc, STARTER)
    (proc / "vmstat").write_text(VMSTAT)
    scheduled(proc, QEMU, QEMU, Hinted(recent=310, moved=OWN.moved + 5))
    scheduled(proc, QEMU, QEMUS_WORKER, Hinted(recent=100, moved=WORKERS.moved + 2))
    (proc / str(QEMU) / "task" / str(QEMUS_GONE) / "sched").unlink()
    scheduled(proc, QEMU, QEMUS_BEGUN, Hinted(recent=999, moved=44))
    (planted(proc, LEAVING, "qemu-io", QEMU) / "numa_maps").write_text(OTHER_MAPS)
    said = faulted(proc, STARTER, before)
    assert said == (
        f"under this load every process on the builder took {HINTS - HINTS_BEFORE} NUMA"
        f" hinting faults between them and {MOVED - MOVED_BEFORE} pages were moved, the 2 of"
        " the VM's 3 threads that lasted it had 7 pages of their own moved, their recent"
        f" hinting faults standing at {OWN.recent + WORKERS.recent} as it began and 410 as it"
        f" ended, and its processes took {FAULTED + REAPED} minor faults"
    ), said


NO_COUNT = (
    "under this load the builder said no count of NUMA hinting faults, the VM's threads"
    " said no count of their own, and its processes took 0 minor faults"
)


def test_a_builder_or_a_thread_saying_no_count_is_said_as_that(proc: Path) -> None:
    """A builder whose counts couldn't be read at either end, and threads with none, say so.

    As the load began, and then as it ended, where a difference from nothing would raise.
    """
    before = taken(proc, STARTER)
    (proc / "vmstat").write_text(VMSTAT)
    said = faulted(proc, STARTER, before)
    assert said == NO_COUNT, said
    before = taken(proc, STARTER)
    (proc / "vmstat").unlink()
    said = faulted(proc, STARTER, before)
    assert said == NO_COUNT, said


def test_threads_none_of_which_lasted_a_load_are_said_as_that(proc: Path) -> None:
    """Threads that said figures at each end with none in common aren't said as saying none."""
    scheduled(proc, QEMU, QEMUS_GONE, OWN)
    before = taken(proc, STARTER)
    (proc / str(QEMU) / "task" / str(QEMUS_GONE) / "sched").unlink()
    scheduled(proc, QEMU, QEMUS_BEGUN, WORKERS)
    said = faulted(proc, STARTER, before)
    assert ", none of the VM's threads that said a count lasted it, and its" in said, said


def test_a_vm_gone_as_its_load_ends_is_said_as_gone(proc: Path) -> None:
    """A starter with no line left counts nothing, holds no thread and no memory.

    What its load says names that, rather than a count below nothing, beside what the
    builder counted.
    """
    (proc / "vmstat").write_text(VMSTAT_BEFORE)
    before = taken(proc, STARTER)
    (proc / "vmstat").write_text(VMSTAT)
    assert minor_faults(proc, ENDED) == 0, "a starter gone still counted faults"
    assert threads_of(proc, ENDED) == {}, "a starter gone still had threads"
    wrong = placement(proc, ENDED)[1]
    assert wrong, "a starter gone was taken as placed"
    assert "none of the VM's processes" in wrong, wrong
    said = faulted(proc, ENDED, before)
    assert said == (
        f"under this load every process on the builder took {HINTS - HINTS_BEFORE} NUMA"
        f" hinting faults between them and {MOVED - MOVED_BEFORE} pages were moved, the VM's"
        " processes ending before theirs were read"
    ), said


def ended_as(proc: Path, pid: int, state: str) -> None:
    """Have a planted process's line say it ended: Z, not yet waited for, or X as it goes."""
    stat = proc / str(pid) / "stat"
    stat.write_bytes(stat.read_bytes().replace(b") S ", f") {state} ".encode()))


def test_a_vm_is_gone_only_once_each_of_its_processes_has_ended(proc: Path) -> None:
    """One of a VM's processes left a zombie leaves it counted; all of them ended, gone.

    An ended process still has its line, which says so, and nothing to compare.
    """
    before = taken(proc, STARTER)
    ended_as(proc, SERVERS_OWN, "Z")
    said = faulted(proc, STARTER, before)
    assert said.endswith("and its processes took 0 minor faults"), said
    for pid, state in ((STARTER, "Z"), (SERVER, "X"), (QEMU, "X")):
        ended_as(proc, pid, state)
    said = faulted(proc, STARTER, before)
    assert said.endswith("the VM's processes ending before theirs were read"), said


def test_memory_the_builder_wont_let_be_read_fails_the_read(
    proc: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """QEMU's numa_maps refused isn't passed over, or its virtiofsd's word alone would pass it."""
    ending(monkeypatch, f"/{QEMU}/numa_maps", error=PermissionError)
    with pytest.raises(PermissionError):
        placement(proc, STARTER)


def test_a_placement_says_the_memory_and_the_balancing(proc: Path) -> None:
    """What's said names each process's memory and the builder's setting."""
    said, wrong = placement(proc, STARTER)
    assert wrong is None, f"a placed VM was faulted: {wrong}"
    assert f"'qemu-system-x86 ({QEMU})': [{Mapped(PREFERRED, PLACED_PAGES)!r}]" in said, said
    assert said.endswith("kernel.numa_balancing unreadable"), said


def test_a_placement_faults_a_vm_given_no_policy(proc: Path) -> None:
    """The verdict comes with what's said, so the VM test only prints one and asserts the other."""
    said, wrong = placement(proc, STRANGER)
    assert wrong, f"a VM under no policy wasn't faulted, saying {said}"
    assert f"({STRANGER})" in wrong, f"the VM under no policy wasn't named: {wrong}"


def test_a_name_that_is_no_text_fails_no_read(proc: Path) -> None:
    """A name of any bytes is read past in the walk, in a thread's line and beside its memory."""
    (planted(proc, NAMELESS, b"\xff\xfe", STARTER) / "numa_maps").write_text(PLACED_MAPS)
    assert NAMELESS in started_by(proc, STARTER), "a process named in no text wasn't walked"
    assert NAMELESS in threads_of(proc, STARTER), "its thread wasn't found"
    named = [name for name in memory_of(proc, STARTER) if name.endswith(f"({NAMELESS})")]
    assert named, "the memory it maps wasn't read"


def ending(
    monkeypatch: pytest.MonkeyPatch, *gone: str, error: type[OSError] = ProcessLookupError
) -> None:
    """Have every read of a path ending in one of `gone` fail, as of a process ended unless said."""
    read = Path.read_text

    def ended(path: Path, *, errors: str | None = None) -> str:
        if str(path).endswith(gone):
            raise error
        return read(path, errors=errors)

    monkeypatch.setattr(Path, "read_text", ended)


def test_a_process_ending_as_the_walk_reads_it_is_passed_over(
    proc: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A process gone between /proc's listing and its line fails no walk, and isn't found.

    Another's, and one of the VM's own, which the walk would have found and now doesn't.
    """
    ending(monkeypatch, f"/{STRANGER}/stat", f"/{SERVERS_OWN}/stat")
    found = sorted(started_by(proc, STARTER))
    assert found == [STARTER, SERVER, QEMU], f"the starter's processes read {found}"


def test_a_process_ending_after_the_walk_is_passed_over(
    proc: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """One alive as /proc was walked and gone at the next read fails neither read.

    The kernel answers no such process then, here for the virtiofsd's memory and for QEMU's
    first thread, whose second is still read.
    """
    worker = proc / str(QEMU) / "task" / str(QEMUS_WORKER)
    worker.mkdir()
    (worker / "stat").write_text(ALLOWED)
    ending(monkeypatch, f"/{SERVER}/numa_maps", f"/{QEMU}/task/{QEMU}/stat")
    assert SERVER in started_by(proc, STARTER), "the walk itself lost the process"
    mapped = memory_of(proc, STARTER)
    assert list(mapped) == [f"qemu-system-x86 ({QEMU})"], f"the VM's memory read as {mapped}"
    threads = sorted(threads_of(proc, STARTER))
    kept = [STARTER, SERVER, SERVERS_OWN, QEMUS_WORKER]
    assert threads == kept, f"the VM's threads read {threads}"


def test_a_thread_or_a_process_gone_from_the_folders_is_passed_over(proc: Path) -> None:
    """A thread's folder left with no line, and a process's with no threads, fail no read.

    The thread's is met before QEMU's own, which is still read.
    """
    (proc / str(QEMU) / "task" / str(QEMUS_GONE)).mkdir()
    (proc / str(LEAVING)).mkdir()
    (proc / str(LEAVING) / "stat").write_text(f"{LEAVING} (worker) S {QEMU} 0 0 0 -1 0 0 0")
    threads = sorted(threads_of(proc, STARTER))
    assert threads == [STARTER, SERVER, SERVERS_OWN, QEMU], f"the VM's threads read {threads}"
    mapped = memory_of(proc, STARTER)
    assert sorted(mapped) == [f"qemu-system-x86 ({QEMU})", f"virtiofsd ({SERVER})"], (
        f"with a process leaving, the VM's memory read as {mapped}"
    )
