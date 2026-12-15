"""Calls left with no summary are summed up by the model that has the memory for them.

call-summaries.nix, beside this, runs this through pytest inside the driver
(tests/lib/vm_pytest.py), and its opening comment says what the tests prove. The daemon is
started once for the module with four calls owed a summary, and each fixture lets the next
call's turn come, having said which model is short of memory for it.
"""

from __future__ import annotations

import json
import shlex
from dataclasses import dataclass
from datetime import timedelta
from typing import TYPE_CHECKING, Any

import pytest

if TYPE_CHECKING:
    from test_driver.machine import BaseMachine

SOCKET = "/run/user/1000/daemons/calls.sock"
# Where the stand-in for the shell's notices keeps each it's given.
TOLD = "/home/joel/told"
# How long the daemon has to answer, and to take a call up: it lets half a minute pass
# first and looks each half minute after (owed.rs), on a machine that may be busy.
ANSWERS_WITHIN = timedelta(minutes=1)
TAKEN_UP_WITHIN = timedelta(minutes=10)
# What a call's one file holds where its summary would be, as filed.rs has it, and an
# exchange short but worth a summary, as said.rs holds it.
PENDING = "No summary has been written yet."
SAID = (
    "**Me**, 0:00: Can we move the review to Thursday?\n\n"
    "**Others**, 0:04: Thursday morning works for everyone.\n\n"
    "**Me**, 0:09: Perfect, thank you so much.\n"
)
# What a summary says of itself, by the model that made it, as summary.rs has it.
BY_THE_LARGER = "These are the lines a language model on this laptop picked"
BY_THE_SMALLER = "These are the lines a smaller language model on this laptop picked"


@dataclass
class Desk:
    """Joel's account on the machine, with the calls he's owed a summary of."""

    machine: BaseMachine

    def run(self, command: str) -> str:
        """Run a command as Joel in his home, giving its output."""
        script = f"export XDG_RUNTIME_DIR=/run/user/1000; cd ~; {command}"
        return self.machine.succeed(f"su - joel -c {shlex.quote(script)}")

    def leave(self, name: str, title: str, minutes: int) -> None:
        """Leave a call that ended so many minutes ago written down with no summary."""
        ended = int(self.machine.succeed("date +%s%3N")) - minutes * 60_000
        meta = {"key": f"call:{name}", "title": title, "started": ended - 60_000, "ended": ended}
        file = f"# {title}\n\n## Summary\n\n{PENDING}\n\n## Transcript\n\n{SAID}"
        folder = f"Documents/Calls/{name}"
        self.run(
            f"mkdir -p -m 700 {folder};"
            f" printf %s {shlex.quote(json.dumps(meta))} > {folder}/meta.json;"
            f" printf %s {shlex.quote(file)} > {folder}/transcript.md"
        )

    def started(self, model: str, times: int) -> None:
        """Wait until that model's stand-in has started so many times."""
        counted = f"test $(grep -cx started {model}/summarizer-log) -eq {times}"
        self.machine.wait_until_succeeds(
            f"su - joel -c {shlex.quote(counted)}", timeout=TAKEN_UP_WITHIN
        )

    def told(self, heading: str) -> None:
        """Wait until a notice with that heading is raised."""
        self.machine.wait_until_succeeds(
            f"grep -qxF {shlex.quote(heading)} {TOLD}", timeout=ANSWERS_WITHIN
        )

    def summary(self, name: str) -> str | None:
        """Give the summary the daemon's record of that call holds, if any."""
        ask = json.dumps({"id": "list", "ask": "list", "kind": "call"})
        answer = self.run(f"echo {shlex.quote(ask)} | socat -t 5 - UNIX-CONNECT:{SOCKET}")
        records: list[dict[str, Any]] = json.loads(answer.splitlines()[0])["records"]
        [summary] = [record["summary"] for record in records if record["key"] == f"call:{name}"]
        return None if summary is None else str(summary)

    def journal(self) -> str:
        """Give what the daemon said."""
        return self.run("journalctl --user -u call-transcripts --no-pager")


@pytest.fixture(scope="module")
def desk(machine: BaseMachine, values: dict[str, Any]) -> Desk:
    """Boot with four calls owed a summary, the longest ended first, and start the daemon."""
    machine.wait_for_unit("multi-user.target")
    machine.succeed("loginctl enable-linger joel")
    machine.wait_for_unit("user@1000.service")
    desk = Desk(machine)
    # The daemon follows PipeWire for calls, and ends where there's none.
    desk.run("systemctl --user start pipewire.service")
    desk.run(f"systemd-run --user --unit=notices stand-in-notices {TOLD}")
    desk.run("mkdir larger smaller; mkfifo larger/gate smaller/gate")
    for name, minutes in [("retro", 40), ("planning", 30), ("standup", 20), ("sync", 10)]:
        desk.leave(name, name.capitalize(), minutes)
    desk.run(
        "systemd-run --user --unit=call-transcripts --setenv=PATH=/run/current-system/sw/bin"
        f" call-transcripts serve {SOCKET} {values['model']} {values['larger']}"
        f" {values['smaller']} $HOME/Documents/Calls"
    )
    machine.wait_until_succeeds(f"test -S {SOCKET}", timeout=ANSWERS_WITHIN)
    return desk


@pytest.fixture(scope="module")
def retro(desk: Desk) -> str | None:
    """Let the larger model sum the first call up, and have it short for the next."""
    try:
        desk.started("larger", 1)
        desk.run("touch larger/short; echo go > larger/gate")
        desk.told("Summary of Retro Is Ready")
    except Exception:
        print(desk.journal())
        raise
    return desk.summary("retro")


@pytest.fixture(scope="module")
def planning(desk: Desk, retro: str | None) -> str | None:
    """Let the smaller model sum the second call up, the larger with room for the next."""
    del retro
    try:
        desk.started("smaller", 1)
        desk.run("rm larger/short; echo go > smaller/gate")
        desk.told("Summary of Planning Is Ready")
    except Exception:
        print(desk.journal())
        raise
    return desk.summary("planning")


@pytest.fixture(scope="module")
def standup(desk: Desk, planning: str | None) -> str | None:
    """Let the larger model sum the third call up, and have both short for the last."""
    del planning
    try:
        # Once for the first call, once short for the second, and now.
        desk.started("larger", 3)
        desk.run("touch larger/short smaller/short; echo go > larger/gate")
        desk.told("Summary of Standup Is Ready")
    except Exception:
        print(desk.journal())
        raise
    return desk.summary("standup")


@pytest.fixture(scope="module")
def sync(desk: Desk, standup: str | None) -> str | None:
    """Wait for the last call's wait for memory to be said."""
    del standup
    try:
        desk.told("Summary of Sync Waits for Memory")
    except Exception:
        print(desk.journal())
        raise
    return desk.summary("sync")


def test_a_call_left_with_no_summary_is_taken_up_and_summed_up(
    desk: Desk, retro: str | None
) -> None:
    """A call written down with no summary is found in the book and summed up, asked by nothing."""
    assert retro is not None, "the call's record holds no summary"
    assert retro.startswith(BY_THE_LARGER), retro
    assert "move the review to Thursday" in retro, retro
    assert "call:retro is owed a summary, and is taken up" in desk.journal(), (
        "the daemon summed the call up without saying it took it up"
    )


def test_a_call_the_larger_model_has_no_memory_for_is_summed_up_by_the_smaller(
    desk: Desk, planning: str | None
) -> None:
    """Where the larger model's process ends short of memory, the smaller sums up and says so."""
    assert planning is not None, "the call's record holds no summary"
    assert planning.startswith(BY_THE_SMALLER), planning
    assert "move the review to Thursday" in planning, planning
    said = "the larger model has no memory to load into, no cache asked for, so the smaller"
    assert said in desk.journal(), "the daemon asked the smaller model without saying why"


def test_the_larger_model_sums_up_the_next_call_it_has_memory_for(standup: str | None) -> None:
    """Each call tries the larger model first, so its summary is the larger's once it has room."""
    assert standup is not None, "the call's record holds no summary"
    assert standup.startswith(BY_THE_LARGER), standup


def test_a_call_neither_model_has_memory_for_waits_and_says_so(
    desk: Desk, sync: str | None
) -> None:
    """With both models short of memory the call keeps no summary and is tried again later."""
    assert sync is None, f"a call no model had memory for holds a summary: {sync}"
    assert "summing up waits 5 min for memory, no cache asked for" in desk.journal(), (
        "the daemon doesn't say the call waits for memory"
    )
