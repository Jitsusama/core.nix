"""Stand in for the node's command, for a check that opens the portal in a real terminal.

    mycelium-standing-in.py --realm REALM sprout -o json [--need=cloud] [--in=PLACE] -- WORK
    mycelium-standing-in.py --realm REALM places -o json
    mycelium-standing-in.py --realm REALM run --need machine=NAME --folder FOLDER -- COMMAND...

Run as `mycelium`, the command the portal runs to have new work started. It
holds the portal to the words the command takes from it: the realm its node
is of, `sprout`, `-o json`, by which the command answers a line of JSON,
`--need=cloud`, by which the work starts on a cloud machine, and after `--`
the work as one word, whatever spaces it holds, so nothing typed is read as
an option. Anything else is answered as the command answers what
it can't start: a line of JSON saying `Err` and why. Work asked with no
such need is anything else too, but for the one work below that no cloud
machine takes.

No work here has a repository to begin in, so a sprout that names no place
is refused as the node refuses one (`needs_folder`), which has the portal
ask again with no repository; the walk asks to be asked where instead
(`:Sprout!`). `places` lists where work can begin, as the node
does, with the place a name fits whole listed after one that only begins
with it, so the portal's own order is what puts it first. A sprout is then
started only in the one zone of that list, named by `--in=` as one word,
and refused in any other place: the portal gave the node what he chose, or
nothing starts.

Two works are answered where the portal asks again with no repository
(`--in=none`), by their words alone. One has no machine to run on, and is
answered as the node answers that today, a line saying `Err` and the node's
why. The other starts in no repository, and on no cloud machine: asked to
need one it is refused by the node's code for that (`no_machine`), which
has the portal ask once more with no such need, and only so asked is it
said to the stand-in node as any work is, which answers only once the walk
tells it to, so the walk reads what the portal says while work asked is on
its way.

Nothing here starts a session, so it says the work to the stand-in node
(node-standing-in.py), whose socket is the realm's own under
XDG_RUNTIME_DIR, by an ask no node has. That node holds a cell of the work
a moment later; this answers as the command does once a session is
present, that it `Started`, with the machine and the hold the node said,
which is all the portal has to find the cell by.

The window asks the node's own socket for new work where no agents daemon
is there to ask, and the command only for what that socket's line doesn't
take. The stand-in node answers such a line by running this with the same
work in the command's words, so what becomes of each work is said here once
whichever road it was asked by.

A `run` is what the portal asks to have a command run on a cell's machine.
No other machine is here, so the command is run on this one, in the folder
named, and what it prints and how it ends are the run's own, as the command
hands a run's on: but only for the one machine the stand-in node says a
cell runs on that isn't its own. A run named for any other is refused in a
line of why and ends badly, so a portal that took a cell beside it for a
far one has its picture refused.
"""

import json
import os
import socket
import subprocess
import sys
from pathlib import Path

# The words after the realm that ask for a sprout, as the portal says them,
# and what a place is named by before the `--` the work comes after.
ASKS = ["sprout", "-o", "json"]
IN = "--in="
# The word that asks for the work to start on a cloud machine, which comes
# first after those where it is said.
NEED = "--need=cloud"
# The words after the realm that ask where work can begin.
LISTS = ["places", "-o", "json"]
# The one machine a run is taken for: the one the stand-in node says the
# cell of a session elsewhere runs on.
AFAR = "wren"
# The one place work starts in here, a zone, which the node takes by its
# name; and the places listed, a zone that only begins with that one's last
# step before it.
ZONE = "//strait/reef"
PLACES = ["~/src/core.nix", "//strait/reef-build", ZONE]
# What the portal names the place of work that begins in no repository; the
# work that has no machine to run on, with the node's why; and the work that
# starts there, with the node's why no cloud machine takes it.
NOWHERE = "none"
NO_MACHINE = "Build Where Nothing Builds"
WHY_NOT = "nowhere: kestrel isn't a cloud machine; and no provider offers a machine"
UNHOUSED = "Count What the Gate Turned Away"
NO_CLOUD = "nowhere: kestrel hasn't said a cloud machine; and no provider offers a machine"


def asked(words: list[str]) -> tuple[str, str | None, bool] | None:
    """Give the work asked for after the realm, its place and whether it needs a cloud machine."""
    if words[: len(ASKS)] != ASKS:
        return None
    rest = words[len(ASKS) :]
    needed = rest[:1] == [NEED]
    rest = rest[1:] if needed else rest
    place = None
    if rest and rest[0].startswith(IN):
        place, rest = rest[0].removeprefix(IN), rest[1:]
    match rest:
        case ["--", work]:
            return work, place, needed
    return None


def listed() -> dict[str, object]:
    """Give the places work can begin in, as the node's command lists them."""
    home = Path.home()

    def place(name: str) -> dict[str, object]:
        zone = name.startswith("//")
        below = f"src/reef/{name.removeprefix('//')}" if zone else name.removeprefix("~/")
        kind = "zone" if zone else "checkout"
        return {"folder": str(home / below), "name": name, "kind": kind, "out": False}

    return {"Ok": {"Places": [place(name) for name in PLACES]}}


def ran(words: list[str]) -> int | None:
    """Run here what a run on the far machine is asked, and give how it ended, or none asked."""
    match words:
        case ["run", "--need", need, "--folder", folder, "--", *command] if command:
            if need != f"machine={AFAR}":
                print(f"mycelium: no machine here is named by {need}", file=sys.stderr)
                return 1
            return subprocess.run(command, cwd=folder, check=False).returncode
    return None


def kept_back(work: str, place: str | None, *, needed: bool) -> dict[str, object] | None:
    """Give the answer to work that isn't started as it was asked, none where it is."""
    unhoused = (place, work) == (NOWHERE, UNHOUSED)
    if not needed and not unhoused:
        return {"Err": "not the words a sprout is asked by"}
    if place is None:
        why = "it needs a repository to work in: say which, as `mycelium sprout --in`"
        return {"Refused": {"code": "needs_folder", "why": why}}
    if (place, work) == (NOWHERE, NO_MACHINE):
        return {"Err": WHY_NOT}
    if needed and unhoused:
        return {"Refused": {"code": "no_machine", "why": NO_CLOUD}}
    if place != ZONE and not unhoused:
        why = f"no place of this node is named {place}"
        return {"Refused": {"code": "no_place", "why": why}}
    return None


def main() -> None:
    """Tell the stand-in node what work was asked for, and answer as the command."""
    words = sys.argv[1:]
    realm, words = (words[1], words[2:]) if words[:1] == ["--realm"] else ("", [])
    if words == LISTS:
        print(json.dumps(listed()))
        return
    if (ended := ran(words)) is not None:
        sys.exit(ended)
    named = asked(words)
    if named is None:
        print(json.dumps({"Err": "not the words a sprout is asked by"}))
        return
    work, place, needed = named
    if (kept := kept_back(work, place, needed=needed)) is not None:
        print(json.dumps(kept))
        return
    path = Path(os.environ["XDG_RUNTIME_DIR"]) / "mycelium" / f"{realm}.sock"
    with socket.socket(socket.AF_UNIX) as node:
        node.connect(str(path))
        said = {"id": 1, "ask": "standing-in-sprouted", "work": work}
        node.sendall((json.dumps(said) + "\n").encode())
        started = json.loads(node.makefile("r").readline()).get("sprouted")
    if not isinstance(started, dict):
        print(json.dumps({"Refused": {"code": "no_work", "why": "it names no work"}}))
        return
    print(json.dumps({"Ok": {"Started": started | {"folder": str(Path.cwd()), "attach": []}}}))


if __name__ == "__main__":
    main()
