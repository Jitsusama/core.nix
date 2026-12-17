"""Stand in for pi on a made machine, as the session a carry takes to the machine beside.

default.nix, beside this, has the session's program (stand-in-session.sh) run it as worker.
It does what a session's harness does at its node's worker socket, and nothing of a model:

- started with no quest to load, it ends at once: the start a machine is made for runs
  something there, and nothing more is asked of that one.
- started with a quest to load, it is the session on the machine it leaves. It says its
  presence, in its quest, and keeps the connection. Once the tests lay the file `ask` in
  its records, it asks its own carry to the machine beside as a session does, by
  `mycelium carry QUEST --to MACHINE --itself --why WHY` run as its child, and keeps how
  that ended. Then it waits for its node's steer ordering the carry, writes its handover
  into the quest's scratch under its machine's name, the session's file and then the done
  file, asks its node to end the hold it runs in, and ends. It keeps where it left the
  handover before it lays the done file, since its node may end it from then on.
- started with an arrival's words, it is the session on the machine it lands on. It waits
  for the session's file and the done file in the handover the leaving machine's name
  stands over, since a node starts an arrival before the handover has crossed, reads the
  session's file, says its presence as that session, keeps what it was given and what it
  read, and stays, its connection kept as a harness keeps one: a node takes a session
  that hung up in a hold that lives for one to start again, and ends the hold for it.
  Once the tests lay the file `write` in its records, it writes a note into the quest's
  record, as a session writes of its quest where it runs.

What it shares with the tests, the quest and the session among it, is the file of JSON named
first. Each thing it keeps is a file of JSON in the records folder that file names, written
whole.

    python stand-in-pi.py TOLD
    python stand-in-pi.py TOLD --arrive QUEST FROM SESSION [--by=CELL --why=WHY] -- WORDS
"""

from __future__ import annotations

import datetime as dt
import json
import os
import signal
import socket
import subprocess
import sys
import time
from pathlib import Path
from typing import Any

# How often it looks for the tests' word to ask and for its node's steer.
LOOKS = 0.5


def kept(records: Path, name: str, said: object) -> None:
    """Write what was said as a file of the records, named in whole."""
    laying = records / f".{name}.laying"
    laying.write_text(json.dumps(said))
    laying.rename(records / name)


def now() -> str:
    """Give this moment as a presence and a done file say one."""
    return dt.datetime.now(dt.UTC).isoformat(timespec="milliseconds").replace("+00:00", "Z")


class Node:
    """The node, asked a line at its worker socket and answering a line."""

    def __init__(self) -> None:
        """Connect to the worker socket the session was told."""
        self.connection = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.connection.connect(os.environ["MYCELIUM_WORKER_SOCKET"])
        self.lines = self.connection.makefile("rwb")

    def asked(self, ask: dict[str, Any]) -> object:
        """Ask one thing and give the node's answer, or its hanging up as none."""
        self.lines.write(json.dumps(ask).encode() + b"\n")
        self.lines.flush()
        line = self.lines.readline()
        answer: object = json.loads(line) if line else None
        return answer

    def present(self, told: dict[str, Any], session: str, address: str) -> object:
        """Say the session's presence in its quest, as its harness writes one."""
        presence = {
            "session": session,
            "addresses": [address],
            "groups": [f"#quest/{told['quest']}"],
            "quest": told["quest"],
            "state": "listening",
            "fence": os.environ.get("PI_SANDBOX", ""),
            "cwd": str(Path.cwd()),
            "at": now(),
        }
        return self.asked({"Presence": {"presence": presence}})


def steered(told: dict[str, Any]) -> dict[str, Any]:
    """Wait for the node's steer ordering the session's carry, and give it."""
    while True:
        for file in Path(told["steers"]).glob("*/*.json"):
            if file.parent.name.upper() != told["address"]:
                continue
            steer: dict[str, Any] = json.loads(file.read_text())
            if steer.get("act") == "ordered-carry":
                return steer
        time.sleep(LOOKS)


def leaves(told: dict[str, Any], records: Path) -> None:
    """Be the session on the machine it leaves, until its carry has taken it."""
    session: str = told["session"]
    node = Node()
    present = node.present(told, session, told["address"])
    fence = os.environ.get("PI_SANDBOX", "")
    kept(records, "present.json", {"answered": present, "account": os.getuid(), "fence": fence})
    while not (records / "ask").exists():
        time.sleep(LOOKS)
    asks = ["mycelium", "--realm", told["realm"], "carry", told["quest"]]
    asks += ["--to", told["to"], "--itself", "--why", told["why"]]
    ran = subprocess.run(asks, capture_output=True, text=True, check=False)
    kept(records, "carry.json", {"ended": ran.returncode, "said": ran.stdout, "why": ran.stderr})
    kept(records, "steer.json", steered(told))
    here = socket.gethostname().split(".")[0]
    handover = Path(told["scratch"]) / told["quest"] / "handover" / here
    handover.mkdir(parents=True, exist_ok=True)
    talk = json.dumps({"type": "session", "id": session, "address": told["address"]})
    done = json.dumps({"session": session, "at": now()})
    for name, holds in ((f"{session}.jsonl", f"{talk}\n"), (f"{session}.done.json", done)):
        laying = handover / f".{name}.laying"
        laying.write_text(holds)
        if name.endswith(".done.json"):
            kept(records, "left.json", {"handover": str(handover)})
        laying.rename(handover / name)
    node.asked({"EndOwn": {}})


def arrives(told: dict[str, Any], records: Path, words: list[str]) -> None:
    """Be the session on the machine it lands on, taking up the handover left for it."""
    quest, origin, session, *rest = words
    cut = rest.index("--")
    handover = Path(told["scratch"]) / quest / "handover" / origin
    file = handover / f"{session}.jsonl"
    while not (file.exists() and (handover / f"{session}.done.json").exists()):
        time.sleep(LOOKS)
    talk = file.read_text()
    address: str = json.loads(talk.splitlines()[0])["address"]
    node = Node()
    present = node.present(told, session, address)
    arrived = {
        "quest": quest,
        "from": origin,
        "session": session,
        "ordered": rest[:cut],
        "told": rest[cut + 1 :],
        "loads": os.environ.get("QUEST_WORKFLOW_AUTOLOAD_ID", ""),
        "fence": os.environ.get("PI_SANDBOX", ""),
        "account": os.getuid(),
        "talk": talk,
        "answered": present,
    }
    kept(records, "arrived.json", arrived)
    while not (records / "write").exists():
        time.sleep(LOOKS)
    note = Path(told["quests"]) / quest / told["note"]
    note.parent.mkdir(parents=True, exist_ok=True)
    laying = note.with_name(f".{note.name}.laying")
    laying.write_text(told["found"])
    laying.rename(note)
    kept(records, "wrote.json", {"note": str(note), "account": os.getuid()})
    while node.connection.fileno() >= 0:
        signal.pause()


def main() -> None:
    """Leave or arrive, by the words the session's program gave, or end with no quest."""
    file, *words = sys.argv[1:]
    told: dict[str, Any] = json.loads(Path(file).read_text())
    records = Path(told["records"])
    if words[:1] == ["--arrive"]:
        arrives(told, records, words[1:])
    elif os.environ.get("QUEST_WORKFLOW_AUTOLOAD_ID"):
        leaves(told, records)


if __name__ == "__main__":
    main()
