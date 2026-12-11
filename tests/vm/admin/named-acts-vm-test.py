"""The node's account does the machine's named acts as root with no password, and no more.

named-acts.nix, beside this, runs this through pytest inside the driver (tests/lib/vm_pytest.py).
The account the machine names runs an act's declared words, as its node would, outside any
session and with an empty environment: the act's command runs as root, once for each ask,
and an act that ran and failed fails the words. Another account is refused the same words,
and the node's account can neither start a unit no act names nor do anything to an act's
unit but start it.
"""

from __future__ import annotations

import shlex
from typing import TYPE_CHECKING, Any

import pytest

if TYPE_CHECKING:
    from test_driver.machine import BaseMachine

MARKS = "marks-the-machine"


def asked(machine: BaseMachine, account: str, words: list[str]) -> tuple[int, str]:
    """Run words as an account, as a node would, and give the status and all they said.

    A node runs an act's words in the root folder with nothing to read and an empty
    environment, so the words must find the system's bus and their programs by themselves.
    """
    return machine.execute(
        f"cd / && runuser -u {account} -- env -i {shlex.join(words)} 2>&1 </dev/null"
    )


def marks(machine: BaseMachine, stem: str = "acted") -> list[str]:
    """Give the owner of each mark an act has left under a stem."""
    said = machine.succeed(f"find /run -maxdepth 1 -name '{stem}.*' -printf '%u\\n'")
    return said.split()


@pytest.fixture(scope="module")
def up(machine: BaseMachine) -> BaseMachine:
    """Give the machine once it has booted."""
    machine.wait_for_unit("multi-user.target")
    return machine


def test_the_nodes_account_does_a_named_act_as_root_each_time_it_asks(
    up: BaseMachine, values: dict[str, Any]
) -> None:
    before = len(marks(up))
    for _ in range(2):
        status, said = asked(up, "someone", values[MARKS])
        assert status == 0, said
    left = marks(up)
    assert len(left) == before + 2, left
    assert set(left) == {"root"}, left


def test_an_act_that_fails_fails_the_words(up: BaseMachine, values: dict[str, Any]) -> None:
    before = len(marks(up, "failed"))
    status, said = asked(up, "someone", values["fails"])
    assert status != 0, said
    left = marks(up, "failed")
    assert len(left) == before + 1, f"the act never ran: {said}"
    assert set(left) == {"root"}, left


def test_another_account_is_refused_the_same_words(up: BaseMachine, values: dict[str, Any]) -> None:
    before = len(marks(up))
    status, said = asked(up, "other", values[MARKS])
    assert status != 0, said
    assert len(marks(up)) == before, said


def test_the_nodes_account_starts_no_unit_an_act_does_not_name(up: BaseMachine) -> None:
    start = ["systemctl", "start", "--wait", "--no-ask-password", "not-an-act.service"]
    status, said = asked(up, "someone", start)
    assert status != 0, said
    up.fail("test -e /run/not-an-act")


@pytest.mark.parametrize("verb", ["restart", "stop"])
def test_the_nodes_account_only_starts_an_acts_unit(up: BaseMachine, verb: str) -> None:
    words = ["systemctl", verb, "--no-ask-password", f"mycelium-act-{MARKS}.service"]
    before = len(marks(up))
    status, said = asked(up, "someone", words)
    assert status != 0, said
    assert len(marks(up)) == before, said
