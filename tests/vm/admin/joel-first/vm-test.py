"""Joel's shell never waits on memory while agents' work bursts for it.

default.nix, beside this, runs this through pytest inside the driver (tests/lib/vm_pytest.py).
It replays 12 November's 16:33 freeze on a machine of an eighth of the laptop's memory. Agents'
sessions, their work, the work other sessions wait on and Joel's apps first hold memory, each in
its slice, and uses it over and over, his apps as the sessions do. A stand-in shell then draws a
frame every 16 ms in session.slice, and a few seconds in, a fetch in agents.slice and a grep and
three smaller commands in jobs.slice burst for more, as they did. As then, every slice stays
under its own ceiling, and together they pass memory by a fifth.

Each run says, beside its frames, how long the session waited on memory and on a processor, and
how much of the processors' time went to the kernel or to the builder's other work. On 15
November three runs had frames up to 133 ms late while the session waited 0 ms on memory, and the
burst kept the four processors 60% in the kernel, reclaiming and swapping for the other slices.
Over 11 runs to 16 November the worst frame did not follow the session's processor wait, and
programs never reclaimed themselves, so each run also says what kswapd and zswap did, and the
stand-in says what its worst frame's process ran, waited for and faulted in.

What the slices decide is whether what Joel uses waits on memory, so that is what the test judges:
neither the session nor his apps wait a frame's time on memory through the burst, and reclaim by
programs themselves reaches no page of either. How often programs reclaimed for themselves is said
and not judged: on 14 December, over 37 runs, they did in none of 18 under the multi-gen LRU and in
11 of 19 under the older lists the memory module ranks by, 1 to 43 times, all in the Normal zone,
while the slice that bursts waited no longer on memory (17 s against 21 s) and the session waited
at most 2 ms. His apps sat untouched in those; in five runs since, using what they hold, they
waited 0 ms, and 73 s once given a ceiling under it as the burst began.
A frame's lateness is said but not judged, since on a builder it follows the builder: over twelve
of the merge net's runs to 16 November the worst frame came 10 to 127 ms late, while in every one
the session waited 0 ms on memory. The kernel's samples of the shell's time that day found no lock
or memory charge behind it.
"""

from __future__ import annotations

import json
from typing import TYPE_CHECKING, Any

import pytest

if TYPE_CHECKING:
    from test_driver.machine import BaseMachine

ACCOUNT = "/sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service"
RUNTIME = "/run/user/1000"
FILES = "/home/alice"

# What each slice holds, in MiB. Joel's apps and the shell hold what they
# held on the laptop at 17:06 divided by eight, 5.9 GiB and 2.5. The rest is
# sized as 16:33 was: agents' sessions, with the fetch's 3.5 GiB, half read
# and half its own, and jobs, with the grep's reading and three commands of
# 1.4 to 1.8 GiB, each just under its slice's ceiling of today, and shared's
# file cache under its own, so that only together do they pass memory.
SESSIONS = 20
SESSION = 150
JOBS_HELD = 1536
SHARED_READ = 1000
APPS = 768
SCENE = 320
FETCH_HELD = 450
FETCH_READ = 450
GREP_READ = 1000
COMMANDS = 3
COMMAND = 350
# How often each walks what it holds, in seconds: a session's collector now
# and then, a build and the burst's work all the time.
SESSION_WALK = 3
WORK_WALK = 1

# How long the shell draws, and how far in the burst comes.
DRAWING = 40
BURST_AFTER = 5
# The latest a frame may come, in milliseconds: a frame's time, past which
# it misses the screen's next refresh and is dropped. On today's slices of
# 12 November the worst came 108 ms and 34 ms late in two runs; with the
# floors and ceilings fitted, 5.6 ms.
LATEST = 16
# The kernel's reclaim and zswap counts each run says it did through the burst:
# kswapd's pages scanned and taken back, and zswap's pages stored and loaded.
WATCHED = ("pgscan_kswapd", "pgsteal_kswapd", "zswpout", "zswpin")
# What a group's memory.stat counts of its pages scanned and taken by programs' own reclaim.
DIRECT = ("pgscan_direct", "pgsteal_direct")

READS = {
    "pushed": SHARED_READ,
    "fetched": FETCH_READ,
    "grepped": GREP_READ,
}


class Account:
    """Alice's account, where every stand-in runs as a unit of her manager's."""

    def __init__(self, machine: BaseMachine, values: dict[str, Any]) -> None:
        """Act on alice's account on the machine, running the values' programs."""
        self.machine = machine
        self.python: str = values["python"]
        self.frames: str = values["frames"]
        self.work: str = values["work"]

    def run(self, unit: str, slice_: str, command: str) -> None:
        """Run the command as a unit of alice's in the slice."""
        self.machine.succeed(
            f"systemd-run -M alice@ --user --slice={slice_} --unit={unit} {command}"
        )

    def start_working(self, unit: str, slice_: str, mib: int, every: float) -> str:
        """Start using that many MiB in the slice every so often, giving where it says it's full."""
        said = f"{RUNTIME}/{unit}.pid"
        self.run(unit, slice_, f"{self.python} {self.work} {mib} {every} {said}")
        return said

    def work_with(self, unit: str, slice_: str, mib: int, every: float) -> None:
        """Use that many MiB in the slice every so often, once it's all held."""
        self.machine.wait_for_file(self.start_working(unit, slice_, mib, every), timeout=120)

    def read(self, name: str, slice_: str) -> None:
        """Read the named file in the slice, so its pages are the slice's cache."""
        self.run(
            name, slice_, f"/run/current-system/sw/bin/dd if={FILES}/{name} of=/dev/null bs=1M"
        )

    def used(self, slice_: str) -> int:
        """Give the slice's memory, in MiB."""
        return int(self.machine.succeed(f"cat {ACCOUNT}/{slice_}/memory.current")) >> 20


def stalls(machine: BaseMachine) -> int:
    """Give how many times a program has had to reclaim memory itself."""
    return int(machine.succeed("awk '/^allocstall_/ { n += $2 } END { print n + 0 }' /proc/vmstat"))


def reached(machine: BaseMachine) -> int:
    """Give how often programs' own reclaim scanned or took a page of the session's or his apps'."""
    stats = f"cat {ACCOUNT}/session.slice/memory.stat {ACCOUNT}/app.slice/memory.stat"
    lines = (line.split() for line in machine.succeed(stats).splitlines())
    pages = [int(count) for name, count in lines if name in DIRECT]
    assert len(pages) == 2 * len(DIRECT), f"two groups' memory.stat gave {len(pages)} counts"
    return sum(pages)


def waited(machine: BaseMachine) -> dict[str, int]:
    """Give the microseconds any program of the session's or his apps' waited on memory.

    And those the session's all waited on a processor, each from its group's pressure line.
    """
    of = {
        "memory": ("session.slice/memory", "some"),
        "processor": ("session.slice/cpu", "full"),
        "apps": ("app.slice/memory", "some"),
    }
    return {
        kind: int(machine.succeed(f"grep '^{line} ' {ACCOUNT}/{group}.pressure").split("total=")[1])
        for kind, (group, line) in of.items()
    }


def reclaiming(machine: BaseMachine) -> dict[str, int]:
    """Give the kernel's reclaim and zswap work so far, kswapd's processor time in ticks."""
    ticks = "for p in $(pgrep '^kswapd'); do cat /proc/$p/stat; done"
    # A kernel thread's name has no spaces, so utime and stime are the 14th and 15th fields.
    kswapd = sum(
        int(fields[13]) + int(fields[14])
        for fields in (line.split() for line in machine.succeed(ticks).splitlines())
    )
    lines = machine.succeed("cat /proc/vmstat").splitlines()
    pairs = (line.split() for line in lines)
    counts = {name: int(count) for name, count in pairs if name in WATCHED}
    return {"kswapd": kswapd, **counts}


def processors(machine: BaseMachine) -> list[int]:
    """Give the processors' time so far, in ticks, as /proc/stat's first line counts it."""
    return [int(ticks) for ticks in machine.succeed("head -1 /proc/stat").split()[1:]]


def spent(before: list[int], after: list[int]) -> str:
    """Say what share of the processors' time between the two went to the kernel and the host."""
    ticks = [later - earlier for earlier, later in zip(before, after, strict=True)]
    # user, nice, system, idle, iowait, irq, softirq, steal
    kernel = ticks[2] + ticks[5] + ticks[6]
    every = sum(ticks)
    return f"{100 * kernel // every}% kernel, {100 * ticks[7] // every}% taken by the host"


@pytest.fixture(scope="module")
def loaded(machine: BaseMachine, values: dict[str, Any]) -> Account:
    """Give alice's account holding what the laptop's slices held before the burst."""
    machine.wait_for_unit("user@1000.service")
    # Written by root, the files' pages would be root's; out of the cache,
    # each is charged to the slice that reads it first.
    for name, mib in READS.items():
        machine.succeed(f"head -c {mib}M /dev/urandom > {FILES}/{name}")
    machine.succeed(f"chown alice {FILES}/* && sync && echo 3 > /proc/sys/vm/drop_caches")
    account = Account(machine, values)
    # His apps use what they hold, as agents' sessions do: held untouched, nothing of theirs
    # could wait, whatever the slices did.
    account.work_with("apps", "app.slice", APPS, SESSION_WALK)
    for n in range(SESSIONS):
        account.work_with(f"session-{n}", "agents.slice", SESSION, SESSION_WALK)
    account.work_with("build", "jobs.slice", JOBS_HELD, WORK_WALK)
    account.read("pushed", "shared.slice")
    return account


def test_the_shell_never_waits_on_memory_through_a_burst_of_work(loaded: Account) -> None:
    """Joel's shell never waits on memory while agents' work bursts."""
    machine = loaded.machine
    result = f"{RUNTIME}/frames.json"
    before, reached_before = stalls(machine), reached(machine)
    waited_before = waited(machine)
    ticks_before = processors(machine)
    reclaimed_before = reclaiming(machine)
    loaded.run(
        "shell",
        "session.slice",
        f"{loaded.python} {loaded.frames} {SCENE} {DRAWING} {result}",
    )
    machine.sleep(BURST_AFTER)
    loaded.start_working("fetch", "agents.slice", FETCH_HELD, WORK_WALK)
    loaded.read("fetched", "agents.slice")
    loaded.read("grepped", "jobs.slice")
    for n in range(COMMANDS):
        loaded.start_working(f"command-{n}", "jobs.slice", COMMAND, WORK_WALK)
    machine.wait_for_file(result, timeout=DRAWING * 4)
    frames = json.loads(machine.succeed(f"cat {result}"))
    held = {
        slice_: loaded.used(slice_)
        for slice_ in ("session.slice", "app.slice", "agents.slice", "jobs.slice")
    }
    ticks = spent(ticks_before, processors(machine))
    reclaimed = {
        kind: count - reclaimed_before.get(kind, 0) for kind, count in reclaiming(machine).items()
    }
    waited_after = waited(machine)
    session = {kind: (waited_after[kind] - total) // 1000 for kind, total in waited_before.items()}
    taken = reached(machine) - reached_before
    said = (
        f"{frames}, the session waited {session['memory']} ms on memory and "
        f"{session['processor']} ms on a processor, his apps {session['apps']} ms on memory, "
        f"{ticks}, {stalls(machine) - before} reclaims by programs themselves, {taken} scans or "
        f"takes of the session's or his apps' pages by such, {held} MiB, "
        f"the kernel's own reclaim and zswap: {reclaimed}"
    )
    print(f"the shell's frames: {said}")
    assert frames["frames"] >= DRAWING * 50, f"the shell drew too few frames: {said}"
    working, _ = machine.execute("systemctl -M alice@ --user is-active apps.service")
    assert working == 0, f"his apps stopped using what they hold before the burst ended: {said}"
    theirs = max(session["memory"], session["apps"])
    assert theirs <= LATEST, f"the session or his apps waited past {LATEST} ms on memory: {said}"
    assert taken == 0, f"programs' own reclaim reached the session's or his apps' memory: {said}"
