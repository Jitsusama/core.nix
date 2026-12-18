"""For You's foot names Return, dd and ss on an entry at the scales the person uses.

modules/quickshell/checks/core.nix runs this through pytest in tests/lib/nested-niri.sh, with the
shell launcher_on_niri.py starts once a run. The nested screen is 1280 by 800, so at 1.5 the
launcher has its whole 680 across and at 2 only what a screen 640 wide leaves it, which are the
two rooms the foot was read in when it named no way to save a look at 1.5 and no way to clear one
at 2 (2026-12-18). A thing is read only by a key whose foot said it would be, so on an entry the
foot keeps, short of room, Return with its verb and what comes of it, then dd's, then ss's, and
the facts' marks give way to those three where they still lack room, which a screen 569 across
at 2.25 leaves them. Which keys give way in what order, and which marks, is
modules/quickshell/tests/answers/foot.js's, in Qt's own engine; here the real foot is read, in the
theme's own face, since only it says how wide the words are.
"""

from __future__ import annotations

import json
import os
import subprocess
import time
from datetime import UTC, datetime
from pathlib import Path
from typing import TYPE_CHECKING

import launcher_on_niri
import pytest

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator

    from launcher_on_niri import Json, Shell

# Where the harness leaves a look, a file each (launcher/Looks.js).
LOOKS = Path(os.environ["XDG_STATE_HOME"]) / "pi/agentic-harness.pi/looks"
# What a look that only shows keeps on its foot whatever the room, Return first as the launcher
# tells its keys: what Return does and ends, the key that clears it and the key that saves it for
# later (launcher/words/on.json).
LOOK_KEEPS = ["\u21b5 open, seen", "dd clear", "ss later"]
# The way to every key, the first to give way of those an entry keeps past the rest.
KEYS = "Space ? keys"


@pytest.fixture(scope="module")
def shell() -> Iterator[Shell]:
    """Give the shell, started once for every scale, and left at 1 as it began."""
    with launcher_on_niri.running() as started:
        yield started
        started.as_account("niri msg output winit scale 1")


@pytest.fixture
def look() -> Iterator[str]:
    """Lay a look that only shows, come just now, give its title, and take it up after."""
    LOOKS.mkdir(parents=True, exist_ok=True)
    laid = LOOKS / "footed.json"
    # It came just now, since one three days old goes quiet (launcher/Looks.js).
    came = datetime.now(UTC).strftime("%Y-%m-%dT%H:%M:%SZ")
    said = {"v": 1, "id": "footed", "title": "Footed Look", "target": "/etc/hostname",
            "kind": "file", "state": "waiting", "at": came}  # fmt: skip
    launcher_on_niri.laid_whole(laid, json.dumps(said))
    try:
        yield "Footed Look"
    finally:
        laid.unlink()


def hints(shown: Json) -> list[str]:
    """Read the keys the foot names now, each phrase's no-break spaces as spaces."""
    return [said.replace("\xa0", " ") for said in shown["hints"]]


def on_the_look(shell: Shell, look: str) -> None:
    """Open For You on the look's row by its link, at rest in normal, where the foot names keys.

    The link opens For You on the look's row whichever menu holds it, so a case stands as For
    You's rows are laid out anew.
    """
    shell.as_account(shell.ipc("look", "footed"))
    shell.launcher_until(
        lambda shown: (
            shown["open"] and shown["keys"] and (shown["selected"] or {}).get("name") == look
        )
    )
    # What a link opens drops every key for a moment (Prompt.qml's linkQuiet), Escape too.
    time.sleep(launcher_on_niri.LINK_QUIET + 0.1)
    shell.normal()


@pytest.mark.parametrize(
    ("scale", "keeps", "marks_gone"),
    [("1.5", [*LOOK_KEEPS, KEYS], 0), ("2", LOOK_KEEPS, 0), ("2.25", LOOK_KEEPS, 1)],
)
def test_a_looks_foot_keeps_return_clear_and_later(
    shell: Shell, look: str, scale: str, keeps: list[str], marks_gone: int
) -> None:
    """On a look's row the foot names Return and what comes of it, dd clear and ss later.

    At 1.5 Return said only "open"; at 2 it named Return, - up and Space ?, and neither dd nor
    ss (2026-12-18, the person: "not all things react to a dd"). Now every other key gives way
    first, Space ? the last of them, and no mark does while the three have room; at 2.25 they
    have none beside the marks, which then give way to them, and to no key besides.
    """
    shell.as_account(f"niri msg output winit scale {scale}")
    try:
        on_the_look(shell, look)
        shell.launcher_until(
            lambda shown: hints(shown) == keeps and min(shown["keysRoom"]["gone"], 1) == marks_gone
        )
    finally:
        shell.close_launcher()
        shell.as_account("niri msg output winit scale 1")


def test_a_menus_foot_says_in_where_an_entrys_says_open(shell: Shell, look: str) -> None:
    """The foot tells a menu of For You's from an entry by what Return does on each.

    Return on an entry opens it, and the foot names the dd that clears it and the ss that saves
    it. The row that holds it is a menu, which no key clears or saves: one step up, its foot
    says Return goes in, as dd's refusal there ends, and names neither dd nor ss.
    """
    try:
        on_the_look(shell, look)
        shell.launcher_until(
            lambda shown: (
                hints(shown)[:1] == LOOK_KEEPS[:1] and set(LOOK_KEEPS) <= set(hints(shown))
            )
        )
        shell.send_chars("-")
        shell.launcher_until(
            lambda shown: (
                (shown["selected"] or {}).get("name") != look and hints(shown)[:1] == ["\u21b5 in"]
            )
        )
        menu = hints(shell.showing())
        assert not {"dd clear", "ss later"} & set(menu), menu
    finally:
        shell.close_launcher()


def test_a_notices_foot_names_read_only_where_return_reads_it(shell: Shell) -> None:
    """A notice's foot says Return reads it only where the act Return does reads it.

    One that opens is read as it's opened, every act on a notice marking it read, and its
    foot says so before he presses. One with nothing to open or go to steps in among its
    acts on Return, as any entry that steps in, under the one word stepping in has: it names
    no reading and Return reads nothing, so Mark It Read still stands first inside it, where
    a read one's says Mark It Unread.
    """
    with shell.told("shows card Dunlin"):
        shell.as_account("notify-send --expire-time=60000 'Dunlin' 'nothing to open'")
    with shell.told("shows card Whimbrel"):
        opened = subprocess.Popen(
            ["notify-send", "--expire-time=60000", "--action=default=Open", "Whimbrel", "opens"],
            stdout=subprocess.PIPE,
            stdin=subprocess.DEVNULL,
            text=True,
        )

    def on_it(name: str, returns: str) -> Callable[[Json], bool]:
        """Give the test that the cursor is on the notice named and its foot says Return so."""
        return lambda shown: (
            (shown["selected"] or {}).get("name") == name and hints(shown)[:1] == [returns]
        )

    try:
        # Super+N lists the notices on screen, on the one in front, the oldest.
        shell.take_notices()
        shell.launcher_ready()
        shell.launcher_until(on_it("Dunlin", "\u21b5 open"))
        shell.send_key("j")
        shell.launcher_until(on_it("Whimbrel", "\u21b5 open, read"))
        shell.send_key("k")
        shell.launcher_until(on_it("Dunlin", "\u21b5 open"))
        shell.send_key("ret")
        shell.launcher_until(
            lambda shown: shown["held"][-1:] == ["Dunlin"] and shown["rows"][:1] == ["Mark It Read"]
        )
    finally:
        shell.close_launcher()
        opened.kill()
        shell.as_account("qs ipc call notices putAway")
        shell.notices_gone()
