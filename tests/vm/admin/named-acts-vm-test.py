"""The node's account does the machine's named acts as root with no password, and no more.

named-acts.nix, beside this, runs this through pytest inside the driver (tests/lib/vm_pytest.py).
The account the machine names runs an act's declared words, as its node would, outside any
session and with an empty environment: the act's command runs as root, once for each ask,
and an act that ran and failed fails the words. Another account is refused the same words,
and the node's account can neither start a unit no act names nor do anything to an act's
unit but start it. An act that says the account does it itself runs as that account and not
as root, says what it wrote to whoever asked, and is ended once it outlasts its seconds; one
of those that says it only reads leaves no file in the account's home or the machine's /tmp
and sees no network but its own loopback. One that takes a word and reaches a host is handed
the word whole, sees of the account's home only what it names, and is joined to port 443 of
that host and to nothing else: no other host, no other port, no plain page, and no network
but a loopback of its own. One that is fed reads what its asker hands it, behind that same
fence, and one that is not reads nothing of it. One that writes a folder of the account's home
finds it made, keeps each line it adds there from one run to the next and leaves nothing
beside it, and reads, in a file it can't change, what a command outside its fence said for it,
which read none of the act's input; where that command fails, the act's own never runs. Where
a link stands at that folder or on the way to it, the act says so, makes nothing and never runs.
"""

from __future__ import annotations

import shlex
from typing import TYPE_CHECKING, Any

import pytest

if TYPE_CHECKING:
    from test_driver.machine import BaseMachine

MARKS = "marks-the-machine"
# What timeout ends with where it ended what it ran.
ENDED = 124
# What an act says where a link stands at the folder it writes or on the way to it.
LINKED = (
    "this act writes kept/records under the account's home, and a link stands at that "
    "folder or on the way to it, so nothing was started: ask again once no link stands there\n"
)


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


def test_an_act_the_account_does_runs_as_it_and_says_what_it_wrote(
    up: BaseMachine, values: dict[str, Any]
) -> None:
    status, said = asked(up, "someone", values["says-who-runs-it"])
    assert (status, said) == (0, "someone\n")
    up.fail("systemctl cat mycelium-act-says-who-runs-it.service")


def test_an_act_the_account_does_is_ended_once_it_outlasts_its_seconds(
    up: BaseMachine, values: dict[str, Any]
) -> None:
    status, said = asked(up, "someone", values["outlasts-its-seconds"])
    assert status == ENDED, said


def test_an_act_that_says_it_only_reads_writes_nothing_that_lasts_and_sees_no_network(
    up: BaseMachine, values: dict[str, Any]
) -> None:
    status, said = asked(up, "someone", values["tries-to-write"])
    assert (status, said) == (0, "wrote in /tmp\nsees lo\n")
    up.fail("test -e /home/someone/written")
    up.fail("test -e /tmp/written")
    # The machine itself has more than a loopback, so the act's own view is what was read.
    assert "eth" in up.succeed("cat /proc/net/dev")


def test_an_act_that_reaches_a_host_is_joined_to_it_alone_and_sees_only_what_it_names(
    up: BaseMachine, values: dict[str, Any]
) -> None:
    up.wait_for_open_port(443)
    word = "https://pages.example/said?a=1&b=$HOME"
    status, said = asked(up, "someone", [*values["reaches-one-host"], word])
    assert (status, said.splitlines()) == (
        0,
        [
            f"handed {word}",
            "told http://127.0.0.1:3128 http://127.0.0.1:3128",
            "sees kept",
            "sees lo",
            "CONNECT pages.example:443: 200, a page",
            "CONNECT other.example:443: 403",
            "CONNECT pages.example:80: 403",
            "GET http://pages.example/said: 403",
        ],
    )
    # The other host answers anything not fenced, so the refusal was the way out's.
    up.succeed("(exec 3<>/dev/tcp/other.example/443)")
    assert up.succeed("cat /home/someone/hidden") == "unseen\n"


def test_an_act_that_is_fed_reads_its_askers_input_and_any_other_reads_none(
    up: BaseMachine, values: dict[str, Any]
) -> None:
    def fed(act: str) -> tuple[int, str]:
        words = shlex.join(values[act])
        return up.execute(f"cd / && printf 'a review' | runuser -u someone -- env -i {words} 2>&1")

    assert fed("counts-its-input") == (0, "8\n")
    assert fed("counts-no-input") == (0, "0\n")


def test_an_act_that_writes_a_folder_keeps_what_it_wrote_there_and_reads_what_it_was_told(
    up: BaseMachine, values: dict[str, Any]
) -> None:
    words, laid = shlex.join(values["keeps-a-record"]), "/run/mycelium-act"
    asks = f"cd / && printf 'a review\\n' | runuser -u someone -- env -i {words} 2>&1"
    told = f"told {laid}/WHAT_HOME_HIDES unseen\ntold {laid}/WHAT_IT_WAS_FED 0\n"
    up.fail("test -e /home/someone/kept")
    for _ in range(2):
        said = up.succeed(asks)
        assert said == f"{told}fed a review\nwrote its record\nwrote beside it\n"
    assert up.succeed("cat /home/someone/kept/records/said") == "a line\na line\n"
    assert up.succeed("stat --format=%U /home/someone/kept/records") == "someone\n"
    up.succeed(f"! test -e /home/someone/beside && ! test -e {laid}")


@pytest.mark.parametrize(
    ("link", "unmade"), [("kept/records", "seen/said"), ("kept", "seen/records")]
)
def test_an_act_never_runs_where_a_link_stands_at_or_before_a_folder_it_writes(
    up: BaseMachine, values: dict[str, Any], link: str, unmade: str
) -> None:
    home, words = "/home/someone", shlex.join(values["keeps-a-record"])
    up.succeed(f"rm -rf {home}/kept && runuser -u someone -- mkdir -p {home}/{link}")
    up.succeed(f"rmdir {home}/{link} && runuser -u someone -- ln -s {home}/seen {home}/{link}")
    status, said = up.execute(f"cd / && runuser -u someone -- env -i {words} 2>&1 </dev/null")
    assert (status, said) == (1, LINKED)
    up.succeed(f"! test -e {home}/{unmade} && rm -rf {home}/kept")


def test_an_act_told_by_a_command_that_fails_never_runs(
    up: BaseMachine, values: dict[str, Any]
) -> None:
    status, said = asked(up, "someone", values["is-told-nothing"])
    assert (status, said) == (1, "")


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
