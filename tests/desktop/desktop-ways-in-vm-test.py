"""Pictures of the ways in, for a person to look at: no check of anything.

The desktop's own machine at 1440 by 900, with the realm's node, the to-do daemon and the
portal, and stand-ins for everything of Joel's: three held sessions as the cells, and two
reviews a receptor keeps. Each step shoots the screen as it stands and says in the log what
it saw; a step that goes wrong is said and shot too, and the next still runs, since a
picture of what went wrong is worth as much here as one of what went right.
"""

from __future__ import annotations

import datetime as dt
import json
import shlex
import time
import traceback
from typing import TYPE_CHECKING, Any

import desktop_session
from desktop_session import PI_PRESENCE, SHELL_STARTS

if TYPE_CHECKING:
    from collections.abc import Callable

    from desktop_session import Desktop, Json

STEP = dt.timedelta(seconds=90)
RECEPTORS = "~/.local/state/mycelium/receptors"
# The cells: each a held session, by its id, with the title its presence says.
CELLS = {
    "0a01-tern": "Tern counts the tide",
    "0a02-godwit": "Godwit asks which shore",
    "0a03-plover": "Plover mends the nets",
}
ASKING = "0a02-godwit"


def test_the_ways_in_are_pictured(desktop: Desktop) -> None:
    """Shoot the reviews typed, the Portal row, what it opens, the finder's keys and Alt+n."""
    machine = desktop.machine

    def step(name: str, run: Callable[[], None]) -> None:
        try:
            run()
        except Exception:  # noqa: BLE001  # A step that fails is pictured, and the next runs.
            said(f"{name} went wrong: {traceback.format_exc()}")
            machine.screenshot(f"{name}-as-it-went-wrong")
        try:
            desktop.launcher_left_closed()
        except Exception:  # noqa: BLE001
            said(f"{name}: the launcher wouldn't close: {traceback.format_exc()}")

    step("4-reviews", lambda: reviews(desktop))
    step("cells", lambda: cells(desktop))
    step("5-home-no-ask", lambda: home(desktop, "5-home-with-no-cell-asking"))
    step("1-go-to-it", lambda: go_to_it(desktop))
    step("2-portal-row", lambda: portal_row(desktop))
    step("6-finder", lambda: finder(desktop))
    step("3-alt-n", lambda: alt_n(desktop))
    step("5-home-ask", lambda: home(desktop, "5-home-while-a-cell-asks"))
    step("7-for-you", lambda: for_you(desktop))
    step("7-asks-again", lambda: the_cleared_cell_asks_again(desktop))
    step("7-another-asks", lambda: another_cell_asks(desktop))
    step("2-portal-needs", lambda: portal_to_what_needs_him(desktop))
    step("8-agents", lambda: agents_after_a_session_ends(desktop))
    said(f"niri's windows at the end: {desktop.as_account('niri msg --json windows')}")


def said(words: str) -> None:
    """Say something in the build's log, on lines a search for LOOKS finds."""
    for line in words.splitlines():
        print(f"LOOKS {line}")


def shot(desktop: Desktop, name: str) -> None:
    """Shoot the screen once it holds still, or as it is when it never does, saying which."""
    still = desktop.held_still(dt.timedelta(seconds=10))
    desktop.machine.screenshot(name)
    said(f"shot {name}, the screen {'still' if still else 'still moving'}")


def found(desktop: Desktop, typed: str) -> Json:
    """Give what the shell says typing these words finds, the launcher shut."""
    answer = desktop.as_account(f"qs ipc call launcher found {shlex.quote(typed)}")
    told: Json = json.loads(answer)
    return told


def reviews(desktop: Desktop) -> None:
    """(4) Type reviews in the launcher, with two changes a receptor keeps."""
    now = dt.datetime.now(dt.UTC)
    items = [
        {
            "repo": repo,
            "number": number,
            "reason": "review-asked",
            "since": (now - dt.timedelta(hours=hours)).strftime("%Y-%m-%dT%H:%M:%SZ"),
        }
        for repo, number, hours in (("jsama/tern", 12, 3), ("jsama/godwit", 7, 26))
    ]
    written = shlex.quote(json.dumps({"source": "github", "realm": "home", "items": items}))
    desktop.as_account(
        f"mkdir -p {RECEPTORS} && echo {written} > {RECEPTORS}/.items"
        f" && mv {RECEPTORS}/.items {RECEPTORS}/github.items.json"
    )
    told: list[Json] = []

    def served(_last: bool) -> bool:
        told[:] = [found(desktop, "reviews")]
        names = [row["name"] for row in told[0].get("rows", [])]
        return any("tern" in name for name in names) and any("godwit" in name for name in names)

    try:
        desktop_session.retry(served, timeout=STEP)
    finally:
        said(f"`qs ipc call launcher found reviews` told: {json.dumps(told)}")
    printed = desktop.as_account("launcher find reviews 2>&1; echo exit=$?")
    said(f"`launcher find reviews` printed:\n{printed}")
    desktop.answer("reviews")
    shot(desktop, "4-reviews-typed-in-the-launcher")
    said(f"the launcher shows: {json.dumps(desktop.showing())[:1500]}")
    desktop.close_launcher()


def says(desktop: Desktop, session: str, more: dict[str, Any]) -> None:
    """Replace the session's presence, by rename, as pi does, saying this beside who it is."""
    kept = json.loads(desktop.as_account(f"cat {PI_PRESENCE}/{session}.json || echo '{{}}'"))
    whole = {
        **kept,
        "session": session,
        "addresses": [session.split("-")[1].upper()],
        "title": CELLS[session],
        "at": dt.datetime.now(dt.UTC).isoformat(),
        **more,
    }
    name = shlex.quote(json.dumps(whole))
    desktop.as_account(
        f"echo {name} > {PI_PRESENCE}/.{session} && mv {PI_PRESENCE}/.{session}"
        f" {PI_PRESENCE}/{session}.json"
    )


def owner_of(desktop: Desktop, pid: int) -> Json:
    """Give a presence's owner for a process, as pi writes its own."""
    ticks = desktop.as_account(f"awk '{{sub(/.*\\) /, \"\"); print $20}}' /proc/{pid}/stat")
    return {
        "pid": pid,
        "bootId": desktop.as_account("cat /proc/sys/kernel/random/boot_id").strip(),
        "startTicks": int(ticks),
        "startedAt": int(desktop.as_account("date +%s%3N")),
    }


def cells(desktop: Desktop) -> None:
    """Open the three held sessions, each a cell the node lists, none asking yet."""
    machine = desktop.machine
    for session in CELLS:
        folder = f"/home/jitsusama/{session}"
        desktop.as_account(
            f"touch $XDG_RUNTIME_DIR/pi-moves-in-place && mkdir -p {folder} {PI_PRESENCE}"
        )
        handed = {"sessions": [{"id": session, "cwd": folder, "focus": True}]}
        answer = desktop.as_account(
            f"qs ipc call sessions reopen {shlex.quote(json.dumps(handed))}"
        ).strip()
        said(f"reopening {session} answered {answer}")
        machine.wait_until_succeeds(
            desktop.in_session(f"test -s $XDG_RUNTIME_DIR/moves-{session}"), timeout=SHELL_STARTS
        )
        pid, wake = desktop.as_account(f"cat $XDG_RUNTIME_DIR/moves-{session}").split()
        says(desktop, session, {"owner": owner_of(desktop, int(pid)), "wake": wake})
    time.sleep(10)
    listed = desktop.as_account("mycelium --realm harbour cells -o json || true")
    said(f"the node's cells:\n{listed}")
    shot(desktop, "0-three-held-sessions-in-their-windows")


def go_to_it(desktop: Desktop) -> None:
    """(1) Open the link the map's Go to It asks for, from a window that isn't the cell's."""
    link = "mycelium:cell/TERN@machine/go"
    said(f"before the link, niri focuses: {desktop.as_account('niri msg --json focused-window')}")
    shot(desktop, "1-before-the-link-go-to-it-asks-for")
    opened = desktop.as_account(f"xdg-open {link} 2>&1; echo exit=$?")
    said(f"`xdg-open {link}` said: {opened}")
    time.sleep(5)
    said(f"after the link, niri focuses: {desktop.as_account('niri msg --json focused-window')}")
    shot(desktop, "1-after-the-link-go-to-it-asks-for")


def portal_row(desktop: Desktop) -> None:
    """(2) The Portal row in the launcher, and what Return on it opens with no cell asking."""
    machine = desktop.machine
    before = {one["id"] for one in desktop.windows()}
    desktop.as_account("qs ipc call launcher toggle")
    desktop.launcher_ready()
    desktop.type_in("portal", selecting="Portal")
    shot(desktop, "2-the-portal-row-in-the-launcher")
    said(f"the row Return takes: {json.dumps(desktop.showing()['selected'])}")
    machine.send_key("ret")
    opened: list[Json] = []

    def portal_opened(_last: bool) -> bool:
        opened[:] = [one for one in desktop.windows() if one["id"] not in before]
        return bool(opened)

    desktop_session.retry(portal_opened, timeout=STEP)
    said(f"Return on Portal opened: {json.dumps(opened)}")
    time.sleep(5)
    shot(desktop, "2-return-on-portal-with-no-cell-asking")


def finder(desktop: Desktop) -> None:
    """(6) The finder's order, and its keys: Escape stops the typing, j and k choose."""
    machine = desktop.machine
    count = len(desktop.windows())
    machine.send_key("esc")
    time.sleep(2)
    shot(desktop, "6-finder-after-escape")
    said(f"windows before Escape {count}, after {len(desktop.windows())}")
    machine.send_chars("j")
    time.sleep(2)
    shot(desktop, "6-finder-after-j")
    machine.send_chars("j")
    time.sleep(2)
    shot(desktop, "6-finder-after-j-again")
    machine.send_chars("k")
    time.sleep(2)
    shot(desktop, "6-finder-after-k")
    machine.send_key("esc")
    time.sleep(2)
    said(f"windows after a second Escape {len(desktop.windows())}")
    machine.send_key("ret")
    time.sleep(5)
    shot(desktop, "6-return-in-the-finder-opens-the-cell-chosen")


def alt_n(desktop: Desktop) -> None:
    """(3) Alt+n in the portal, once a cell asks: before it, and after."""
    machine = desktop.machine
    asks(desktop, ASKING, "Which shore do the godwits land on, north or south?")
    time.sleep(10)
    needing = desktop.as_account("mycelium --realm harbour cells --standing needs-you -o json")
    said(f"the cells that need him, by the node:\n{needing}")
    shot(desktop, "3-before-alt-n-a-cell-now-asks")
    machine.send_key("alt-n")
    time.sleep(5)
    shot(desktop, "3-after-alt-n")
    machine.send_key("alt-n")
    time.sleep(5)
    shot(desktop, "3-after-alt-n-again")
    focused = desktop.as_account("niri msg --json focused-window")
    said(f"the window focused after Alt+n: {focused}")
    desktop.as_account("niri msg action close-window")
    time.sleep(3)


def home(desktop: Desktop, name: str) -> None:
    """(5) The launcher as it opens, for Home's Now row as things stand."""
    desktop.launcher_until(lambda shown: not shown["open"])
    desktop.as_account("qs ipc call launcher toggle")
    desktop.launcher_ready()
    time.sleep(3)
    shot(desktop, name)
    said(f"{name}, the launcher shows: {json.dumps(desktop.showing())[:2500]}")
    desktop.close_launcher()


def asks(desktop: Desktop, session: str, words: str) -> None:
    """Have a session ask him this, raised now, as a turn ending in a question does."""
    asked = {
        "kind": "question",
        "since": dt.datetime.now(dt.UTC).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "said": words,
    }
    says(desktop, session, {"wants": asked})


def in_for_you(desktop: Desktop, name: str) -> None:
    """Open Now and shoot it, then find For You by name, step in and shoot that too.

    By name, since Now selects For You only while something there needs him.
    """
    machine = desktop.machine
    desktop.launcher_until(lambda shown: not shown["open"])
    machine.send_key("meta_l-o")
    desktop.launcher_ready()
    time.sleep(3)
    shot(desktop, f"7-now-{name}")
    said(f"7-now-{name}, Now shows: {json.dumps(desktop.showing())[:1500]}")
    desktop.close_launcher()
    desktop.answer("for you")
    desktop.type_in("", selecting="For You")
    desktop.step_in()
    time.sleep(3)
    shot(desktop, f"7-for-you-{name}")
    said(f"7-for-you-{name}, For You shows: {json.dumps(desktop.showing())[:2500]}")


def for_you(desktop: Desktop) -> None:
    """(7) For You while a cell asks: Now's row for it, the place, then dd, u and dd."""
    machine = desktop.machine
    in_for_you(desktop, "while-a-cell-asks")
    desktop.normal()
    machine.send_chars("dd")
    time.sleep(3)
    shot(desktop, "7-for-you-after-dd-on-agents")
    said(f"after dd, For You shows: {json.dumps(desktop.showing())[:2500]}")
    machine.send_chars("u")
    time.sleep(3)
    shot(desktop, "7-for-you-after-u")
    said(f"after u, For You shows: {json.dumps(desktop.showing())[:2500]}")
    machine.send_chars("dd")
    time.sleep(3)
    shot(desktop, "7-for-you-after-dd-again")
    said(f"after dd again, For You shows: {json.dumps(desktop.showing())[:2500]}")
    desktop.close_launcher()


def the_cleared_cell_asks_again(desktop: Desktop) -> None:
    """(7) With Agents cleared, the same session asks the same again: Home, Now, For You."""
    asks(desktop, ASKING, "Which shore do the godwits land on, north or south?")
    time.sleep(10)
    home(desktop, "7-home-agents-cleared-as-the-same-cell-asks-again")
    in_for_you(desktop, "agents-cleared-as-the-same-cell-asks-again")
    desktop.close_launcher()


def another_cell_asks(desktop: Desktop) -> None:
    """(7) A session that wasn't asking when he cleared Agents now asks: Home, Now, For You."""
    asks(desktop, "0a03-plover", "Which net do I mend first, the long one or the torn one?")
    time.sleep(10)
    home(desktop, "7-home-once-another-cell-asks")
    in_for_you(desktop, "once-another-cell-asks")
    desktop.close_launcher()


def agents_after_a_session_ends(desktop: Desktop) -> None:
    """(8) Agents, opened just after a session ended: its window shut, its presence gone."""
    ended = "0a01-tern"
    windows = desktop.windows()
    said(f"windows before {ended} ends: {json.dumps(windows)[:2500]}")
    for one in windows:
        if ended in json.dumps(one).lower():
            desktop.as_account(f"niri msg action close-window --id {one['id']}")
    desktop.as_account(f"rm -f {PI_PRESENCE}/{ended}.json")
    desktop.answer("agents")
    shot(desktop, "8-agents-typed-just-after-a-session-ended")
    said(f"agents typed, the launcher shows: {json.dumps(desktop.showing())[:2500]}")
    desktop.step_in()
    time.sleep(3)
    shot(desktop, "8-agents-just-after-a-session-ended")
    said(f"in Agents, the launcher shows: {json.dumps(desktop.showing())[:2500]}")
    time.sleep(10)
    shot(desktop, "8-agents-ten-seconds-on")
    said(f"ten seconds on, Agents shows: {json.dumps(desktop.showing())[:2500]}")
    desktop.close_launcher()


def portal_to_what_needs_him(desktop: Desktop) -> None:
    """(2) Return on Portal while a cell asks: the cell that needs him, not the finder."""
    machine = desktop.machine
    before = {one["id"] for one in desktop.windows()}
    desktop.as_account("qs ipc call launcher toggle")
    desktop.launcher_ready()
    desktop.type_in("portal", selecting="Portal")
    machine.send_key("ret")
    opened: list[Json] = []

    def portal_opened(_last: bool) -> bool:
        opened[:] = [one for one in desktop.windows() if one["id"] not in before]
        return bool(opened)

    desktop_session.retry(portal_opened, timeout=STEP)
    said(f"Return on Portal opened: {json.dumps(opened)}")
    time.sleep(6)
    shot(desktop, "2-return-on-portal-while-a-cell-asks")
