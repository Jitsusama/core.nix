"""Calls left with no summary are summed up by the model that has the memory for them.

call-summaries.nix, beside this, runs this through pytest inside the driver
(tests/lib/vm_pytest.py), and its opening comment says what the tests prove. The daemon is
started once for the module with five calls owed a summary, and each fixture lets the next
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
# How long a model has to be started for the next call, or for the call the other was short
# for: under the five minutes a call short of memory waits (summarizer.rs), so a start
# within it is one no wait came before.
AT_ONCE = timedelta(minutes=2)
# Where each model's program is told to keep what it compiles, as the service tells them.
CACHE = {"larger": "/home/joel/.cache/gemma", "smaller": "/home/joel/.cache/gemma-smaller"}
# The socket the service names, where root makes the larger model's room; nothing listens
# at it here, and neither stand-in asks it.
ROOM = "/run/summarizer-room.sock"
# What a model's process ends with where it's short of memory, as ask.rs has them.
SHORT_OF_MEMORY = 75
ASKS_SPENT = 69
# How often each model's program is started over the five calls: the larger for each of the
# first four and not for the last, though it has room again by then; the smaller for the
# second and the fourth, and short for the last.
LARGER_STARTS = 4
SMALLER_STARTS = 3
# What a call's one file holds where its summary would be, as filed.rs has it, and an
# exchange short but worth a summary, as said.rs holds it.
PENDING = "No summary has been written yet."
SAID = (
    "**Me**, 0:00: Can we move the review to Thursday?\n\n"
    "**Others**, 0:04: Thursday morning works for everyone.\n\n"
    "**Me**, 0:09: Perfect, thank you so much.\n"
)
# What the daemon says where a call's summary waits for a model's next look.
WAITS = "summing up waits 5 min for memory, no cache asked for"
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

    def started(self, model: str, times: int, within: timedelta = AT_ONCE) -> None:
        """Wait until that model's stand-in has started so many times."""
        counted = f"test $(grep -cx started {model}/summarizer-log) -eq {times}"
        self.machine.wait_until_succeeds(f"su - joel -c {shlex.quote(counted)}", timeout=within)

    def starts(self, model: str) -> int:
        """Give how many times that model's stand-in has started."""
        return int(self.run(f"grep -cx started {model}/summarizer-log"))

    def short(self, model: str, code: int | None) -> None:
        """Have that model's stand-in end with that code from its next start, or run."""
        self.run(f"rm -f {model}/short" if code is None else f"echo {code} > {model}/short")

    def go(self, model: str) -> None:
        """Let that model's stand-in, started and holding its first answer, sum up."""
        self.run(f"echo go > {model}/gate")

    def told(self, heading: str) -> None:
        """Wait until a notice with that heading is raised."""
        self.machine.wait_until_succeeds(
            f"grep -qxF {shlex.quote(heading)} {TOLD}", timeout=ANSWERS_WITHIN
        )

    def says(self, words: str) -> None:
        """Wait until the daemon has said those words."""
        journal = "journalctl --user -u call-transcripts --no-pager"
        said = f"export XDG_RUNTIME_DIR=/run/user/1000; {journal} | grep -qF {shlex.quote(words)}"
        self.machine.wait_until_succeeds(
            f"su - joel -c {shlex.quote(said)}", timeout=ANSWERS_WITHIN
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
    """Boot with five calls owed a summary, the longest ended first, and start the daemon."""
    machine.wait_for_unit("multi-user.target")
    machine.succeed("loginctl enable-linger joel")
    machine.wait_for_unit("user@1000.service")
    desk = Desk(machine)
    # The daemon follows PipeWire for calls, and ends where there's none.
    desk.run("systemctl --user start pipewire.service")
    desk.run(f"systemd-run --user --unit=notices stand-in-notices {TOLD}")
    desk.run("mkdir larger smaller; mkfifo larger/gate smaller/gate")
    for at, name in enumerate(["review", "sync", "standup", "planning", "retro"], start=1):
        desk.leave(name, name.capitalize(), 10 * at)
    desk.run(
        "systemd-run --user --unit=call-transcripts --setenv=PATH=/run/current-system/sw/bin"
        f" --setenv=SUMMARIZER_CACHE={CACHE['larger']}"
        f" --setenv=SUMMARIZER_SMALLER_CACHE={CACHE['smaller']}"
        f" --setenv=SUMMARIZER_ROOM={ROOM}"
        f" call-transcripts serve {SOCKET} {values['model']} {values['larger']}"
        f" {values['smaller']} $HOME/Documents/Calls"
    )
    machine.wait_until_succeeds(f"test -S {SOCKET}", timeout=ANSWERS_WITHIN)
    return desk


@pytest.fixture(scope="module")
def retro(desk: Desk) -> str | None:
    """Let the larger model sum the first call up, and have it short for the next."""
    try:
        desk.started("larger", 1, TAKEN_UP_WITHIN)
        desk.short("larger", SHORT_OF_MEMORY)
        desk.go("larger")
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
        desk.short("larger", None)
        desk.go("smaller")
        desk.told("Summary of Planning Is Ready")
    except Exception:
        print(desk.journal())
        raise
    return desk.summary("planning")


@pytest.fixture(scope="module")
def standup(desk: Desk, planning: str | None) -> str | None:
    """Let the larger model sum the third call up, and have its asks spent for the next."""
    del planning
    try:
        # Once for the first call, once short for the second, and now.
        desk.started("larger", 3)
        desk.short("larger", ASKS_SPENT)
        desk.go("larger")
        desk.told("Summary of Standup Is Ready")
    except Exception:
        print(desk.journal())
        raise
    return desk.summary("standup")


@pytest.fixture(scope="module")
def sync(desk: Desk, standup: str | None) -> str | None:
    """Let the smaller model sum the fourth call up, and have it short for the last."""
    del standup
    try:
        desk.started("smaller", 2)
        # The larger has room again, which only a model that's asked finds.
        desk.short("larger", None)
        desk.short("smaller", SHORT_OF_MEMORY)
        desk.go("smaller")
        desk.told("Summary of Sync Is Ready")
    except Exception:
        print(desk.journal())
        raise
    return desk.summary("sync")


@pytest.fixture(scope="module")
def review(desk: Desk, sync: str | None) -> str | None:
    """Wait for the last call's wait for memory to be said in the journal."""
    del sync
    try:
        desk.says(WAITS)
    except Exception:
        print(desk.journal())
        raise
    return desk.summary("review")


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
    assert desk.run("cat larger/summarizer-cache") == CACHE["larger"]
    assert desk.run("cat larger/summarizer-room") == ROOM


def test_a_call_the_larger_model_has_no_memory_for_is_summed_up_by_the_smaller(
    desk: Desk, planning: str | None
) -> None:
    """Where the larger model's process ends short of memory, the smaller sums up and says so."""
    assert planning is not None, "the call's record holds no summary"
    assert planning.startswith(BY_THE_SMALLER), planning
    assert "move the review to Thursday" in planning, planning
    said = "the larger model has no memory to load into, no cache asked for, so the call goes"
    assert said in desk.journal(), "the daemon turned to the smaller model without saying why"
    # The smaller's program is the service's own around a stand-in, which gives it a cache
    # folder of its own, since a load lets go of whatever else its folder holds, and tells
    # it of no room, since the room root makes is the larger model's.
    assert desk.run("cat smaller/summarizer-cache") == CACHE["smaller"]
    assert not desk.run("cat smaller/summarizer-room"), (
        "the smaller model's program was told of the room root makes for the larger"
    )


def test_the_larger_model_sums_up_the_next_call_it_has_memory_for(standup: str | None) -> None:
    """Each call tries the larger model first, so its summary is the larger's once it has room."""
    assert standup is not None, "the call's record holds no summary"
    assert standup.startswith(BY_THE_LARGER), standup


def test_a_round_of_asks_that_left_the_larger_model_short_sends_the_call_to_the_smaller(
    desk: Desk, sync: str | None
) -> None:
    """A larger model whose asks for cache were spent is short of memory as one that asked none."""
    assert sync is not None, "the call's record holds no summary"
    assert sync.startswith(BY_THE_SMALLER), sync
    said = "a round of asks for cache having left it short, so the call goes to the smaller"
    assert said in desk.journal(), "the daemon turned to the smaller model without saying why"


def test_a_call_neither_model_has_memory_for_waits_and_asks_the_larger_no_new_round(
    desk: Desk, review: str | None
) -> None:
    """The call after a round of asks goes to the smaller alone, and waits where that's short."""
    assert review is None, f"a call no model had memory for holds a summary: {review}"
    assert desk.starts("larger") == LARGER_STARTS
    assert desk.starts("smaller") == SMALLER_STARTS
    # Said once: a call that waited out no rest would be summed up again and again.
    [_, its_own] = desk.journal().split("summing up call:review")
    assert "the larger model is asked no more for" in its_own, (
        "the daemon doesn't say the larger model is in its rest"
    )
    assert WAITS in its_own, (
        "the daemon doesn't say the call waits for the smaller model's next look"
    )
    # A first wait is over in minutes more often than not, so no notice says it: one comes
    # once the call's rests for memory come to half an hour (summarizer.rs's cases).
    assert "Waits for Memory" not in desk.run(f"cat {TOLD}"), (
        "a wait one look old was said in a notice"
    )
