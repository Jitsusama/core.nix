"""Drags a workspace's view, then its workspaces, and reads what niri says of each as it goes.

niri's layouts say where each tile rests, and a view a gesture holds rests nowhere, so its IPC
said nothing of a swipe until it was let go, and the margin cat stayed where its window had been
(Joel, 14 December). niri now says in an event of its own, WorkspaceViewDragged, how far the
gesture has dragged a workspace's tiles from where their layouts last said and how fast, and
says its letting go before the layouts that say where the view comes to rest
(says-a-dragged-view.patch).

A touchpad can't be made up on a nested niri, but a view is dragged the same way with the
right button held in the overview, which needs no key held with it. The stand-in opens four
windows, goes to the first, opens the overview, and drags the view left through a virtual
pointer, a step at a time, then lets it go. What is judged is niri's own event stream: the
words of the drag while it's held, their distance growing the way the pointer went, at a speed
that way; one word of its letting go, the last of them; and the layouts of the slide to rest
only after that.

Workspaces held between two under his fingers were said nowhere either, so the cat stayed on
the glass as her window went up (Joel, 16 December), and niri says those in an event of its
own too, WorkspaceSwitchDragged (says-a-dragged-switch.patch). A finger's scroll in the
overview moves them as his three fingers do, so the stand-in then scrolls down a step at a
time and stops. Judged the same way: the words while they're held, the first workspace's tiles
said further above their rest each time; one word of their letting go; and the next workspace
said active only after that.

usage: tells-a-dragged-view.py
"""

import itertools
import json
import os
import select
import socket
import struct
import sys
import time
from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING, Any

from stand_in import PATIENCE, Connection, ask, opened, settle

if TYPE_CHECKING:
    from collections.abc import Callable

# The stand-ins' windows, enough of them that the view has somewhere to go.
WINDOWS = 4
# The right button, as Linux's input codes name it, and a button's two states.
RIGHT = 0x111
RELEASED, PRESSED = 0, 1
# The nested screen, the point the drag begins at on it, how far left each step goes, how many
# steps there are and how long each waits, so niri draws between them and reads a speed.
SCREEN = (1280, 800)
BEGINS = (900, 400)
STEP = 30
STEPS = 14
WAITS = 0.02
# How far each step of a finger's scroll goes, of the 300 that niri takes for a whole workspace,
# and the two axis words a virtual pointer says a scroll with.
SCROLL = 20
VERTICAL = 0
FINGER = 1
# How few words of a held drag are enough, and how far its last has to say the view went, in
# logical pixels: the overview shows the workspace small, so the view goes further than the
# pointer.
ENOUGH = 3
FAR = 100.0
# How long niri's stream is read for after the last thing asked of it.
QUIET = 1.5


class Stream:
    """niri's event stream, read once everything asked of niri has been."""

    def __init__(self) -> None:
        """Ask niri for its event stream."""
        self.socket = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.socket.connect(os.environ["NIRI_SOCKET"])
        self.socket.sendall(b'"EventStream"\n')
        self.unread = b""
        while b"\n" not in self.unread:
            if not self.more(PATIENCE):
                sys.exit("niri never answered for its event stream")
        reply, self.unread = self.unread.split(b"\n", 1)
        if "Ok" not in json.loads(reply):
            sys.exit(f"niri refused its event stream: {reply!r}")

    def more(self, within: float) -> bool:
        """Read what comes within `within` seconds, and say whether anything did."""
        if not select.select([self.socket], [], [], within)[0]:
            return False
        received = self.socket.recv(65536)
        self.unread += received
        return bool(received)

    def lines(self, quiet: float) -> list[dict[str, Any]]:
        """Read every event that comes until none has for `quiet` seconds."""
        while self.more(quiet):
            pass
        *whole, self.unread = self.unread.split(b"\n")
        return [json.loads(line) for line in whole]


class Pointer:
    """A virtual pointer on a stand-in's connection, placed by where it is on the screen."""

    def __init__(self, connection: Connection) -> None:
        """Make the pointer on the connection's seat."""
        self.connection = connection
        self.pointer = connection.made()
        manager = connection.bound["zwlr_virtual_pointer_manager_v1"]
        seat = connection.bound["wl_seat"]
        connection.send(manager, 0, struct.pack("<II", seat, self.pointer))
        connection.roundtrip()

    def now(self) -> int:
        """Say the time an event is stamped with, in milliseconds."""
        return int(time.monotonic() * 1000) & 0xFFFFFFFF

    def at(self, x: int, y: int) -> None:
        """Put the pointer at a point on the screen, and have niri handle it."""
        self.connection.send(self.pointer, 1, struct.pack("<IIIII", self.now(), x, y, *SCREEN))
        self.connection.send(self.pointer, 4)
        self.connection.roundtrip()

    def button(self, button: int, state: int) -> None:
        """Press or release a button, and have niri handle it."""
        self.connection.send(self.pointer, 2, struct.pack("<III", self.now(), button, state))
        self.connection.send(self.pointer, 4)
        self.connection.roundtrip()

    def scroll(self, down: int) -> None:
        """Scroll as a finger does, `down` pixels, nought as it lifts, and have niri handle it."""
        self.connection.send(self.pointer, 5, struct.pack("<I", FINGER))
        self.connection.send(self.pointer, 3, struct.pack("<IIi", self.now(), VERTICAL, down * 256))
        self.connection.send(self.pointer, 4)
        self.connection.roundtrip()


@dataclass(frozen=True)
class Drag:
    """One of the two drags: niri's word for it, what it's called, and what says it came to rest."""

    word: str
    what: str
    rests: Callable[[dict[str, Any]], bool]
    rest: str


def dragged(pointer: Pointer, stand_in: Connection) -> list[dict[str, Any]]:
    """Drag the first workspace's view left in the overview, and answer what niri said."""
    pointer.at(*BEGINS)
    stream = Stream()
    pointer.button(RIGHT, PRESSED)
    for step in range(1, STEPS + 1):
        time.sleep(WAITS)
        pointer.at(BEGINS[0] - STEP * step, BEGINS[1])
    time.sleep(WAITS)
    pointer.button(RIGHT, RELEASED)
    settle(stand_in)
    return stream.lines(QUIET)


def switched(pointer: Pointer, stand_in: Connection) -> list[dict[str, Any]]:
    """Scroll the workspaces up under a finger in the overview, and answer what niri said."""
    stream = Stream()
    for _ in range(STEPS):
        time.sleep(WAITS)
        pointer.scroll(SCROLL)
    time.sleep(WAITS)
    pointer.scroll(0)
    settle(stand_in)
    return stream.lines(QUIET)


def slides(event: dict[str, Any]) -> bool:
    """Whether an event is a layout of the view sliding to rest."""
    changes = event.get("WindowLayoutsChanged", {}).get("changes", [])
    return any(layout.get("tile_animation") == "ViewMove" for _, layout in changes)


VIEW = Drag("WorkspaceViewDragged", "the view dragged left", slides, "a layout of its slide")
SWITCH = Drag(
    "WorkspaceSwitchDragged",
    "the workspaces dragged up",
    lambda event: "WorkspaceActivated" in event,
    "a workspace said active",
)


def judged(events: list[dict[str, Any]], drag: Drag, workspace: int) -> list[str]:
    """Say what niri's words of a drag from `workspace` got wrong."""
    failures: list[str] = []
    said = [(at, event[drag.word]) for at, event in enumerate(events) if drag.word in event]
    held = [word for _, word in said if word["held"]]
    freed = [(at, word) for at, word in said if not word["held"]]
    print(f"niri said {len(held)} words of {drag.what} held and {len(freed)} of it let go:")
    for _, word in said:
        print(f"  {word}")
    if len(held) < ENOUGH:
        return [f"niri said {drag.what} held {len(held)} times through {STEPS} steps of it"]
    if any(word["workspace_id"] != workspace for _, word in said):
        failures.append(f"a word of {drag.what} named a workspace other than {workspace}")
    failures += went_on(held, drag.what)
    if len(freed) != 1 or said[-1][1]["held"]:
        failures.append(f"{drag.what} let go was said so {len(freed)} times, or not last")
        return failures
    at, last = freed[0]
    if not isinstance(last["by"], int | float) or not isinstance(last["velocity"], int | float):
        failures.append(f"{drag.what} let go was said without how far or how fast: {last}")
    since = said[0][0]
    if any(drag.rests(events[each]) for each in range(since, at)):
        failures.append(f"{drag.rest} came while {drag.what} was still held")
    if not any(drag.rests(events[each]) for each in range(at + 1, len(events))):
        failures.append(f"no word of {drag.rest} came after {drag.what} was let go")
    return failures


def went_on(held: list[dict[str, Any]], what: str) -> list[str]:
    """Say where the words of a drag held don't say it went left or up, further each time."""
    failures: list[str] = []
    far = [float(word["by"]) for word in held]
    if any(later > earlier + 0.5 for earlier, later in itertools.pairwise(far)):
        failures.append(f"{what} was said to go back on the way: {far}")
    if far[-1] > -FAR:
        failures.append(f"{what} was last said {far[-1]} px from its rest, not {-FAR}")
    if not any(float(word["velocity"]) < 0 for word in held):
        failures.append(f"no word of {what} held said which way it was going")
    return failures


def main() -> None:
    """Drag the view, then the workspaces, and fail where niri's words of either are wrong."""
    path = Path(os.environ["XDG_RUNTIME_DIR"]) / os.environ["WAYLAND_DISPLAY"]
    stand_in = Connection(path, also={"zwlr_virtual_pointer_manager_v1": 1})
    for each in range(WINDOWS):
        stand_in.window(f"swipe.{each}")
        opened(f"swipe.{each}", stand_in)
    ask({"Action": {"FocusColumnFirst": {}}})
    ask({"Action": {"OpenOverview": {}}})
    settle(stand_in)
    settle(stand_in)
    pointer = Pointer(stand_in)
    workspace = next(int(ws["id"]) for ws in ask("Workspaces")["Workspaces"] if ws["is_focused"])
    failures = judged(dragged(pointer, stand_in), VIEW, workspace)
    failures += judged(switched(pointer, stand_in), SWITCH, workspace)
    if failures:
        sys.exit("\n".join(failures))
    print("niri said each drag as it went, then let go, then where it came to rest")


if __name__ == "__main__":
    main()
