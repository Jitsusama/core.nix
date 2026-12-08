"""Type into the portal in the account's kitty on niri, and hold it to what the keys did.

    portal-in-kitty-on-niri.py NODE PICTURES MARK COMMAND...

Starts NODE, the stand-in node, on a socket with COMMAND, the words that join
a cell, and a kitty running `portal --hold` against it on the niri in
NIRI_SOCKET. Then it types with wtype, Shift+Escape with Shift held as a
keyboard sends it and the rest as text, and fails unless each of these holds
by its deadline:

- the window is titled MARK, the theme's mark for the portal, and then the
  title of the one cell that needs Joel, and kitty's screen holds what that
  cell printed;
- after Shift+Escape the portal's line says Normal, which takes kitty
  sending the chord as the portal reads it;
- after a search, V and y the desktop's clipboard holds the line searched
  for, which takes the portal reading Vim's keys and kitty passing on what
  was copied;
- after Space and f the finder's preview says what the cell that needs Joel
  does now, and then, no key pressed, what the node says it does next, which
  takes the portal watching that cell's session, and Escape, `:q` and Return
  put the finder away;
- `:q` and Return close the window, and the portal and kitty end well.

What is on the screen is read as kitty tells it over its own socket, which
is text and what a step waits on before the next key goes. After each step
the screen is written to PICTURES as a PNG once it holds still, for a person
to look at: no step is held to what a picture shows. A step that fails says what niri,
the clipboard and kitty's screen held, since a failed build keeps no
picture.
"""

import json
import os
import subprocess
import sys
import time
from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable

# How long, in seconds, each step has, and each program asked something has
# to answer: kitty draws in software here, on a builder that may be running
# many builds beside this one.
DEADLINE = 120
# How long, in seconds, between looks at what a step waits for.
LOOK = 0.2
# How long, in seconds, the screen has to stay the same to count as still.
STILL = 0.5
# How long, in seconds, a program told to end has before it's killed.
PATIENCE = 10
# The scale Joel's laptop runs its screen at, so the pictures are as he sees it.
SCALE = "1.5"
# The title the stand-in node gives its one cell that needs Joel.
NAMED = "\u03c0 - The Mirror Builds Every Hour - core.nix"
# A line the stand-in cell prints, with the end of line a yank of whole
# lines takes with it as Vim's does, and words only that line holds.
YANKED = "waits on  rooms link to rooms\n"
SOUGHT = "waits on"
# What the portal's line opens with in Normal, and while whole lines are
# selected.
NORMAL = "NOR"
LINES = "V-L"
# What the stand-in node says the cell that needs Joel does now: the first
# when the finder comes to rest on it, and the second a few seconds on.
DOES = ("Reading what the build said", "Cutting the next build")
# What kitty runs in place of a command: the words after the file named,
# and then how they ended written to that file, since kitty's own end says
# nothing of how its child's went.
ENDING = ("sh", "-c", '"$@"; echo "$?" > "$0"')
# Shift held around Escape, as wtype is told it.
SHIFT_ESCAPE = ("-M", "shift", "-k", "Escape", "-m", "shift")


@dataclass(frozen=True)
class Desk:
    """What a run started and types at: the node, the kitty, and where that kitty listens."""

    node: subprocess.Popen[bytes]
    kitty: subprocess.Popen[bytes]
    listening: str


def asked(*words: str) -> subprocess.CompletedProcess[bytes]:
    """Run a program to its end, or fail where it hasn't ended by the deadline."""
    try:
        return subprocess.run(words, capture_output=True, check=False, timeout=DEADLINE)
    except subprocess.TimeoutExpired:
        sys.exit(f"after {DEADLINE} s, {words[0]} hadn't answered {' '.join(words[1:])}")


def niri(*words: str) -> str:
    """Give what niri printed when asked or told these words."""
    said = asked("niri", "msg", *words)
    if said.returncode != 0:
        sys.exit(f"niri refused {' '.join(words)}: {said.stderr.decode()}")
    return said.stdout.decode()


def titles() -> list[str]:
    """Give the title of each window niri has open."""
    return [window.get("title") or "" for window in json.loads(niri("--json", "windows"))]


def clipboard() -> str:
    """Give the text on the desktop's clipboard, or none where it holds none."""
    said = asked("wl-paste", "--no-newline")
    return said.stdout.decode() if said.returncode == 0 else ""


def screen(listening: str) -> str:
    """Give the text on kitty's screen as kitty tells it, or none where it tells none."""
    said = asked("kitty", "@", "--to", listening, "get-text", "--extent", "screen")
    return said.stdout.decode() if said.returncode == 0 else ""


def line(listening: str) -> str:
    """Give the last row of kitty's screen that holds anything, which is the portal's line."""
    rows = [row.strip() for row in screen(listening).splitlines() if row.strip()]
    return rows[-1] if rows else ""


def until(
    holds: Callable[[], bool],
    wrong: Callable[[], str],
    **running: subprocess.Popen[bytes],
) -> None:
    """Wait for something to hold, failing at the deadline or once a program it needs ended."""
    deadline = time.monotonic() + DEADLINE
    while not holds():
        for name, program in running.items():
            if program.poll() is not None:
                sys.exit(f"{name} ended with {program.returncode}, and {wrong()}")
        if time.monotonic() > deadline:
            sys.exit(f"after {DEADLINE} s, {wrong()}")
        time.sleep(LOOK)


def press(*keys: str) -> None:
    """Type what wtype is told, which reaches the window holding the keyboard."""
    said = asked("wtype", *keys)
    if said.returncode != 0:
        sys.exit(f"wtype refused {' '.join(keys)}: {said.stderr.decode()}")


def shot(pictures: Path, name: str) -> None:
    """Write the screen to a picture, once two looks at it, one after the other, are the same."""
    deadline = time.monotonic() + DEADLINE
    last = b""
    while True:
        seen = asked("grim", "-")
        if seen.returncode != 0:
            sys.exit(f"grim couldn't picture the screen as {name}: {seen.stderr.decode()}")
        if seen.stdout == last:
            break
        if time.monotonic() > deadline:
            sys.exit(f"after {DEADLINE} s, the screen hadn't held still to be pictured as {name}")
        last = seen.stdout
        time.sleep(STILL)
    (pictures / f"{name}.png").write_bytes(last)


def typed_into(desk: Desk, pictures: Path, title: str) -> None:
    """Type into the portal's window, holding it to each step and picturing each."""

    def held(holds: Callable[[], bool], wrong: str, *, closing: bool = False) -> None:
        """Wait for a step to hold, saying what was there to read where it doesn't."""
        running = {"node": desk.node} if closing else {"node": desk.node, "kitty": desk.kitty}
        until(
            holds,
            lambda: (
                f"{wrong}: niri's windows were titled {titles()}, the clipboard held "
                f"{clipboard()!r}, and kitty's screen read:\n{screen(desk.listening)}"
            ),
            **running,
        )

    def opens(word: str) -> bool:
        """Say whether the portal's line opens with a word."""
        return line(desk.listening).split()[:1] == [word]

    held(lambda: titles() == [title], f"no window was titled by the cell opened, {title!r}")
    held(lambda: SOUGHT in screen(desk.listening), "the cell hadn't drawn what it printed")
    niri("action", "maximize-column")
    shot(pictures, "1-opened")
    press(*SHIFT_ESCAPE)
    held(lambda: opens(NORMAL), "Shift+Escape hadn't given Normal")
    shot(pictures, "2-shift-escape")
    press(f"/{SOUGHT}")
    held(lambda: f"/{SOUGHT}" in line(desk.listening), "the line didn't hold the search typed")
    press("-k", "Return")
    held(lambda: opens(NORMAL), "Return hadn't ended the search")
    shot(pictures, "3-slash-a-pattern-return")
    press("V")
    held(lambda: opens(LINES), "V hadn't selected whole lines")
    shot(pictures, "4-capital-v")
    press("y")
    held(lambda: clipboard() == YANKED, f"the line yanked, {YANKED!r}, wasn't on the clipboard")
    held(lambda: opens(NORMAL), "y hadn't gone back to Normal")
    shot(pictures, "5-y")

    def shows(words: str) -> bool:
        """Say whether kitty's screen holds some words."""
        return words in screen(desk.listening)

    press(" ")
    press("f")
    held(lambda: shows(DOES[0]), "the finder hadn't said what its chosen cell does now")
    shot(pictures, "6-space-f")
    held(lambda: shows(DOES[1]), "the finder hadn't followed its chosen cell with no key pressed")
    shot(pictures, "7-no-key-pressed")
    press("-k", "Escape")
    press(":q")
    press("-k", "Return")
    held(lambda: not shows(DOES[1]), "Escape, :q and Return hadn't put the finder away")
    held(lambda: opens(NORMAL), "the finder put away hadn't left Normal")
    press(":q")
    held(lambda: ":q" in line(desk.listening), "the line didn't hold the command typed")
    press("-k", "Return")
    held(lambda: not titles(), "the window stayed open after :q", closing=True)


def ended(program: subprocess.Popen[bytes]) -> None:
    """End a program, killing it where it hasn't gone by itself in time."""
    program.terminate()
    try:
        program.wait(timeout=PATIENCE)
    except subprocess.TimeoutExpired:
        program.kill()
        program.wait()


def main() -> None:
    """Start the stand-in node and the portal's kitty, type into it, and end both."""
    node, pictures, mark, command = sys.argv[1], Path(sys.argv[2]), sys.argv[3], sys.argv[4:]
    runtime = Path(os.environ["XDG_RUNTIME_DIR"])
    socket = runtime / "node.sock"
    listening = f"unix:{runtime / 'kitty.sock'}"
    ending = runtime / "portal-ended"
    output = next(iter(json.loads(niri("--json", "outputs"))))
    niri("output", output, "scale", SCALE)
    serving = subprocess.Popen([sys.executable, node, str(socket), *command])
    try:
        until(socket.exists, lambda: "the stand-in node hadn't opened its socket", node=serving)
        # Only the account's kitty.conf lets this socket be asked anything,
        # so a kitty that hadn't read it fails the first step to read its
        # screen.
        kitty = subprocess.Popen(
            [
                *("kitty", "--listen-on", listening),
                *(*ENDING, str(ending)),
                *("portal", "--socket", str(socket), "--hold"),
            ],
        )
        try:
            typed_into(Desk(serving, kitty, listening), pictures, f"{mark} {NAMED}")
            # No window is left whether the portal left at `:q`, died at
            # it or kitty fell over, and only the first ends both well.
            try:
                left = kitty.wait(timeout=DEADLINE)
            except subprocess.TimeoutExpired:
                sys.exit(f"{DEADLINE} s after its window closed, kitty hadn't ended")
            if left != 0:
                sys.exit(f"kitty ended with {left} once its window closed")
            went = ending.read_text().strip() if ending.exists() else "nothing said of how"
            if went != "0":
                sys.exit(f"the portal ended with {went} once :q was typed")
        finally:
            ended(kitty)
    finally:
        ended(serving)


if __name__ == "__main__":
    main()
