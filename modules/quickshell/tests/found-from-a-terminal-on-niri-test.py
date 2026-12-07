"""What a terminal is told typing finds, with the launcher left shut, on niri.

modules/quickshell/checks/terminal.nix runs this through pytest in tests/lib/nested-niri.sh, with
the shell launcher_on_niri.py starts once a run and the to-do daemon serving what a receptors'
folder keeps, as the account's does. `launcher find` asks the shell's `found` for what typing its
words at the top of the launcher finds (Launcher.qml's foundToTerminal), which reads the
search's own rule rather than one of its own, so here it's asked as the terminal's launcher asks
it and held to what the launcher lists once the same words are typed into it.

The rows found are the changes a review is asked of Joel on, which live nowhere but in what
typing finds (modules/to-do/Caught.qml), so whether typing "reviews" finds them could only be
seen by typing it at his desk. Each is caught as its receptor keeps it: an items file written
whole and renamed into the folder, which the daemon hears.
"""

from __future__ import annotations

import json
import shlex
import time
from datetime import UTC, datetime, timedelta
from typing import TYPE_CHECKING, cast

import launcher_on_niri

if TYPE_CHECKING:
    from collections.abc import Callable

    from launcher_on_niri import Json, Shell

# The changes GitHub's receptor keeps, the longest waiting first, and each one's row.
CHANGES = [("jsama/tern", 12, timedelta(hours=3)), ("jsama/godwit", 7, timedelta(hours=1))]
TERN = "Review jsama/tern#12"
GODWIT = "Review jsama/godwit#7"
# What a review's row says at its side, until the node says which cell it fed.
SIDE = "asked of you \u00b7 no cell has this"
POLL = 0.1


# The shell, started once for the file's cases, and the launcher closed after each.
shell = launcher_on_niri.shell
launcher_closed_after = launcher_on_niri.launcher_closed_after


def kept(shell: Shell, changes: list[tuple[str, int, timedelta]]) -> None:
    """Write GitHub's items file as its receptor does, keeping these changes."""
    now = datetime.now(UTC)
    items = [
        {
            "repo": repo,
            "number": number,
            "reason": "review-asked",
            "since": (now - waited).strftime("%Y-%m-%dT%H:%M:%SZ"),
        }
        for repo, number, waited in changes
    ]
    written = json.dumps({"source": "github", "realm": "home", "items": items})
    launcher_on_niri.laid_whole(shell.receptors() / "github.items.json", written)


def found(shell: Shell, typed: str) -> Json:
    """Give what the shell says typing these words finds, as the terminal's launcher asks it."""
    return cast("Json", json.loads(shell.as_account(shell.ipc("found", shlex.quote(typed)))))


def names(told: Json) -> list[str]:
    """Give the names of the rows found, in the order they were told."""
    return [row["name"] for row in told["rows"]]


def found_once(shell: Shell, typed: str, passes: Callable[[list[str]], bool]) -> Json:
    """Ask what typing finds until it passes the test, and give it, or fail saying the last."""
    deadline = time.monotonic() + launcher_on_niri.WAITING.total_seconds()
    told = found(shell, typed)
    while not passes(names(told)):
        assert time.monotonic() < deadline, f"typing {typed} from a terminal still found: {told}"
        time.sleep(POLL)
        told = found(shell, typed)
    return told


def test_typing_reviews_from_a_terminal_finds_each_review_caught(shell: Shell) -> None:
    """Typing "reviews" finds every change a review is asked on, and opens nothing to do it."""
    kept(shell, CHANGES)
    told = found_once(shell, "reviews", lambda rows: TERN in rows and GODWIT in rows)
    assert told["found"] == "reviews", f"what was typed isn't said back: {told}"
    sides = {row["name"]: row.get("side") for row in told["rows"]}
    assert sides[TERN] == SIDE, f"a review's row doesn't say how it was caught: {told}"
    assert sides[GODWIT] == SIDE, f"a review's row doesn't say how it was caught: {told}"
    shown = shell.showing()
    assert not shown["open"], f"asking what typing finds opened the launcher: {shown}"
    assert shown["typed"] == "", f"asking what typing finds typed into the launcher: {shown}"


def test_a_terminal_is_told_what_the_launcher_lists_for_the_same_words(shell: Shell) -> None:
    """Every row a terminal is told of is a row typing lists, in the order typing lists them.

    The launcher may list more, as a row that ends a search, which only an open list makes.
    """
    kept(shell, CHANGES)
    told = names(found_once(shell, "reviews", lambda rows: TERN in rows and GODWIT in rows))
    shell.answer("reviews")
    shell.launcher_until(lambda shown: TERN in shown["rows"] and GODWIT in shown["rows"])
    listed = shell.showing()["rows"]
    assert [name for name in listed if name in told] == told, (
        f"a terminal was told {told} where typing lists {listed}"
    )
    # And asked again over the open list, it's told the same and the list is left as it was.
    again = names(found(shell, "reviews"))
    assert again == told, f"asked over an open list, a terminal was told {again}, not {told}"
    after = shell.showing()
    assert after["rows"] == listed, f"asking what typing finds changed the list: {after}"
    assert after["typed"] == "reviews", f"asking what typing finds changed what's typed: {after}"
    shell.close_launcher()


def test_a_review_no_longer_kept_is_no_longer_found(shell: Shell) -> None:
    """A change its receptor let go of is gone from what typing finds, the other still there."""
    kept(shell, CHANGES)
    found_once(shell, "reviews", lambda rows: TERN in rows and GODWIT in rows)
    kept(shell, CHANGES[1:])
    found_once(shell, "reviews", lambda rows: TERN not in rows and GODWIT in rows)


def test_words_that_find_nothing_are_told_no_row(shell: Shell) -> None:
    """Words no row holds find nothing, said as no rows, which the terminal exits apart on."""
    told = found(shell, "qzxvkjw")
    assert told["rows"] == [], f"words no row holds found: {told}"
    assert told["found"] == "qzxvkjw", f"what was typed isn't said back: {told}"
