"""A holder freezes its parked program where it stands, and a wake runs the same process on.

frozen-hold.nix, beside this, runs this through pytest inside the driver (tests/lib/vm_pytest.py).
Each hold is a terminal's, started detached in the account's own manager, whose program counts in
a file five times a second, so a count that stops and goes on says the program did. No node runs
while a program is frozen or thawed: a frame of tag 4 said to the holder's socket is what its node
says to have the program frozen. One is started only to end a hold, which a node alone does.
"""

from __future__ import annotations

import datetime as dt
import json
import shlex
from typing import TYPE_CHECKING, Any

import pytest
from vm_helpers import as_account

if TYPE_CHECKING:
    from collections.abc import Iterator

    from test_driver.machine import BaseMachine

ACCOUNT = "someone"
HOME = f"/home/{ACCOUNT}"
REALM = "frozen"
HELD = f"/run/user/1000/mycelium/{REALM}.held"
NODE = f"/run/user/1000/mycelium/{REALM}.sock"
# What each hold runs: a count written whole five times a second, with the process that counts.
COUNTS = 'n=0; while :; do n=$((n + 1)); echo "$$ $n" > "$0.tmp"; mv "$0.tmp" "$0"; sleep 0.2; done'
# A holder answers a frame, a wake or an end within seconds on a host busy with other tests.
FOLLOWING = dt.timedelta(minutes=1)
# A node looks at its holds as one changes and each minute, so a look comes within two.
LOOKED = dt.timedelta(minutes=3)


def own(machine: BaseMachine, command: str, *, succeed: bool = True) -> str:
    """Run a command as the account that holds, in its manager's reach."""
    return as_account(machine, command, account=ACCOUNT, succeed=succeed)


class Hold:
    """One hold of the account's, by its id, and the file its program counts in."""

    def __init__(self, machine: BaseMachine, name: str, first: str = "") -> None:
        """Start a hold whose program counts in a file of this name, after what it does first."""
        self.machine = machine
        self.counts = f"{HOME}/{name}"
        run = f"sh -c {shlex.quote(first + COUNTS)} {shlex.quote(self.counts)}"
        self.id = own(machine, f"mycelium --realm {REALM} hold --detached -- {run}").strip()
        machine.wait_until_succeeds(f"test -s {self.counts}", timeout=FOLLOWING)
        # Read while the scope stands: its manager says none of a scope that has ended.
        unit = f"mycelium-pi-{self.id}.scope"
        said = own(machine, f"systemctl --user show {unit} -p ControlGroup --value").strip()
        assert said, f"the hold {self.id} runs in no scope of its own"
        self.group = f"/sys/fs/cgroup{said}"

    def record(self) -> dict[str, Any]:
        """Give the hold's record as its holder last wrote it."""
        said: dict[str, Any] = json.loads(self.machine.succeed(f"cat {HELD}/{self.id}.json"))
        return said

    def counted(self) -> tuple[int, int]:
        """Give the process that counts and how far it has counted."""
        pid, count = self.machine.succeed(f"cat {self.counts}").split()
        return int(pid), int(count)

    def counts_on(self) -> None:
        """Wait until the count passes where it stands."""
        _, before = self.counted()
        self.machine.wait_until_succeeds(
            f"test \"$(cut -d' ' -f2 {self.counts})\" -gt {before}", timeout=FOLLOWING
        )

    def stands_still(self) -> bool:
        """Say whether the count is where it was a second ago."""
        before = self.counted()
        self.machine.sleep(1)
        return self.counted() == before

    def freezes(self) -> str:
        """Mark the hold parked, say the freeze frame to its holder and give its answer."""
        own(self.machine, f": > {HELD}/{self.id}.parked")
        socket = f"UNIX-CONNECT:{HELD}/{self.id}.sock"
        said = own(self.machine, f"printf '\\004\\000\\000' | socat -t 20 - {socket}")
        return said.strip().rsplit("\n", 1)[-1]

    def frozen(self) -> int:
        """Freeze the program and give the process the record says stands frozen."""
        answer = self.freezes()
        assert answer == "Frozen", f"the holder answered {answer!r}"
        record = self.record()
        assert record.get("parked") is True, (
            f"a frozen hold's record says it isn't parked: {record}"
        )
        pid = record.get("frozen_pid")
        assert isinstance(pid, int), f"the record names no frozen process: {record}"
        return pid

    def wakes(self) -> None:
        """Write the hold's wake file, as anything that wakes a parked program does."""
        own(self.machine, f"printf '{{}}' > {HELD}/{self.id}.wake")


@pytest.fixture(scope="module")
def hold(machine: BaseMachine) -> Hold:
    """Give a hold whose program runs, once the account's manager does."""
    machine.wait_for_unit("multi-user.target")
    machine.wait_for_unit("user@1000.service")
    return Hold(machine, "counts")


@pytest.fixture
def node(machine: BaseMachine) -> Iterator[None]:
    """Run the realm's node for the account while a test ends a hold, and stop it after."""
    run = f"mycelium --realm {REALM} node --machine skiff"
    own(machine, f"systemd-run --user --unit=frozen-node --collect -- {run}")
    machine.wait_until_succeeds(f"test -S {NODE}", timeout=FOLLOWING)
    yield
    own(machine, "systemctl --user stop frozen-node")


def test_a_holder_in_a_delegated_scope_says_it_freezes(hold: Hold) -> None:
    """The record says the holder goes by a freeze, in a scope its manager handed it."""
    unit = f"mycelium-pi-{hold.id}.scope"
    said = own(hold.machine, f"systemctl --user show {unit} -p Delegate --value").strip()
    assert said == "yes", f"the account's manager says the scope isn't delegated: {said!r}"
    record = hold.record()
    assert "freeze" in record.get("honours", []), f"the holder says no freeze: {record}"


def test_a_program_not_marked_parked_runs_on(hold: Hold) -> None:
    """A freeze asked of a hold that hasn't said it parks is refused, and nothing stops."""
    socket = f"UNIX-CONNECT:{HELD}/{hold.id}.sock"
    said = own(hold.machine, f"printf '\\004\\000\\000' | socat -t 20 - {socket}")
    assert said.strip().endswith("park first"), f"the holder answered {said!r}"
    hold.counts_on()


def test_a_parked_program_stands_frozen_through_a_reload_and_a_wake_runs_it_on(hold: Hold) -> None:
    """The kernel stops the program, a reload leaves it stopped, and a wake runs the same one."""
    pid, _ = hold.counted()
    frozen = f"{hold.group}/frozen"
    named = hold.frozen()
    events = hold.machine.succeed(f"cat {frozen}/cgroup.events")
    assert "frozen 1" in events, f"the kernel says the group isn't frozen: {events}"
    assert hold.stands_still(), "the program counted on while frozen"
    # A manager that took its groups back at a reload would move the program out and run it.
    own(hold.machine, "systemctl --user daemon-reload")
    hold.machine.succeed("systemctl daemon-reload")
    members = hold.machine.succeed(f"cat {frozen}/cgroup.procs").split()
    assert {str(pid), str(named)} <= set(members), (
        f"a reload left {pid} or {named} outside the frozen group: {members}"
    )
    assert hold.stands_still(), "the program counted on after a reload"
    hold.wakes()
    hold.counts_on()
    assert hold.counted()[0] == pid, "a wake started another process in place of the frozen one"
    hold.machine.wait_until_fails(f"test -e {frozen}", timeout=FOLLOWING)
    record = hold.record()
    assert "frozen_pid" not in record, f"a thawed hold's record still names one frozen: {record}"
    assert record.get("pid") == named, f"a thawed hold's record names another program: {record}"


def test_a_frozen_program_ended_leaves_its_hold_parked_and_a_wake_starts_it(hold: Hold) -> None:
    """Ended by its group, as its node ends one for its memory, the hold wakes as any parked one."""
    pid, _ = hold.counted()
    named = hold.frozen()
    own(hold.machine, f"echo 1 > {hold.group}/frozen/cgroup.kill")
    hold.machine.wait_until_fails(f"test -e /proc/{named}", timeout=FOLLOWING)
    hold.machine.wait_until_succeeds(
        f"jq -e '.parked == true and (has(\"frozen_pid\") | not)' {HELD}/{hold.id}.json",
        timeout=FOLLOWING,
    )
    hold.wakes()
    hold.machine.wait_until_succeeds(
        f"test \"$(cut -d' ' -f1 {hold.counts})\" != {pid}", timeout=FOLLOWING
    )
    hold.counts_on()


@pytest.mark.usefixtures("node")
def test_a_frozen_program_ends_with_its_hold(hold: Hold) -> None:
    """An end asked of a hold whose program is frozen leaves no process of it."""
    pid = hold.frozen()
    own(hold.machine, f"mycelium --realm {REALM} holds {hold.id} end")
    hold.machine.wait_until_fails(f"test -e /proc/{pid}", timeout=FOLLOWING)
    hold.machine.wait_until_fails(f"test -e {hold.group}", timeout=FOLLOWING)


@pytest.mark.usefixtures("node")
def test_a_frozen_program_whose_holder_was_killed_is_ended_by_its_node(
    machine: BaseMachine,
) -> None:
    """A holder killed while its program is frozen leaves it for its node's look, which ends it."""
    # The kernel hangs up a killed holder's terminal, which ends a frozen program that takes the
    # hang-up as most do. One that takes none, as this one, is left frozen with no holder, in a
    # hold no list names: an end asked by its id reaches nothing, and the node's look finds it.
    left = Hold(machine, "left", first="trap '' HUP; ")
    pid = left.frozen()
    machine.succeed(f"kill -KILL {left.record()['holder']}")
    machine.succeed(f"test -e /proc/{pid}")
    assert left.stands_still(), "the program counted on once its holder was killed"
    machine.wait_until_fails(f"test -e /proc/{pid}", timeout=LOOKED)
    said = f"hold {left.id}'s frozen program was ended as its holder had gone"
    machine.wait_until_succeeds(
        f"journalctl --no-pager | grep -F {shlex.quote(said)}", timeout=FOLLOWING
    )
