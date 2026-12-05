"""A switch that lowers an account's pace reaches its node as it runs, restarting nothing.

switch-paces-a-running-node.nix, beside this, runs this through pytest inside the driver
(tests/lib/vm_pytest.py). The machine's second system only lowers the rate the account's node
shares at while someone is there. The node must say the new rate in its journal within seconds of
the switch, as the same process it was before. Its third sets no pace, which takes the settings
away from under the node: it must say it can't take them and go on reading, which it shows by
taking the rate of a fourth system switched to after, the same process still. Each test waits
for the node to have started, and the second reads the journal from its own switches on, so
neither counts on what the other left said. The tests need no value from Nix.
"""

from __future__ import annotations

import datetime as dt
import shlex
from typing import TYPE_CHECKING

import pytest
from vm_helpers import journal_cursor

if TYPE_CHECKING:
    from test_driver.machine import BaseMachine

SETTINGS = "/home/someone/.config/mycelium/pace-shares.json"
JOURNAL = "journalctl _UID=1000 --no-pager"
# What the node's journal says of a pace: the one it starts with, and each it then takes. The
# dot stands for the line's apostrophe, which the quotes of a command to the machine can't hold.
STARTED_AT = (
    f"shares over this node.s links go at most 20000000 bytes a minute while.*as {SETTINGS} says"
)
NOW_AT = (
    f"shares over this node.s links now go at most 7000000 bytes a minute while.*as {SETTINGS} says"
)
# The rate of the system switched to once the settings were taken away, which neither the system
# booted nor the slower one sets, so the node says it whichever test ran before.
AFTER_NONE_AT = NOW_AT.replace("7000000", "5000000")
# What it says of settings it can no longer take, whose pace it keeps.
NOT_TAKEN = f"{SETTINGS} can.t be taken as this node.s pace"
# A machine with one account's node to start has started it well inside this.
STARTING = dt.timedelta(minutes=3)
# The node reads its pace again every two seconds; a busy builder's VM is given some more.
TAKEN_WITHIN = dt.timedelta(seconds=30)


def node(machine: BaseMachine, what: str) -> str:
    """Give a property of someone's node, as their service manager has it."""
    return machine.succeed(
        f"systemctl --user -M someone@ show mycelium.service -p {what} --value"
    ).strip()


def journal_end(machine: BaseMachine) -> str:
    """Give where the account's journal ends now, to read only what it says from here on."""
    return journal_cursor(machine.succeed(f"{JOURNAL} -n 0 --show-cursor"))


def said(since: str | None) -> str:
    """Give the command that prints what the account's journal says, past `since` where given."""
    return f"{JOURNAL} --after-cursor={shlex.quote(since)}" if since else JOURNAL


def says(
    machine: BaseMachine,
    line: str,
    within: dt.timedelta,
    *,
    since: str | None = None,
) -> None:
    """Wait for the account's journal to say a line, past `since` where given.

    Its end is shown where it never does.
    """
    try:
        machine.wait_until_succeeds(f"{said(since)} | grep -E '{line}'", timeout=within)
    except Exception:
        print(machine.execute(f"{JOURNAL} | tail -n 40")[1])
        raise


def switch_to(machine: BaseMachine, system: str) -> None:
    """Switch to one of the booted system's others, as a rebuild that tests one does."""
    there = machine.succeed(f"readlink -f /run/booted-system/specialisation/{system}").strip()
    machine.succeed(f"{there}/bin/switch-to-configuration test")


def same_process(machine: BaseMachine, first: str, since: str) -> None:
    """Fail where someone's node is no longer the process `first`, started again since `since`."""
    now = node(machine, "MainPID")
    assert now == first, f"the node was started again since {since}: process {first}, then {now}"


@pytest.fixture(scope="module")
def started(machine: BaseMachine) -> BaseMachine:
    """Give the machine once the account's node has started and said the pace it starts with."""
    machine.wait_for_unit("multi-user.target")
    machine.wait_for_unit("home-manager-someone.service")
    says(machine, STARTED_AT, STARTING)
    return machine


def test_a_switch_s_pace_reaches_a_running_node(started: BaseMachine) -> None:
    """The node says the switch's rate within seconds, its process the one that started."""
    machine = started
    first = node(machine, "MainPID")
    switch_to(machine, "slower")
    # Asked before the line is waited for: a node started again says the rate it starts with,
    # never one it now goes at, so the wait would end without saying what went wrong. And
    # asked again after it, since its service starts again a node that said so and then ended.
    same_process(machine, first, "the switch to a slower pace")
    says(machine, NOW_AT, TAKEN_WITHIN)
    assert node(machine, "ActiveState") == "active", "the node isn't running after the switch"
    same_process(machine, first, "it took the slower pace")
    # What it took is the file mycelium's rule of who may own one is met by: home-manager's
    # link leads into the store, where root owns it and the account can't write.
    kept = machine.succeed(f"readlink -f {SETTINGS}; stat -L -c %U {SETTINGS}").split()
    assert kept[0].startswith("/nix/store/"), f"the settings aren't in the store: {kept[0]}"
    assert kept[1] == "root", f"the settings are {kept[1]}'s, not root's"


def test_a_switch_to_no_pace_leaves_the_node_reading(started: BaseMachine) -> None:
    """The node says it can't take settings a switch took away, and reads on as it was."""
    machine = started
    first = node(machine, "MainPID")
    # Read from here on, so only this switch's refusal is waited for.
    since = journal_end(machine)
    switch_to(machine, "unpaced")
    # This switch is the one that changes the node's unit, which no longer names the settings:
    # a node started again by it reads none and never says it can't take them.
    same_process(machine, first, "the switch to no pace")
    machine.fail(f"test -e {SETTINGS}")
    says(machine, NOT_TAKEN, TAKEN_WITHIN, since=since)
    same_process(machine, first, "it said it can't take the settings")
    # A node whose reads ended with the refusal would run on, the same process, and never take
    # a pace again. So settings are switched back in, at a rate it hasn't read: only a node
    # still reading says it.
    since = journal_end(machine)
    switch_to(machine, "slowest")
    # Asked before the line is waited for, as above: a node started again never says this one.
    same_process(machine, first, "the switch back to a pace")
    says(machine, AFTER_NONE_AT, TAKEN_WITHIN, since=since)
    assert node(machine, "ActiveState") == "active", "the node isn't running after the switches"
    same_process(machine, first, "it took the fourth system's rate")
