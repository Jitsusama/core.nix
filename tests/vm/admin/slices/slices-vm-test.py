"""What the kernel gives each slice, the account's and the system's, in a virtual machine.

default.nix, beside this, runs this through pytest inside the driver (tests/lib/vm_pytest.py), and
its opening comment says why the kernel is asked rather than the module's settings read back. Each
test asks for the state it starts from as a fixture: the account's slices held open on the machine
naming no disk, its jobs' holders running, or the holders running on the machine ranking its
agents' work into tiers. A test that starts work names it by its own seconds, so any test runs
alone with `-k`. The programs the units run are default.nix's, given as the `values` fixture.
"""

from __future__ import annotations

import datetime as dt
import json
from typing import TYPE_CHECKING, Any

import pytest
import vm_helpers

if TYPE_CHECKING:
    from test_driver.driver import Driver
    from test_driver.machine import BaseMachine

ACCOUNT = "/sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service"
JOBS = f"{ACCOUNT}/jobs.slice"
TIMED = f"{JOBS}/jobs-timed.slice"
WORK = f"{JOBS}/jobs-work.slice"
MIB = 2**20
# The memory shares the module keeps for apps, hard and a larger soft one, for agents' sessions
# beside them, soft, and for every slice above both, one of each, the soft one covering all three.
APPS_SHARE = 0.13
APPS_SOFT_SHARE = 0.20
AGENTS_SHARE = 0.10
ABOVE_SOFT_SHARE = 0.38
SESSION_FLOOR = 4608 * MIB
# The one hard part of agents.slice's floor: jobs-sorter's hard floors on at most three windows'
# pi or conversation, beside the floors of the account's own units in it, of which this
# machine's account has none, having no home-manager user.
AGENTS_FLOOR = 1536 * MIB
# The account's hard floor, and every slice's above it: app.slice's 13%, session.slice's and
# agents.slice's sizes, as a share of the 62 GiB machine the module measured them on, rounded
# up, which comes to 23% here.
ABOVE_SHARE = 0.23
# The journal's soft floor, which every machine's system.slice claims.
JOURNAL_FLOOR = 64 * MIB
# The share of memory past which work in jobs is slowed.
JOBS_HIGH = 0.19
# How much of the first CPU's running time the light quest must have, alone. It's a share
# of the time the CPU ran rather than of the clock, since a loaded host runs a virtual
# CPU only part of each second. It's most, not nearly all: a weight that held the quest back
# would leave it little, while inside a virtual machine that is itself virtual the rest of
# the CPU's work costs more, and on 29 October the quest had 70% there.
ALONE_SHARE = 0.5
# How much of that time the first CPU may sit idle while the light quest wants it.
IDLE_SHARE = 0.05
# How far from four to one the heavy quest's share against the light one's may go on a
# virtual CPU.
LEAST_RATIO = 2.5
MOST_RATIO = 6.5
# How long a unit, a scope or a weight may take to appear.
APPEARING = dt.timedelta(seconds=30)
# How long jobs' ceiling may take to rise once jobs fills it: the 30 s nothing else must have
# waited on memory, from the sorter's first quiet look, and the minute a loaded host may take to
# read the file in.
RISING = dt.timedelta(seconds=90)
# The scopes held below jobs.slice by work an agent writes there, as the sorter names them.
WORK_SCOPE = "jobs-work.slice/work-.*\\.scope$"
# How many heavy starts come at once, as about thirteen sessions' builds did when a hold ended
# on 9 November, and how late the foreground may wake beside them, in microseconds: a tenth
# of a second, past which typing and a call's sound are seen to stall, on an idle host. A busy
# host stretches it by its pace, since it runs the machine's processors only part of each
# second; the door let wrong stalls for seconds, a call's microphone 59 s on 9 November, which
# even four tenths of a second tells.
STARTS = 13
LATEST_WAKE = 100_000
# How many tenths of a second the foreground waits through, while they start and grow.
WAKES = 150
# The stand-in builds, as the door knows them by their words.
BUILDS = "^nix-build -v RS=x"


class Account:
    """Alice's account on a machine, where the programs its units run are the values'."""

    def __init__(self, machine: BaseMachine, values: dict[str, Any]) -> None:
        """Act on alice's account on that machine, running the values' programs."""
        self.machine = machine
        self.sleep: str = values["sleep"]
        self.bash: str = values["bash"]
        self.chrt: str = values["chrt"]
        self.taskset: str = values["taskset"]
        self.wakes: str = values["wakes"]
        self.awk: str = values["awk"]

    def hold(self, name: str) -> None:
        """Hold the account's slice open, since its cgroup exists only while something runs."""
        self.machine.succeed(
            f"systemd-run -M alice@ --user --slice={name}.slice --unit=in-{name}"
            f" {self.sleep} infinity"
        )
        self.machine.wait_until_succeeds(
            f"systemctl -M alice@ --user is-active in-{name}.service", timeout=APPEARING
        )

    def read(self, path: str) -> str:
        """Give what the kernel's file holds, without the trailing newline."""
        return self.machine.succeed(f"cat {path}").strip()

    def write_into_jobs(
        self, unit: str, cgroup: str, command: str, quest: str | None = None
    ) -> None:
        """Write a shell into the cgroup as pi does, to run the command once it's sorted."""
        named = f" -E PI_QUEST={quest}" if quest else ""
        self.machine.succeed(
            f"systemd-run -M alice@ --user --slice=jobs.slice --unit={unit}{named}"
            f" --expand-environment=no -p KillMode=process {self.bash} -c"
            f" 'echo $$ > {cgroup}/cgroup.procs;"
            " until grep -q /work- /proc/$$/cgroup; do sleep 0.1; done;"
            f" {command} & wait'"
        )

    def sleeping(self, seconds: int) -> str:
        """Give the process id of the sleep that waits the given seconds.

        Each subtest's sleeps wait a number of seconds no other subtest's do, since one
        left running would be found here too.
        """
        return f"$(pgrep -xf '{self.sleep} {seconds}')"

    def cgroup_of(self, seconds: int) -> str:
        """Give the cgroup of the sleep that waits the given seconds."""
        return self.read(f"/proc/{self.sleeping(seconds)}/cgroup")

    def wait_until_in(self, seconds: int, pattern: str) -> None:
        """Wait until the sleep that waits the given seconds is in a cgroup matching it."""
        self.machine.wait_until_succeeds(
            f"grep -q '{pattern}' /proc/{self.sleeping(seconds)}/cgroup", timeout=APPEARING
        )

    def weigh_quests(self, weights: dict[str, int]) -> None:
        """Write each quest's weight where pi's sessions keep it."""
        self.machine.succeed("install -d -o alice -m 700 /run/user/1000/jobs")
        self.machine.succeed(
            f"echo '{json.dumps(weights)}' > /run/user/1000/jobs/quests.json.tmp"
            " && mv /run/user/1000/jobs/quests.json.tmp /run/user/1000/jobs/quests.json"
        )

    def floor(self, path: str) -> int:
        """Give the memory, in bytes, the kernel keeps for the cgroup whatever else needs it."""
        return int(self.read(f"{path}/memory.min"))

    def soft_floor(self, path: str) -> int:
        """Give the memory, in bytes, the kernel keeps for the cgroup while it finds other."""
        return int(self.read(f"{path}/memory.low"))

    def stolen(self) -> tuple[int, int]:
        """Give the time the host took from the machine's processors, and all their time, in ticks.

        /proc/stat's eighth figure is what the host ran in the machine's place, which its
        load average only guesses at: a host with many processors can stand at a load of sixty
        and still keep a machine waiting.
        """
        ticks = [int(n) for n in self.machine.succeed("head -1 /proc/stat").split()[1:9]]
        return ticks[7], sum(ticks)

    def memory(self) -> int:
        """Give the memory the kernel reports, in bytes, which systemd turns a share into."""
        return int(self.machine.succeed("awk '/MemTotal/ {print $2}' /proc/meminfo")) * 1024


@pytest.fixture(scope="module")
def started(driver: Driver) -> None:
    """Boot both machines at once, so a slow host waits for one boot rather than two.

    Every wait the tests make from here allows for how busy the host is as it starts, since a
    busy host is slower at everything.
    """
    # The machines wait through the driver's machine module's retry, which this replaces; the
    # globals a script would have had are only somewhere to put the copy it also makes.
    vm_helpers.pace_the_driver({})
    driver.start_all()


@pytest.fixture(scope="module")
def account(started: None, machine: BaseMachine, values: dict[str, Any]) -> Account:
    """Hold the account's slices and machine.slice open on the machine naming no disk."""
    del started
    machine.wait_for_unit("user@1000.service")
    held = Account(machine, values)
    for name in ["app", "agents", "session", "background", "shared"]:
        held.hold(name)
    machine.succeed(f"systemd-run --slice=machine.slice --unit=in-machine {held.sleep} infinity")
    machine.wait_for_unit("in-machine.service")
    return held


@pytest.fixture(scope="module")
def drive(account: Account) -> str:
    """Give the major and minor number of the drive behind /home, the partition's parent."""
    source = account.machine.succeed("findmnt -nvo SOURCE -T /home").strip()
    parent = account.machine.succeed(f"lsblk -dno PKNAME {source}").strip()
    return account.read(f"/sys/class/block/{parent or source.removeprefix('/dev/')}/dev")


@pytest.fixture(scope="module")
def jobs(account: Account) -> Account:
    """Wait for the holders of timed and awaited work to run, as their cgroups need."""
    for holder in ["timed", "awaited"]:
        account.machine.wait_until_succeeds(
            f"systemctl -M alice@ --user is-active {holder}.service", timeout=APPEARING
        )
    return account


@pytest.fixture(scope="module")
def ranked(started: None, machines: dict[str, BaseMachine], values: dict[str, Any]) -> Account:
    """Wait for the holders on the machine whose sorter ranks quests into tiers."""
    del started
    machine = machines["ranked"]
    machine.wait_for_unit("user@1000.service")
    for holder in ["timed", "awaited"]:
        machine.wait_until_succeeds(
            f"systemctl -M alice@ --user is-active {holder}.service", timeout=APPEARING
        )
    return Account(machine, values)


def parent_quests(account: Account, parents: dict[str, str]) -> None:
    """Write each open quest's parent where the harness keeps them."""
    account.machine.succeed("install -d -o alice -m 700 /run/user/1000/jobs")
    account.machine.succeed(
        f"echo '{json.dumps(parents)}' > /run/user/1000/jobs/parents.json.tmp"
        " && mv /run/user/1000/jobs/parents.json.tmp /run/user/1000/jobs/parents.json"
    )


def used(account: Account, path: str) -> int:
    """Give the CPU, in microseconds, a cgroup has used."""
    stat = account.read(f"{path}/cpu.stat")
    return int(next(line.split()[1] for line in stat.splitlines() if line.startswith("usage_usec")))


def latency(account: Account, name: str, under: str = ACCOUNT) -> str:
    """Give the latency target the kernel holds for the slice, under its holder's cgroup."""
    return account.read(f"{under}/{name}.slice/io.latency")


def test_no_slice_inside_the_account_has_one(account: Account) -> None:
    """No slice inside the account has one, so the kernel never holds Joel's own work back."""
    for name in ("app", "session", "agents", "shared", "jobs", "background"):
        assert latency(account, name) == "", name


def test_every_account_has_it_and_machines_none(account: Account, drive: str) -> None:
    """Among the system's, every account has a millisecond on the drive, and machines none."""
    assert latency(account, "user", "/sys/fs/cgroup") == f"{drive} target=1000"
    assert latency(account, "machine", "/sys/fs/cgroup") == ""
    assert latency(account, "system", "/sys/fs/cgroup") == ""


def test_apps_keep_a_hard_share_of_memory(account: Account) -> None:
    """Apps keep a hard share of memory, agents' sessions and system services a soft one.

    Apps, the desktop and the sessions have zswap's writeback to the disk off, by their slices.

    Agents' sessions keep a hard floor as large as the account's own units' in agents.slice and
    jobs-sorter's three 512M hard floors on the windows Joel is at.
    Every slice above both claims them too. system.slice claims what its
    services' floors add up to, at least those running now, so theirs hold.
    The remount that turns favordynmods on keeps memory_recursiveprot, without
    which none of these floors would reach the slices below.
    """
    account.machine.wait_for_unit("cgroups-favor-moves.service")
    account.machine.succeed("systemctl restart cgroups-favor-moves.service")
    flags = account.machine.succeed("findmnt -no OPTIONS /sys/fs/cgroup").strip().split(",")
    for flag in ("favordynmods", "nsdelegate", "memory_recursiveprot", "memory_hugetlb_accounting"):
        assert flag in flags, f"cgroup2 lacks {flag} after the remount: {flags}"
    total = account.memory()
    above = [ACCOUNT, "/sys/fs/cgroup/user.slice/user-1000.slice", "/sys/fs/cgroup/user.slice"]
    for path, share in [(f"{ACCOUNT}/app.slice", APPS_SHARE)] + [(p, ABOVE_SHARE) for p in above]:
        assert abs(account.floor(path) - total * share) <= MIB, path
    for path, share in [
        (f"{ACCOUNT}/app.slice", APPS_SOFT_SHARE),
        (f"{ACCOUNT}/agents.slice", AGENTS_SHARE),
    ] + [(p, ABOVE_SOFT_SHARE) for p in above]:
        assert abs(account.soft_floor(path) - total * share) <= MIB, path
    assert account.floor(f"{ACCOUNT}/agents.slice") == AGENTS_FLOOR
    assert account.floor(f"{ACCOUNT}/session.slice") == SESSION_FLOOR
    assert account.soft_floor(f"{ACCOUNT}/session.slice") == SESSION_FLOOR
    for kept in ("app", "session", "agents"):
        writeback = account.read(f"{ACCOUNT}/{kept}.slice/memory.zswap.writeback")
        assert writeback == "0", f"{kept}.slice writes what it swaps to the disk: {writeback}"
    assert account.floor(JOBS) == 0
    system = "/sys/fs/cgroup/system.slice"
    assert account.soft_floor(f"{system}/systemd-journald.service") == JOURNAL_FLOOR
    running = account.machine.succeed(
        f"find {system} -mindepth 2 -maxdepth 2 -name memory.low -exec cat {{}} + "
        "| awk '{ n += $1 } END { print n + 0 }'"
    )
    assert account.soft_floor(system) >= int(running) >= JOURNAL_FLOOR, running


def test_work_in_jobs_is_slowed_never_ended_past_a_ceiling_that_follows_room(
    jobs: Account,
) -> None:
    """Work in jobs is slowed past 19% of memory, never ended, and the ceiling follows room.

    The ceiling rises while jobs fills it and nothing else waits, and goes back at a stop. When
    it rises and falls is jobs-sorter's own tests' (src/ceiling.rs), and that it asks the
    account's manager is theirs too (its call's argv). This proves the sorter's ceiling reaches
    the slice's memory.high, and that its unit puts back the declared one as it stops,
    since a ceiling it lifted would otherwise stay up with nothing to bring it down. It is one
    subtest with the declared ceiling's, since both are about the one ceiling.
    """
    machine = jobs.machine
    coreutils = jobs.sleep.rsplit("/", 1)[0]
    declared = int(jobs.read(f"{JOBS}/memory.high"))
    assert abs(declared - jobs.memory() * JOBS_HIGH) <= MIB, declared
    assert jobs.read(f"{JOBS}/memory.max") == "max"
    # A file as large as the ceiling, read from inside jobs, fills it with page cache, which
    # still counts as available, so memory isn't short while it does.
    machine.succeed(
        f"head -c {declared} /dev/urandom > /var/tmp/filler && sync"
        " && echo 1 > /proc/sys/vm/drop_caches"
    )
    # Whatever fails from here, the filler goes and the sorter runs again, so the subtests
    # after this one start from a jobs holding nothing of it.
    try:
        jobs.write_into_jobs(
            "fills",
            f"{JOBS}/jobs.service",
            f"{{ {coreutils}/cat /var/tmp/filler > /dev/null; {jobs.sleep} 1009; }}",
        )
        machine.wait_until_succeeds(
            f"test $(cat {JOBS}/memory.high) -gt {declared}", timeout=RISING
        )
        # The sorter says so once busctl has answered, after memory.high has moved, so its
        # line is waited for rather than read once.
        machine.wait_until_succeeds(
            "journalctl -o cat _SYSTEMD_USER_UNIT=jobs-sorter.service"
            " | grep -q 'memory ceiling to .*nothing it spares waiting on memory'",
            timeout=RISING,
        )
        # Still lifted as the sorter stops, so only its unit can have put it back.
        machine.succeed(
            f"test $(cat {JOBS}/memory.high) -gt {declared}"
            " && systemctl -M alice@ --user stop jobs-sorter.service"
        )
        put_back = int(jobs.read(f"{JOBS}/memory.high"))
        assert abs(put_back - declared) <= MIB, (put_back, declared)
    finally:
        # The bracket keeps the pattern from matching this shell's own command line, while it
        # still matches the filling shell and a cat not yet done; the file goes in a command
        # of its own, since naming it here would match this shell too.
        machine.succeed(
            f"pkill -xf '{jobs.sleep} 1009' || true; pkill -f '/var/tmp/fille[r]' || true"
        )
        machine.succeed("rm -f /var/tmp/filler")
        # A restart, not a start, since a failure before the stop leaves the sorter running
        # with the ceiling lifted, and only its stop puts the declared one back.
        machine.succeed("systemctl -M alice@ --user restart jobs-sorter.service")


def test_timed_work_is_inside_idle_jobs(jobs: Account) -> None:
    """Timed work is inside idle jobs, far above its holder."""
    assert jobs.read(f"{JOBS}/cpu.idle") == "1"
    assert jobs.read(f"{TIMED}/cpu.weight") == "10000"
    assert jobs.read(f"{JOBS}/jobs-awaited.slice/cpu.weight") == "1000"
    assert jobs.read(f"{JOBS}/jobs.service/cpu.weight") == "100"


def test_work_in_jobs_moves_itself_in(jobs: Account) -> None:
    """Work in jobs moves itself in, as pi's waiting shell does."""
    jobs.machine.succeed(
        "systemd-run -M alice@ --user --slice=jobs.slice --unit=mover"
        f" --expand-environment=no -p KillMode=process {jobs.bash} -c"
        f" 'echo $$ > {TIMED}/timed.service/cgroup.procs;"
        " cat /proc/self/cgroup > /tmp/moved; exec sleep infinity'"
    )
    jobs.machine.wait_until_succeeds("grep -q timed.service /tmp/moved", timeout=APPEARING)


def test_an_agents_run_naming_no_slice_from_jobs_goes_in_work(jobs: Account) -> None:
    """A unit an agent's shell in jobs starts with systemd-run, naming no slice, goes in work."""
    jobs.machine.succeed(
        "systemd-run -M alice@ --user --slice=jobs.slice --unit=asker"
        f" --expand-environment=no -p KillMode=process {jobs.bash} -c"
        f" 'echo $$ > {JOBS}/jobs.service/cgroup.procs; cat /proc/self/cgroup > /tmp/asked;"
        f" systemd-run --user --unit=bare {jobs.sleep} 1015; exec {jobs.sleep} infinity'"
    )
    jobs.wait_until_in(1015, "jobs.slice/jobs-work.slice/bare.service$")
    # The sorter moves a shell only once it has run a second, and had it been moved, the unit
    # would have inherited a work slice and proved nothing here. The shell's place is read just
    # before the call rather than after, so a move while systemd-run runs, slow on a loaded
    # builder, can't fail a sound run; a move in the moment between goes unseen.
    asked = jobs.machine.succeed("cat /tmp/asked").strip()
    assert asked.endswith("/jobs.slice/jobs.service"), f"the shell asked from {asked}"


def test_a_terminals_busy_work_goes_where_its_terminals_owner_works(jobs: Account) -> None:
    """An agent's terminal's busy work goes in with pi's, and only Joel's goes in his slot."""
    # A stand-in kitty window in each slice runs a shell that starts a spinning group of its
    # own, with a sleep in it, as a build a terminal runs does. Polkit asks Joel for what runs
    # in his slot, so an agent's must never land there.
    real = "/run/current-system/systemd/bin/systemd-run"
    for number, (owner, seconds) in enumerate([("agents", 1031), ("app", 1032)], start=1):
        jobs.machine.succeed(
            f"systemd-run -M alice@ --user --slice=jobs.slice --unit=window-{number}"
            f" --expand-environment=no -p KillMode=process {jobs.bash} -c"
            f" '{real} --user --scope --unit=kitty-9-{number} --slice={owner}.slice"
            f' {jobs.bash} -c "setsid {jobs.bash} -c \\"{jobs.sleep} {seconds} &'
            ' while :; do :; done\\"; wait"\''
        )
    jobs.wait_until_in(1031, f"jobs.slice/{WORK_SCOPE}")
    jobs.wait_until_in(1032, "jobs-awaited.slice/")
    agents, joels = jobs.cgroup_of(1031), jobs.cgroup_of(1032)
    assert "jobs-work.slice/" in agents, f"an agent's terminal's work went elsewhere: {agents}"
    assert "jobs-awaited" not in agents, f"an agent's terminal's work is in Joel's slot: {agents}"
    for seconds in [1031, 1032]:
        jobs.machine.succeed(f"kill -- -$(ps -o pgid= -p {jobs.sleeping(seconds)} | tr -d ' ')")
    assert "jobs-awaited.slice/" in joels, f"Joel's terminal's work left his slot: {joels}"


def test_a_service_nothing_named_a_slice_for_is_said_of_and_left(jobs: Account) -> None:
    """A service systemd-run puts in app.slice unasked is said of, and stays there."""
    # An agent's shell in jobs asks through systemd's own systemd-run, as a call that skips
    # the one in front of it does. Who asked can't be seen, since systemd-run asks the user
    # manager over its private socket, so the sorter names what it runs and moves nothing.
    real = "/run/current-system/systemd/bin/systemd-run"
    jobs.machine.succeed(
        "systemd-run -M alice@ --user --slice=jobs.slice --unit=asking-unnamed"
        f" --expand-environment=no -p KillMode=process {jobs.bash} -c"
        f" 'echo $$ > {JOBS}/jobs.service/cgroup.procs;"
        f" {real} --user {jobs.sleep} 1008; exec {jobs.sleep} infinity'"
    )
    jobs.wait_until_in(1008, r"app.slice/run-[^/]*\.service$")
    jobs.machine.wait_until_succeeds(
        "journalctl _SYSTEMD_USER_UNIT=jobs-sorter.service -o cat | grep -q"
        f" 'Stray service run-.* in app.slice runs {jobs.sleep} 1008;'",
        timeout=30,
    )
    cgroup = jobs.cgroup_of(1008).strip()
    assert "/app.slice/run-" in cgroup, f"the service stays where systemd put it: {cgroup}"


def test_a_scope_from_jobs_goes_back_unless_it_sets_limits(jobs: Account) -> None:
    """A scope that work in jobs starts goes back, unless it sets limits."""
    # An agent's shell in jobs starts two scopes with no slice through systemd's own
    # systemd-run, as a call that skips the one in front of it does, so systemd puts them in
    # app.slice: one with a memory ceiling, then, once that one runs, one without, so the
    # sorter has looked at both by the time it moves the second.
    real = "/run/current-system/systemd/bin/systemd-run"
    jobs.machine.succeed(
        "systemd-run -M alice@ --user --slice=jobs.slice --unit=agent"
        f" --expand-environment=no -p KillMode=process {jobs.bash} -c"
        f" 'echo $$ > {JOBS}/jobs.service/cgroup.procs;"
        f" {real} --user --scope --unit=kept -p MemoryMax=1G {jobs.sleep} 1002 &"
        " until systemctl --user is-active --quiet kept.scope; do sleep 0.1; done;"
        f" {real} --user --scope --unit=stray {jobs.sleep} 1001 & wait'"
    )
    # The shell itself was given a scope of its own in jobs by then, and the stray goes back
    # to it.
    jobs.wait_until_in(1001, WORK_SCOPE)
    assert "app.slice/kept.scope" in jobs.cgroup_of(1002)


def test_each_piece_of_work_gets_a_scope_of_its_own(jobs: Account) -> None:
    """Each piece of work written into jobs gets a scope of its own."""
    # Two commands written into jobs.service as pi writes its shells, one starting a child
    # once its own scope is there.
    for seconds in [1003, 1004]:
        jobs.write_into_jobs(f"piece-{seconds}", f"{JOBS}/jobs.service", f"{jobs.sleep} {seconds}")
    for seconds in [1003, 1004]:
        jobs.wait_until_in(seconds, f"jobs.slice/{WORK_SCOPE}")
    first, second = jobs.cgroup_of(1003), jobs.cgroup_of(1004)
    assert first != second
    # Together they weigh as jobs.service did, below a terminal's work.
    assert jobs.read(f"{WORK}/cpu.weight") == "100"
    # oomd reads each one's swap, as it does any leaf's.
    scope = first.removeprefix("0::").removeprefix("/user.slice/user-1000.slice/user@1000.service")
    jobs.machine.succeed(f"test -e {ACCOUNT}{scope}/memory.swap.current")
    # A scope that fails, as one does when its command exits before it's moved, is unloaded
    # rather than left in the failed list.
    unit = scope.rsplit("/", 1)[-1]
    collect = jobs.machine.succeed(f"systemctl -M alice@ --user show -P CollectMode {unit}")
    assert collect.strip() == "inactive-or-failed"
    # Its stop hangs a shell up, and kills what ignores that in 5 s, well inside the minute
    # a reboot waits.
    stop = jobs.machine.succeed(
        f"systemctl -M alice@ --user show --value -p SendSIGHUP -p TimeoutStopUSec {unit}"
    )
    assert sorted(stop.split()) == ["5s", "yes"], stop
    # The holder stays, so the next write still lands.
    holder = jobs.machine.succeed("systemctl -M alice@ --user show -P MainPID jobs.service")
    assert holder.strip() in jobs.read(f"{JOBS}/jobs.service/cgroup.procs").split()


def test_work_for_a_quest_goes_in_its_slice(jobs: Account) -> None:
    """An agent's work for a quest goes in its quest's slice, at its weight."""
    jobs.weigh_quests({"QEST-20261024-DRIVEN": 400, "QEST-20261024-BENCHD": 50})
    into = f"{JOBS}/jobs.service"
    jobs.write_into_jobs("quest-1011", into, f"{jobs.sleep} 1011", "QEST-20261024-DRIVEN")
    jobs.write_into_jobs("quest-1012", into, f"{jobs.sleep} 1012")
    jobs.write_into_jobs("quest-1013", into, f"{jobs.sleep} 1013", "QEST-20260101-UNLIST")
    jobs.wait_until_in(1011, "jobs-work.slice/jobs-work-qest20261024driven.slice/work-.*\\.scope$")
    driven = f"{WORK}/jobs-work-qest20261024driven.slice"
    jobs.machine.wait_until_succeeds(f"grep -qx 400 {driven}/cpu.weight", timeout=APPEARING)
    assert jobs.read(f"{driven}/io.weight") == "default 400"
    # Work naming no quest, or one pi's sessions don't list, stays as it was.
    for seconds in [1012, 1013]:
        jobs.wait_until_in(seconds, WORK_SCOPE)
    # The quests' weights rank only agents' work: jobs-work.slice keeps its own.
    assert jobs.read(f"{WORK}/cpu.weight") == "100"


def test_a_quests_slice_follows_its_weight(jobs: Account) -> None:
    """A quest's slice follows its weight when pi's sessions change it."""
    followed = "jobs-work-qest20261024follow.slice"
    jobs.weigh_quests({"QEST-20261024-FOLLOW": 400})
    jobs.write_into_jobs(
        "quest-1014", f"{JOBS}/jobs.service", f"{jobs.sleep} 1014", "QEST-20261024-FOLLOW"
    )
    jobs.machine.wait_until_succeeds(
        f"grep -qx 400 {WORK}/{followed}/cpu.weight", timeout=APPEARING
    )
    jobs.weigh_quests({"QEST-20261024-FOLLOW": 50})
    jobs.machine.wait_until_succeeds(f"grep -qx 50 {WORK}/{followed}/cpu.weight", timeout=APPEARING)
    jobs.machine.succeed(f"systemctl -M alice@ --user stop {followed}")


def test_quests_share_the_cpu_by_weight(jobs: Account) -> None:
    """Quests share the CPU by weight, and one alone takes all of it."""

    def used(quest_slice: str) -> int:
        """Give the CPU, in microseconds, a quest's slice has used."""
        stat = jobs.read(f"{WORK}/{quest_slice}/cpu.stat")
        return int(
            next(line.split()[1] for line in stat.splitlines() if line.startswith("usage_usec"))
        )

    def first_cpu() -> tuple[int, int, int]:
        """Give the first CPU's time running, idle and in the kernel, in microseconds."""
        ticks = [int(field) for field in jobs.read("/proc/stat").split("\ncpu0 ")[1].split()[:7]]
        tick = 1_000_000 // int(jobs.machine.succeed("getconf CLK_TCK"))
        idle = (ticks[3] + ticks[4]) * tick
        kernel = (ticks[2] + ticks[5] + ticks[6]) * tick
        return sum(ticks) * tick - idle, idle, kernel

    def spin(unit: str, quest: str) -> None:
        """Keep the first CPU busy for a quest, as a build would."""
        jobs.write_into_jobs(
            unit,
            f"{JOBS}/jobs.service",
            f'exec {jobs.taskset} -c 0 {jobs.bash} -c "while :; do :; done"',
            quest,
        )

    jobs.weigh_quests({"QEST-20261024-HEAVY0": 400, "QEST-20261024-LIGHT0": 100})
    heavy, light = "jobs-work-qest20261024heavy0.slice", "jobs-work-qest20261024light0.slice"
    spin("spin-light", "QEST-20261024-LIGHT0")
    jobs.machine.wait_until_succeeds(f"grep -qx 100 {WORK}/{light}/cpu.weight", timeout=APPEARING)
    # Alone, the light quest has the whole CPU, nobody else wanting it.
    before, (ran_before, idled_before, kernel_before) = used(light), first_cpu()
    jobs.machine.succeed("sleep 3")
    (ran_after, idled_after, kernel_after) = first_cpu()
    took = used(light) - before
    ran, idled = ran_after - ran_before, idled_after - idled_before
    kernel = kernel_after - kernel_before
    assert idled < (ran + idled) * IDLE_SHARE, f"idle {idled} us of {ran + idled}"
    assert took > ran * ALONE_SHARE, f"took {took} us of {ran}, the kernel {kernel}"
    spin("spin-heavy", "QEST-20261024-HEAVY0")
    jobs.machine.wait_until_succeeds(f"grep -qx 400 {WORK}/{heavy}/cpu.weight", timeout=APPEARING)
    jobs.machine.succeed("sleep 1")
    was = used(heavy), used(light)
    jobs.machine.succeed("sleep 5")
    ratio = (used(heavy) - was[0]) / max(used(light) - was[1], 1)
    # Four to one by weight, within what a virtual CPU's scheduling allows.
    assert LEAST_RATIO < ratio < MOST_RATIO, f"heavy against light: {ratio:.2f}"
    jobs.machine.succeed(f"systemctl -M alice@ --user stop {heavy} {light}")


def test_work_goes_in_the_tier_of_its_nearest_ranked_quest(ranked: Account) -> None:
    """A quest's work goes in its tier, its nearest ranked ancestor's, or else unranked.

    When memory runs out, the kernel ends the last tier's work first.
    """
    ranked.weigh_quests(
        {"QEST-20261024-FIRST0": 100, "QEST-20261024-CHILD0": 100, "QEST-20261024-THIRD0": 100}
    )
    parent_quests(ranked, {"QEST-20261024-CHILD0": "QEST-20261024-FIRST0"})
    into = f"{JOBS}/jobs.service"
    for seconds, quest in [
        (1101, "QEST-20261024-FIRST0"),
        (1102, "QEST-20261024-CHILD0"),
        (1103, "QEST-20261024-THIRD0"),
        (1104, "QEST-20260101-UNLIST"),
        (1105, None),
    ]:
        ranked.write_into_jobs(f"tier-{seconds}", into, f"{ranked.sleep} {seconds}", quest)
    first = "jobs-work.slice/jobs-work-first.slice"
    ranked.wait_until_in(1101, f"{first}/jobs-work-first-qest20261024first0.slice/work-")
    ranked.wait_until_in(1102, f"{first}/jobs-work-first-qest20261024child0.slice/work-")
    third = "jobs-work.slice/jobs-work-third.slice/jobs-work-third-qest20261024third0.slice"
    ranked.wait_until_in(1103, f"{third}/work-")
    # Work for a quest pi's sessions don't list, or for none, waits behind every tier.
    for seconds in [1104, 1105]:
        ranked.wait_until_in(seconds, "jobs-work.slice/jobs-work-unranked.slice/work-.*\\.scope$")
    for tier, weight in [("first", 640), ("third", 160), ("unranked", 80)]:
        assert ranked.read(f"{WORK}/jobs-work-{tier}.slice/cpu.weight") == str(weight), tier
    # A tier with no work has no cgroup yet, so its weight is systemd's to say.
    second = ranked.machine.succeed(
        "systemctl -M alice@ --user show -P CPUWeight jobs-work-second.slice"
    ).strip()
    assert second == "320", f"the second tier weighs {second}"
    # Ten lower for each of the three tiers a piece of work sits above the unranked one.
    for seconds, adjustment in [(1101, 970), (1102, 970), (1103, 990), (1104, 1000), (1105, 1000)]:
        ranked.machine.wait_until_succeeds(
            f"grep -qx {adjustment} /proc/{ranked.sleeping(seconds)}/oom_score_adj",
            timeout=APPEARING,
        )


def test_a_quest_moving_tier_is_said_and_its_next_work_follows(ranked: Account) -> None:
    """A quest whose parent changes tier is said to move, and its next work goes there."""
    ranked.weigh_quests({"QEST-20261024-MOVER0": 100})
    parent_quests(ranked, {"QEST-20261024-MOVER0": "QEST-20261024-FIRST0"})
    into = f"{JOBS}/jobs.service"
    ranked.write_into_jobs("tier-1106", into, f"{ranked.sleep} 1106", "QEST-20261024-MOVER0")
    ranked.wait_until_in(1106, "jobs-work-first.slice/jobs-work-first-qest20261024mover0.slice/")
    parent_quests(ranked, {"QEST-20261024-MOVER0": "QEST-20261024-THIRD0"})
    ranked.machine.wait_until_succeeds(
        "journalctl _SYSTEMD_USER_UNIT=jobs-sorter.service -o cat | grep -qx"
        " 'QEST-20261024-MOVER0 moved from the first tier to third.'",
        timeout=APPEARING,
    )
    ranked.write_into_jobs("tier-1107", into, f"{ranked.sleep} 1107", "QEST-20261024-MOVER0")
    ranked.wait_until_in(1107, "jobs-work-third.slice/jobs-work-third-qest20261024mover0.slice/")


def test_the_first_tier_runs_four_times_the_third(ranked: Account) -> None:
    """While both want the CPU, the first tier's work runs four times as much as the third's."""
    ranked.weigh_quests({"QEST-20261024-FIRST1": 100, "QEST-20261024-THIRD1": 100})
    parent_quests(
        ranked,
        {
            "QEST-20261024-FIRST1": "QEST-20261024-FIRST0",
            "QEST-20261024-THIRD1": "QEST-20261024-THIRD0",
        },
    )
    for unit, quest in [
        ("spin-first", "QEST-20261024-FIRST1"),
        ("spin-third", "QEST-20261024-THIRD1"),
    ]:
        ranked.write_into_jobs(
            unit,
            f"{JOBS}/jobs.service",
            f'exec {ranked.taskset} -c 0 {ranked.bash} -c "while :; do :; done"',
            quest,
        )
    first = f"{WORK}/jobs-work-first.slice/jobs-work-first-qest20261024first1.slice"
    third = f"{WORK}/jobs-work-third.slice/jobs-work-third-qest20261024third1.slice"
    for path in [first, third]:
        ranked.machine.wait_until_succeeds(f"test -d {path}", timeout=APPEARING)
    ranked.machine.succeed("sleep 1")
    was = used(ranked, first), used(ranked, third)
    ranked.machine.succeed("sleep 5")
    ratio = (used(ranked, first) - was[0]) / max(used(ranked, third) - was[1], 1)
    # 640 against 160 by the tiers' weights, within what a virtual CPU's scheduling allows.
    assert LEAST_RATIO < ratio < MOST_RATIO, f"first against third: {ratio:.2f}"
    ranked.machine.succeed("systemctl -M alice@ --user stop spin-first spin-third")


def test_agents_lose_real_time_and_joel_keeps_it(jobs: Account) -> None:
    """Work from agents loses real time, and Joel's own work keeps it."""

    def real_time(seconds: int, cgroup: str) -> None:
        """Write a shell into the cgroup to sleep in SCHED_RR once it has a scope of its own."""
        jobs.machine.succeed(
            f"systemd-run -M alice@ --user --slice=jobs.slice --unit=rt-{seconds}"
            f" --expand-environment=no -p KillMode=process {jobs.bash} -c"
            f" 'echo $$ > {cgroup}/cgroup.procs;"
            " until grep -q /work- /proc/$$/cgroup; do sleep 0.1; done;"
            f" exec {jobs.chrt} --rr 1 {jobs.sleep} {seconds}'"
        )

    def rt_limit(seconds: int) -> list[str]:
        """Give the real-time priority limit of the sleep that waits the given seconds."""
        limits = jobs.machine.succeed(
            f"grep 'Max realtime priority' /proc/{jobs.sleeping(seconds)}/limits"
        )
        return limits.split()[3:5]

    # Joel's first: once an agent's has lost it, the sorter has looked at Joel's in the same
    # pass, while it ran in real time.
    real_time(1006, f"{JOBS}/jobs-awaited.slice/awaited.service")
    jobs.machine.wait_until_succeeds(
        f"{jobs.chrt} -p {jobs.sleeping(1006)} | grep -q SCHED_RR", timeout=APPEARING
    )
    real_time(1005, f"{JOBS}/jobs.service")
    jobs.machine.wait_until_succeeds(
        f"{jobs.chrt} -p {jobs.sleeping(1005)} | grep -q SCHED_OTHER", timeout=APPEARING
    )
    # Nor can it, or what it starts, take real time back.
    assert rt_limit(1005) == ["0", "0"]
    assert "SCHED_RR" in jobs.machine.succeed(f"{jobs.chrt} -p {jobs.sleeping(1006)}")
    assert rt_limit(1006) == ["10", "10"]


def test_heavy_starts_at_once_come_in_as_there_is_room_and_the_foreground_wakes_on_time(
    jobs: Account,
) -> None:
    """Heavy starts at once come in as memory has room for them, beside a foreground on time."""
    machine = jobs.machine
    coreutils = jobs.sleep.rsplit("/", 1)[0]
    # Each grows a little less than the door counts it to, a sixteenth of memory, so those it
    # lets in fit; all of them together would take more than the machine has.
    grows = jobs.memory() // 16 - 4 * MIB
    stolen_before, ticks_before = jobs.stolen()
    machine.succeed(
        f"systemd-run -M alice@ --user --slice=app.slice --unit=foreground {jobs.bash}"
        f" {jobs.wakes} {jobs.sleep} {WAKES} /tmp/foreground-late"
    )
    # Each waits a moment before it grows, as an evaluation reads its flake first, and holds
    # what it grew to in awk, whose one record runs to the end of the zeros, which have no x.
    # Not tail: coreutils is one program here, which goes by the name it's run as.
    for n in range(STARTS):
        jobs.write_into_jobs(
            f"grows-{n}",
            f"{JOBS}/jobs.service",
            f"{{ {jobs.sleep} 3; {coreutils}/head -c {grows} /dev/zero; {jobs.sleep} 1007; }}"
            f' | exec -a nix-build {jobs.awk} -v RS=x "BEGIN {{ getline held }}"',
        )
    machine.wait_until_succeeds(
        "test -s /tmp/foreground-late", timeout=dt.timedelta(seconds=WAKES / 10) + APPEARING
    )
    late = int(machine.succeed("cat /tmp/foreground-late"))
    stolen_after, ticks_after = jobs.stolen()
    taken = (stolen_after - stolen_before) / max(1, ticks_after - ticks_before)
    resident = machine.succeed(
        f"for p in $(pgrep -f '{BUILDS}'); do awk '/VmRSS/ {{print $2 * 1024}}' /proc/$p/status;"
        " done"
    ).split()
    grown = sum(int(size) >= grows // 2 for size in resident)
    frozen = int(
        machine.succeed(
            f"find {WORK} -path '*work-*' -name cgroup.events -exec cat {{}} +"
            " | awk '/^frozen 1/ { n++ } END { print n + 0 }'"
        )
    )
    # None ended (their units say, as a shell awaiting its scope hasn't built), some wait frozen.
    machine.succeed(f"systemctl -M alice@ --user is-active --quiet grows-{{0..{STARTS - 1}}}")
    assert 0 < grown < STARTS, (grown, resident)
    assert 0 < frozen <= STARTS - grown, (frozen, grown)
    # The wrong behaviour, every start let in at once, is told apart by what grew and what
    # waits frozen, above, rather than by time, so the bound stretches with the host's pace:
    # its load, or what it took from the machine while the foreground woke, whichever says
    # slower, up to the most a pace allows.
    pace = max(
        vm_helpers.pace(vm_helpers.busyness()),
        1 / max(1 - taken, 1 / vm_helpers.MOST_PACE),
    )
    assert late < LATEST_WAKE * pace, (
        f"the foreground woke {late} us late, past {LATEST_WAKE} us at a pace of {pace:.1f},"
        f" the host having taken {taken:.0%} of its processors' time"
    )
    machine.succeed(
        f"for p in $(pgrep -f '{BUILDS}'); do"
        " echo 1 > /sys/fs/cgroup$(sed -n 's/^0:://p' /proc/$p/cgroup)/cgroup.kill; done"
    )
    machine.wait_until_fails(f"pgrep -f '{BUILDS}'", timeout=APPEARING)


def test_on_the_disk_slices_weigh_as_on_the_cpu(jobs: Account) -> None:
    """On the disk, slices weigh as they do on the CPU."""
    for path, weight in [
        (f"{ACCOUNT}/session.slice", 1000),
        (f"{ACCOUNT}/app.slice", 1000),
        (JOBS, 1),
        (TIMED, 10000),
        (f"{JOBS}/jobs-awaited.slice", 1000),
        (f"{ACCOUNT}/background.slice", 1),
        ("/sys/fs/cgroup/user.slice", 1000),
        ("/sys/fs/cgroup/system.slice", 100),
    ]:
        assert jobs.read(f"{path}/io.weight") == f"default {weight}", path
