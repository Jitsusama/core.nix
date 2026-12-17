"""A machine built from core's outputs alone runs the mycelium, the harness and the portal.

core-alone.nix, beside this, runs this through pytest inside the driver
(tests/lib/vm_pytest.py), and says what stands in for a network and a model. The machine is
examples/in-a-realm.nix. Its account's units start with it. pi is run once for one answer,
which is the harness's first start there. Then one cell is begun by a sprout, as its person
begins one from a terminal, and every test but the node's own reads that cell: the sprout's
answer, the model it asked, the agents daemon's records and the portal's window. The portal
then begins a second cell itself, for words typed to it.
"""

from __future__ import annotations

import datetime as dt
import json
import re
import shlex
from typing import TYPE_CHECKING, Any

import pytest
from vm_helpers import as_account

if TYPE_CHECKING:
    from collections.abc import Iterator

    from test_driver.machine import BaseMachine

REALM = "personal"
SOCKET = f"/run/user/1000/mycelium/{REALM}.sock"
AGENTS = "/run/user/1000/daemons/agents.sock"
# A machine with one account's units to start has started them well inside this.
STARTING = dt.timedelta(minutes=3)
# The harness's first start reads every file of it, which pi's loader keeps for the starts
# after: 87 s on four cores a busy host shares, and past two minutes on a busier one.
FIRST = dt.timedelta(minutes=6)
# A pi with the whole harness is ready 40 s after it starts once its loader has kept it, and
# the node answers a sprout only once its session is present: 51 s on such a host.
BEGINNING = dt.timedelta(minutes=5)
# What follows a session being present comes within seconds of it: its quest, its first turn,
# the daemon's record of it, a window's next drawing.
FOLLOWING = dt.timedelta(minutes=2)
# What the cell is asked to do, and the name its quest takes from that.
WORDS = "say where the reef lies"
NAMED = "Say where the reef lies"
# What the harness names the cell the portal begins for the words typed to it.
BEGUN = "Count the kelp"
# The repository the cell begins in, as the node names it among its places.
PLACE = "~/src/reef"
# The terminal the portal runs in: a server of tmux's own, so no other is met.
TMUX = "tmux -L portal"


def asks(command: str) -> str:
    """Give the command that runs one as the account, for a wait to run again and again."""
    return "su - joel -c " + shlex.quote(f"export XDG_RUNTIME_DIR=/run/user/1000; cd ~; {command}")


def daemon_said(machine: BaseMachine, values: dict[str, Any], kind: str) -> list[dict[str, Any]]:
    """Give the agents daemon's records of one kind, asked as the launcher asks them."""
    ask = shlex.quote(json.dumps({"id": 2, "ask": "list", "kind": kind}))
    answer = json.loads(as_account(machine, f"{values['node']} {values['ask']} {AGENTS} {ask}"))
    records = answer.get("records")
    assert isinstance(records, list), f"the agents daemon listed no {kind} records: {answer}"
    return records


def shown(machine: BaseMachine) -> str:
    """Give what the portal's terminal shows."""
    return as_account(machine, f"{TMUX} capture-pane -p -t portal")


def typed(machine: BaseMachine, text: str, *keys: str) -> None:
    """Type text into the portal's terminal as it is written, then press the keys named."""
    if text:
        as_account(machine, f"{TMUX} send-keys -t portal -l {shlex.quote(text)}")
    for key in keys:
        as_account(machine, f"{TMUX} send-keys -t portal {key}")


@pytest.fixture(scope="module")
def account(machine: BaseMachine) -> BaseMachine:
    """Give the machine once its account's units are up and its node's socket stands."""
    machine.wait_for_unit("multi-user.target")
    machine.wait_for_unit("home-manager-joel.service")
    machine.wait_until_succeeds(f"test -S {SOCKET}", timeout=STARTING)
    return machine


@pytest.fixture(scope="module")
def answered(account: BaseMachine, values: dict[str, Any]) -> str:
    """Run pi once for one answer in a repository of the account's, and give what it printed.

    It is the harness's first start, so the cell begun after starts on what pi's loader kept
    of it: the node ends a sprout whose session isn't present in two minutes, and a first
    start on a busy host is longer than that.
    """
    account.wait_for_open_port(values["port"], timeout=STARTING)
    bound = int(FIRST.total_seconds())
    return as_account(
        account,
        "mkdir -p src && git init -q src/reef && cd src/reef"
        f" && PI_OFFLINE=1 PI_SKIP_VERSION_CHECK=1 timeout {bound} pi -p 'say ok' < /dev/null",
    )


@pytest.fixture(scope="module")
def started(account: BaseMachine, answered: str) -> dict[str, Any]:
    """Begin a cell by a sprout in that repository, and give what the node answered."""
    assert answered, "pi printed nothing at the harness's first start"
    bound = int(BEGINNING.total_seconds())
    said = as_account(
        account,
        f"cd src/reef && timeout {bound} mycelium sprout --on alone -o json -- {WORDS}",
    )
    answers = [line for line in said.splitlines() if line.startswith("{")]
    assert answers, f"the sprout answered no line of JSON: {said!r}"
    answer = json.loads(answers[-1])
    began = answer.get("Ok", {}).get("Started")
    assert isinstance(began, dict), f"the sprout began nothing: {answer}"
    return began


@pytest.fixture
def portal(account: BaseMachine, started: dict[str, Any]) -> Iterator[BaseMachine]:
    """Open the portal in a terminal on the cell the sprout began, and close it after."""
    as_account(
        account, f"{TMUX} new-session -d -s portal -x 140 -y 40 'portal {started['address']}'"
    )
    try:
        yield account
    finally:
        print("the portal's terminal showed, last:\n" + shown(account))
        print(account.succeed("journalctl -t portal --no-pager | tail -n 20"))
        as_account(account, f"{TMUX} kill-server")


def test_the_node_answers_for_its_realm_and_machine(account: BaseMachine) -> None:
    """The node of the realm the machine names starts with its account and answers for it."""
    health = json.loads(as_account(account, "mycelium health"))
    assert health.get("realm") == REALM, f"the node answers for another realm: {health}"
    machines = json.loads(as_account(account, "mycelium machines"))
    names = [machine["name"] for machine in machines.get("Ok", {}).get("Machines", [])]
    assert names == ["alone"], f"the node knows these machines, not this one alone: {machines}"


def test_a_sprout_begins_a_session_and_says_its_address(
    account: BaseMachine, started: dict[str, Any]
) -> None:
    """A sprout begins a session on the machine, held there, and says the address it has."""
    assert started.get("machine") == "alone", f"the cell began on another machine: {started}"
    assert started.get("folder") == "/home/joel/src/reef", f"it began elsewhere: {started}"
    address = started.get("address", "")
    assert re.fullmatch(r"[0-9A-Z]{6,8}", address), f"the sprout said no address: {started}"
    sessions = json.loads(as_account(account, "mycelium sessions"))["Ok"]["Sessions"]
    present = [session for session in sessions if session.get("address") == address]
    assert present, f"the node holds no session of the address the sprout said: {sessions}"
    assert present[0].get("state") != "ended", f"the session ended at once: {present[0]}"
    assert started["held"] in as_account(account, "mycelium holds"), "no hold runs it"


def test_the_harness_starts_a_session_on_the_model_it_is_given(
    account: BaseMachine, answered: str, started: dict[str, Any], values: dict[str, Any]
) -> None:
    """Pi answers with what the model said, and a cell's session is the harness's own."""
    assert answered.strip().splitlines()[-1] == "ok", f"pi printed {answered!r}, not the answer"
    assert started, "no cell began"
    # The harness's quest workflow names the cell for the words it was asked with.
    account.wait_until_succeeds(
        asks(f"mycelium cells | grep -F {shlex.quote(NAMED)}"),
        timeout=FOLLOWING,
    )
    account.wait_until_succeeds(
        f"grep -F {shlex.quote(WORDS)} {values['asked']}", timeout=FOLLOWING
    )
    turns = [json.loads(line) for line in account.succeed(f"cat {values['asked']}").splitlines()]
    settings = json.loads(as_account(account, "cat ~/.pi/agent/settings.json"))
    # Among them, since the harness asks lighter models of the same provider beside its turns.
    models = {turn["model"] for turn in turns}
    assert settings["defaultModel"] in models, f"it asked {models}, not the model core sets"


def test_the_agents_daemon_lists_that_session_from_the_node(
    account: BaseMachine, started: dict[str, Any], values: dict[str, Any]
) -> None:
    """The daemon the launcher's Agents place reads holds the cell, read from this node."""
    address = started["address"]
    ask = shlex.quote(json.dumps({"id": 2, "ask": "list", "kind": "agent-cell"}))
    account.wait_until_succeeds(
        asks(f"{values['node']} {values['ask']} {AGENTS} {ask} | grep -F {address}"),
        timeout=FOLLOWING,
    )
    cells = {record.get("cell"): record for record in daemon_said(account, values, "agent-cell")}
    assert address in cells, f"the daemon holds no cell of that address: {cells}"
    goes = cells[address].get("goes")
    assert goes, f"the daemon's cell goes to no row: {cells[address]}"
    rows = [record.get("key") for record in daemon_said(account, values, "row")]
    assert f"row:agents:{goes}" in rows, f"the daemon made no row for {goes}: {rows}"
    started_with = account.succeed("systemctl --user -M joel@ show agents.service -p ExecStart")
    assert f"--node {SOCKET}" in started_with, f"the daemon reads another node: {started_with}"


def test_the_portal_opens_that_cell_begins_new_work_and_lists_both(
    portal: BaseMachine,
) -> None:
    """The portal opens the cell, offers the node's places, begins new work and lists both."""
    said = "journalctl -t portal --no-pager | grep -F"
    # It opens on the address the sprout said, which the session leaves for its quest's a
    # moment after it is present: the portal follows it there and shows it by its name, which
    # it says as it opens or as it follows, whichever came first.
    portal.wait_until_succeeds(f"{said} 'opened on'", timeout=FOLLOWING)
    portal.wait_until_succeeds(f"{said} {shlex.quote(f'({NAMED})')}", timeout=FOLLOWING)
    # New work asked with its place to be named: the line asks where, and Tab writes on it
    # the first place the node lists.
    typed(portal, ":Sprout! count the kelp", "Enter")
    portal.wait_until_succeeds(f"{said} 'it needs a place'", timeout=FOLLOWING)
    typed(portal, "", "Tab")
    portal.wait_until_succeeds(
        asks(f"{TMUX} capture-pane -p -t portal | grep -F {shlex.quote(PLACE)}"),
        timeout=FOLLOWING,
    )
    typed(portal, "", "Escape")
    # New work asked with no place named: this realm has no cloud machine and no provider of
    # one, so the portal asks again with no need for one and the work begins on this machine.
    typed(portal, ":Sprout count the kelp", "Enter")
    portal.wait_until_succeeds(f"{said} 'with no need for a cloud machine'", timeout=FOLLOWING)
    portal.wait_until_succeeds(
        f"{said} 'new work asked' | grep -E 'before is [0-9A-Z]+ on alone'", timeout=BEGINNING
    )
    portal.wait_until_succeeds(
        asks(f"mycelium cells | grep -F {shlex.quote(BEGUN)}"), timeout=FOLLOWING
    )
    typed(portal, ":ls", "Enter")
    portal.wait_until_succeeds(f"{said} 'a list opened: Buffers'", timeout=FOLLOWING)
    listed = shown(portal)
    assert "Buffers" in listed, f"the portal shows no list of its cells: {listed}"
    for name in (NAMED, BEGUN):
        assert name in listed, f"the portal's list holds no cell named {name}: {listed}"
