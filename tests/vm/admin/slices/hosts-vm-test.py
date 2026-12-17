"""Where a pi host's busy command goes, in a virtual machine.

hosts.nix, beside this, runs this through pytest inside the driver (tests/lib/vm_pytest.py). A
stand-in host's unit in agents.slice starts a command that spins, and that command starts another
in a session of its own, as Nix starts ssh to a builder. The sorter moves the command whole to
jobs, where the kernel ends it first when memory runs out, while the host stays in its unit and a
stand-in session beside it, in agents.slice, keeps waking on time. Through a call, which the sorter
hears in the account's PipeWire, builds and jobs are each held to a quarter of the processors
and agents to the half hosts.nix gives them, a share of the machine's own, each held again when
something clears it mid-call, and let go once it ends, each to the quota a hand laid on it before
the call or through it. On battery, which the kernel's stand-in charger gives, agents' work in
jobs-work.slice is held to one processor and jobs.slice above it is left as it was, till the
charger is back. On a second
machine, whose second core is named its efficient one, agents' work and builds run on that core
alone, while Joel's own terminal work runs on either. The programs the units run are hosts.nix's,
given as the `values` fixture.
"""

from __future__ import annotations

import contextlib
import datetime as dt
import math
import shlex
from typing import TYPE_CHECKING, Any

import pytest

if TYPE_CHECKING:
    from test_driver.machine import BaseMachine

# How long a unit or a move may take to appear.
APPEARING = dt.timedelta(seconds=30)
# The scopes the sorter holds below jobs.slice for work an agent writes there.
WORK_SCOPE = "jobs.slice/jobs-work.slice/work-.*\\.scope$"
# The adjustment the sorter gives agents' work, so the kernel's OOM killer ends it first.
FIRST = 1000
# How many tenths of a second the stand-in session waits through, and how late it may wake,
# in microseconds, as slices-vm-test.py holds the foreground to.
WAKES = 150
LATEST_WAKE = 100_000
# The seconds the command's own child sleeps, which name it here.
CHILD = 1041
# Where the stand-in session writes how late it woke, in alice's own home.
LATE = "/home/alice/session-late"
# The slices a call brakes: jobs and agents in alice's account, builds in the system's.
JOBS = "/sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service/jobs.slice"
BUILDS = "/sys/fs/cgroup/build.slice"
AGENTS = "/sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service/agents.slice"
# The period systemd writes in cpu.max beside a quota, or beside none, in microseconds.
PERIOD = 100_000
# How long the call program's stream may take to start running, as calls-vm-test.py gives it.
RECORDS_WITHIN = dt.timedelta(seconds=30)
# How long the sorter may take to brake once the stream runs, which is a call after two seconds,
# or to let go once it stops, five seconds after.
BRAKING = dt.timedelta(seconds=30)
# How long PipeWire runs with nothing recording before that's taken as no call: past the two
# seconds a recording takes to count as one.
NO_CALL_FOR = 5
# The call program: PulseAudio's recorder, copied under a call program's name, which PipeWire's
# PulseAudio server names its stream for.
CALLER = "/home/alice/zoom"
# The call program's stream, running, as jq finds it in pw-dump's graph.
RECORDING = (
    '.[] | select(.info.props["application.process.binary"] == "zoom" and .info.state == "running")'
)
# The slices' names, as the sorter says them.
BRAKED = ("jobs.slice", "build.slice", "agents.slice")
# What the sorter says once it finds a slice it braked let go mid-call and brakes it again.
BRAKED_AGAIN = "Found {} let go mid-call, and braked it again."
# What the sorter says once a call has ended and it has let go of each slice.
LET_GO = "Let go of builds, jobs and agents, no call on."
# What the sorter says of a slice it leaves at a quota another laid on it.
PUT_BACK = "Put {} back to the quota another laid on it"
# The slice agents' work runs in, under jobs, which the battery holds.
WORK = f"{JOBS}/jobs-work.slice"
# The kernel's stand-in charger, test_power's, which the test unplugs and plugs in again.
CHARGER = "/sys/module/test_power/parameters/ac_online"
# How long the sorter may take to hold agents' work once the charger goes, or to let it go once
# it's back: it reads the supplies twice a minute, and a set waits half a minute after the last.
HOLDING = dt.timedelta(seconds=90)
# The sorter's journal, read as root.
SORTER = "journalctl -b _SYSTEMD_USER_UNIT=jobs-sorter.service -o cat --no-pager"


def user(command: str) -> str:
    """Give the command as one run in alice's account's manager."""
    return f"systemctl -M alice@ --user {command}"


def read(machine: BaseMachine, path: str) -> str:
    """Give what the kernel's file holds, without the trailing newline."""
    return machine.succeed(f"cat {path}").strip()


@pytest.fixture(scope="module")
def up(machine: BaseMachine) -> BaseMachine:
    """Give the machine once alice's sorter runs."""
    machine.wait_for_unit("user@1000.service")
    machine.wait_until_succeeds(user("is-active jobs-sorter.service"), timeout=APPEARING)
    return machine


def test_a_hosts_busy_command_goes_to_jobs_whole_and_its_sessions_wake_on_time(
    up: BaseMachine, values: dict[str, Any]
) -> None:
    """A host's runaway goes to jobs with what it started, the host stays, its session wakes."""
    try:
        busy_host_goes_to_jobs(up, values)
    finally:
        # The command and its spinners, which a test failing partway leaves running. The bracket
        # keeps the pattern from matching the shell that runs pkill.
        up.execute(f"pkill -f 'bin/[s]leep {CHILD}'")


def busy_host_goes_to_jobs(up: BaseMachine, values: dict[str, Any]) -> None:
    """Run the host's runaway beside the session, and check where each went and how it woke."""
    bash, sleep, setsid = values["bash"], values["sleep"], values["setsid"]
    up.succeed(
        "systemd-run -M alice@ --user --slice=agents.slice --unit=mycelium-pi-test"
        f" {bash} {values['wakes']} {sleep} {WAKES} {LATE}"
    )
    up.succeed(
        "systemd-run -M alice@ --user --slice=agents.slice --unit=pi-host-test"
        f" --expand-environment=no {bash} -c"
        # A spinner on each of the machine's processors, so the session has none to spare.
        f" '{setsid} {bash} -c \"{setsid} {sleep} {CHILD} &"
        f" for _ in {{1..{values['processors']}}}; do while :; do :; done & done; wait\" & wait'"
    )
    child = f"$(pgrep -xf '{sleep} {CHILD}')"
    up.wait_until_succeeds(f"grep -q '{WORK_SCOPE}' /proc/{child}/cgroup", timeout=APPEARING)
    host = up.succeed(user("show -P MainPID pi-host-test.service")).strip()
    here = read(up, f"/proc/{host}/cgroup")
    assert here.endswith("agents.slice/pi-host-test.service"), f"the host left its unit: {here}"
    # The sorter ranks work for the OOM killer on a look of its own, after the move.
    up.wait_until_succeeds(f"grep -qx {FIRST} /proc/{child}/oom_score_adj", timeout=APPEARING)
    host_adj = int(read(up, f"/proc/{host}/oom_score_adj"))
    assert host_adj < FIRST, f"the host is as first for the OOM killer as its command: {host_adj}"
    up.wait_until_succeeds(f"test -s {LATE}", timeout=dt.timedelta(seconds=WAKES / 10) + APPEARING)
    late = int(read(up, LATE))
    up.succeed(f"kill -- -{child} $(ps -o pgid= -p $(ps -o ppid= -p {child}) | tr -d ' ')")
    # The host ends of itself once the command it waits on does.
    up.wait_until_fails(user("is-active pi-host-test.service"), timeout=APPEARING)
    up.succeed(f"rm {LATE}")
    assert late < LATEST_WAKE, f"the session beside the host woke {late} us late"


def said(machine: BaseMachine) -> str:
    """Give the sorter's journal, with each slice's cpu.max and the call's own journal."""
    return "\n".join(
        machine.execute(command)[1]
        for command in (
            f"head {JOBS}/cpu.max {BUILDS}/cpu.max {AGENTS}/cpu.max",
            SORTER,
            "journalctl -b _SYSTEMD_USER_UNIT=call.service -o cat --no-pager",
        )
    )


def held_to(machine: BaseMachine, cpu_max: dict[str, str], within: dt.timedelta = BRAKING) -> None:
    """Wait until each slice's cpu.max reads its own of cpu_max, saying what the sorter heard."""
    try:
        for folder, wanted in cpu_max.items():
            machine.wait_until_succeeds(f"grep -qx '{wanted}' {folder}/cpu.max", timeout=within)
    except Exception:
        print(said(machine))
        raise


def times_said(machine: BaseMachine, line: str) -> int:
    """Give how many times the sorter has said the line since the machine booted."""
    return int(machine.succeed(f"{SORTER} | grep -cF {shlex.quote(line)} || true").strip() or 0)


def says_again(machine: BaseMachine, line: str, before: int) -> None:
    """Wait until the sorter has said the line more times than before."""
    try:
        machine.wait_until_succeeds(
            f"[ $({SORTER} | grep -cF {shlex.quote(line)}) -gt {before} ]", timeout=BRAKING
        )
    except Exception:
        print(said(machine))
        raise


def sound_starts(machine: BaseMachine) -> None:
    """Start the account's PipeWire, saying what it said where it doesn't come up."""
    try:
        machine.succeed(user("start pipewire.service pipewire-pulse.service"))
        machine.wait_for_unit("wireplumber.service", "alice")
    except Exception:
        print(machine.execute("journalctl -b --user-unit=pipewire.service --no-pager")[1])
        raise


def call_begins(machine: BaseMachine, values: dict[str, Any]) -> None:
    """Start a call program recording, and wait until PipeWire's graph shows it running."""
    machine.succeed(f'install -o alice -m 755 "$(readlink -f {values["pacat"]})" {CALLER}')
    machine.succeed(
        "systemd-run -M alice@ --user --unit=call --collect"
        f" {CALLER} --record --device=silent-microphone /dev/null"
    )
    dump = f"XDG_RUNTIME_DIR=/run/user/1000 {values['pwDump']} --no-colors"
    try:
        machine.wait_until_succeeds(
            f"su - alice -c '{dump}' | {values['jq']} -e '{RECORDING}'", timeout=RECORDS_WITHIN
        )
    except Exception:
        print(said(machine))
        print(machine.execute("journalctl -b --user-unit=wireplumber.service --no-pager")[1])
        print(machine.execute(f"su - alice -c '{dump}'")[1])
        raise


def call_is_over(machine: BaseMachine, quiet: int) -> None:
    """End the call and the slices' work, clearing a hand's quotas once the sorter has let go."""
    machine.execute(user("stop call.service"))
    # The sorter lets go first, or its end would put back a quota cleared here before it.
    with contextlib.suppress(Exception):
        says_again(machine, LET_GO, quiet)
    machine.execute(user("set-property --runtime jobs.slice CPUQuota="))
    machine.execute(user("set-property --runtime agents.slice CPUQuota="))
    machine.execute("systemctl stop a-build.service")
    machine.execute(user("stop a-job.service"))
    machine.execute(user("stop agent.service"))


def test_a_call_keeps_builds_jobs_and_agents_braked_till_it_ends(
    up: BaseMachine, values: dict[str, Any]
) -> None:
    """Through a call builds and jobs hold a quarter, agents a half; its end puts back a hand's."""
    sleep = values["sleep"]
    sorter = up.succeed(user("show -P InvocationID jobs-sorter.service")).strip()
    quiet = times_said(up, LET_GO)
    try:
        # Work in each slice, so each is there to read, as builds' is while a build runs.
        up.succeed(f"systemd-run --slice=build.slice --unit=a-build {sleep} 1042")
        up.succeed(f"systemd-run -M alice@ --user --slice=jobs.slice --unit=a-job {sleep} 1043")
        up.succeed(f"systemd-run -M alice@ --user --slice=agents.slice --unit=agent {sleep} 1046")
        processors = int(up.succeed("nproc"))
        quarter = math.ceil(processors / 4) * PERIOD
        # The machine gives agents.slice a share of its own (hosts.nix), so the share is seen
        # to reach the slice: it reads another quota than the sorter's quarter.
        own = math.ceil(processors * values["agentsShare"] / 100) * PERIOD
        assert quarter < own < processors * PERIOD, (
            f"on {processors} processors the agents' share isn't between a quarter and all"
        )
        free = dict.fromkeys((JOBS, BUILDS, AGENTS), f"max {PERIOD}")
        braked = {
            JOBS: f"{quarter} {PERIOD}",
            BUILDS: f"{quarter} {PERIOD}",
            AGENTS: f"{own} {PERIOD}",
        }
        sound_starts(up)
        # PipeWire running with nothing recording is no call, however long it runs.
        up.sleep(NO_CALL_FOR)
        held_to(up, free)
        # A hand holds jobs to all but one processor before the call. On 8 December a call's
        # end wrote such a quota to none, so the end is read to put it back.
        assert quarter < (processors - 1) * PERIOD, f"{processors} processors are too few"
        up.succeed(user(f"set-property --runtime jobs.slice CPUQuota={(processors - 1) * 100}%"))
        stood = free | {JOBS: f"{(processors - 1) * PERIOD} {PERIOD}"}
        held_to(up, stood)
        call_begins(up, values)
        held_to(up, braked)
        # Something clears each brake mid-call, as a set-property naming no quota does.
        before = {name: times_said(up, BRAKED_AGAIN.format(name)) for name in BRAKED}
        up.succeed(user("set-property --runtime jobs.slice CPUQuota="))
        up.succeed("systemctl set-property --runtime build.slice CPUQuota=")
        up.succeed(user("set-property --runtime agents.slice CPUQuota="))
        for name, times in before.items():
            says_again(up, BRAKED_AGAIN.format(name), times)
        held_to(up, braked)
        # A hand holds the agents to one processor while the call is on, under the brake's own:
        # the hold of 8 December was laid so, and the call's end leaves it.
        up.succeed(user("set-property --runtime agents.slice CPUQuota=100%"))
        stood |= {AGENTS: f"{PERIOD} {PERIOD}"}
        put_back = {name: times_said(up, PUT_BACK.format(name)) for name in (BRAKED[0], BRAKED[2])}
        let_go = times_said(up, LET_GO)
        up.succeed(user("stop call.service"))
        says_again(up, LET_GO, let_go)
        held_to(up, stood)
        for name, times in put_back.items():
            says_again(up, PUT_BACK.format(name), times)
        # The sorter let go itself, the one that braked, not by ending and having its stop clear
        # each, nor a restarted one finding no call.
        still = up.succeed(user("show -P InvocationID jobs-sorter.service")).strip()
        assert still == sorter, f"the sorter was started again mid-test: {sorter} then {still}"
    finally:
        call_is_over(up, quiet)


def test_the_battery_holds_agents_work_to_one_processor_till_the_charger_is_back(
    up: BaseMachine, values: dict[str, Any]
) -> None:
    """On battery agents' work holds one processor and jobs above it none; the charger frees it."""
    sleep = values["sleep"]
    try:
        # Work in the slice, so it is there to read.
        placed = "--slice=jobs-work.slice --unit=an-agents-job"
        up.succeed(f"systemd-run -M alice@ --user {placed} {sleep} 1047")
        held_to(up, {WORK: f"max {PERIOD}"})
        sorter = up.succeed(user("show -P InvocationID jobs-sorter.service")).strip()
        others = {path: read(up, f"{path}/cpu.max") for path in (JOBS, AGENTS, BUILDS)}
        up.succeed(f"echo off > {CHARGER}")
        held_to(up, {WORK: f"{PERIOD} {PERIOD}"}, within=HOLDING)
        for path, stood in others.items():
            now = read(up, f"{path}/cpu.max")
            assert now == stood, f"{path}, not agents' work, went from {stood} to {now}"
        up.succeed(f"echo on > {CHARGER}")
        held_to(up, {WORK: f"max {PERIOD}"}, within=HOLDING)
        # The sorter that held let go itself, not by ending and having its stop clear the slice.
        still = up.succeed(user("show -P InvocationID jobs-sorter.service")).strip()
        assert still == sorter, f"the sorter was started again mid-test: {sorter} then {still}"
    finally:
        up.execute(f"echo on > {CHARGER}")
        up.execute(user("stop an-agents-job.service"))


# The cores the pinned machine names as its efficient ones, as hosts.nix gives them, and all of
# its cores.
EFFICIENT = "1"
EVERY = "0-1"
# Alice's manager's cgroup.
MANAGER = "/sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service"


def allowed(machine: BaseMachine, unit: str, user_unit: bool) -> str:
    """Give the cores the kernel lets the unit's process run on."""
    shown = user(f"show -P MainPID {unit}") if user_unit else f"systemctl show -P MainPID {unit}"
    pid = machine.succeed(shown).strip()
    return machine.succeed(f"awk '/^Cpus_allowed_list:/ {{print $2}}' /proc/{pid}/status").strip()


def test_agents_work_and_builds_run_on_the_efficient_cores_alone(
    machines: dict[str, BaseMachine], values: dict[str, Any]
) -> None:
    """Agents' work and builds run on the efficient cores alone, Joel's terminal work on any."""
    pinned = machines["pinned"]
    sleep = values["sleep"]
    pinned.wait_for_unit("user@1000.service")
    controllers = read(pinned, f"{MANAGER}/cgroup.controllers")
    assert "cpuset" in controllers.split(), f"alice's manager wasn't given cpuset: {controllers}"
    pinned.succeed(f"systemd-run --slice=build.slice --unit=a-build {sleep} 1044")
    for unit, slice_ in (("an-agents", "jobs-work.slice"), ("joels", "jobs-awaited.slice")):
        pinned.succeed(f"systemd-run -M alice@ --user --slice={slice_} --unit={unit} {sleep} 1045")
    pinned.wait_until_succeeds(user("is-active jobs.service"), timeout=APPEARING)
    found = {
        "a build": allowed(pinned, "a-build.service", user_unit=False),
        "pi's holder": allowed(pinned, "jobs.service", user_unit=True),
        "an agent's work": allowed(pinned, "an-agents.service", user_unit=True),
        "Joel's terminal work": allowed(pinned, "joels.service", user_unit=True),
    }
    want = {
        "a build": EFFICIENT,
        "pi's holder": EFFICIENT,
        "an agent's work": EFFICIENT,
        "Joel's terminal work": EVERY,
    }
    assert found == want, f"the work ran on cores {found}, not {want}"
