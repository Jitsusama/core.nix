"""The desktop test's comes-back-after-a-boot area.

Here the machine is booted twice, which no other area does: sessions begun through the realm's
node on the first boot, four in windows and two with none, are read after the machine is
powered off and started again, with the node, the agents daemon and the shell the machine's own.
Each is begun once, through the node, with a window where it had one and none where it had
none, the one first begun under the fence under it again and the others under none, and none
is told to carry on, which only Joel's press tells. Who begins each is its node's to say, on
its row: where the node begins none, the shell by itself begins only what ran in no fence,
his press also what ran in one the harness's list names as the node does, and nothing one
whose list and node name two fences (KP0L6A, 2026-12-11). Joel, 2026-12-10 23:22Z,
after a restart: "I thought the reboot was supposed to auto-restart sessions? i had to do the
reopen all shit." The shell's own cases prove the walk on stand-ins for the node and the daemon
(modules/quickshell/tests/sessions-boot-reopens.qml); only a machine booted twice shows the
kernel's id for the boot moving, the node's kept holds, the daemon's kept places and the shell's
note of the boot it last started in meeting after one. The last case boots once more inside
its own, before any session of the boot before has said itself, and none is lost.

tests/desktop/desktop.nix runs it on two machines: one as a machine of Joel's is, its node told
to begin none after a boot, so the shell alone brings them back; and one with that word off
(`the-node-begins`), where the node's first look and the shell's walk each ask for the same
sessions and meet at the node. On both the count is taken only after the node's first look
in the new boot, which one session only the node knows of shows has come.

What stands in here: pi (tests/stand-ins/pi-stand-in.sh), so no conversation is resumed; its
presence, which the test says for it as pi would; and restore.json, the harness's list of what
the boot held, which the test writes as the harness does. pi's host isn't here at all.

It runs through pytest inside the driver (tests/lib/vm_pytest.py). Every test asks for the
desktop, started once a run (desktop_session.py), and lays down what it reads, so any runs
alone.
"""

from __future__ import annotations

import datetime as dt
import json
import shlex
import time
from typing import TYPE_CHECKING, NamedTuple

import vm_helpers
from desktop_session import ARRANGED, PI_PRESENCE, handing, kept, presents, retry, sitting

if TYPE_CHECKING:
    from desktop_session import Desktop, Sits

# Where each session's pi runs.
REEF = "/home/jitsusama/reef"
# How long every session may take to come back as it was after a boot, on a loaded builder.
BACK = dt.timedelta(seconds=300)
# What the shell's journal says as its first start in a boot brings back what the boot before
# ended, and as its walk is over.
BRINGS = "the shell's first start this boot reopens"
SETTLED = "sessions: reopening settled"
# The one begun under the fence, which whoever begins it after the boot begins under it again.
FENCED = "0b01-fenced"
# One begun under the fence that the harness's list says ran under the strict one: its node
# may begin it under its own word, and nothing else may, his press included.
DIFFERS = "0b01-differs"
# What the shell's journal says of one a walk leaves, after its id: for his press alone,
# since it ran in a fence, and for nothing here.
LEFT_TO_PRESS = "not reopened, since it ran in a fence, which only his press begins"
LEFT_TO_NONE = "not reopened, since nothing here may begin it"
# What his press tells each session it reaches, as its pi is begun.
PRESSED = "Reopen Them All in the launcher reached this session"
# One the node holds with no window that the harness's list leaves out, so the shell's walk
# never asks for it: only the node's own look after the boot can begin it, which shows that
# look has come.
UNLISTED = "0b01-unlisted"
# What the node's journal says at its first look where it was started to begin none.
BEGINS_NONE = "this node was started to begin no session again after a boot"
# What the shell's journal says where the boot before kept no place for any window.
NO_PLACES = "the boot before this one kept no places, so this start reopens none by itself"
# Reopen Them All, as the launcher lists it: in Now, in For You's Needs You, where the
# sessions to reopen wait on him. Agents lists them under Cells' Ended, which its daemon
# serves and the list leaves out.
REOPEN_ALL = (
    "collection:on\u203aon:waitingOnYou\u203aon:waitingOnYou:menu:needs"
    "\u203aagents:to-reopen\u203averb:agents:to-reopen:all"
)
# What each ostiole that runs says of itself, a line each: the real Ostiole keeps a file
# under the login's runtime folder for as long as it runs (modules/portal's stands.rs).
# Found, not globbed: the account's shell fails a pattern that matches nothing.
OSTIOLES = "find $XDG_RUNTIME_DIR/portal/open -type f -exec cat {} + 2>/dev/null; true"
# How the node says a kept hold stands where a boot now would bring its session back: its
# line is of this boot and its hold lies here, or its line is an earlier boot's, asked again.
BROUGHT_BACK = ("stands", "asked")


class Back(NamedTuple):
    """Where each window sat before a boot, and those nothing is to bring back unasked."""

    sat: dict[str, Sits]
    left: tuple[str, ...] = ()


def fence(session: str) -> str:
    """Give the fence a session was first begun under, as its record says it: fence or none."""
    return "fence" if session in (FENCED, DIFFERS) else "none"


def entry(session: str) -> dict[str, object]:
    """Give a session as the harness hands it over, its fence in its `env`."""
    asked = {"env": {"PI_SANDBOX": "fence"}} if fence(session) == "fence" else {}
    return {"id": session, "cwd": REEF, **asked}


def listed(session: str) -> dict[str, object]:
    """Give a session as the harness lists it for a boot: one says another fence than it ran in."""
    other = {"env": {"PI_SANDBOX": "strict"}} if session == DIFFERS else {}
    return {**entry(session), **other, "title": session}


def record(session: str) -> dict[str, str]:
    """Give what a session's record says beside what every record does, its fence said."""
    return {"cwd": REEF, "fence": fence(session)}


def journalled(desktop: Desktop, unit: str = "quickshell") -> str:
    """Give what a unit of the account's, the shell by default, has said since the last boot."""
    return desktop.as_account(f"journalctl --user --unit={unit} --boot --no-pager --output=cat")


def begun(desktop: Desktop, session: str) -> list[str]:
    """Give each start of a session's pi since the last was cleared.

    A line a start: its process, the fence its environment named or none, then all it was told.
    """
    return desktop.as_account(f"cat ~/pi-begun/{session} 2>/dev/null; true").splitlines()


def laid_down(
    desktop: Desktop, windowed: tuple[str, ...], quiet: tuple[str, ...]
) -> dict[str, Sits]:
    """Begin these through the shell and its node, and leave them as a boot's end finds them.

    Those `windowed` each get a window, the last moved to a workspace of its own, and those
    `quiet` none, as an orchestrator's in the background have none. Each says its record once
    its pi runs, the agents daemon keeps where each window sits, and restore.json lists them
    all for this boot. Gives where each window sat.
    """
    boot = desktop.as_account("cat /proc/sys/kernel/random/boot_id").strip()
    # Found, not globbed: the account's shell fails a pattern that matches nothing.
    desktop.as_account(
        f"touch ~/pi-stays && mkdir -p {REEF} ~/pi-begun && find ~/pi-begun -type f -delete"
    )
    every = windowed + quiet
    handing(
        desktop,
        [{**entry(one), **({"window": False} if one in quiet else {})} for one in every],
    )
    for at, one in enumerate(every):
        desktop.machine.wait_until_succeeds(
            desktop.in_session(f"test -s ~/pi-begun/{one} -a -s $XDG_RUNTIME_DIR/pi-owner-{one}"),
            timeout=dt.timedelta(seconds=120),
        )
        presents(desktop, one, f"BOOT{at:02}", record(one))
        first = begun(desktop, one)[0].split()[1]
        assert first == fence(one), f"{one} was first begun under {first}, not {fence(one)}"
    prefix = windowed[0][:5]
    aside = windowed[-1]

    def apart(last: bool) -> bool:
        sat = sitting(desktop, prefix)
        there = set(windowed) <= set(sat) and sat[aside][0] != sat[windowed[0]][0]
        assert there or not last, f"not each in its window, {aside} on its own workspace: {sat}"
        return there

    retry(lambda _: set(windowed) <= set(sitting(desktop, prefix)), timeout=BACK)
    [window] = [one for one in desktop.windows() if aside in (one["title"] or "")]
    desktop.as_account(
        f"niri msg action move-window-to-workspace --window-id {window['id']} --focus false"
        f" {sitting(desktop, prefix)[aside][0] + 1}"
    )
    retry(apart, timeout=dt.timedelta(seconds=30))
    sat = sitting(desktop, prefix)

    def places_kept(last: bool) -> bool:
        read = json.loads(desktop.as_account(f"cat {ARRANGED} 2>/dev/null || echo '{{}}'"))
        here = read.get("boots", {}).get(boot, {})
        whole = set(windowed) <= set(here) and not set(quiet) & set(here)
        whole = whole and here[aside].get("workspace") != here[windowed[0]].get("workspace")
        assert whole or not last, f"the agents daemon kept other places than these: {read}"
        return whole

    retry(places_kept, timeout=dt.timedelta(seconds=60))

    def lines_kept(last: bool) -> bool:
        # The node keeps a line of each hold at its look, a minute apart, and begins again
        # after a boot only what it kept a line of: a boot sooner than that look leaves it
        # none, as the first run of this test showed.
        told = desktop.as_account("mycelium --realm harbour holds kept").splitlines()
        standing = [
            one for one in every if any(f'"{one}"' in line and '"stands"' in line for line in told)
        ]
        assert standing == list(every) or not last, (
            f"the node keeps a line of only {standing} of {every}: {told}"
        )
        return standing == list(every)

    retry(lines_kept, timeout=dt.timedelta(seconds=180))
    kept(
        desktop,
        "~/.local/state/pi/restore.json",
        {
            "v": 1,
            "boot": boot,
            "sessions": [listed(one) for one in every if one != UNLISTED],
        },
    )
    return sat


def kept_lines(desktop: Desktop) -> list[dict[str, object]]:
    """Give what the node says of each hold it keeps to bring back after a boot."""
    told = desktop.as_account("mycelium --realm harbour holds kept").splitlines()
    return [json.loads(line) for line in told if line.startswith("{")]


def reopened_all(desktop: Desktop) -> str:
    """Press Reopen Them All once the launcher offers it, and give what the press answered."""

    def offered(last: bool) -> bool:
        there = f'"{REOPEN_ALL}"' in desktop.as_account("qs ipc call launcher list")
        assert there or not last, (
            "the launcher never offered Reopen Them All for what the boots before ended; the"
            f" shell said:\n{journalled(desktop)}"
        )
        return there

    retry(offered, timeout=dt.timedelta(seconds=120))
    return desktop.as_account(f"qs ipc call launcher run {shlex.quote(REOPEN_ALL)}").strip()


def gone_to(desktop: Desktop, address: str) -> str:
    """Find a cell in Agents by its address, press Return on it, and give what its row told.

    A cell is no row of the launcher's list, so it's found as Joel finds one, by typing in
    Agents, once the agents daemon has heard of it from the node. Its Return goes to it.
    """
    cell = f"cell:{address}"

    def found(last: bool) -> bool:
        desktop.launcher_left_closed()
        row = desktop.cell_found(address.lower(), "")
        there = bool(row) and row["is"] == cell and row["told"][:1] == ["\u21b5 go to"]
        assert there or not last, f"Agents never found {address} to go to: it found {row}"
        return there

    retry(found, timeout=dt.timedelta(seconds=120))
    told = str(desktop.showing()["selected"]["told"][:1])
    desktop.machine.send_key("ret")
    desktop.launcher_until(lambda shown: not shown["open"])
    return told


def begins_none(desktop: Desktop) -> bool:
    """Say whether this machine's node was started to begin none after a boot, as Joel's is."""
    said = desktop.as_account("systemctl --user show mycelium --property=Environment")
    return "MYCELIUM_BOOT_BEGINS_NONE" in said


def cleared(desktop: Desktop) -> None:
    """End each stand-in a test before left, with its record, its window and the harness's list.

    No window is left at all, so the next lay-down opens on the first workspace as a desktop
    just started does: one left behind held the first, and the sessions laid down after it
    sat a workspace further on than a boot could bring them back to.
    """
    desktop.launcher_left_closed()
    # A pattern its own shell's words don't match, so pkill ends only the stand-ins.
    desktop.as_account(
        f"rm -f {PI_PRESENCE}/boot*.json ~/.local/state/pi/restore.json;"
        " pkill -f 'sleep 60[0]'; true"
    )

    def gone(last: bool) -> bool:
        left = desktop.windows()
        for window in left:
            desktop.close(window)
        held = desktop.as_account("mycelium --realm harbour holds")
        ended = not left and '"0b0' not in held
        assert ended or not last, f"a test before left sessions: windows {left}, holds {held}"
        return ended

    retry(gone, timeout=dt.timedelta(seconds=60))


def says_its_record(desktop: Desktop, sessions: tuple[str, ...], said: set[str]) -> None:
    """Say the record of each begun since the boot that hasn't said one, as pi does."""
    for at, one in enumerate(sessions):
        if one not in said and begun(desktop, one):
            presents(desktop, one, f"BOOT{at:02}", record(one))
            said.add(one)


def booted_again(desktop: Desktop) -> None:
    """Power the machine off and start it, as a restart of Joel's does, to the shell's start.

    Nothing a boot's end takes is written by hand: each pi's start is counted afresh from here.
    """
    desktop.as_account("find ~/pi-begun -type f -delete")
    desktop.machine.shutdown()
    desktop.machine.start()
    desktop.start()


def packed(sits: dict[str, Sits]) -> dict[str, Sits]:
    """Give where each sits with its workspace counted among those that hold a session.

    The compositor keeps no empty workspace between two, so a window comes back on the same
    workspace among the sessions', with the same neighbours, and not always under its number.
    """
    spaces = sorted({sat[0] for sat in sits.values()})
    return {one: (spaces.index(sat[0]), sat[1], sat[2]) for one, sat in sits.items()}


def as_it_sat(now: dict[str, Sits], sat: dict[str, Sits], left: tuple[str, ...]) -> bool:
    """Say whether each window is back where it sat, but for those `left` with none yet.

    With one of a workspace's windows still to come, those back sit a column nearer than
    they did, so only the workspace each is on is held until every one is back.
    """
    if not left:
        return packed(now) == packed(sat)
    back = packed({one: where for one, where in sat.items() if one not in left})
    on = {one: where[0] for one, where in back.items()}
    return {one: where[0] for one, where in packed(now).items()} == on


def came_back(
    desktop: Desktop, windowed: tuple[str, ...], quiet: tuple[str, ...], back: Back
) -> str:
    """Wait until each the harness listed is back as it was, and give the shell's journal.

    Each pi says its record once it runs, as pi does, whoever began it. Those `back.left`
    names are waited for by nothing: no pi of theirs is to run, and no window come.
    """
    every = windowed + quiet
    wanted = set(every) - {UNLISTED} - set(back.left)
    prefix = windowed[0][:5]
    said: set[str] = set()
    deadline = time.monotonic() + (BACK * vm_helpers.pace(vm_helpers.busyness())).total_seconds()
    while True:
        says_its_record(desktop, every, said)
        now = sitting(desktop, prefix)
        if (
            said >= wanted
            and as_it_sat(now, back.sat, back.left)
            and SETTLED in (read := journalled(desktop))
        ):
            return read
        assert time.monotonic() < deadline, (
            f"not each back as it was: begun {sorted(said)} of {sorted(wanted)}, sitting {now},"
            f" wanted {back.sat} less {back.left}; the shell said:\n{journalled(desktop)}"
        )
        time.sleep(1)


def begun_once(desktop: Desktop, sessions: tuple[str, ...], pressed: tuple[str, ...] = ()) -> None:
    """Hold that each was begun once since the boot, through its node, under its own fence.

    Each was told nothing as it began, but those `pressed`: his press tells what it reaches
    to carry on, and a boot nobody pressed tells none.
    """
    holds = desktop.as_account("mycelium --realm harbour holds").splitlines()
    # Read now the node has looked: the shell's fall-back, a holder of its own, is one pi
    # and one hold too, so only its own word tells it from a begin through the node.
    after = journalled(desktop)
    for one in sessions:
        assert f"sessions: {one} begun by a holder of its own" not in after, (
            f"{one} was begun by a holder of the shell's own, not through its node: {after}"
        )
        starts = begun(desktop, one)
        assert len(starts) == 1, f"{one} was begun {len(starts)} times after the boot: {starts}"
        under, *told = starts[0].split()[1:]
        assert one in pressed or told == ["--session", one], (
            f"{one} was told something as a boot nobody pressed began it: {told}"
        )
        assert under == fence(one), (
            f"{one}, first begun under {fence(one)}, came back under {under}: {starts}"
        )
        held = [hold for hold in holds if f'"{one}"' in hold]
        assert len(held) == 1, f"the node holds {one} {len(held)} times: {holds}"


def his_press_brings(desktop: Desktop, every: tuple[str, ...], sat: dict[str, Sits]) -> None:
    """Press Reopen Them All and hold what it brings: the fenced one, once, under its fence.

    It comes back with no window, one ostiole opened on the cell it picks for all his press
    reaches, the rest sitting as they did, and is told to carry on. The one whose list and node
    name two fences is begun by his press no more than by the boot, said again. Both are read
    only once that walk has settled, so one begun late is counted.
    """
    settled = journalled(desktop).count(SETTLED)
    answered = reopened_all(desktop)
    said: set[str] = set()

    def whole(last: bool) -> bool:
        says_its_record(desktop, every, said)
        # Each ostiole's line is its terminal's process, then its cell: named none, it picks.
        now, shown = sitting(desktop, every[0][:5]), desktop.as_account(OSTIOLES).split()[1::2]
        back = (
            bool(begun(desktop, FENCED))
            and len(shown) == 1
            and as_it_sat(now, sat, (FENCED,))
            and journalled(desktop).count(SETTLED) > settled
        )
        assert back or not last, (
            f"his Reopen Them All, answered {answered}, didn't bring {FENCED} back with no window"
            f" in one ostiole, the rest as they sat: begun {begun(desktop, FENCED)},"
            f" ostioles on {shown}, sitting {now}, wanted {sat}; said:\n{journalled(desktop)}"
        )
        return back

    retry(whole, timeout=BACK)
    starts = begun(desktop, FENCED)
    assert len(starts) == 1, f"his press began {FENCED} {len(starts)} times: {starts}"
    assert starts[0].split()[1] == "fence", (
        f"{FENCED}, first begun under the fence, came back at his press under another: {starts}"
    )
    assert PRESSED in starts[0], f"his press told {FENCED} nothing as it began it: {starts}"
    read = journalled(desktop)
    assert not begun(desktop, DIFFERS), (
        f"{DIFFERS}, whose list and node name two fences, was begun at his press:"
        f" {begun(desktop, DIFFERS)}"
    )
    said_left = read.count(f"sessions: {DIFFERS} {LEFT_TO_NONE}")
    assert said_left > 1, (
        f"the shell said {said_left} times that it left {DIFFERS}, not once for the boot and"
        f" once for his press; it said:\n{read}"
    )


def left_for_him(desktop: Desktop, press: tuple[str, ...], none: tuple[str, ...]) -> None:
    """Hold that a boot nobody pressed began none of these, and that the shell said why."""
    read = journalled(desktop)
    for one, why in [(one, LEFT_TO_PRESS) for one in press] + [(one, LEFT_TO_NONE) for one in none]:
        assert not begun(desktop, one), (
            f"{one}, which no boot may begin by itself, was begun: {begun(desktop, one)}"
        )
        assert f"sessions: {one} {why}" in read, (
            f"the shell didn't say it left {one} ({why}); it said:\n{read}"
        )


def test_a_boot_brings_each_session_back_once_as_it_was_and_tells_none(desktop: Desktop) -> None:
    """After a real boot each session is begun once, through the node, as it was, told nothing.

    Four sat in windows, one of them begun under the fence and one on a workspace of its own,
    and two were held with no window, one of them under the fence where the harness's list
    says the strict one. With the node told to begin none, as a machine of Joel's is, the
    shell's first start in the boot begins through the node each that ran in no fence. With
    that word off, the node's first look begins each of those, and the shell's walk asks no
    start of any and joins each hold. Either way the two that ran in a fence are begun by
    neither, the node leaving each to a hand and the shell saying why: his Reopen Them All
    then brings the fenced one back with no window, once, under its fence, told to carry
    on, in one ostiole on a cell it picks, and still not the one whose list and node name two
    fences, which nothing here may begin. Either way one pi a session.

    Each is counted only once the node's first look after the boot has come, a minute or so
    into it, so a look that came after the shell's walk began none a second time. One more was
    held with no window and is on no list of the harness's, so the shell never asks for it:
    the node told to begin none leaves it, and the node left to begin each begins it, once.
    """
    windowed = ("0b01-lead", FENCED, "0b01-beside", "0b01-aside")
    quiet = ("0b01-quiet", DIFFERS, UNLISTED)
    every = tuple(one for one in windowed + quiet if one != UNLISTED)
    cleared(desktop)
    sat = laid_down(desktop, windowed, quiet)
    booted_again(desktop)
    word = begins_none(desktop)
    left = (FENCED, DIFFERS)
    unasked = tuple(one for one in every if one not in left)
    read = came_back(desktop, windowed, quiet, Back(sat, left))

    def looked(last: bool) -> bool:
        node = journalled(desktop, "mycelium")
        came = BEGINS_NONE in node if word else bool(begun(desktop, UNLISTED))
        assert came or not last, f"the node's first look after the boot hasn't come: {node}"
        return came

    retry(looked, timeout=BACK)
    by_the_shell = [one for one in every if f"report[resumed session {one}" in read]
    print(
        f"the node is {'told to begin none' if word else 'left to begin each'} after a boot;"
        f" begun by the shell's ask: {by_the_shell}; the shell said:\n{read}\n"
        f"and its node said:\n{journalled(desktop, 'mycelium')}"
    )
    # With the word off the node may have begun each before the shell first looked, and one
    # that runs here is the shell's to join only where a place was kept, so how many its walk
    # counted is read only where the shell alone brings them.
    assert not word or f"{BRINGS} {len(unasked)} of the {len(every)} sessions" in read, (
        f"the shell's first start this boot didn't bring back {len(unasked)} of"
        f" {len(every)}: {read}"
    )
    begun_once(desktop, unasked)
    unlisted = begun(desktop, UNLISTED)
    assert len(unlisted) == (0 if word else 1), (
        f"{UNLISTED}, which only the node could begin, was begun {len(unlisted)} times by a"
        f" node {'told to begin none' if word else 'left to begin each'}: {unlisted}"
    )
    if word:
        assert by_the_shell == list(unasked), (
            f"with its node told to begin none, the shell began {by_the_shell}, not"
            f" {unasked}: {read}"
        )
    titles = [window["title"] or "" for window in desktop.windows()]
    assert not [title for title in titles if quiet[0] in title], (
        f"{quiet[0]}, held with no window before the boot, got one: {titles}"
    )
    carried = [
        line for line in read.splitlines() if "told to carry on" in line and BRINGS not in line
    ]
    assert not carried, f"a boot nobody pressed told a session to carry on: {carried}"
    left_for_him(desktop, (FENCED,), (DIFFERS,))
    his_press_brings(desktop, windowed + quiet, sat)


def test_a_boot_that_kept_no_places_begins_none_unasked_and_his_press_brings_each_once(
    desktop: Desktop,
) -> None:
    """Where the boot before kept no places, the shell begins none itself, and says so.

    Which session had a window isn't known then, and each would get one. With the node told
    to begin none, nothing runs until Reopen Them All, which begins each once with no window
    and opens one ostiole, named no cell. With that word off the node's look begins each so:
    they are then none to reopen, each is a cell found in Agents, and going to it ends in
    an ostiole on its hold. Either way no session has a window, and none is begun twice.
    """
    cleared(desktop)
    sessions = ("0b02-one", "0b02-two")
    laid_down(desktop, sessions, ())
    # As a boot whose agents daemon kept none: it is stopped, and no place is on file.
    desktop.as_account("systemctl --user stop agents")
    kept(desktop, ARRANGED, {"v": 1, "boots": {}, "others": {}})
    booted_again(desktop)
    word = begins_none(desktop)
    said: set[str] = set()

    def decided(last: bool) -> bool:
        says_its_record(desktop, sessions, said)
        shell, node = journalled(desktop), journalled(desktop, "mycelium")
        looked = BEGINS_NONE in node if word else said == set(sessions)
        whole = NO_PLACES in shell and looked
        assert whole or not last, (
            f"the shell didn't say it reopens none, or its node's look hasn't come (begun"
            f" {sorted(said)}); the shell said:\n{shell}\nand its node said:\n{node}"
        )
        return whole

    retry(decided, timeout=BACK)
    before = {one: begun(desktop, one) for one in sessions}
    listed = desktop.as_account("qs ipc call launcher list").splitlines()
    offered = [row for row in listed if "0b02" in row or "reopen" in row.lower()]
    print(
        f"the node is {'told to begin none' if word else 'left to begin each'} after a boot"
        f" that kept no places; begun before his press: {before}; the launcher offers:"
        f" {offered}; the shell said:\n{journalled(desktop)}\n"
        f"and its node said:\n{journalled(desktop, 'mycelium')}"
    )
    wanted = 0 if word else 1
    assert all(len(starts) == wanted for starts in before.values()), (
        f"before his press each was to be begun {wanted} times: {before}"
    )
    assert not sitting(desktop, "0b02-"), (
        f"a boot that kept no places opened a window unasked: {sitting(desktop, '0b02-')}"
    )
    # His press: Reopen Them All where none runs, which begins each with no window and opens
    # one ostiole that picks its cell. Where the node began each they are none to reopen, each a
    # cell of Agents whose Return goes to it in an ostiole, the first press opening one on its
    # cell and the second turning that one to its own. Either way one stands, and no window.
    for press in [REOPEN_ALL] if word else [f"BOOT{at:02}" for at in (0, 1)]:
        ran = reopened_all(desktop) if word else gone_to(desktop, press)

        def reached(last: bool, press: str = press, ran: str = ran) -> bool:
            says_its_record(desktop, sessions, said)
            # Each ostiole's line is its terminal's process, then its cell.
            now, shown = sitting(desktop, "0b02-"), desktop.as_account(OSTIOLES).split()[1::2]
            began = all(begun(desktop, one) for one in sessions)
            whole = began and not now and (len(shown) == 1 if word else shown == [press])
            assert whole or not last, (
                f"his press of {press}, answered {ran}, left windows {now} and ostioles on"
                f" {shown}, each begun: {began}; the shell said:\n{journalled(desktop)}"
            )
            return whole

        retry(reached, timeout=BACK)
    for one in sessions:
        starts = begun(desktop, one)
        assert len(starts) == 1, f"{one} was begun {len(starts)} times by his press: {starts}"


def test_a_node_silent_through_one_start_leaves_that_session_one_pi(desktop: Desktop) -> None:
    """A node that falls silent as the shell asks one start leaves that session begun once.

    The shell begins each through its node, and by a holder of its own only where the node
    gave no answer: to the start, then to each listing of its holds through the node's minute
    and its holder's start. Here the node is stopped as the second session's start is asked
    after the boot, and let go on only once the shell has said it begins that one itself, so
    the ask the node never read lies before it as it wakes. That session has one pi all the
    same, counted after the node's next look, and the one before it came back as any does.

    A node left to begin each begins that session itself: the shell asks no start of it and
    begins no holder, saying so, so the node is never stopped, and what is held there is
    that it has one pi, said in what the case prints. The shell says so one of two ways, by
    whether the node's hold of that session is listed yet as the shell comes to it: that its
    node begins it, or that a hold here resumes it already. Only the first was taken, so on a
    machine whose node began it before the shell looked the case waited out its patience for
    a line that could not come.
    """
    cleared(desktop)
    windowed = ("0b03-prompt", "0b03-slow")
    quiet = (UNLISTED,)
    sat = laid_down(desktop, windowed, quiet)
    desktop.as_account(f"printf %s {windowed[1]} > ~/slow-start")
    booted_again(desktop)
    word = begins_none(desktop)
    # With why, which tells a node that gave no answer from one that refused or said nothing
    # the shell could read, after either of which the shell begins it at once.
    own = (
        f"sessions: {windowed[1]} begun by a holder of its own, since its node began none:"
        ' "its node gave no answer in time"'
    )

    def ahead(read: str) -> bool:
        """Say whether the shell left it to its node, which begins it, and asked no start."""
        left = f"sessions: {windowed[1]} not begun"
        resumed = any(
            f"{left}, since the hold " in line and "here resumes it already" in line
            for line in read.splitlines()
        )
        return not word and (f"{left} and no start asked of" in read or resumed)

    def begun_alone(last: bool) -> bool:
        read = journalled(desktop)
        came = own in read or ahead(read)
        assert came or not last, (
            f"the shell never began {windowed[1]} by a holder of its own with its node"
            f" stopped and unanswering; it said:\n{read}"
        )
        return came

    try:
        retry(begun_alone, timeout=BACK)
    finally:
        desktop.as_account("rm -f ~/slow-start; systemctl --user kill --signal=CONT mycelium")
    read = came_back(desktop, windowed, quiet, Back(sat))

    def looked(last: bool) -> bool:
        node = journalled(desktop, "mycelium")
        came = BEGINS_NONE in node if word else bool(begun(desktop, UNLISTED))
        assert came or not last, f"the node's look after it went on hasn't come: {node}"
        return came

    retry(looked, timeout=BACK)
    holds = desktop.as_account("mycelium --realm harbour holds").splitlines()
    print(
        f"the node, {'told to begin none' if word else 'left to begin each'}, "
        + (
            f"began {windowed[1]} itself, the shell asking no start, so it was never stopped"
            if ahead(journalled(desktop))
            else f"was stopped as {windowed[1]}'s start was asked"
        )
        + f"; it holds {holds}; the shell said:\n{read}\n"
        f"and its node said:\n{journalled(desktop, 'mycelium')}"
    )
    for one in windowed:
        starts = begun(desktop, one)
        assert len(starts) == 1, f"{one} was begun {len(starts)} times: {starts}"
        held = [hold for hold in holds if f'"{one}"' in hold]
        assert len(held) <= 1, f"the node holds {one} {len(held)} times: {holds}"


def test_a_second_boot_before_any_session_says_itself_loses_none(desktop: Desktop) -> None:
    """A boot that follows another before any session said itself still brings each back once.

    A restart's first seconds: each session's pi is begun and none has yet read its log and
    said its record, so the node knows no session as standing in its new hold and the agents
    daemon no window as a session's. The node once kept no line of a hold begun then, and
    where the shell had begun a session before the node first looked, that look let its old
    line go, so a second boot in those seconds lost every such session with no word
    (mycelium's #2665, KP0L6A's term for taking the word off Joel's machines). Here no record
    is said through the whole first boot, so the machine is powered off again as those
    seconds leave it, however long that boot ran: no time is judged.

    Where the node begins each, it says before that second power-off that it keeps a line
    that a boot would bring back of every one but the fenced one, the one only it knows of
    among them, and after it the node begins each it can. Where it is told to begin none, as
    a machine of Joel's is, it still keeps each to be told, and the first boot's shell
    begins each it may. Either way the fenced one waits for his press. Each the first boot
    began has one pi as it is powered off. Either way what is not back once the node has
    looked
    comes back at his Reopen Them All, the fenced one under its fence, each begun through
    its node and none by a holder of the shell's own, and each has one pi: the shell's own
    once waits for
    the harness to name the boot just ended, which a boot no session said itself in may
    never be, so the case holds no more of the shell than that his press loses none. The one
    only the node knows of stays ended where the node begins none.
    """
    windowed = ("0b01-again", FENCED, "0b01-apart")
    quiet = ("0b01-still", UNLISTED)
    every = windowed + quiet
    listed = tuple(one for one in every if one != UNLISTED)
    cleared(desktop)
    laid_down(desktop, windowed, quiet)
    word = begins_none(desktop)
    booted_again(desktop)

    def first_seconds(last: bool) -> bool:
        """Say whether the first boot began each, its node's first look come, none said."""
        started = [one for one in every if begun(desktop, one)]
        lines, node = kept_lines(desktop), journalled(desktop, "mycelium")
        keeps = [
            one
            for one in every
            if any(row.get("session") == one and row.get("state") in BROUGHT_BACK for row in lines)
        ]
        # The shell begins by itself only what ran in no fence and the node leaves such a
        # line to a hand, so the fenced one is begun by neither until his press.
        unfenced = [one for one in every if one != FENCED]
        whole = (
            started == [one for one in listed if one != FENCED] and BEGINS_NONE in node
            if word
            else started == unfenced and keeps == unfenced
        )
        assert whole or not last, (
            f"a boot in whose first seconds no session said itself began {started} of {every},"
            f" and its node keeps a line that a second boot would bring back of only {keeps}:"
            f" {lines}; the shell said:\n{journalled(desktop)}\nand its node said:\n{node}"
        )
        return whole

    retry(first_seconds, timeout=BACK)
    print(
        f"before the second boot the node, {'told to begin none' if word else 'left to begin each'}"
        f", kept {kept_lines(desktop)}; the shell said:\n{journalled(desktop)}"
    )
    twice = {one: begun(desktop, one) for one in every if len(begun(desktop, one)) > 1}
    assert not twice, f"the first boot began a session more than once: {twice}"
    booted_again(desktop)
    said: set[str] = set()
    due = listed if word else every

    def looked(last: bool) -> bool:
        """Say whether the second boot's node has looked: begun none, or the one only it knows."""
        says_its_record(desktop, every, said)
        node = journalled(desktop, "mycelium")
        came = BEGINS_NONE in node if word else bool(begun(desktop, UNLISTED))
        assert came or not last, (
            f"after the second boot the node hadn't looked: said {sorted(said)}; the shell"
            f" said:\n{journalled(desktop)}\nand its node said:\n{node}"
        )
        return came

    retry(looked, timeout=BACK)
    unasked = {one: begun(desktop, one) for one in every}
    pressed = ""
    if not all(unasked[one] for one in due):
        pressed = reopened_all(desktop)

        def each_back(last: bool) -> bool:
            says_its_record(desktop, every, said)
            back = [one for one in due if begun(desktop, one)]
            assert back == list(due) or not last, (
                f"his Reopen Them All, answered {pressed}, brought back only {back} of"
                f" {due}; the shell said:\n{journalled(desktop)}\nand its node said:\n"
                f"{journalled(desktop, 'mycelium')}"
            )
            return back == list(due)

        retry(each_back, timeout=BACK)
        # Counted once his press's walk has settled, so one it began late is counted too.
        retry(lambda _: SETTLED in journalled(desktop), timeout=BACK)
    holds = desktop.as_account("mycelium --realm harbour holds").splitlines()
    print(
        f"after the second boot, begun unasked: {unasked}; his press answered {pressed!r};"
        f" the node holds {holds}; the shell said:\n{journalled(desktop)}\n"
        f"and its node said:\n{journalled(desktop, 'mycelium')}"
    )
    begun_once(desktop, due, tuple(one for one in due if not unasked[one]))
    assert not word or not begun(desktop, UNLISTED), (
        f"{UNLISTED}, which only the node could begin, was begun by a node told to begin"
        f" none: {begun(desktop, UNLISTED)}"
    )
