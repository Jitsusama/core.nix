"""A made machine's session carries itself to the machine beside it while their maker is stopped.

default.nix, beside this, runs this through pytest inside the driver (tests/lib/vm_pytest.py),
and says which machines boot and what stands in for a cloud, a machine's repository and pi.
The tests run in the order written, each from where the one before left the machines: kestrel
links to skiff and tern, which it made, and passes each the other's way; it gives skiff a
quest and starts a session on it; kestrel is shut down; the session asks its own carry to
tern; tern starts it; the handover and the quest's record are tern's; and skiff reads the
session as running there. Kestrel is touched by no test after the one that stops it: the
driver would boot a machine it is asked anything of.
"""

from __future__ import annotations

import contextlib
import datetime as dt
import json
import shlex
from typing import TYPE_CHECKING, Any, NamedTuple

import pytest
from vm_helpers import as_account

if TYPE_CHECKING:
    from collections.abc import Iterator

    from test_driver.driver import Driver
    from test_driver.machine import BaseMachine

NODE = "systemctl --user --machine=mycelium@ is-active mycelium-node.service"
MAKER = "systemctl --user --machine=maker@ is-active mycelium-node.service"
# What the node's account said, the node and each link's end among it.
SAID = "journalctl _UID=1000 -o cat --no-pager"
# A machine with a few units of root's to run and one account's node to start has started
# them well inside this, on a host busy with other tests.
STARTING = dt.timedelta(minutes=4)
# A node whose dial was refused, as one that came before the far machine kept its key is,
# dials again five minutes on, so two such waits fit in this.
LINKING = dt.timedelta(minutes=12)
# What follows a thing already asked comes within seconds of it.
FOLLOWING = dt.timedelta(minutes=2)
# The worker account, which sessions run as on a made machine.
WORKER = 1001
# The quest's README, which says the quest is the realm's.
README = "---\nrealm: made\n---\n# Carried\n"


class Rig(NamedTuple):
    """The three machines, the one that made the other two first, and the stand-ins' records."""

    kestrel: BaseMachine
    skiff: BaseMachine
    tern: BaseMachine
    records: str


@pytest.fixture(autouse=True)
def in_turn(request: pytest.FixtureRequest) -> None:
    """Skip a test once one before it failed, since each starts where the last one ended."""
    if request.session.testsfailed:
        pytest.skip("a test before this one failed, and this one starts where that one ended")


def shows(machine: BaseMachine, records: str) -> None:
    """Print what a made machine's node said and what its stand-ins kept and said."""
    stand_ins = f"ls -la {records}; tail -n 50 {records}/session.said"
    print(machine.execute(f"set +e; {SAID} | tail -n 300; {stand_ins}")[1])


@contextlib.contextmanager
def shown(rig: Rig) -> Iterator[None]:
    """Say what the machines show where what is inside fails, kestrel only while it runs."""
    try:
        yield
    except BaseException:
        if rig.kestrel.is_up():
            print(rig.kestrel.execute(f"{SAID} | tail -n 300")[1])
        shows(rig.skiff, rig.records)
        shows(rig.tern, rig.records)
        raise


def says(machine: BaseMachine, words: str, within: dt.timedelta) -> None:
    """Wait for the node's account on a machine to have said these words."""
    machine.wait_until_succeeds(f"{SAID} | grep -qF -- {shlex.quote(words)}", timeout=within)


def kept(machine: BaseMachine, file: str, within: dt.timedelta) -> dict[str, Any]:
    """Wait for a file of JSON on a machine and give what it holds."""
    machine.wait_until_succeeds(f"test -s {file}", timeout=within)
    held: dict[str, Any] = json.loads(machine.succeed(f"cat {file}"))
    return held


def lines(machine: BaseMachine, file: str, within: dt.timedelta) -> list[dict[str, Any]]:
    """Wait for a file of JSON lines on a machine and give each line."""
    machine.wait_until_succeeds(f"test -s {file}", timeout=within)
    return [json.loads(line) for line in machine.succeed(f"cat {file}").splitlines() if line]


def unreached(worker: BaseMachine, values: dict[str, Any]) -> None:
    """Fail unless kestrel answers a made machine at neither of its addresses."""
    for address in ("kestrel", values["inner"]["kestrel"]):
        worker.fail(f"ping -c 1 -W 2 {address}")


@pytest.fixture(scope="module")
def rig(driver: Driver, machines: dict[str, BaseMachine], values: dict[str, Any]) -> Rig:
    """Give the three machines once each one's node runs."""
    driver.start_all()
    rig = Rig(machines["kestrel"], machines["skiff"], machines["tern"], values["records"])
    with shown(rig):
        for made in (rig.skiff, rig.tern):
            made.wait_for_unit("multi-user.target")
            made.wait_for_unit("node-keys.service")
            made.wait_for_unit("node-said.service")
            made.wait_for_unit("link-key-laid.service")
            made.wait_until_succeeds(NODE, timeout=STARTING)
        rig.kestrel.wait_for_unit("multi-user.target")
        rig.kestrel.wait_until_succeeds(MAKER, timeout=STARTING)
    return rig


def test_kestrel_links_to_the_two_it_made_and_each_is_told_the_others_way(
    rig: Rig, values: dict[str, Any]
) -> None:
    """Kestrel links to skiff and tern, and each of them hears the other by the way it passed."""
    realm = values["realm"]
    with shown(rig):
        for made, other in ((rig.skiff, "tern"), (rig.tern, "skiff")):
            way = f"mycelium@{values['inner'][other]}"
            made.wait_until_succeeds(
                f"grep -qF {way} /var/lib/mycelium-ways/ssh-file", timeout=LINKING
            )
            # The link the two made machines hold themselves, by that way.
            says(made, f"this machine and {other} each declare themselves a worker", LINKING)
        said = as_account(rig.kestrel, f"mycelium --realm {realm} machines", account="maker")
        names = [one["name"] for one in json.loads(said).get("Ok", {}).get("Machines", [])]
        assert {"skiff", "tern"} <= set(names), f"kestrel knows not both it made: {said}"


def test_kestrel_gives_skiff_a_quest_and_starts_a_session_there(
    rig: Rig, values: dict[str, Any]
) -> None:
    """Kestrel gives skiff a quest to write and starts a session, worker's, in the agent fence."""
    realm, quest = values["realm"], values["quest"]
    folder = f".local/share/pi/agentic-harness.pi/quest-workflow/quests/{quest}"
    mycelium = f"mycelium --realm {realm}"
    with shown(rig):
        as_account(
            rig.kestrel,
            f"mkdir -p {folder} && printf %s {shlex.quote(README)} > {folder}/README.md",
            account="maker",
        )
        as_account(
            rig.kestrel, f"{mycelium} share {quest} --to skiff --write --wait", account="maker"
        )
        held = f"{values['quests']}/{quest}/README.md"
        rig.skiff.wait_until_succeeds(f"test -s {held}", timeout=FOLLOWING)
        assert rig.skiff.succeed(f"cat {held}") == README, "skiff holds another README"
        session = f"env QUEST_WORKFLOW_AUTOLOAD_ID={quest} pi"
        started = as_account(
            rig.kestrel, f"{mycelium} start --need machine=skiff -- {session}", account="maker"
        )
        assert "Started" in json.loads(started).get("Ok", {}), f"skiff started none: {started}"
        present = kept(rig.skiff, f"{values['records']}/present.json", STARTING)
        assert present["account"] == WORKER, f"the session isn't worker's: {present}"
        assert present["fence"] == "fence", f"the session runs in another fence: {present}"
        assert present["answered"] == {"Ok": "Present"}, f"its presence was refused: {present}"


def test_kestrel_is_stopped_and_answers_neither_made_machine(
    rig: Rig, values: dict[str, Any]
) -> None:
    """Kestrel is shut down, and neither machine it made is answered by it."""
    rig.kestrel.shutdown()
    assert not rig.kestrel.is_up(), "kestrel still runs"
    for made in (rig.skiff, rig.tern):
        unreached(made, values)


def test_the_session_asks_its_own_carry_and_skiff_judges_it_on_its_own_word(
    rig: Rig, values: dict[str, Any]
) -> None:
    """The session asks its carry to tern at the worker socket, and skiff takes it on its word."""
    quest, address, records = values["quest"], values["address"], values["records"]
    with shown(rig):
        rig.skiff.succeed(f"touch {records}/ask")
        carry = kept(rig.skiff, f"{records}/carry.json", STARTING)
        assert carry["ended"] == 0, f"its carry ended badly: {carry}"
        taken = {"Ok": {"Carrying": {"quest": quest, "to": "tern"}}}
        assert json.loads(carry["said"]) == taken, f"skiff took no carry of it: {carry}"
        asked = f"asks its own carry to tern for {quest}, on skiff's own word"
        says(rig.skiff, asked, FOLLOWING)
        says(rig.skiff, f"{quest} given to tern, a worker as this machine is, to write", FOLLOWING)
        first = lines(rig.skiff, f"{values['state']}/carries.jsonl", FOLLOWING)[0]
        whose = {"from": "skiff", "to": "tern", "quest": quest, "itself": True, "by": address}
        assert {name: first.get(name) for name in whose} == whose, f"kept as another's: {first}"
        steer = kept(rig.skiff, f"{records}/steer.json", STARTING)
        told = {"act": "ordered-carry", "to": "tern", "by": address, "from": address}
        assert {name: steer.get(name) for name in told} == told, f"steered otherwise: {steer}"


def test_tern_lets_the_arrival_and_starts_it_as_worker_in_its_agent_fence(
    rig: Rig, values: dict[str, Any]
) -> None:
    """Tern lets the arrival on skiff's own word and starts it, worker's, in its agent fence."""
    quest, session, address = values["quest"], values["session"], values["address"]
    with shown(rig):
        arrived = kept(rig.tern, f"{values['records']}/arrived.json", STARTING)
        named = {"quest": quest, "from": "skiff", "session": session, "loads": quest}
        assert {name: arrived.get(name) for name in named} == named, f"another came: {arrived}"
        assert arrived["account"] == WORKER, f"the arrival isn't worker's: {arrived}"
        assert arrived["fence"] == "fence", f"the arrival runs in another fence: {arrived}"
        ordered = [f"--by={address}", f"--why={values['why']}"]
        assert arrived["ordered"] == ordered, f"not as the session's own carry: {arrived}"
        first = "[Automated message, no human input: pi-carry carried this session"
        told = arrived["told"]
        assert len(told) == 1, f"told more than its first words: {arrived}"
        assert told[0].startswith(first), f"not told to carry on: {arrived}"
        assert "skiff" in told[0], f"not told where it came from: {arrived}"
        assert arrived["answered"] == {"Ok": "Present"}, f"its presence was refused: {arrived}"
        marked = f"{values['state']}/siblings/skiff/{quest}/on-its-word"
        rig.tern.succeed(f"test -e {marked}")
        # Tern's end of the link says it to the machine that dialled it,
        # so the line is in skiff's journal.
        word = "on skiff's own word, the machine that made this one having said nothing"
        says(rig.skiff, word, FOLLOWING)
        says(
            rig.tern, 'a start relayed from "skiff" runs in the agent fence it declares', FOLLOWING
        )
        starts = lines(rig.tern, f"{values['state']}/starts.jsonl", FOLLOWING)
        relayed = [one for one in starts if one.get("arrives") and one.get("relayed_from")]
        assert [one["relayed_from"] for one in relayed] == ["skiff"], f"booked otherwise: {starts}"
        assert relayed[0].get("by") == {"Agent": "fence"}, f"started as another's: {starts}"
        assert relayed[0].get("arrival_kept"), f"not as the arrival of skiff's carry: {starts}"


def test_the_handover_and_the_quests_record_are_terns(rig: Rig, values: dict[str, Any]) -> None:
    """The handover the session left on skiff and the quest's record are tern's, byte for byte."""
    quest, session = values["quest"], values["session"]
    with shown(rig):
        left = kept(rig.skiff, f"{values['records']}/left.json", STARTING)
        taken = f"{values['scratch']}/{quest}/handover/skiff"
        assert left["handover"] == taken, f"the session left its handover elsewhere: {left}"
        for name in (f"{session}.jsonl", f"{session}.done.json"):
            written = rig.skiff.succeed(f"cat {taken}/{name}")
            assert written, f"the session left no {name}"
            rig.tern.wait_until_succeeds(f"test -s {taken}/{name}", timeout=FOLLOWING)
            assert rig.tern.succeed(f"cat {taken}/{name}") == written, f"its {name} crossed torn"
        arrived = kept(rig.tern, f"{values['records']}/arrived.json", FOLLOWING)
        talk = rig.skiff.succeed(f"cat {taken}/{session}.jsonl")
        assert arrived["talk"] == talk, f"the arrival read another session's file: {arrived}"
        record = f"{values['quests']}/{quest}/README.md"
        rig.tern.wait_until_succeeds(f"test -s {record}", timeout=STARTING)
        assert rig.tern.succeed(f"cat {record}") == README, "the quest's README crossed torn"


def test_skiff_reads_the_session_as_running_on_tern_with_kestrel_still_stopped(
    rig: Rig, values: dict[str, Any]
) -> None:
    """Skiff reads the session as running on tern, and kestrel has answered nothing since."""
    with shown(rig):
        says(rig.skiff, "1 session running on tern", STARTING)
        # The session's own ask at the worker socket ended the hold it ran in.
        says(rig.skiff, "held here, by the worker's session in it", FOLLOWING)
    assert not rig.kestrel.is_up(), "kestrel was started again"
    for made in (rig.skiff, rig.tern):
        unreached(made, values)
