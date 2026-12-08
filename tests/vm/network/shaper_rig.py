"""What the shaper's VM tests share of their rigs, so each says only what its own test is about.

A test's .nix gives this to its driver through `extraPythonPackages` (shaper-rig.nix), and
mypy finds it among the paths treefmt.nix names. Each helper takes the machine it acts on,
since a module can't see the driver's globals.
"""

from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from test_driver.machine import BaseMachine


def ifb(machine: BaseMachine, link: str = "eth1") -> str:
    """Give the name of the IFB the shaper carries a link's downloads through, by its index."""
    index = int(machine.succeed(f"cat /sys/class/net/{link}/ifindex"))
    return f"shaper{index:x}"


def said(machine: BaseMachine, command: str) -> str:
    """Give what a command printed, or that it failed and what it said, for a trace.

    Each opens with the machine's name, since every machine's links print alike.
    """
    status, output = machine.execute(f"( {command} ) 2>&1")
    printed = output if status == 0 else f"failed ({status}): {output.strip()}"
    return f"{machine.name}: {command}\n{printed}"
