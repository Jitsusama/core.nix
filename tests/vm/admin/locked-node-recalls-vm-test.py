"""The locked mycelium's node answers a recall by the reader pi's module hands it.

locked-node-recalls.nix, beside this, runs this through pytest inside the driver
(tests/lib/vm_pytest.py). The account's node is started by home-manager's unit, which names
pi's reader. A session's log is written under the account's home, and the node is asked over
its socket, as the portal asks it, for a word in what that session and one with no log wrote.
It must answer the one line the session's person typed that holds the word, and the other
session as unread: the reader's own answer, passed on whole.
"""

from __future__ import annotations

import datetime as dt
import json
import shlex
from typing import TYPE_CHECKING, Any

from vm_helpers import as_account

if TYPE_CHECKING:
    from test_driver.machine import BaseMachine

SOCKET = "/run/user/1000/mycelium/home.sock"
LOGS = "/home/someone/.pi/agent/sessions/a-folder"
# A machine with one account's node to start has started it well inside this.
STARTING = dt.timedelta(minutes=3)
# What a session's log holds: a line its person typed and one its model answered.
PERSON = {"role": "user", "content": "where the harbour light stands"}
MODEL = {"role": "assistant", "content": [{"type": "text", "text": "on the far point"}]}
LOG = [
    {"type": "message", "id": "e1", "message": PERSON},
    {"type": "message", "id": "e2", "message": MODEL},
]
# The ask as the portal says one, of a session with that log and of one with none.
SOUGHT = [{"id": "tern", "all": ["harbour"]}, {"id": "gull", "all": ["harbour"]}]
ASK = {"id": 2, "ask": "recall", "sessions": SOUGHT, "most": 5, "within": 20000}
FOUND = {"entry": "e1", "nth": 0, "who": "person", "text": "where the harbour light stands"}
RECALLED = [{"id": "tern", "lines": [FOUND], "older": 0}]


def test_the_node_answers_a_recall_by_the_reader_its_unit_names(
    machine: BaseMachine, values: dict[str, Any]
) -> None:
    """The node, told pi's reader by its unit, finds the line a session's person typed."""
    machine.wait_for_unit("multi-user.target")
    machine.wait_for_unit("home-manager-someone.service")
    machine.wait_until_succeeds(f"test -S {SOCKET}", timeout=STARTING.total_seconds())
    started = machine.succeed(
        "systemctl --user -M someone@ show mycelium.service -p ExecStart --value"
    )
    assert "--recalls-with" in started, f"the node's unit names no reader: {started}"
    assert "/scripts/pi-recall.ts" in started, f"the unit's reader isn't pi's: {started}"
    # Each entry on a line with no space between its parts, as pi writes its logs: the reader
    # finds no line in an entry written with spaces, which a run of this showed.
    log = "\n".join(json.dumps(entry, separators=(",", ":")) for entry in LOG)
    written = f"{LOGS}/2026-01-01T00-00-00_tern.jsonl"
    as_account(
        machine,
        f"mkdir -p {LOGS} && printf '%s\\n' {shlex.quote(log)} > {written}",
        account="someone",
    )
    asking = f"{values['node']} {values['ask']} {SOCKET} {shlex.quote(json.dumps(ASK))}"
    said = as_account(machine, asking, account="someone")
    answer = json.loads(said)
    assert "error" not in answer, f"the node refused the recall: {said}"
    assert answer.get("recalled") == RECALLED, f"the node recalled otherwise: {said}"
    assert answer.get("unread") == ["gull"], f"the node read a session with no log: {said}"
