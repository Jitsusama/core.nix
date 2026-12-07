"""Type into the portal in the account's kitty on niri, and hold it to what the keys did.

    portal-in-kitty-on-niri.py NODE PICTURES COMMAND...

Starts NODE, the stand-in node, on a socket with COMMAND, the words that join
a cell, and a kitty running `portal --hold` against it on the niri in
NIRI_SOCKET. Then it types as Joel does, wtype's keys reaching kitty as his
keyboard's do, and fails unless each of these holds by its deadline:

- the window is titled by the cell the portal opened, the one that needs him;
- Shift+Escape, a search, V and y put the line searched for on the desktop's
  clipboard, which takes kitty sending Shift+Escape as the portal reads it,
  the portal taking Vim's keys after it, and kitty passing on what was copied;
- `:q` and Return close the window.

After each step the screen is written to PICTURES as a PNG once it holds
still, for a person to look at: nothing here reads a pixel.
"""

import json
import os
import subprocess
import sys
import time
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable

# How long, in seconds, each step has: kitty draws in software here, on a
# builder that may be running many builds beside this one.
DEADLINE = 120
# How long, in seconds, between looks at what a step waits for.
LOOK = 0.2
# How long, in seconds, the screen has to stay the same to count as still.
STILL = 0.5
# The scale Joel's laptop runs its screen at, so the pictures are as he sees it.
SCALE = "1.5"
# The mark the portal leads its window's title with, and the title the
# stand-in node gives its one cell that needs Joel.
TITLE = "\u25c9 \u03c0 - The Mirror Builds Every Hour - core.nix"
# A line the stand-in cell prints, with the end of line a yank of whole
# lines takes with it as Vim's does, and words only that line holds.
YANKED = "waits on  rooms link to rooms\n"
SOUGHT = "waits on"
# Shift held around Escape, as wtype is told it.
SHIFT_ESCAPE = ("-M", "shift", "-k", "Escape", "-m", "shift")


def niri(*words: str) -> str:
    """Give what niri printed when asked or told these words."""
    said = subprocess.run(["niri", "msg", *words], capture_output=True, text=True, check=True)
    return said.stdout


def titles() -> list[str]:
    """Give the title of each window niri has open."""
    return [window.get("title") or "" for window in json.loads(niri("--json", "windows"))]


def clipboard() -> str:
    """Give the text on the desktop's clipboard, or none where it holds none."""
    said = subprocess.run(["wl-paste", "--no-newline"], capture_output=True, text=True, check=False)
    return said.stdout if said.returncode == 0 else ""


def until(holds: Callable[[], bool], wrong: Callable[[], str]) -> None:
    """Wait for something to hold, or fail saying what was wrong once the deadline passed."""
    deadline = time.monotonic() + DEADLINE
    while not holds():
        if time.monotonic() > deadline:
            sys.exit(f"after {DEADLINE} s, {wrong()}")
        time.sleep(LOOK)


def press(*keys: str) -> None:
    """Type what wtype is told, which reaches the window holding the keyboard."""
    subprocess.run(["wtype", *keys], check=True)


def shot(pictures: Path, name: str) -> None:
    """Write the screen to a picture once two looks at it, a moment apart, are the same."""
    deadline = time.monotonic() + DEADLINE
    last = b""
    while True:
        seen = subprocess.run(["grim", "-"], capture_output=True, check=True).stdout
        if seen == last:
            break
        if time.monotonic() > deadline:
            sys.exit(f"after {DEADLINE} s, the screen hadn't held still to be pictured as {name}")
        last = seen
        time.sleep(STILL)
    (pictures / f"{name}.png").write_bytes(last)


def typed_into(pictures: Path) -> None:
    """Type into the portal's window, holding it to each step and picturing each."""
    until(
        lambda: titles() == [TITLE],
        lambda: f"niri's windows were titled {titles()}, not by the cell opened, {TITLE!r}",
    )
    niri("action", "maximize-column")
    shot(pictures, "1-opened")
    press(*SHIFT_ESCAPE)
    shot(pictures, "2-shift-escape")
    press(f"/{SOUGHT}")
    press("-k", "Return")
    shot(pictures, "3-slash-a-pattern-return")
    press("V")
    shot(pictures, "4-capital-v")
    press("y")
    until(
        lambda: clipboard() == YANKED,
        lambda: f"the clipboard held {clipboard()!r}, not the line yanked, {YANKED!r}",
    )
    shot(pictures, "5-y")
    press(":q")
    press("-k", "Return")
    until(lambda: not titles(), lambda: f"the window stayed open after :q: {titles()}")


def main() -> None:
    """Start the stand-in node and the portal's kitty, type into it, and end both."""
    node, pictures, command = sys.argv[1], Path(sys.argv[2]), sys.argv[3:]
    socket = Path(os.environ["XDG_RUNTIME_DIR"]) / "node.sock"
    output = next(iter(json.loads(niri("--json", "outputs"))))
    niri("output", output, "scale", SCALE)
    serving = subprocess.Popen([sys.executable, node, str(socket), *command])
    try:
        until(socket.exists, lambda: "the stand-in node hadn't opened its socket")
        kitty = subprocess.Popen(["kitty", "portal", "--socket", str(socket), "--hold"])
        try:
            typed_into(pictures)
        finally:
            kitty.terminate()
            kitty.wait()
    finally:
        serving.terminate()
        serving.wait()


if __name__ == "__main__":
    main()
