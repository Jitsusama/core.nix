"""What the tests of a switch under a running node share (switched_node.py), with no machine.

A helper's whole job is the command line it hands the driver and what it makes of the answer,
so each case reads those lines from a stand-in that only keeps them and answers as it was told.
"""

from __future__ import annotations

from typing import TYPE_CHECKING, cast

import pytest
import switched_node

if TYPE_CHECKING:
    from test_driver.machine import BaseMachine

# How a unit's process is asked of its account's service manager.
ASKED = "systemctl --user -M alice@ show tea.service -p MainPID --value"


class Answering:
    """A machine that keeps each command it must run, and answers each as it was told to."""

    def __init__(self, *answers: str) -> None:
        """Start with nothing asked, and an answer for each command to come."""
        self.asked: list[str] = []
        self.answers = answers

    def succeed(self, command: str) -> str:
        """Keep a command that must work, and give its answer as a command prints one."""
        self.asked.append(command)
        return f"{self.answers[len(self.asked) - 1]}\n"

    @property
    def machine(self) -> BaseMachine:
        """Itself, as the helpers take a machine."""
        return cast("BaseMachine", self)


def test_a_units_property_is_asked_of_its_accounts_service_manager() -> None:
    stand_in = Answering("41")
    said = switched_node.user_unit(stand_in.machine, "alice", "tea.service", "MainPID")
    assert said == "41", f"the property as printed, its line end dropped, not {said!r}"
    assert stand_in.asked == [ASKED], f"one ask, of the account's own manager: {stand_in.asked}"


def test_a_switch_runs_the_named_system_s_own_switch_as_a_test_of_it() -> None:
    stand_in = Answering("/nix/store/slower-system", "")
    switched_node.switch_to(stand_in.machine, "slower")
    assert stand_in.asked == [
        "readlink -f /run/booted-system/specialisation/slower",
        "/nix/store/slower-system/bin/switch-to-configuration test",
    ], f"the system is found among the booted one's, and its own switch tests it: {stand_in.asked}"


def test_a_unit_still_its_first_process_passes() -> None:
    stand_in = Answering("41")
    switched_node.same_process(stand_in.machine, "alice", "tea.service", "41", "a switch")
    assert stand_in.asked == [ASKED], f"the process is asked once: {stand_in.asked}"


def test_a_unit_started_again_fails_saying_both_processes_and_since_when() -> None:
    stand_in = Answering("57")
    said = "^tea.service of alice was started again since a switch: process 41, then 57$"
    with pytest.raises(AssertionError, match=said):
        switched_node.same_process(stand_in.machine, "alice", "tea.service", "41", "a switch")
