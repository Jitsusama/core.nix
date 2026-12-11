"""The desktop test's comes-back-after-a-boot area.

Here the machine is booted twice, which no other area does: sessions begun through the realm's
node on the first boot, three in windows and one with none, are read after the machine is
powered off and started again, with the node, the agents daemon and the shell the machine's own.
Each is begun once, through the node, with a window where it had one and none where it had
none, and none is told to carry on, which only Joel's press tells. Joel, 2026-12-10 23:22Z,
after a restart: "I thought the reboot was supposed to auto-restart sessions? i had to do the
reopen all shit." The shell's own cases prove the walk on stand-ins for the node and the daemon
(modules/quickshell/tests/sessions-boot-reopens.qml); only a machine booted twice shows the
kernel's id for the boot moving, the node's kept holds, the daemon's kept places and the shell's
note of the boot it last started in meeting after one.

tests/desktop/desktop.nix runs it on two machines: one as a machine of Joel's is, its node told
to begin none after a boot, so the shell alone brings them back; and one with that word off
(`the-node-begins`), where the node's first look and the shell's walk each ask for the same
sessions and meet at the node.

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
import time
from typing import TYPE_CHECKING

import vm_helpers
from desktop_session import ARRANGED, handing, kept, presents, retry, sitting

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


def journalled(desktop: Desktop) -> str:
    """Give what the shell has said to its journal since the machine last started."""
    return desktop.as_account("journalctl --user --unit=quickshell --boot --no-pager --output=cat")


def begun(desktop: Desktop, session: str) -> list[str]:
    """Give each start of a session's pi since the last was cleared, with what it was told."""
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
        [{"id": one, "cwd": REEF, **({"window": False} if one in quiet else {})} for one in every],
    )
    for at, one in enumerate(every):
        desktop.machine.wait_until_succeeds(
            desktop.in_session(f"test -s ~/pi-begun/{one} -a -s $XDG_RUNTIME_DIR/pi-owner-{one}"),
            timeout=dt.timedelta(seconds=120),
        )
        presents(desktop, one, f"BOOT{at:02}", {"cwd": REEF})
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
    kept(
        desktop,
        "~/.local/state/pi/restore.json",
        {
            "v": 1,
            "boot": boot,
            "sessions": [{"id": one, "cwd": REEF, "title": one} for one in every],
        },
    )
    return sat


def booted_again(desktop: Desktop) -> None:
    """Power the machine off and start it, as a restart of Joel's does, to the shell's start.

    Nothing a boot's end takes is written by hand: each pi's start is counted afresh from here.
    """
    desktop.as_account("find ~/pi-begun -type f -delete")
    desktop.machine.shutdown()
    desktop.machine.start()
    desktop.start()


def came_back(
    desktop: Desktop, windowed: tuple[str, ...], quiet: tuple[str, ...], sat: dict[str, Sits]
) -> str:
    """Wait until every one is back as it was, saying each one's record, and give the journal.

    Each pi says its record once it runs, as pi does, whoever began it.
    """
    every = windowed + quiet
    prefix = windowed[0][:5]
    said: set[str] = set()
    deadline = time.monotonic() + (BACK * vm_helpers.pace(vm_helpers.busyness())).total_seconds()
    while True:
        for at, one in enumerate(every):
            if one not in said and begun(desktop, one):
                presents(desktop, one, f"BOOT{at:02}", {"cwd": REEF})
                said.add(one)
        now = sitting(desktop, prefix)
        if said == set(every) and now == sat and SETTLED in (read := journalled(desktop)):
            return read
        assert time.monotonic() < deadline, (
            f"not each back as it was: begun {sorted(said)} of {sorted(every)}, sitting {now},"
            f" wanted {sat}; the shell said:\n{journalled(desktop)}"
        )
        time.sleep(1)


def test_a_boot_brings_each_session_back_once_as_it_was_and_tells_none(desktop: Desktop) -> None:
    """After a real boot each session is begun once, through the node, as it was, told nothing.

    Three sat in windows, one on a workspace of its own, and one was held with no window. With
    the node told to begin none, as a machine of Joel's is, the shell's first start in the boot
    begins each through the node; with that word off, the node's first look begins them and the
    shell's walk, asking the node, finds each hold and joins it. Either way one pi a session.
    """
    windowed = ("0b01-lead", "0b01-beside", "0b01-aside")
    quiet = ("0b01-quiet",)
    every = windowed + quiet
    sat = laid_down(desktop, windowed, quiet)
    booted_again(desktop)
    read = came_back(desktop, windowed, quiet, sat)
    word = "MYCELIUM_BOOT_BEGINS_NONE" in desktop.as_account(
        "systemctl --user show mycelium --property=Environment"
    )
    by_the_shell = [one for one in every if f"report[resumed session {one}" in read]
    print(
        f"the node is {'told to begin none' if word else 'left to begin each'} after a boot;"
        f" begun by the shell's ask: {by_the_shell}; the shell said:\n{read}"
    )
    # With the word off the node may have begun each before the shell first looked, and one
    # that runs here is the shell's to join only where a place was kept, so how many its walk
    # counted is read only where the shell alone brings them.
    assert not word or f"{BRINGS} {len(every)} of the {len(every)} sessions" in read, (
        f"the shell's first start this boot didn't bring back all {len(every)}: {read}"
    )
    holds = desktop.as_account("mycelium --realm harbour holds").splitlines()
    for one in every:
        starts = begun(desktop, one)
        assert len(starts) == 1, f"{one} was begun {len(starts)} times after the boot: {starts}"
        told = starts[0].split()[1:]
        assert told == ["--session", one], f"{one} was told something as it began: {told}"
        held = [hold for hold in holds if f'"{one}"' in hold]
        assert len(held) == 1, f"the node holds {one} {len(held)} times: {holds}"
    if word:
        assert by_the_shell == list(every), (
            f"with its node told to begin none, the shell began only {by_the_shell}: {read}"
        )
    titles = [window["title"] or "" for window in desktop.windows()]
    assert not [title for title in titles if quiet[0] in title], (
        f"{quiet[0]}, held with no window before the boot, got one: {titles}"
    )
    carried = [
        line for line in read.splitlines() if "told to carry on" in line and BRINGS not in line
    ]
    assert not carried, f"a boot nobody pressed told a session to carry on: {carried}"
