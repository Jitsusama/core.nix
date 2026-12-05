"""A switch that lowers an account's pace reaches its node as it runs, restarting nothing.

switch-paces-a-running-node.nix, beside this, runs this through pytest inside the driver
(tests/lib/vm_pytest.py). The machine's second system only lowers the rate the account's node
shares at while someone is there. The node must say the new rate in its journal within seconds of
the switch, as the same process it was before. The tests need no value from Nix.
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
# The node reads its pace again every two seconds; a busy builder's VM is given some more.
TAKEN_WITHIN = dt.timedelta(seconds=30)


def node(machine: BaseMachine, what: str) -> str:
    """Give a property of someone's node, as their service manager has it."""
    return machine.succeed(
        f"systemctl --user -M someone@ show mycelium.service -p {what} --value"
    ).strip()


def test_a_switch_s_pace_reaches_a_running_node(machine: BaseMachine) -> None:
    """The node says the switch's rate within seconds, its process the one that started."""
    machine.wait_for_unit("multi-user.target")
    machine.wait_for_unit("home-manager-someone.service")
    machine.wait_until_succeeds(f"journalctl _UID=1000 --no-pager | grep -E '{STARTED_AT}'")
    first = node(machine, "MainPID")
    slower = machine.succeed("readlink -f /run/current-system/specialisation/slower").strip()
    machine.succeed(f"{slower}/bin/switch-to-configuration test")
    machine.wait_until_succeeds(
        f"journalctl _UID=1000 --no-pager | grep -E '{NOW_AT}'", timeout=TAKEN_WITHIN.seconds
    )
    assert node(machine, "ActiveState") == "active", "the node isn't running after the switch"
    after = node(machine, "MainPID")
    assert after == first, f"the switch started the node again: process {first}, then {after}"
