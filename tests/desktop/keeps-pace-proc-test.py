"""How the keeps-pace area reads its builder's /proc, with no machine to load.

The area reads from the builder where its VM's memory lies and under what policy, which each
load must pass, which of the VM's threads the kernel holds, and what the builder's NUMA
balancing took under each load (keeps_pace.py). Those reads are held here on a stand-in /proc
planted with a VM's processes; the ticks and bars the area judges by are held beside this, in
keeps-pace-test.py.
"""

from __future__ import annotations

from pathlib import Path

import pytest
from keeps_pace import (
    Hinted,
    Mapped,
    balancing,
    faulted,
    guest_memory,
    hinted,
    holdable,
    memory_of,
    minor_faults,
    misplaced,
    placement,
    started_by,
    taken,
    thread_hints,
    threads_of,
)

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
# A thread's stat line, its name holding a space and a parenthesis, with PF_NO_SETAFFINITY set
# among its flags, the seventh field after the name, and with the flag next to it set instead.
REFUSED = "812 (qemu (io) 1) S 1 812 812 0 -1 69238848 0 0"
ALLOWED = "812 (qemu (io) 1) S 1 812 812 0 -1 35684416 0 0"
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
OWN = Hinted(figure=1200, moved=3)
WORKERS = Hinted(figure=77, moved=0)
QEMUS_BEGUN = 70
# Threads of QEMU's named before its own: one whose sched the builder refuses, one whose
# sched words a figure as no number, and one whose sched holds one of the two lines.
QEMUS_REFUSED = 65
QEMUS_WORDED = 61
QEMUS_HALF = 60
# One of QEMU's own that is leaving: its line is still read, and nothing else of it.
LEAVING = 69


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


def test_a_thread_the_kernel_refuses_to_hold_is_told_by_its_flags() -> None:
    """PF_NO_SETAFFINITY in its flags, read past a name holding parentheses, marks it unholdable."""
    assert not holdable(REFUSED), f"{REFUSED!r} read as a thread the kernel lets be held"
    assert holdable(ALLOWED), f"{ALLOWED!r} read as a thread the kernel refuses to hold"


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
        f"total_numa_faults                            : {said.figure:>20}\n"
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

    One whose sched holds neither line or only one, one that ends as its sched is read, one
    the builder refuses and one worded as no number aren't given, and each of those of
    QEMU's, named before its own in its folder, ends no read of the rest.
    """
    scheduled(proc, QEMU, QEMU, OWN)
    scheduled(proc, QEMU, QEMUS_WORKER, WORKERS)
    scheduled(proc, STRANGER, STRANGER, OWN)
    scheduled(proc, SERVER, SERVER, None)
    for gone in (QEMUS_GONE, QEMUS_REFUSED, QEMUS_WORDED, QEMUS_HALF):
        scheduled(proc, QEMU, gone, OWN)
    ending(monkeypatch, f"/task/{QEMUS_GONE}/sched")
    ending(monkeypatch, f"/task/{QEMUS_REFUSED}/sched", error=PermissionError)
    task = proc / str(QEMU) / "task"
    (task / str(QEMUS_WORDED) / "sched").write_text(
        "numa_pages_migrated : many\ntotal_numa_faults : 3\n"
    )
    (task / str(QEMUS_HALF) / "sched").write_text("total_numa_faults : 3\n")
    found = thread_hints(proc, STARTER)
    assert found == {QEMU: OWN, QEMUS_WORKER: WORKERS}, f"the VM's threads read {found}"


def test_a_load_says_what_was_taken_since_it_began(proc: Path) -> None:
    """What a load says as it ends is each count's difference from the read as it began.

    The builder's from counts that stood above none before it. The VM's threads' own for
    the threads both reads found, two of the first read's three: one that ended under the
    load takes its figures with it. Their pages moved are a difference; the kernel's figure
    of their faults, which fell for one here and stayed for the other, is said as it stood,
    with how many it changed for. The two begun under the load say their pages moved whole.
    """
    (proc / "vmstat").write_text(VMSTAT_BEFORE)
    scheduled(proc, QEMU, QEMU, OWN)
    scheduled(proc, QEMU, QEMUS_WORKER, WORKERS)
    scheduled(proc, QEMU, QEMUS_GONE, Hinted(figure=500, moved=9))
    before = taken(proc, STARTER)
    (proc / "vmstat").write_text(VMSTAT)
    scheduled(proc, QEMU, QEMU, Hinted(figure=310, moved=OWN.moved + 5))
    scheduled(proc, QEMU, QEMUS_WORKER, Hinted(figure=WORKERS.figure, moved=WORKERS.moved + 2))
    (proc / str(QEMU) / "task" / str(QEMUS_GONE) / "sched").unlink()
    scheduled(proc, QEMU, QEMUS_BEGUN, Hinted(figure=999, moved=44))
    scheduled(proc, QEMU, QEMUS_REFUSED, Hinted(figure=5, moved=1))
    (planted(proc, LEAVING, "qemu-io", QEMU) / "numa_maps").write_text(OTHER_MAPS)
    said = faulted(proc, STARTER, before)
    assert said == (
        f"under this load every process on the builder took {HINTS - HINTS_BEFORE} NUMA"
        f" hinting faults between them and {MOVED - MOVED_BEFORE} pages were moved, the 2 of"
        " the VM's 3 threads that lasted it had 7 pages of their own moved and the kernel's"
        " figure of hinting faults changed for 1 of them, standing at"
        f" {OWN.figure + WORKERS.figure} between them as it began and 387 as it ended, and 2"
        f" begun under it had 45 pages moved, and its processes took {FAULTED + REAPED}"
        " minor faults"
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


def test_threads_saying_a_count_at_one_end_alone_are_said_by_that_end(proc: Path) -> None:
    """A read that found no thread saying a figure is named for its end, not as threads gone."""
    before = taken(proc, STARTER)
    scheduled(proc, QEMU, QEMU, OWN)
    said = faulted(proc, STARTER, before)
    assert ", the VM's threads said no count of their own as it began, and its" in said, said
    before = taken(proc, STARTER)
    (proc / str(QEMU) / "task" / str(QEMU) / "sched").unlink()
    said = faulted(proc, STARTER, before)
    assert ", the VM's threads said no count of their own as it ended, and its" in said, said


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
