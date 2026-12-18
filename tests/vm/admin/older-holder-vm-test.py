"""A holder of the pinned older build runs under this tree's node as mycelium says one does.

older-holder.nix, beside this, runs this through pytest inside the driver (tests/lib/vm_pytest.py).
Each test is one case of mycelium/nix/older-holder-test.sh, run as root on the machine, whose head
says the case and whose failure says what it read, raw. A case of a holder a node from before this
began, as one whose start failed, is one more test here and one more case there.
"""

from __future__ import annotations

import shlex
from typing import TYPE_CHECKING, Any

import pytest

if TYPE_CHECKING:
    from test_driver.machine import BaseMachine


@pytest.fixture(scope="module")
def held(machine: BaseMachine, values: dict[str, Any]) -> BaseMachine:
    """Give the machine once its node answers at the worker socket."""
    machine.wait_for_unit("mycelium-node.service")
    machine.wait_for_file(values["socket"])
    return machine


def runs(machine: BaseMachine, values: dict[str, Any], case: str) -> None:
    """Run one case, whose own words say what failed."""
    machine.succeed(shlex.join([*values["runs"], case, *values["over"]]) + " 2>&1")


def test_hand_begun(held: BaseMachine, values: dict[str, Any]) -> None:
    """An older holder that starts within no launcher is named no start, and its hold runs on."""
    runs(held, values, "hand-begun")


def test_node_begun(held: BaseMachine, values: dict[str, Any]) -> None:
    """An older holder begun as a node begins one is named its next start and comes back on it."""
    runs(held, values, "node-begun")
