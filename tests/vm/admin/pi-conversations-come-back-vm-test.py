"""A realm's pi hosts give back the conversations they held, after a kill -9 and a reboot.

pi-conversations-come-back.nix, beside this, runs this through pytest inside the driver
(tests/lib/vm_pytest.py), on a machine whose account lingers with the work realm's hosts as their
module renders them, run by the harness's own host program on a pi built with the host's patches.
The machine boots before the harness is there, so neither host starts; the tests lay the harness
out as pi-packages installs it, give pi the harness's scripted model and its park workflow, and
start the attended host holding two conversations, one parked and one idle. The kill and the
reboot each start from the host holding both, so either runs alone with `-k`; the viewer's test
reads the screens after the reboot. Before the reboot the background host is started too, holding
one conversation parked and one mid-turn in a tool that never ends, so the reboot cuts that turn,
which its next start carries on, while the parked one runs no turn.
"""

from __future__ import annotations

import base64
import datetime as dt
import hashlib
import json
import re
import shlex
from typing import TYPE_CHECKING, Any, cast

import pytest
from pi_conversations_read import never_did, read_for_failure
from vm_helpers import as_account

if TYPE_CHECKING:
    from collections.abc import Callable

    from test_driver.machine import BaseMachine, QemuMachine

KEY = "work-attended"
# The realm's other host, a process of its own beside the attended one, holding the conversations
# that run unwatched in it, which its manager stops at a reboot as it stops the attended one.
BACKGROUND_KEY = "work-background"
# Where pi-packages keeps the harness: each version in a folder of its own, `current` linking the
# one pi runs, and `loaded`, where each pi says which it loaded, which the host reads.
INSTALL = "/home/alice/.local/share/pi-packages/github.com/Jitsusama/agentic-harness.pi"
# The folder the harness is laid in there. pi-packages names a version for its commit; this one
# is the tree the test was built from, which is no commit's, and a host takes a version whose
# name is none as one it can't order against another, which no case here asks of it.
VERSION = "of-this-tree"
AGENT = "/home/alice/.pi/agent"
WORK = "/home/alice/work"
# Naming a conversation here parks it after two minutes idle, as parking is proven on one.
SWITCH = "/home/alice/.local/state/pi/agentic-harness.pi/park-workflow/switch"
# Where each host writes what it holds, by its key.
ROSTERS = "/home/alice/.local/state/pi/agentic-harness.pi/host-rosters"
# What a ready host holding both says, as systemd's status and the journal show it, as a
# pattern for grep -E: it counts those it runs awake and parked apart, and
# either may be awake after a start, so the two add up to both, with none dropped.
HOLDING_BOTH = (
    r"ready: loaded (2, parked 0|1, parked 1|0, parked 2)"
    r"(, [0-9]+ in processes of their own)?, dropped 0"
)
# The harness's scripted model, as its test support names it.
PROVIDER = "sealed-faux"
MODEL = "faux-1"
# What each conversation is first told, which its screen shows: words the scripted model
# answers only with "ok", and that no other line of a screen holds.
FIRST_WORDS = {"parked": "the-parked-one-asks", "idle": "the-idle-one-asks"}
# The scripted model's answer as a record keeps it.
ANSWERED = '"text":"ok"'
# What the background host's busy conversation is first told, and the bash call the scripted model
# then starts, which never ends by itself, so the reboot comes while that conversation is mid-turn.
DAWDLE = "dawdle"
DAWDLING = "tail -f /dev/null"
# A model's answer in a record, one a stop never writes: a stop ends a run as aborted.
MODEL_ANSWERED = r'"role":"assistant".*"stopReason":"(stop|toolUse)"'
# What the background host's resting conversation is first told, which the scripted model answers.
RESTING_WORDS = "the-resting-one-asks"
# A kill's five seconds before the next start, the engine's build and both resumed.
COMING_BACK = dt.timedelta(minutes=2)
# Two minutes idle and the park workflow's look each minute, with room.
PARKING = dt.timedelta(minutes=6)
# A reboot: the host parking what it holds as it stops, a boot, and the host's start.
REBOOTING = dt.timedelta(minutes=6)
# How long the resting one is watched once the busy one carried on, for a turn the start ran in
# it: the scripted model answers in under a second, so a turn begun with the start shows by then.
RESTING_SECONDS = 30
# timeout's own status, the watch running out with no answer written.
RAN_OUT = 124
# What the resting one's watch prints before its status, so the driver's own cut is told apart.
WATCHED = "watched="
# What PID 1 logs when a reboot's stop of the account's manager outruns its five seconds, and
# then as it kills what the manager left running. The manager's own lines about its units read
# the same, so these are matched only among PID 1's lines about the manager.
PID1_ON_MANAGER = "journalctl --no-pager -b -1 -o cat _PID=1 UNIT=user@1000.service"
CUT = "user@1000.service: State 'stop-sigterm' timed out. Killing."
KILLED = "user@1000.service: Killing process {pid} ({name}) with signal SIGKILL."
# What the host's manager logs once the host has stopped, or once its own process has ended and
# only what it left runs on, either of which would let a clean park pass as a cut. A user manager
# logs a clean exit and "Deactivated successfully" only at debug (systemd's unit_log_process_exit
# and unit_log_success), which it doesn't keep, so a clean stop shows as its job's Stopped line;
# a host whose own process ended in time but left its tool is caught by PID 1's kill instead,
# since its manager would have killed the tool first.
ENDED = re.compile(
    r"^(Stopped .*|.*: (Main process exited|Deactivated successfully|Failed with result).*)$",
    re.MULTILINE,
)
# How long a failure's read of how the unit stands may take, so it can't hang the failure it says.
READING_SECONDS = 30
# How much of each journal a failure quotes: the manager's and the host's apart, so a host's
# chatter can't push out the manager's word on why it stopped.
JOURNAL_LINES = 20
# How long a viewer stays attached, long enough to wake a parked conversation and draw it.
VIEWING_SECONDS = 20
ROWS = 40
COLUMNS = 120
# A terminal's control sequences, which the viewer's screen is read without.
CONTROLS = re.compile(r"\x1b\[[0-?]*[ -/]*[@-~]|\x1b\][^\x07\x1b]*(?:\x07|\x1b\\)|\x1b[@-_]")


class Host:
    """A host of alice's work realm, the attended one unless named, as her manager runs it."""

    def __init__(self, machine: QemuMachine, values: dict[str, Any], key: str = KEY) -> None:
        """Act on the host with that key on that machine, with what the tests need from Nix."""
        self.machine = machine
        self.key = key
        self.unit = f"pi-host-{key}.service"
        self.roster = f"{ROSTERS}/{key}.json"
        # The journal's matches for the unit, as root reads alice's: --user-unit matches the
        # caller's own uid, which is root's here. The manager's lines about a unit carry
        # USER_UNIT, and the unit's own output _SYSTEMD_USER_UNIT.
        self.manager_lines = f"_UID=1000 USER_UNIT={self.unit}"
        self.host_lines = f"_UID=1000 _SYSTEMD_USER_UNIT={self.unit}"
        self.asking = f"{values['node']} {values['ask']} /run/user/1000/pi-host/{key}.sock"
        self.mycelium = str(values["mycelium"])
        self.ids: dict[str, str] = {}
        self.files: dict[str, str] = {}
        self.records: dict[str, bytes] = {}
        # What the busy one's tool was before the reboot, which PID 1's kill must name: each
        # pid pgrep printed, what it printed in all, and the first one's cgroup.
        self.tools: list[str] = []
        self.found = ""
        self.cgroup = ""
        self.sent = 0

    def run(self, command: str) -> str:
        """Run a command as alice and give what it printed."""
        return as_account(self.machine, command, account="alice")

    def until(self, command: str, timeout: dt.timedelta = COMING_BACK) -> str:
        """Wait until a command run as alice succeeds, and give what it printed then."""
        return self.machine.wait_until_succeeds(
            "su - alice -c "
            + shlex.quote(f"export XDG_RUNTIME_DIR=/run/user/1000; cd ~; {command}"),
            timeout=timeout,
        )

    def show(self, field: str) -> str:
        """Give one of the unit's properties, as systemd says it."""
        return self.run(f"systemctl --user show -p {field} --value {self.unit}").strip()

    def asked(self, request: dict[str, Any]) -> str:
        """Give the command that sends the host one request through its socket."""
        # A host answers an open asked again under its id with the first answer, and refuses
        # an id used for another open, so each command has an id of its own. Only opens are
        # remembered by id, so a poll that runs one list command again and again is answered
        # afresh each time.
        self.sent += 1
        sent = {"v": 1, "id": f"{request['op']}-{self.sent}", **request}
        return f"{self.asking} {shlex.quote(json.dumps(sent))}"

    def ask(self, request: dict[str, Any]) -> dict[str, Any]:
        """Send the host one request through its socket and give its answer's result."""
        answer = json.loads(self.run(self.asked(request)))
        assert answer.get("ok"), answer
        return cast("dict[str, Any]", answer["result"])

    def states(self) -> dict[str, str]:
        """Give each held conversation's state by its session id, as the host lists them."""
        sessions = self.ask({"op": "list"})["sessions"]
        return {one["sessionId"]: one["state"] for one in sessions}

    def reading(self, command: str) -> str:
        """Give what a command run as root printed, for a failure, or why it couldn't be read."""
        # Its errors too, since a read that fails says why only there.
        return read_for_failure(
            lambda: self.machine.execute(f"{{ {command}; }} 2>&1", timeout=READING_SECONDS),
            READING_SECONDS,
        )

    def watched(self, name: str, since: int) -> str:
        """Watch a record from a byte on for a model's answer, and give how the watch ended.

        It looks again each second, as the driver's own waits do, and gives up with timeout. The
        driver ends a command past its own limit with timeout too, so the watch prints its own
        status after it: one the driver cut prints none, and can't pass as either ending.
        """
        answered = (
            f"tail -c +{since} {shlex.quote(self.files[name])}"
            f" | grep -qE {shlex.quote(MODEL_ANSWERED)}"
        )
        watch = f"until {answered}; do sleep 1; done"
        status, printed = self.machine.execute(
            "su - alice -c "
            + shlex.quote(
                f"timeout {RESTING_SECONDS} sh -c {shlex.quote(watch)}; echo {WATCHED}$?"
            ),
            timeout=RESTING_SECONDS + READING_SECONDS,
        )
        said = printed.strip().splitlines()
        return said[-1] if status == 0 and said else f"never ended: {status} {printed!r}"

    def standing(self) -> str:
        """Say how the unit stands, for a failure: its states, its result and its status line."""
        # StatusText alone is empty in the commonest states a host fails in: starting,
        # failed, or being started again.
        fields = "ActiveState,SubState,Result,MainPID,StatusText"
        command = (
            f"export XDG_RUNTIME_DIR=/run/user/1000; systemctl --user show -p {fields} {self.unit}"
        )
        return self.reading(f"su - alice -c {shlex.quote(command)}")

    def waited[T](self, what: str, wait: Callable[[], T], own: str | None = None) -> T:
        """Give what a wait gave, or if it fails, say what the host never did and how it stood."""
        try:
            return wait()
        except Exception as error:
            # The driver's wait fails as a bare timeout, so whatever failed is chained below
            # and this says what the host showed meanwhile. The manager's lines say why a host
            # never came back, failing to start or started again; the host's own, each naming
            # its process, say how far it got.
            message = never_did(
                what,
                self.standing(),
                self.reading(journal_tail(self.manager_lines)),
                self.reading(journal_tail(own or self.host_lines)),
            )
            raise AssertionError(message) from error

    def until_serving_both(self, timeout: dt.timedelta = COMING_BACK) -> None:
        """Wait until the host is ready again, saying it holds both."""
        self.waited(
            "said it holds both",
            lambda: self.until(
                f"systemctl --user show -p StatusText --value {self.unit}"
                f" | grep -qxE {shlex.quote(HOLDING_BOTH)}",
                timeout,
            ),
        )

    def until_started_again(self, killed: str) -> None:
        """Wait until a process other than the killed one runs the host and says it holds both."""
        # The unit keeps the killed process's status line until another replaces it, so the
        # new process's own ready line is what says it holds both. The wait gives the process
        # it vetted, since a second read could find none, or another, if the host restarted.
        printed = self.waited(
            "started again",
            lambda: self.until(
                f"pid=$(systemctl --user show -p MainPID --value {self.unit});"
                f' test "$pid" -ne 0 && test "$pid" -ne {killed} && echo "$pid"',
            ),
        )
        # Its last line, should alice's login say anything first.
        started = int(printed.split()[-1])
        # This boot's alone, since an earlier boot's process may have had the same id.
        process = f"_PID={started}"
        self.waited(
            f"said, as process {started}, that it holds both",
            lambda: self.machine.wait_until_succeeds(
                f"journalctl --no-pager -b {process} | grep -qE {shlex.quote(HOLDING_BOTH)}",
                timeout=COMING_BACK,
            ),
            process,
        )

    def until_said_holding_both(self) -> None:
        """Wait until the host has told the journal, this boot, that it holds both."""
        # The host writes its ready line just after telling systemd it is ready, so the unit
        # can be active a moment before the journal holds the line.
        self.waited(
            "told the journal this boot that it holds both",
            lambda: self.machine.wait_until_succeeds(
                f"journalctl --no-pager -b {self.host_lines}"
                f" | grep -qE {shlex.quote(HOLDING_BOTH)}",
                timeout=COMING_BACK,
            ),
        )

    def record(self, name: str) -> bytes:
        """Give a conversation's record, its session file, as it is now."""
        return base64.b64decode(self.run(f"base64 -w0 {shlex.quote(self.files[name])}"))

    def said(self) -> str:
        """Give what alice's manager, and the host, told the journal about the unit this boot."""
        return self.machine.succeed(
            f"journalctl --no-pager -b {self.manager_lines} + {self.host_lines}"
        )

    def booted(self) -> str:
        """Give when the machine booted, as a record's timestamps say a time, to compare with."""
        # pi stamps each line of a record with JavaScript's toISOString, in UTC to the
        # millisecond, so the two compare as strings.
        return self.run(
            "date -u -d @$(awk '/^btime/ {print $2}' /proc/stat) +%Y-%m-%dT%H:%M:%S.000Z"
        ).strip()

    def view(self, name: str) -> str:
        """Attach a viewer to a conversation through a terminal and give what it was drawn."""
        drawn = f"/home/alice/viewed-{name}"
        viewer = (
            f"stty rows {ROWS} cols {COLUMNS};"
            f" exec {self.mycelium} --realm work attach --host {self.key}"
            f" --session {self.ids[name]}"
        )
        # The viewer's keyboard stays open, typing nothing, until the viewer is ended.
        self.run(
            f"sleep {VIEWING_SECONDS + 5} | TERM=xterm-256color timeout {VIEWING_SECONDS}"
            f" script -qfec {shlex.quote(viewer)} {drawn} > /dev/null 2>&1 || true",
        )
        return CONTROLS.sub("", self.machine.succeed(f"cat {drawn}"))


def journal_tail(lines: str) -> str:
    """Give the command reading a journal match's last lines this boot, for a failure."""
    # Each line names its process and when, so one process's lines can be told from another's.
    # -a gives a line holding a control code as it was written, which failure_read escapes,
    # rather than as journalctl's "[N blob data]". A byte that isn't UTF-8 costs only itself:
    # the driver's execute decodes with errors="replace", so it reads as U+FFFD.
    return f"journalctl --no-pager -a -o short-precise -n {JOURNAL_LINES} -b {lines}"


def digest(record: bytes) -> str:
    """Give a record's digest, to say which it is in a failure."""
    return hashlib.sha256(record).hexdigest()


@pytest.fixture(scope="module")
def held(machine: BaseMachine, values: dict[str, Any]) -> Host:
    """Boot, install the harness, and start the host holding a parked and an idle conversation."""
    qemu = cast("QemuMachine", machine)
    qemu.start(allow_reboot=True)
    qemu.wait_for_unit("multi-user.target")
    qemu.wait_for_unit("user@1000.service")
    host = Host(qemu, values)
    host.run(
        f"mkdir -p {INSTALL}/versions {INSTALL}/loaded {AGENT} {WORK}"
        f" && cp -r {values['harness']} {INSTALL}/versions/{VERSION}"
        f" && ln -sfn versions/{VERSION} {INSTALL}/current",
    )
    current = f"{INSTALL}/current"
    settings = {
        "defaultProvider": PROVIDER,
        "defaultModel": MODEL,
        "extensions": [
            f"{current}/extensions/park-workflow",
            f"{current}/tests/host/end-to-end/support/scripted-provider.ts",
        ],
        "retry": {"enabled": False},
        "compaction": {"enabled": False},
    }
    for name, value in (("settings", settings), ("trust", {WORK: True})):
        host.run(f"printf %s {shlex.quote(json.dumps(value))} > {AGENT}/{name}.json")
    host.run(f"systemctl --user start {host.unit}")
    host.until(f"systemctl --user is-active {host.unit}")
    for name, words in FIRST_WORDS.items():
        opened = host.ask({"op": "open", "cwd": WORK, "attended": True, "first": words})
        host.ids[name] = opened["sessionId"]
        host.files[name] = opened["file"]
    for name in FIRST_WORDS:
        # The scripted model's answer, once the first turn is written down.
        host.until(f"grep -qF {shlex.quote(ANSWERED)} {shlex.quote(host.files[name])}")
    parked, idle = host.ids["parked"], host.ids["idle"]
    host.run(f"mkdir -p $(dirname {SWITCH}) && echo {parked} > {SWITCH}")
    listed_parked = '"sessionId":"' + parked + '"[^}]*"state":"parked"'
    host.until(f"{host.asked({'op': 'list'})} | grep -qE {shlex.quote(listed_parked)}", PARKING)
    assert host.states() == {parked: "parked", idle: "idle"}, host.states()
    host.until_serving_both()
    host.records = {name: host.record(name) for name in host.ids}
    return host


@pytest.fixture(scope="module")
def background(held: Host, values: dict[str, Any]) -> Host:
    """Start the background host holding a parked conversation and one mid-turn in its tool."""
    host = Host(held.machine, values, BACKGROUND_KEY)
    host.run(f"systemctl --user start {host.unit}")
    host.until(f"systemctl --user is-active {host.unit}")
    for name, words in (("resting", RESTING_WORDS), ("busy", DAWDLE)):
        opened = host.ask({"op": "open", "cwd": WORK, "attended": False, "first": words})
        host.ids[name] = opened["sessionId"]
        host.files[name] = opened["file"]
    host.until(f"grep -qF {shlex.quote(ANSWERED)} {shlex.quote(host.files['resting'])}")
    host.until(f"grep -qF {shlex.quote(DAWDLING)} {shlex.quote(host.files['busy'])}")
    # The tool as it runs, read now since none of it outlives the boot, and only read here: the
    # reboot test judges it, so a fault in it fails that test rather than erroring every test
    # this fixture serves. Only the lines that are pids count, should alice's login say anything.
    look = f"until pgrep -u alice -fx {shlex.quote(DAWDLING)}; do sleep 1; done"
    _, host.found = host.machine.execute(
        "su - alice -c " + shlex.quote(f"timeout {RESTING_SECONDS} sh -c {shlex.quote(look)}"),
        timeout=RESTING_SECONDS + READING_SECONDS,
    )
    host.tools = [line for line in host.found.split() if line.isdigit()]
    if host.tools:
        status, cgroup = host.machine.execute(
            f"cat /proc/{host.tools[0]}/cgroup", timeout=READING_SECONDS
        )
        host.cgroup = cgroup.strip() if status == 0 else f"unread, as cat exited {status}"
    resting, busy = host.ids["resting"], host.ids["busy"]
    # Beside the attended host's parked one, which the switch already names.
    host.run(f"echo {resting} >> {SWITCH}")
    listed_parked = '"sessionId":"' + resting + '"[^}]*"state":"parked"'
    host.waited(
        "parked the resting one",
        lambda: host.until(
            f"{host.asked({'op': 'list'})} | grep -qE {shlex.quote(listed_parked)}", PARKING
        ),
    )
    assert host.states() == {resting: "parked", busy: "busy"}, host.states()
    host.records = {name: host.record(name) for name in host.ids}
    return host


@pytest.fixture(scope="module")
def rebooted(held: Host, background: Host) -> Host:
    """Reboot with both hosts holding theirs, and wait for the attended host to say it's ready."""
    # The background host is asked for only so that it holds its two as the machine goes down.
    del background
    held.machine.reboot()
    held.machine.wait_for_unit("multi-user.target", timeout=REBOOTING)
    held.machine.wait_for_unit("user@1000.service")
    held.until_serving_both(REBOOTING)
    return held


def test_a_failed_wait_quotes_the_manager_and_the_host_apart(held: Host) -> None:
    """A wait that fails says how the unit stands and quotes its manager's and its own lines."""
    # A real failure is the only other way this message is ever built, so it is built here on
    # purpose, from what a running host's unit and journals say.
    cause = "a wait no host can pass"

    def never() -> None:
        raise TimeoutError(cause)

    with pytest.raises(AssertionError) as failed:
        held.waited("did what no host does", never)
    said = str(failed.value)
    assert isinstance(failed.value.__cause__, TimeoutError), (
        f"the wait's own failure is chained: {said}"
    )
    standing, _, tails = said.partition("`; its manager's journal ends `")
    manager, _, own = tails.partition("`; its own ends `")
    assert "ActiveState=active" in standing, f"the unit's states are said: {said}"
    assert "systemd[" in manager, f"the manager's tail holds its manager's lines: {said}"
    assert own, f"the host's own tail is said apart: {said}"
    assert not own.startswith("nothing"), f"the host's own tail was read: {said}"
    # A match that finds nothing still reads, as journalctl's own line saying so.
    assert "-- No entries --" not in own, f"the host's own tail matched its lines: {said}"
    assert re.search(r"\[[0-9]+\]: ", own), f"the host's own tail holds process lines: {said}"
    assert "systemd[" not in own, f"the host's own tail holds none of the manager's: {said}"


def test_a_killed_host_comes_back_holding_both_unchanged(held: Host) -> None:
    """A kill -9 of the host's process: systemd starts it again, and it holds both as they were."""
    host = held
    killed = host.show("MainPID")
    host.run(f"kill -9 {killed}")
    host.until_started_again(killed)
    said = host.said()
    assert "status=9/KILL" in said, said
    assert set(host.states()) == set(host.ids.values()), host.states()
    roster = host.run(f"cat {host.roster}")
    for name, session in host.ids.items():
        assert session in roster, (name, roster)
        now = host.record(name)
        assert now == host.records[name], (name, digest(host.records[name]), digest(now))


def test_a_rebooted_machine_starts_the_host_and_resumes_both(rebooted: Host) -> None:
    """A reboot: the host starts with the account's manager, ready and holding both."""
    host = rebooted
    assert host.show("ActiveState") == "active"
    host.until_said_holding_both()
    assert set(host.states()) == set(host.ids.values()), host.states()
    roster = host.run(f"cat {host.roster}")
    for name, session in host.ids.items():
        assert session in roster, (name, roster)
        # A stop parks what the host holds, which may add to a record, never take from it.
        before, now = host.records[name], host.record(name)
        assert now[: len(before)] == before, (name, digest(before), digest(now[: len(before)]))


def test_a_rebooted_machine_carries_the_background_hosts_cut_turn_on(
    rebooted: Host, background: Host
) -> None:
    """A reboot: the background host carries a turn it cut on, and the parked one runs none."""
    del rebooted
    host = background
    resting, busy = host.ids["resting"], host.ids["busy"]
    # One tool ran before the reboot, so the kill below names it and no other, and it ran in
    # the host's own unit: a host moves a conversation into a
    # pi-conversation-work-background@ unit of its own only as its children.json says
    # (the harness's host/service/child-policy.ts), and this machine writes none, so the
    # host's stop is the one the journals below read.
    assert len(host.tools) == 1, ("not one tool running before the reboot", host.found)
    assert host.cgroup.endswith(f"/{host.unit}"), ("the tool ran outside the host", host.cgroup)
    # The reboot cut the host rather than letting it stop: the account's manager ran out of its
    # five seconds and was killed with the busy one's tool still running, as on a real machine,
    # so a clean park can't pass as a cut. It holds because the tool, tail -f /dev/null, never
    # ends by itself, and the host's KillMode=mixed
    # (modules/pi/host.nix) has systemd signal only the host's own process, so the tool runs
    # on until the host ends its turn, which has taken past five seconds in every run so far.
    # A host that parked it sooner would stop cleanly and fail here rather than pass.
    # Each journal is read whole and matched here, as a grep -q in a pipe the driver runs with
    # pipefail can fail on its writer's SIGPIPE. Each read must succeed too, since one cut
    # short could end between the manager's Stopping and its Stopped, and pass as a cut.
    status, pid1_said = host.machine.execute(PID1_ON_MANAGER, timeout=READING_SECONDS)
    assert status == 0, ("PID 1's lines never read", host.reading(PID1_ON_MANAGER))
    killed = KILLED.format(pid=host.tools[0], name=DAWDLING.split(maxsplit=1)[0])
    lines = pid1_said.splitlines()
    assert CUT in lines, ("no", CUT, host.reading(PID1_ON_MANAGER))
    assert killed in lines[lines.index(CUT) :], ("no", killed, host.reading(PID1_ON_MANAGER))
    # The host's manager began stopping it and never finished, so it still ran at the cut. Only
    # what follows the last stop it began counts, so a host that ended and started again
    # earlier in the boot is no ending here.
    manager = f"journalctl --no-pager -b -1 -o cat {host.manager_lines}"
    status, manager_said = host.machine.execute(manager, timeout=READING_SECONDS)
    assert status == 0, ("the manager's lines never read", host.reading(manager))
    stops = [found.start() for found in re.finditer("^Stopping ", manager_said, re.MULTILINE)]
    assert stops, ("no Stopping line", host.reading(manager))
    ended = [found.group() for found in ENDED.finditer(manager_said, stops[-1])]
    assert not ended, ("the host ended before the cut", ended, host.reading(manager))
    # Both records held a model's answer before the reboot.
    for name, before in host.records.items():
        assert re.search(MODEL_ANSWERED.encode(), before), (name, "no answer", digest(before))
    # The watch the resting one is held to finds the last of its answers, so its finding none
    # later means none was written. It starts at that answer's first byte, which tail counts
    # from one, so a watch reading from one byte later would miss the answer's opening quote,
    # and the offset is shown to be exact. Only the resting record shows that, since an answer
    # the busy one's carried turn writes would pass a watch that missed the one before, while
    # one written in the resting record after the reboot fails the test below on its own.
    before = host.records["resting"]
    last = list(re.finditer(MODEL_ANSWERED.encode(), before))[-1]
    watched = host.watched("resting", last.start() + 1)
    assert watched == f"{WATCHED}0", ("the watch missed the resting one's answer", watched)
    listed = f"{host.asked({'op': 'list'})} | grep -F {resting} | grep -qF {busy}"
    host.waited("listed both after the reboot", lambda: host.until(listed, REBOOTING))
    # The turn carried on is a model's answer stamped after the boot, which nothing before the
    # reboot could write, or else its tool started again, which no process outlives a boot to be.
    # A stop ends the cut run as aborted, never as an answer.
    booted = host.booted()
    record = shlex.quote(host.files["busy"])
    stamps = shlex.quote('"timestamp":"[^"]+"')
    after = shlex.quote(f'$4 >= "{booted}" {{ found = 1 }} END {{ exit !found }}')
    answered = (
        f"grep -E {shlex.quote(MODEL_ANSWERED)} {record} | grep -oE {stamps} | awk -F'\"' {after}"
    )
    dawdling = f"pgrep -u alice -fx {shlex.quote(DAWDLING)}"
    host.waited(
        "carried the busy one's cut turn on",
        lambda: host.until(f"{answered} || {dawdling} > /dev/null", COMING_BACK),
    )
    before, now = host.records["busy"], host.record("busy")
    assert now[: len(before)] == before, (digest(before), digest(now[: len(before)]))
    # A park lasts only as long as the boot it was written in, so the start builds the parked one
    # again, idle until it parks once more; what a reboot must never do is run a turn in it. It is
    # watched a while past the busy one's carrying on, since a turn the start began there would
    # show only once the scripted model answered it.
    watched = host.watched("resting", len(host.records["resting"]) + 1)
    assert watched == f"{WATCHED}{RAN_OUT}", ("the resting one ran a turn", watched)
    assert host.states()[resting] in {"idle", "parked"}, host.states()
    before, now = host.records["resting"], host.record("resting")
    assert now[: len(before)] == before, (digest(before), digest(now[: len(before)]))
    assert not re.search(MODEL_ANSWERED.encode(), now[len(before) :]), now[len(before) :]


def test_a_viewer_after_a_reboot_is_drawn_each_conversation(rebooted: Host) -> None:
    """A viewer attaching after a reboot is drawn that conversation's screen, its words on it."""
    for name, words in FIRST_WORDS.items():
        drawn = rebooted.view(name)
        assert words in drawn, (name, drawn[-2000:])
