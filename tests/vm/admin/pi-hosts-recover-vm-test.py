"""A pi host's unit restarts a wedged host, and says so when it leaves one down.

pi-hosts-recover.nix, beside this, runs this through pytest inside the driver
(tests/lib/vm_pytest.py), on a machine whose account lingers with a realm's hosts as their module
renders them, their node a stand-in that says ready and pings the watchdog each second until a file
tells it to hang (deaf to the watchdog's abort or not), crash, refuse or run a command too big for
it. A host left down starts the
notice that says so, whose words the journal keeps too, which is what the tests read: the machine
shows no notices. It also starts the unit that says its pain into the harness's count, a stand-in
here that keeps the words it was given, as does the unit that follows alice's journal for the pains
her programs write there. The reading a swap of the harness is given once it is made is run
over both hosts too, as its guard runs it, and a host left down on a harness swapped in under it,
later than that reading, turns alice's install back by her own pi-packages. Each test starts the
background host afresh, its start limit cleared, so any test runs alone with `-k`. The tests need
no value from Nix.
"""

from __future__ import annotations

import datetime as dt
import json
import re
import shlex
from typing import TYPE_CHECKING

import pytest

if TYPE_CHECKING:
    from test_driver.machine import BaseMachine

UNIT = "pi-host-test-background.service"
# What says the host is down, on the unit's name without its suffix.
NOTICE = "pi-host-down@pi-host-test-background.service"
DOWN = "The test realm's background pi host is down."
# The exit a host refuses what it was given with, which isn't restarted.
REFUSED = 78
# A refusing host's starts: the test's first, before it was told to refuse, and the one refused.
REFUSING_STARTS = 2
# A restarted host's starts: the test's first, and the one the restart started.
RESTARTED_STARTS = 2
# The stand-in's folder, where each start writes its pid and the test leaves what it's told.
FOLDER = "/home/alice/stand-in"
STARTS = f"{FOLDER}/background.starts"
# The harness's program each start was given, in the order of its starts.
ENTRIES = f"{FOLDER}/background.entries"
# Where alice's harness is installed: its versions, and the current the hosts start from.
INSTALL = "/home/alice/.local/share/pi-packages/github.com/Jitsusama/agentic-harness.pi"
# Where the harness's install puts its scripts.
SCRIPTS = f"{INSTALL}/current/scripts"
# The host program the unit runs, which the harness's install puts there.
ENTRY = f"{SCRIPTS}/pi-host.mjs"
# The host program of a harness from before the .mjs, which the unit runs where the .mjs isn't.
FORMER_ENTRY = f"{SCRIPTS}/pi-host.ts"
# What says a failed unit's pain into the harness's count, on the unit's name without its suffix.
PAIN = "pi-unit-pain@pi-host-test-background.service"
# The harness's command a program says its own pain by, which the harness's install puts there.
COUNT = f"{SCRIPTS}/own-pain.ts"
# Where the stand-in for that command keeps the words each run gave it, outside the host's folder.
SAID = "/home/alice/said-of-units"
COUNT_STAND_IN = (
    f'require("node:fs").appendFileSync("{SAID}", process.argv.slice(2).join("|") + "\\n");\n'
)
# What the count is given of a host that exited failing and wasn't started again.
SAID_OF_HOST = "met|failed|pi-host-test-background|The unit failed: exit-code"
# A run of the moment that fails, as systemd-run makes one and collects it.
MOMENT = "a-moment-s-run"
# Succeeds once no unit that says a pain is running or waiting to.
SAYING_DONE = (
    "! systemctl --user list-jobs --no-legend | grep -q pi-unit-pain@"
    " && ! systemctl --user list-units --no-legend --state=activating 'pi-unit-pain@*' | grep -q ."
)
# What follows alice's journal for the pains her programs write there.
FOLLOWER = "pi-journal-pain.service"
# A line a program writes to the journal with a pain in it, and one with none.
PAINED = (
    "printf '%s\\n' 'MESSAGE=over 0AB12C its join failed after 61 s' SYSLOG_IDENTIFIER=portal"
    " OWN_PAIN=failed 'OWN_PAIN_WORDS=A join did not begin again' | logger --journald"
)
PAINLESS = (
    "printf '%s\\n' 'MESSAGE=over 0AB12C its join began again after 3 s' SYSLOG_IDENTIFIER=portal"
    " | logger --journald"
)
# What the count is given of the line with a pain in it.
SAID_OF_LINE = "met|failed|portal|A join did not begin again"
# The same line written from a unit named as a pi host's is, in the slice the hosts run in,
# which is passed over; and whether the journal placed one such line there, since a writer
# gone before the journal looks is given no place and is passed over for that instead.
FROM_A_SESSION = (
    "systemd-run --user --quiet --wait --collect --slice=agents.slice"
    " --unit=pi-host-said-by-a-session sh -c "
    + shlex.quote(
        "printf '%s\\n' MESSAGE=said SYSLOG_IDENTIFIER=portal OWN_PAIN=failed"
        " 'OWN_PAIN_WORDS=A session said so' | logger --journald; sleep 1"
    )
)
PLACED_IN_A_SESSION = (
    "journalctl --user --output=json 'OWN_PAIN_WORDS=A session said so'"
    " | grep -q 'agents.slice/pi-host-said-by-a-session'"
)
# What the follower says of a line it passed over for where it was written.
PASSED_OVER = "A pain of portal was written from one of the agents' own units"
# A program named as the node is, and a run of it in a unit named as a realm's node is,
# writing a plain line of the node's that the follower's table reads as a pain.
NODE_FOLDER = "/home/alice/a-node"
NODE = f"{NODE_FOLDER}/mycelium"
NODE_WRITES = "sleep 1; echo 'told 0AB12C of 2 lanes ended with no end asked'; sleep 1"
NODE_RUNS = (
    f"systemd-run --user --quiet --wait --collect --slice=agents.slice --unit=mycelium-test {NODE}"
)
SAID_OF_NODE = "met|failed|mycelium|Lanes ended with no end asked"
# A line with a pain in it written while the follower is down.
PAINED_WHILE_DOWN = PAINED.replace("A join did not begin again", "A window failed")
SAID_WHILE_DOWN = "met|failed|portal|A window failed"
# What the follower itself told the journal.
FOLLOWER_SAID = f"journalctl --user --no-pager _SYSTEMD_USER_UNIT={FOLLOWER}"
# Where the follower keeps the cursor of the last line it handled.
CURSOR = "/home/alice/.local/state/pi/journal-pain/cursor"
# The realm's other host, which no test but a swap's reading starts.
ATTENDED = "pi-host-test-attended.service"
# Both hosts of the realm, as a swap's reading is given them.
HOSTS = f"{ATTENDED} {UNIT}"
# The reading of a swap of the harness over those hosts, for thirty seconds: the word after it
# says which reading, the one before the swap or the one after.
READING = f"/etc/harness-swap-reading /run/current-system/sw/bin/systemctl 30 {HOSTS}"
# Where a test keeps what the reading before said, which the reading after is given.
READ_BEFORE = "/home/alice/read-before-the-swap"
# Two versions of the harness, named as pi-packages names one, for a whole commit: the one the
# host last came back on, and the one swapped in under it, on which it falls.
STOOD = "a" * 40
TAKEN = "b" * 40
# The install made one a host can be swapped under: each version a copy of what current held,
# with the walk that says what a host loads of it and a host program of its own bytes, so the
# two differ in the hosts' code; the one swapped in told to fall; and current a link to the
# other, with what it held kept aside.
LAID = (
    f"cd {INSTALL} && mkdir versions && for version in {STOOD} {TAKEN}; do"
    " cp -r current versions/$version"
    " && cp /etc/harness-host-reach.ts versions/$version/scripts/host-reach.ts"
    ' && echo "// $version" > versions/$version/scripts/pi-host.mjs || exit; done'
    f" && touch versions/{TAKEN}/falls && mv current aside && ln -s versions/{STOOD} current"
)
# The install put back as every other test finds it, with nothing kept of a swap.
UNLAID = (
    f"cd {INSTALL} && rm -rf current versions retired turned-back moves.jsonl && mv aside current"
)
# Where the background host says, once it is ready, which version it came back on.
CAME_BACK = "/run/user/1000/pi-host/test-background.came-back"
# How many starts the unit is given in ten minutes before it's left down.
START_LIMIT = 3
# How long a start, a watchdog's kill and the five seconds before the next start may take.
COMING_BACK = dt.timedelta(seconds=60)
# How long a host left down is watched for a start it shouldn't get: past two restart delays.
STAYING_DOWN = dt.timedelta(seconds=15)
# What the unit is held to while a command of its takes a gigabyte, so the kernel kills it.
MEMORY_HELD = "64M"
# What the kernel's kill of a command leaves as its exit: 128 and SIGKILL.
KILLED = 137


def as_alice(command: str) -> str:
    """Give a command that runs as alice, reaching her user manager."""
    return "su - alice -c " + shlex.quote(f"export XDG_RUNTIME_DIR=/run/user/1000; {command}")


class Host:
    """The background host of alice's realm, as her user manager runs it."""

    def __init__(self, machine: BaseMachine) -> None:
        """Act on the background host on that machine."""
        self.machine = machine

    def run(self, command: str) -> str:
        """Run a command as alice and give what it printed."""
        return self.machine.succeed(as_alice(command))

    def show(self, field: str) -> str:
        """Give one of the unit's properties, as systemd says it."""
        return self.run(f"systemctl --user show -p {field} --value {UNIT}").strip()

    def starts(self) -> list[str]:
        """Give the pid of each start the stand-in made, oldest first."""
        return self.run(f"cat {STARTS} 2>/dev/null || true").split()

    def until(self, command: str) -> None:
        """Wait until a command run as alice succeeds."""
        self.machine.wait_until_succeeds(as_alice(command), timeout=COMING_BACK)

    def said(self, unit: str = UNIT) -> str:
        """Give what alice's manager, and what it ran, told the journal about a unit."""
        # --user-unit matches the caller's own uid, which is root's here. The
        # manager's lines about a unit carry USER_UNIT, and the unit's own
        # output _SYSTEMD_USER_UNIT, so either matches.
        return self.machine.succeed(
            f"journalctl --no-pager _UID=1000 USER_UNIT={unit}"
            f" + _UID=1000 _SYSTEMD_USER_UNIT={unit}",
        )

    def heard(self, unit: str, words: str) -> None:
        """Wait until a unit of alice's has told the journal these words."""
        self.machine.wait_until_succeeds(
            f"journalctl --no-pager _UID=1000 _SYSTEMD_USER_UNIT={unit}"
            f" | grep -qF {shlex.quote(words)}",
            timeout=COMING_BACK,
        )

    def told(self, words: str) -> str:
        """Wait until the notice that the host is down says these words, and give all it said."""
        self.heard(NOTICE, words)
        return self.said(NOTICE)

    def afresh(self) -> None:
        """Start the host with nothing told, its starts and its start limit cleared."""
        self.afresh_unstarted()
        self.until(f"systemctl --user is-active {UNIT}")

    def afresh_unstarted(self) -> None:
        """Ask the host to start with nothing told, as afresh does, without waiting for it."""
        self.run(f"systemctl --user stop {UNIT}; systemctl --user reset-failed {UNIT} || true")
        self.run(f"rm -rf {FOLDER}; mkdir -p {FOLDER}")
        self.run(f"systemctl --user start {UNIT}")


@pytest.fixture(scope="module")
def booted(machine: BaseMachine) -> Host:
    """Boot the machine with alice's manager running and the harness's host program there."""
    machine.wait_for_unit("multi-user.target")
    machine.wait_for_unit("user@1000.service")
    host = Host(machine)
    host.run(f"mkdir -p {shlex.quote(SCRIPTS)} && touch {shlex.quote(ENTRY)}")
    host.run(f"printf %s {shlex.quote(COUNT_STAND_IN)} > {shlex.quote(COUNT)}")
    return host


@pytest.fixture
def host(booted: Host) -> Host:
    """Start the background host afresh for this test."""
    booted.afresh()
    return booted


def test_a_host_runs_the_harness_s_mjs_or_a_former_harness_s_ts_as_node_itself(host: Host) -> None:
    """The unit runs the harness's .mjs, else the .ts of a harness from before it, else nothing.

    A harness rolled back past the .mjs still starts. The shell that chooses execs, so the pid
    systemd watches is node's own, whose command line mycelium and health read.
    """
    assert host.run(f"cat {ENTRIES}").split() == [ENTRY]
    assert host.show("MainPID") == host.starts()[-1]
    host.run(f"rm {shlex.quote(ENTRY)} && touch {shlex.quote(FORMER_ENTRY)}")
    try:
        host.afresh()
        assert host.run(f"cat {ENTRIES}").split() == [FORMER_ENTRY]
        assert host.show("MainPID") == host.starts()[-1]
        # With neither, the unit's condition skips it rather than failing a start.
        host.run(f"rm {shlex.quote(FORMER_ENTRY)}")
        host.afresh_unstarted()
        assert host.show("ConditionResult") == "no"
        assert host.show("ActiveState") == "inactive"
        assert host.starts() == []
    finally:
        host.run(f"rm -f {shlex.quote(FORMER_ENTRY)} && touch {shlex.quote(ENTRY)}")


def test_a_host_whose_loop_stops_pinging_is_killed_and_started_again(host: Host) -> None:
    """A host that stays alive but stops pinging is killed by the watchdog and started again."""
    [first] = host.starts()
    # The unit's limit, and not only a soft 0, which a process may raise: the hard limit is 0
    # as well, so nothing the host runs can turn cores back on.
    limits = host.run(f"cat /proc/{first}/limits")
    assert re.search(r"^Max core file size\s+0\s+0\s", limits, re.MULTILINE), limits
    host.run(f"touch {FOLDER}/hang")
    host.until(f"test -e {FOLDER}/hung && test $(wc -l < {STARTS}) -gt 1")
    host.until(f"systemctl --user is-active {UNIT}")
    said = host.said()
    assert "Failed with result 'watchdog'" in said, said
    # The watchdog's signal, which the harness's killed-host test sends its host too.
    assert "status=6/ABRT" in said, said
    # The host's limit of 0 keeps no core, which systemd-coredump says (coredump.c's own words).
    # This wording isn't pinned by the tree, so a systemd that rewords it fails here, waiting.
    host.machine.wait_until_succeeds(
        "journalctl --no-pager -t systemd-coredump"
        f" | grep -qF 'Resource limits disable core dumping for process {first} (sleep).'",
        timeout=COMING_BACK,
    )
    # And none is on disk: a kept core's name carries the process's pid between dots.
    # The test asks for the folder first, so an empty listing says no core rather than
    # no folder.
    host.machine.succeed(
        "test -d /var/lib/systemd/coredump"
        f" && ! ls /var/lib/systemd/coredump | grep -qF '.{first}.'"
    )
    assert host.starts()[0] == first
    assert first not in host.starts()[1:]
    # It came back by itself, so nobody is told it's down.
    assert DOWN not in host.said(NOTICE)


def test_a_swap_s_reading_keeps_hosts_started_by_hand_whatever_systemd_counted(host: Host) -> None:
    """Hosts restarted by hand since a swap are kept, the count systemd held before put back."""
    # systemd starts the host again once, so its count stands at one as the swap is made.
    host.run(f"touch {FOLDER}/hang")
    host.until(f"test -e {FOLDER}/hung && test $(wc -l < {STARTS}) -gt 1")
    host.until(f"systemctl --user is-active {UNIT}")
    counted = host.show("NRestarts")
    assert counted == "1", counted
    # The attended host runs for this reading alone, started once the background one has hung:
    # the two share the stand-in's folder, so left up it would take what a later test tells.
    host.run(f"systemctl --user start {ATTENDED}")
    try:
        host.run(f"{READING} before > {READ_BEFORE}")
        # A host that restarts itself for new code asks systemd to, as a hand does.
        host.run(f"systemctl --user restart {HOSTS}")
        # The reading ends 0, which keeps the swap: run() fails the test on any other ending.
        host.run(f"PI_PACKAGES_BEFORE={READ_BEFORE} {READING} after")
    finally:
        host.run(f"systemctl --user stop {ATTENDED}")
    # A start by hand flushes the count, which is why a host on a new process is held to none.
    counted = host.show("NRestarts")
    assert counted == "0", counted


def test_a_swap_s_reading_turns_back_for_a_host_systemd_started_again_since(host: Host) -> None:
    """A host systemd itself started again since a swap, as after a crash, turns the swap back.

    The attended host is down here, and a host that wasn't up before a swap is asked nothing.
    """
    host.run(f"{READING} before > {READ_BEFORE}")
    host.run(f"touch {FOLDER}/hang")
    host.until(f"test -e {FOLDER}/hung && test $(wc -l < {STARTS}) -gt 1")
    host.until(f"systemctl --user is-active {UNIT}")
    ended, said = host.machine.execute(
        as_alice(f"PI_PACKAGES_BEFORE={READ_BEFORE} {READING} after 2>&1")
    )
    # 1 is the one ending that turns a swap back.
    assert ended == 1, said
    assert f"systemd restarted {UNIT} 1 times since the swap" in said, said


def test_a_host_deaf_to_the_watchdogs_abort_is_killed_soon_after(host: Host) -> None:
    """A wedged host that ignores the watchdog's SIGABRT is killed 10 s on, not at its stop limit.

    A node whose loop spins with a JavaScript listener for SIGABRT only queues it, as the
    background host's did on 17 November; the unit's 150 s stop limit would hold it far past
    the time a start may take to come back.
    """
    [first] = host.starts()
    host.run(f"touch {FOLDER}/deaf")
    host.until(f"test -e {FOLDER}/deafened && test $(wc -l < {STARTS}) -gt 1")
    host.until(f"systemctl --user is-active {UNIT}")
    said = host.said()
    assert "Failed with result 'watchdog'" in said, said
    assert "State 'stop-watchdog' timed out. Killing." in said, said
    assert "status=9/KILL" in said, said
    assert first not in host.starts()[1:]
    assert DOWN not in host.said(NOTICE)


def test_a_host_outlives_a_command_the_kernel_kills_for_memory(host: Host) -> None:
    """A command a conversation runs shares its host's unit, and its OOM kill leaves the host.

    systemd's default would stop the whole unit, parking every conversation the host holds over
    one command; a plain pi outlives its command the same way.
    """
    [first] = host.starts()
    host.run(f"systemctl --user set-property --runtime {UNIT} MemoryMax={MEMORY_HELD}")
    try:
        host.run(f"touch {FOLDER}/hog")
        host.machine.wait_until_succeeds(
            f"journalctl --no-pager _UID=1000 USER_UNIT={UNIT}"
            " | grep -qF 'OOM killer killed some processes'",
            timeout=COMING_BACK,
        )
        # Nothing more is to happen, so the test waits out the time a restart would come in.
        host.machine.sleep(duration=STAYING_DOWN)
        assert host.show("ActiveState") == "active", host.said()
        assert host.show("MainPID") == first
        assert host.starts() == [first]
        assert host.run(f"cat {FOLDER}/hog.status").strip() == str(KILLED)
    finally:
        host.run(f"systemctl --user set-property --runtime {UNIT} MemoryMax=infinity")


def test_a_restart_whose_stop_fails_tells_nobody_the_host_is_down(host: Host) -> None:
    """A restart whose stop exits failing starts the host again, and the notice stays quiet.

    systemd fails the unit and runs its OnFailure= before the restart's start, which the 13
    November restart of a host showed as a notice that it was down while it was starting.
    """
    [first] = host.starts()
    host.run(f"touch {FOLDER}/fail-stop")
    host.run(f"systemctl --user restart {UNIT}")
    host.until(f"test -e {FOLDER}/failed-stop && systemctl --user is-active {UNIT}")
    said = host.said()
    assert "Failed with result 'exit-code'" in said, said
    told = host.told("failed (exit-code), and is starting again, so nobody is told it's down.")
    assert DOWN not in told, told
    assert host.starts()[0] == first
    assert len(host.starts()) == RESTARTED_STARTS, host.starts()


def test_a_host_that_keeps_crashing_stays_down_after_three_starts(host: Host) -> None:
    """A host crashing at each start is started three times in ten minutes, then left down.

    The test's own start counts, so this host crashes three times and its fourth start is refused;
    a host up past ten minutes gets three restarts.
    """
    host.run(f"touch {FOLDER}/crash")
    host.until(f"systemctl --user show -p Result --value {UNIT} | grep -qx start-limit-hit")
    assert len(host.starts()) == START_LIMIT, host.starts()
    assert host.show("ActiveState") == "failed"
    # Nothing is to happen, so the test waits out the time a restart would come in.
    host.machine.sleep(duration=STAYING_DOWN)
    assert len(host.starts()) == START_LIMIT, host.starts()
    assert host.show("ActiveState") == "failed"
    told = host.told(f"{DOWN} It kept failing, so it was left down.")
    assert f"systemctl --user reset-failed {UNIT}" in told, told


def test_a_host_left_down_on_a_harness_swapped_in_under_it_turns_the_swap_back(host: Host) -> None:
    """A host left down starting on a version it never came back on turns the install back.

    A swap's reading keeps it while no host has restarted, so the unit's failure is what asks.
    By alice's own pi-packages current goes back to the version the host last said it came back
    on, the commit left is kept from every update, and the host is started, with nobody told.
    """
    host.run(f"systemctl --user stop {UNIT} && {LAID}")
    try:
        host.afresh()
        [first] = host.starts()
        # What the host says once it is ready, which the stand-in doesn't; then the swap, and
        # the host's own restart onto it, which it asks of systemd as a hand does.
        said = json.dumps({"root": f"{INSTALL}/versions/{STOOD}"})
        host.run(f"mkdir -p /run/user/1000/pi-host && echo {shlex.quote(said)} > {CAME_BACK}")
        host.run(f"ln -sfn versions/{TAKEN} {INSTALL}/current")
        host.run(f"systemctl --user restart {UNIT} || true")
        host.until(f'test "$(readlink {INSTALL}/current)" = versions/{STOOD}')
        host.until(f"systemctl --user is-active {UNIT}")
        why = host.run(f"cat {INSTALL}/turned-back/{TAKEN}")
        assert f"{UNIT} was left down (start-limit-hit) starting on {TAKEN[:12]}" in why, why
        assert f"it last came back on {STOOD[:12]}" in why, why
        last = json.loads(host.run(f"tail -n 1 {INSTALL}/moves.jsonl"))
        assert (last["what"], last["from"], last["to"]) == ("turned_back", STOOD, TAKEN), last
        # The start on the version it stood on, the two systemd made on the one swapped in
        # before it left the host down, and the one on the version put back.
        starts = host.starts()
        assert (len(starts), starts[0]) == (START_LIMIT + 1, first), starts
        assert host.show("MainPID") == starts[-1]
        host.heard(NOTICE, f"the harness is turned back to it, and {UNIT} is started on it")
        told = host.told("failed (start-limit-hit), and is starting again")
        assert DOWN not in told.rpartition("the harness is turned back to it")[2], told
    finally:
        host.run(f"systemctl --user stop {UNIT}; rm -f {CAME_BACK}; {UNLAID}")


def test_a_host_that_refuses_what_it_was_given_is_left_down_at_once(host: Host) -> None:
    """A host exiting 78 isn't started again, and the notice says it waits for a fix."""
    host.run(f"touch {FOLDER}/refuse")
    host.run(f"systemctl --user restart {UNIT} || true")
    host.until(f"systemctl --user is-failed {UNIT}")
    assert host.show("ExecMainStatus") == str(REFUSED)
    told = host.told(f"{DOWN} It refused what it was given to run, so it waits for a fix.")
    assert len(host.starts()) == REFUSING_STARTS, host.starts()
    assert f"journalctl --user -u {UNIT}" in told, told


def test_only_a_unit_left_failed_is_said_into_the_harness_s_count(host: Host) -> None:
    """A unit left failed is said into the count; one coming back and a run of the moment aren't.

    Every service is given the drop-in that starts the saying unit, which is itself kept out of
    it, or its own failing would say itself without end. The count is a stand-in that keeps the
    words of each saying, so three failures leave it one line.
    """
    host.until(SAYING_DONE)
    host.run(f"rm -f {SAID}")
    # A restart whose stop exits failing: the unit fails, and is up again.
    host.run(f"touch {FOLDER}/fail-stop")
    host.run(f"systemctl --user restart {UNIT}")
    host.until(f"test -e {FOLDER}/failed-stop && systemctl --user is-active {UNIT}")
    # A run of the moment, gone from the manager once it has failed.
    host.run(f"systemd-run --user --collect --unit={MOMENT} false")
    host.heard(f"pi-unit-pain@{MOMENT}.service", "run of the moment")
    # A host that refuses what it was given, and is left down.
    host.run(f"touch {FOLDER}/refuse")
    host.run(f"systemctl --user restart {UNIT} || true")
    host.until(f"systemctl --user is-failed {UNIT}")
    host.until(f"test -s {SAID}")
    host.until(SAYING_DONE)
    assert host.run(f"cat {SAID}").splitlines() == [SAID_OF_HOST]
    assert host.run(f"systemctl --user show -p OnFailure --value {PAIN}").strip() == ""
    assert PAIN in host.show("OnFailure").split(), host.show("OnFailure")


def test_a_journal_line_with_a_pain_in_it_is_said_into_the_harness_s_count(booted: Host) -> None:
    """A line a program of alice's writes to the journal with a pain in it is said into the count.

    The follower begins at now, so a line written before it reads is not for it: the line is
    written until one is said. A line without the fields is never said, whatever its words,
    nor one written from a unit of the agents', which is written until the journal places one
    there. A plain line of the node's is said by its row of the table, known by the process,
    unit and slice the journal names. A pain written while the follower is down is said once
    it is up, from the cursor it kept; it is written again each time, since a writer gone
    before the journal looks is given no place and passed over. A cursor the journal won't
    take stops nothing: the follower stays up, says so and says the next pain.
    """
    booted.until(SAYING_DONE)
    booted.run(f"rm -f {SAID}")
    booted.run(f"systemctl --user restart {FOLLOWER}")
    booted.until(f"systemctl --user is-active {FOLLOWER}")
    booted.run(PAINLESS)
    booted.until(f"{PAINED} && sleep 1 && test -s {SAID}")
    assert set(booted.run(f"cat {SAID}").splitlines()) == {SAID_OF_LINE}

    booted.until(f"{FROM_A_SESSION} && {PLACED_IN_A_SESSION}")
    booted.run(f"mkdir -p {NODE_FOLDER}")
    booted.run(f"printf '#!/bin/sh\\n%s\\n' {shlex.quote(NODE_WRITES)} > {NODE} && chmod +x {NODE}")
    booted.until(f"{NODE_RUNS} && sleep 1 && grep -qxF {shlex.quote(SAID_OF_NODE)} {SAID}")

    booted.until(
        f"systemctl --user stop {FOLLOWER} && {PAINED_WHILE_DOWN}"
        f" && systemctl --user start {FOLLOWER} && sleep 2"
        f" && grep -qxF {shlex.quote(SAID_WHILE_DOWN)} {SAID}"
    )
    assert set(booted.run(f"cat {SAID}").splitlines()) == {
        SAID_OF_LINE,
        SAID_OF_NODE,
        SAID_WHILE_DOWN,
    }
    booted.run(f"{FOLLOWER_SAID} | grep -qF {shlex.quote(PASSED_OVER)}")

    booted.run(f"systemctl --user stop {FOLLOWER}")
    booted.run(f"rm -f {SAID} && echo no-cursor-at-all > {CURSOR}")
    booted.run(f"systemctl --user start {FOLLOWER}")
    booted.until(f"{PAINED} && sleep 1 && test -s {SAID}")
    booted.run(f"systemctl --user is-active {FOLLOWER}")
    booted.run(f"{FOLLOWER_SAID} | grep -qF 'so it is followed from now'")
    assert set(booted.run(f"cat {SAID}").splitlines()) == {SAID_OF_LINE}
