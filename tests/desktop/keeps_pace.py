"""How the keeps-pace area counts what the builder took from its VM, apart from the machine.

And how it reads where the builder keeps the VM's memory, further down.

A launcher under load is timed against its time with the load frozen, in the same machine. The
guest's weights decide what it waits for inside the machine, and cpu.pressure counts that wait.
They can't decide what the builder running the VM gives it: under load all four of the VM's
processors are busy and frozen about one is, and a builder short of its own splits what it has
between them. The guest's kernel counts that time as stolen, time a processor of its own was
ready to run and the builder ran something else, and charges it to no task. So each subtest
says, from /proc/stat, how much of the guest's busy time was stolen in each turn, and the share
that gives: how much more of its busy time the guest ran frozen than under load.

The net failed keys from 16 to 19 November only with the frozen key at 24 to 69 ms, a busy
builder's, where a quiet one's is 15 to 18, while the compositor and the shell waited for a
processor within what they may. So a run that fails on the net says what was stolen. Steal is
what the builder kept from the guest's own processors, so little stolen under load clears a
builder short of processors for those, but not one keeping QEMU's main loop or virtiofsd
waiting, which draw and serve the shell's frames while the guest counts itself idle. Much
stolen may be the builder's, or QEMU's own threads taking its processors as the shell works
harder, so that's read against the builder's own load at the time. No bar is stretched by the share:
held to two of the builder's processors on 19 November, in an earlier held subtest whose load
froze and ran by turns as the timed subtests' does, the guest's frozen turn lost time too and
the share read 1.27, too little for the four to six times the failing keys took. The held
subtest that stayed counts with the load running alone, so it can't measure that again.

The builders are cloud VMs, whose own host's taking of their processors they don't count as
stolen, so the guest counts that time as its own and steal can't show it. On the net from 16 to
20 November the frozen key took 15 to 31 ms, and each ms more frozen gave about 7 more under
load, where the bar allows 2: 9ca37a94 failed keys at 122 ms against 30 on 20 November and
passed its retry at 31 against 16, its launcher the same. So each subtest also times a fixed
loop in the guest each time the load turns and as it finishes, said beside the ticks, to say
how fast the builder ran the guest in each. On a builder on 20 November it took 96 to 114 ms
under load against 96 to 99 frozen in most turns, so the load barely slows it and it reads the
builder's own speed. At b508ac2e the keys subtest's frozen loop took a middle 145 ms and its
keys 102 against a bar of 98, where its frozen key took 24, as at 9c79f541, whose keys took 42
under load on a builder whose loop took 103. So the frozen key can't see a slow builder and the
loop can, and the keys bar's share of the frozen time is stretched by how many times slower
than a normal builder the keys subtest's frozen loops ran (Gauge.slowed, stretched_bar). Only
its loops run with the shell caught up and idle: the storm's one frozen loop runs through its
own storm, and the first opening's beside the shell's start, so theirs read the shell as well
as the builder, and those bars aren't stretched. No other subtest has failed on a slow builder.

Neither count sees what a builder balancing memory between its NUMA nodes costs the guest:
its kernel takes a fault on memory a thread touches to learn where it's used, and may then
move the page. On a builder of two nodes on 4 December one first opening in four under load
took over 100 ms, up to 286, against about 30, the guest counting nothing stolen and the loop
reading a normal builder, as a loop that touches little memory would. The builder's own
figures for the VM's threads (/proc/<pid>/task/<tid>/sched and stat), as two runs of sixteen
starts ended, stood at 350 and 450 thousand NUMA hinting faults, the kernel's figure that
Hinted reads and no running count, with 2 and 290 thousand pages moved, and the
guest's memory ending on the second node or split between the two; every opening over 50 ms
fell among 38 thousand or more of their minor faults. With the guest's memory under a policy
of its own, and nothing else changed, they stood at 3 and 4 thousand, 474 and 7 pages, the
memory all on node 0, and no opening ran long: so the faults fell on the guest's memory. The
area's machine asks QEMU for that policy (tests/desktop/desktop.nix), and the area reads from
the builder that the memory lies under it (placement) as each load starts, since a machine
that lost it would time as noisily as before with every other subtest able to pass. Each
load says as it ends what was taken under it (faulted): the builder's own count of NUMA
hinting faults and of pages moved for them, which is every process's it runs, so on a
builder running other work it reads that work's and not the VM's (52 million under one
load on 5 December, the VM's memory placed); for the VM's own threads that lasted the
load, which is the VM's alone, the pages moved for them, for how many the kernel's figure
of their hinting faults changed, and where it stood at each end, to hold against the
figures above: no count of what they took (Hinted); and the VM's processes' minor faults,
which hold the guest's first touches too, so say less: the runs of sixteen starts took 3.4
and 3.8 million without the policy and 1.3 million with it.
QEMU's heap, its stack and its screen's files stay under no policy; where the few thousand
hinting faults left fell wasn't read, and they slowed no opening.
"""

from __future__ import annotations

import contextlib
import re
from typing import TYPE_CHECKING, NamedTuple

if TYPE_CHECKING:
    from pathlib import Path

# The VM's processors, all busy under load and about one frozen, so the most the builder
# splitting what it has between them can stretch one; more would be the builder's own load
# changing between the turns, which the load's can't be told from.
PROCESSORS = 4
# PF_NO_SETAFFINITY, the flag on a thread whose processors the kernel lets no one set.
UNHOLDABLE = 0x04000000
# The rounds of the bash loop timed as each turn ends: about 200 ms of a busy laptop's on 20
# November, short beside a turn of keys.
LOOPED = 50_000
# The slowest a normal builder runs the frozen loop, in ms: its middle read 95 to 103 in the
# keys subtest of each of the net's 8 runs from e31a9832 to 4c4b837e on 20 November, whose keys
# held at 31 to 42 ms under load, and 145 at b508ac2e, whose keys took 102 against a bar of 98.
# It's a time of the guest's own bash, so a bash whose loop runs slower would stretch the keys
# bar on every builder: each run says its stretch, which reads 1.00 on a normal builder.
BUILDER_LOOP = 105
# The most a slow builder may stretch the keys bar, a little past b508ac2e's 1.38. A builder
# slower than that stretches it no further, so with b508ac2e's frozen key of 24 ms, keys six
# times as slow under load still fail on any builder.
SLOWEST_BUILDER = 1.5
# Half the least a step's bar under load may be, in ms (floored_bar): twice it is 110, the bar
# a frozen middle of 30 ms gave, so a frozen middle under 30 lowers the bar no further, and one
# from 30 up moves it as it did. A place is stepped into three times with the load frozen, and
# Recent's middle came in at 26 to 32 ms across four runs of two commits on 5 December, moving
# its bar from 102 to 114 under steps that took 95 to 105 ms each time, each of which passes
# 110.
STEPPED_LEAST = 55
# The file a guest's memory lies in, as QEMU's memory backend names it and the builder's
# numa_maps prints it; the names of its other files, its screen's among them, differ.
GUEST_MEMORY = "/memfd:memory-backend-memfd"
# What numa_maps prints for the policy the area's machine asks of QEMU, node 0 preferred, as an
# older kernel words it and as one that can prefer several nodes does. Anything else fails,
# the default among it. The kernel prints the policy of the task that started QEMU for a
# mapping that has none of its own, so that fails too, unless a builder starts its builds
# under this very policy, which numa_maps can't tell from the machine's own.
PLACED = ("prefer:0", "prefer (many):0")
# A count of pages on one of the builder's nodes, among a numa_maps line's fields.
ON_A_NODE = re.compile(r"\b(N\d+)=(\d+)")


class Mapped(NamedTuple):
    """A mapping of a guest's memory: the builder's policy for it, and its pages by node.

    The nodes are kept apart, so a run's log shows memory that spilt past a full node 0.
    """

    policy: str
    pages: dict[str, int]


def guest_memory(maps: str) -> list[Mapped]:
    """Give each mapping of a guest's memory that holds pages, from a process's numa_maps.

    A line is the mapping's address, its policy, then its fields, the file's first for a
    mapping of one. The policy may hold a space ("prefer (many):0") or an equals sign
    ("bind=static:0"), so it's read as all that lies between the address and the file. A
    backend QEMU was told of and never used maps the same file's name and holds no page, as
    nixpkgs' own does beside the area's, so one with no page on any node is no memory of the
    guest's and is left out.
    """
    mapped: list[Mapped] = []
    for line in maps.split("\n"):
        head, found, fields = line.partition(f" file={GUEST_MEMORY}")
        pages = {node: int(count) for node, count in ON_A_NODE.findall(fields)}
        if found and any(pages.values()):
            mapped.append(Mapped(head.partition(" ")[2], pages))
    return mapped


def started_stats(proc: Path, started: int) -> dict[int, str]:
    """Give the stat line of a process and of every one it started, and those they did.

    Read from the builder's /proc in one walk. For the process that started a VM they're QEMU
    and the virtiofsd beside it, which run the VM's work and map its memory. A process's own
    line counts for every thread it has had, ended or not. One whose line couldn't be read
    has an empty one.
    """
    stats: dict[int, str] = {}
    children: dict[int, list[int]] = {}
    for process in proc.iterdir():
        if not process.name.isdigit():
            continue
        # A process that ended as this read is no part of the VM, which runs on; the kernel
        # says so either way.
        with contextlib.suppress(FileNotFoundError, ProcessLookupError):
            # The parent follows the name, which may hold spaces, in its parentheses, and any
            # bytes: every process a shared builder runs is read, so a name that's no text
            # is kept from failing the read.
            stat = (process / "stat").read_text(errors="replace")
            stats[int(process.name)] = stat
            children.setdefault(int(after_name(stat)[1]), []).append(int(process.name))
    pids = [started]
    found: dict[int, str] = {}
    while pids:
        pid = pids.pop()
        found[pid] = stats.get(pid, "")
        pids.extend(children.get(pid, []))
    return found


def started_by(proc: Path, started: int) -> list[int]:
    """Give a process and every one it started, and those they did, from the builder's /proc."""
    return list(started_stats(proc, started))


def memory_of(proc: Path, started: int) -> dict[str, list[Mapped]]:
    """Give the guest's memory each of a VM's processes maps, by the process's name and pid.

    One that maps none isn't named. One that ended as this read maps nothing, and a kernel
    that knows no nodes has no numa_maps to read, so gives none at all. One the builder won't
    let be read is left to raise, since passing it over could pass a VM on its virtiofsd's
    word with QEMU's own unread.
    """
    mapped: dict[str, list[Mapped]] = {}
    for pid in started_by(proc, started):
        with contextlib.suppress(FileNotFoundError, ProcessLookupError):
            name = (proc / str(pid) / "comm").read_text(errors="replace").strip()
            found = guest_memory((proc / str(pid) / "numa_maps").read_text())
            if found:
                mapped[f"{name} ({pid})"] = found
    return mapped


def after_name(stat: str) -> list[str]:
    """Give the fields of a /proc stat line that follow the name, its state first.

    The name may hold spaces and parentheses, so they're read past the last parenthesis.
    """
    return stat.rsplit(")", 1)[1].split()


def thread_stats(proc: Path, started: int) -> dict[int, str]:
    """Give the stat line of every thread of a process and of those it started.

    For a VM they're QEMU's and the virtiofsd's beside it, which run the VM's work too.
    """
    stats: dict[int, str] = {}
    for pid in started_by(proc, started):
        with contextlib.suppress(FileNotFoundError, ProcessLookupError):
            # In the order of their names, so what a read gives never turns on the folder's.
            for thread in sorted((proc / str(pid) / "task").iterdir()):
                # One gone as this read is none to hold, and the threads after it still are.
                with contextlib.suppress(FileNotFoundError, ProcessLookupError):
                    stats[int(thread.name)] = (thread / "stat").read_text(errors="replace")
    return stats


def threads_of(proc: Path, started: int) -> dict[int, bool]:
    """Give every thread of a VM's processes, each saying whether the kernel lets it be held.

    One it refuses to hold to processors is then passed over rather than failing the hold or
    leaving the threads after it unheld, and the held subtest names it.
    """
    return {thread: holdable(stat) for thread, stat in thread_stats(proc, started).items()}


def minor_faults(proc: Path, started: int) -> int:
    """Give the minor faults a VM's processes have taken, and those they waited on have.

    They're the eighth and ninth fields after each's name. A builder's hinting faults on the
    guest's memory are among them. Read from each process's own line and not its threads',
    since a thread that ends takes its own count with it, QEMU's workers come and go, and a
    sum that can fall says nothing between two reads; a process that ends leaves its count
    with the one that waited on it. A starter whose line is gone counts nothing.
    """
    stats = [after_name(stat) for stat in started_stats(proc, started).values() if stat]
    return sum(int(fields[7]) + int(fields[8]) for fields in stats)


def hinted(proc: Path) -> tuple[int, int] | None:
    """Give the NUMA hinting faults a builder has taken and the pages it has moved for them.

    Its kernel's own counts, for every process it runs, which only rise, each read by its
    whole name: numa_hint_faults_local is another count. Nothing where its kernel keeps no
    such count or won't say, which is not a count of none.
    """
    counts: dict[str, str] = {}
    with contextlib.suppress(OSError):
        for line in (proc / "vmstat").read_text().splitlines():
            name, _, count = line.partition(" ")
            counts[name] = count
    if "numa_hint_faults" not in counts or "numa_pages_migrated" not in counts:
        return None
    return int(counts["numa_hint_faults"]), int(counts["numa_pages_migrated"])


class Hinted(NamedTuple):
    """What a thread's own sched says the builder's NUMA balancing did to it.

    `figure` is the kernel's total_numa_faults, which is no running count: as the thread
    takes a hinting fault after a scan, the kernel halves what it held and adds what was
    taken since. So it moves only while the thread takes such faults, either way, and keeps
    its last reading once they stop: one equal at two reads says none were taken between
    them, or as many each scan as before, and it is said as where it stood, never as a
    difference. `moved` is the pages moved for the thread, which only rises.
    """

    figure: int
    moved: int


def thread_said(sched: Path) -> Hinted | None:
    """Give what one thread's sched says of NUMA balancing, or nothing where it says none.

    A kernel built without the balancing writes a sched with neither line, which is not a
    thread that took none.
    """
    counts: dict[str, str] = {}
    for line in sched.read_text(errors="replace").splitlines():
        name, _, count = line.partition(":")
        counts[name.strip()] = count
    if "total_numa_faults" not in counts or "numa_pages_migrated" not in counts:
        return None
    return Hinted(int(counts["total_numa_faults"]), int(counts["numa_pages_migrated"]))


def thread_hints(proc: Path, started: int) -> dict[int, Hinted]:
    """Give what each thread of a VM's processes says of NUMA balancing, by thread.

    From each thread's own sched, the kernel's figures for that thread alone, where the
    builder's vmstat counts every process it runs. A thread that ends takes its figures with
    it, so two reads are compared thread by thread (faulted). A thread whose kernel says
    none, that ended as this read, or whose sched the builder won't let be read or words
    as no number isn't given: nothing is judged by these, so no read of them fails a load.
    """
    hints: dict[int, Hinted] = {}
    for pid in started_by(proc, started):
        with contextlib.suppress(OSError):
            for thread in sorted((proc / str(pid) / "task").iterdir()):
                with contextlib.suppress(OSError, ValueError):
                    said = thread_said(thread / "sched")
                    if said is not None:
                        hints[int(thread.name)] = said
    return hints


class Taken(NamedTuple):
    """What a VM and its builder have taken so far, as one read of the builder's /proc gives it.

    The VM's processes' minor faults, the builder's hinting faults and pages moved or nothing
    where it says none, and what each of the VM's threads says of its own.
    """

    minor: int
    builders: tuple[int, int] | None
    threads: dict[int, Hinted]


def taken(proc: Path, started: int) -> Taken:
    """Give what a VM and its builder have taken so far."""
    return Taken(minor_faults(proc, started), hinted(proc), thread_hints(proc, started))


def running(proc: Path, started: int) -> bool:
    """Whether any of a VM's processes still runs, as the builder's /proc reads.

    One ended and not yet waited for still has its line, which says so (Z, or X as it goes),
    and holds no count to compare.
    """
    stats = started_stats(proc, started).values()
    return any(stat and after_name(stat)[0] not in ("Z", "X") for stat in stats)


def threads_said(before: dict[int, Hinted], now: dict[int, Hinted]) -> str:
    """Say what a VM's own threads say of NUMA balancing across a load, from a read at each end.

    For the threads both reads found, with how many the first found beside them: their pages
    moved, for how many the kernel's figure of hinting faults changed at all, which says
    faults were taken under the load where equal ends say none or a steady rate, and where
    that figure stood at each end. Threads begun under the load are said with their pages
    moved, all of them the load's. A read that found none saying a figure is said as that,
    for the end it was, apart from threads none of which lasted.
    """
    if not before or not now:
        end = "" if not before and not now else " as it ended" if before else " as it began"
        return f"the VM's threads said no count of their own{end}"
    lasted = sorted(before.keys() & now.keys())
    if not lasted:
        return "none of the VM's threads that said a count lasted it"
    moved = sum(now[thread].moved - before[thread].moved for thread in lasted)
    changed = sum(now[thread].figure != before[thread].figure for thread in lasted)
    began = sum(before[thread].figure for thread in lasted)
    ended = sum(now[thread].figure for thread in lasted)
    begun = [said for thread, said in now.items() if thread not in before]
    return (
        f"the {len(lasted)} of the VM's {len(before)} threads that lasted it had {moved} pages"
        f" of their own moved and the kernel's figure of hinting faults changed for {changed}"
        f" of them, standing at {began} between them as it began and {ended} as it ended,"
        f" and {len(begun)} begun under it had {sum(said.moved for said in begun)} pages moved"
    )


def faulted(proc: Path, started: int, before: Taken) -> str:
    """Say what a VM and its builder took since a read that gave `before`.

    The builder's counts are said as every process's, since they are, and the VM's threads'
    own beside them (threads_said). A VM whose processes have ended has no count to take the
    earlier one from, so is said as that rather than as a count below nothing, and a builder
    that said no count at either read as that rather than as none.
    """
    now = taken(proc, started)
    if before.builders is None or now.builders is None:
        builders = "the builder said no count of NUMA hinting faults"
    else:
        hints, moved = (
            after - then for after, then in zip(now.builders, before.builders, strict=True)
        )
        builders = (
            f"every process on the builder took {hints} NUMA hinting faults between them"
            f" and {moved} pages were moved"
        )
    if not running(proc, started):
        return f"under this load {builders}, the VM's processes ending before theirs were read"
    threads = threads_said(before.threads, now.threads)
    minor = now.minor - before.minor
    return f"under this load {builders}, {threads}, and its processes took {minor} minor faults"


def placement(proc: Path, started: int) -> tuple[str, str | None]:
    """Give what to say of where a VM's memory lies, and what's wrong with it, if anything.

    Said with whether the builder balances at all, so a slow run isn't put down to balancing
    on a builder that doesn't.
    """
    mapped = memory_of(proc, started)
    said = (
        f"the builder's policy for the machine's memory, its pages by node: {mapped}, its"
        f" kernel.numa_balancing {balancing(proc)}"
    )
    return said, misplaced(mapped)


def balancing(proc: Path) -> str:
    """Say whether the builder balances memory between its nodes, as its kernel words it.

    A kernel that won't say reads as unreadable, not as off.
    """
    try:
        return (proc / "sys/kernel/numa_balancing").read_text().strip()
    except OSError:
        return "unreadable"


def misplaced(mapped: dict[str, list[Mapped]]) -> str | None:
    """Say what's wrong with where a VM's memory lies, or nothing when all of it is placed.

    No memory found is wrong too, since a builder that says nothing, or a QEMU that names its
    memory otherwise, has shown no policy. A process is named with all it maps when any of it
    is under another policy than the one asked for.
    """
    if not mapped:
        return "the builder's numa_maps show none of the VM's processes holding its memory"
    wrong = {
        process: found
        for process, found in mapped.items()
        if any(mapping.policy not in PLACED for mapping in found)
    }
    if wrong:
        return f"the machine's memory isn't under the policy asked for, {PLACED[0]}: {wrong}"
    return None


def builders_share(under: tuple[int, int], frozen: tuple[int, int]) -> float | None:
    """Give how much more the builder ran the guest frozen than under load, from 1 to PROCESSORS.

    Each turn is its stolen ticks and its busy ones, stolen included, over all the guest's
    processors, and the guest ran the part of its busy time not stolen. A builder stealing
    from both turns alike gives 1, as one stealing from neither does. A turn with no busy ticks,
    as when a subtest fails before its first freeze, has nothing to weigh, so gives none: a 1
    would read as nothing stolen, on the run it may explain.
    """
    (stolen_under, busy_under), (stolen_frozen, busy_frozen) = under, frozen
    if not busy_under or not busy_frozen:
        return None
    ran_under = 1 - stolen_under / busy_under
    ran_frozen = 1 - stolen_frozen / busy_frozen
    # Compared first, so turns stolen alike, wholly so too, give 1 rather than the cap.
    if ran_frozen <= ran_under:
        return 1.0
    if ran_under * PROCESSORS <= ran_frozen:
        return float(PROCESSORS)
    return ran_frozen / ran_under


def ticks(stat: str) -> tuple[int, int]:
    """Give the stolen ticks on /proc/stat's first line, and the busy ticks with them.

    Its fields are user, nice, system, idle, iowait, irq, softirq, steal, then the time spent
    running guests of its own, which user and nice already hold, so those aren't added again.
    """
    user, nice, system, _idle, _iowait, irq, softirq, steal = (
        int(field) for field in stat.split()[1:9]
    )
    return steal, user + nice + system + irq + softirq + steal


def looped(said: str) -> float:
    """Give the loop's time in ms from the guest's clock as it began and ended, in seconds."""
    began, ended = (float(stamp) for stamp in said.split())
    return (ended - began) * 1000


def every_tick(stat: str) -> int:
    """Give every tick on /proc/stat's first line, idle and iowait with the busy.

    It's the guest's own clock, so its busy ticks weigh against it whatever a read of them took.
    """
    return sum(int(field) for field in stat.split()[1:9])


def holdable(stat: str) -> bool:
    """Say from a thread's /proc stat line whether the kernel lets it be held to processors.

    Its flags are the seventh field after its name, which may hold spaces and parentheses, so
    the fields are read past the last parenthesis.
    """
    flags = int(after_name(stat)[6])
    return not flags & UNHOLDABLE


def stretched_bar(frozen: float, slower: float, more: float, slowed: float) -> float:
    """Give the most a middle under load may take: `slower` times its frozen and `more`.

    Only the share of the frozen time is stretched `slowed` times for a slow builder, since
    that's all b508ac2e needed (a bar of 116 against its 102), and stretching `more` too would
    let a slower launcher through on a slow builder.
    """
    return slowed * slower * frozen + more


def floored_bar(frozen: float, slower: float, more: float, least: float) -> float:
    """Give the most a step's middle under load may take, never under `slower` times `least`.

    The bar is `slower` times the step's middle with the load frozen and `more`, so it rides
    that middle, the second of three samples in a run, and one that came in fast lowered the bar
    under a step no slower. On 5 December four runs, each alone on a quiet builder, read
    Recent's middle under load at 95, 103, 105 and 97 ms against 32, 30, 26 and 26 with the load
    frozen: bars of 114, 110, 102 and 102, so the 105 failed where the 103 had passed, and the
    same commit passed on its next run. So the bar is never under `slower` times `least`: a
    frozen middle whose own bar would be lower than that lowers it no further, and any other
    moves the bar as it did (Y2YBTS, 2026-12-05).
    """
    return max(slower * frozen + more, slower * least)


def lower_middle(times: list[float]) -> float | None:
    """Give the middle of these times, the lower of two, or none for no time."""
    ranked = sorted(times)
    return ranked[(len(ranked) - 1) // 2] if ranked else None


class Gauge:
    """The fixed loop's times in ms, under load (True) and frozen (False), in the order run."""

    def __init__(self) -> None:
        """Start with no loop timed."""
        self.times: dict[bool, list[float]] = {True: [], False: []}

    def add(self, *, turn: bool, took: float) -> None:
        """Keep a loop's time with the kind of turn it ended."""
        self.times[turn].append(took)

    def slowed(self) -> float:
        """Give how many times slower than a normal builder the frozen loops ran, 1 at least.

        It's their middle, the lower of two, over BUILDER_LOOP, held to SLOWEST_BUILDER. Only
        the frozen loops weigh, since under load the guest's own load may slow them, and none
        weighs nothing, as when a subtest fails before its first freeze. A builder no slower
        than BUILDER_LOOP tightens nothing and stretches nothing.
        """
        frozen = lower_middle(self.times[False])
        if frozen is None:
            return 1.0
        return min(max(frozen / BUILDER_LOOP, 1.0), SLOWEST_BUILDER)

    def said(self) -> str:
        """Say the middle loop of each kind of turn, the lower of two, and each loop's time.

        Each kind's loops keep the order they ran in, so a slow one can be matched to its turn.
        """

        def middle(times: list[float]) -> str:
            took = lower_middle(times)
            return "none" if took is None else f"{took:.0f} ms"

        def each(times: list[float]) -> list[int]:
            return [round(took) for took in times]

        under, frozen = self.times[True], self.times[False]
        return (
            f"a fixed loop of {LOOPED} rounds took a middle {middle(under)} under load against"
            f" {middle(frozen)} frozen, each in the order run under load {each(under)} and"
            f" frozen {each(frozen)}"
        )


class Ledger:
    """The guest's stolen and busy ticks in each turn, under load (True) and frozen (False)."""

    def __init__(self, stat: str) -> None:
        """Start counting from the kernel's line as it stands."""
        self.last = ticks(stat)
        self.turns: dict[bool, tuple[int, int]] = {True: (0, 0), False: (0, 0)}
        # Every tick on the last line, as last holds its stolen and busy ones.
        self.last_every = every_tick(stat)
        self.ticked: dict[bool, int] = {True: 0, False: 0}
        # Whether the load is between turns, from asking it to turn until it has.
        self.between = False

    def turning(self) -> None:
        """Keep what's counted in neither turn until it's turned, so a failed turn keeps none."""
        self.between = True

    def turned(self) -> None:
        """Keep what's counted with its turn again, the load having turned."""
        self.between = False

    def count(self, stat: str, *, turn: bool | None) -> None:
        """Count the ticks since the last line into this turn, or into none while it turned."""
        now = ticks(stat)
        every = every_tick(stat)
        if turn is not None and not self.between:
            stolen, busy = self.turns[turn]
            self.turns[turn] = (stolen + now[0] - self.last[0], busy + now[1] - self.last[1])
            self.ticked[turn] += every - self.last_every
        self.last = now
        self.last_every = every

    def said(self) -> str:
        """Say each turn's stolen and busy ticks, and the share they give, if any."""
        under, frozen = self.turns[True], self.turns[False]
        (stolen_under, busy_under), (stolen_frozen, busy_frozen) = under, frozen
        share = builders_share(under, frozen)
        shared = "so no share" if share is None else f"a share of {share:.2f}"
        return (
            f"the guest counted {stolen_under} of {busy_under} busy ticks stolen under load,"
            f" against {stolen_frozen} of {busy_frozen} frozen, {shared}"
        )
