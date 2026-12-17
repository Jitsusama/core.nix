"""A switch that changes a realm's kit reaches a session its node holds, restarting nothing.

switch-lays-a-node-s-kit.nix, beside this, runs this through pytest inside the driver
(tests/lib/vm_pytest.py). The machine's node is given its kit by the link the system lays among
the account's packages, and must say it carries the kit that link leads to, which it does only
where no account but root could repoint a step of the way. A session the node then holds looks
for a tool the booted system's kit lacks; the machine's second system only adds that tool. Once
switched to, the session must find the tool through the link, the node the same process it was.
The node's start roots the kit its link led to then in its state folder, and that root must go
on leading to that kit after the switch, since the node goes on naming it to its runs.
The tests need no value from Nix.
"""

from __future__ import annotations

import datetime as dt
import shlex
from typing import TYPE_CHECKING

import pytest
from switched_node import same_process, switch_to, user_unit
from vm_helpers import as_account

if TYPE_CHECKING:
    from test_driver.machine import BaseMachine

# The account's node, as its service manager names it.
NODE = ("someone", "mycelium.service")
# Where the system lays the link to the home realm's kit, and its tools.
LINK = "/etc/profiles/per-user/someone/share/mycelium/kits/home"
TOOLS = f"{LINK}/bin"
JOURNAL = "journalctl _UID=1000 --no-pager"
# What the node's journal says of a kit it carries. The dot stands for the line's apostrophe,
# which the quotes of a command to the machine can't hold.
CARRIED = "puts the realm.s kit at /nix/store/[a-z0-9]{32}-mycelium-kit-home first on each path"
# What the session the node holds runs: it says the path it was started with, then looks each
# second, for five minutes at most, for the tool only the second system's kit holds, and says
# where it found it.
HOME = "/home/someone"
LOOKS = f"{HOME}/looks.sh"
STARTED_WITH = f"{HOME}/started-with"
FOUND = f"{HOME}/found"
# Where the node's start roots the kit its link leads to then.
ROOT = f"{HOME}/.local/state/mycelium/mycelium.kit"
LOOKING = f"""\
echo "$PATH" > {STARTED_WITH}.new
mv {STARTED_WITH}.new {STARTED_WITH}
looked=0
until found=$(command -v hello); do
  looked=$((looked + 1))
  [ "$looked" -lt 300 ] || exit 1
  sleep 1
done
echo "$found" > {FOUND}.new
mv {FOUND}.new {FOUND}
"""
# A machine with one account's node to start has started it well inside this.
STARTING = dt.timedelta(minutes=3)
# A node says the kit it carries as it starts; a busy builder's VM is given some more.
SAID_WITHIN = dt.timedelta(seconds=30)
# A session asked of a node that runs has begun its program well inside this.
BEGUN_WITHIN = dt.timedelta(minutes=1)
# The session looks again each second; a busy builder's VM is given some more.
FOUND_WITHIN = dt.timedelta(seconds=30)


def given_the_link(machine: BaseMachine) -> None:
    """Fail where someone's node isn't given its kit by the system's link."""
    words = user_unit(machine, *NODE, "ExecStart")
    assert f"--kit {LINK} " in words, (
        f"the node isn't given its kit by the system's link at {LINK}: {words}"
    )


def carries(machine: BaseMachine) -> None:
    """Fail where someone's node doesn't say it carries a kit of the store, with what it says."""
    try:
        machine.wait_until_succeeds(f"{JOURNAL} | grep -E '{CARRIED}'", timeout=SAID_WITHIN)
    except Exception as late:
        says = machine.execute(f"{JOURNAL} | grep -E 'kit' | tail -n 20")[1].strip()
        message = f"the node given {LINK} says it carries no kit of the store; it says: {says}"
        raise AssertionError(message) from late


def kit(machine: BaseMachine) -> str:
    """Give the folder the system's link to the kit leads to now."""
    return machine.succeed(f"readlink -f {LINK}").strip()


def kept(machine: BaseMachine) -> str:
    """Give the folder the store keeps for the node by the root its start laid, or say none."""
    lines = machine.succeed("nix-store --gc --print-roots").splitlines()
    # Each line is a root, which one store's command quotes and another's doesn't, then what
    # it keeps. Only the account's own are worth saying where the node's isn't among them.
    roots = {root.strip('"'): held for root, _, held in (line.partition(" -> ") for line in lines)}
    ours = {root: held for root, held in roots.items() if root.startswith(HOME)}
    assert ROOT in roots, f"the node's start laid no root at {ROOT} that the store knows: {ours}"
    return roots[ROOT]


@pytest.fixture(scope="module")
def started(machine: BaseMachine) -> BaseMachine:
    """Give the machine once the account's setup is done and its node runs."""
    machine.wait_for_unit("multi-user.target")
    machine.wait_for_unit("home-manager-someone.service")
    machine.wait_until_succeeds(
        "systemctl --user -M someone@ is-active mycelium.service", timeout=STARTING
    )
    return machine


def test_the_node_carries_the_kit_the_system_s_link_leads_to(started: BaseMachine) -> None:
    """The node is given the link, and says it carries the kit in the store it leads to."""
    machine = started
    given_the_link(machine)
    carries(machine)
    leads_to = kit(machine)
    assert leads_to.startswith("/nix/store/"), f"the link leads out of the store, to {leads_to}"
    assert leads_to.endswith("-mycelium-kit-home"), f"the link leads to no kit: {leads_to}"
    rooted = kept(machine)
    assert rooted == leads_to, f"the node's start rooted {rooted}, not the kit {leads_to}"


def test_a_switch_s_kit_reaches_a_session_the_node_holds(started: BaseMachine) -> None:
    """A session begun before the switch finds the switch's tool, the node the same process."""
    machine = started
    given_the_link(machine)
    carries(machine)
    first = user_unit(machine, *NODE, "MainPID")
    before = kit(machine)
    machine.fail(f"test -e {TOOLS}/hello")
    as_account(
        machine,
        f"printf %s {shlex.quote(LOOKING)} > {LOOKS} && mycelium start --realm home -- sh {LOOKS}",
        account="someone",
    )
    machine.wait_until_succeeds(f"test -s {STARTED_WITH}", timeout=BEGUN_WITHIN)
    path = machine.succeed(f"cat {STARTED_WITH}").strip().split(":")
    assert TOOLS in path, f"the session wasn't told its kit by the system's link: {path}"
    assert f"{before}/bin" not in path, f"the session was told the kit's own folder too: {path}"
    machine.fail(f"test -e {FOUND}")

    switch_to(machine, "more")

    same_process(machine, *NODE, first, "the switch to a kit with a tool more")
    after = kit(machine)
    assert after != before, f"the switch left the link leading to the kit it did: {after}"
    rooted = kept(machine)
    assert rooted == before, f"the kit the node started with, {before}, is kept no more: {rooted}"
    machine.succeed(f"test -x {TOOLS}/hello")
    machine.wait_until_succeeds(f"test -s {FOUND}", timeout=FOUND_WITHIN)
    found = machine.succeed(f"cat {FOUND}").strip()
    assert found == f"{TOOLS}/hello", f"the session found the tool elsewhere: {found}"
    running = user_unit(machine, *NODE, "ActiveState")
    assert running == "active", f"the node is {running} after the switch, not running"
    same_process(machine, *NODE, first, "its session found the switch's tool")
