"""A switch that lowers an account's pace reaches its node as it runs, restarting nothing.

switch-paces-a-running-node.nix, beside this, runs this through pytest inside the driver
(tests/lib/vm_pytest.py). The machine's second system only lowers the rate the account's node
shares at while someone is there. The node must say the new rate in its journal within seconds of
the switch, as the same process it was before. Its third sets no pace, which takes the settings
away from under the node: it must say it can't take them and run on, the same process still. The
tests need no value from Nix.
"""

from __future__ import annotations

import datetime as dt
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from test_driver.machine import BaseMachine

SETTINGS = "/home/someone/.config/mycelium/pace-shares.json"
# What the node's journal says of a pace: the one it starts with, and each it then takes. The
# dot stands for the line's apostrophe, which the quotes of a command to the machine can't hold.
STARTED_AT = (
    f"shares over this node.s links go at most 20000000 bytes a minute while.*as {SETTINGS} says"
)
NOW_AT = (
    f"shares over this node.s links now go at most 7000000 bytes a minute while.*as {SETTINGS} says"
)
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


def says(machine: BaseMachine, line: str, within: dt.timedelta) -> None:
    """Wait for the account's journal to say a line, showing its end where it never does."""
    try:
        machine.wait_until_succeeds(
            f"journalctl _UID=1000 --no-pager | grep -E '{line}'", timeout=within.seconds
        )
    except Exception:
        print(machine.execute("journalctl _UID=1000 --no-pager | tail -n 40")[1])
        raise


def switch_to(machine: BaseMachine, system: str) -> None:
    """Switch to one of the booted system's others, as a rebuild that tests one does."""
    there = machine.succeed(f"readlink -f /run/booted-system/specialisation/{system}").strip()
    machine.succeed(f"{there}/bin/switch-to-configuration test")


def test_a_switch_s_pace_reaches_a_running_node(machine: BaseMachine) -> None:
    """The node says the switch's rate within seconds, its process the one that started."""
    machine.wait_for_unit("multi-user.target")
    machine.wait_for_unit("home-manager-someone.service")
    says(machine, STARTED_AT, STARTING)
    first = node(machine, "MainPID")
    switch_to(machine, "slower")
    # Asked before the line is waited for: a node started again says the rate it starts with,
    # never one it now goes at, so the wait would end without saying what went wrong.
    after = node(machine, "MainPID")
    assert after == first, f"the switch started the node again: process {first}, then {after}"
    says(machine, NOW_AT, TAKEN_WITHIN)
    assert node(machine, "ActiveState") == "active", "the node isn't running after the switch"
    # What it took is the file mycelium's rule of who may own one is met by: home-manager's
    # link leads into the store, where root owns it and the account can't write.
    kept = machine.succeed(f"readlink -f {SETTINGS}; stat -L -c %U {SETTINGS}").split()
    assert kept[0].startswith("/nix/store/"), f"the settings aren't in the store: {kept[0]}"
    assert kept[1] == "root", f"the settings are {kept[1]}'s, not root's"


def test_a_switch_to_no_pace_leaves_the_node_running(machine: BaseMachine) -> None:
    """The node says it can't take settings a switch took away, and runs on as it was."""
    first = node(machine, "MainPID")
    switch_to(machine, "unpaced")
    machine.fail(f"test -e {SETTINGS}")
    says(machine, NOT_TAKEN, TAKEN_WITHIN)
    assert node(machine, "ActiveState") == "active", "the node isn't running after the switch"
    after = node(machine, "MainPID")
    assert after == first, f"the switch started the node again: process {first}, then {after}"
