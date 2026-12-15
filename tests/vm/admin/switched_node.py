"""What the tests of a switch under a running node share: an account's unit asked and switched.

Only those VM tests' drivers are given this (switched-node.nix), so a change here moves no other
VM test; its cases are switched-node-test.py, which run apart from any machine. Each helper takes
the machine it acts on, since a module can't see the driver's globals.
"""

from __future__ import annotations

from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from test_driver.machine import BaseMachine


def user_unit(machine: BaseMachine, account: str, unit: str, what: str) -> str:
    """Give a property of an account's unit, as that account's service manager has it."""
    return machine.succeed(f"systemctl --user -M {account}@ show {unit} -p {what} --value").strip()


def switch_to(machine: BaseMachine, system: str) -> None:
    """Switch to one of the booted system's others, as a rebuild that tests one does."""
    there = machine.succeed(f"readlink -f /run/booted-system/specialisation/{system}").strip()
    machine.succeed(f"{there}/bin/switch-to-configuration test")


def same_process(machine: BaseMachine, account: str, unit: str, first: str, since: str) -> None:
    """Fail where an account's unit is no longer the process `first`, started since `since`."""
    now = user_unit(machine, account, unit, "MainPID")
    if now != first:
        message = (
            f"{unit} of {account} was started again since {since}: process {first}, then {now}"
        )
        raise AssertionError(message)
