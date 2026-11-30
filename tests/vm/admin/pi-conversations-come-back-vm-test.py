"""A realm's attended pi host gives back the conversations it held, after a kill -9 and a reboot.

pi-conversations-come-back.nix, beside this, runs this through pytest inside the driver
(tests/lib/vm_pytest.py), on a machine whose account lingers with the work realm's hosts as their
module renders them, run by the harness's own host program on a pi built with the host's patches.
The machine boots before the harness is there, so neither host starts; the tests lay the harness
out as pi-packages installs it, give pi the harness's scripted model and its park workflow, and
start the attended host holding two conversations, one parked and one idle. The kill and the
reboot each start from the host holding both, so either runs alone with `-k`; the viewer's test
reads the screens after the reboot.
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

UNIT = "pi-host-work-attended.service"
KEY = "work-attended"
SOCKET = f"/run/user/1000/pi-host/{KEY}.sock"
# Where pi-packages keeps the harness: each version in a folder of its own, `current` linking the
# one pi runs, and `loaded`, where each pi says which it loaded, which the host reads.
INSTALL = "/home/alice/.local/share/pi-packages/github.com/Jitsusama/agentic-harness.pi"
AGENT = "/home/alice/.pi/agent"
WORK = "/home/alice/work"
# Naming a conversation here parks it after two minutes idle, as parking is proven on one.
SWITCH = "/home/alice/.local/state/pi/agentic-harness.pi/park-workflow/switch"
ROSTER = f"/home/alice/.local/state/pi/agentic-harness.pi/host-rosters/{KEY}.json"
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
# A kill's five seconds before the next start, the engine's build and both resumed.
COMING_BACK = dt.timedelta(minutes=2)
# Two minutes idle and the park workflow's look each minute, with room.
PARKING = dt.timedelta(minutes=6)
# A reboot: the host parking what it holds as it stops, a boot, and the host's start.
REBOOTING = dt.timedelta(minutes=6)
# How long a failure's read of how the unit stands may take, so it can't hang the failure it says.
READING_SECONDS = 30
# How much of each journal a failure quotes: the manager's and the host's apart, so a host's
# chatter can't push out the manager's word on why it stopped.
JOURNAL_LINES = 20
# The journal's matches for the unit, as root reads alice's: --user-unit matches the caller's own
# uid, which is root's here. The manager's lines about a unit carry USER_UNIT, and the unit's own
# output _SYSTEMD_USER_UNIT.
MANAGER_LINES = f"_UID=1000 USER_UNIT={UNIT}"
HOST_LINES = f"_UID=1000 _SYSTEMD_USER_UNIT={UNIT}"
# How long a viewer stays attached, long enough to wake a parked conversation and draw it.
VIEWING_SECONDS = 20
ROWS = 40
COLUMNS = 120
# A terminal's control sequences, which the viewer's screen is read without.
CONTROLS = re.compile(r"\x1b\[[0-?]*[ -/]*[@-~]|\x1b\][^\x07\x1b]*(?:\x07|\x1b\\)|\x1b[@-_]")


class Host:
    """The attended host of alice's work realm, as her user manager runs it."""

    def __init__(self, machine: QemuMachine, values: dict[str, Any]) -> None:
        """Act on the attended host on that machine, with what the tests need from Nix."""
        self.machine = machine
        self.asking = f"{values['node']} {values['ask']} {SOCKET}"
        self.mycelium = str(values["mycelium"])
        self.ids: dict[str, str] = {}
        self.files: dict[str, str] = {}
        self.records: dict[str, bytes] = {}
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
        return self.run(f"systemctl --user show -p {field} --value {UNIT}").strip()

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

    def standing(self) -> str:
        """Say how the unit stands, for a failure: its states, its result and its status line."""
        # StatusText alone is empty in the commonest states a host fails in: starting,
        # failed, or being started again.
        fields = "ActiveState,SubState,Result,MainPID,StatusText"
        command = f"export XDG_RUNTIME_DIR=/run/user/1000; systemctl --user show -p {fields} {UNIT}"
        return self.reading(f"su - alice -c {shlex.quote(command)}")

    def waited[T](self, what: str, wait: Callable[[], T], own: str = HOST_LINES) -> T:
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
                self.reading(journal_tail(MANAGER_LINES)),
                self.reading(journal_tail(own)),
            )
            raise AssertionError(message) from error

    def until_serving_both(self, timeout: dt.timedelta = COMING_BACK) -> None:
        """Wait until the host is ready again, saying it holds both."""
        self.waited(
            "said it holds both",
            lambda: self.until(
                f"systemctl --user show -p StatusText --value {UNIT}"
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
                f"pid=$(systemctl --user show -p MainPID --value {UNIT});"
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
                f"journalctl --no-pager -b {HOST_LINES} | grep -qE {shlex.quote(HOLDING_BOTH)}",
                timeout=COMING_BACK,
            ),
        )

    def record(self, name: str) -> bytes:
        """Give a conversation's record, its session file, as it is now."""
        return base64.b64decode(self.run(f"base64 -w0 {shlex.quote(self.files[name])}"))

    def said(self) -> str:
        """Give what alice's manager, and the host, told the journal about the unit this boot."""
        return self.machine.succeed(f"journalctl --no-pager -b {MANAGER_LINES} + {HOST_LINES}")

    def view(self, name: str) -> str:
        """Attach a viewer to a conversation through a terminal and give what it was drawn."""
        drawn = f"/home/alice/viewed-{name}"
        viewer = (
            f"stty rows {ROWS} cols {COLUMNS};"
            f" exec {self.mycelium} --realm work attach --host {KEY} --session {self.ids[name]}"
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
        f" && cp -r {values['harness']} {INSTALL}/versions/{values['commit']}"
        f" && ln -sfn versions/{values['commit']} {INSTALL}/current",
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
    host.run(f"systemctl --user start {UNIT}")
    host.until(f"systemctl --user is-active {UNIT}")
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
def rebooted(held: Host) -> Host:
    """Reboot the machine with the host holding both, and wait for the host to say it's ready."""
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
    roster = host.run(f"cat {ROSTER}")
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
    roster = host.run(f"cat {ROSTER}")
    for name, session in host.ids.items():
        assert session in roster, (name, roster)
        # A stop parks what the host holds, which may add to a record, never take from it.
        before, now = host.records[name], host.record(name)
        assert now[: len(before)] == before, (name, digest(before), digest(now[: len(before)]))


def test_a_viewer_after_a_reboot_is_drawn_each_conversation(rebooted: Host) -> None:
    """A viewer attaching after a reboot is drawn that conversation's screen, its words on it."""
    for name, words in FIRST_WORDS.items():
        drawn = rebooted.view(name)
        assert words in drawn, (name, drawn[-2000:])
