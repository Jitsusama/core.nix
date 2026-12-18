"""An agent's row in the launcher does, on Return, the act its state makes harmless, on niri.

modules/quickshell/checks/agents.nix runs this through pytest in tests/lib/nested-niri.sh. The
sessions are the realm's own mycelium node's, which reads the presence records laid here as pi lays
them, each owned by this test's own process so the node judges it alive; the shell knows them
from the node alone. A listening session's Return asks what to say to it, and a paused one's
lands on Resume, which a second Return sends it; Ctrl+] still steps into all of either's acts.
What Joel says to one shows under the field, sent, then how its row says it stands, then its
answer.
A session's Close asks first, saying what of it stays, and y steers it a close from Joel.
A drawer's eyebrow names the repo a record says, rather than the folder it works in. One past
80% of its context says how full first, in the warning's hue, and its drawer its figures. A
drawer's first screen says how a session stands, its quest, what it landed last and its
figures, and what its quest is about, which runs long, comes last. Landed lists what landed,
saying how many landed today; what says what to try waits in For You until it's read, its
Return stepping into it in Landed, then stands in For You's History. Both
sit under an orchestrator at work, so they fold into one row after its own, which Return steps
into, and typing still finds each. Of two sessions the last boot left to reopen, the one whose
folder is gone says so on its row before Return, holds only Forget It, and Reopen Them All
counts only the other. Home's Agents row, and the row "agents" finds, say how they stand
together and what they spent today, as spend-watch sums it. Two orchestrators the harness lists,
closed, stand dimmed at the tree's end, the one last live first, each saying what its
orchestration spent today only where it spent anything, Return reopening it. A session closed
this boot, its owner gone, stands alone in Recent, after Landed and before Start a Session,
saying when it closed and where it ran. A folder the disk guard measured offers to talk to the
session working in it, by its title and how it stands, and what Joel tells it reaches its inbox
with the folder and its size. A look's choice, stepped into from For You, reaches the session
that left it as an answer, and its row says so until the session writes it resolved. A look a
link names before For You has heard its looks is walked to once they're heard, the foot keeping
what was told while shut, and nowhere once a key took the cursor. Machine holds Cells, a door
to this machine's page in Agents found by its place alone, and a landing holds Its Cell second,
a door to its session's page; Ctrl+O comes back from either. Shut, a
session arriving with a landing makes none of Agents' rows,
which show both once it opens, and a change to its rows isn't told the shell at once, but told it
at once as it opens.

Long because every case here shares one shell, its node and its sessions, started once a run,
which cost more than all the cases, so splitting it would start them twice.
"""

from __future__ import annotations

import contextlib
import json
import logging
import os
import re
import shlex
import signal
import socket
import subprocess
import sys
import time
from datetime import UTC, datetime, timedelta
from pathlib import Path
from typing import TYPE_CHECKING, Any, cast

import launcher_on_niri
import pytest

if TYPE_CHECKING:
    from collections.abc import Callable, Collection, Iterator, Mapping

    from launcher_on_niri import Json, Shell

REALM = "harbour"
# Who the talk line's foot says hears a line said to no session: the void, on the realm the
# node here keeps, which a line typed there speaks to.
HEARS = f"to the void on {REALM}"
STATE = Path(os.environ["XDG_STATE_HOME"])
PRESENCE = STATE / "pi/agentic-harness.pi/mesh-workflow/presence"
STEER = STATE / "pi/agentic-harness.pi/steer"
# Where the harness marks each session it parks, a JSON file named by its id, which the node
# reads to call one whose owner is gone parked rather than closed.
PARKS = STATE / "pi/agentic-harness.pi/park-workflow/parked"
NODE = Path(os.environ["XDG_RUNTIME_DIR"]) / "mycelium" / f"{REALM}.sock"
# The node's process once the shell's fixture started it, for a case that holds it stopped.
NODE_RAN: list[int] = []
# The agents daemon's, likewise, for a case that holds its answer back.
ROWS_RAN: list[int] = []
# Where the agents daemon serves Agents' rows, as its unit's socket is.
ROWS = Path(os.environ["XDG_RUNTIME_DIR"]) / "daemons" / "agents.sock"
# The realm's map as the daemon is told of it, as the account's unit tells it where local-sites
# serves one, and where the check's stand-in for xdg-open writes each link it's asked to open.
MAP = "http://sites.localhost:8484/mycelium/"
OPENED = Path(os.environ["XDG_RUNTIME_DIR"]) / "opened"
RESTORE = STATE / "pi/restore.json"
# Where the last boot's two sessions to reopen ran: one still there, one given back.
KEPT = Path.home() / "harbour"
GIVEN_BACK = Path.home() / "trees/given-back"


def lost_on_the_last_boot() -> None:
    """Lay what the harness keeps of the last boot: two sessions, one whose folder is gone."""
    KEPT.mkdir(parents=True, exist_ok=True)
    lost = [("01b2-harbour", "HARBOR", "Harbour", KEPT), ("01b3-given", "GIVENB", "Given Back",
             GIVEN_BACK)]  # fmt: skip
    RESTORE.parent.mkdir(parents=True, exist_ok=True)
    sessions = [{"id": key, "address": address, "title": title, "cwd": str(cwd), "lostAt": 1}
                for key, address, title, cwd in lost]  # fmt: skip
    RESTORE.write_text(json.dumps({"v": 1, "boot": "an-earlier-boot", "sessions": sessions}))


# What spend-watch writes for the launcher, here the day's spend, whole and of agents alone.
SPEND = Path(os.environ["XDG_RUNTIME_DIR"]) / "spend-watch" / "collection.json"
# The day's whole spend and the agents' part of it, at two amounts, so a case that reads the
# agents' says it read that one: Agents says the agents' and never the day's whole.
SPENT = {"v": 2, "today": "$290", "agentsToday": "$214"}
WORKFLOW = STATE / "pi/agentic-harness.pi/quest-workflow"
# Two orchestrators closed, by address, short name, quest's title and when each was last live:
# Lamplight the later, though the harness lists it second.
CLOSED = [
    ("BEACON", "Beacon", "Light the beacon", "2026-11-06T22:00:00Z"),
    ("LAMPLT", "Lamplight", "Keep the lamp lit", "2026-11-07T04:00:00Z"),
]


def orchestrators_listed() -> None:
    """Lay what the harness keeps of its orchestrators: the one at work, and two closed."""
    WORKFLOW.mkdir(parents=True, exist_ok=True)
    listed = [{"quest": "QEST-20261107-BOSSES", "address": "BOSSES",
               "title": "Orchestrating Quest"}]  # fmt: skip
    quests = []
    for address, short, title, at in CLOSED:
        quest = f"QEST-20261107-{address}"
        listed.append({"quest": quest, "address": address, "title": title, "short": short})
        resume = {"id": f"01b4-{address.lower()}", "cwd": str(KEPT), "at": at}
        quests.append({"id": quest, "address": address, "title": title, "status": "active",
                       "resume": resume, "start": str(KEPT)})  # fmt: skip
    (WORKFLOW / "orchestrators.json").write_text(json.dumps({"orchestrators": listed}))
    (WORKFLOW / "quests.json").write_text(json.dumps({"quests": quests}))


# What the paused session landed, newest first: a change merged, a plan item ticked alone, which
# Landed leaves out, and a change saying what to try.
STOPPED = "An Agent's Stop Waits for a Second Return"
CLOSING = "A Session Closes From the Launcher"
# Its line for Joel, which names it by what to try, its first sentence, in Landed and To Try
# alike, and says the rest in its drawer (VKCF3Z, c2d01d53).
TRY_FIRST = "Press d on a session."
TRY_REST = "It asks what stays before it closes."
TRY = f"{TRY_FIRST} {TRY_REST}"
ORCHESTRATING = "Orchestrating Quest"
# How many times the drawer case goes down and back up between two sessions.
ARROWS_PAST = 3
# A dozen cells that share a word, by the word each has alone.
DOZEN = (
    "Anchor", "Buoy", "Cable", "Dory", "Eddy", "Floe",
    "Gull", "Hull", "Isle", "Jetty", "Keel", "Lamp",
)  # fmt: skip
# What making a cell's row makes: the row, and its Return, an act of the shell's own.
ROW_AND_RETURN = 2
# The parts of Agents' top that say what the machine's processors and disks measure. The
# agents daemon tells both anew as its node measures them, and Agents makes both again as
# the telling is taken, whatever was typed and whichever cell changed: on a builder at work a
# telling came 9 s to a minute apart, Footprint's "37.4 cores" then "38.4 cores" and
# Machines' "39% of 96 cores" then "40%" (2026-12-18).
MEASURED = ("row:mycelium:machines", "row:mycelium:footprint")
# Past the two seconds a session's drawer kept on its row once took to tell its answer read:
# a shell that still read by a stay would have said so by then.
PAST_A_STAY = 2.5
# The pointer's stops down the launcher's card, close enough that it passes over every row.
POINTER_STOPS = 24
# Long past a round trip to the lab's agents daemon, a few milliseconds, so a drawer watched
# ahead as another is drawn is held by then.
PAST_A_ROUND_TRIP = 0.5
# What a session works on, as pi says it: its quest's title, then its summary, which runs to
# about 290 letters on every real session.
WORKS_ON = (
    "Listening Quest: A builder under the owner's plan, which keeps the launcher's agents"
    " quiet, told and easy to read: every session says how it stands, what it does, what it"
    " spent and what it needs from Joel, from the node, with nothing guessed and nothing"
    " said twice, held to the launcher's family and its keys."
)
# They landed minutes before the walk, inside the day a landing waits in To Try for.
LANDED = datetime.now(UTC)
LANDINGS = [
    {"at": (LANDED - timedelta(minutes=1)).isoformat(), "ref": "core.nix#2140", "what": STOPPED},
    {
        "at": (LANDED - timedelta(minutes=2)).isoformat(),
        "ref": "PLAN-20261107-PAUSED#2",
        "what": "Ticked alone",
    },
    {
        "at": (LANDED - timedelta(minutes=3)).isoformat(),
        "ref": "core.nix#2138",
        "what": CLOSING,
        "person": TRY,
        # Said as one to try: a landing that says no kind asks nothing.
        "noticeKind": "interest",
    },
]
# The three lines the paused session pins above its input, as the harness says them into its
# presence, said as the walk began: no earlier than its newest landing, so what it says it
# landed is its last landing.
STRIP = {
    part: {"text": said, "at": LANDED.isoformat()}
    for part, said in (
        ("now", "Mending the foot"),
        ("waitingOn", "Its gate"),
        ("landed", "Rows are served: merged"),
    )
}
# Landed holds hundreds on Joel's shell, so a run of older ones, past To Try's day and today's
# count, each going nowhere but read, as the first two do: rows saying the same keys. They
# run back from noon two days before, so they land on one day whatever the hour: run back
# from the minute the walk began, a walk soon after midnight split them over two days.
EARLIER = 40
EARLIER_FROM = (
    (LANDED - timedelta(days=2)).astimezone().replace(hour=12, minute=0, second=0, microsecond=0)
)
LANDINGS += [
    {
        "at": (EARLIER_FROM - timedelta(minutes=at)).isoformat(),
        "ref": f"core.nix#{1000 + at}",
        "what": f"Earlier change {at}.",
    }
    for at in range(EARLIER)
]
# How many rows' keys a step into Landed may weigh: one of each run alike, not each of them.
WEIGHED_INTO_LANDED = 3


def landed_today() -> str:
    """Say what Landed counts of the walk's changes landed on today's date where it runs."""
    today = datetime.now().astimezone().date()
    count = sum(
        1
        for one in LANDINGS
        if "core.nix#" in one["ref"]
        and datetime.fromisoformat(one["at"]).astimezone().date() == today
    )
    return f"{count} today" if count else "none today"


# How full a session's context is, and its turns today, as the harness's usage keeps them by
# gen_ai's names, counted on the day the sandbox's clock says as the file loads, which a case
# reading its figures lays again once the day has turned (usage_dated_today).
FULL = {
    "day": datetime.now().astimezone().date().isoformat(),
    "gen_ai.response.model": "claude-opus-5-5",
    "last": {"gen_ai.usage.output_tokens": 4100},
    "today": {
        "gen_ai.usage.input_tokens": 786,
        "gen_ai.usage.output_tokens": 272470,
        "gen_ai.usage.cache_read.input_tokens": 124620036,
        "gen_ai.usage.cache_creation.input_tokens": 1194960,
    },
    "context": {"used": 842000, "limit": 1000000},
    "turns": {"today": 359, "last": {"duration_ms": 38000, "first_token_ms": 900}},
}


def owner() -> Json:
    """Give this process as pi's presence names its owner: its pid, the boot and its start."""
    stat = Path("/proc/self/stat").read_text()
    ticks = int(stat[stat.rindex(")") + 2 :].split()[19])
    return {
        "pid": os.getpid(),
        "bootId": Path("/proc/sys/kernel/random/boot_id").read_text().strip(),
        "startTicks": ticks,
        "startedAt": int(time.time() * 1000),
    }


def gone_owner() -> Json:
    """Give an owner whose process ran and ended this boot, as a session closed since reads."""
    process = subprocess.Popen(["true"])
    process.wait()
    return {**owner(), "pid": process.pid}


def lay(address: str, title: str, said: Json, *, closed: bool = False) -> None:
    """Lay a session's presence record whole, by rename, as pi does; closed, its owner gone."""
    record = {
        "session": f"s-{address.lower()}",
        "addresses": [address],
        "title": f"\u03c0 - {title}",
        "questInfo": {"id": f"QEST-20261107-{address}", "title": title, "short": address,
                      "status": "active"},
        "cwd": str(STATE / address.lower()),
        "owner": gone_owner() if closed else owner(),
        # When it was written, which the node reads every record by: one
        # without it isn't a session to the node.
        "at": datetime.now(UTC).isoformat(),
        **said,
    }  # fmt: skip
    laid_whole(address, record)


def laid_whole(address: str, record: Json) -> None:
    """Write a session's presence record whole, by rename, as pi does."""
    laid = PRESENCE / f"{address.lower()}.json.tmp"
    laid.write_text(json.dumps(record))
    laid.rename(PRESENCE / f"{address.lower()}.json")


def laid_record(address: str) -> Json:
    """Give a session's presence record as it was last laid."""
    return cast("Json", json.loads((PRESENCE / f"{address.lower()}.json").read_text()))


def usage_dated_today(address: str) -> None:
    """Lay a session's usage again on today's date, once the day has turned since it was laid.

    The daemon says a day's figures only on their day (modules/agents/src/figures.rs), and the
    builders run on UTC, so a run begun before midnight would find none in a case after it, as
    one at 00:02Z did (XY9H5C, 1b5eff6c). A session's next turn lays its usage on the new day,
    as this does.
    """
    record = laid_record(address)
    usage = cast("Json", record["usage"])
    today = datetime.now().astimezone().date().isoformat()
    if usage["day"] != today:
        dated = {**usage, "day": today}
        laid_whole(address, {**record, "usage": dated, "at": datetime.now(UTC).isoformat()})


def closed_side(address: str) -> str:
    """Say when a closed session ended as Recent's row does: its time today, else its day too."""
    ended = datetime.fromisoformat(str(laid_record(address)["at"])).astimezone()
    today = ended.date() == datetime.now().astimezone().date()
    return f"closed {ended:%H:%M}" if today else f"closed {ended:%a %H:%M}"


def said_by_node() -> list[Json]:
    """Give every session's record as the node says it, asked over its daemon interface."""
    with socket.socket(socket.AF_UNIX) as node:
        node.connect(str(NODE))
        node.sendall(b'{"id": 1, "ask": "hello"}\n{"id": 2, "ask": "list", "kind": "session"}\n')
        said = node.makefile()
        while True:
            answer = json.loads(said.readline())
            if answer.get("id") == 2:  # noqa: PLR2004
                return cast("list[Json]", answer.get("records", []))


def held_by_node() -> list[str]:
    """Give the sessions the node holds alive, by their keys."""
    return sorted(record["key"] for record in said_by_node() if record.get("state") != "ended")


@pytest.fixture(scope="module")
def shell() -> Iterator[Shell]:
    """Give the shell, started once a run after the realm's node and the two sessions."""
    PRESENCE.mkdir(parents=True, exist_ok=True)
    lay("BOSSES", ORCHESTRATING, {"busy": True, "state": "busy"})
    under = {"orchestratedBy": "BOSSES", "busy": False}
    lay(
        "LISTEN",
        "Listening Quest",
        {
            **under,
            "state": "listening",
            "repo": "core.nix",
            # The mesh groups it joined, as pi names them, each a network (mycelium's
            # networks): its repository's, titled by its repo, and a group of its own.
            "groups": ["#repo/core-nix", "#harbour"],
            "usage": FULL,
            "worksOn": WORKS_ON,
        },
    )
    lay(
        "PAUSED",
        "Paused Quest",
        {
            **under,
            "state": "paused",
            "landings": LANDINGS,
            "strip": STRIP,
            "groups": ["#repo/core-nix"],
        },
    )
    lay("CLOSED", "Closed Quest", {"state": "idle", "repo": "tidepool"}, closed=True)
    lost_on_the_last_boot()
    orchestrators_listed()
    SPEND.parent.mkdir(parents=True, exist_ok=True)
    SPEND.write_text(json.dumps(SPENT))
    logs = Path(os.environ["LOGS"])
    logs.mkdir(parents=True, exist_ok=True)
    # It serves the harness's quests, as the account's node does (modules/mycelium/home.nix),
    # which say how each closed orchestrator reopens, the talks in the steer inboxes, and what
    # the void wrote of each line past it, as one record.
    serves = logs / "serves.json"
    quest = {"file": str(WORKFLOW / "quests.json"), "records": "quests", "key": "id"}
    answers = {"file": str(STATE / "void/answers.jsonl"), "whole": True}
    (STATE / "void").mkdir(parents=True, exist_ok=True)
    serves.write_text(
        json.dumps({"quest": quest, "talk": {"talks": str(STEER)}, "void-answers": answers})
    )
    # The node serves no talks from a folder missing as it starts, as Joel's never is: run
    # alone, Super+S's cases laid the first steer after it, and their answers never came.
    STEER.mkdir(parents=True, exist_ok=True)
    with (logs / "mycelium.log").open("w") as log:
        # The node is the store's own, which the check names.
        node = subprocess.Popen(
            [os.environ["MYCELIUM"], "--realm", REALM, "node", "--serves", str(serves)],
            stdout=log,
            stderr=log,
        )
    deadline = time.monotonic() + 30
    while not NODE.exists():
        assert node.poll() is None, (logs / "mycelium.log").read_text()
        assert time.monotonic() < deadline, "the node never listened"
        time.sleep(0.1)
    wanted = ["session:s-bosses", "session:s-listen", "session:s-paused"]
    while held_by_node() != wanted:
        assert time.monotonic() < deadline, f"the node holds {held_by_node()}, not {wanted}"
        time.sleep(0.1)
    unreached_answers_laid()
    with (logs / "agents.log").open("w") as log:
        # The agents daemon makes Agents' rows from the node, the store's own as the check
        # names it, as the account's unit runs it, and the sessions to reopen from what
        # the harness kept; this sandbox has no to-do daemon, nor any windows daemon. One
        # flag the unit never gives: the shell here runs outside the unit the daemon proves
        # the launcher by, so a read of a landing is taken from any program (read.rs).
        rows = subprocess.Popen(
            [os.environ["AGENTS"], "--vocabulary", os.environ["WORDS"], "--node", str(NODE),
             "--to-do", str(ROWS.parent / "to-do.sock"),
             "--windows", str(ROWS.parent / "windows.sock"), "--spend", str(SPEND),
             "--orchestrators", str(WORKFLOW / "orchestrators.json"),
             "--restore", str(RESTORE),
             "--kept", str(STATE / "agents/reopen.json"),
             "--landed", str(STATE / "agents/landed.json"), "--steer", str(STEER),
             "--shells", str(STATE / "quickshell/by-shell"), "--map", MAP,
             "--reads-from-any", "--socket", str(ROWS)],
            stdout=log, stderr=log,
        )  # fmt: skip
    while not ROWS.exists():
        assert rows.poll() is None, (logs / "agents.log").read_text()
        assert time.monotonic() < deadline, "the agents daemon never listened"
        time.sleep(0.1)
    NODE_RAN.append(node.pid)
    ROWS_RAN.append(rows.pid)
    started = launcher_on_niri.started()
    yield started
    started.stop()
    rows.terminate()
    rows.wait()
    node.terminate()
    node.wait()


# The launcher closed after each case, so one failing with it open, or still opening, fails alone.
launcher_closed_after = launcher_on_niri.launcher_closed_after


# The parts of Agents' top, as the agents daemon serves them (the seam's `mycelium` place).
TOP = [
    "Cells",
    "Networks",
    "Machines",
    "AI Spend",
    "Footprint",
    "Health",
    "Landed",
    "Start New Work",
]


def opened(shell: Shell) -> None:
    """Open Agents, once it lists its top as the daemon serves it, Cells saying how they stand.

    The orchestrator is busy through every case, so Cells says one moving whatever a case
    laid beside it.
    """
    shell.as_account(shell.ipc("collection", "agents"))
    shell.launcher_ready()
    shell.launcher_until(
        lambda shown: (
            shown["held"] == ["agents"]
            and shown["rows"] == TOP
            and "1 moving" in shown["selected"]["side"]
        )
    )


# How long what a link opens drops every key (Prompt.qml's linkQuiet), and a little more.
LINK_QUIET = launcher_on_niri.LINK_QUIET + 0.1
# What a case types into what a link opened, and how often it tries to type inside the link's
# quiet.
LINK_KEYS = "hi"
LINK_TRIES = 5


def followed(shell: Shell, verb: str, said: str, *, quiet: bool = True) -> Json:
    """Ask the launcher what a mycelium: link asks (talkTo, goTo, network, machine), and answer.

    What a link opens drops every key for a moment, so unless the case is that moment, it's
    waited out before the case presses one.
    """
    did = cast("Json", json.loads(shell.as_account(shell.ipc(verb, shlex.quote(said)))))
    if quiet:
        time.sleep(LINK_QUIET)
    return did


# What a live cell's page ends with, its acts as the agents daemon serves them: one held here
# has a window to go to, and the daemon was told of the realm's map. One that listens is
# offered Park after Pause, since it has no turn to lose.
ACTS = ["Go To", "Talk", "Favourite", "Map", "Pause", "Park", "Close"]
# What every cell's page holds before the acts its standing gives it.
ALWAYS = ["Go To", "Talk", "Favourite", "Map"]


def into_page(shell: Shell, name: str) -> list[str]:
    """Open Agents, find a cell by its quest's name and step into its page, and give its rows.

    A cell's page is its parts and then its acts, Standing first: Ctrl+] on its row wherever
    the row is listed, here the one typing finds under Agents.
    """
    found(shell, name.lower(), name)
    shell.step_in("ctrl-bracketright")
    shell.launcher_until(
        lambda shown: (
            shown["held"] == ["agents", "Cells", name] and shown["rows"][:1] == ["Standing"]
        )
    )
    return cast("list[str]", shell.showing()["rows"])


def found(shell: Shell, typed: str, name: str) -> Json:
    """Open Agents, find a cell's row there by its quest's name, and give the row.

    Typing in Agents asks the agents daemon, which answers with the cells whose names hold
    what was typed, so one is found wherever its standing lists it.
    """
    opened(shell)
    shell.type_in(typed, selecting=name)
    return cast("Json", shell.showing()["selected"])


def test_the_first_step_into_landed_after_a_start_makes_no_landings_row_anew(
    shell: Shell,
) -> None:
    """The first step into Landed after the shell starts finds its rows kept as it started.

    Landed's rows were made only as a step first went into it, so each first To Try Return
    after a switch, which steps through Landed, made all of Joel's 2,600 landings' rows: 350
    to 376 ms of its work, against 34 to 50 ms for each later one (his journal, 2026-11-15).
    It's the module's first case, so no case before it has stepped into Landed, and it reads
    no landing, which To Try's Return would, for the cases after it.
    """
    launcher_on_niri.warmed(shell)
    shell.reported("landings kept as the shell started", lambda _: True, shell.launched)
    opened(shell)
    shell.launcher_until(lambda shown: "Landed" in shown["rows"])
    shell.down_to("Landed")
    before = made_by_agents(shell)
    shell.step_in()
    shell.launcher_until(lambda shown: shown["rows"][:2] == [STOPPED, TRY_FIRST])
    made = made_by_agents(shell) - before
    assert made < len(LANDINGS), f"the first step into Landed made {made}: {made_lately(shell)}"


def test_a_listening_cells_return_goes_to_it_and_its_page_holds_every_act_talk_among_them(
    shell: Shell,
) -> None:
    """A listening cell's Return goes to it; its page holds every act, and Talk asks there."""
    row = found(shell, "listening quest", "Listening Quest")
    assert row["verb"] == "go to", row
    assert row["told"][:1] == ["\u21b5 go to"], row
    # Its acts are as the agents daemon serves them: one held here has a window to go to,
    # its kitty's, so Go To comes first, and the daemon was told of the realm's map, so its
    # place there comes after Talk and Favourite.
    rows = into_page(shell, "Listening Quest")
    assert rows[-len(ACTS) :] == ACTS, rows
    shell.down_to("Talk")
    shell.send_key("ret")
    shell.launcher_until(
        lambda shown: (
            shown["asking"] and shown["held"] == ["agents", "Cells", "Listening Quest", "Talk"]
        )
    )
    # :q typed alone leaves the line rather than going to it as words, as Joel's vi keys
    # mean it: words given keep it asking for more, saying whom they went to.
    shell.send_chars(":q")
    shell.send_key("ret")
    shell.launcher_until(lambda shown: not shown["asking"])
    assert "Listening Quest" not in shell.showing()["footer"], shell.showing()


def test_a_cell_found_at_home_says_how_it_stands_as_it_does_in_agents(shell: Shell) -> None:
    """A cell found at home says how it stands at its right, as its row in Agents does.

    Home gives a found row's right to whom it belongs to and how many more its place found,
    which left a cell saying nothing of itself there, where the old tree's session said how it
    stood (nothing he could read before is lost, B3QV1X's rule): what its row says leads.
    """
    stands = found(shell, "listening quest", "Listening Quest")["side"]
    assert stands != "", shell.showing()["selected"]
    shell.close_launcher()
    shell.as_account(shell.ipc("toggle"))
    shell.launcher_ready()
    shell.type_in("listening quest", selecting="Listening Quest")
    shell.launcher_until(lambda shown: shown["selected"]["side"] == stands)
    shell.close_launcher()


def test_minus_on_a_page_found_by_typing_goes_back_to_what_was_typed(shell: Shell) -> None:
    """A cell's page found by typing is left by - for the search, at home and in Agents.

    A page is walked to under Cells wherever it's found, so - climbed to Cells' list and what
    was typed was gone, where a session found in the old tree went back to the search, it
    selected (VKCF3Z, 2026-10-29: "\u2190 is where you came from"). It goes back in one
    from the page, before and after its rows come; a step inside the page is climbed out
    of a step at a time.
    """
    typed, name = "listening quest", "Listening Quest"

    def back_on_the_search(held: list[str]) -> Callable[[Json], bool]:
        return lambda shown: (
            shown["held"] == held
            and shown["typed"] == typed
            and (shown["selected"] or {}).get("name") == name
        )

    found(shell, typed, name)
    shell.step_in("tab")
    shell.launcher_until(lambda shown: shown["held"] == ["agents", "Cells", name])
    shell.normal()
    shell.send_chars("-")
    shell.launcher_until(back_on_the_search(["agents"]))
    shell.close_launcher()
    shell.as_account(shell.ipc("toggle"))
    shell.launcher_ready()
    shell.type_in(typed, selecting=name)
    shell.normal()
    shell.step_in("ctrl-bracketright")
    shell.launcher_until(lambda shown: shown["held"] == ["agents", "Cells", name])
    shell.down_to("Standing")
    shell.send_chars("-")
    shell.launcher_until(back_on_the_search([]))
    shell.close_launcher()


def opened_before() -> list[str]:
    """Give the links the check's stand-in for xdg-open has been asked to open, a line each."""
    return OPENED.read_text().splitlines() if OPENED.exists() else []


def opened_since(before: list[str]) -> list[str]:
    """Give the links asked to be opened since `before` was read, once any is."""
    deadline = time.monotonic() + launcher_on_niri.WAITING.total_seconds()
    while opened_before() == before:
        assert time.monotonic() < deadline, "nothing was asked to open its place on the map"
        time.sleep(launcher_on_niri.POLL)
    return opened_before()[len(before) :]


def test_a_cells_map_act_on_its_page_opens_its_place_there_and_closes_the_launcher(
    shell: Shell,
) -> None:
    """A cell's Map act, on its page, opens the link its row was served, and closes.

    Joel, 2026-12-05: "go from it to the web or a terminal (most likely a terminal) easily".
    The link is the daemon's, whole, the cell's address after the map's `#cell=`; the
    check's stand-in for xdg-open writes each link it's asked to open, a line each. An
    orchestrator is a cell as any other, so its page holds the same act.
    """
    for name, address in (("Listening Quest", "LISTEN"), (ORCHESTRATING, "BOSSES")):
        before = opened_before()
        into_page(shell, name)
        shell.down_to("Map")
        shell.send_key("ret")
        shell.launcher_until(lambda shown: not shown["open"])
        assert opened_since(before) == [f"{MAP}#cell={address}"]


def test_talk_to_opens_a_sessions_talk_empty_and_sends_nothing_until_joel_does(
    shell: Shell,
) -> None:
    """TalkTo and an address opens the launcher on that session's Talk, its field empty.

    A cell on the realm's map asks it (XUBK2E, 2026-11-15 [2b5c927a]): it lands where Return
    on the session's row does, and words after the address are never typed in, so a page can't
    say anything for Joel. An address no session has may be a network's name, which only the
    agents daemon can tell, so the answer says it was asked, and once the daemon says none is
    called that, nothing opens. Whom each word names is tests/talk-to.qml's.
    """
    inbox = STEER / "LISTEN"
    steered = set(inbox.glob("*.json"))
    for said in ("LISTEN", "listen send this now"):
        did = followed(shell, "talkTo", said)
        assert did["done"], did
        shell.launcher_until(
            lambda shown: (
                shown["open"] and shown["asking"] and shown["held"] == ["agents", "Listening Quest"]
            )
        )
        shown = shell.showing()
        assert (shown["typed"], shown["mode"]) == ("", "insert"), shown
        shell.close_launcher()
    assert set(inbox.glob("*.json")) == steered, sorted(inbox.glob("*.json"))
    since = shell.mark()
    did = followed(shell, "talkTo", "GONE42", quiet=False)
    assert did == {
        "done": False,
        "said": "asked Agents whether a network is called GONE42",
    }, did
    # The answer is the daemon's, a round trip on, and the shell's line says it came.
    shell.launcher_until(
        lambda shown: (
            'Agents knows no network called "GONE42"' in launcher_on_niri.logged_since(shell, since)
            and not shown["open"]
        )
    )
    time.sleep(LINK_QUIET)
    assert not shell.showing()["open"], shell.showing()


def listed_afresh(shown: Json) -> bool:
    """Say whether Agents is listed as it opens: nothing typed, the cursor on its first row."""
    return (
        not shown["asking"]
        and shown["held"] == ["agents"]
        and shown["typed"] == ""
        and shown["rows"] == TOP
        and (shown["selected"] or {}).get("name") == TOP[0]
    )


def test_a_links_ask_searches_nothing_of_agents_until_joel_steps_out(shell: Shell) -> None:
    """A link's talk, and its new work, open with none of Agents searched; his step out lists it.

    An ask shows its field and its talk and none of the place's rows, so the place is passed
    through, as a walk's steps are. Opened and then asked, each of Joel's three talks from a
    link searched Agents for a frame that drew none of it, 12 to 15 ms of 71 to 91 to its
    frame (2026-12-12). The ask's own search, of an empty field, is the one search left. His
    way out, by Ctrl+O or -, lists the place then, on its first row with nothing typed, as it
    opened before, and no jump leads further back, to a home the opening never showed.
    """
    # Warming done and home kept: each place warming keeps is a search, as is home found by
    # an opening with none kept.
    launcher_on_niri.warmed(shell)
    shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
    before = launcher_on_niri.searched(shell)
    did = followed(shell, "talkTo", "LISTEN")
    assert did["done"], did
    shell.launcher_until(
        lambda shown: (
            shown["keys"] and shown["asking"] and shown["held"] == ["agents", "Listening Quest"]
        )
    )
    assert launcher_on_niri.searched(shell) == before + 1
    shell.normal()
    shell.send_key("ctrl-o")
    shell.launcher_until(listed_afresh)
    # No jump further back: a second Ctrl+O leaves him in Agents, where j moves.
    shell.send_key("ctrl-o")
    shell.normal()
    shell.send_chars("j")
    shell.launcher_until(
        lambda shown: (
            shown["held"] == ["agents"]
            and (shown["selected"] or {}).get("name") not in (None, TOP[0])
        )
    )
    shell.close_launcher()
    before = launcher_on_niri.searched(shell)
    asked = shell.ipc("newWork", shlex.quote("words:tidy the rows"), "from:LISTEN")
    did = cast("Json", json.loads(shell.as_account(asked)))
    assert did["done"], did
    time.sleep(LINK_QUIET)
    shell.launcher_until(
        lambda shown: shown["keys"] and shown["asking"] and shown["typed"] == "tidy the rows"
    )
    assert launcher_on_niri.searched(shell) == before + 1
    shell.normal()
    shell.send_chars("-")
    shell.launcher_until(listed_afresh)
    shell.close_launcher()


def out_of_a_links_ask(
    shell: Shell, link: list[str], words: tuple[str, str], leave: Callable[[], None]
) -> list[Json]:
    """Ask as a link does, type before what it offered, `leave`, and give each key since.

    `words` are what the link offered and what's typed before it. The field must hold what the
    link offered, since whether the way out changes its words decides which of the launcher's
    two timings it takes. Keys are counted from before the typing, and waited on past the
    first, so one timed for a letter of the ask's, or the way out timed twice, is seen beside
    it.
    """
    offered, more = words
    asked = shell.ipc(link[0], *(shlex.quote(word) for word in link[1:]))
    did = cast("Json", json.loads(shell.as_account(asked)))
    assert did["done"], did
    time.sleep(LINK_QUIET)
    shell.launcher_until(
        lambda shown: shown["keys"] and shown["asking"] and shown["typed"] == offered
    )
    before = len(launcher_on_niri.keys_presented_settled(shell))
    if more:
        shell.send_chars(more)
        shell.launcher_until(lambda shown: shown["typed"] == more + offered)
    shell.normal()
    leave()
    shell.launcher_until(listed_afresh)
    presented = launcher_on_niri.keys_presented_settled(shell)[before:]
    shell.close_launcher()
    return presented


def test_a_step_out_of_an_ask_is_timed_as_the_step_it_is(shell: Shell) -> None:
    """- out of an ask is timed to its frame once, as a step out named by the row that asked.

    A link's ask lists the place it passed through only as Joel steps out of it, and no line
    timed that step: out of new work, whose words the field changes back from, it was said as
    a key of no letters (a run, 2026-12-13), and out of a talk left empty, with no words to
    change, nothing in the launcher timed it. Each is one key now, its arrow and the row left,
    in the frame that lists the place, and a letter typed for the ask is no key beside it.
    """

    def minus() -> None:
        shell.send_chars("-")

    talk = out_of_a_links_ask(shell, ["talkTo", "LISTEN"], ("", ""), minus)
    steps = [(one.get("step"), (one.get("listed") or 0) > 0) for one in talk]
    assert steps == [("\u2190 Talk", True)], f"- out of a talk left empty: {talk}"
    link = ["newWork", "words:tidy the rows", "from:LISTEN"]
    work = out_of_a_links_ask(shell, link, ("tidy the rows", "x"), minus)
    steps = [(one.get("step"), (one.get("listed") or 0) > 0) for one in work]
    assert steps == [("\u2190 From a Link", True)], f"- out of new work's words: {work}"


def jumped_back(shell: Shell) -> None:
    """Press Ctrl+O, and wait for a key framed under its name as the keys' table writes it."""
    with shell.told("key framed Ctrl+o"):
        shell.send_key("ctrl-o")


def test_a_jump_out_of_an_ask_is_timed_as_the_key_it_is(shell: Shell) -> None:
    """Ctrl+O out of an ask is timed to its frame once, said by its own key and as no step.

    A jump, the last place and a tag's way back each land in another place whole, and no line
    timed one as itself: Ctrl+O out of a talk left empty, with no words for the field to
    change, was timed by nothing, and out of new work's words it was said as a key of no
    letters, the field's change (Launcher.qml's wayKey). Each is one key now, framed under its
    key's name as the table writes it, in the frame that lists the place, and it is no step:
    it left no row, so it bears no arrow. Ctrl+I back into the ask is timed by nothing, as
    every key on an ask's line is, and a jump after an arrow says none of that arrow's move,
    which the launcher keeps for the arrows' own lines.
    """

    def jump_back() -> None:
        jumped_back(shell)

    talk = out_of_a_links_ask(shell, ["talkTo", "LISTEN"], ("", ""), jump_back)
    keys = [(one.get("step"), (one.get("listed") or 0) > 0) for one in talk]
    assert keys == [("", True)], f"Ctrl+O out of a talk left empty: {talk}"
    link = ["newWork", "words:tidy the rows", "from:LISTEN"]
    work = out_of_a_links_ask(shell, link, ("tidy the rows", "x"), jump_back)
    keys = [(one.get("step"), (one.get("listed") or 0) > 0) for one in work]
    assert keys == [("", True)], f"Ctrl+O out of new work's words: {work}"
    did = followed(shell, "talkTo", "LISTEN")
    assert did["done"], did
    shell.launcher_until(lambda shown: shown["keys"] and shown["asking"])
    shell.normal()
    jump_back()
    shell.launcher_until(listed_afresh)
    since = shell.mark()
    shell.send_chars("j")
    shell.reported("arrow moved ", bool, since)
    before = len(launcher_on_niri.keys_presented_settled(shell))
    shell.send_key("ctrl-i")
    shell.launcher_until(lambda shown: shown["asking"])
    into = launcher_on_niri.keys_presented_settled(shell)[before:]
    assert into == [], f"Ctrl+I into an ask was timed: {into}"
    shell.normal()
    since = shell.mark()
    jump_back()
    launcher_on_niri.keys_presented_settled(shell)
    moved = [said for said in shell.said_since(since)[0] if said.startswith("arrow ")]
    assert not moved, f"a jump said an arrow's move: {moved}"
    shell.close_launcher()


def test_a_way_back_is_one_key_or_none(shell: Shell) -> None:
    """A way back is one key whatever its words do as they're put back, and none where it stays.

    Words put back that step in again, a word and a space, empty the field a second time, and
    that change was a second key for the one press (a council, 2026-12-13): the press is one
    key, said as the step its words took. Ctrl+T back from where Ctrl+] went is one key under
    its own name. Pressed for the place he already stands in, its words as they are, as after
    Ctrl+O came back first, it may draw nothing, so its frame would be whatever came next, and
    nothing times it.
    """
    shell.as_account(shell.ipc("toggle"))
    shell.launcher_ready()
    shell.send_chars("network ")
    shell.launcher_until(lambda shown: shown["path"][-1:] == ["Network"])
    before = len(launcher_on_niri.keys_presented_settled(shell))
    shell.normal()
    shell.send_key("ctrl-o")
    shell.launcher_until(
        lambda _: len(json.loads(shell.as_account(shell.ipc("keysPresented")))) > before
    )
    again = launcher_on_niri.keys_presented_settled(shell)[before:]
    steps = [one.get("step") for one in again]
    assert steps == ["\u2192 Network"], f"Ctrl+O back to words that step in again: {again}"
    shell.close_launcher()
    opened(shell)
    shell.step_in("ctrl-bracketright")
    shell.launcher_until(lambda shown: shown["held"] == ["agents", "Cells"])
    before = len(launcher_on_niri.keys_presented_settled(shell))
    shell.normal()
    with shell.told("key framed Ctrl+t"):
        shell.send_key("ctrl-t")
    shell.launcher_until(lambda shown: shown["held"] == ["agents"])
    tagged = launcher_on_niri.keys_presented_settled(shell)[before:]
    keys = [(one.get("step"), (one.get("listed") or 0) > 0) for one in tagged]
    assert keys == [("", True)], f"Ctrl+T back from Cells: {tagged}"
    shell.step_in("ctrl-bracketright")
    jumped_back(shell)
    shell.launcher_until(lambda shown: shown["held"] == ["agents"])
    before = len(launcher_on_niri.keys_presented_settled(shell))
    shell.send_key("ctrl-t")
    stood = launcher_on_niri.keys_presented_settled(shell)[before:]
    assert stood == [], f"Ctrl+T to the place he stood in was timed: {stood}"
    shell.close_launcher()


def test_a_links_ask_is_never_kept_as_agents(shell: Shell) -> None:
    """The chord into Agents after a link's talk draws its rows from what was kept, not the ask.

    A link's talk passes through Agents and lists none of it, so it keeps nothing as the
    place. Kept with the ask, the chord's first frame would draw the ask, and Joel's words and
    Return then go to whoever the link named, until its fill lists the place (a council,
    2026-12-13). What the launcher shows is reported a frame at a time, and that frame and
    its fill can fall in one, so the opening's own record is read: what its first frame drew.
    """

    def openings() -> list[Json]:
        return cast("list[Json]", json.loads(shell.as_account(shell.ipc("openings"))))

    did = followed(shell, "talkTo", "LISTEN")
    assert did["done"], did
    shell.launcher_until(lambda shown: shown["keys"] and shown["asking"])
    shell.close_launcher()
    shell.launcher_until(lambda shown: shown.get("kept"))
    asked = openings()[-1]["nth"]
    opened(shell)
    shell.launcher_until(lambda _: openings()[-1]["nth"] > asked)
    drawn = openings()[-1]
    assert drawn["kept"], f"Agents' chord drew nothing kept, so the case shows nothing: {drawn}"
    shell.launcher_until(lambda _: "filled" in openings()[-1])
    drawn = openings()[-1]
    assert drawn["shown"]["keys"], drawn
    assert drawn["shown"]["ask"] == drawn["filled"]["ask"], drawn
    shell.close_launcher()


def test_a_links_ask_over_a_card_not_put_back_takes_none_of_its_words(shell: Shell) -> None:
    """A link's talk asked while a copy's parting word stands leaves the shut card's words.

    A launcher shut by a copy stands as it was, its words typed, until its parting word fades
    and home is put back. A link's ask then passes through Agents over that card, and the way
    back from the ask, Ctrl+O, typed the card's words into Agents' find, and - out of Agents
    typed them at home (two councils, 2026-12-13). The card is put back to home before the
    place is passed through, so Ctrl+O lists Agents as it opens and - lists home with nothing
    typed. The word is held (holdParting), so the link asks inside it however long the calls
    take.
    """
    shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
    shell.answer("1000*1000")
    shell.as_account(shell.ipc("holdParting", "true"))
    try:
        with shell.told("parted copied"):
            shell.send_key("ret")
        shell.launcher_until(lambda shown: not shown["open"])
        shut = shell.showing()
        assert shut["typed"] == "1000*1000", f"the shut card holds no words to leave: {shut}"
        did = followed(shell, "talkTo", "LISTEN")
        assert did["done"], did
    finally:
        shell.as_account(shell.ipc("holdParting", "false"))
    shell.launcher_until(lambda shown: shown["keys"] and shown["asking"])
    shell.normal()
    shell.send_key("ctrl-o")
    shell.launcher_until(listed_afresh)
    shell.normal()
    shell.send_chars("-")
    shell.launcher_until(
        lambda shown: shown["held"] == [] and shown["typed"] == "" and len(shown["rows"]) > 0
    )
    shell.close_launcher()


def test_a_talks_words_come_back_after_the_shell_starts_again(shell: Shell) -> None:
    """What Joel was typing to a session is in its field again once a switch restarts the shell.

    A switch took his words with the shell (Joel, 2026-11-12 16:00: "had it disappear through a
    quickshell switch losing what i was typing"). They're written a quarter second after he
    stops, and a switch waits half a minute past the launcher closing, so the shell ends once
    they're written. What each change keeps, and when sent words go, is tests/drafts.qml's.
    """
    words = "is the harbour light lit"
    talk_opened(shell)
    shell.send_chars(words)
    shell.launcher_until(lambda shown: shown["typed"] == words)
    caret = shell.showing()["caret"]
    shells = STATE / "quickshell/by-shell"
    deadline = time.monotonic() + 10
    while not any(words in kept.read_text() for kept in shells.glob("*/launcher-drafts.json")):
        assert time.monotonic() < deadline, f"his words were never kept in {shells}"
        time.sleep(0.05)
    shell.restart()
    talk_opened(shell)
    shown = shell.showing()
    assert (shown["typed"], shown["caret"]) == (words, caret), shown
    # Emptied, the field keeps nothing for the next time it opens.
    shell.send_key("ctrl-u")
    shell.launcher_until(lambda shown: shown["typed"] == "")


def test_a_talk_left_in_normal_opens_typing_after_its_last_letter(shell: Shell) -> None:
    """A talk left with Escape opens again typing where insert would take it back.

    Escape rests normal's caret on the last letter, one left of where it was typed, and that was
    kept, so the next letter landed one short (RCTRF8, 2026-11-17: "hi" then x gave "hxi").
    Stepped back a letter while typing first, so a caret kept nowhere ("hix", the line's end)
    or kept where normal rests ("xhi") each types somewhere else. Where each caret is kept is
    modules/quickshell/tests/query-keys.qml's.
    """
    talk_opened(shell)
    try:
        shell.send_chars("hi")
        shell.launcher_until(lambda shown: shown["typed"] == "hi")
        shell.send_key("left")
        shell.launcher_until(lambda shown: shown["caret"] == 1)
        shell.send_key("esc")
        shell.launcher_until(lambda shown: shown["mode"] == "normal" and shown["caret"] == 0)
        shell.close_launcher()
        talk_opened(shell)
        shell.send_chars("x")
        shell.launcher_until(lambda shown: shown["typed"] in ("hix", "hxi", "xhi"))
        assert shell.showing()["typed"] == "hxi", shell.showing()
    finally:
        talk_cleared(shell)


def test_a_talk_left_after_i_opens_typing_where_i_took_it(shell: Shell) -> None:
    """A talk left in insert by i, nothing typed, opens again typing before the letter it rests on.

    Escape keeps the caret insert left from, after the letter, so i, back in insert where normal
    rests, must keep its own caret rather than that one ("hxi" rather than "hix"). The shell
    starts again with the talk open, as at a switch, since a shutting launcher leaves insert
    through normal and keeps Escape's caret again.
    """
    talk_opened(shell)
    try:
        shell.send_chars("hi")
        shell.launcher_until(lambda shown: shown["typed"] == "hi")
        shell.send_key("esc")
        shell.launcher_until(lambda shown: shown["mode"] == "normal" and shown["caret"] == 1)
        shell.send_chars("i")
        shell.launcher_until(lambda shown: shown["mode"] == "insert" and shown["caret"] == 1)
        deadline = time.monotonic() + 10
        while 1 not in drafted_carets("hi"):
            assert time.monotonic() < deadline, f"i's caret was never kept: {drafted_carets('hi')}"
            time.sleep(0.05)
        shell.restart()
        talk_opened(shell)
        shell.send_chars("x")
        shell.launcher_until(lambda shown: shown["typed"] in ("hix", "hxi", "xhi"))
        assert shell.showing()["typed"] == "hxi", shell.showing()
    finally:
        talk_cleared(shell)


def test_a_talk_left_from_its_start_opens_typing_at_its_start(shell: Shell) -> None:
    """A talk whose insert was left at the line's start opens again typing there, not a letter on.

    Normal rests on the first letter whether insert was left before it or after it, so only
    where insert was as Escape came (Prompt.qml's insertLeft, set before the mode moves) tells
    the start from one past it; kept from the caret alone, x lands after the h ("hxi").
    """
    talk_opened(shell)
    try:
        shell.send_chars("hi")
        shell.launcher_until(lambda shown: shown["typed"] == "hi")
        # A talk's normal edits no words, there being no row to name them, so its line's start
        # is reached in insert, as the line's own caret moves.
        shell.send_key("left")
        shell.send_key("left")
        shell.launcher_until(lambda shown: shown["mode"] == "insert" and shown["caret"] == 0)
        shell.send_key("esc")
        shell.launcher_until(lambda shown: shown["mode"] == "normal" and shown["caret"] == 0)
        shell.close_launcher()
        talk_opened(shell)
        shell.send_chars("x")
        shell.launcher_until(lambda shown: shown["typed"] in ("xhi", "hxi", "hix"))
        assert shell.showing()["typed"] == "xhi", shell.showing()
    finally:
        talk_cleared(shell)


def test_words_for_a_session_come_to_live_on_another_machine_stay_where_they_were_typed(
    shell: Shell,
) -> None:
    """Words given for a session this machine has come only to hear of stay whole in their field.

    The node hands a session living on another machine a pick of a choice it shows and no
    other word, so no field is made for words to one (HeardOf.js). A Talk open as its session
    came to live there is how words are handed for one all the same: they go nowhere, stay in
    the field with their caret where it was, the foot says in the keys' place that they're
    kept and where it lives, and the journal says that it happened and for whom, never a word
    typed (DM2UB0's ruling, 2026-12-18: words typed and gone may not ship). Its page then holds
    no Talk, and says Go To opens it only where it holds Go To (Y2YBTS, 2026-12-18). It's laid
    here as its own machine's node would tell of it, and taken away after. Which sentence is
    said where is tests/heard-of.qml's.
    """
    stands = {"state": "listening", "busy": False}
    words = "mind the reef at low water"
    lay("AFIELD", "Afield Quest", stands)
    inbox = STEER / "AFIELD"
    try:
        assert "Talk" in into_page(shell, "Afield Quest")
        shell.down_to("Talk")
        shell.send_key("ret")
        shell.launcher_until(lambda shown: shown["asking"])
        shell.send_chars(words)
        shell.launcher_until(lambda shown: shown["typed"] == words)
        caret = shell.showing()["caret"]
        lay("AFIELD", "Afield Quest", {**stands, "relayedFrom": "kestrel"})
        # An ask from outside to talk to it is told where it lives once the shell has heard,
        # with no word of words kept, none having been typed for it, and opens nothing.
        lives = {"error": "AFIELD lives on kestrel: only its choices can be picked from here"}
        deadline = time.monotonic() + 10
        while (told := followed(shell, "talkTo", "AFIELD", quiet=False)) != lives:
            assert time.monotonic() < deadline, told
            time.sleep(0.1)
        since = shell.mark()
        shell.send_key("ret")
        kept = "your words are kept \u00b7 AFIELD lives on kestrel"

        def said(shown: Json) -> str:
            return " ".join(shown["saying"]).replace("\xa0", " ")

        shell.launcher_until(lambda shown: kept in said(shown))
        shown = shell.showing()
        assert (shown["asking"], shown["typed"], shown["caret"]) == (True, words, caret), shown
        foot = said(shown)
        # Room for a steer the Return sent to reach the inbox, since nothing says none was.
        time.sleep(PAST_A_ROUND_TRIP)
        assert not any(inbox.glob("*.json")), sorted(inbox.glob("*.json"))
        logged = launcher_on_niri.logged_since(shell, since)
        assert (
            "launcher: words of the person's for a session on another machine, AFIELD on "
            '"kestrel", were sent nowhere and laid back where typed (a served Talk)'
        ) in logged, shell.tail()
        # A check's own reports say what the field holds; no line of the journal's may.
        worded = [one for one in logged.splitlines() if words in one and "report[" not in one]
        assert not worded, f"the journal said the words typed: {worded}"
        shell.close_launcher()
        rows = into_page(shell, "Afield Quest")
        assert "Talk" not in rows, rows
        assert ("Go To opens it" in foot) == ("Go To" in rows), (foot, rows)
        # Its row goes as this case ends, and words kept for it would stand in Agents with
        # no row, before every case after: they are let go here, from its page.
        forgotten_once_asked(shell, words, "AFIELD", "Afield Quest")
    finally:
        for one in inbox.glob("*.json"):
            one.unlink()
        (PRESENCE / "afield.json").unlink(missing_ok=True)
        shell.close_launcher()
        left_the_node("s-afield")


def test_words_kept_for_a_far_session_whose_row_goes_stand_on_a_row_of_their_own(
    shell: Shell,
) -> None:
    """Words kept for a session on another machine are read and forgotten once its row is gone.

    They hung on its row: marked there, read and let go on its page. A row goes, as its
    session ends or its machine does, and they sat kept with no key of his reaching them
    (#15392's first known wrong). They stand then on a row of their own after Agents' parts,
    Your Words, which holds a row for each such session, named by the title its row last
    gave, and that row what its page held: each piece, and Forget Your Words, asked first.
    The journal says once that they came to stand so, for whom and how many, never a word
    typed. Once forgotten, Agents lists its parts alone again, which every case after this
    one opens on (DM2UB0's ruling, 2026-12-18). Which addresses stand so and what is said of
    each are tests/drafts.qml's and tests/heard-of.qml's.
    """
    stands = {"state": "listening", "busy": False}
    words = "ease the sheet before she gybes"
    lay("ABEAM", "Abeam Quest", stands)
    try:
        assert "Talk" in into_page(shell, "Abeam Quest")
        shell.down_to("Talk")
        shell.send_key("ret")
        shell.launcher_until(lambda shown: shown["asking"])
        shell.send_chars(words)
        shell.launcher_until(lambda shown: shown["typed"] == words)
        lay("ABEAM", "Abeam Quest", {**stands, "relayedFrom": "kestrel"})
        lives = {"error": "ABEAM lives on kestrel: only its choices can be picked from here"}
        deadline = time.monotonic() + 10
        while (told := followed(shell, "talkTo", "ABEAM", quiet=False)) != lives:
            assert time.monotonic() < deadline, told
            time.sleep(0.1)
        shell.send_key("ret")
        kept = "your words are kept \u00b7 ABEAM lives on kestrel"
        shell.launcher_until(lambda shown: kept in foot_said(shown))
        drafts_keep(words, [len(words)])
        shell.close_launcher()
        since = shell.mark()
        (PRESENCE / "abeam.json").unlink()
        left_the_node("s-abeam")
        stood = (
            "launcher: words of the person's kept for a session on another machine, ABEAM on "
            '"kestrel", stand though its row is gone (1 pieces)'
        )
        deadline = time.monotonic() + 10
        while stood not in (logged := launcher_on_niri.logged_since(shell, since)):
            assert time.monotonic() < deadline, shell.tail()
            time.sleep(0.1)
        worded = [one for one in logged.splitlines() if words in one and "report[" not in one]
        assert not worded, f"the journal said the words typed: {worded}"
        read_under_your_words(shell, words)
        forgotten_once_asked(shell, words, "ABEAM", "Abeam Quest")
        assert launcher_on_niri.logged_since(shell, since).count(stood) == 1, shell.tail()
        # Opened again, Agents lists its parts alone: the row went with the last of them.
        shell.close_launcher()
        opened(shell)
    finally:
        (PRESENCE / "abeam.json").unlink(missing_ok=True)
        shell.close_launcher()
        left_the_node("s-abeam")


def read_under_your_words(shell: Shell, words: str) -> None:
    """Open Agents and step to `words`, kept for Abeam Quest, by the row that stands for them.

    Your Words is listed after Agents' parts and says for how many sessions words stand; in
    it Abeam Quest's row says where it was and how many are kept, and holds what its page did.
    """
    shell.as_account(shell.ipc("collection", "agents"))
    shell.launcher_ready()
    shell.launcher_until(
        lambda shown: shown["held"] == ["agents"] and shown["rows"] == [*TOP, "Your Words"]
    )
    shell.down_to("Your Words")
    assert shell.showing()["selected"]["side"] == "for 1 session now gone", shell.showing()
    shell.step_in()
    shell.launcher_until(lambda shown: shown["rows"] == ["Abeam Quest"])
    shown = shell.showing()
    assert shown["held"] == ["agents", "Your Words"], shown
    assert shown["selected"]["side"] == "was on kestrel \u00b7 1 kept", shown["selected"]
    shell.step_in()
    shell.launcher_until(lambda shown: shown["rows"] == ["Your Words", "Forget Your Words"])
    assert shell.showing()["selected"]["side"] == words, shell.showing()["selected"]


def test_words_the_node_refuses_for_a_session_come_to_live_elsewhere_are_laid_back_then_let_go(
    shell: Shell,
) -> None:
    """Words the node refuses, for a session that then reads as living elsewhere, come back.

    In the moment the node knows a session lives on another machine and its row here doesn't
    say so yet, a talk is sent and refused in the node's words, which name no field: the words
    sat kept and shown nowhere (#14822's third known wrong). Which of the shell and the agents
    daemon the node tells first can't be held from here, so the node is made to refuse as it
    does then, in words and for a session whose row reads near: its inbox is no folder. Once
    its row says where it lives the words stand in the field they were typed in again, their
    caret at their end, the foot says they're kept, and the journal says so and for whom,
    never a word typed (DM2UB0's ruling, 2026-12-18). They are that session's draft, which
    nothing ages: its row says words are kept for it, its page reads them and holds the one
    act that lets them go, asked first. What is judged when, which sentence is said and what
    the drafts keep are tests/heard-of.qml's and tests/drafts.qml's.
    """
    words = "sound the bar before the ebb"
    # A session of its own: a field opened on one a case before typed for would hold more
    # than is typed here, were its words still kept.
    lay("ASTERN", "Astern Quest", {"state": "listening", "busy": False})
    inbox = STEER / "ASTERN"
    try:
        assert "Talk" in into_page(shell, "Astern Quest")
        shell.down_to("Talk")
        shell.send_key("ret")
        shell.launcher_until(lambda shown: shown["asking"])
        shell.send_chars(words)
        shell.launcher_until(lambda shown: shown["typed"] == words)
        if inbox.is_dir():
            inbox.rmdir()
        inbox.write_text("")
        refused_then_laid_back(shell, words)
        shell.close_launcher()
        # Kept for it, they are said on its row, first at its right, and read on its page.
        found(shell, "astern quest", "Astern Quest")
        shell.launcher_until(lambda shown: shown["selected"]["side"].startswith("words kept"))
        shell.close_launcher()
        rows = into_page(shell, "Astern Quest")
        assert "Talk" not in rows, rows
        assert rows[-2:] == ["Your Words", "Forget Your Words"], rows
        shell.down_to("Your Words")
        assert shell.showing()["selected"]["side"] == words, shell.showing()["selected"]
        forgotten_once_asked(shell, words, "ASTERN", "Astern Quest")
        # Opened again, its page lists neither: the rows shown gone were the last of them.
        shell.close_launcher()
        rows = into_page(shell, "Astern Quest")
        assert not {"Your Words", "Forget Your Words"} & set(rows), rows
    finally:
        if inbox.is_file():
            inbox.unlink()
        (PRESENCE / "astern.json").unlink(missing_ok=True)
        shell.close_launcher()
        left_the_node("s-astern")


def foot_said(shown: Json) -> str:
    """Give what the foot says as one line, its phrases' no-break spaces as plain ones."""
    return " ".join(shown["saying"]).replace("\xa0", " ")


def refused_then_laid_back(shell: Shell, words: str) -> None:
    """Return `words` in ASTERN's Talk, refused by its node, then lay it as living on kestrel.

    The refusal waits to be judged while its row reads near, the field empty as after any
    Return; once the row says kestrel the words stand in it again, kept as its draft.
    """
    since = shell.mark()
    with shell.told("refused ASTERN: judged again as its row changes"):
        shell.send_key("ret")
    assert shell.showing()["typed"] == "", shell.showing()
    lay("ASTERN", "Astern Quest", {"state": "listening", "busy": False, "relayedFrom": "kestrel"})
    kept = "your words are kept \u00b7 ASTERN lives on kestrel"
    shell.launcher_until(lambda shown: shown["typed"] == words and kept in foot_said(shown))
    shown = shell.showing()
    assert (shown["asking"], shown["caret"]) == (True, len(words)), shown
    assert "didn't open" not in foot_said(shown), shown
    logged = launcher_on_niri.logged_since(shell, since)
    assert (
        "launcher: words of the person's for a session on another machine, ASTERN on "
        '"kestrel", were refused by its node and laid back where typed (a talk)'
    ) in logged, shell.tail()
    worded = [one for one in logged.splitlines() if words in one and "report[" not in one]
    assert not worded, f"the journal said the words typed: {worded}"
    drafts_keep(words, [len(words)])


def forgotten_once_asked(shell: Shell, words: str, address: str, title: str) -> None:
    """Forget the words kept for a session from the rows that read them, asked in its own words.

    Those rows are its page's, or its row's under Your Words once its own is gone. Return
    writes the line Forget Your Words is, a second asks whose words go, and a third lets
    them go: the rows show as gone, where they left, as any row that leaves while he reads
    it does, the drafts keep none and the journal says how many.
    """
    shell.down_to("Forget Your Words")
    shell.send_key("ret")
    shell.launcher_until(
        lambda shown: (shown["command"] or {}).get("line") == "forget" and not shown["linedFresh"]
    )
    assert drafted_carets(words) == [len(words)], "the first Return forgot them"
    since = shell.mark()
    with shell.told("ask ready"):
        shell.send_key("ret")
    shell.launcher_until(lambda shown: shown["takesAnswer"])
    asking = shell.showing()
    assert asking["question"] == f"Forget Your Words for {title}?", asking
    shell.send_key("ret")
    shell.launcher_until(lambda shown: f"your words for {title} are gone" in foot_said(shown))
    shell.launcher_until(lambda shown: gone_from(shown, "fact:agent:kept:0"))
    assert gone_from(shell.showing(), "verb:agent:forget"), shell.showing()
    drafts_keep(words, [])
    assert (
        f"launcher: words of the person's kept for a session on another machine, {address} "
        'on "kestrel", were deleted at the person\'s own key (1 pieces)'
    ) in launcher_on_niri.logged_since(shell, since), shell.tail()


def drafts_keep(words: str, carets: list[int]) -> None:
    """Wait until the shell's drafts file keeps `words` with just these carets, none for gone.

    The file is written a moment after what it keeps changes, so it's read until it says so.
    """
    deadline = time.monotonic() + 10
    while (kept := drafted_carets(words)) != carets:
        assert time.monotonic() < deadline, f"the drafts keep {words!r} at {kept}, not {carets}"
        time.sleep(0.1)


def drafted_carets(words: str) -> list[int]:
    """Each caret the shell's drafts file keeps with `words`, wherever in it they're kept."""
    carets: list[int] = []

    def walk(held: object) -> None:
        if isinstance(held, dict):
            if held.get("text") == words and isinstance(held.get("caret"), int):
                carets.append(held["caret"])
            for value in held.values():
                walk(value)
        elif isinstance(held, list):
            for value in held:
                walk(value)

    for kept in (STATE / "quickshell/by-shell").glob("*/launcher-drafts.json"):
        with contextlib.suppress(ValueError):
            walk(json.loads(kept.read_text()))
    return carets


def talk_opened(shell: Shell) -> None:
    """Open Listening Quest's talk from a shut launcher, typing as it opens: Talk on its page.

    A cell's Return goes to it, so its talk is the Talk its page holds among its acts.
    """
    into_page(shell, "Listening Quest")
    shell.down_to("Talk")
    shell.send_key("ret")
    shell.launcher_until(lambda shown: shown["asking"])


def talk_cleared(shell: Shell) -> None:
    """Empty Listening Quest's talk whatever a failure left it in, so no case after inherits it.

    The talk opens again typing however it was left, and Ctrl+U clears to the caret, which
    five Rights take past what any case here types.
    """
    shell.close_launcher()
    talk_opened(shell)
    for _ in range(5):
        shell.send_key("right")
    shell.send_key("ctrl-u")
    shell.launcher_until(lambda shown: shown["typed"] == "")


def read_whole(shell: Shell, words: str, answer: str, shoot: Callable[[str], None]) -> None:
    """Pick the newest talk under Talk's field, and hold that its drawer says it whole.

    Under the field his words keep two lines and its answer a few. Picked by j in normal,
    the talk is read whole in its drawer, named for the cell it's with, his words and how it
    went, which the step into a session's talks was for before its page held them (B3QV1X,
    07e46468).
    """
    shell.normal()
    shell.send_chars("j")
    shell.launcher_until(
        lambda shown: (
            shown["talkPicked"] == 0
            and (shown["drawer"] or {}).get("shown")
            and shown["drawer"]["facts"] == ["You Said", "How It Went"]
        )
    )
    read = shell.showing()["drawer"]
    assert read["title"] == "Listening Quest", read
    assert [words, answer] == [value for value in read["values"] if value], read
    shoot("talk-read")
    # k from the newest lets it go, and its drawer with it.
    shell.send_chars("k")
    shell.launcher_until(
        lambda shown: shown["talkPicked"] == -1 and not (shown["drawer"] or {}).get("shown")
    )


@pytest.mark.usefixtures("at_shots_scale")
def test_a_talk_shows_under_its_field_sent_then_waiting_then_answered(
    shell: Shell, shoot: Callable[[str], None]
) -> None:
    """What Joel says to a session stands under the field until it answers, as the line's do.

    Talk opened over empty rows and said nothing once sent (Joel at 19:30 on 2026-11-13: "no
    feedback, they need to feel more like the void"). Before any talk the card is the field
    and its foot alone; his words then stand with sent, then delivered as the session's row
    says it, and its answer in their place, which is told read once shown two seconds. How
    each stage reads is tests/talk-line.qml's.
    """
    words, answer = "is the tide in yet", "Rising, and full by six."
    inbox = STEER / "LISTEN"
    replies = inbox / "replies"
    replies.mkdir(parents=True, exist_ok=True)
    steered = set(inbox.glob("*.json"))
    talk: Path | None = None

    def now() -> str:
        return datetime.now(UTC).isoformat(timespec="milliseconds").replace("+00:00", "Z")

    try:
        talk_opened(shell)
        shell.launcher_until(lambda shown: shown["asking"] and shown["talks"] == [])
        card = shell.showing()["card"]
        assert card["foot"] - card["top"] == card["drawn"], card
        shoot("talk-empty")
        shell.send_chars(words)
        shell.launcher_until(lambda shown: shown["typed"] == words)
        shoot("talk-typed")
        since = shell.mark()
        shell.send_key("ret")

        def standing(shown: Json) -> tuple[object, ...]:
            talks = cast("list[Json]", shown["talks"] or [{}])
            first = talks[0]
            return (len(talks), first.get("line"), first.get("stands"), first.get("waiting"),
                first.get("answers"), first.get("by"))  # fmt: skip

        shell.launcher_until(lambda shown: standing(shown) == (1, words, "sent", "", [], ""))
        card = shell.showing()["card"]
        assert card["foot"] - card["top"] > card["drawn"], card
        shown_after_return(shell, since)
        shoot("talk-sent")
        # The session's inbox took it, and its talk's own file, named by the id the launcher
        # gave it and opened by the node, says what became of it, as pi says it.
        talk = replies / f"{said_to(inbox, steered, words)}.jsonl"
        # His own Return sent it from Agents' own Talk, and the shell said so as it went.
        journal_says(shell, since, "report[pressed talk keyed]")
        delivered = {"stage": "delivered", "at": now(), "session": "s-listen", "from": "joel",
            "text": words}  # fmt: skip
        talk.write_text(json.dumps(delivered) + "\n")
        waits = "delivered"
        shell.launcher_until(lambda shown: standing(shown) == (1, words, "", waits, [], ""))
        shoot("talk-waiting")
        replied = {"stage": "replied", "at": now(), "text": answer}
        with talk.open("a") as lines:
            lines.write(json.dumps(replied) + "\n")
        shell.launcher_until(
            lambda shown: standing(shown) == (1, words, "", "", [answer], "Listening Quest")
        )
        shoot("talk-answered")
        # Shown while it's open, the answer is heard, which the daemon says in its file.
        deadline = time.monotonic() + 10
        while '"stage":"read"' not in talk.read_text():
            assert time.monotonic() < deadline, talk.read_text()
            time.sleep(0.1)
        read_whole(shell, words, answer, shoot)
    finally:
        if talk is not None:
            talk.unlink(missing_ok=True)
        for one in set(inbox.glob("*.json")) - steered:
            one.unlink()


def said_to(inbox: Path, steered: set[Path], words: str) -> str:
    """Give the id of the talk these words went in as, once their steer is in the inbox."""
    deadline = time.monotonic() + 10
    while True:
        for one in set(inbox.glob("*.json")) - steered:
            steer = json.loads(one.read_text())
            if steer.get("text") == words and str(steer.get("id", "")).startswith("talk-"):
                return str(steer["id"])
        assert time.monotonic() < deadline, sorted(inbox.glob("*.json"))
        time.sleep(0.1)


def shown_after_return(shell: Shell, since: int) -> None:
    """Say how long words given took from their Return to the frame showing them, as said."""
    deadline = time.monotonic() + 10
    while not (
        took := re.search(
            r"words given shown (\d+) ms", shell.log.read_bytes()[since:].decode(errors="replace")
        )
    ):
        assert time.monotonic() < deadline, shell.tail()
        time.sleep(0.1)
    logging.getLogger(__name__).info("words given were shown %s ms after Return", took[1])


def acts_named(drawer: Json) -> list[str]:
    """Give the acts a cell's drawer names, Return's first by its mark and never a step."""
    acts = [str(act) for act in drawer["acts"]]
    assert acts[:1] == ["\u21b5 Go To"], f"a cell's drawer doesn't lead with Return's act: {drawer}"
    assert "Talk" in acts, f"a cell's drawer names no Talk: {drawer}"
    steps = [act for act in acts if "verb:" in act or act == "Read the Details"]
    assert not steps, f"a cell's drawer names a step among its acts: {drawer}"
    return acts


def test_a_cell_found_by_typing_draws_the_drawer_served_for_it_and_its_line_of_acts(
    shell: Shell,
) -> None:
    """A cell found by typing draws the drawer the daemon serves for it, naming its acts there.

    No watch serves a drawer for a cell that isn't shown, and a cell found is met where Cells
    isn't watched, from home as from Agents, so its drawer is asked as its row is first drawn
    and comes a round trip on. Its acts are its page's rows, a Ctrl+] away, and its drawer
    names those its row serves by their words, Return's first, as a session's did, found by
    typing or listed under Cells (B3QV1X, 2026-12-14: nothing he could read is lost). What
    it says is the daemon's to say (modules/agents' cell_page.rs): here only that it's drawn,
    its figure beside the fact that has one.
    """
    usage_dated_today("LISTEN")

    def drawn(name: str, facts: list[str]) -> Callable[[Json], bool]:
        return lambda shown: (
            bool((shown["drawer"] or {}).get("shown"))
            and shown["drawer"]["title"] == name
            and shown["drawer"]["facts"][: len(facts)] == facts
        )

    found(shell, "listening quest", "Listening Quest")
    shell.launcher_until(drawn("Listening Quest", ["Last Turn", "Context"]))
    drawer = shell.showing()["drawer"]
    # Its eyebrow is its address, then its machine where one is known.
    assert drawer["eyebrow"].split(" \u00b7 ")[0] == "LISTEN", drawer
    assert "Pause" in acts_named(drawer), drawer
    # Context alone draws a figure beside its value, Meter's stroke of how full.
    shell.launcher_until(lambda shown: drawn_figures(shown) == {"Context": "stroke"})
    # One that says where it stands leads with its own three lines, as the daemon orders them.
    found(shell, "paused quest", "Paused Quest")
    shell.launcher_until(drawn("Paused Quest", ["Doing", "Waiting On", "Last Landing"]))
    assert "Resume" in acts_named(shell.showing()["drawer"]), shell.showing()["drawer"]
    shell.close_launcher()
    opened(shell)
    shell.step_in()
    shell.down_to("Quiet")
    shell.step_in()
    shell.launcher_until(
        lambda shown: (
            shown["held"] == ["agents", "Cells", "Quiet"]
            and drawn("Listening Quest", ["Last Turn", "Context"])(shown)
        )
    )
    assert "Pause" in acts_named(shell.showing()["drawer"]), shell.showing()["drawer"]


def test_za_shows_a_cells_fold_above_its_more_line_its_prose_giving_way(shell: Shell) -> None:
    """Opened by z a, the fold's line and its first bit stand above the more line.

    A cell's prose runs past its card, so opened, the fold would stand under it, out of
    sight, and z a would change nothing seen. The prose gives up whole lines from its end for
    the fold instead, its rest counted under the more line (VKCF3Z, bfdad751).

    Its session says no usage here, so its drawer leads with no facts of a turn: under those
    and the two lines of a cell's acts the card kept none of the prose, which the drawer
    allows, and the fade of the last line kept had nothing to stand on.
    """
    record = laid_record("LISTEN")
    laid_whole(
        "LISTEN",
        {
            **{key: value for key, value in record.items() if key != "usage"},
            "at": datetime.now(UTC).isoformat(),
        },
    )
    try:
        the_fold_opens_above_the_more_line(shell)
    finally:
        laid_whole("LISTEN", {**record, "at": datetime.now(UTC).isoformat()})


def the_fold_opens_above_the_more_line(shell: Shell) -> None:
    """Open Listening Quest's fold by z a and hold where its prose and its bits stand."""
    found(shell, "listening quest", "Listening Quest")
    shell.launcher_until(
        lambda shown: (
            shown["drawer"]["shown"] and shown["drawer"]["nerd"] and not shown["drawer"]["facts"]
        )
    )
    shell.normal()
    shell.send_chars("za")

    # Read once every bit is made, which the repeater does after it counts them.
    def laid(shown: Json) -> bool:
        drawer = shown["drawer"]
        lasts = drawer["lines"]["nerdLast"]
        return drawer["folded"] is False and len(lasts) == len(drawer["nerd"]) and None not in lasts

    shell.launcher_until(laid)
    opened = shell.showing()["drawer"]
    shell.send_chars("za")
    shell.launcher_until(lambda shown: shown["drawer"]["folded"] is True)
    shut = shell.showing()["drawer"]
    shell.on_find()
    # The last line it keeps fades at its end, as a long name does as it
    # reads on, so it says more follows rather than read as a broken
    # sentence; shut, its prose is whole to its ellipsis (VKCF3Z, 448f6cc6).
    fade = opened.get("wordsFade")
    assert fade, f"its kept prose ends with nothing to say more follows: {opened}"
    assert fade["from"] < fade["to"], f"its fade covers nothing: {opened}"
    # Its words are laid by how wide Qt draws them, so its lines break where
    # Qt's do and its fade ends on the ink: the face's metrics measured a
    # line of the serif 236 pixels wide where Qt drew it 229. They're laid to the line that
    # fades and no further, since nothing reads the rest, and each word laid is measured.
    widths = cast("list[int]", opened["laidWidths"])
    assert len(widths) == fade["line"] + 1 < opened["bodyLines"], (
        f"its words laid past the line that fades, or short of it: {opened}"
    )
    assert abs(widths[fade["line"]] - fade["to"]) <= 1, (
        f"its words laid by a measure wider than Qt draws them: {opened}"
    )
    # Drawn only where effects draw: Qt drawing in software draws none, and
    # a mask it can't draw would take the whole line with it, so there the
    # line stands whole to its last word (VKCF3Z, f24de250).
    effects = os.environ.get("QT_QUICK_BACKEND") != "software"
    assert opened.get("fadeDrawn") is effects, (
        f"its fade not drawn just where effects are: {opened}"
    )
    assert shut.get("wordsFade") is None, f"shut, its prose still fades: {shut}"
    _, *bits = cast("list[float]", opened["lines"]["nerd"])
    foot = cast("float", opened["foot"])
    assert bits, f"its fold opens on no bits: {opened}"
    assert bits[0] < foot, f"its fold's line and first bit stand below its foot: {opened}"
    # A bit is shown whole or not at all: a value's second line cut at the
    # foot showed the tops of its letters alone.
    lasts = cast("list[float]", opened["lines"]["nerdLast"])
    cut = [(first, last) for first, last in zip(bits, lasts, strict=True) if first < foot < last]
    assert not cut, f"a bit stands across its foot: {opened}"
    assert opened["moreSays"] != "", f"it hides its prose's rest unsaid: {opened}"


def drawn_figures(shown: dict[str, Any]) -> dict[str, str]:
    """Each drawer fact drawing a figure, by its name, to the figure's shape."""
    drawer = shown["drawer"]
    return {
        fact: figure
        for fact, figure in zip(drawer["drawnFacts"], drawer["figures"], strict=True)
        if figure
    }


def test_a_paused_cells_glyph_is_never_drawn_in_a_live_ones_colour(shell: Shell) -> None:
    """A paused row's glyph is muted, never a live row's colour, warning or none (#2052).

    A cell's row does an act of its own by Return and holds its page besides, so its mark
    keeps the hue served: the program's for a live cell, the warning's for one nearly full,
    muted for one that isn't live. Muted as every row that holds more is, a live cell with
    nothing to warn of wore a paused one's mark on every list of cells, the two apart only
    by the word at the right, and this case held only because its one live cell is 84% full
    (B3QV1X, 2026-12-15). So a live cell with nothing to warn of is laid beside them.
    """
    names = ("Listening Quest", "Calm Quest", "Paused Quest")
    wanted = (
        "Listening Quest \u00b7 84% full",
        "Calm Quest \u00b7 quiet",
        "Paused Quest \u00b7 paused",
    )

    # Each row is waited for until it says how it stands. The case before may have just laid
    # the listening cell's record again, as the fold's does, and a cell found is asked for
    # again as it changes and said anew in place, a moment after it's listed: read at its
    # first frame it was drawn without its fullness, and with it a moment later, in 13 of 40
    # turns of the two cases run one after the other (2026-12-14).
    def all_as_they_stand(shown: Json) -> bool:
        reads = [str(thing["reads"]) for thing in shown["things"]]
        return all(any(said.startswith(one) for said in reads) for one in wanted)

    try:
        lay(
            "CALMER",
            "Calm Quest",
            {"orchestratedBy": "BOSSES", "busy": False, "state": "listening"},
        )
        # Found together by the word their quests share, so one list draws them all.
        opened(shell)
        shell.type_in("quest")
        shell.launcher_until(all_as_they_stand)
        laid = json.loads(shell.as_account(shell.ipc("laidOut")))
        drawn = {
            name: row
            for row in laid["rows"]
            for name in names
            if any(word["text"] == name for word in row["words"])
        }
        assert set(drawn) == set(names), laid["rows"]
        inks = {name: row["words"][0]["ink"] for name, row in drawn.items()}
        # Said with what each row read as: the inks alone said nothing of why a live cell
        # looked paused.
        told = {name: (row["reads"], inks[name]) for name, row in drawn.items()}
        for live in ("Listening Quest", "Calm Quest"):
            assert inks["Paused Quest"] != inks[live], f"paused looks live as {live}: {told}"
    finally:
        (PRESENCE / "calmer.json").unlink(missing_ok=True)
        shell.close_launcher()
        left_the_node("s-calmer")


def test_a_part_that_does_nothing_wears_its_mark_as_quietly_as_those_beside_it(
    shell: Shell,
) -> None:
    """Footprint's Traffic, which nothing reads yet, is never the one colour on its page.

    It says only "…" and holds no act, so it is no act to wear a hue: its mark is muted as
    Queue's is, which holds more (B3QV1X, 2026-12-14).
    """
    opened(shell)
    shell.down_to("Footprint")
    shell.step_in()
    names = ("Traffic", "Queue")
    shell.launcher_until(
        lambda shown: (
            shown["held"] == ["agents", "Footprint"]
            and all(name in shown["rows"] for name in names)
        )
    )
    laid = json.loads(shell.as_account(shell.ipc("laidOut")))
    marks = {
        name: row["words"][0]["ink"]
        for row in laid["rows"]
        for name in names
        if row["reads"].startswith(f"{name} · ")
    }
    assert set(marks) == set(names), laid["rows"]
    assert marks["Traffic"] == marks["Queue"], f"Traffic alone wears a colour: {marks}"


def test_return_on_a_row_with_no_act_holds_still_and_says_why(shell: Shell) -> None:
    """Return on Footprint's Traffic leaves the launcher open on it, and the foot says why.

    It holds no act and nothing under it, so Return has nothing to do there. It shut the
    launcher on a line he had only come to read; held still, the launcher stays open with
    its cursor where it was and the foot says "nothing more here" where Return's verb would
    stand (B3QV1X, 2026-12-14).
    """
    opened(shell)
    shell.down_to("Footprint")
    shell.step_in()
    shell.launcher_until(
        lambda shown: shown["held"] == ["agents", "Footprint"] and "Traffic" in shown["rows"]
    )
    shell.down_to("Traffic")
    shell.send_key("ret")
    shell.launcher_until(
        lambda shown: "nothing more here" in " ".join(shown["saying"]).replace("\xa0", " ")
    )
    shown = shell.showing()
    assert shown["open"], f"Return on a row with no act shut the launcher: {shown}"
    stands = (shown["held"], (shown["selected"] or {}).get("name"))
    assert stands == (["agents", "Footprint"], "Traffic"), f"the cursor moved: {shown}"


def two_found(shell: Shell) -> tuple[str, str]:
    """Find the cells by the word their quests share, and give the first two the daemon found.

    The word finds Quests too, Agents' own part, which typing there still finds, so the
    first cell is selected before its name is given.
    """

    def cells(shown: Json) -> list[str]:
        return [name for name in cast("list[str]", shown["rows"]) if name != "Hyphae"]

    opened(shell)
    shell.type_in("quest")
    shell.launcher_until(lambda shown: shown["held"] == ["agents"] and len(cells(shown)) > 1)
    rows = cells(shell.showing())
    shell.down_to(rows[0])
    return rows[0], rows[1]


def rested_on(name: str) -> Callable[[Json], bool]:
    """Test that the cell named is selected, its own drawer out."""
    return lambda shown: (
        (shown["selected"] or {}).get("name") == name
        and bool((shown["drawer"] or {}).get("shown"))
        and (shown["drawer"] or {}).get("title") == name
    )


def test_arrows_between_two_cells_found_make_none_of_agents_rows(shell: Shell) -> None:
    """Arrows between two cells found, each drawing its drawer, make none of Agents' rows.

    Listing a session's acts by making its row's verbs made its facts and acts as rows, about
    nine for each arrow resting on a session, 891 in a held arrow's turns (keeps-up,
    2026-11-12). A cell's drawer names its acts by their words, making none of them, and a
    drawer come for a cell found makes the door to its page again, never its row.
    """
    names = two_found(shell)
    # Each drawer has come before the count: a cell found asks for its own as it's first drawn.
    shell.launcher_until(rested_on(names[0]))
    for key, name in (("down", names[1]), ("up", names[0])):
        shell.send_key(key)
        shell.launcher_until(rested_on(name))
    before = made_by_agents(shell)
    for _ in range(ARROWS_PAST):
        for key, name in (("down", names[1]), ("up", names[0])):
            shell.send_key(key)
            shell.launcher_until(rested_on(name))
    # Named, so a run that makes one says which: the count alone told nothing of why.
    made = shell.rows_made_since("agents", before)
    assert not made, f"arrows between two cells found made of Agents' rows: {', '.join(made)}"


def test_a_word_a_dozen_cells_share_makes_one_row_at_home_and_each_once_in_agents(
    shell: Shell,
) -> None:
    """A word a dozen cells share makes one of their rows at home, and each once in Agents.

    Every cell an answer found was made at each letter typed, fifty at the most and each
    with its Return, at home too, where one of them is listed; and the case that held a
    letter typed at home to no row of Agents' went with the tree of sessions (a council,
    2026-12-14). A letter more makes home the one row it lists and Agents each cell found,
    each with its Return, and a found cell that changes is made again alone.

    What is counted is what the letter or the cell's change made. Each count spans about a
    second, and a telling of the machine's measures inside one made Machines' row and
    Footprint's too: four rows for the one cell, changed or at home, in two of four runs of
    one build, and 26 for the dozen in Agents where a telling was held inside that count
    (2026-12-18). The dozen's rows in Agents are more than the shell names, so there the rows
    a telling made are left out by their count; after it each row is named, and only those
    two parts are left out, so a change that had every cell found made again as its telling
    was taken still fails.
    """
    quiet = {"state": "listening", "busy": False}
    today = datetime.now().astimezone().date().isoformat()
    roomy = {**FULL, "day": today, "context": {"used": 100000, "limit": 1000000}}
    cells = {f"DRFT{at:02d}": f"Drifting {name}" for at, name in enumerate(DOZEN, 1)}
    more = f"{len(cells) - 1} more"

    def all_found(shown: Json) -> bool:
        return shown["typed"].startswith("driftin") and sorted(shown["rows"]) == sorted(
            cells.values()
        )

    def best_and_more(shown: Json) -> bool:
        return more in (shown["selected"] or {}).get("side", "")

    def fills(shown: Json) -> bool:
        return any(
            thing["reads"].startswith("Drifting Anchor \u00b7 84% full")
            for thing in shown["things"]
        )

    try:
        for address, title in cells.items():
            lay(address, title, {**quiet, "usage": roomy} if address == "DRFT01" else quiet)
        # In Agents first, which lists every cell found, so the daemon holds them all by the
        # time home is counted. All but the last letter is typed before the count, so what
        # is counted is one letter's: the cells standing for its answer, then the answer.
        opened(shell)
        shell.type_in("driftin")
        shell.launcher_until(all_found)
        shell.made_settled("agents")
        before = made_untold(shell)
        shell.type_in("g")
        shell.launcher_until(all_found)
        shell.made_settled("agents")
        listed = made_untold(shell) - before
        # The last of them named, so a run that makes more says which: a count of 26 for a
        # dozen cells told nothing of the two past each cell's row and its Return.
        assert listed <= ROW_AND_RETURN * len(cells), (
            f"a letter more in Agents made {listed} rows for {len(cells)} cells found, "
            f"those a telling made apart, the last of them all: {made_lately(shell)}"
        )
        before = made_by_agents(shell)
        lay("DRFT01", cells["DRFT01"], {**quiet, "usage": {**FULL, "day": today}})
        shell.launcher_until(fills, timedelta(seconds=5))
        shell.made_settled("agents")
        made = made_but_measures(shell, before)
        assert len(made) <= ROW_AND_RETURN, (
            f"one found cell changed, and Agents made {', '.join(made)}"
        )
        shell.close_launcher()
        shell.as_account(shell.ipc("toggle"))
        shell.launcher_ready()
        shell.type_in("driftin", selecting="Drifting")
        shell.launcher_until(best_and_more)
        shell.made_settled("agents")
        before = made_by_agents(shell)
        shell.type_in("g", selecting="Drifting")
        shell.launcher_until(best_and_more)
        shell.made_settled("agents")
        made = made_but_measures(shell, before)
        assert len(made) <= ROW_AND_RETURN, (
            f"a letter more at home, where one cell found is listed, made {', '.join(made)}"
        )
    finally:
        for one in cells:
            (PRESENCE / f"{one.lower()}.json").unlink(missing_ok=True)
        shell.close_launcher()
        for one in cells:
            left_the_node(f"s-{one.lower()}")


def test_a_found_cells_drawer_beside_the_one_drawn_comes_with_its_key(shell: Shell) -> None:
    """A key to the session beside the one drawn finds its drawer held, drawn with the key.

    Agents watched a session's drawer only once it was drawn, so an arrow to a session's row
    whose drawer the shell didn't hold yet left it a daemon's round trip behind: all ten drawers
    Joel's journal said came "a round trip after its row" from 18 to 19 November were
    sessions', 23 to 71 ms each. So the drawers of the rows beside the one drawn are watched
    too, as Landed's are.
    """
    # A drawer once watched stays held, so the case before's arrows left Paused's held, drawn
    # in the key's frame whether its row was watched ahead or not. Started again, the shell
    # holds none, as on the first walk after a switch.
    shell.restart()
    names = two_found(shell)
    shell.launcher_until(rested_on(names[0]))
    # Room for Paused's drawer, watched ahead as Listening's is drawn, to come before the arrow,
    # since nothing reports it held. On main it's watched only once drawn, so no wait holds it.
    time.sleep(PAST_A_ROUND_TRIP)
    since = shell.mark()
    shell.send_key("down")
    shell.launcher_until(rested_on(names[1]))
    row = shell.showing()["drawer"]["row"]
    # Each state the launcher passed through on the way, as it reports each: any whose drawer
    # followed the row with nothing to draw for it yet waited a round trip. One still drawing
    # the row before is a follow's frame, which isn't this.
    reports, _ = shell.said_since(since)
    passed = [json.loads(said.removeprefix("showing ")) for said in reports
              if said.startswith("showing ")]  # fmt: skip
    short = [shown["drawer"] for shown in passed
             if (shown["drawer"] or {}).get("row") == row
             and not shown["drawer"].get("wanted")]  # fmt: skip
    assert not short, f"{names[1]}'s row was drawn before its drawer: {short}"


def test_every_act_a_sessions_row_held_stands_on_its_cells_page_by_how_it_stands(
    shell: Shell,
) -> None:
    """Each act today's row of a session held is on its cell's page, as its standing allows.

    A session's row held its acts a step in and on its drawer's line; the places hold them
    on its cell's page, so none is lost with the tree (B3QV1X: nothing he could read before
    is lost; the seam's "Where Today's Acts Go"). One that listens is paused or parked, one
    paused resumed, one busy paused or stopped, each closed; one parked is only woken,
    which its own case holds. Carry Home is offered only on a cell another machine holds,
    which no node here has, so the fixture's stand-in holds it (mycelium-places.qml).
    """
    for name, theirs in (
        ("Listening Quest", ["Pause", "Park", "Close"]),
        ("Paused Quest", ["Resume", "Close"]),
        (ORCHESTRATING, ["Pause", "Stop", "Close"]),
    ):
        rows = into_page(shell, name)
        acts = [*ALWAYS, *theirs]
        assert rows[-len(acts) :] == acts, (name, rows)
        # Each is worded, none a row drawn blank for want of its word.
        assert "" not in rows, (name, rows)
        shell.close_launcher()


def held_page_follows_its_cell_to_work(shell: Shell, held: list[str]) -> None:
    """Turn Listening Quest to work and wait for its page, held so, to offer Stop for Park.

    An act no longer offered stands dimmed where it was while the page is held, as any row
    gone does, so Park is read as gone, not as missing.
    """
    listening = laid_record("LISTEN")
    try:
        at = datetime.now(UTC).isoformat()
        laid_whole("LISTEN", {**listening, "busy": True, "state": "busy", "at": at})
        shell.launcher_until(
            lambda shown: (
                shown["held"] == held
                and "Stop" in shown["rows"]
                and gone_from(shown, "row:cell/LISTEN:act:park")
            )
        )
    finally:
        laid_whole("LISTEN", {**listening, "at": datetime.now(UTC).isoformat()})
        daemon_says("1 of ")
        shell.close_launcher()


def test_a_page_held_under_a_lens_follows_its_cell_out_of_the_lens(shell: Shell) -> None:
    """A cell's page stepped into from a lens follows the cell once it has left the lens.

    The launcher makes a held step again only from a row the step above offers now, and the
    daemon drops a cell from a lens as its standing changes, so its page stood as last
    listed, offering Park to a cell at work, until he stepped out (a council, 2026-12-14).
    Agents offers the page he holds from the list he stepped from, so it follows the daemon.
    """
    name = "Listening Quest"
    held = ["agents", "Cells", "Quiet", name]
    opened(shell)
    shell.step_in()
    shell.down_to("Quiet")
    shell.step_in()
    shell.launcher_until(lambda shown: shown["held"] == held[:3] and name in shown["rows"])
    shell.down_to(name)
    shell.step_in("ctrl-bracketright")
    shell.launcher_until(lambda shown: shown["held"] == held and "Park" in shown["rows"])
    held_page_follows_its_cell_to_work(shell, held)


def test_a_lens_takes_filter_and_sort_and_says_what_it_was_asked_for(shell: Shell) -> None:
    """A lens takes :filter and :sort, the daemon keeping and ordering, and says what it was asked.

    A session among hundreds isn't found by reading a lens down, so each lens of cells takes
    `:filter` with a standing, a machine, a repository or a network and `:sort` with spend,
    context, age or turn, and then leads with a row saying what it is filtered and ordered by
    (B3QV1X, 2026-12-18). The step he holds is made again watching the place the daemon serves
    the lens so asked at, so he steps nowhere; either command alone puts its half back; a word
    that names nothing says so in words, never an empty place; and an order the lens doesn't
    take is refused on the line, as Vim refuses an argument, and asks nothing.

    The lens asked for is another place than the one the step showed, and its answer comes a
    round trip after the ask. The shell named that place itself, so it draws it as served
    whenever the answer comes and whatever was pressed meanwhile, on no bound of time: the
    making's bound stays off here, as for every other case, and one ask is followed at once
    by a move down, as he types ahead. Bounded as a step's catching up is, a key before the
    answer left the cells in the order before, under a row naming the new one (a council,
    2026-12-18).
    """
    name = "Listening Quest"
    held = ["agents", "Cells", "Quiet"]
    # Two more of the quiet, each begun an hour before the last, so an order by age is one
    # order and no other: the session the suite laid as it began is the newest of the three.
    # Each says when it went quiet too, which the suite's own doesn't, so the lens's own
    # order is one order as well, and neither of age's: the later quiet first, and last the
    # one that says no time. Cells that say none stand as the node lists them, and three
    # such stood in one order and then another under one filter (a run of 2026-12-18). The
    # lens as first stepped into is read for its cells alone: its rows are held still from
    # the step a case before made, so the two laid since stand after the one it knew.
    hour = 3_600_000
    aged = (("MIDDLE", "Middling Quest", 1), ("ELDEST", "Eldest Quest", 2))
    for address, title, ago in aged:
        at = int(time.time() * 1000) - ago * hour
        quiet = {"busy": False, "state": "listening", "changed": at}
        lay(address, title, {**quiet, "owner": {**owner(), "startedAt": at}})
    newest = [name, "Middling Quest", "Eldest Quest"]
    own = ["Middling Quest", "Eldest Quest", name]

    def asked(line: str, leads: str, cells: int = 3, *, ahead: bool = False) -> list[str]:
        """Run `line` on the : line and give the rows once `leads` leads `cells` cells.

        With `ahead`, a move down follows the Return at once, ahead of the lens's answer.
        """
        shell.normal()
        shell.send_chars(f":{line}")
        shell.launcher_until(lambda shown: (shown["command"] or {}).get("line") == line)
        shell.send_key("ret")
        if ahead:
            shell.send_key("down")
        shell.launcher_until(
            lambda shown: (
                shown["held"] == held
                and shown["command"] is None
                and shown["rows"][:1] == [leads]
                and len(shown["rows"]) == cells + 1
            )
        )
        return cast("list[str]", shell.showing()["rows"])

    try:
        for address, _, _ in aged:
            node_holds(f"session:s-{address.lower()}")
        opened(shell)
        shell.step_in()
        shell.down_to("Quiet")
        shell.step_in()
        shell.launcher_until(
            lambda shown: shown["held"] == held and sorted(shown["rows"]) == sorted(own)
        )
        ordered = asked("sort age", "newest first")
        assert ordered[1:] == newest, f"the newest leads, under what was asked: {ordered}"
        turned = asked("sort!", "oldest first", ahead=True)
        assert turned[1:] == newest[::-1], f"turned, the oldest leads, a key since: {turned}"
        unknown = "no standing, machine, repository or network is called nowhere-at-all"
        asked("filter nowhere-at-all", f"{unknown} \u00b7 oldest first", 0)
        asked("filter", "oldest first")
        kept = asked("filter quiet", "quiet \u00b7 oldest first", ahead=True)
        assert kept[1:] == newest[::-1], f"the quiet, filtered to the quiet, as ordered: {kept}"
        unordered = asked("sort", "quiet")
        assert unordered[1:] == own, f"its own order put back, the filter kept: {unordered}"
        shell.normal()
        shell.send_chars(":filter")
        shell.launcher_until(lambda shown: (shown["command"] or {}).get("line") == "filter")
        shell.send_key("ret")
        shell.launcher_until(
            lambda shown: (
                shown["held"] == held and shown["command"] is None and shown["rows"] == own
            )
        )
        shell.normal()
        shell.send_chars(":sort weight")
        shell.launcher_until(lambda shown: (shown["command"] or {}).get("line") == "sort weight")
        shell.send_key("ret")
        shell.launcher_until(
            lambda shown: (
                shown["commandSaid"] == "E475: Invalid argument: weight"
                and shown["held"] == held
                and shown["rows"] == own
            )
        )
    finally:
        catching_up_ends(shell, tuple(address for address, _, _ in aged))


def test_a_page_come_back_to_past_a_second_door_follows_its_cell(shell: Shell) -> None:
    """A cell's page come back to by Ctrl+O, past a door gone through from it, follows the cell.

    A page found by typing is a door under Cells, which lists no such row, and Agents kept
    one door a part, let go as the part was left: through a second door and back, the page
    was offered by nothing, and stood as it was listed at the jump (the same council).
    """
    name = "Listening Quest"
    held = ["agents", "Cells", name]
    rows = into_page(shell, name)
    assert "Park" in rows, rows
    shell.down_to("Networks")
    shell.step_in()
    shell.launcher_until(
        lambda shown: shown["held"] == [*held, "Networks"] and "harbour" in shown["rows"]
    )
    shell.down_to("harbour")
    # A door: it leads under Networks, a shorter way than the one held, so the key is sent
    # and the way waited for, where a step in waits for a longer one.
    since = shell.mark()
    shell.send_key("ret")
    shell.launcher_until(
        lambda shown: (
            shown["held"] == ["agents", "Networks", "harbour"] and shown["rows"] == NETWORK_PAGE
        )
    )
    # Pressed inside Agents, it walks on from Agents' own step, never from home again.
    shell.reported("walked on from 1 of 2 steps held", lambda _: True, since)
    shell.normal()
    shell.send_key("ctrl-o")
    shell.launcher_until(lambda shown: shown["held"] == [*held, "Networks"])
    shell.normal()
    shell.send_chars("-")
    shell.launcher_until(lambda shown: shown["held"] == held and "Park" in shown["rows"])
    held_page_follows_its_cell_to_work(shell, held)


def test_a_listening_cells_park_on_its_page_lands_on_return_and_a_second_sends_it(
    shell: Shell,
) -> None:
    """Park on a listening cell's page lands on Return, and a second Return parks it.

    Parking ends its program to give back its memory until a message or a key wakes it, so
    it's never done by the Return that found it. The node parks it by a steer, as it pauses
    one, and the page stays held, as after any ask a daemon serves, so its rows show what
    became of it. It's laid here and taken away after, since a cell parked stands dormant for every
    case after this one.
    """
    lay("DROWSY", "Drowsy Quest", {"state": "listening", "busy": False})
    inbox = STEER / "DROWSY"
    try:
        rows = into_page(shell, "Drowsy Quest")
        assert rows[-len(ACTS) :] == ACTS, rows
        shell.down_to("Park")
        row = shell.showing()["selected"]
        assert row["told"][:1] == ["\u21b5 park"], row
        shell.send_key("ret")
        shell.launcher_until(
            lambda shown: (
                shown["mode"] == "normal"
                and (shown["selected"] or {}).get("told", [])[:1] == ["\u21b5 park"]
                and not shown["landedFresh"]
            )
        )
        assert not any(inbox.glob("*.json")), "the first Return parked the session"
        shell.send_key("ret")
        deadline = time.monotonic() + 10
        while not any(inbox.glob("*.json")):
            assert time.monotonic() < deadline, "nothing reached the listening session's inbox"
            time.sleep(0.1)
        told = [json.loads(one.read_text()) for one in inbox.glob("*.json")]
        assert [(one["act"], one["from"]) for one in told] == [("park", "joel")], told
        assert shell.showing()["held"] == ["agents", "Cells", "Drowsy Quest"], shell.showing()
        # The page offers Park until the node has parked it, which this one never does, and
        # each Return more on it steered the cell again (a council, 2026-12-14): two more,
        # a landing and a send where the line was put away, reach its inbox as nothing.
        for _ in range(2):
            shell.send_key("ret")
            shell.launcher_until(lambda shown: not shown["landedFresh"])
        # Room for a steer a Return sent to reach the inbox, since nothing says none was sent.
        time.sleep(PAST_A_ROUND_TRIP)
        parks = sorted(one.name for one in inbox.glob("*.json"))
        assert len(parks) == 1, f"a Return more on Park steered it again: {parks}"
        assert (shell.showing()["selected"] or {}).get("name") == "Park", shell.showing()
    finally:
        for one in inbox.glob("*.json"):
            one.unlink()
        (PRESENCE / "drowsy.json").unlink(missing_ok=True)
        shell.close_launcher()
        left_the_node("s-drowsy")


def test_a_press_says_a_key_of_his_made_it_only_where_one_did(shell: Shell) -> None:
    """A cell's Park his own Return sends says a key made it, and a Pause a walk asks says none.

    The agents daemon tells the node the launcher pressed a steer only where the shell says
    a key of his made the press (modules/agents/src/peered.rs), and the shell sends a
    walk's acts on the same connection, so only its own word tells the two apart
    (launcher/Pressed.js). The shell's report says what each press went as, which is read
    here since the daemon, taking this shell for none of a login's, marks neither. An idle
    cell is listed with the quiet, and a walk finds only rows the shell holds, so the place
    and the cell's page are stepped into until each lists what the walk names, and shut
    again before the walk asks for it. The cell is laid here and taken away after, since one
    parked stands dormant for every case after.
    """
    lay("KEYED1", "Keyed Quest", {"state": "listening", "busy": False})
    inbox = STEER / "KEYED1"
    try:
        opened(shell)
        shell.step_in()
        shell.launcher_until(
            lambda shown: shown["held"] == ["agents", "Cells"] and "Quiet" in shown["rows"]
        )
        shell.down_to("Quiet")
        shell.step_in()
        shell.launcher_until(lambda shown: "Keyed Quest" in shown["rows"])
        shell.down_to("Keyed Quest")
        shell.step_in("ctrl-bracketright")
        shell.launcher_until(
            lambda shown: shown["rows"][:1] == ["Standing"] and "Pause" in shown["rows"]
        )
        shell.close_launcher()
        since = shell.mark()
        steps = ["Agents", "Cells", "Quiet", "Keyed Quest", "Pause"]
        asked = json.dumps({"steps": steps, "sure": True})
        did = json.loads(shell.as_account(shell.ipc("doing", shlex.quote(asked))))
        assert did.get("done"), f"a Pause walked from outside wasn't answered done: {did}"
        journal_says(shell, since, "report[pressed pause unkeyed]")
        walked = launcher_on_niri.logged_since(shell, since)
        assert "report[pressed pause keyed]" not in walked, (
            f"a Pause a walk asked said a key of his made it:\n{walked}"
        )
        # The walk's steer is in before his press, so each is read as its own.
        deadline = time.monotonic() + 10
        while not any(inbox.glob("*.json")):
            assert time.monotonic() < deadline, "the walked Pause never reached the cell's inbox"
            time.sleep(0.1)
        since = shell.mark()
        into_page(shell, "Keyed Quest")
        shell.down_to("Park")
        shell.send_key("ret")
        shell.launcher_until(
            lambda shown: (
                shown["mode"] == "normal"
                and (shown["selected"] or {}).get("told", [])[:1] == ["\u21b5 park"]
                and not shown["landedFresh"]
            )
        )
        shell.send_key("ret")
        journal_says(shell, since, "report[pressed park keyed]")
        pressed = launcher_on_niri.logged_since(shell, since)
        assert "report[pressed park unkeyed]" not in pressed, (
            f"a Park his own Return sent said no key of his made it:\n{pressed}"
        )
        # Both steers are in, the walk's and his, before the cell is taken away.
        both = {"pause", "park"}
        deadline = time.monotonic() + 10
        while not both <= {json.loads(one.read_text())["act"] for one in inbox.glob("*.json")}:
            assert time.monotonic() < deadline, "his Park never reached the cell's inbox"
            time.sleep(0.1)
    finally:
        for one in inbox.glob("*.json"):
            one.unlink()
        (PRESENCE / "keyed1.json").unlink(missing_ok=True)
        shell.close_launcher()
        left_the_node("s-keyed1")


def test_a_paused_cells_resume_on_its_page_lands_on_return_and_a_second_sends_it(
    shell: Shell,
) -> None:
    """A paused cell's Return goes to it; Resume on its page lands, and a second Return resumes.

    The page stays held after, as after any ask a daemon serves.
    """
    row = found(shell, "paused quest", "Paused Quest")
    assert row["verb"] == "go to", row
    shell.close_launcher()
    rows = into_page(shell, "Paused Quest")
    assert "Resume" in rows, rows
    assert "Pause" not in rows, rows
    shell.down_to("Resume")
    row = shell.showing()["selected"]
    # Its foot names the act Return leads to, though the first press only lands: no Return
    # hint is the glyph alone (VKCF3Z, 2026-11-07).
    assert row["told"][:1] == ["\u21b5 resume"], row
    assert "\u21b5" not in row["told"], row
    shell.send_key("ret")
    shell.launcher_until(
        lambda shown: (
            shown["mode"] == "normal"
            and (shown["selected"] or {}).get("told", [])[:1] == ["\u21b5 resume"]
            # A Return this soon after landing is taken for the same one
            # doubled, and does nothing.
            and not shown["landedFresh"]
        )
    )
    shell.send_key("ret")
    inbox = STEER / "PAUSED"
    deadline = time.monotonic() + 10
    while not any(inbox.glob("*.json")):
        assert time.monotonic() < deadline, "nothing reached the paused session's inbox"
        time.sleep(0.1)
    told = [json.loads(one.read_text()) for one in inbox.glob("*.json")]
    assert [one["act"] for one in told] == ["resume"], told
    assert shell.showing()["held"] == ["agents", "Cells", "Paused Quest"], shell.showing()
    shell.close_launcher()
    # A line told from anywhere, naming the quest, says who hears it before it's sent, then
    # reaches that session's inbox as a talk does.
    asked = {"ask": "tell", "window": None, "quest": "QEST-20261107-PAUSED"}
    assert rows_answer(asked) == {"to": "PAUSED", "name": "Paused Quest", "why": "quest"}
    sent = rows_answer({**asked, "words": "how goes it?"})
    assert "steered" in sent["sent"], sent
    deadline = time.monotonic() + 10
    while not any("text" in json.loads(one.read_text()) for one in inbox.glob("*.json")):
        assert time.monotonic() < deadline, "the line told never reached the session's inbox"
        time.sleep(0.1)
    talks = [json.loads(one.read_text()) for one in inbox.glob("*.json")]
    assert [one["text"] for one in talks if "text" in one] == ["how goes it?"], talks


def test_a_sessions_stop_is_an_ending_return_writes_and_a_second_steers(shell: Shell) -> None:
    """Return on Stop writes :interrupt rather than stopping; a second steers a stop, unasked."""
    into_page(shell, ORCHESTRATING)
    shell.down_to("Stop")
    inbox = STEER / "BOSSES"

    def stops() -> list[Path]:
        return [p for p in inbox.glob("*.json") if json.loads(p.read_text())["act"] == "stop"]

    shell.send_key("ret")
    shell.launcher_until(
        lambda shown: (
            (shown["command"] or {}).get("line") == "interrupt" and not shown["linedFresh"]
        )
    )
    assert stops() == [], "the first Return stopped the session"
    shell.send_key("ret")
    deadline = time.monotonic() + 10
    while not stops():
        assert time.monotonic() < deadline, "nothing reached the orchestrator's inbox"
        assert not shell.showing()["takesAnswer"], shell.showing()
        time.sleep(0.1)
    told = [json.loads(path.read_text()) for path in stops()]
    assert [(one["act"], one["from"]) for one in told] == [("stop", "joel")], told
    # Close's case below reads every word the orchestrator was sent.
    for path in stops():
        path.unlink()


def test_a_sessions_close_asks_saying_what_stays_and_return_steers_it_closed(
    shell: Shell,
) -> None:
    """Close, last on a cell's page, asks what it leaves, and Return steers it a close.

    The ask is answered as an armed row is (Joel, 2026-11-13): a Return more does it, its foot
    saying so, and any other key, y among them, lets it go without reaching the line.

    It pins the ask and its keys to one clock: askOnce puts the ask on the field's keyNow,
    KeyTimes' monotonic clock, which times the Return too. Were the ask put on the wall clock
    while its keys kept KeyTimes', that Return would read as early for as long as the ask
    stands, and nothing would be steered.
    """
    rows = into_page(shell, ORCHESTRATING)
    assert rows[-1:] == ["Close"], rows
    shell.down_to("Close")
    inbox = STEER / "BOSSES"

    def asked_to_close() -> None:
        """Return writes the line Close is, and a second runs it, which asks until ready."""
        shell.send_key("ret")
        shell.launcher_until(
            lambda shown: (
                (shown["command"] or {}).get("line") == "close" and not shown["linedFresh"]
            )
        )
        with shell.told("ask ready"):
            shell.send_key("ret")
        shell.launcher_until(lambda shown: shown["takesAnswer"])

    asked_to_close()
    asking = shell.showing()
    assert asking["question"] == "Close BOSSES? Its folder stays.", asking
    assert asking["hints"] == ["\u21b5 confirm"], asking
    # y once asked closed it; now it lets the ask go, typing nothing, and nothing is steered.
    shell.send_chars("y")
    shell.launcher_until(
        lambda shown: shown["open"] and shown["question"] == "" and shown["typed"] == ""
    )
    assert not any(inbox.glob("*.json")), "y closed the session"
    asked_to_close()
    shell.send_key("ret")
    deadline = time.monotonic() + 10
    while not any(inbox.glob("*.json")):
        assert time.monotonic() < deadline, "nothing reached the orchestrator's inbox"
        time.sleep(0.1)
    told = [json.loads(one.read_text()) for one in inbox.glob("*.json")]
    assert [(one["act"], one["from"]) for one in told] == [("close", "joel")], told


def in_history(shell: Shell) -> None:
    """Open Now and step into For You's History."""
    in_for_you(shell)
    shell.down_to("History")
    shell.step_in()


def in_history_once_tried(shell: Shell) -> None:
    """Wait for To Try to leave Might Interest You, then step into For You's History."""
    in_interest(shell)
    shell.launcher_until(lambda shown: "To Try" not in shown["rows"])
    shell.close_launcher()
    in_history(shell)


def test_landed_keeps_each_landing_and_what_to_try_waits_in_for_you_until_read(
    shell: Shell,
) -> None:
    """Landed lists what landed, but a plan item ticked alone, saying how many landed today.

    What says what to try waits in For You's To Try, never counted in Landed too; its Return
    steps into it where it lives, in Landed, and reads it, so it goes to For You's History.
    A session changing while Joel is in Landed makes none of its rows again: they were made
    anew at each change, 1,683 a change on Joel's shell (LR3WMN, 2026-11-12).
    """
    opened(shell)
    shell.launcher_until(lambda shown: "Landed" in shown["rows"])
    shell.down_to("Landed")
    # It counts what landed today, a plan item ticked alone not among them, and what's to
    # read is For You's alone to count.
    assert shell.showing()["selected"]["side"] == landed_today(), shell.showing()
    shell.step_in()
    shell.launcher_until(lambda shown: shown["rows"][:2] == [STOPPED, TRY_FIRST])
    assert shell.showing()["selected"]["side"] not in {"", "core.nix#2140"}, shell.showing()
    # No link to it is known and its session has no window, so normal's Return only reads it,
    # keeping the launcher; the find's lands on it, as on any row that changes something.
    shell.normal()
    shell.send_key("ret")
    shell.close_launcher()
    # Only the one saying what to try waits in For You, the one read or not.
    in_interest(shell)
    shell.launcher_until(lambda shown: "To Try" in shown["rows"])
    shell.down_to("To Try")
    shell.step_in()
    shell.launcher_until(lambda shown: shown["rows"] == [TRY_FIRST])
    assert shell.showing()["selected"]["side"] not in {"", "core.nix#2138"}, shell.showing()
    # Its side says when it landed; its drawer is titled by what to try and says the rest
    # after its facts, one of which is what changed. Its change is among the nerdy bits, never
    # a fact, with where it landed, which this one doesn't say (VKCF3Z, ee3bac47, c2d01d53).
    shell.launcher_until(
        lambda shown: (
            (shown["drawer"] or {}).get("title") == TRY_FIRST
            and shown["drawer"]["body"] == TRY_REST
            and "Change" in shown["drawer"]["nerd"]
            and CLOSING in shown["drawer"]["values"]
            and "core.nix#2138" not in shown["drawer"]["values"]
        )
    )
    # Return steps into it where it lives, never a copy of it.
    picks = walked_into_landed(shell)
    assert "Copy What to Try" in shell.showing()["rows"], shell.showing()
    # What Joel makes of it goes to whoever landed it, its session here, as his finding, and
    # is kept a line each for the loop that reads how landings were taken. The foot names
    # where it went as Joel reads it, by its quest's title, never an address (VKCF3Z).
    shell.down_to("Say What You Make of It")
    shell.send_key("ret")
    shell.launcher_until(lambda shown: shown["asking"])
    shell.send_chars("too dim")
    shell.send_key("ret")
    shell.launcher_until(lambda shown: "sent to Paused Quest" in shown["footer"])
    kept = json.loads((STATE / "agents/feedback.jsonl").read_text())
    assert (kept["ref"], kept["address"], kept["line"], kept["words"]) == (
        "core.nix#2138",
        "PAUSED",
        TRY,
        "too dim",
    ), kept
    assert kept["sent"], kept
    # Kept in whole seconds, as the loop keeps its days.
    assert isinstance(kept["at"], int), kept
    climbed_out_of_landed(shell, picks)
    shell.close_launcher()
    # Read, it's gone from To Try and in For You's History, saying when; Landed keeps both.
    in_history_once_tried(shell)
    shell.launcher_until(lambda shown: TRY_FIRST in shown["rows"])
    shell.down_to(TRY_FIRST)
    assert re.fullmatch(r"read .+", shell.showing()["selected"]["side"]), shell.showing()
    shell.close_launcher()
    opened(shell)
    boss = {"busy": True, "state": "busy"}
    made_through(shell, lambda: lay("BOSSES", ORCHESTRATING, {**boss, "usage": FULL}))
    shell.down_to("Landed")
    shell.step_in()
    shell.launcher_until(lambda shown: shown["rows"][:2] == [STOPPED, TRY_FIRST])
    # A session changing while Landed is held remakes none of its landings. Counted against
    # Agents' top, a change measured as one pass there and two here failed 1 run in 4, since
    # the top is laid out once for each source that hears it; so the landings are named by key
    # (Provider.qml's tally keeps the last rows made). Remaking them made 26 rows to the top's 9.
    inside = made_through(shell, lambda: lay("BOSSES", ORCHESTRATING, boss))
    remade = landings_made_last(shell, inside)
    assert not remade, f"a change remade {len(remade)} of Landed's landings: {remade}"


def test_a_step_into_landed_weighs_the_keys_of_one_of_each_run_alike(shell: Shell) -> None:
    """Stepping into Landed weighs the keys of one row of each run saying the same, not each.

    Weighing each of Joel's 2,600 landings for the foot took 270 to 355 ms of every step into
    Landed, most of For You's To Try Return, which steps through it (2026-11-14).
    """
    opened(shell)
    shell.launcher_until(lambda shown: "Landed" in shown["rows"])
    shell.down_to("Landed")
    before = launcher_on_niri.weighed_held_still(shell)
    shell.step_in()
    shell.launcher_until(lambda shown: shown["rows"][:2] == [STOPPED, TRY_FIRST])
    weighed = launcher_on_niri.weighed_held_still(shell) - before
    assert weighed <= WEIGHED_INTO_LANDED, f"a step into Landed weighed {weighed} rows' keys"
    shell.close_launcher()


def test_landed_read_again_with_nothing_changed_looks_at_no_landing(shell: Shell) -> None:
    """Stepping into Landed, then into a landing there, looks at Landed's landings once.

    Landed's rows are read again at each step through it, and each read looked at every one
    of Joel's 2,600 landings again, 27 to 39 ms a time, four times in To Try's Return
    (2026-11-14), though nothing they're made from had changed.
    """
    opened(shell)
    shell.launcher_until(lambda shown: "Landed" in shown["rows"])
    shell.down_to("Landed")
    launcher_on_niri.weighed_held_still(shell)
    before = landings_looked(shell)
    shell.step_in()
    shell.launcher_until(lambda shown: shown["rows"][:2] == [STOPPED, TRY_FIRST])
    # Return would read it, as it goes nowhere; Tab steps into its verbs alone.
    shell.step_in("tab")
    shell.launcher_until(lambda shown: "Say What You Make of It" in shown["rows"])
    launcher_on_niri.weighed_held_still(shell)
    looked = landings_looked(shell) - before
    assert looked <= len(LANDINGS), f"two steps through Landed looked at {looked} landings"
    shell.close_launcher()


# The days within which When.js names a day by its weekday.
LATELY_DAYS = 6


def earlier_days() -> list[tuple[str, int]]:
    """Give Landed's days, newest first, as each is named, and how many each holds.

    A day holds the landings over a day old that landed on it, as the daemon moves them; those
    of the last day are Landed's own, whatever their date.
    """
    now = datetime.now().astimezone()
    today = now.date()
    counted: dict[tuple[str, str], int] = {}
    for one in LANDINGS:
        at = datetime.fromisoformat(one["at"]).astimezone()
        day = at.date()
        if "core.nix#" in one["ref"] and now - at >= timedelta(days=1):
            before = (today - day).days
            named = (
                "Yesterday"
                if before == 1
                else day.strftime("%A")
                if before <= LATELY_DAYS
                else f"{day.day} {day.strftime('%b')}"
            )
            key = (day.isoformat(), named)
            counted[key] = counted.get(key, 0) + 1
    return [(named, count) for (_, named), count in sorted(counted.items(), reverse=True)]


def test_landed_lists_a_row_a_day_before_today_whose_landings_come_only_inside(
    shell: Shell,
) -> None:
    """Landed lists the last day's landings, then a row for each day before, with its count.

    Joel's shell held every one of the past 30 days' landings, 4,270 and 3.95 MB of them, and
    made each a row as it started, about 45% of the rows it made (WCJQSG, bea3796d; 19
    November). A day's landings reach the shell only once he steps into it, so it keeps only
    the last day's as it starts, and the day lists its own, newest first. The shell takes
    whatever its daemon tells it, so the bound on what it kept holds the daemon to it.
    """
    days = earlier_days()
    shell.reported(
        "landings kept as the shell started: ",
        lambda rest: int(rest) < EARLIER,
        shell.launched,
    )
    opened(shell)
    shell.launcher_until(lambda shown: "Landed" in shown["rows"])
    shell.down_to("Landed")
    shell.step_in()
    shell.launcher_until(lambda shown: shown["rows"][-len(days) :] == [day for day, _ in days])
    rows = shell.showing()["rows"]
    assert not any(row.startswith("Earlier change") for row in rows), rows
    newest, count = days[0]
    shell.down_to(newest)
    assert shell.showing()["selected"]["side"] == f"{count} landed", shell.showing()
    shell.step_in()
    # What the launcher shows says only its first rows, so each of those is the day's, newest
    # first, and the side said how many it holds.
    shell.launcher_until(
        lambda shown: (
            shown["held"][-1] == newest
            and shown["rows"][:1] == ["Earlier change 0."]
            and all(row.startswith("Earlier change") for row in shown["rows"])
        )
    )
    shell.close_launcher()


def walked_into_landed(shell: Shell) -> dict[str, Json]:
    """Return on To Try's row, which walks into it in Landed, and give the picks kept before.

    The walk passes through Agents and Landed unlisted: listing Joel's 2,600 landings on the
    way took about 40 of its 84 ms (2026-11-14), so it searches once, for its last step.
    """
    searches, picks = launcher_on_niri.searched(shell), picks_kept()
    shell.send_key("ret")
    shell.launcher_until(lambda shown: shown["held"] == ["agents", "Landed", TRY_FIRST])
    searched = launcher_on_niri.searched(shell) - searches
    assert searched == 1, f"To Try's Return searched {searched} times"
    return picks


def climbed_out_of_landed(shell: Shell, picks: dict[str, Json]) -> None:
    """Climb back by - through each step the walk passed, each listed then, onto its row.

    It starts from the words given on the landing, the step they were asked in. Nothing
    typed led there, so no step on the way learned a pick (`picks` were kept before).
    """
    shell.normal()
    shell.send_chars("-")
    shell.launcher_until(lambda shown: shown["held"] == ["agents", "Landed", TRY_FIRST])
    shell.send_chars("-")
    shell.launcher_until(
        lambda shown: (
            shown["held"] == ["agents", "Landed"]
            and shown["rows"][:2] == [STOPPED, TRY_FIRST]
            and (shown["selected"] or {}).get("name") == TRY_FIRST
        )
    )
    shell.send_chars("-")
    shell.launcher_until(
        lambda shown: (
            shown["held"] == ["agents"]
            and "Landed" in shown["rows"]
            and (shown["selected"] or {}).get("name") == "Landed"
        )
    )
    assert picks_kept() == picks, f"walking to it learned {picks_kept()}, from {picks}"


def picks_kept() -> dict[str, Json]:
    """Give what the launcher has learned was meant by what was typed, as it keeps it."""
    said: dict[str, Json] = {}
    for path in STATE.glob("quickshell/by-shell/*/launcher-picks.json"):
        if path.read_text().strip():
            said.update(cast("dict[str, Json]", json.loads(path.read_text())))
    return said


def landings_made_last(shell: Shell, made: int) -> list[str]:
    """Give the keys of the landings among the last `made` rows Agents made."""
    assert made <= launcher_on_niri.LATELY_KEPT, f"Agents made {made} rows: {made_lately(shell)}"
    lately = shell.made()["lately"]["agents"]
    return [key for key in (lately[-made:] if made else []) if key.startswith("agents:landed:")]


def made_through(shell: Shell, change: Callable[[], None]) -> int:
    """Give how many rows Agents made as the shell heard what `change` changed, a second on."""
    lines, before = agents_lines(shell), made_by_agents(shell)
    change()
    deadline = time.monotonic() + 10
    while agents_lines(shell) == lines:
        assert time.monotonic() < deadline, "the shell never heard the change"
        time.sleep(0.1)
    # A change can come as a few lines, its row's then its drawer's, so it's taken once a
    # second passes with none.
    lines, quiet = agents_lines(shell), time.monotonic()
    while time.monotonic() - quiet < 1:
        time.sleep(0.1)
        if agents_lines(shell) != lines:
            lines, quiet = agents_lines(shell), time.monotonic()
    return made_by_agents(shell) - before


def in_for_you(shell: Shell) -> None:
    """Open Now and step into For You."""
    shell.as_account(shell.ipc("collection", "on"))
    shell.launcher_ready()
    shell.launcher_until(lambda shown: shown["held"] == ["now"] and "For You" in shown["rows"])
    shell.down_to("For You")
    shell.step_in()
    shell.launcher_until(lambda shown: shown["held"] == ["now", "For You"])


# Two of For You's four menus, by the names their rows say (launcher/words/on.json).
NEEDS = "Needs You"
INTEREST = "Might Interest You"


def in_menu(shell: Shell, menu: str) -> None:
    """Step from For You into one of its menus, which is there whatever it holds."""
    shell.down_to(menu)
    shell.step_in()
    shell.launcher_until(lambda shown: shown["held"] == ["now", "For You", menu])


def in_needs(shell: Shell) -> None:
    """Open Now and step into For You's Needs You, where what he must answer or do stands."""
    in_for_you(shell)
    in_menu(shell, NEEDS)


def in_interest(shell: Shell) -> None:
    """Open Now and step into For You's Might Interest You: To Look At, To Try and To Read."""
    in_for_you(shell)
    in_menu(shell, INTEREST)


def unfolded(shell: Shell, shoot: Callable[[str], None], name: str) -> None:
    """Shoot a drawer as it stands, then with its fold opened on za, and fold it again.

    za is normal mode's, typed on the find otherwise, so it's pressed from there and the line
    is left typing again.
    """
    shoot(name)
    shell.normal()
    shell.send_chars("za")
    shell.launcher_until(lambda shown: shown["drawer"]["folded"] is False)
    shoot(f"{name}-open")
    shell.send_chars("za")
    shell.launcher_until(lambda shown: shown["drawer"]["folded"] is True)
    shell.on_find()


@pytest.mark.usefixtures("at_shots_scale")
def test_agents_opens_on_the_places_its_daemon_serves_and_a_cells_drawer_is_worded(
    shell: Shell, shoot: Callable[[str], None]
) -> None:
    """Agents opens on the places the agents daemon serves, drawn as served, never laid out.

    The shell holds no tree of sessions: each row and what its side says is the daemon's
    (modules/agents/contract), and a cell's drawer is its session's, worded as it's served.
    """
    opened(shell)
    # The daemon says how its cells stand together, at the side of the place holding them.
    shell.launcher_until(
        lambda shown: (
            shown["selected"]["name"] == "Cells" and "1 moving" in shown["selected"]["side"]
        )
    )
    assert shell.showing()["selected"]["told"][:1] == ["\u21b5 open"], shell.showing()
    shoot("agents-places")
    shell.close_launcher()
    found(shell, "orchestrating quest", ORCHESTRATING)

    # Its drawer is worded as every drawer is: the daemon serves its eyebrow as
    # a text and its facts by name, which read as another form drew "[object"
    # over blank facts.
    def worded(shown: Json) -> bool:
        drawer = shown["drawer"]
        return (
            drawer["shown"]
            and isinstance(drawer["eyebrow"], str)
            and drawer["eyebrow"] != ""
            and drawer["facts"] + drawer["nerd"] != []
            and all(label != "" for label in drawer["facts"] + drawer["nerd"])
        )

    shell.launcher_until(worded)
    assert not shell.showing()["drawer"]["eyebrowDrawn"].startswith("[object"), shell.showing()
    unfolded(shell, shoot, "agents-drawer-orchestrator")


def test_an_identifier_in_a_fold_is_never_broken_its_name_standing_above_it(shell: Shell) -> None:
    """A quest's id too wide for the fold's value column stands whole under its name.

    At twenty letters, QEST-20261107-BOSSES won't fit beside Quest in a 288-pixel drawer and
    broke at its hyphen; it stands under its name at the full measure instead, as the
    glance's facts do (VKCF3Z, bfdad751).
    """
    found(shell, "orchestrating quest", ORCHESTRATING)
    shell.launcher_until(
        lambda shown: shown["drawer"]["shown"] and "Hypha" in shown["drawer"]["nerd"]
    )
    shell.normal()
    shell.send_chars("za")
    shell.launcher_until(lambda shown: shown["drawer"]["folded"] is False)
    drawer = shell.showing()["drawer"]
    shell.send_chars("za")
    shell.launcher_until(lambda shown: shown["drawer"]["folded"] is True)
    shell.on_find()
    bits = dict(zip(drawer["nerd"], drawer["nerdDrawn"], strict=True))
    assert bits["Hypha"] == {"lines": 1, "under": True}, f"its quest's id breaks: {bits}"


def into_ended(shell: Shell) -> None:
    """Open Agents and step into Cells and then its Ended, where the sessions to reopen are."""
    opened(shell)
    shell.step_in()
    shell.launcher_until(
        lambda shown: shown["held"] == ["agents", "Cells"] and "Ended" in shown["rows"]
    )
    shell.down_to("Ended")
    shell.step_in()
    shell.launcher_until(
        lambda shown: (
            shown["held"] == ["agents", "Cells", "Ended"]
            and shown["rows"][:1] == ["Reopen Them All"]
        )
    )


def test_a_session_whose_folder_is_gone_says_so_before_return_and_is_forgotten(
    shell: Shell,
) -> None:
    """One to reopen whose folder is gone says so on its row, and its Return forgets it.

    It's listed among the ended cells with those there are to reopen, saying its folder is
    gone where the others say theirs, rather than a notice saying after that it wasn't
    reopened (VKCF3Z, 2026-11-07).
    """
    into_ended(shell)
    assert shell.showing()["rows"][:3] == ["Reopen Them All", "Harbour", "Given Back"], (
        shell.showing()
    )
    shell.down_to("Given Back")
    row = shell.showing()["selected"]
    assert (row["side"], row["hue"]) == ("~/trees/given-back is gone", "alert"), row
    # It holds no Reopen: its Return forgets it, which ends what's offered, so the foot
    # says the line Return writes rather than an act it does.
    assert row["told"][:1] == ["\u21b5 :forget"], row
    shell.normal()
    shell.send_key("ret")
    shell.launcher_until(
        lambda shown: (shown["command"] or {}).get("line") == "forget" and not shown["linedFresh"]
    )
    # The line run asks nothing first: one whose folder is gone can't be reopened anyway,
    # so the daemon serves its Forget It as costing nothing, as today's row of it does.
    shell.send_key("ret")
    # The daemon forgets it and says its row gone, which stands dimmed where it left
    # until the place is left, so the rows under the cursor don't move.
    given = "row:lens/standing/ended:reopen:01b3-given"
    shell.launcher_until(lambda shown: gone_from(shown, given))
    shell.close_launcher()
    # Forgotten, it's no longer offered, and the harness's record is as it wrote it.
    into_ended(shell)
    shell.launcher_until(lambda shown: "Given Back" not in shown["rows"])
    assert "Harbour" in shell.showing()["rows"], shell.showing()
    kept = [one["id"] for one in json.loads(RESTORE.read_text())["sessions"]]
    assert kept == ["01b2-harbour", "01b3-given"], kept


def test_the_sessions_to_reopen_are_a_thing_to_do_in_for_you_not_a_row_of_nows(
    shell: Shell,
) -> None:
    """Sessions to Reopen waits on Joel in For You, Agents' own row, and Now has none of it."""
    shell.as_account(shell.ipc("collection", "on"))
    shell.launcher_ready()
    shell.launcher_until(lambda shown: shown["held"] == ["now"] and "For You" in shown["rows"])
    assert "Sessions to Reopen" not in shell.showing()["rows"], shell.showing()
    shell.close_launcher()
    in_needs(shell)
    shell.launcher_until(lambda shown: "Sessions to Reopen" in shown["rows"])
    # The same row as in Agents: Return steps in to Reopen Them All.
    shell.down_to("Sessions to Reopen")
    shell.step_in()
    shell.launcher_until(lambda shown: shown["rows"][:1] == ["Reopen Them All"])


def test_agents_says_how_its_cells_stand_together_at_home_and_found_by_name(
    shell: Shell,
) -> None:
    """Home's Agents row and the row "agents" finds say "1 of 3 moving \u00b7 $214 today".

    At home, as everywhere a place's row stands, nothing is said after its name, and how its
    cells stand together is said at its right, in the words the agents daemon serves for home:
    how many are moving, then what every session together spent today, as spend-watch sums it.
    """
    together = "1 of 3 moving \u00b7 $214 today"
    shell.close_launcher()
    shell.as_account(shell.ipc("toggle"))
    shell.launcher_ready()
    shell.launcher_until(
        lambda shown: any(
            thing["is"] == "collection:agents" and thing["reads"] == f"Agents \u00b7 {together}"
            for thing in shown["things"]
        )
    )
    # Found by its name it says the same at its right, and Return still opens it.
    shell.type_in("agents", selecting="Agents")
    row = shell.showing()["selected"]
    assert (row["name"], row["side"]) == ("Agents", together), row
    shell.step_in()
    shell.launcher_until(lambda shown: shown["held"] == ["agents"])


def agents_at_home(shell: Shell) -> str:
    """Give what home's Agents row says, the launcher opened at home."""
    shown = shell.showing()
    reads = [thing["reads"] for thing in shown["things"] if thing["is"] == "collection:agents"]
    return reads[0] if reads else ""


def test_an_answered_talk_is_counted_at_home_until_a_key_of_joels_reads_it(
    shell: Shell,
) -> None:
    """A session that answered Joel's talk is counted at home, calmly, until his key reads it.

    Its drawer leads with what he asked and what came back (Joel, 2026-11-11: "how do i know
    when a sessions answers a talk?"), and kept on its row however long it marks nothing: the
    selection resting on a row is no act of his (Joel, 2026-12-18: "some just hovering over
    them marks them as read"). His Talk on its page shows the answer under the field, which
    reads it, as the daemon says in the talk's own file, so the count goes.
    """
    asked, answer = "is the harbour light lit?", "Yes, since nine, and the fog has lifted."
    replies = STEER / "LISTEN" / "replies"
    replies.mkdir(parents=True, exist_ok=True)
    talk = replies / "talk-1794414593809.jsonl"
    lines = [
        {"stage": "delivered", "at": "2026-11-11T21:00:00.000Z", "session": "s-listen",
         "from": "joel", "text": asked},
        {"stage": "replied", "at": "2026-11-11T21:01:00.000Z", "text": answer},
    ]  # fmt: skip
    unread = "".join(json.dumps(line) + "\n" for line in lines)
    talk.write_text(unread)
    try:
        shell.close_launcher()
        shell.as_account(shell.ipc("toggle"))
        shell.launcher_ready()
        shell.launcher_until(lambda _: " \u00b7 1 answer \u00b7 " in agents_at_home(shell))
        shell.close_launcher()
        # The answer says when it came after it, a moment as every place's row words one.
        answered = f"{answer} \u00b7 11 Nov 21:01"

        def answering(shown: Json) -> bool:
            drawer = cast("Json", shown["drawer"] or {})
            facts = cast("list[str]", drawer.get("facts", []))
            values = cast("list[str]", drawer.get("values", []))
            return facts[:2] == ["You Asked", "Its Answer"] and values[:2] == [asked, answered]

        found(shell, "listening quest", "Listening Quest")
        shell.launcher_until(answering)
        # Kept under the selection past the stay that once read it, it's unread still.
        time.sleep(PAST_A_STAY)
        assert '"stage":"read"' not in talk.read_text(), (
            "an answer was marked read with no key of his, by its drawer kept on its row: "
            f"{talk.read_text()}"
        )
        assert shell.showing()["drawer"]["values"][:2] == [asked, answered], shell.showing()
        shell.close_launcher()
        # His Talk on its page shows it under the field, and that reads it.
        talk_opened(shell)
        deadline = time.monotonic() + 60
        while '"stage":"read"' not in talk.read_text():
            assert time.monotonic() < deadline, talk.read_text()
            time.sleep(0.1)
        shell.close_launcher()
        shell.as_account(shell.ipc("toggle"))
        shell.launcher_ready()
        shell.launcher_until(lambda _: "answer" not in agents_at_home(shell))
    finally:
        talk.unlink()


def test_no_words_however_long_leave_their_room_or_lie_on_anothers(shell: Shell) -> None:
    """Words of any length stay inside their room and the card, and off each other's ink.

    A talk Joel sent with what he was looking at attached ran its lines down over the rows,
    and its words leftward over the row's name and out of the card (Joel at 19:00 on
    2026-11-15: "somehting like this should never be possible"). So each step from the
    cell found down to its Talk, with the path, the rows, their sides, the drawer and the
    talks under the field filled with long words and a word too long for any line, asks the
    launcher which words broke out (Contained.js), and none may. Where words are drawn needs
    no system service, so it's proven here rather than in a VM (docs/testing.md, The
    Pyramid).
    """
    unbroken = "whydidthewindowjumpwheneverynameranon" * 4
    asked = (
        "why did the launcher let a talk run past its card when i asked it about our agentic "
        f"harness and the {unbroken} around this?\n\nAttached:\n- window: kitty \u00b7 ssh"
    )
    answer = f"A step drew whole: {unbroken}, and the side beside it drew whole too."
    replies = STEER / "LISTEN" / "replies"
    replies.mkdir(parents=True, exist_ok=True)
    talk = replies / "talk-1794786327974.jsonl"
    lines = [
        {"stage": "delivered", "at": "2026-11-15T19:00:00.000Z", "session": "s-listen",
         "from": "joel", "text": asked},
        {"stage": "replied", "at": "2026-11-15T19:01:00.000Z", "text": answer},
    ]  # fmt: skip
    talk.write_text("".join(json.dumps(line) + "\n" for line in lines))

    def none_broke_out(where: str) -> None:
        broke, drawn = broke_out_once_laid(shell, where)
        if broke:
            said = {fault["said"] for fault in broke} | {fault.get("with") for fault in broke}
            who = [each for surface in drawn for each in surface if each["said"] in said]
            assert broke == [], f"{where}: {broke}\ndrawn by: {who}"

    try:
        found(shell, "listening quest", "Listening Quest")
        shell.launcher_until(lambda shown: bool(shown["drawer"]))
        none_broke_out("the cell found, its drawer out")
        shell.step_in("ctrl-bracketright")
        shell.launcher_until(lambda shown: shown["held"] == ["agents", "Cells", "Listening Quest"])
        none_broke_out("its page")
        shell.down_to("Talk")
        none_broke_out("its page, Talk selected")
        shell.send_key("ret")
        shell.launcher_until(lambda shown: shown["asking"])
        none_broke_out("its Talk, what was said under the field")
    finally:
        talk.unlink()


# How long the words on the card and its drawer must hold still before a case asks which broke
# out, and how long they have to come to rest and be drawn.
LAID_STILL = 0.5
LAID_WITHIN = 10.0


def broke_out_once_laid(shell: Shell, where: str) -> tuple[list[Json], list[list[Json]]]:
    """Give the words that broke out once the card and its drawer are laid, and every word.

    Qt lays a row or a column out again only before its next frame, and a loaded builder can be
    slow to draw one, so words read between a change and that frame stand where they were:
    the drawer's '1 more' over its dot, a name over the words below it. So the words must hold
    still for LAID_STILL, then through two frames asked for, and read the same after the
    launcher says which broke out as before it. What broke out only at the first read is
    logged, so an overlap that really draws for a moment leaves a trace.
    """
    deadline = time.monotonic() + LAID_WITHIN
    first = json.loads(shell.as_account(shell.ipc("contained")))
    drawn, moved = shell.as_account(shell.ipc("drawnTexts")), time.monotonic()
    while True:
        assert time.monotonic() < deadline, f"{where}: the words never held still: {drawn}"
        time.sleep(launcher_on_niri.POLL)
        now = shell.as_account(shell.ipc("drawnTexts"))
        if now != drawn:
            drawn, moved = now, time.monotonic()
            continue
        if time.monotonic() - moved < LAID_STILL:
            continue
        framed(shell, deadline, where)
        broke = json.loads(shell.as_account(shell.ipc("contained")))
        now = shell.as_account(shell.ipc("drawnTexts"))
        if now == drawn:
            if first and not broke:
                logging.getLogger(__name__).warning(
                    "%s: broke out before it was laid: %s", where, first
                )
            return broke, json.loads(drawn)
        drawn, moved = now, time.monotonic()


def framed(shell: Shell, deadline: float, where: str) -> None:
    """Ask the launcher for a frame twice, each once the last is drawn.

    The first may have been under way before it was asked for, as the launcher's priming says,
    so only the second is sure to lay out what changed before the ask.
    """
    for _ in range(2):
        asked = int(shell.as_account(shell.ipc("drawAFrame")))
        while shell.frames() <= asked:
            assert time.monotonic() < deadline, f"{where}: no frame drawn when asked for"
            time.sleep(launcher_on_niri.POLL)


# Networks as the agents daemon lists them: each shape of network under its heading, those
# with nothing moving folded under one row that says how many rest there.
NETWORKS = ["Repositories", "At Rest", "Groups", "At Rest", "Orchestrations", "At Rest"]
HEADINGS = {"Repositories", "Groups", "Orchestrations"}
# How many steps hold a network's page: Agents, Networks, then the page.
NETWORK_PAGE_DEEP = 3
# The shapes, in the order their headings stand.
SHAPES = ("repository", "group", "orchestration")


def at_rest(shape: str) -> str:
    """Give the key of the row folding a shape's networks at rest."""
    return f"row:networks:rest:{shape}"


def on_key(key: str) -> Callable[[Json], bool]:
    """Give whether the launcher's selection is the row with this key."""
    return lambda shown: (shown["selected"] or {}).get("is") == key


def into_networks(shell: Shell) -> None:
    """Open Agents and step into Networks, resting on its first row, never a heading."""
    opened(shell)
    shell.down_to("Networks")
    shell.step_in()
    shell.launcher_until(
        lambda shown: (
            shown["held"] == ["agents", "Networks"]
            and shown["rows"] == NETWORKS
            and on_key(at_rest("repository"))(shown)
        )
    )


def into_rest(shell: Shell, shape: str, first: str) -> None:
    """Step from Agents into the networks of a shape at rest, once `first` leads them."""
    into_networks(shell)
    shell.normal()
    # One j a shape, each waited for, so none is pressed on a row the last hasn't reached.
    for passed in SHAPES[1 : SHAPES.index(shape) + 1]:
        shell.send_chars("j")
        shell.launcher_until(on_key(at_rest(passed)))
    shell.step_in()
    shell.launcher_until(
        lambda shown: (
            shown["held"] == ["agents", "Networks", "At Rest"] and shown["rows"][:1] == [first]
        )
    )


def test_a_closed_orchestrator_stands_dimmed_among_the_orchestrations_at_rest(
    shell: Shell,
) -> None:
    """The closed stand after every live orchestration at rest, dimmed, the last live first.

    Return on one reopens it (VKCF3Z, 3a742b67: "Closed is one row at the end"): they are
    networks nothing moves in, so Orchestrations' At Rest holds them. A step into one shows
    its act and then what he said to it, each talk read whole in its drawer as one picked
    under Talk's field is, so nothing he said to one closed waits on reopening it (B3QV1X,
    3eb1d1e1).
    """
    asked, answer = "is the lamp trimmed?", "Trimmed at dusk, and the oil is topped up."
    replies = STEER / "LAMPLT" / "replies"
    replies.mkdir(parents=True, exist_ok=True)
    talk = replies / "talk-1794414593809.jsonl"
    lines = [
        {"stage": "delivered", "at": "2026-11-11T21:00:00.000Z", "session": "s-lamplt",
         "from": "joel", "text": asked},
        {"stage": "replied", "at": "2026-11-11T21:01:00.000Z", "text": answer},
        {"stage": "read", "at": "2026-11-11T21:02:00.000Z"},
    ]  # fmt: skip
    talk.write_text("".join(json.dumps(line) + "\n" for line in lines))
    # Lamplight's orchestration spent today; Beacon's spent nothing.
    family = {"all": "$14.20", "own": "$3.10", "under": "$11.10"}
    SPEND.write_text(json.dumps({**SPENT, "families": {"QEST-20261107-LAMPLT": family}}))
    into_rest(shell, "orchestration", "BOSSES")
    assert shell.showing()["rows"] == ["BOSSES", "Lamplight", "Beacon"], shell.showing()
    shell.down_to("Lamplight")
    shell.launcher_until(lambda shown: shown["selected"]["side"] == "closed \u00b7 $14.20 in all")
    row = shell.showing()["selected"]
    assert (row["hue"], row["note"], row["verb"]) == ("muted", "Keep the lamp lit", "reopen"), row
    # Its note follows its name, and its right is left to how it stands (VKCF3Z, 2026-11-09).
    shell.launcher_until(
        lambda shown: (shown["noted"], shown["stands"]) == ("Keep the lamp lit", "")
    )
    assert row["told"][:1] == ["\u21b5 reopen"], row
    shell.down_to("Beacon")
    beacon = shell.showing()["selected"]
    assert (beacon["side"], beacon["told"][:1]) == ("closed", ["\u21b5 reopen"]), beacon
    try:
        shell.down_to("Lamplight")
        shell.step_in("ctrl-bracketright")
        shell.launcher_until(lambda shown: shown["rows"] == ["Reopen", asked])
        shell.down_to(asked)
        shell.launcher_until(
            lambda shown: (
                (shown["drawer"] or {}).get("shown")
                and shown["drawer"]["facts"] == ["You Said", "How It Went"]
            )
        )
        read = shell.showing()["drawer"]
        assert [asked, answer] == [value for value in read["values"] if value], read
    finally:
        talk.unlink(missing_ok=True)


def test_a_closed_orchestrator_is_found_by_its_name_in_agents_and_at_home(shell: Shell) -> None:
    """A closed orchestrator is found by its name where a cell is, its Return reopening it.

    No cell holds one closed, so with the tree of sessions gone only Orchestrations' At Rest
    listed it, three steps in, where today's rows found it by its name from home (nothing he
    could read before is lost, B3QV1X's rule). Cells' search finds it as the row Networks
    rests, and a step into it there shows its act as a step into it at rest does.
    """
    row = found(shell, "lamplight", "Lamplight")
    assert (row["hue"], row["verb"], row["told"][:1]) == ("muted", "reopen", ["\u21b5 reopen"]), row
    assert row["side"].startswith("closed"), row
    shell.step_in("ctrl-bracketright")
    shell.launcher_until(lambda shown: shown["rows"][:1] == ["Reopen"])
    shell.close_launcher()
    shell.as_account(shell.ipc("toggle"))
    shell.launcher_ready()
    shell.type_in("lamplight", selecting="Lamplight")
    shell.launcher_until(lambda shown: shown["selected"]["verb"] == "reopen")
    assert shell.showing()["selected"]["side"].startswith("closed"), shell.showing()["selected"]
    shell.close_launcher()


def started_on(shell: Shell, quest: str, since: int) -> None:
    """Wait for the shell to say it started a session on a quest, as it asks for its window.

    The sandbox runs no sessions' kitty, so no window comes: what the shell asked for is
    what its own report says (Sessions.qml's startWindow).
    """
    shell.reported(f"started a session on {quest}", lambda rest: rest == "", since)


def pressed_in_normal(shell: Shell) -> None:
    """Press Return on the selected row from normal, where Return does a row's act.

    Return from the find only lands on a row whose act changes how things stand, leaving
    the act to normal's Return (Launcher.qml's lands), so an act is pressed from normal
    whichever its command is.
    """
    shell.normal()
    shell.send_key("ret")


def found_reading(shell: Shell, typed: str, name: str, verb: str) -> Json:
    """Find a row by typing, again until its Return reads `verb`, and give the row.

    For a row the daemon comes to serve another way once the node has read what a case
    laid, which a search already answered doesn't ask again.
    """
    deadline = time.monotonic() + 30
    while True:
        row = found(shell, typed, name)
        if row["verb"] == verb:
            return row
        assert time.monotonic() < deadline, f"Return on {name} never came to read {verb}: {row}"
        shell.close_launcher()
        time.sleep(0.5)


def test_reopen_pressed_on_a_closed_orchestrator_starts_one_session_on_its_quest(
    shell: Shell,
) -> None:
    """Reopen, pressed on a closed orchestrator found by typing, starts its quest's session once.

    Closed's Reopen was pressed in no case on niri: each read the row and its act and went no
    further (the seam's Where Today's Acts Go). His Return asks for a session on its quest,
    its record naming no session file to resume here, and the row reads as going to it from
    then until that session is up, so a second Return while its pi loads starts no second
    (Agents.qml's reopenNow). The session heard by its address ends the wait.
    """
    quest = "QEST-20261107-BEACON"
    row = found(shell, "beacon", "Beacon")
    assert row["verb"] == "reopen", f"Return on a closed orchestrator isn't Reopen: {row}"
    since = shell.mark()
    pressed_in_normal(shell)
    try:
        shell.reported("becoming ", lambda rest: "BEACON" in rest, since)
        started_on(shell, quest, since)
        shell.launcher_left_closed()
        again = found_reading(shell, "beacon", "Beacon", "go to")
        assert again["told"][:1] == ["\u21b5 go to"], again
        pressed = shell.mark()
        pressed_in_normal(shell)
        lay("BEACON", "Light the beacon", {"state": "listening"})
        shell.reported("became ", lambda rest: "BEACON" in rest, since)
        twice = [said for said in shell.said_since(pressed)[0] if said.startswith("started a ")]
        assert not twice, f"a second Return while it loaded started a second session: {twice}"
    finally:
        (PRESENCE / "beacon.json").unlink(missing_ok=True)
        shell.launcher_left_closed()
        left_the_node("s-beacon")


def test_start_afresh_pressed_on_a_closed_orchestrator_whose_folder_is_gone_starts_its_quest(
    shell: Shell,
) -> None:
    """Start Afresh, pressed on a closed orchestrator whose folder is gone, starts its quest.

    One whose session ran in a folder gone since can't be reopened where it left off, so its
    Return starts a new session on its quest where the quest says one starts, and says so
    before it's pressed (VKCF3Z, 2026-11-07). The quest's record is laid again naming a
    folder that was never there, as the harness writes it, and put back as it was.
    """
    listed = WORKFLOW / "quests.json"
    before = listed.read_text()
    quests = json.loads(before)
    for quest in quests["quests"]:
        if quest["address"] == "LAMPLT":
            quest["resume"]["cwd"] = str(Path.home() / "lamp-room")
    laid = listed.with_suffix(".tmp")
    laid.write_text(json.dumps(quests))
    laid.rename(listed)
    try:
        row = found_reading(shell, "lamplight", "Lamplight", "start afresh")
        assert row["told"][:1] == ["\u21b5 start afresh"], row
        # Its row says first which folder is gone and where the new session starts, ahead
        # of closed and what it spent, so he reads why Return starts afresh before pressing.
        gone = "~/lamp-room is gone \u00b7 starts in ~/harbour"
        assert row["side"].startswith(gone), f"the row never said its folder gone: {row}"
        since = shell.mark()
        pressed_in_normal(shell)
        started_on(shell, "QEST-20261107-LAMPLT", since)
    finally:
        laid.write_text(before)
        laid.rename(listed)
        shell.launcher_left_closed()
    found_reading(shell, "lamplight", "Lamplight", "reopen")
    shell.close_launcher()


def presented_after(shell: Shell, key: str) -> int:
    """Press a key and give how long it took to the frame niri presented with it, in ms."""
    before = len(json.loads(shell.as_account(shell.ipc("keysPresented"))))
    shell.send_key(key)
    deadline = time.monotonic() + launcher_on_niri.WAITING.total_seconds()
    presented: list[Json] = []
    while len(presented) <= before:
        assert time.monotonic() < deadline, f"{key} was never presented: {presented}"
        presented = json.loads(shell.as_account(shell.ipc("keysPresented")))
        time.sleep(launcher_on_niri.POLL)
    return round(cast("float", presented[before]["at"]) - cast("float", presented[before]["from"]))


@pytest.mark.usefixtures("at_shots_scale")
def test_networks_lists_each_shape_under_its_heading_never_selected_those_at_rest_folded(
    shell: Shell, shoot: Callable[[str], None]
) -> None:
    """Networks lists each shape of network under its heading, those at rest behind one row.

    A heading is never selected: the selection lands on the first row, j and k step over
    headings, and the gutter numbers only the rows (VKCF3Z, e1eb0ebe; Y2YBTS, fc1b8044).

    Its rows come with the Return that steps in: the place a row steps to is watched while
    the selection rests on the row, where watched only once stepped into its rows came a
    round trip after the step's own frame, drawn as a second change for the key, 72 to 83
    ms from it on his laptop (his journal, 2026-12-15).
    """
    # A shell that has held no row of Networks: one kept from a step before is watched ahead
    # by no rest, and this case would then prove nothing of the watch ahead.
    shell.restart()
    opened(shell)
    rested = shell.mark()
    shell.down_to("Networks")
    # Networks is watched ahead once the selection has rested on its row, and the shell
    # reports its answer held: waited on, where a guess at how long the rest and the
    # answer take went red on a loaded builder.
    deadline = time.monotonic() + 10
    while not any(
        "networks of agents is held ahead of a step" in said for said in shell.said_since(rested)[0]
    ):
        assert time.monotonic() < deadline, (
            "Networks, rested on, was never reported held ahead of its step"
        )
        time.sleep(0.05)
    since = shell.mark()
    took = presented_after(shell, "ret")
    logging.getLogger(__name__).info("LAB the step into Networks was presented %s ms on", took)
    shell.launcher_until(lambda shown: shown["rows"] == NETWORKS)
    shell.launcher_until(on_key(at_rest("repository")))
    # Room for a change told after the step to be drawn and reported, were there one.
    time.sleep(PAST_A_ROUND_TRIP)
    reports, _ = shell.said_since(since)
    # The shell names the place as its provider does, in lower case. Watched only once
    # stepped into, the step says "act moved in agents: the rows it holds as it stepped"
    # here, and with its rows held as it steps it says no act moved at all.
    late = [said for said in reports if said.startswith("act moved in agents")]
    assert not late, f"Networks' rows came as a change after the step, not with it: {late}"
    # The step says where its rows stood as it was taken: held ahead of it.
    steps = [said for said in reports if "a step into networks of agents" in said]
    assert steps, f"the step into Networks said no line of where its rows stood: {reports}"
    assert steps[0].endswith("its rows were held ahead"), (
        f"the step into Networks didn't say its rows were held ahead of it: {steps}"
    )
    shoot("agents-networks")
    # The gutter numbers the rows in view and no heading, one to the last: all of them while
    # they fit, as at 1, and fewer on a screen at 2, where the card holds three rows' room.
    shown = shell.showing()
    numbered = [number for number in shown["gutter"]["numbers"] if number != ""]
    rows = [row for row in shown["rows"] if row not in HEADINGS]
    assert numbered == [str(at) for at in range(1, len(numbered) + 1)], shown["gutter"]
    whole = shown["inView"]["bottom"] >= len(shown["rows"]) - 1
    assert len(numbered) == len(rows) if whole else len(numbered) < len(rows), shown
    shell.normal()
    shell.send_chars("j")
    shell.launcher_until(on_key(at_rest("group")))
    shoot("agents-networks-stepped")
    shell.send_chars("k")
    shell.launcher_until(on_key(at_rest("repository")))
    # G lands on the last row, the list scrolled so its heading shows above it.
    shell.send_chars("G")
    shell.launcher_until(on_key(at_rest("orchestration")))
    shoot("agents-networks-scrolled")
    shell.send_chars("gg")
    shell.launcher_until(on_key(at_rest("repository")))
    assert shell.showing()["selected"]["side"] == "1 network \u00b7 2 cells", shell.showing()
    # Return on the fold lists the networks at rest, and on one of them opens its page: how
    # it stands by each part, then what names it.
    shell.step_in()
    shell.launcher_until(lambda shown: shown["rows"] == ["core.nix"])
    shell.step_in()
    shell.launcher_until(
        lambda shown: (
            shown["held"] == ["agents", "Networks", "At Rest", "core.nix"]
            and shown["rows"] == NETWORK_PAGE
        )
    )
    # Its Cells lists each cell of it that stands some way, those at rest behind their fold.
    shell.step_in()
    shell.launcher_until(lambda shown: shown["rows"] == ["Paused Quest", "At Rest"])
    shell.down_to("At Rest")
    shell.step_in()
    shell.launcher_until(lambda shown: "Listening Quest" in shown["rows"])
    shell.close_launcher()


# A network's drawer's glance, the parts its page opens with, and that page's rows whole.
NETWORK_GLANCE = ["Cells", "Networks", "Machines", "AI Spend", "Footprint", "Health", "Landed"]
NETWORK_PAGE = [*NETWORK_GLANCE, "Name", "Shape", "Last Changed", "Map"]


def test_a_networks_drawer_glances_in_its_order_and_its_page_copies_its_short_name(
    shell: Shell,
) -> None:
    """A network's drawer says how it stands by each part, and its page copies its short name.

    It's served in ready-rows' own drawer shape, so it's drawn as any ready-rows drawer is,
    titled by its row's name and saying what shape of network it is (VKCF3Z, e1eb0ebe).
    """
    into_rest(shell, "group", "harbour")
    shell.launcher_until(
        lambda shown: (
            shown["selected"]["name"] == "harbour"
            and bool((shown["drawer"] or {}).get("shown"))
            and shown["drawer"]["title"] == "harbour"
        )
    )
    drawer = shell.showing()["drawer"]
    assert drawer["eyebrow"] == "group", drawer
    assert drawer["facts"] == NETWORK_GLANCE, drawer
    shell.step_in()
    shell.launcher_until(lambda shown: shown["rows"] == NETWORK_PAGE)
    shell.down_to("Name")
    row = shell.showing()["selected"]
    assert (row["side"], row["verb"]) == ("harbour", "copy"), row
    since = shell.mark()
    shell.send_chars("yy")
    shell.reported("yanked 1", lambda rest: rest == "", since)
    assert shell.copied() == "harbour"
    shell.close_launcher()


# How near niri's scale must come to the one asked for, as niri rounds a fractional scale to the
# nearest it can draw at.
SCALE_NEAR = 0.01


def scaled(shell: Shell, scales: Mapping[str, float | str]) -> None:
    """Set each output named to its scale, and wait until the shell has heard its new height.

    niri answers once it has taken a scale, before the shell hears the screen's new size, and
    the launcher keeps the height it opened at until it closes (Launcher.qml's tall). Opened in
    between, Networks stood as tall as the screen at 1 on the screen at 2: on 19 and 20
    November it rested on all three rows whole, its card 493.5 tall and its top 53 above a
    screen 388 high (the net, at d1061758 and ed3c8438). The height is read once niri says the
    focused output is at its new scale, so it's never the old one read before niri took it.
    """
    for name, scale in scales.items():
        shell.as_account(f"niri msg output {name} scale {scale}")
    deadline = time.monotonic() + launcher_on_niri.WAITING.total_seconds()
    while True:
        focused = json.loads(shell.as_account("niri msg --json focused-output"))
        wanted = scales.get(focused["name"])
        if wanted is None or abs(float(focused["logical"]["scale"]) - float(wanted)) < SCALE_NEAR:
            break
        assert time.monotonic() < deadline, f"niri never took the scale {wanted}: {focused}"
        time.sleep(launcher_on_niri.POLL)
    height = focused["logical"]["height"]
    try:
        # Within a pixel, as Qt and niri may round a fractional scale's height apart.
        shell.launcher_until(lambda shown: abs(shown["card"]["screen"] - height) <= 1)
    except (AssertionError, launcher_on_niri.ShowingError) as missed:
        failed = f"the shell never heard the screen {height} high at {dict(scales)}"
        raise type(missed)(failed) from missed


@pytest.fixture
def at_twice(shell: Shell) -> Iterator[None]:
    """Hold niri's screen at twice its size, where the card holds three rows' room."""
    outputs = json.loads(shell.as_account("niri msg --json outputs"))
    # Put back however setting it ends, so a wait that times out leaves no case after it at 2.
    try:
        scaled(shell, dict.fromkeys(outputs, 2))
        yield
    finally:
        scaled(shell, {name: output["logical"]["scale"] for name, output in outputs.items()})


# The rows Networks rests on as it's stepped into, each numbered and neither cut.
TOP_ROWS = (at_rest("repository"), at_rest("group"))


@pytest.mark.usefixtures("at_twice")
def test_networks_never_rests_with_a_row_or_a_heading_cut(shell: Shell) -> None:
    """Where Networks' rows overflow the card, each step leaves no row or heading cut.

    A view rests on a row's top and draws only what's wholly in it, a heading only with its
    first row (VKCF3Z, c09d8222), and the gutter numbers only the rows it draws. A row is whole
    when what it draws fits: its ground selected, its words otherwise (VKCF3Z, 889f9a7d), so
    the second, whose words fit above the foot though its ground wouldn't, is drawn at the
    top.
    """
    into_networks(shell)
    shell.normal()
    # Read once it rests on its two rows, so a frame caught as the step in lays them out isn't
    # what's asserted. The three it rested on in the net's failures were a card kept from the
    # screen at 1, which at_twice now waits out (scaled).
    shell.launcher_until(
        lambda shown: (
            shown["restsOnARow"]
            and shown["drawnRows"] == len(shown["gutter"]["numbers"]) == len(TOP_ROWS)
        )
    )
    top = shell.showing()
    # The first two, each numbered, neither cut.
    assert top["drawnRows"] == len(top["gutter"]["numbers"]) == len(TOP_ROWS), top
    assert top["cut"] == [], top
    last = at_rest("orchestration")
    steps = [("j", TOP_ROWS[1]), ("j", last), ("k", TOP_ROWS[1]), ("k", TOP_ROWS[0])]
    for key, row in [*steps, ("G", last), ("gg", TOP_ROWS[0])]:

        def rested(shown: Json, row: str = row) -> bool:
            return bool(
                shown["selected"]["is"] == row
                and shown["cut"] == []
                and shown["restsOnARow"]
                and len(shown["gutter"]["numbers"]) == shown["drawnRows"]
            )

        shell.send_chars(key)
        shell.launcher_until(rested)
        assert rested(shell.showing()), shell.showing()
    shell.close_launcher()


def test_talk_to_a_network_opens_agents_saying_once_it_has_no_one_lead(shell: Shell) -> None:
    """TalkTo and a network's name opens Agents, its foot saying it didn't talk, and why.

    A network has no one lead to say anything to (VKCF3Z, e1eb0ebe), so nothing asks for words.
    The shell holds no list of every network, so the link is told only that Agents was asked
    whether one is called so (the seam's A Network by Its Name), and Agents opens once the
    daemon says there is.
    """
    did = followed(shell, "talkTo", "repo.core-nix")
    assert did == {
        "done": False,
        "said": "asked Agents whether a network is called repo.core-nix",
    }, did
    shell.launcher_until(
        lambda shown: (
            shown["open"]
            and shown["held"] == ["agents"]
            # The foot keeps each phrase whole with no-break spaces.
            and "a network has no one lead" in " ".join(shown["saying"]).replace("\xa0", " ")
        )
    )
    assert not shell.showing()["asking"], shell.showing()
    shell.close_launcher()


def test_network_opens_networks_for_one_the_realm_has_and_nothing_for_one_it_hasnt(
    shell: Shell,
) -> None:
    """Network and a network's name opens its page under Networks, and Networks for a name none has.

    A mycelium: link to a network on the realm's map asks it (XUBK2E, 2026-11-15 [2b5c927a]).
    The shell holds no list of every network, so it asks the daemon whether one is called so
    (the seam's A Network by Its Name) and the link is told only that it asked; the walk
    comes a round trip on, to the network's page under Networks, whether Networks lists it
    or keeps it at rest behind its shape's fold, and - climbs out to Networks, onto the row
    it came by, which stands there while Networks is held. Only the first word names one.
    A name no network has opens Networks with the foot saying it lists none so called, in
    Networks' own words, never the name, which a page chose, so the click never goes
    nowhere unsaid (B3QV1X, 2026-12-14 [f1a88955]).
    """
    for said, name in (("repo.core-nix", "repo.core-nix"), ("harbour go", "harbour")):
        did = followed(shell, "network", said, quiet=False)
        assert did == {
            "done": False,
            "said": f"asked Agents whether a network is called {name}",
        }, did
        shell.launcher_until(
            lambda shown: bool(
                shown["open"]
                and len(shown["held"]) == NETWORK_PAGE_DEEP
                and shown["held"][:2] == ["agents", "Networks"]
                and shown["rows"]
            )
        )
        # What a link opened drops every key for a moment, which starts as it opens.
        time.sleep(LINK_QUIET)
        shell.normal()
        shell.send_chars("-")

        def climbed(shown: Json, name: str = name) -> bool:
            """Say whether Networks is held on the row the link came by, its own rows after."""
            selected = shown["selected"] or {}
            others = [row for row in shown["rows"] if row != selected.get("name")]
            return bool(
                shown["held"] == ["agents", "Networks"]
                and selected.get("is") == f"network:{name}"
                and others == NETWORKS
            )

        shell.launcher_until(climbed)
        shell.close_launcher()
    since = shell.mark()
    did = followed(shell, "network", "repo.gone", quiet=False)
    assert did == {
        "done": False,
        "said": "asked Agents whether a network is called repo.gone",
    }, did
    # The answer is the daemon's, a round trip on, and the shell's line says it came.
    shell.launcher_until(
        lambda shown: (
            "Agents knows no network called" in launcher_on_niri.logged_since(shell, since)
            and shown["open"]
            and shown["held"] == ["agents", "Networks"]
            # The foot keeps each phrase whole with no-break spaces.
            and "no node of yours says a network by that name"
            in " ".join(shown["saying"]).replace("\xa0", " ")
            and "repo.gone" not in " ".join(shown["saying"])
        )
    )
    shell.close_launcher()


def at_place(held: list[str]) -> Callable[[Json], bool]:
    """Give whether the launcher is open on the place these steps hold."""
    return lambda shown: bool(shown["open"] and shown["held"] == held)


def test_place_opens_the_place_of_agents_a_link_names_and_nothing_for_none(
    shell: Shell,
) -> None:
    """Place and what a link says after its scheme opens that place of Agents, stepped into.

    A page points at where a thing is read whole: Agents itself, Health or Footprint, the
    node's own cost under Footprint, and a cell's page, which Talk's link to the cell never
    opened (the seam's What the Shell Does; mycelium-link's own cases hold what a link may
    say). A place nothing here has is said as one the launcher hasn't, and opens nothing.
    """
    for said, held in (
        ("/", ["agents"]),
        ("health", ["agents", "Health"]),
        ("footprint", ["agents", "Footprint"]),
        ("footprint/node", ["agents", "Footprint", "The Node Itself"]),
        ("cell/LISTEN/page", ["agents", "Cells", "Listening Quest"]),
    ):
        did = followed(shell, "place", said)
        assert did["done"], did
        shell.launcher_until(at_place(held))
        shell.close_launcher()
    for said in ("cell/GONE01/page", "spend", "cell/LISTEN", "footprint/disk"):
        did = followed(shell, "place", said, quiet=False)
        assert did == {"error": f"the launcher has nothing called {said}"}, did
        assert not shell.showing()["open"], shell.showing()


def test_machine_opens_on_its_row_in_machines_selected_and_on_nothing_none_has(
    shell: Shell,
) -> None:
    """Machine and a machine's name opens Machines, that machine's row selected.

    The system page's Open in the Launcher asks it (BMDYSH and XUBK2E, 2026-11-17), since a
    page can't act. Only the first word names one; a name no node lists opens Machines, its
    foot saying Machines doesn't list it, and why. Here one node lists only this machine,
    which Machines lists first, so the case proves the call reaches Machines, not which row it
    lands on: modules/quickshell/tests/machines.qml holds which row a link names, over several
    realms' machines, by the one key Machines gives its rows.
    """
    name = here()

    def on(wanted: str) -> Callable[[Json], bool]:
        return lambda shown: (
            shown["open"]
            and shown["held"] == ["machines"]
            and (shown["selected"] or {}).get("name") == wanted
        )

    for said in (name, f"{name} update"):
        did = followed(shell, "machine", said)
        assert did == {"done": True, "said": f"opening Machines \u203a {name}"}, did
        shell.launcher_until(on(name))
        shell.close_launcher()
    # The foot says the miss in Machines' own words, never the name, which a page chose.
    did = followed(shell, "machine", "skiff.gone")
    assert did == {
        "done": False,
        "said": "the link named a machine Machines doesn't list: no node of yours has said it"
        " holds it, or none has answered since the desktop last started",
    }, did
    shell.launcher_until(
        lambda shown: (
            shown["open"]
            and shown["held"] == ["machines"]
            # The foot keeps each phrase whole with no-break spaces.
            and "none has answered since the desktop last started"
            in " ".join(shown["saying"]).replace("\xa0", " ")
            and "skiff" not in " ".join(shown["saying"])
        )
    )
    shell.close_launcher()


def test_machines_cells_is_a_door_to_this_machines_page_in_agents(shell: Shell) -> None:
    """Machine holds Cells, a door to this machine's page in Agents that loses no place.

    The agents' places weren't reached from where he works in the launcher (Joel, 2026-12-14:
    "not well enough integrated with what i am doing"), so Machine holds the cells on this
    machine as a row of its own, beside Machines, saying what its row in Agents' Machines
    says. The first time a shell is in Machine it joins last, once the agents daemon answers,
    as anything new in a list does; from then on it stands before Machines from the first
    frame, since the shell keeps that this machine holds cells and offers the row wherever
    the launcher is. It's found by its place alone: typed inside Machine "cells" finds it
    as any row there, and typed at home it doesn't, where the shell is asked what those
    letters find as `launcher find` asks, which is the top's own search and answers at
    once, and is asked what "machine" finds too, so a search that found nothing isn't
    read as one that left the row out. Return and Ctrl+] both go through to the page,
    under Machines, by the name the node calls this machine; Ctrl+O and Ctrl+T come back to
    Machine on the row that was pressed.

    Its side moves each second, this machine's busy share never resting, so the door is one
    row whose new side the shell hands the launcher to draw in place: its figures reach the
    card, not only the row held.
    """
    name = here()

    def drawn_as_held(shown: Json) -> bool:
        side = str((shown["selected"] or {}).get("side", ""))
        drawn = shell.as_account(shell.ipc("drawnTexts"))
        return "cell" in side and any(part in drawn for part in side.split(" \u00b7 "))

    def in_machine(shown: Json) -> bool:
        return bool(shown["path"][-1:] == ["Machine"] and "Cells" in shown["rows"])

    def placed(shown: Json) -> bool:
        rows = shown["rows"]
        return in_machine(shown) and rows[rows.index("Cells") + 1 :][:1] == ["Machines"]

    def back_on_cells(shown: Json) -> bool:
        return in_machine(shown) and (shown["selected"] or {}).get("name") == "Cells"

    def typed_finds(shown: Json) -> bool:
        return in_machine(shown) and "Machines" not in shown["rows"]

    shell.as_account(shell.ipc("toggle"))
    shell.launcher_ready()
    shell.send_chars("machine ")
    shell.launcher_until(in_machine)
    # Typed inside Machine it's found as any row there, Machines typed away beside it.
    shell.send_chars("cells")
    shell.launcher_until(typed_finds)
    shell.close_launcher()
    shell.launcher_until(lambda shown: not shown["open"])
    told = json.loads(shell.as_account(shell.ipc("found", "cells")))
    found = [(str(row.get("id", "")), row["name"]) for row in told["rows"]]
    assert not told.get("open"), f"the launcher was still open, so nothing was searched: {told}"
    assert not any(row_id.endswith("cells:here") or name == "Cells" for row_id, name in found), (
        f"home found Machine's Cells, a row of its place alone: {found}"
    )
    searched = json.loads(shell.as_account(shell.ipc("found", "machine")))
    assert searched["rows"], f"the shut launcher's search finds nothing at all: {searched}"
    shell.as_account(shell.ipc("toggle"))
    shell.launcher_ready()
    shell.send_chars("machine ")
    shell.launcher_until(placed)
    shell.normal()
    shell.down_to("Cells")
    # It stands unread from the opening's first frame, its figures a watch's answer later.
    shell.launcher_until(lambda shown: "cell" in (shown["selected"] or {}).get("side", ""))
    shell.launcher_until(drawn_as_held)
    shell.send_key("ret")
    shell.launcher_until(lambda shown: shown["held"] == ["agents", "Machines", name])
    shell.normal()
    jumped_back(shell)
    shell.launcher_until(back_on_cells)
    shell.send_key("ctrl-bracketright")
    shell.launcher_until(lambda shown: shown["held"] == ["agents", "Machines", name])
    shell.normal()
    shell.send_key("ctrl-t")
    shell.launcher_until(back_on_cells)
    shell.close_launcher()


def test_a_landing_holds_its_cell_second_a_step_to_its_page_that_keeps_his_place(
    shell: Shell,
) -> None:
    """A landing's acts hold Its Cell second, which opens its session's page in Agents.

    Agents' places weren't reached from the rows that are one cell's (Joel, 2026-12-14: he
    wants "drilling in/out and cross linking"). The act comes after what Return does, never
    in its place, does nothing to the cell, and is followed as a door is: Ctrl+O comes back
    to the landing with the act still selected.
    """
    inside = ["agents", "Landed", TRY_FIRST]
    opened(shell)
    shell.down_to("Landed")
    shell.step_in()
    shell.launcher_until(lambda shown: shown["rows"][:2] == [STOPPED, TRY_FIRST])
    shell.normal()
    shell.down_to(TRY_FIRST)
    shell.step_in("tab")
    shell.launcher_until(lambda shown: shown["held"] == inside and "Its Cell" in shown["rows"])
    rows = shell.showing()["rows"]
    assert rows.index("Its Cell") == 1, rows
    shell.down_to("Its Cell")
    since = shell.mark()
    shell.send_key("ret")
    shell.launcher_until(lambda shown: shown["held"] == ["agents", "Cells", "Paused Quest"])
    shell.normal()
    jumped_back(shell)
    shell.launcher_until(
        lambda shown: (
            shown["held"] == inside and (shown["selected"] or {}).get("name") == "Its Cell"
        )
    )
    # A door only goes somewhere: it walks on from Agents, which he stood in, and no source
    # is shown again for its key as after an act that changed a row (B3QV1X, 2026-12-15).
    said = shell.said_since(since)[0]
    assert "walked on from 1 of 2 steps held" in said, said
    assert "shown again after an act" not in said, said
    shell.close_launcher()


# What the foot says of a carry step naming a session whose row offers no Carry Home.
NO_CARRY_HOME = (
    "the link named a session with no Carry Home to open: one is listed only while it"
    " runs on another machine in reach, on a hypha, and a session runs on this machine"
)
NOT_HERE = "its session isn't here: it has ended, or runs where this launcher can't see it"
NOT_HEARD = (
    "its session isn't heard yet: nothing is heard of the sessions here yet, so it may be"
    " running still"
)


def refusal_fits_the_foot(shell: Shell, what: str) -> None:
    """Hold a refusal wider than the foot's room to what the foot draws of it.

    A refusal is its why and then what wasn't done, and said whole this one is nearly twice
    its room. It was cut at no width, so it ran over the facts and past the card; and cut
    in its why alone it would still have, the why's place being held as wide as the why
    said whole. Read from the foot's own measures, in its own font, where the cases of the
    cut (tests/answers/core.js) count letters.
    """
    shown = shell.showing()
    room = shown["keysRoom"]
    assert room["told"] > room["left"], f"what it says fits whole, so nothing is cut: {room}"
    assert 0 < room["drawn"] <= room["left"], f"what it says runs past its room: {room}"
    assert room["place"] <= room["drawn"], f"its last words' place is wider than it all: {room}"
    drawn = [said.replace("\xa0", " ").strip() for said in shown["hints"]]
    # It names nothing he pressed, so what it says stays whole and its why gives way.
    assert drawn[-1].endswith(what), f"what it says was cut ahead of its why: {drawn}"
    whys = [said for said in drawn[:-1] if not said.endswith("\u2026")]
    assert not whys, f"a why that didn't fit was left uncut: {drawn}"


def told_in_agents(shell: Shell, said: str) -> None:
    """Wait for Agents open at its top, its foot saying `said`, a phrase of the launcher's."""
    shell.launcher_until(
        lambda shown: (
            shown["open"]
            and shown["held"] == ["agents"]
            # The foot keeps each phrase whole with no-break spaces.
            and said in " ".join(shown["saying"]).replace("\xa0", " ")
        )
    )


def test_carry_to_a_session_offering_none_or_gone_opens_agents_saying_why_and_carries_nothing(
    shell: Shell,
) -> None:
    """A carry step naming a session with no Carry Home opens Agents, its foot saying so.

    A page can't carry anything, so one that offers a carry holds a link at the cell's carry
    step, mycelium:cell/<ADDRESS>/carry, which mycelium-link hands the launcher. The realm's
    map held one, Carry It Home on a cell a room holds, until it was redrawn by its cells'
    talk; the carry is the launcher's alone now, and the link still means what it did. Every
    session here runs on this machine, so its row offers no Carry Home: the click opens Agents and
    says so in Carry Home's own words, never the link's, and one no longer here is said gone
    as a Go To's is, so neither goes nowhere unsaid. Only the first word names one. The walk
    to a row that does offer it is tests/carry-back.qml's, over rows as the daemon serves
    them, and that the call does no more than walk is
    tests/mycelium-links-open-in-the-launcher.sh's: no check lays a session on a second
    machine, so no case here presses Carry Home on one a link landed on.
    """
    since = shell.mark()
    for said in ("LISTEN", "listen carry it now"):
        did = followed(shell, "carryTo", said)
        assert did == {"done": False, "said": NO_CARRY_HOME}, did
        told_in_agents(shell, "one is listed only while it runs on another machine")
        # The foot keeps each phrase whole with no-break spaces.
        foot = " ".join(shell.showing()["saying"]).replace("\xa0", " ")
        assert "carry it now" not in foot, shell.showing()
        shell.close_launcher()
    did = followed(shell, "carryTo", "GONE42")
    assert did == {"done": False, "said": NOT_HERE}, did
    told_in_agents(shell, "its session isn't here")
    assert "GONE42" not in " ".join(shell.showing()["saying"]), shell.showing()
    shell.close_launcher()
    # A carry asked makes its row read as carrying, which the shell reports.
    carrying = [said for said in shell.said_since(since)[0] if said.startswith("becoming ")]
    assert carrying == [], carrying


def test_what_a_carry_step_opens_takes_no_return_before_a_key(shell: Shell) -> None:
    """What carryTo opens takes no Return until Joel has typed a key in it.

    A page picks the moment its link is followed, so a Return he meant for another window
    would otherwise do the act of whichever row the link left under it (ISXEG8, 2026-11-15
    [dd375f5e]). Here it opens on Agents' first row, whose Return opens its Talk: a Return
    at once does nothing, and one after a key does what the row it's then on does. That
    its first moment drops every key is the talk link's case, the same hold (Prompt.qml's
    linked).
    """
    did = followed(shell, "carryTo", "LISTEN")
    assert not did["done"], did
    told_in_agents(shell, "one is listed only while it runs on another machine")
    shell.launcher_until(lambda shown: shown["keys"])
    was = shell.showing()
    shell.send_key("ret")
    # A Return taken would act at once; this gives it the time to.
    time.sleep(0.3)
    shown = shell.showing()
    kept = ("open", "held", "typed", "asking")
    assert [shown[one] for one in kept] == [was[one] for one in kept], (was, shown)
    shell.send_key("down")
    shell.send_key("up")
    shell.send_key("ret")
    shell.launcher_until(
        lambda shown: shown["asking"] or shown["held"] != ["agents"] or not shown["open"]
    )
    shell.close_launcher()


def test_look_opens_on_its_row_in_for_you_selected_and_on_nothing_it_lacks(
    shell: Shell,
) -> None:
    """Look and a look's id opens For You on that look's row, selected, through To Look At.

    A live site draws a look and hands Joel to it here, since only his press may steer it
    (1HE06W, 2026-11-24 [b410e73c]). An id For You doesn't hold opens For You, its foot saying
    so in For You's own words, never the id a page chose.
    """
    looks = STATE / "pi/agentic-harness.pi/looks"
    looks.mkdir(parents=True, exist_ok=True)
    look = looks / "linked.json"
    # It came just now, since one three days old goes quiet (launcher/Looks.js).
    came = datetime.now(UTC).strftime("%Y-%m-%dT%H:%M:%SZ")
    launcher_on_niri.laid_whole(
        look,
        json.dumps(
            {
                "v": 1,
                "id": "linked",
                "title": "Linked Look",
                "target": "/etc/hostname",
                "kind": "file",
                "state": "waiting",
                "at": came,
                "address": "LISTEN",
                "ask": "Say whether it reads right.",
                "choices": [{"value": "reads-right", "label": "Reads Right"}],
            }
        ),
    )
    try:
        # For You has heard the look before the link asks, so this is the walk, not the wait.
        in_interest(shell)
        shell.launcher_until(lambda shown: "To Look At" in shown["rows"])
        shell.close_launcher()
        did = followed(shell, "look", "linked")
        assert did["done"], did
        assert did["said"].endswith("To Look At \u203a look linked"), did
        shell.launcher_until(
            lambda shown: (
                shown["open"]
                and shown["held"] == ["now", "For You", INTEREST, "To Look At"]
                and (shown["selected"] or {}).get("name") == "Linked Look"
            )
        )
        shell.close_launcher()
        did = followed(shell, "look", "gone")
        assert did == {
            "done": False,
            "said": "the link named a look For You doesn't hold: it may have been settled and"
            " let go since, or never left on this machine",
        }, did
        shell.launcher_until(
            lambda shown: (
                shown["open"]
                and shown["held"] == ["now", "For You"]
                and "settled and let go since" in " ".join(shown["saying"]).replace("\xa0", " ")
                and "gone" not in " ".join(shown["saying"])
            )
        )
        shell.close_launcher()
    finally:
        look.unlink()


@contextlib.contextmanager
def looks_unheard(shell: Shell) -> Iterator[Callable[[], None]]:
    """Start the shell again on a to-do daemon stopped, so For You hasn't heard its looks.

    Gives what lets the daemon go on, which answers the shell's watch at once, as a daemon
    answering late does; it goes on as the case ends whatever it did, for the cases after.
    """
    to_do = shell.daemons["to-do"].pid
    try:
        shell.restart(while_down=lambda: os.kill(to_do, signal.SIGSTOP))
        shell.unshared()
        yield lambda: os.kill(to_do, signal.SIGCONT)
    finally:
        os.kill(to_do, signal.SIGCONT)


# A session to reopen whose folder goes after the launcher listed it, so a reopen tells on.
EBB_TIDE = {"id": "01b5-ebb", "address": "EBBTID", "title": "Ebb Tide", "lostAt": 1}
EBB_FOLDER = Path.home() / "trees/ebb-tide"


def row_listed(shell: Shell, words: str) -> str:
    """Wait for a row saying `words` to be listed to a walk, and give the id it's run by."""
    deadline = time.monotonic() + 30
    while True:
        listed = json.loads(shell.as_account(shell.ipc("list")))
        rows = [one["id"] for one in listed if one["words"] == words]
        if rows:
            return str(rows[0])
        assert time.monotonic() < deadline, f"{words} was never listed to a walk: {listed}"
        time.sleep(0.2)


def ebb_listed(shell: Shell) -> str:
    """Wait for Ebb Tide to be listed to reopen, and give the id its row is run by."""
    return row_listed(shell, "Ebb Tide")


def ebb_reopened_gone(shell: Shell, *, terminal: bool = False) -> None:
    """Reopen Ebb Tide from outside, its folder gone since it was listed, which tells on.

    By its id, as the catalogue's run walks it, or, `terminal`, by the steady ids its id is
    made of, as a terminal's `launcher do` walks one it is sure of.
    """
    ebb = ebb_listed(shell)
    EBB_FOLDER.rmdir()
    if terminal:
        asked = json.dumps({"path": ebb.split("\u203a"), "sure": True})
        did = json.loads(shell.as_account(shell.ipc("doing", shlex.quote(asked))))
    else:
        did = json.loads(shell.as_account(shell.ipc("run", shlex.quote(ebb))))
    assert did.get("done"), f"reopening Ebb Tide from outside wasn't done: {did}"


def told_shut(shell: Shell, *, terminal: bool = False) -> None:
    """Reopen a session to reopen from outside, the launcher shut, its folder gone since listed.

    Agents says the folder is gone the next time the launcher opens, a word told while shut:
    one more than waited before, so a word an earlier case left isn't taken for it. The
    reopen waits for the launcher to be gone, its walk over by then, and is run by the road
    a walked act is run by, once, whichever asked it (`terminal`, ebb_reopened_gone): the
    count says which road ran it, not what the act read as it ran.
    """
    stood = shell.showing()
    before = stood["toldWaiting"]
    ebb_reopened_gone(shell, terminal=terminal)
    shell.launcher_until(lambda shown: not shown["open"] and shown["toldWaiting"] == before + 1)
    ran = shell.showing()["laterWalked"] - stood["laterWalked"]
    assert ran == 1, f"a reopen walked from outside ran as walked {ran} times, not once"


@contextlib.contextmanager
def ebb_to_reopen(shell: Shell) -> Iterator[None]:
    """Keep Ebb Tide among the sessions to reopen, its folder there, and take both back."""
    kept = RESTORE.read_text()
    restore = json.loads(kept)
    restore["sessions"].append({**EBB_TIDE, "cwd": str(EBB_FOLDER)})
    EBB_FOLDER.mkdir(parents=True, exist_ok=True)
    RESTORE.write_text(json.dumps(restore))
    try:
        yield
    finally:
        RESTORE.write_text(kept)
        with contextlib.suppress(FileNotFoundError):
            EBB_FOLDER.rmdir()
        shell.close_launcher()


def test_a_later_act_a_terminal_does_runs_as_walked_as_the_catalogues_does(shell: Shell) -> None:
    """A reopen a terminal's `launcher do` asks runs as walked once the launcher is gone.

    Both roads from outside put such an act off until the launcher is gone, their walks
    answered by then. The catalogue's run named its walk to that wait and the terminal's
    did not, so its act ran as his own Return, and what it started read so (a council,
    2026-12-10). The word it tells is let go by a key after, so no later case counts it.
    """
    gone = "~/trees/ebb-tide is gone"
    with ebb_to_reopen(shell):
        told_shut(shell, terminal=True)
        shell.as_account(shell.ipc("toggle"))
        shell.launcher_ready()
        shell.launcher_until(lambda shown: shown["open"] and gone in foot(shown))
        shell.send_chars("x")
        shell.launcher_until(lambda shown: shown["open"] and gone not in foot(shown))


def gone_held(shell: Shell, *, hold: bool) -> str:
    """Hold the rows waiting for the launcher to be gone from running, or let them run."""
    return shell.as_account(shell.ipc("holdGone", "true" if hold else "false")).strip()


def test_rows_held_once_the_launcher_is_gone_wait_together_and_run_when_let_go(
    shell: Shell,
) -> None:
    """Two reopens asked from outside while held wait together, and both run once let go.

    A case lays what happens between a row's asking and its run by holding the rows that
    wait for the launcher to be gone (the launcher's holdGone), since their moment's length
    gives it no time for a step of its own. Held, neither runs however long its moment has
    been over, and let go, both run at once, each as walked. The word they tell is let go by
    a key after, so no later case counts it. Not held here: that a row of his own still
    waiting for the launcher's closed frame is never brought forward, which tests/pacing.qml
    holds the rule and the launcher's source to.
    """
    gone = "~/trees/ebb-tide is gone"
    asked = 2
    with ebb_to_reopen(shell):
        stood = shell.showing()
        ebb = ebb_listed(shell)
        EBB_FOLDER.rmdir()
        held = gone_held(shell, hold=True)
        try:
            assert held == "held, 0 waiting, not due", f"holding the rows answered {held!r}"
            for _ in range(asked):
                did = json.loads(shell.as_account(shell.ipc("run", shlex.quote(ebb))))
                assert did.get("done"), f"reopening Ebb Tide from outside wasn't done: {did}"
            shell.launcher_until(lambda shown: shown["goneWaiting"] == asked and shown["goneDue"])
            ran = shell.showing()["laterWalked"] - stood["laterWalked"]
            assert ran == 0, f"{ran} rows ran while held, their moment over"
        finally:
            let = gone_held(shell, hold=False)
        assert let == f"let go, {asked} waiting, due", f"letting the rows go answered {let!r}"
        shell.launcher_until(
            lambda shown: (
                shown["goneWaiting"] == 0
                and shown["laterWalked"] == stood["laterWalked"] + asked
                and shown["toldWaiting"] > stood["toldWaiting"]
            )
        )
        shell.as_account(shell.ipc("toggle"))
        shell.launcher_ready()
        shell.launcher_until(lambda shown: shown["open"] and gone in foot(shown))
        shell.send_chars("x")
        shell.launcher_until(lambda shown: shown["open"] and gone not in foot(shown))


# What the foot says of a look a link names before For You has heard its looks (on:waiting).
UNHEARD = "the link's look opens once For You has heard its looks"


def foot(shown: Json) -> str:
    """Read what the foot says, each phrase's no-break spaces as spaces."""
    return " ".join(said.replace("\xa0", " ") for said in shown["saying"])


@contextlib.contextmanager
def waited_look() -> Iterator[None]:
    """Lay a look waiting on Joel, which a link names as "waited", and take it up after."""
    looks = STATE / "pi/agentic-harness.pi/looks"
    looks.mkdir(parents=True, exist_ok=True)
    look = looks / "waited.json"
    launcher_on_niri.laid_whole(
        look,
        json.dumps(
            {
                "v": 1,
                "id": "waited",
                "title": "Waited Look",
                "target": "/etc/hostname",
                "kind": "file",
                "state": "waiting",
                "at": datetime.now(UTC).strftime("%Y-%m-%dT%H:%M:%SZ"),
                "address": "LISTEN",
                "ask": "Say whether it reads right.",
                "choices": [{"value": "reads-right", "label": "Reads Right"}],
            }
        ),
    )
    try:
        yield
    finally:
        look.unlink()


def test_a_look_link_drawn_kept_walks_once_heard_and_keeps_what_was_told_shut(
    shell: Shell,
) -> None:
    """A look a link names before For You has heard its looks is walked to once it has.

    Drawn from a kept For You, the looks heard while its opening still draws, it lands on the
    look's row once open, and the foot takes back only the link's own word: what was told
    while the launcher was shut, a folder gone, is said beside it and stays after the walk
    (#6583's stack round, 85 and 90).
    """
    kept = RESTORE.read_text()
    restore = json.loads(kept)
    restore["sessions"].append({**EBB_TIDE, "cwd": str(EBB_FOLDER)})
    try:
        EBB_FOLDER.mkdir(parents=True, exist_ok=True)
        RESTORE.write_text(json.dumps(restore))
        with waited_look(), looks_unheard(shell) as heard:
            # For You kept, as its chord keeps it, so the link's opening is drawn from it.
            shell.as_account(shell.ipc("collection", "forYou"))
            shell.launcher_ready()
            shell.launcher_until(lambda shown: shown["held"] == ["now", "For You"])
            shell.close_launcher()
            told_shut(shell)
            shell.launcher_until(lambda shown: shown.get("kept"))
            with launcher_on_niri.niri_held():
                did = followed(shell, "look", "waited", quiet=False)
                assert did == {"done": True, "said": UNHEARD}, did
                drawn = shell.showing()
                assert drawn["opening"], f"the link's opening wasn't drawn from kept: {drawn}"
                heard()
                shell.launcher_until(lambda shown: shown["lookLink"] == "heard" or shown["open"])
            shell.launcher_until(
                lambda shown: (
                    shown["open"]
                    and shown["held"] == ["now", "For You", INTEREST, "To Look At"]
                    and (shown["selected"] or {}).get("name") == "Waited Look"
                    and shown["lookLink"] == ""
                )
            )
            walked = shell.showing()
            gone = "~/trees/ebb-tide is gone"
            assert gone in foot(walked), f"the walk took what was told shut from the foot: {walked}"
            assert UNHEARD not in foot(walked), f"the foot still says the looks unheard: {walked}"
    finally:
        RESTORE.write_text(kept)
        with contextlib.suppress(FileNotFoundError):
            EBB_FOLDER.rmdir()
        shell.close_launcher()


def test_a_tell_shut_on_waits_again_where_no_key_let_it_go(shell: Shell) -> None:
    """A tell an opening said, shut on with no key between, is said again as it next opens.

    Only a key the line took lets a tell go, so one the opening said and the chord shut on
    waits for the next opening, and again for the one after, to lapse as any does, and once
    a key let it go it's gone. The closing dropped it unread, where until then it stood on
    the next opening (a council, 2026-12-10). One said outright on an open launcher is held
    by the rule's own cases: a row run from outside leaves the launcher shut.
    """
    kept = RESTORE.read_text()
    restore = json.loads(kept)
    restore["sessions"].append({**EBB_TIDE, "cwd": str(EBB_FOLDER)})
    gone = "~/trees/ebb-tide is gone"
    # Counted from what waits as this begins: a word an earlier case left waiting is said by
    # the same openings and waits again beside this one, so it's one more than waited, never
    # 1, which failed this case for what another left and said neither which nor how to
    # clear it (a council, 2026-12-10).
    before = shell.showing()["toldWaiting"]
    try:
        EBB_FOLDER.mkdir(parents=True, exist_ok=True)
        RESTORE.write_text(json.dumps(restore))
        told_shut(shell)
        shell.as_account(shell.ipc("toggle"))
        shell.launcher_ready()
        # Shut on twice, so one that waited again is seen to wait again as any does.
        for _ in range(2):
            shell.launcher_until(lambda shown: shown["open"] and gone in foot(shown))
            shell.as_account(shell.ipc("toggle"))
            shell.launcher_until(
                lambda shown: not shown["open"] and shown["toldWaiting"] == before + 1
            )
            shell.as_account(shell.ipc("toggle"))
            shell.launcher_ready()
        shell.launcher_until(lambda shown: gone in foot(shown))
        shell.send_chars("x")
        shell.launcher_until(lambda shown: gone not in foot(shown))
        shell.as_account(shell.ipc("toggle"))
        shell.launcher_until(lambda shown: not shown["open"])
        waiting = shell.showing()["toldWaiting"]
        assert waiting == 0, f"a tell a key let go waits again, {waiting} of them"
    finally:
        RESTORE.write_text(kept)
        with contextlib.suppress(FileNotFoundError):
            EBB_FOLDER.rmdir()
        shell.close_launcher()


# How far down the card a click lands on home's first row, Now's here, as a part of the card's
# height, and the place that row steps into.
FIRST_ROW = 8
CLICKED = "Now"


def test_a_row_clicked_lets_go_of_what_the_foot_says_as_a_key_does(shell: Shell) -> None:
    """A tell an opening said, a row clicked after it, is let go and waits for no opening.

    A click on a row is his answer to what the foot says as a key is, and no key moves for
    it, so a tell he read and then clicked past stood until the shutting and waited again for
    the next opening as one unread (a council, 2026-12-10).
    """
    kept = RESTORE.read_text()
    restore = json.loads(kept)
    restore["sessions"].append({**EBB_TIDE, "cwd": str(EBB_FOLDER)})
    gone = "~/trees/ebb-tide is gone"
    try:
        EBB_FOLDER.mkdir(parents=True, exist_ok=True)
        RESTORE.write_text(json.dumps(restore))
        told_shut(shell)
        shell.as_account(shell.ipc("toggle"))
        shell.launcher_ready()
        shell.launcher_until(lambda shown: shown["open"] and gone in foot(shown))
        home = shell.showing()
        assert home["rows"][:1] == [CLICKED], f"home's first row isn't {CLICKED}: {home['rows']}"
        card = home["card"]
        down = (card["foot"] - card["top"]) // FIRST_ROW
        shell.click((card["left"] + card["right"]) // 2, int(card["top"] + down))
        shell.launcher_until(lambda shown: shown["path"][-1:] == [CLICKED])
        said = foot(shell.showing())
        assert gone not in said, f"the foot says the tell still, a row clicked since: {said}"
        shell.as_account(shell.ipc("toggle"))
        shell.launcher_until(lambda shown: not shown["open"])
        waiting = shell.showing()["toldWaiting"]
        assert waiting == 0, f"a tell a click let go waits again, {waiting} of them"
    finally:
        RESTORE.write_text(kept)
        with contextlib.suppress(FileNotFoundError):
            EBB_FOLDER.rmdir()
        shell.close_launcher()


def test_an_answer_refused_a_walk_from_outside_waits_for_no_opening(shell: Shell) -> None:
    """What a session asks, answered by a walk from outside, is refused and leaves no notice.

    Only his own Return answers a session, so a walk's answer is refused and the walk told
    why. For You said the why in the foot besides, and on a shut launcher it waited for his
    next opening as a tell, one a walk could say again each quarter hour so it never lapsed,
    where a notice would let any program put one on his screen (a council, 2026-12-10).
    """
    since = datetime.now(UTC).isoformat(timespec="milliseconds").replace("+00:00", "Z")
    choices = [{"value": "port", "label": "Hard To Port"}]
    ask = {"question": "Which tack?", "choices": choices, "allowOther": False}
    wants = {"kind": "question", "since": since, "said": "Which tack?", "ask": ask}
    lay("TACKER", "Tacking Quest", {"state": "listening", "busy": False, "wants": wants})
    inbox = STEER / "TACKER"
    try:
        choice = row_listed(shell, "Hard To Port")
        before = shell.showing()["toldWaiting"]
        did = json.loads(shell.as_account(shell.ipc("run", shlex.quote(choice))))
        assert not did.get("done"), f"a walk's answer to what a session asks was done: {did}"
        assert "at your own Return here or in its own window" in str(did.get("said")), (
            f"a walk's answer to what a session asks was refused without its why: {did}"
        )
        assert "no walk answers it, and no session answers for you" in str(did.get("said")), (
            f"a walk's answer refused wasn't told that none of its own answers: {did}"
        )
        after = shell.showing()
        assert not after["open"], f"a walk's answer refused opened the launcher: {after['held']}"
        assert after["toldWaiting"] == before, (
            f"a walk's answer refused left its why for his next opening: "
            f"{after['toldWaiting']} wait where {before} did"
        )
        assert not after["saying"], f"the shut foot keeps the why a walk was told: {after}"
        sent = sorted(inbox.glob("*.json"))
        assert not sent, f"a walk's answer reached the session's inbox: {sent}"
    finally:
        (PRESENCE / "tacker.json").unlink(missing_ok=True)
        shell.close_launcher()
        left_the_node("s-tacker")


def test_a_key_pressed_while_a_look_link_waits_keeps_the_cursor_where_it_put_it(
    shell: Shell,
) -> None:
    """A key pressed while a look link waits on For You's looks lets the link go.

    The cursor is his then, so the looks heard after walk it nowhere (#6583's stack round, 86).
    """
    with waited_look(), looks_unheard(shell) as heard:
        did = followed(shell, "look", "waited")
        assert did == {"done": True, "said": UNHEARD}, did
        shell.launcher_until(
            lambda shown: (
                shown["open"]
                and shown["held"] == ["now", "For You"]
                and shown["lookLink"] == "waiting"
                and UNHEARD in foot(shown)
            )
        )
        shell.send_key("down")
        shell.launcher_until(lambda shown: shown["lookLink"] == "")
        moved = shell.showing()
        heard()
        # For You's menus stand as they did, so the looks heard are read off what Might
        # Interest You's row says, its count among it.
        shell.launcher_until(lambda shown: read_as(shown, INTEREST) != read_as(moved, INTEREST))
        assert shell.held_still(), "the launcher never held still once the looks were heard"
        after = shell.showing()
        assert after["held"] == ["now", "For You"], f"the looks walked off the key: {after}"
        # By its name, since its side may count what For You heard.
        stood = (moved["selected"] or {}).get("name")
        assert (after["selected"] or {}).get("name") == stood, (moved, after)


def test_a_chord_while_a_look_link_waits_takes_its_word_from_the_foot(shell: Shell) -> None:
    """A chord while a look link waits on For You's looks lets the link go whole.

    Its word, that the look opens once For You has heard them, goes from the foot with it, so
    the foot never promises a walk that never comes (#6583's stack round of 28 Nov, 42, 92
    and 96).
    """
    with waited_look(), looks_unheard(shell):
        did = followed(shell, "look", "waited")
        assert did == {"done": True, "said": UNHEARD}, did
        shell.launcher_until(
            lambda shown: (
                shown["open"] and shown["lookLink"] == "waiting" and UNHEARD in foot(shown)
            )
        )
        shell.as_account(shell.ipc("collection", "forYou"))
        shell.launcher_until(lambda shown: shown["lookLink"] == "")
        let_go = shell.showing()
        assert UNHEARD not in foot(let_go), f"the foot still promises the walk: {let_go}"


def test_a_link_opens_nothing_over_the_launcher_or_the_line_joel_has_up(shell: Shell) -> None:
    """A link while Joel has the launcher or the line up opens nothing, whichever it asks.

    A page picks when its link is followed, so one followed while he's typing would take his
    place and his words (ISXEG8, 2026-11-15 [dd375f5e]): what he's typed and where he is stay
    as they are, and the link is told the launcher's in use. A machine no node lists is asked
    too, since its miss opens Machines and says why, and must not do so over him either; so
    are a carry step's two misses, which open Agents to say why, and a go step for a session
    here and for one gone, whose word no longer asks what is up for itself (#9482's round).
    A cell's page asked for makes no door of it under Cells either: the walk was made before
    the launcher was asked whether it was in use, so the link refused left the cell's page as
    a row of Cells, which lists it only behind its fold (a council, 2026-12-14).
    """
    in_use = {"done": False, "said": "the launcher is in use, so the link opened nothing"}
    links = (
        ("talkTo", "LISTEN"),
        ("goTo", "LISTEN"),
        ("goTo", "GONE42"),
        ("carryTo", "LISTEN"),
        ("carryTo", "GONE42"),
        ("network", "repo.core-nix"),
        ("machine", here()),
        ("machine", "skiff.gone"),
        ("place", "health"),
        ("place", "cell/LISTEN/page"),
        ("place", "cell/GONE01/page"),
    )
    opened(shell)
    shell.type_in("listening")
    was = shell.showing()
    for verb, said in links:
        assert followed(shell, verb, said, quiet=False) == in_use, (verb, said)
    shown = shell.showing()
    kept = ("open", "held", "typed", "mode", "asking")
    assert [shown[one] for one in kept] == [was[one] for one in kept], (was, shown)
    assert not shown["line"]["up"], shown
    shell.close_launcher()
    shell.as_account(shell.ipc("line"))
    shell.launcher_until(lambda shown: shown["line"]["up"] and shown["line"]["keys"])
    try:
        for verb, said in links:
            assert followed(shell, verb, said, quiet=False) == in_use, (verb, said)
        assert not shell.showing()["open"], shell.showing()
    finally:
        shell.as_account(shell.ipc("line"))
        shell.launcher_until(lambda shown: not shown["line"]["up"])
    opened(shell)
    shell.step_in()
    shell.launcher_until(
        lambda shown: shown["held"] == ["agents", "Cells"] and "Quiet" in shown["rows"]
    )
    listed = shell.showing()["rows"]
    assert "Listening Quest" not in listed, f"a link refused left its page in Cells: {listed}"
    shell.close_launcher()


def test_what_a_link_opens_drops_keys_at_first_and_takes_no_return_before_a_key(
    shell: Shell,
) -> None:
    """What a link opens drops every key for a moment, then takes Return only after a key.

    Joel may be mid-sentence in another window when a page's link opens Talk, so his next
    keys and his Return would go to whoever the link named (ISXEG8, 2026-11-15 [dd375f5e]).
    Keys in its first moment are dropped, and a Return before he types sends nothing, not even
    the talk's kept words. The void's line holds back the same, a case of its own once the void is.
    """
    inbox = STEER / "LISTEN"
    steered = set(inbox.glob("*.json"))

    def sent() -> list[Path]:
        return sorted(set(inbox.glob("*.json")) - steered)

    def talking(shown: Json) -> bool:
        return bool(
            shown["open"]
            and shown["asking"]
            and shown["keys"]
            and shown["held"] == ["agents", "Listening Quest"]
        )

    try:
        # Under load keys can land past the quiet however soon they're sent, so each try asks
        # how many it dropped, as the void's case does.
        for _ in range(LINK_TRIES):
            try:
                dropped, typed = typed_after_a_link(
                    shell, "LISTEN", late=False, field=lambda shown: shown, up=talking
                )
            finally:
                emptied_and_put_away(shell)
            assert typed == LINK_KEYS[dropped:], (dropped, typed)
            if dropped:
                break
        else:
            pytest.fail(f"no key landed inside the link's quiet in {LINK_TRIES} tries")
        # A close inside the quiet still closes, sending again the Escape the quiet dropped,
        # as a Go To's why it couldn't go opens one (5GLTPH's finding on #7038's gate). Under
        # load the close's first Escape can land past the quiet too, closing the plain way, so
        # it's tried until one close had to send a key again, or this proves nothing (#7157's
        # first round, 1, 5, 9 and 14).
        for _ in range(LINK_TRIES):
            followed(shell, "talkTo", "LISTEN", quiet=False)
            shell.launcher_until(talking)
            if shell.close_launcher():
                break
        else:
            pytest.fail(f"no close landed inside the link's quiet in {LINK_TRIES} tries")
        # Typed past the quiet, every key is taken, and closing keeps them as the talk's words.
        late = typed_after_a_link(shell, "LISTEN", late=True, field=lambda shown: shown, up=talking)
        assert late == (0, LINK_KEYS), late
        shell.close_launcher()
        # An empty field's Return sends nothing anyway, so the Return that must wait for a key
        # is pressed on those kept words, past the quiet of the link that opened them.
        did = followed(shell, "talkTo", "LISTEN")
        assert did["done"], did
        shell.launcher_until(lambda shown: talking(shown) and shown["typed"] == LINK_KEYS)
        shell.send_key("ret")
        # A Return taken would send at once; this gives it the time to.
        time.sleep(0.3)
        assert shell.showing()["asking"], shell.showing()
        assert sent() == [], sent()
        # A key typed lets Return send, the kept words with it, and only once. The key goes in
        # at the kept caret, which the Escape that closed the launcher stepped back one.
        caret = shell.showing()["caret"]
        words = LINK_KEYS[:caret] + "x" + LINK_KEYS[caret:]
        shell.send_chars("x")
        shell.launcher_until(lambda shown: shown["typed"] == words)
        shell.send_key("ret")
        deadline = time.monotonic() + 10
        while not sent():
            assert time.monotonic() < deadline, "nothing reached the session's inbox"
            time.sleep(0.1)
        assert [json.loads(one.read_text())["text"] for one in sent()] == [words]
        shell.close_launcher()
    finally:
        for one in sent():
            one.unlink()


def test_a_links_new_work_says_whom_it_names_while_joel_checks_its_words(shell: Shell) -> None:
    """New work a link offers opens From a Link, its foot saying whom the page names past a key.

    Joel checks the offered words before his Return starts them, so the foot keeps saying a
    page offered them, and which session it says they're from, while he types, rather than
    giving way at his first key (Y2YBTS, 2026-11-20). The caret starts where he reads from.
    """
    offered = "tidy the rows"

    def told(shown: Json) -> bool:
        # The foot keeps each phrase whole with no-break spaces.
        said = " ".join(shown["saying"]).replace("\xa0", " ")
        return "saying it's from Listening Quest" in said

    # The words and the cell come as mycelium-link hands them on, each after its own prefix.
    asked = shell.ipc("newWork", shlex.quote(f"words:{offered}"), "from:LISTEN")
    did = cast("Json", json.loads(shell.as_account(asked)))
    assert did["done"], did
    assert did["from"] == "LISTEN", did
    time.sleep(LINK_QUIET)
    shell.launcher_until(
        lambda shown: (
            shown["open"]
            and shown["asking"]
            and shown["typed"] == offered
            and shown["caret"] == 0
            and told(shown)
        )
    )
    shell.send_chars("x")
    shell.launcher_until(lambda shown: shown["typed"] == "x" + offered)
    assert told(shell.showing()), shell.showing()
    # Stray keys type in at the start, so their Return, the caret short of the words' end,
    # starts nothing a page wrote (council F40).
    shell.send_key("ret")
    time.sleep(LINK_QUIET)
    shown = shell.showing()
    assert shown["asking"], shown
    assert shown["typed"] == "x" + offered, shown
    # Another word in the foot, as q's in normal, takes the offer's place; a Return held after
    # it says the offer's foot again, so it is never dropped unexplained (council F51, F57).
    shell.send_key("esc")
    shell.send_chars("q")
    shell.launcher_until(lambda shown: shown["open"] and not told(shown))
    shell.send_key("ret")
    shell.launcher_until(lambda shown: shown["asking"] and told(shown))
    assert shell.showing()["typed"] == "x" + offered, shell.showing()
    # Back and forward again, the line comes back with none of the page's words, since
    # neither its foot nor Return's wait comes back with it (council F68).
    shell.send_key("ctrl-o")
    shell.launcher_until(lambda shown: shown["open"] and not shown["asking"])
    shell.send_key("ctrl-i")
    shell.launcher_until(lambda shown: shown["asking"])
    back = shell.showing()
    assert back["typed"] == "", back
    assert not told(back), back
    shell.close_launcher()
    # A line reached later at the same depth is no page's, so its foot says nothing of one
    # (council F37).
    talked = followed(shell, "talkTo", "LISTEN")
    assert talked["done"], talked
    shell.launcher_until(lambda shown: shown["open"] and shown["asking"])
    assert not told(shell.showing()), shell.showing()
    shell.close_launcher()


def test_where_a_links_words_came_from_never_waits_for_the_next_opening(shell: Shell) -> None:
    """A link's offer shut on with no key leaves nothing waiting, its line held or left.

    Where a page's words came from is about the line it offered, so shut on, it's never said
    on the next opening as a tell unread is. Known only while the offer stood, one whose line
    a place's chord left with no key waited again (a council, 2026-12-10).
    """
    before = shell.showing()["toldWaiting"]

    def whence(shown: Json) -> bool:
        return "saying it's from Listening Quest" in foot(shown)

    try:
        for left in (False, True):
            asked = shell.ipc("newWork", shlex.quote("words:tidy the rows"), "from:LISTEN")
            did = cast("Json", json.loads(shell.as_account(asked)))
            assert did["done"], did
            shell.launcher_until(lambda shown: shown["open"] and shown["asking"] and whence(shown))
            if left:
                # Left by a place's chord with no key, the foot lets it go with the line.
                shell.as_account(shell.ipc("collection", "on"))
                shell.launcher_until(lambda shown: not shown["asking"] and not whence(shown))
            shell.as_account(shell.ipc("toggle"))
            shell.launcher_until(lambda shown: not shown["open"])
            waiting = shell.showing()["toldWaiting"]
            assert waiting == before, (
                f"where a link's words came from waits for the next opening, its line "
                f"{'left' if left else 'held'}: {waiting} wait where {before} did"
            )
    finally:
        shell.close_launcher()


def typed_after_a_link(
    shell: Shell,
    said: str,
    *,
    late: bool,
    field: Callable[[Json], Json],
    up: Callable[[Json], bool],
) -> tuple[int, str]:
    """Open a talk to `said` by a link and type LINK_KEYS into it, late or at once.

    `field` finds in the showing the field the link opened, and `up` says it's ready for keys.
    It gives how many keys the field says the link's quiet dropped, and what it took of them,
    waiting until the two have every key between them, so a key that lands late is counted.
    """
    did = followed(shell, "talkTo", said, quiet=late)
    assert did["done"], did
    # What's typed already is read from the showing the wait passes on, since asking again
    # would spend the quiet on a round trip.
    was = [""]

    def ready(shown: Json) -> bool:
        was[0] = field(shown)["typed"]
        return up(field(shown))

    def heard(typed: Json) -> int:
        return int(typed["quietDropped"]) + len(typed["typed"]) - len(was[0])

    shell.launcher_until(ready)
    shell.send_chars(LINK_KEYS)
    # At least, so a key heard twice fails on what was typed rather than waiting out the wait.
    shell.launcher_until(lambda shown: heard(field(shown)) >= len(LINK_KEYS))
    typed = field(shell.showing())
    assert heard(typed) == len(LINK_KEYS), (was[0], typed)
    assert typed["typed"].startswith(was[0]), (was[0], typed)
    return typed["quietDropped"], typed["typed"][len(was[0]) :]


def emptied_and_put_away(shell: Shell) -> None:
    """Past the quiet, rub out what's typed in the launcher's field, then close it.

    Rubbed out, so a talk's kept words don't carry what a try typed into the next.
    """
    time.sleep(LINK_QUIET)
    for _ in shell.showing()["typed"]:
        shell.send_key("backspace")
    shell.launcher_until(lambda shown: shown["typed"] == "")
    shell.close_launcher()


def test_ended_holds_a_session_closed_this_boot_after_those_to_reopen(shell: Shell) -> None:
    """Cells' Ended holds a session closed this boot after the last boot's; Return reopens it.

    One list where the tree had two, Sessions to Reopen and Recent: the last boot's first,
    each by its folder, then the cells ended since, each a cell's own row with its drawer.
    """
    into_ended(shell)
    shell.launcher_until(lambda shown: "Closed Quest" in shown["rows"])
    rows = shell.showing()["rows"]
    assert rows.index("Harbour") < rows.index("Closed Quest"), rows
    shell.down_to("Closed Quest")
    row = shell.showing()["selected"]
    # Its side says it ended and, once that was a while ago, when.
    assert (row["is"], row["side"].split(" \u00b7 ")[0]) == ("cell:CLOSED", "ended"), row
    assert (row["verb"], row["told"][:1]) == ("reopen", ["\u21b5 reopen"]), row
    shell.launcher_until(rested_on("Closed Quest"))


def test_reopen_pressed_on_an_ended_cell_whose_folder_is_gone_says_so_as_the_launcher_opens(
    shell: Shell,
) -> None:
    """Reopen, pressed on a cell ended this boot, looks for the folder it ran in and says it's gone.

    Ended's case reads the row's Return and presses nothing. A cell the node still holds,
    ended, is reopened from what its row says of it, the session and the folder it ran in,
    once the launcher is gone. Its folder was never made here, so nothing is opened and the
    next opening says the folder is gone by its name, which only a Reopen that read this
    row's record could say. One whose folder is there is begun through the node, which is
    Sessions' own to hold (tests/sessions.qml).
    """
    folder = STATE / "closed"
    assert not folder.exists(), f"{folder} is there, so Reopen would begin a session in it"
    gone = f"~/{folder.relative_to(Path.home())} is gone"
    into_ended(shell)
    shell.launcher_until(lambda shown: "Closed Quest" in shown["rows"])
    shell.down_to("Closed Quest")
    shell.launcher_until(lambda shown: (shown["selected"] or {}).get("verb") == "reopen")
    before = shell.showing()["toldWaiting"]
    pressed_in_normal(shell)
    shell.launcher_until(lambda shown: not shown["open"] and shown["toldWaiting"] == before + 1)
    shell.as_account(shell.ipc("toggle"))
    shell.launcher_ready()
    shell.launcher_until(lambda shown: shown["open"] and gone in foot(shown))
    # Let go by a key, so no later case counts it among the words waiting.
    shell.send_chars("x")
    shell.launcher_until(lambda shown: shown["open"] and gone not in foot(shown))
    shell.close_launcher()


def test_each_of_agents_places_says_what_it_holds_in_a_drawer(shell: Shell) -> None:
    """Cells, Landed and Start New Work each have a drawer saying what they hold.

    Every row has a drawer giving a little more than its line (Joel, 2026-11-11 22:00), a
    place's saying what it holds even while it holds nothing, as Windows' does. A part the
    daemon serves has one only while it has more to say than its row does (B3QV1X's
    ruling, 2026-12-14), which here is Cells while a cell needs him: it names who. It's
    served apart from its row and watched only while the cursor is beside it, since its
    counts move on every read, so it's read where it's drawn, under a cursor a key put on
    it. AI Spend's says what the spend watch reads, which nothing here runs, so
    spend-served.qml beside this holds its case.
    """
    wants = {"kind": "question", "since": datetime.now(UTC).isoformat(), "said": "Which way?"}
    lay("ASKING", "Asking Quest", {"state": "listening", "busy": False, "wants": wants})
    try:
        opened(shell)
        shell.normal()
        for name in ("Landed", "Start New Work"):
            shell.down_to(name)
            shell.launcher_until(rested_on(name))
            shell.launcher_until(
                lambda shown: bool(shown["drawer"].get("body") or shown["drawer"].get("facts"))
            )
        shell.down_to("Cells")
        shell.launcher_until(rested_on("Cells"))
        shell.launcher_until(lambda shown: "Asking Quest" in shown["drawer"]["facts"])
        shell.on_find()
    finally:
        (PRESENCE / "asking.json").unlink(missing_ok=True)


def guard_holds(status: Path, holder: Json) -> None:
    """Write what the disk guard says, holding this one folder, whole, by rename as it does."""
    filling = {"path": "/", "band": "filling", "free": 5 * 2**30, "total": 30 * 2**30}
    status.parent.mkdir(parents=True, exist_ok=True)
    laid = status.with_suffix(".new")
    laid.write_text(
        json.dumps(
            {
                "version": 1,
                "heartbeat": time.time() + 3600,
                "filesystems": [filling],
                "frozen": [],
                "holders": [holder],
                "holders_at": time.time(),
            }
        )
    )
    laid.rename(status)


def test_a_folder_filling_the_disk_offers_to_talk_to_the_session_working_in_it(
    shell: Shell,
) -> None:
    """A folder the guard measured offers its session, by title and state, told with its size."""
    folder = STATE / "listen"
    folder.mkdir(parents=True, exist_ok=True)
    named = f"~/{folder.relative_to(Path.home())}"
    status = Path(os.environ["XDG_RUNTIME_DIR"]) / "disk-guard" / "status.json"
    guard_holds(
        status,
        {
            "path": str(folder),
            "name": named,
            "bytes": 12_300_000_000,
            "clears": 0,
            "grew": None,
            "owner": {"kind": "worktree", "name": "listen"},
            "clearable": False,
            "why": None,
            "kept": None,
            "says": f"{named} holds 11.5 GiB.",
        },
    )
    inbox = STEER / "LISTEN"
    try:
        shell.answer("disk")
        shell.step_in()
        shell.type_in("filling", selecting="What's Filling It")
        shell.step_in()
        # The folder's row, named for what owns it, holds its parts.
        held = f"machine:disk:holder:{folder}"
        shell.launcher_until(lambda shown: shown["things"][0]["is"] == held)
        shell.step_in()
        shell.normal()
        shell.launcher_until(lambda shown: "Talk to Its Session" in shown["rows"])
        shell.down_to("Talk to Its Session")
        assert shell.showing()["selected"]["side"] == "Listening Quest \u00b7 listening"
        # Return asks what to tell it, by its name, and it's told that with the folder and
        # its size.
        shell.send_key("ret")
        shell.launcher_until(lambda shown: shown["asking"])
        asked = shell.showing()["hint"]
        assert asked == "what to tell Listening Quest?", asked
        shell.send_chars("clear what you built")
        since = shell.mark()
        shell.send_key("ret")
        shell.launcher_until(lambda shown: shown["footer"] == "told Listening Quest")
        shown_after_return(shell, since)
        # The node names each steer's file itself, so what was told is found by its words.
        deadline = time.monotonic() + 10
        while not (told := talks(inbox)):
            assert time.monotonic() < deadline, "nothing reached the session's inbox"
            time.sleep(0.1)
        said = f"clear what you built (The disk guard says {named} holds 12.3 GB.)"
        assert [json.loads(one.read_text())["text"] for one in told] == [said]
    finally:
        status.unlink()
        for one in talks(inbox):
            one.unlink()


def test_a_folder_filling_the_disk_says_its_session_as_agents_says_it(shell: Shell) -> None:
    """A folder's session waiting on Joel's yes says so on its Talk row, in Agents' own words.

    Disk worded how a session stands itself, from its own copy of the agents daemon's rule, so
    one asking for his approval read "needs you" there while Agents said "needs your yes"
    (2026-11-19); a session stands one way, in one order, wherever the launcher shows it.
    """
    folder = STATE / "yeses"
    folder.mkdir(parents=True, exist_ok=True)
    named = f"~/{folder.relative_to(Path.home())}"
    status = Path(os.environ["XDG_RUNTIME_DIR"]) / "disk-guard" / "status.json"
    wants = {"kind": "approval", "since": datetime.now(UTC).isoformat(), "said": "May I?"}
    lay("YESES", "Asking Quest", {"state": "listening", "busy": False, "wants": wants})
    guard_holds(
        status,
        {
            "path": str(folder),
            "name": named,
            "bytes": 12_300_000_000,
            "clears": 0,
            "grew": None,
            "owner": {"kind": "worktree", "name": "yeses"},
            "clearable": False,
            "why": None,
            "kept": None,
            "says": f"{named} holds 11.5 GiB.",
        },
    )
    try:
        shell.answer("disk")
        shell.step_in()
        shell.type_in("filling", selecting="What's Filling It")
        shell.step_in()
        held = f"machine:disk:holder:{folder}"
        shell.launcher_until(lambda shown: shown["things"][0]["is"] == held)
        shell.step_in()
        shell.normal()
        shell.launcher_until(lambda shown: "Talk to Its Session" in shown["rows"])
        shell.down_to("Talk to Its Session")
        side = "Asking Quest \u00b7 needs your yes"
        shell.launcher_until(lambda shown: shown["selected"]["side"] == side)
    finally:
        shell.close_launcher()
        status.unlink()
        (PRESENCE / "yeses.json").unlink()
        # A session asking for Joel's yes, left for the cases after, would stand first in
        # For You and Agents, so it's gone from the node before they begin.
        deadline = time.monotonic() + 10
        while "session:s-yeses" in held_by_node():
            assert time.monotonic() < deadline, "the node still holds the asking session"
            time.sleep(0.1)


@pytest.mark.usefixtures("at_shots_scale")
def test_a_session_waiting_on_joel_is_drawn_in_his_mark_not_the_agents(
    shell: Shell, shoot: Callable[[str], None]
) -> None:
    """A row waiting on Joel wears his mark in the alert's ink, so a narrow row says it unworded.

    The word at a row's right is the first thing cut, so the mark alone has to say it waits
    on him (Joel, 2026-11-20: "no clue how to see from that view that a thing is waiting").
    """
    wants = {"kind": "approval", "since": datetime.now(UTC).isoformat(), "said": "May I?"}
    lay("ASKING", "Waiting Quest", {"state": "listening", "busy": False, "wants": wants})
    lay("IDLING", "Idle Quest", {"state": "listening", "busy": False})

    def mark_of(name: str) -> Json:
        """Give the mark the row named wears as it's laid, a row's first word."""
        laid = json.loads(shell.as_account(shell.ipc("laidOut")))
        marks = [
            row["words"][0]
            for row in laid["rows"]
            if any(word["text"] == name for word in row["words"])
        ]
        assert len(marks) == 1, laid["rows"]
        return cast("Json", marks[0])

    try:
        # One that needs him leads Cells, ahead of any count stepped into; an idle one is
        # listed with the quiet.
        opened(shell)
        shell.step_in()
        shell.launcher_until(
            lambda shown: shown["held"] == ["agents", "Cells"] and "Waiting Quest" in shown["rows"]
        )
        shell.down_to("Waiting Quest")
        assert shell.showing()["selected"]["hue"] == "alert", shell.showing()["selected"]
        waiting = mark_of("Waiting Quest")
        shoot("launcher-agents-waiting-on-joel")
        shell.down_to("Quiet")
        shell.step_in()
        shell.launcher_until(lambda shown: "Idle Quest" in shown["rows"])
        idle = mark_of("Idle Quest")
        marks = (waiting, idle)
        assert waiting["text"] != idle["text"], f"a waiting row wears the agent's mark: {marks}"
        assert waiting["ink"] != idle["ink"], f"a waiting row's mark is a live one's ink: {marks}"
    finally:
        # Gone first, so a launcher that won't close still leaves no asking session for the
        # cases after.
        for address in ("asking", "idling"):
            (PRESENCE / f"{address}.json").unlink(missing_ok=True)
        shell.close_launcher()
        # A session asking for Joel's yes, left for the cases after, would stand first in
        # For You and Agents, so it's gone from the node before they begin.
        deadline = time.monotonic() + 10
        while {"session:s-asking", "session:s-idling"} & set(held_by_node()):
            assert time.monotonic() < deadline, "the node still holds the sessions"
            time.sleep(0.1)


def test_a_looks_choice_steers_its_answer_to_the_session_that_left_it(shell: Shell) -> None:
    """A look's choice, a step into its row in For You, reaches its session's inbox as an answer.

    Joel answers it where it is, rather than in a session that's moved on (2026-11-11), and the
    session writes it resolved; once the node takes the answer, it waits no longer.
    """
    looks = STATE / "pi/agentic-harness.pi/looks"
    looks.mkdir(parents=True, exist_ok=True)
    look = looks / "asking.json"
    # It came just now, since one three days old goes quiet (launcher/Looks.js).
    came = datetime.now(UTC).strftime("%Y-%m-%dT%H:%M:%SZ")
    launcher_on_niri.laid_whole(
        look,
        json.dumps(
            {
                "v": 1,
                "id": "asking",
                "title": "Asking Look",
                "target": "/etc/hostname",
                "kind": "file",
                "state": "waiting",
                "at": came,
                "address": "LISTEN",
                "ask": "Say whether it reads right.",
                "choices": [{"value": "reads-right", "label": "Reads Right"}],
            }
        ),
    )
    inbox = STEER / "LISTEN"
    try:
        in_interest(shell)
        shell.launcher_until(lambda shown: "To Look At" in shown["rows"])
        shell.down_to("To Look At")
        shell.step_in()
        shell.launcher_until(lambda shown: "Asking Look" in shown["rows"])
        shell.down_to("Asking Look")
        # Return opens a look, so its acts are stepped into as any row's are.
        shell.step_in("ctrl-bracketright")
        shell.launcher_until(lambda shown: "Reads Right" in shown["rows"])
        shell.normal()
        shell.down_to("Reads Right")
        # Stepping into the look was the deliberate act, so one Return answers, with no line
        # and no ask (modules/keys/language.toml's answer, VKCF3Z 2026-11-12).
        shell.send_key("ret")
        deadline = time.monotonic() + 10
        while not (told := answers(inbox)):
            shown = shell.showing()
            assert time.monotonic() < deadline, (
                "no answer reached the session's inbox",
                shown["command"],
                shown["question"],
                shown["returned"],
            )
            time.sleep(0.1)
        said = json.loads(told[0].read_text())
        assert (said["act"], said["look"], said["value"], said["from"]) == (
            "answer",
            "asking",
            "reads-right",
            "joel",
        ), said
        shell.close_launcher()
        # The node took it, so it has left what waits for History, saying the answer, though its
        # file waits until the session writes it resolved (VKCF3Z, 2026-11-12).
        in_interest(shell)
        shell.launcher_until(
            lambda shown: "To Look At" not in shown["rows"], timeout=timedelta(seconds=5)
        )
        shell.close_launcher()
        in_for_you(shell)
        shell.down_to("History")
        shell.step_in()
        shell.launcher_until(lambda shown: "Asking Look" in shown["rows"])
        shell.down_to("Asking Look")
        side = shell.showing()["selected"]["side"]
        assert re.fullmatch(r"answered Reads Right .+", side), shell.showing()
        shell.close_launcher()
    finally:
        look.unlink()
        for one in answers(inbox):
            one.unlink()


def answers(inbox: Path) -> list[Path]:
    """Give the steers in an inbox that answer a look."""
    return [
        one for one in inbox.glob("*.json") if json.loads(one.read_text()).get("act") == "answer"
    ]


def test_a_rooms_file_look_opens_a_copy_of_its_words_written_here(shell: Shell) -> None:
    """A room's file look whose want carries its words opens a copy of them, written here.

    A cell on a room put a document on Joel's list with choices, and its row on his laptop
    held the choices with nothing to read them against, since the room's path names nothing
    here (WCJQSG, 2026-12-10). The want carries the file's words now, and Open writes them
    to a file in the shell's runtime folder, named from the look's id alone, and opens
    that; opening it answers nothing, so its choices still wait on him. Its drawer says a
    copy opens, and Open pressed again opens it again: the copy was opened only as its
    write was said, and nothing is said of words already written (#9420's round). Being
    markdown it's read by the reader's own program, never by what opens a file of its
    ending: the desktop reads a file's first bytes too, and took one for a picture.
    """
    since = datetime.now(UTC).isoformat(timespec="milliseconds").replace("+00:00", "Z")
    words = "# Two Replies\n\n\tFirst: yes.\nSecond: not yet.\n"
    path = "/home/room/replies.md"
    look = {"kind": "file", "title": "Two Replies", "target": path, "text": words}
    choices = [{"value": "post", "label": "Post Both"}, {"value": "hold", "label": "Hold Them"}]
    wants = {
        "kind": "approval",
        "since": since,
        "said": "Look: Two Replies",
        "asked": f"Two replies wait on your yes.\nOpen: {path}",
        "ask": {"look": look, "choices": choices},
    }
    lay("FILER", "Filing Quest", {"state": "listening", "busy": False, "wants": wants})
    inbox = STEER / "FILER"
    before = opened_before()
    copies: list[Path] = []
    try:
        on_a_looks_open(shell, None, "Two Replies", "a copy of its file, written here")
        shell.send_key("ret")
        asked = opened_since(before)
        assert [one.partition(":")[0] for one in asked] == ["reader"], (
            f"a room's markdown opened by other than the reader's own program: {asked}"
        )
        copies = [Path(one.removeprefix("reader:")) for one in asked]
        runtime = Path(os.environ["XDG_RUNTIME_DIR"])
        assert [one.parent for one in copies] == [runtime], (
            f"a room's file look opened other than one file of the shell's own: {copies}"
        )
        named = copies[0].name
        assert re.fullmatch(r"quickshell-look-want-FILER-approval-[0-9TZ.-]+\.md", named), (
            f"the copy of a room's file is named other than from its look's id: {named}"
        )
        written = copies[0].read_text()
        assert written == words, f"the copy of a room's file reads {written!r}, not {words!r}"
        # Still waiting with its choices is that it was answered nothing: its walk ends on
        # a look in Needs You that offers Post Both.
        shell.launcher_closed()
        once = opened_before()
        on_a_looks_open(shell, None, "Two Replies", "a copy of its file, written here")
        assert "Post Both" in shell.showing()["rows"], shell.showing()["rows"]
        shell.send_key("ret")
        again = opened_since(once)
        assert again == [f"reader:{copies[0]}"], (
            f"Open pressed again on a room's file look opened {again}, not its copy again"
        )
        assert not answers(inbox), f"opening a look with choices answered it: {answers(inbox)}"
    finally:
        (PRESENCE / "filer.json").unlink(missing_ok=True)
        for one in copies:
            one.unlink(missing_ok=True)
        shell.close_launcher()
        left_the_node("s-filer")


def on_a_looks_open(shell: Shell, group: str | None, title: str, opens: str) -> None:
    """Walk For You to the look `title` and rest on its Open, among its acts.

    A look that asks nothing back stands under `group` in Might Interest You. One a
    session raised with choices holds that session up, so it stands in Needs You by its
    own title, under no group, and `group` is None. On the way its drawer says `opens`
    of what its Open opens.
    """
    if group is None:
        in_needs(shell)
    else:
        in_interest(shell)
        shell.launcher_until(lambda shown: group in shown["rows"])
        shell.down_to(group)
        shell.step_in()
    shell.launcher_until(lambda shown: title in shown["rows"])
    shell.down_to(title)
    shell.launcher_until(
        lambda shown: (
            opens
            in [
                str(value).replace("\xa0", " ")
                for value in (shown["drawer"] or {}).get("values", [])
            ]
        )
    )
    shell.step_in("ctrl-bracketright")
    shell.launcher_until(lambda shown: "Open" in shown["rows"])
    shell.normal()
    shell.down_to("Open")


def steers(address: str) -> set[Path]:
    """Give every steer in a session's inbox, made where it has none yet."""
    inbox = STEER / address
    inbox.mkdir(parents=True, exist_ok=True)
    return set(inbox.glob("*.json"))


def wanting_since(shell: Shell, address: str) -> str | None:
    """Give since when the shell holds the session at `address` wanting him, None if not."""
    asked = f"qs -p {shell.folder} ipc call pi wanting {address}"
    return cast("str | None", json.loads(shell.as_account(asked)))


def heard_wanting(shell: Shell, addresses: Collection[str], since: str) -> None:
    """Wait until the shell holds each session of `addresses` wanting him since `since`.

    A case that lays sessions wanting looks waits here before it opens the launcher: the
    node tells a watch no more than once a second, so its sessions came in the one telling
    that took the case before's as many, To Read's count stood as it was, and For You,
    stepped into before that telling, listed that case's looks for as long as nothing else
    moved (five gates and a round of the net's on 10 December, the wait for a case's rows
    running out). It asks the shell for each session's own want: a count of its sortings
    moved on any telling, one of the case before's going alone among them (#9481's round).
    """
    deadline = time.monotonic() + launcher_on_niri.WAITING.total_seconds()
    while late := [one for one in addresses if wanting_since(shell, one) != since]:
        assert time.monotonic() < deadline, f"the shell never heard {late} wanting since {since}"
        time.sleep(launcher_on_niri.POLL)


def showings_laid(
    shell: Shell, words: str, shown: dict[str, str] | None = None
) -> tuple[Path, Path]:
    """Lay two sessions that each want a look at a room's file of `words`, heard by the shell.

    Gives where the first's copy and the second's go, in the shell's runtime folder. A
    case after another's gives `shown` of its own, each session's address and its look's
    title, so a row it waits for is one it laid. It returns once the shell has heard them
    (heard_wanting), and takes them away again where it never does, as its callers lay
    before the try that would.
    """
    shown = shown or {"SHOWER": "First Showing", "SHOWN2": "Second Showing"}
    since = datetime.now(UTC).isoformat(timespec="milliseconds").replace("+00:00", "Z")
    for address, title in shown.items():
        look = {"kind": "file", "title": title, "target": "/home/room/notes.txt", "text": words}
        wants = {
            "kind": "approval",
            "since": since,
            "said": f"Look: {title}",
            "asked": "Open: /home/room/notes.txt",
            "ask": {"look": look, "choices": [{"value": "seen", "label": "Just See"}]},
        }
        lay(address, f"{title} Quest", {"state": "listening", "busy": False, "wants": wants})
    runtime = Path(os.environ["XDG_RUNTIME_DIR"])
    stamp = since.replace(":", "-")
    first, second = (
        runtime / f"quickshell-look-want-{address}-approval-{stamp}.txt" for address in shown
    )
    try:
        heard_wanting(shell, shown, since)
    except AssertionError:
        showings_gone(shell, first, second)
        raise
    return first, second


def shower_of(copy: Path) -> str:
    """Give the address of the session whose look's copy this is, which its name carries."""
    return copy.name.split("-")[3]


def showings_gone(shell: Shell, first: Path, second: Path) -> None:
    """Take the two showings' sessions and their copies away, the launcher closed."""
    for copy in (first, second):
        (PRESENCE / f"{shower_of(copy).lower()}.json").unlink(missing_ok=True)
        if copy.is_dir():
            copy.rmdir()
        copy.unlink(missing_ok=True)
    shell.close_launcher()
    for copy in (first, second):
        left_the_node(f"s-{shower_of(copy).lower()}")


def test_a_rooms_file_look_whose_copy_cant_be_written_opens_and_answers_nothing(
    shell: Shell,
) -> None:
    """A room's file look whose copy couldn't be written opens nothing, and isn't seen.

    One that only shows him its file was answered as seen the moment Open was pressed,
    whatever became of the write: its session was told he read words that never reached
    his screen (#9420's round). He reads that nothing opened at once: left for his next
    opening, a press that showed nothing said nothing, and the word lapsed a quarter hour
    on (#9430's round). Return on its Open keeps the launcher, its foot saying so, as
    does Return on its row; and asked from outside, the same Open is refused with the
    same why and nothing opens. No answer goes any of the three ways, and once the copy
    can be written its Open opens it and says he saw it, once. A second look carrying
    the same words opens a copy of its own: one writer kept for every copy wrote nothing
    for words it had just written, whatever the file's name.
    """
    words = "The same words, twice.\n"
    first, second = showings_laid(shell, words)
    # A folder where its copy goes is a file that can't be written.
    first.mkdir()
    steered = steers("SHOWER")
    before = opened_before()
    try:
        on_a_looks_open(shell, "To Read", "First Showing", "a copy of its file, written here")
        shell.send_key("ret")
        an_unwritten_copy_says_so_each_way(shell, "To Read", "First Showing")
        assert opened_before() == before, f"an unwritten copy opened {opened_before()}"
        assert steers("SHOWER") == steered, f"an unopened look was answered: {steers('SHOWER')}"
        first.rmdir()
        # Walked to again, it's still his to read, and by now an answer sent as the copy
        # failed would have reached the inbox: read once as the foot spoke, one still on
        # its way passed, and was then taken for the one its opening sends.
        on_a_looks_open(shell, "To Read", "First Showing", "a copy of its file, written here")
        assert steers("SHOWER") == steered, (
            f"a look whose copy opened nothing was answered since: {steers('SHOWER')}"
        )
        shell.send_key("ret")
        opened = opened_since(before)
        assert opened == [str(first)], (
            f"once its copy could be written, Open opened {opened}, not the copy {first}"
        )
        deadline = time.monotonic() + 10
        while steers("SHOWER") == steered:
            assert time.monotonic() < deadline, "a look whose copy opened was never said seen"
            time.sleep(0.1)
        shell.launcher_closed()
        # One answer, the opening's: one sent as a copy failed, come late, makes two.
        answered = steers("SHOWER") - steered
        assert len(answered) == 1, f"one Open that opened was answered {len(answered)} times"
        once = opened_before()
        on_a_looks_open(shell, "To Read", "Second Showing", "a copy of its file, written here")
        shell.send_key("ret")
        twice = opened_since(once)
        assert twice == [str(second)], (
            f"a second look carrying the same words opened {twice}, not its own copy {second}"
        )
        assert second.read_text() == words, f"the second copy reads {second.read_text()!r}"
        # Still one, a second look's opening later: read only as the first landed, an
        # answer a moment behind it went unseen (#9446's round).
        answered = steers("SHOWER") - steered
        assert len(answered) == 1, f"one Open that opened was answered {len(answered)} times since"
    finally:
        showings_gone(shell, first, second)


def test_a_selection_holding_a_look_whose_copy_cant_be_written_keeps_the_launcher(
    shell: Shell,
) -> None:
    """Return over a selection keeps the launcher where one of its looks opened nothing.

    Each row of a selection runs in turn, and one that went had its closing waiting on
    the next frame: it shut the launcher on the why another had just said, the press that
    showed nothing and said nothing again (#9446's round). The look whose copy writes
    opens it, the foot says why the other opened nothing, and the launcher keeps the keys.
    Here the look that opened nothing is the first laid, with a plain look among them.
    """
    shown = {"SHOWN3": "Third Showing", "SHOWN4": "Fourth Showing"}
    a_selections_stay_holds(shell, shown, "SHOWN3", "Plain Showing")


def test_a_selection_whose_other_look_cant_be_written_keeps_the_launcher_too(
    shell: Shell,
) -> None:
    """The same holds with the other of the two looks the one that opened nothing.

    The two run in the order the list holds them, so between this case and the one before
    the look that stays runs both before and after the look that goes: run after, the keys
    had been let go by then and were taken back a frame on (#9462's round).
    """
    shown = {"SHOWN5": "Fifth Showing", "SHOWN6": "Sixth Showing"}
    a_selections_stay_holds(shell, shown, "SHOWN6")


def test_return_over_two_looks_that_wait_for_the_launcher_to_go_opens_each(
    shell: Shell,
) -> None:
    """Return over a selection of two looks no want raised opens each, the launcher gone.

    A row that waits for the launcher to be gone was kept as the one row waiting, so the
    second of a selection's took the first's place: one opened, where the foot had said
    two did (#9481's round).
    """
    targets = {"Plain First": "/etc/hostname", "Plain Second": "/etc/hosts"}
    looks = [plain_look_laid(title, target) for title, target in targets.items()]
    before = opened_before()
    try:
        returned_over(shell, list(targets))
        shell.launcher_closed()
        opened = opened_all(before, len(targets))
        assert sorted(opened) == sorted(targets.values()), (
            f"two looks run once the launcher was gone opened {opened}, not {targets}"
        )
    finally:
        for look in looks:
            look.unlink(missing_ok=True)
        shell.close_launcher()


def plain_look_laid(title: str, target: str = "/etc/hostname") -> Path:
    """Lay a look no want raised and that asks nothing, which opens once the launcher is gone.

    Its id is its title's, so two laid together are two looks.
    """
    looks = STATE / "pi/agentic-harness.pi/looks"
    looks.mkdir(parents=True, exist_ok=True)
    named = title.lower().replace(" ", "-")
    look = looks / f"{named}.json"
    # It came just now, since one three days old goes quiet (launcher/Looks.js).
    came = datetime.now(UTC).strftime("%Y-%m-%dT%H:%M:%SZ")
    said = {"v": 1, "id": named, "title": title, "target": target, "kind": "file"}
    # It asks nothing, said as the harness says it, so it lies in To Read (Looks.js).
    said.update({"state": "waiting", "at": came, "address": "LISTEN", "asks": False})
    launcher_on_niri.laid_whole(look, json.dumps(said))
    return look


def returned_over(shell: Shell, titles: list[str]) -> list[str]:
    """Press Return over a selection of To Read's rows `titles`, which lie together there.

    Gives them as they lay there, first to last, read before the press.
    """
    if shell.showing()["held"][-1:] != ["To Read"]:
        in_interest(shell)
        shell.launcher_until(lambda shown: "To Read" in shown["rows"])
        shell.down_to("To Read")
        shell.step_in()
    shell.launcher_until(lambda shown: all(title in shown["rows"] for title in titles))
    rows = shell.showing()["rows"]
    ends = sorted(titles, key=rows.index)
    among = rows[rows.index(ends[0]) : rows.index(ends[-1]) + 1]
    assert sorted(among) == sorted(titles), f"other rows lie among {titles}: {rows}"
    shell.down_to(ends[0])
    shell.normal()
    shell.send_chars("v")
    shell.launcher_until(lambda shown: shown["mode"] == "visual")
    shell.down_to(ends[-1])
    shell.send_key("ret")
    return ends


def opened_among(before: list[str], wanted: str) -> None:
    """Wait until `wanted` is among the links asked to be opened since `before` was read."""
    deadline = time.monotonic() + launcher_on_niri.WAITING.total_seconds()
    while wanted not in (opened := opened_before()[len(before) :]):
        assert time.monotonic() < deadline, f"{wanted} was never asked to open, only {opened}"
        time.sleep(launcher_on_niri.POLL)


def opened_all(before: list[str], count: int) -> list[str]:
    """Give the links asked to be opened since `before` was read, once there are `count`."""
    deadline = time.monotonic() + launcher_on_niri.WAITING.total_seconds()
    while len(opened := opened_before()[len(before) :]) < count:
        assert time.monotonic() < deadline, f"only {opened} was asked to open, of {count}"
        time.sleep(launcher_on_niri.POLL)
    return opened


def a_selections_stay_holds(
    shell: Shell, shown: dict[str, str], unwritten: str, plain: str = ""
) -> None:
    """Return over two looks, that of session `unwritten` opening nothing, and see the stay hold.

    A look `plain` lies among them where named: raised by no want, it runs once the launcher
    is gone, and shut it outright on the why (#9462's round). The rows that go open and
    nothing more, the look that opened nothing is answered nothing, the keys are never let
    go, and the stay is that Return's alone: with the copy writable, Return over its row
    closes and opens it. That Return is over the one row, which is sure to be listed still,
    and the wait is for its copy among what opened: over the rows still listed, read once
    as they were leaving, a count of openings was met by another's (#9481's round).
    """
    titles = list(shown.values())
    copies = showings_laid(shell, "The same words, twice.\n", shown)
    blocked = next(copy for copy in copies if shower_of(copy) == unwritten)
    blocked.mkdir()
    look = plain_look_laid(plain) if plain else None
    wanted = [str(copy) for copy in copies if copy != blocked]
    wanted += ["/etc/hostname"] if plain else []
    told = steers(unwritten)
    before, mark = opened_before(), shell.mark()
    try:
        lain = returned_over(shell, [*titles, *([plain] if plain else [])])
        # As laid, so the look that stays runs first in one case and last in the
        # other: only For You's tie-break held that, and neither case said it.
        lying = [title for title in lain if title in titles]
        assert lying == titles, f"the looks lay {lying}, not as laid, {titles}"
        opened = opened_all(before, len(wanted))
        stays_up_saying(shell, UNWRITTEN)
        opened = opened_before()[len(before) :]
        assert sorted(opened) == sorted(wanted), (
            f"over a selection, the rows that go opened {opened}, not {wanted}"
        )
        assert steers(unwritten) == told, (
            f"a look that opened nothing was answered over a selection: {steers(unwritten)}"
        )
        let_go = [said for said in shell.said_since(mark)[0] if said == "let go of the keys"]
        assert not let_go, f"a Return that kept the launcher let go of the keys: {let_go}"
        blocked.rmdir()
        returned_over(shell, [shown[unwritten]])
        shell.launcher_closed()
        opened_among(before, str(blocked))
    finally:
        if look is not None:
            look.unlink(missing_ok=True)
        showings_gone(shell, *copies)


UNWRITTEN = "its file's copy couldn't be written here, so nothing opened"


def an_unwritten_copy_says_so_each_way(shell: Shell, group: str, title: str) -> None:
    """From a Return just pressed on its Open, see each way a copy unwritten is said.

    That Return keeps the launcher, as Return on the look's row does, and a walk from
    outside is refused, each with the same why.
    """
    stays_up_saying(shell, UNWRITTEN)
    shell.close_launcher()
    in_interest(shell)
    shell.launcher_until(lambda shown: group in shown["rows"])
    shell.down_to(group)
    shell.step_in()
    shell.launcher_until(lambda shown: title in shown["rows"])
    shell.down_to(title)
    shell.send_key("ret")
    stays_up_saying(shell, UNWRITTEN)
    shell.close_launcher()
    walked_open_of_an_unwritten_copy_is_refused(shell, title)


def stays_up_saying(shell: Shell, said: str) -> None:
    """See that the launcher stays up after a Return that did nothing, its foot saying `said`.

    The foot says it for a frame even where the launcher then shuts, so a key of his is
    sent after and must move the selection, which only a launcher that kept the keys does.
    """
    shell.launcher_until(lambda shown: shown["open"] and said in foot(shown))
    shown = shell.showing()
    pressed = (shown["selected"] or {}).get("name")
    others = [name for name in shown["rows"] if name != pressed]
    assert shown["open"], f"the launcher shut on a Return that did nothing: {shown}"
    assert others, f"no other row to move to after a Return that did nothing: {shown}"
    shell.down_to(others[0])
    shown = shell.showing()
    assert shown["open"], f"the launcher shut after a Return that did nothing: {shown}"


def walked_open_of_an_unwritten_copy_is_refused(shell: Shell, title: str) -> None:
    """Walk the Open of a look whose copy can't be written from outside: refused, saying why.

    Told only on the foot, the walk answered done for a look that opened nothing, its why
    dropped as a walk's tells are (#9430's round). Nothing opens to say it, since no press
    of his asked, and no word waits for his next opening.
    """
    waited = shell.showing()["toldWaiting"]
    steps = ["Now", "For You", INTEREST, "To Read", title, "Open"]
    asked = json.dumps({"steps": steps, "sure": True})
    did = json.loads(shell.as_account(shell.ipc("doing", shlex.quote(asked))))
    assert did.get("refused") == UNWRITTEN, (
        f"an Open walked from outside over a copy that can't be written was answered {did}"
    )
    shown = shell.showing()
    up = shown["open"] or shown["opening"]
    assert not up, f"a walked Open's refusal opened the launcher, saying {shown['saying']}"
    assert shown["toldWaiting"] == waited, (
        f"a walked Open's why waits for his next opening: {shown['toldWaiting']} words wait, "
        f"where {waited} did"
    )


# Two answers of his that reached nobody, as the agents daemon keeps them beside what it
# reopens (modules/agents/src/wants/kept/ungiven.rs), each by the title its ask said.
UNREACHED = STATE / "agents/answers-ungiven.json"
ENDED_ASK = "Ended Before It Heard"
SENT_ASK = "Sent and Never Seen"


def unreached_answers_laid() -> None:
    """Lay two answers that reached nobody where the daemon reads them, before it starts.

    It reads the file once, as it starts, and serves each entry as a record of kind
    answer-ungiven. One was let go as its session ended. The other was on its way, a why
    the daemon serves marked as one that may have arrived. Neither says what he answered:
    the daemon keeps that in no file, so each row says when he did.
    """
    answered = int((datetime.now(UTC) - timedelta(minutes=9)).timestamp() * 1000)
    whys = {
        ENDED_ASK: "its session ended",
        SENT_ASK: "it was on its way, and nothing says it arrived",
    }
    entries = [
        {
            "address": f"GONE{at}",
            "ask": {
                "address": f"GONE{at}",
                "title": title,
                "wants": "question",
                "since": "2026-12-15T12:00:00.000Z",
                "asked": f"Which door does {title.lower()} take?",
            },
            "answeredAt": answered + at,
            "answerRefused": why,
            "letGoAt": answered + 60_000 + at,
        }
        for at, (title, why) in enumerate(whys.items())
    ]
    UNREACHED.parent.mkdir(parents=True, exist_ok=True)
    UNREACHED.write_text(json.dumps({"answers": entries}))


def unreached_kept() -> list[Json]:
    """Give the answers that reached nobody as the daemon's file keeps them now."""
    return cast("list[Json]", json.loads(UNREACHED.read_text())["answers"])


def in_to_read_holding(shell: Shell, title: str) -> None:
    """Open the launcher in To Read, under Might Interest You, once it holds the row `title`."""
    in_interest(shell)
    shell.launcher_until(lambda shown: "To Read" in shown["rows"])
    shell.down_to("To Read")
    shell.step_in()
    shell.launcher_until(lambda shown: title in shown["rows"])


def rested_on_unreached(shell: Shell, title: str, ending: str, heading: str) -> Json:
    """Rest on the unreached answer `title` in To Read and give its row as selected.

    Its side ends on `ending` and its drawer says why under `heading`.
    """
    shell.down_to(title)
    shell.launcher_until(
        lambda shown: (
            (shown["selected"] or {}).get("name") == title
            and shown["drawer"]["shown"]
            and heading in shown["drawer"]["facts"]
        )
    )
    row = cast("Json", shell.showing()["selected"])
    side = str(row["side"]).replace("\xa0", " ")
    assert side.startswith("you answered "), f"{title}'s row says {side!r} at its side"
    assert side.endswith(f" \u00b7 {ending}"), f"{title}'s row says {side!r} at its side"
    return row


def unreached_standing(shown: Json) -> list[str]:
    """Give the unreached answers the launcher shows as still there, by name.

    A row that leaves under his cursor stays where it was, dimmed, until he steps away, so
    a cleared one is still among the rows, and only what each row is says it went.
    """
    ours = (ENDED_ASK, SENT_ASK)
    pairs = zip(shown["rows"], shown["things"], strict=False)
    return [name for name, one in pairs if name in ours and not one["gone"]]


def test_an_answer_that_reached_nobody_is_read_in_to_read_and_cleared_by_return(
    shell: Shell,
) -> None:
    """An answer that reached nobody is a row to read, and Return clears it at the daemon.

    The agents daemon serves each such answer as a record with no row of its own, and until
    core#14340 no shell drew one: he had answered, it reached nobody, and only the journal
    knew. Each is a row under To Read in Might Interest You, by the title its ask said. It
    asks nothing, so Needs You holds none. One the daemon marks as on its way says it may
    not have arrived, on its row and over its why. Return clears the row he rests on by
    asking the daemon, which writes its file before it answers; the other stands. The
    cleared row dims where it is, and is gone once To Read is stepped into again.
    """
    since = shell.mark()
    try:
        in_needs(shell)
        rows = shell.showing()["rows"]
        assert ENDED_ASK not in rows, f"Needs You holds an answer that asks nothing: {rows}"
        assert SENT_ASK not in rows, f"Needs You holds an answer that asks nothing: {rows}"
        shell.close_launcher()
        in_to_read_holding(shell, ENDED_ASK)
        rested_on_unreached(
            shell, SENT_ASK, "it may not have arrived", "Why It May Not Have Arrived"
        )
        row = rested_on_unreached(shell, ENDED_ASK, "it reached nobody", "Why It Reached Nobody")
        assert row["verb"] == "clear", f"Return on an unreached answer says {row['verb']!r}"
        shell.send_key("ret")
        shell.launcher_until(lambda shown: unreached_standing(shown) == [SENT_ASK])
        kept = [one["ask"]["title"] for one in json.loads(UNREACHED.read_text())["answers"]]
        assert kept == [SENT_ASK], f"the daemon still keeps {kept} once one was cleared"
        journal_says(
            shell,
            since,
            "answers of his that reached nobody, shown as a row: 2; cleared by him: 1",
        )
        shell.close_launcher()
        in_to_read_holding(shell, SENT_ASK)
        rows = shell.showing()["rows"]
        assert ENDED_ASK not in rows, f"a cleared answer is under To Read again: {rows}"
    finally:
        shell.close_launcher()


def talks(inbox: Path) -> list[Path]:
    """Give the steers in an inbox that told the session what the disk guard says."""
    return [
        one
        for one in inbox.glob("*.json")
        if "The disk guard says" in str(json.loads(one.read_text()).get("text", ""))
    ]


def made_by_agents(shell: Shell) -> int:
    """Give how many rows Agents has made since the shell started."""
    return shell.rows_made("agents")


def made_untold(shell: Shell) -> int:
    """Give how many rows Agents has made but as a telling of its daemon's was taken.

    Those a telling made are no key's (Provider.qml's `told`), and a count past the rows the
    shell names (launcher_on_niri's LATELY_KEPT) can leave them out no other way. Read in
    one answer of the shell's, so no row made between two reads is counted on one side only.
    """
    made = shell.made()
    return int(made["rows"]["agents"]) - int(made["told"]["agents"])


def made_but_measures(shell: Shell, before: int) -> list[str]:
    """Give the rows Agents made after it had made `before`, but its top's MEASURED parts.

    Each whole, marked shut or walked, as the shell names it. Every other row is given,
    whether a key made it or a telling did, which a count less those told would not give.
    """
    made = shell.rows_made_since("agents", before)
    return [row for row in made if row.split(" ")[0] not in MEASURED]


def listed_nowhere(shell: Shell, address: str, title: str, since: str) -> None:
    """Find no row for a look that asks nothing and would only show him its session's terminal.

    Such a row opened nothing it reported, only a window that said nothing of why he was
    there, so it is no row (LookStands.js's openable): it stands in neither Needs You nor
    To Read, and the shell tells its session nothing. The shell holds its session wanting
    him since the look was laid, so the look was heard and left off, not still on its way.
    """
    told = steers(address)
    assert wanting_since(shell, address) == since, (
        f"{address}'s want isn't held as laid, so its look's absence shows nothing"
    )
    in_needs(shell)
    rows = shell.showing()["rows"]
    assert title not in rows, f"a look that only shows a terminal stands in Needs You: {rows}"
    shell.close_launcher()
    # Stepped into, Might Interest You lists what it holds, and it may hold nothing: the
    # looks that ask stand in Needs You, so no row is waited for here.
    in_interest(shell)
    if "To Read" in shell.showing()["rows"]:
        shell.down_to("To Read")
        shell.step_in()
    rows = shell.showing()["rows"]
    assert title not in rows, f"a look that only shows a terminal is listed to read: {rows}"
    assert steers(address) == told, (
        f"a look left off the list told its session: {steers(address) - told}"
    )
    shell.close_launcher()


def picked_by_a_return_of_its_own(shell: Shell, address: str, title: str) -> None:
    """Step in to an asking look at Return, and answer it only by a Return past that one.

    The step in lands on the look's row, so the same Return doubled does nothing (the
    launcher's landedJustNow, which arming.qml holds Arming.js to); once the landing is no
    longer fresh, Return on the answer rested on is a press of its own, and answers.
    """
    told = steers(address)
    in_needs(shell)
    shell.launcher_until(lambda shown: title in shown["rows"])
    shell.down_to(title)
    shell.send_key("ret")
    shell.launcher_until(lambda shown: "Go Ahead" in shown["rows"] and not shown["landedFresh"])
    rested = (shell.showing()["selected"] or {}).get("name")
    assert rested == "Go Ahead", f"Return on {title} rested on {rested}"
    assert steers(address) == told, f"stepping in to {title} answered it: {steers(address) - told}"
    shell.send_key("ret")
    shell.launcher_until(lambda _: len(steers(address) - told) > 0)
    answered = [json.loads(one.read_text()) for one in steers(address) - told]
    assert [(one.get("act"), one.get("value"), one.get("from")) for one in answered] == [
        ("answer", "yes", "joel")
    ], f"a second Return on {title}'s first answer told its session {answered}"
    shell.close_launcher()


def test_return_on_a_look_that_asks_rests_on_its_answers_its_go_to_keeping_the_launcher(
    shell: Shell,
) -> None:
    """Return on a look that waits on his pick lands on its answers; its Open keeps the launcher.

    A look a session raises with choices of its own waits on a pick, so Return on its row
    steps in and rests on its first answer, its Open, here Go To, the row after them:
    Return there opened it time after time and answered nothing, the row standing still
    (Joel, 11 December:
    "i visit this, 20 times, and it doesn't go away"). That act leads to its session, and
    being a want's runs at once, the launcher still up. A session laid here runs in no
    terminal the launcher can reach, so the foot says it wasn't opened; the Return that
    ran the act then shut the launcher a frame on, and the press showed nothing (#9446's
    round, mended over a stand-in by #9452, whose round asked for the press itself).
    The foot names the session pressed, so no word an earlier case left passes for it,
    and neither the step in nor a look that opened nothing answers. One that only shows
    him its session's terminal and asks nothing is listed nowhere (listed_nowhere).
    """
    since = datetime.now(UTC).isoformat(timespec="milliseconds").replace("+00:00", "Z")
    just_see = [{"value": "seen", "label": "Just See"}]
    either = [{"value": "yes", "label": "Go Ahead"}, {"value": "no", "label": "Hold Off"}]
    laid = (("ROOMER", "Room Terminal"), ("ROOMR3", "Third Terminal"), ("ROOMR2", "Read Terminal"))
    for address, title in laid:
        wants = {
            "kind": "approval",
            "since": since,
            "said": f"Look: {title}",
            "asked": "Open: /home/room",
            "ask": {
                "look": {"kind": "terminal", "title": title, "target": "/home/room"},
                "choices": just_see if address == "ROOMR2" else either,
            },
        }
        lay(address, f"{title} Quest", {"state": "listening", "busy": False, "wants": wants})
    steered = steers("ROOMER")
    try:
        heard_wanting(shell, [address for address, _ in laid], since)
        # A look with choices holds its session up, so it stands in Needs You by its title.
        in_needs(shell)
        shell.launcher_until(lambda shown: "Room Terminal" in shown["rows"])
        shell.down_to("Room Terminal")
        pressed = (shell.showing()["selected"] or {}).get("name")
        assert pressed == "Room Terminal", f"Return would press {pressed}"
        shell.send_key("ret")
        shell.launcher_until(lambda shown: "Go Ahead" in shown["rows"])
        landed = shell.showing()
        rested = (landed["selected"] or {}).get("name")
        assert rested == "Go Ahead", f"Return on a look that asks rested on {rested}: {landed}"
        assert landed["rows"][:3] == ["Go Ahead", "Hold Off", "Go To"], (
            f"stepped into, a look's answers and its Go To lie {landed['rows']}"
        )
        assert steers("ROOMER") == steered, (
            f"Return on a look's row answered it: {steers('ROOMER') - steered}"
        )
        shell.down_to("Go To")
        # The step in landed on its row, so a Return this soon after it is taken for the
        # same one doubled and does nothing, whichever row it rests on by then.
        shell.launcher_until(lambda shown: not shown["landedFresh"])
        shell.send_key("ret")
        stays_up_saying(
            shell,
            "Room Terminal Quest not opened \u00b7 it runs in a terminal the launcher can't reach",
        )
        assert steers("ROOMER") == steered, (
            f"a look that opened nothing was answered: {steers('ROOMER') - steered}"
        )
        shell.close_launcher()
        picked_by_a_return_of_its_own(shell, "ROOMR3", "Third Terminal")
        listed_nowhere(shell, "ROOMR2", "Read Terminal", since)
    finally:
        for address, _ in laid:
            (PRESENCE / f"{address.lower()}.json").unlink(missing_ok=True)
        shell.close_launcher()
        for address, _ in laid:
            left_the_node(f"s-{address.lower()}")


def landings_looked(shell: Shell) -> int:
    """Give how many records Agents has looked at since the shell started, its landings."""
    return int(json.loads(shell.as_account(shell.ipc("made")))["looked"]["agents"])


def sessions_sought(shell: Shell) -> int:
    """Give how many sessions Agents has looked through to find its landings' own."""
    return int(json.loads(shell.as_account(shell.ipc("made")))["sought"]["agents"])


def made_since(shell: Shell, before: int) -> list[str]:
    """Give the keys of the rows Agents made after it had made `before`, oldest first."""
    return shell.made_since("agents", before)


def made_lately(shell: Shell) -> str:
    """Say the last rows Agents made, each marked shut or walked as the launcher was then."""
    return shell.made_lately("agents")


def sortings_taken(shell: Shell) -> int:
    """Give how many sortings of pi's sessions the shell has taken, each a change it heard."""
    sorts = f"qs -p {shell.folder} ipc call pi sorts"
    return int(json.loads(shell.as_account(sorts))["taken"])


def test_a_shut_launcher_makes_no_agents_rows_as_a_session_comes_and_lands(shell: Shell) -> None:
    """Shut, a session arriving with a landing makes no row of Agents'; opened, it's found.

    Joel's shut launcher made 312 of Agents' rows in 240 s that nobody saw, and each burst is
    what his openings wait behind (2026-11-10). Shut, the shell watches only what home's row
    says of the agents, so a cell's row is made as its name is typed or its list stepped into.
    """
    shell.launcher_closed()
    # Warming makes Landed's rows shut, so it's waited out, outside this count.
    launcher_on_niri.warmed(shell)
    made_settled(shell)
    before = made_by_agents(shell)
    landing = {"at": datetime.now(UTC).isoformat(), "ref": "core.nix#2141", "what": "Arrived"}
    arrived_shut(
        shell,
        lambda: lay(
            "ARRIVE", "Arriving Quest", {"state": "listening", "busy": False, "landings": [landing]}
        ),
    )
    made = made_by_agents(shell) - before
    assert made == 0, (
        f"the shut launcher made {made} of Agents' rows as a session arrived: {made_lately(shell)}"
    )
    in_agents(shell)
    shell.type_in("arriving quest", selecting="Arriving Quest")
    shell.close_launcher()
    in_agents(shell)
    shell.down_to("Landed")
    shell.step_in()
    shell.launcher_until(lambda shown: "Arrived" in shown["rows"])


def arrived_shut(shell: Shell, arrive: Callable[[], None]) -> None:
    """Have a session arrive with the launcher shut, and wait until the shell has heard all of it.

    It's heard twice, once as pi's source sorts it in and once in the line the agents daemon tells
    Agents of it at once, its row new (daemon-serve's serve.rs), in either order. Counted after
    the first alone, a loaded run counted the rows the line made only as it fell first (#4090).
    """
    taken, lines = sortings_taken(shell), agents_lines(shell)
    arrive()
    deadline = time.monotonic() + 10
    while sortings_taken(shell) == taken or agents_lines(shell) == lines:
        assert time.monotonic() < deadline, (
            f"the shell took {sortings_taken(shell) - taken} sortings and heard"
            f" {agents_lines(shell) - lines} of Agents' lines as a session arrived"
        )
        time.sleep(0.1)
    made_settled(shell)


def rows_answer(said: Json) -> Json:
    """Give what the agents daemon answers an ask of its own, asked over its socket."""
    with socket.socket(socket.AF_UNIX) as rows:
        rows.settimeout(10)
        rows.connect(str(ROWS))
        rows.sendall(json.dumps({"id": 1, **said}).encode() + b"\n")
        answer = json.loads(rows.makefile().readline())
    answer.pop("id", None)
    return cast("Json", answer)


def agents_lines(shell: Shell) -> int:
    """Give how many lines the shell has read of the agents daemon."""
    return int(json.loads(shell.as_account(shell.ipc("linesHeard")))["agents"])


def daemon_says(said: str) -> None:
    """Wait until the agents daemon tells a watch of its own, told at once, what home says."""
    with socket.socket(socket.AF_UNIX) as rows:
        rows.settimeout(10)
        rows.connect(str(ROWS))
        rows.sendall(b'{"id": 1, "ask": "watch", "kind": "summary", "place": "mycelium"}\n')
        lines = rows.makefile()
        while True:
            told = json.loads(lines.readline())
            records = told.get("records", told.get("changed", []))
            if any(said in record["summary"]["said"] for record in records):
                return


def test_a_shut_launcher_hears_agents_rows_once_a_pace_and_opening_is_told_at_once(
    shell: Shell,
) -> None:
    """Shut, a change to how the cells stand isn't told the shell at once; opened, it is.

    A spend side ticking or a session turning to listen moved a row about every three seconds,
    each line waking Joel's shut shell for nothing it showed (RO9YDD, 21 lines in 60 s on
    2026-11-11), so the shut launcher paces its watches at ten seconds: the one record home's
    row says, and the rows For You reads. A cell here turns to work, which moves both.
    """
    shell.launcher_closed()
    listening = laid_record("LISTEN")
    before = agents_lines(shell)
    try:
        at = datetime.now(UTC).isoformat()
        laid_whole("LISTEN", {**listening, "busy": True, "state": "busy", "at": at})
        daemon_says("2 of ")
        # The span measured, for a line told at once to reach the shell, not a wait for it.
        time.sleep(1)
        heard = agents_lines(shell) - before
        assert heard == 0, f"the shut shell heard {heard} lines of the agents within a second"
        shell.as_account(shell.ipc("toggle"))
        shell.launcher_ready()
        shell.launcher_until(
            lambda shown: "2 of " in agents_at_home(shell) and bool(shown["open"]),
            timedelta(seconds=5),
        )
    finally:
        laid_whole("LISTEN", {**listening, "at": datetime.now(UTC).isoformat()})
        daemon_says("1 of ")
        shell.close_launcher()


def shells_day() -> str:
    """Give the day it is by the clock and zone the shell reads, which are this run's own."""
    return datetime.now().astimezone().date().isoformat()


def stepped_out_of_now(shell: Shell) -> tuple[Any, int, str]:
    """Step out of Now by -, home read first, and give what the step held and made.

    What stepHolding says of the step, how many of Agents' rows were made from the step to
    the turns after it, and the rows made lately, for an assertion to say.
    """
    shell.launcher_closed()
    # Home read first, as Joel's had been, so what's counted is the step's alone, whichever
    # cases ran before this one.
    shell.as_account(shell.ipc("toggle"))
    shell.launcher_ready()
    made_settled(shell)
    shell.close_launcher()
    shell.as_account(shell.ipc("collection", "on"))
    shell.launcher_ready()
    shell.launcher_until(lambda shown: shown["held"] == ["now"] and "For You" in shown["rows"])
    made_settled(shell)
    before = made_by_agents(shell)
    shell.normal()
    shell.send_chars("-")
    shell.launcher_until(lambda shown: not shown["held"])
    holding = json.loads(shell.as_account(shell.ipc("laidOut")))["stepHolding"]
    made_settled(shell)
    after = made_by_agents(shell) - before
    lately = made_lately(shell)
    shell.close_launcher()
    return holding, after, lately


def test_a_step_out_of_now_makes_none_of_agents_rows_as_home_is_held(shell: Shell) -> None:
    """- out of Now, opened by its chord, makes none of Agents' rows as home is held.

    Joel's - out of Now held 72, 53 and 47 ms, Agents making 6 rows within each, where every
    other step out held 2 to 4 ms with none (his journal, 2026-11-21 13:13). Home names what
    Agents holds from the daemon's rows, never from rows made of them, so a row made as it's held
    is made for nobody (Y2YBTS, 2026-11-21 [8c306245]). The step's line counts them, as
    stepHolding says.

    Agents' Landed and Recent rows word the day, so a day that turns while Now is held has the
    step make both again, rightly: a run that crossed midnight counted those two (2026-12-14).
    A measure the day turned under says nothing of the step, so it is taken once more, which
    no second midnight can meet; the day is read on both sides of it, so this waits on no clock.
    """
    day = shells_day()
    holding, after, lately = stepped_out_of_now(shell)
    if shells_day() != day:
        holding, after, lately = stepped_out_of_now(shell)
    assert holding is not None, "- out of Now counted nothing as it held"
    made = holding["rows"].get("agents", 0)
    assert made == 0, f"- out of Now made {made} of Agents' rows as it held: {lately}"
    # Nor in the turns after, where a remake put off from the step's hold would land.
    assert after == 0, f"- out of Now made {after} of Agents' rows after it held: {lately}"


def test_sessions_to_reopen_in_for_you_follows_what_is_to_reopen_as_now_is_held(
    shell: Shell,
) -> None:
    """For You's Sessions to Reopen changes as what's to reopen does, while Now is held.

    Now is the source named "on" (home.nix), and Agents reads Sessions to Reopen there. Asked
    for as "now", it was never found, and the row For You drew stood as it was last made at
    home or in Agents.
    """
    in_needs(shell)
    shell.launcher_until(lambda shown: "Sessions to Reopen" in shown["rows"])
    shell.down_to("Sessions to Reopen")
    before = shell.showing()["selected"]["side"]
    kept = RESTORE.read_text()
    said = json.loads(kept)
    said["sessions"].append(
        {
            "id": "01b4-tide",
            "address": "TIDERN",
            "title": "Tide Return",
            "cwd": str(KEPT),
            "lostAt": 1,
        }
    )
    try:
        RESTORE.write_text(json.dumps(said))
        shell.launcher_until(
            lambda shown: (
                shown["held"] == ["now", "For You", NEEDS]
                and (shown["selected"] or {}).get("name") == "Sessions to Reopen"
                and (shown["selected"] or {}).get("side") != before
            )
        )
    finally:
        RESTORE.write_text(kept)
        shell.close_launcher()


def test_a_session_landing_while_now_is_held_is_counted_in_landed_once_stepped_out(
    shell: Shell,
) -> None:
    """A landing heard while Now is held makes no Landed there, and - out of Now makes it.

    Agents keeps each of its own rows while what it's made from is as it was, and Now reads
    only Sessions to Reopen of them, so a part left out of what Landed is kept by would leave
    its count as it stood before the landing, for as long as nothing else it's made from
    changed.
    """
    # Not by opened(), whose first rows the sessions the cases before this one laid move.
    shell.as_account(shell.ipc("collection", "agents"))
    shell.launcher_ready()
    shell.launcher_until(lambda shown: shown["held"] == ["agents"] and "Landed" in shown["rows"])
    shell.down_to("Landed")
    before = shell.showing()["selected"]["side"]
    shell.close_launcher()
    shell.as_account(shell.ipc("collection", "on"))
    shell.launcher_ready()
    shell.launcher_until(lambda shown: shown["held"] == ["now"])
    landing = {"at": datetime.now(UTC).isoformat(), "ref": "core.nix#6037", "what": "Counted"}
    try:
        made = made_by_agents(shell)
        # Heard whole as one arriving shut is, though Now is held.
        arrived_shut(
            shell,
            lambda: lay("NOWLND", "Landed in Now", {"state": "listening", "landings": [landing]}),
        )
        in_now = made_since(shell, made)
        assert "agents:landed" not in in_now, f"Now made Landed as the landing came: {in_now}"
        made = made_by_agents(shell)
        shell.normal()
        shell.send_chars("-")
        shell.launcher_until(lambda shown: not shown["held"])
        made_settled(shell)
        at_home = made_since(shell, made)
        assert "agents:landed" in at_home, f"- out of Now made no Landed: {at_home}"
        shell.close_launcher()
        shell.as_account(shell.ipc("collection", "agents"))
        shell.launcher_ready()
        shell.launcher_until(
            lambda shown: shown["held"] == ["agents"] and "Landed" in shown["rows"]
        )
        shell.down_to("Landed")
        shell.launcher_until(lambda shown: (shown["selected"] or {}).get("side") != before)
    finally:
        shell.close_launcher()
        (PRESENCE / "nowlnd.json").unlink(missing_ok=True)


def made_settled(shell: Shell) -> None:
    """Wait until Agents has made no row for a while, the opening's work done."""
    shell.made_settled("agents")


@pytest.fixture
def shoot() -> Callable[[str], None]:
    """Give what pictures niri's screen as it stands, by name, into the folder SHOTS names.

    A run that asks for pictures sets SHOTS to the build's output, as `--apply` can, and
    SHOTS_SCALE to one of Joel's scales; a gate sets neither, and takes none.
    """

    def shot(name: str) -> None:
        folder = os.environ.get("SHOTS", "")
        if folder == "":
            return
        Path(folder).mkdir(exist_ok=True)
        # grim is the check's own, on its PATH, given a path the test made.
        subprocess.run(["grim", str(Path(folder) / f"{name}.png")], check=True)

    return shot


@pytest.fixture
def at_shots_scale(shell: Shell) -> Iterator[None]:
    """Hold niri's screen at SHOTS_SCALE through a case pictured there, then as it was."""
    scale = os.environ.get("SHOTS_SCALE", "")
    if not scale:
        yield
        return
    outputs = json.loads(shell.as_account("niri msg --json outputs"))
    try:
        scaled(shell, dict.fromkeys(outputs, scale))
        yield
    finally:
        scaled(shell, {name: output["logical"]["scale"] for name, output in outputs.items()})


@pytest.fixture(scope="module")
def said_over(shell: Shell) -> Iterator[str]:
    """Give the title of a window Super+S's line is said over, with the void standing at the top."""
    if os.environ.get("SHOTS_SCALE"):
        outputs = json.loads(shell.as_account("niri msg --json outputs"))
        scaled(shell, dict.fromkeys(outputs, os.environ["SHOTS_SCALE"]))
    lay("VOID", "Void Quest", {"state": "listening", "standsAtTop": {"name": "The Void"}})
    # Only that Agents has heard of the void, which leads Cells' rows, whatever else earlier
    # cases laid beside it.
    opened(shell)
    shell.step_in()
    shell.launcher_until(lambda shown: "The Void" in shown["rows"])
    shell.close_launcher()
    # A pi window's title as the windows daemon names it, without pi's letter leading it,
    # which its entries.rs drops and proves; this sandbox runs no windows daemon, so the
    # shell reads niri's title as it is.
    title = "Tune the launcher so it fits the way he works"
    window = shell.opened(title, app="kitty")
    # A window opened while a layer had the keys isn't always given them, as Joel's own is.
    shell.as_account(f"niri msg action focus-window --id {window['id']}")
    yield title
    shell.close(window)


def test_super_s_line_wraps_what_is_typed_and_sends_it_with_its_window(
    shell: Shell, said_over: str, shoot: Callable[[str], None]
) -> None:
    """Super+S's line wraps what's typed, keeps it put away, and sends it with its window.

    Talking to the void took over Joel's screen and lost his words to a switch (2026-11-12
    16:00), and its first line read as a badge with no room to type (2026-11-13 04:33). The
    line is the launcher's frame, centred on the screen, over his window: what's typed
    wraps as it grows, the void hears it, named quietly beside the window it's said over,
    which goes with the words, and Return keeps it up, saying they went (VKCF3Z, 2026-11-13
    [092d52ca]). What goes with them shows under a hairline before they're sent, a row each,
    and Ctrl+R * and Ctrl+R + attach the selection and the clipboard, as Vim's registers
    (Joel, 2026-11-12: "i often want to talk about what i'm looking at").
    """
    line = shell.ipc("line")
    words = (
        "is this the right fix for the cut title, or should the drawer give way first? "
        "it reads fine at rest but twitches while it reads on"
    )
    since = shell.mark()
    shell.as_account(line)
    shell.launcher_until(lambda shown: shown["line"]["keys"] and shown["line"]["hears"] == HEARS)
    # Under what's typed, the window it's said over, by its title, once niri has said it to
    # the shell; the foot names who hears it, in words rather than a stray name (VKCF3Z,
    # 2026-11-13 [00c78048]), and the realm it speaks to (Y2YBTS, 2026-12-17 [4c2abebf]).
    shell.launcher_until(
        lambda shown: [row["text"] for row in shown["line"]["attached"]] == [said_over]
    )
    about = shell.showing()["line"]["about"]
    assert about == HEARS, about
    # It says how long it took to reach the screen, held to Joel's 50 ms (VKCF3Z, e8b4139e).
    logging.getLogger(__name__).info(
        "the line was up %s ms after it was asked", line_was_up(shell, since)
    )
    shown = shell.showing()
    assert not shown["open"], shown
    assert shown["line"]["mode"] == "insert", shown["line"]
    # The launcher's frame, its top and its foot, so the two are one box in one place (Joel,
    # 2026-11-14 09:44: "i want them to feel like more of part of the same").
    framed = [shown["line"]["top"], shown["line"]["bottom"]]
    assert framed == [shown["card"]["top"], shown["card"]["foot"]], (shown["line"], shown["card"])
    assert_centred(shown["line"])
    # The empty field's hint stands on one line, as his first letters will, so his first key
    # moves nothing under it: one that wrapped held the window's row a line lower until then.
    assert shown["line"]["lines"] == 1, shown["line"]
    shoot("empty")
    shell.send_chars(words)
    # A sentence or two wraps at a whole word, never scrolling off its start.
    shell.launcher_until(
        lambda shown: shown["line"]["typed"] == words and shown["line"]["lines"] > 1
    )
    shoot("typed")
    # Escape gives normal, as the launcher's line does, and never puts it away.
    shell.send_key("esc")
    shell.launcher_until(lambda shown: shown["line"]["mode"] == "normal")
    assert shell.showing()["line"]["up"], shell.showing()["line"]
    # The chord again does, and once more gives his words back.
    shell.as_account(line)
    shell.launcher_until(lambda shown: not shown["line"]["up"])
    shell.as_account(line)
    shell.launcher_until(lambda shown: shown["line"]["keys"] and shown["line"]["typed"] == words)
    # Typing again where it left off, after the last letter, not on it as normal rested.
    assert shell.showing()["line"]["caret"] == len(words), shell.showing()["line"]
    # Ctrl+R * attaches what's selected and Ctrl+R + what's copied, each a row under the
    # window's, the line's words as they were.
    attach_both(shell, said_over)
    assert shell.showing()["line"]["typed"] == words, shell.showing()["line"]
    shoot("attached")
    # Return sends them, what's attached with them, and the line stays up saying whom they
    # wait on, attaching only its window again.
    shell.send_key("ret")
    shell.launcher_until(
        lambda shown: (
            shown["line"]["up"]
            and shown["line"]["typed"] == ""
            and shown["line"]["standing"] == "waiting on the void"
        )
    )
    inbox = STEER / "VOID"
    sent = reached(inbox, words)
    assert "\n\nAttached:\n- window: " in sent[0], sent
    assert sent[0].endswith(
        f"{said_over}\n- selection: the cut title\n- clipboard: twitches while it reads on"
    ), sent
    assert [row["kind"] for row in shell.showing()["line"]["attached"]] == ["window"]
    shoot("sent")
    times = re.findall(
        r"talk line: up (\d+) ms", shell.log.read_bytes()[since:].decode(errors="replace")
    )
    logging.getLogger(__name__).info("the line was up after %s ms each time", times)
    shell.as_account(line)
    shell.launcher_until(lambda shown: not shown["line"]["up"])


def assert_centred(line: dict[str, Any]) -> None:
    """Fail unless the line stands as far from the screen's foot as from its top, to a pixel.

    Joel, 2026-11-14 09:44: "does not have co-equal top and bottom margins"; VKCF3Z ruled it
    centred to the device pixel, an odd one going below (4643352a).
    """
    scale = float(os.environ.get("SHOTS_SCALE", "1"))
    above = round(line["top"] * scale)
    below = round((line["screen"] - line["bottom"]) * scale)
    assert below - above in {0, 1}, (above, below, line)


def line_was_up(shell: Shell, since: int) -> str:
    """Give how many milliseconds the line took to reach the screen, once it says."""
    deadline = time.monotonic() + 10
    while not (
        up := re.search(
            r"talk line: up (\d+) ms", shell.log.read_bytes()[since:].decode(errors="replace")
        )
    ):
        assert time.monotonic() < deadline, shell.tail()
        time.sleep(0.1)
    return up[1]


def reached(inbox: Path, words: str) -> list[str]:
    """Give what reached the inbox beginning with the words, once anything has."""
    deadline = time.monotonic() + 10
    while not (
        sent := [
            text
            for one in inbox.glob("*.json")
            if (text := str(json.loads(one.read_text()).get("text", ""))).startswith(words)
        ]
    ):
        assert time.monotonic() < deadline, "the line never reached the void's inbox"
        time.sleep(0.1)
    return sent


def attach_both(shell: Shell, said_over: str) -> None:
    """Select a title and copy a line, then attach each by its register, under the window."""
    # wl-copy stays behind to serve each, so it's given nothing to hold open.
    shell.as_account("printf %s 'the cut title' | wl-copy --primary > /dev/null 2>&1")
    shell.as_account("printf %s 'twitches while it reads on' | wl-copy > /dev/null 2>&1")
    shown = said_over
    attach(shell, "*", [("window", shown), ("selection", "the cut title")])
    attach(
        shell,
        "+",
        [
            ("window", shown),
            ("selection", "the cut title"),
            ("clipboard", "twitches while it reads on"),
        ],
    )


def attach(shell: Shell, register: str, rows: list[tuple[str, str]]) -> None:
    """Press Ctrl+R and the register until the line's attached rows are the rows given.

    A copy reaches the clipboard's history, and the shell from it, a moment after wl-copy
    returns, and a register attached while it's empty attaches nothing, so it's pressed again.
    """
    deadline = time.monotonic() + 10
    while True:
        shell.send_key("ctrl-r")
        shell.send_chars(register)
        try:
            shell.launcher_until(
                lambda shown: (
                    [(row["kind"], row["text"]) for row in shown["line"]["attached"]] == rows
                ),
                timedelta(seconds=1),
            )
        except AssertionError:
            assert time.monotonic() < deadline, shell.showing()["line"]
        else:
            return


def complete_take(shell: Shell, shoot: Callable[[str], None]) -> None:
    """Type : in Super+S's line, see its commands listed, and complete :take with Tab.

    Its : lists what it runs, under what's typed, as every other command line does, and Tab
    completes what's typed (Joel, 2026-11-14 16:25: "the void lacks any Ex command completion
    like other windows do"), all of it over the foot, and nothing chosen before Tab.
    """
    menu = ["take", "q[uit]"]
    shell.send_chars(":")
    shell.launcher_until(
        lambda shown: shown["line"]["menu"] == menu and shown["line"]["menuDrawn"] == len(menu)
    )
    listed = shell.showing()["line"]
    assert listed["menuEnds"] < listed["footAt"], listed
    assert listed["menuChosen"] == -1, listed
    shoot("commands")
    shell.send_chars("t")
    shell.launcher_until(lambda shown: shown["line"]["menu"] == menu[:1])
    shell.send_key("tab")
    shell.launcher_until(lambda shown: shown["line"]["command"] == "take")
    taken = shell.showing()["line"]
    assert taken["menuChosen"] == 0, taken
    shoot("completed")


def test_super_s_line_says_the_answer_and_takes_it_back_inside_itself(
    shell: Shell, said_over: str, shoot: Callable[[str], None]
) -> None:
    """Super+S's line says the answer in sent's place, and :take takes it back, inside itself.

    Its answer was a notice outside the line, which Joel found "fucking weird" (2026-11-13
    04:33): the answer takes sent's place under his words, where it went first, while the
    void can undo it the foot offers :take, and the void's undone reads taken back, all in
    the line, kept for its next opening (VKCF3Z, 2026-11-13 [092d52ca]). It follows the line
    the case before sent.
    """

    def steered(test: Callable[[str], bool]) -> str:
        """Give the words of the first steer in the void's inbox the test holds for."""
        deadline = time.monotonic() + 10
        while True:
            for one in sorted((STEER / "VOID").glob("*.json")):
                text = str(json.loads(one.read_text()).get("text", ""))
                if test(text):
                    return text
            assert time.monotonic() < deadline, "the void's inbox never had the words"
            time.sleep(0.1)

    def replied(asked: str, answer: str) -> None:
        """Lay the void's talk of these words as delivered now, then replied to, as pi does.

        pi names a talk by the id the line gave it as it was said, so the line knows it
        for the one it said however late the void answers.
        """
        replies = STEER / "VOID" / "replies"
        replies.mkdir(parents=True, exist_ok=True)
        now = datetime.now(UTC)
        ids = [
            str(steer.get("id", ""))
            for one in (STEER / "VOID").glob("*.json")
            if (steer := json.loads(one.read_text())).get("text") == asked
        ]
        named = ids[0] if ids and ids[0].startswith("talk-") else ""
        talk = named or f"talk-{int(now.timestamp() * 1000)}"
        lines = [
            {"stage": "delivered", "at": now.isoformat(), "session": "s-void", "from": "joel",
             "text": asked},
            {"stage": "replied", "at": now.isoformat(), "text": answer},
        ]  # fmt: skip
        laid = replies / f"{talk}.jsonl.tmp"
        laid.write_text("".join(json.dumps(line) + "\n" for line in lines))
        laid.rename(laid.with_suffix(""))

    line = shell.ipc("line")
    shell.as_account(line)
    shell.launcher_until(lambda shown: shown["line"]["keys"] and shown["line"]["talk"] == "sent")
    sent = steered(lambda text: "\n\nAttached:\n- window: " in text and said_over in text)
    # The answer takes sent's place, where it went first, its undo offered in the foot.
    undo = a_fixed_minute("04:58")
    replied(sent, f"\u2192 Ridge \u00b7 undo {undo}\nFiled under the cut title's fix.")
    shell.launcher_until(
        lambda shown: (
            shown["line"]["talk"] == "answered"
            and [":take", "take it back"] in shown["line"]["footKeys"]
        )
    )
    assert shell.showing()["line"]["standing"].startswith("\u2192 Ridge\n"), shell.showing()
    shoot("answered")
    # :take in normal tells the void to undo it, and its undone reads taken back, in the line.
    shell.send_key("esc")
    shell.launcher_until(lambda shown: shown["line"]["mode"] == "normal")
    complete_take(shell, shoot)
    shell.send_key("ret")
    shell.launcher_until(lambda shown: shown["line"]["talk"] == "taking")
    replied(steered(lambda text: text == "undo 04:58"), "undone")
    shell.launcher_until(lambda shown: shown["line"]["standing"] == "taken back")
    assert [":take", "take it back"] not in shell.showing()["line"]["footKeys"], shell.showing()
    shoot("taken")
    # Put away and opened again, the talk is still there, the field empty.
    shell.as_account(line)
    shell.launcher_until(lambda shown: not shown["line"]["up"])
    shell.as_account(line)
    shell.launcher_until(
        lambda shown: (
            shown["line"]["keys"]
            and shown["line"]["typed"] == ""
            and shown["line"]["standing"] == "taken back"
        )
    )
    shell.as_account(line)
    shell.launcher_until(lambda shown: not shown["line"]["up"])


def test_super_s_line_shows_every_answer_to_two_lines_and_whom_each_waits_on(
    shell: Shell, said_over: str, shoot: Callable[[str], None]
) -> None:
    """Two lines in a row each say whom they wait on, then every answer, a newer in place.

    Joel asked twice in a row and the line showed only the first answer, and not the one
    that superseded it (WCJQSG [cf8639ab], 2026-11-13 07:46). The void writes each event to
    its file as it happens (8GYNJ6 [a9490eb0]); the line reads it while it's up.
    """
    del said_over

    def asked(words: str, kept: str) -> None:
        """Say the words on the line, and lay the void's answer that your orchestrator has it."""
        a_fixed_minute(kept)
        shell.send_chars(words)
        # In the field before Return, since an empty field after it says nothing of a
        # Return that came before the letters landed.
        shell.launcher_until(lambda shown: shown["line"]["typed"] == words)
        shell.send_key("ret")
        shell.launcher_until(lambda shown: shown["line"]["typed"] == "")
        deadline = time.monotonic() + 10
        while not (
            sent := [
                text
                for one in sorted((STEER / "VOID").glob("*.json"))
                if (text := str(json.loads(one.read_text()).get("text", ""))).startswith(words)
            ]
        ):
            held = [one.name for one in sorted((STEER / "VOID").glob("*"))]
            assert time.monotonic() < deadline, (
                f"the void's inbox never had {words!r}: it held {held}, "
                f"the line {shell.showing()['line']}"
            )
            time.sleep(0.1)
        replies = STEER / "VOID" / "replies"
        replies.mkdir(parents=True, exist_ok=True)
        now = datetime.now(UTC)
        lines = [
            {"stage": "delivered", "at": now.isoformat(), "session": "s-void", "from": "joel",
             "text": sent[0]},
            {"stage": "replied", "at": now.isoformat(),
             "text": f"Your orchestrator has it \u00b7 undo {kept}"},
        ]  # fmt: skip
        laid = replies / f"talk-{int(now.timestamp() * 1000)}.jsonl.tmp"
        laid.write_text("".join(json.dumps(line) + "\n" for line in lines))
        laid.rename(laid.with_suffix(""))

    line = shell.ipc("line")
    shell.as_account(line)
    shell.launcher_until(lambda shown: shown["line"]["keys"])
    shell.launcher_until(lambda shown: shown["line"]["mode"] == "insert")
    # A key of another keymap first, as Shell.restart presses, since the line's first letter
    # was read by the last keymap and lost, leaving "ow is it going?". F24 does nothing here.
    subprocess.run(["wtype", "-k", "F24"], check=True)
    asked("how is it going?", "07:42")
    asked("what is being worked on?", "07:43")
    waiting = ["waiting on your orchestrator"] * 2
    shell.launcher_until(
        lambda shown: [talk["waiting"] for talk in shown["line"]["talks"][:2]] == waiting
    )
    shoot("waiting")
    day = datetime.now().astimezone().strftime("%Y-%m-%d")
    events = [
        {"line": f"{day} 07:42", "msg": "m1", "who": "your orchestrator", "event": "routed"},
        {"line": f"{day} 07:43", "msg": "m2", "who": "your orchestrator", "event": "routed"},
        {"line": f"{day} 07:42", "msg": "m3", "who": "your orchestrator",
         "event": "answered", "at": "07:44", "text": "Going well: eleven clean updates."},
        {"line": f"{day} 07:43", "msg": "m4", "who": "your orchestrator",
         "event": "answered", "at": "07:44", "text": "The cat's clips, and the void."},
        {"line": f"{day} 07:42", "msg": "m5", "supersedes": "m3", "who": "your orchestrator",
         "event": "answered", "at": "07:45", "text": "Going well: thirteen clean updates."},
    ]  # fmt: skip
    written = STATE / "void" / "answers.jsonl"
    written.parent.mkdir(parents=True, exist_ok=True)
    with written.open("a") as file:
        file.writelines(json.dumps(event) + "\n" for event in events)
    answered = [["The cat's clips, and the void."], ["Going well: thirteen clean updates."]]
    shell.launcher_until(
        lambda shown: [talk["answers"] for talk in shown["line"]["talks"][:2]] == answered
    )
    talks = shell.showing()["line"]["talks"]
    assert [talk["waiting"] for talk in talks[:2]] == ["", ""], talks
    # Its right says when he said it, the undo's time, however late the answer; who
    # answered stands beside the answer (WCJQSG [e05f6231]).
    assert [talk["by"] for talk in talks[:2]] == ["your orchestrator"] * 2, talks
    assert all(re.fullmatch(r"\d\d:\d\d", talk["side"]) for talk in talks[:2]), talks
    shoot("answered-twice")
    shell.as_account(line)
    shell.launcher_until(lambda shown: not shown["line"]["up"])


def on_the_void(shell: Shell) -> None:
    """Open Agents and rest on The Void, which leads Cells."""
    in_agents(shell)
    shell.step_in()
    shell.launcher_until(
        lambda shown: shown["held"] == ["agents", "Cells"] and "The Void" in shown["rows"]
    )
    shell.down_to("The Void")


def test_return_on_the_void_in_agents_opens_super_s_line_over_the_window_left(
    shell: Shell, said_over: str
) -> None:
    """Return on The Void in Agents opens Super+S's line, over the window the launcher left.

    The void is said to in one place, the line (QCXZEB, 2026-11-13 [ae5dfdb6], d): Talk to
    It, The Void's Return, puts the launcher away and brings the line up, its talk kept and
    the window under it attached, rather than asking in the launcher's own field.
    """
    on_the_void(shell)
    shell.send_key("ret")
    shell.launcher_until(
        lambda shown: not shown["open"] and shown["line"]["up"] and shown["line"]["keys"]
    )
    # Over the window the launcher went from, which goes with what's said.
    shell.launcher_until(
        lambda shown: [row["text"] for row in shown["line"]["attached"]] == [said_over]
    )
    # Its talks kept: the case before's newest answer.
    standing = shell.showing()["line"]["standing"]
    assert standing == "The cat's clips, and the void.", shell.showing()["line"]
    shell.as_account(shell.ipc("line"))
    shell.launcher_until(lambda shown: not shown["line"]["up"])


@pytest.mark.usefixtures("said_over")
def test_talk_to_the_voids_address_opens_super_s_line_as_its_talk_does(shell: Shell) -> None:
    """TalkTo and the void's address opens Super+S's line, the void's one place, as Talk does."""
    did = followed(shell, "talkTo", "void")
    assert did["done"], did
    shell.launcher_until(
        lambda shown: not shown["open"] and shown["line"]["up"] and shown["line"]["keys"]
    )
    shell.as_account(shell.ipc("line"))
    shell.launcher_until(lambda shown: not shown["line"]["up"])


def test_a_link_to_the_void_opens_nothing_over_the_launcher_and_its_line_drops_keys_at_first(
    shell: Shell,
) -> None:
    """A link to the void holds back as one to a session does, on Super+S's line.

    With the launcher up it opens nothing, and the line it opens from closed drops what's
    typed in its first moment (ISXEG8, 2026-11-15 [dd375f5e]).
    """
    # Agents holds the void by now, so its rows aren't those opened waits on.
    shell.as_account(shell.ipc("collection", "agents"))
    shell.launcher_ready()
    shell.launcher_until(lambda shown: shown["held"] == ["agents"])
    did = followed(shell, "talkTo", "void", quiet=False)
    assert did == {"done": False, "said": "the launcher is in use, so the link opened nothing"}
    assert not shell.showing()["line"]["up"], shell.showing()
    shell.close_launcher()
    # Typed past the quiet, every key is taken.
    assert typed_into_the_void(shell, late=True) == (0, LINK_KEYS)
    # Under load keys can land past the quiet however soon they're sent, so each try asks how
    # many it dropped: those are the first, and the rest are typed. Tries run under the same
    # load, so there are enough of them that one lands inside the 700 ms on a busy builder.
    for _ in range(LINK_TRIES):
        dropped, typed = typed_into_the_void(shell, late=False)
        assert typed == LINK_KEYS[dropped:], (dropped, typed)
        if dropped:
            return
    pytest.fail(f"no key landed inside the link's quiet in {LINK_TRIES} tries")


def typed_into_the_void(shell: Shell, *, late: bool) -> tuple[int, str]:
    """Open the void's line by a link and type LINK_KEYS, late or at once, and empty it again.

    It gives what typed_after_a_link does, of the line.
    """
    try:
        return typed_after_a_link(
            shell,
            "void",
            late=late,
            field=lambda shown: shown["line"],
            up=lambda line: bool(line["up"] and line["keys"]),
        )
    finally:
        try:
            # Past the quiet, so the key that empties the line isn't dropped as well, and the
            # cases after this one find it as they would.
            time.sleep(LINK_QUIET)
            shell.send_key("ctrl-u")
            shell.launcher_until(lambda shown: shown["line"]["typed"] == "")
        finally:
            shell.as_account(shell.ipc("line"))
            shell.launcher_until(lambda shown: not shown["line"]["up"])


def test_super_s_line_shows_every_line_still_open_after_a_restart_an_earlier_days_too(
    shell: Shell, shoot: Callable[[str], None]
) -> None:
    """After the shell restarts, every line still waiting or answered unseen shows first.

    Joel sent several lines, didn't wait for their answers, and after a switch restarted the
    shell the line showed none of them (WCJQSG [a2eb9575], 2026-11-13 18:05: "now going in
    shows me nothing"). The void keeps every talk and answer, so the line is made from what
    it keeps, and what he has seen is kept on disk: the two answered lines the case before
    showed stay after them, one still waiting and an answer from yesterday he hasn't seen
    come first.
    """
    replies = STEER / "VOID" / "replies"
    now = datetime.now(UTC)
    yesterday = now - timedelta(days=1)

    def kept(at: datetime, words: str, undo: str) -> None:
        """Lay a talk the void kept, said at `at` and taken by your orchestrator at `undo`."""
        a_fixed_minute(undo)
        lines = [
            {"stage": "delivered", "at": at.isoformat(), "session": "s-void", "from": "joel",
             "text": words},
            {"stage": "replied", "at": at.isoformat(),
             "text": f"Your orchestrator has it \u00b7 undo {undo}"},
        ]  # fmt: skip
        laid = replies / f"talk-{int(at.timestamp() * 1000)}.jsonl.tmp"
        laid.write_text("".join(json.dumps(line) + "\n" for line in lines))
        laid.rename(laid.with_suffix(""))

    kept(yesterday, "is the beacon fixed?", "09:05")
    kept(now, "move the windows back", "07:50")
    day = datetime.now().astimezone().strftime("%Y-%m-%d")
    before = yesterday.astimezone().strftime("%Y-%m-%d")
    events = [
        {"line": f"{before} 09:05", "msg": "y1", "who": "Ridge", "event": "routed"},
        {"line": f"{before} 09:05", "msg": "y2", "who": "Ridge", "event": "answered",
         "at": "09:20", "text": "Fixed, and merged."},
        {"line": f"{day} 07:50", "msg": "w1", "who": "your orchestrator", "event": "routed"},
    ]  # fmt: skip
    with (STATE / "void" / "answers.jsonl").open("a") as file:
        file.writelines(json.dumps(event) + "\n" for event in events)
    shell.restart()
    line = shell.ipc("line")
    shell.as_account(line)
    shell.launcher_until(lambda shown: shown["line"]["up"])
    said = ["move the windows back", "is the beacon fixed?", "what is being worked on?",
            "how is it going?"]  # fmt: skip
    shell.launcher_until(
        lambda shown: [talk["line"] for talk in shown["line"]["talks"]][:4] == said
    )
    talks = shell.showing()["line"]["talks"]
    assert talks[0]["waiting"] == "waiting on your orchestrator", talks
    assert (talks[1]["answers"], talks[1]["by"]) == (["Fixed, and merged."], "Ridge"), talks
    assert re.fullmatch(r"\S+ \d\d:\d\d", talks[1]["side"]), talks
    assert talks[2]["answers"] == ["The cat's clips, and the void."], talks
    shoot("restarted")
    shell.as_account(line)
    shell.launcher_until(lambda shown: not shown["line"]["up"])


def test_super_s_line_says_whether_it_is_up_for_a_switch_to_wait_on(shell: Shell) -> None:
    """Super+S's line says in a file whether it's up, as the launcher does, open then closed.

    A switch restarts the shell only while Joel isn't in it (quickshell-takes-new-files), and
    a restart under the line would take his words from under him mid-sentence (2026-11-12
    16:00), so the line's mark is read as the launcher's is.
    """
    mark = Path(os.environ["XDG_RUNTIME_DIR"]) / "quickshell-talk-line"

    def marked(word: str) -> None:
        """Wait until the mark says `word`, as a switch reading it would."""
        deadline = time.monotonic() + 10
        while (mark.read_text() if mark.exists() else "") != f"{word}\n":
            assert time.monotonic() < deadline, f"the line's mark never said {word}"
            time.sleep(0.1)

    line = shell.ipc("line")
    shell.as_account(line)
    shell.launcher_until(lambda shown: shown["line"]["up"])
    marked("open")
    shell.as_account(line)
    shell.launcher_until(lambda shown: not shown["line"]["up"])
    marked("closed")


def test_super_s_line_fits_the_screen_and_scrolls_a_line_at_a_time(
    shell: Shell, shoot: Callable[[str], None]
) -> None:
    """Super+S's line stands inside the screen however many lines show, and j and k pick.

    In normal, j and k pick a line, scrolled into view, and Return opens it as its thread
    (2026-11-13 17:48, [851e94b2]).


    Joel's line showed so many lines with answers he hadn't seen that it ran off the bottom
    of the screen, with no way to reach the rest (2026-11-13 23:39, [ff6c6197]). They stand
    no taller than the screen has room for, and j and k in normal go down and up them.
    """
    replies = STEER / "VOID" / "replies"
    # The Super+S cases before it make these, but a missing folder isn't what this one checks.
    replies.mkdir(parents=True, exist_ok=True)
    (STATE / "void").mkdir(parents=True, exist_ok=True)
    now = datetime.now().astimezone()
    events = []
    said = [f"line {back}" for back in range(20)]
    for back, words in enumerate(said):
        at = now - timedelta(minutes=40 + back)
        clock = a_minute_of_its_own(at)
        lines = [
            {"stage": "delivered", "at": at.isoformat(), "session": "s-void", "from": "joel",
             "text": words},
            {"stage": "replied", "at": at.isoformat(),
             "text": f"Your orchestrator has it \u00b7 undo {clock}"},
        ]  # fmt: skip
        laid = replies / f"talk-{int(at.timestamp() * 1000)}.jsonl.tmp"
        laid.write_text("".join(json.dumps(line) + "\n" for line in lines))
        laid.rename(laid.with_suffix(""))
        key = f"{at.strftime('%Y-%m-%d')} {clock}"
        events += [
            {"line": key, "msg": f"r{back}", "who": "your orchestrator", "event": "routed"},
            {"line": key, "msg": f"a{back}", "who": "Ridge", "event": "answered",
             "at": clock, "text": "Done, merged, and live after the next switch. " * 4},
        ]  # fmt: skip
    with (STATE / "void" / "answers.jsonl").open("a") as file:
        file.writelines(json.dumps(event) + "\n" for event in events)
    line = shell.ipc("line")
    shell.as_account(line)
    shell.launcher_until(
        lambda shown: (
            shown["line"]["keys"] and {talk["line"] for talk in shown["line"]["talks"]} >= set(said)
        )
    )
    # However many lines it holds, it stands in the launcher's frame, its foot the launcher's.
    shown = shell.showing()
    stands = shown["line"]
    assert [stands["top"], stands["bottom"]] == [shown["card"]["top"], shown["card"]["foot"]], (
        stands,
        shown["card"],
    )
    assert_centred(stands)
    # A key of another keymap first, since the line's first key was read by the last keymap
    # and lost, its Escape at 1.5x leaving the line in insert. F24 does nothing here.
    shell.send_key("F24")
    shell.send_key("esc")
    shell.launcher_until(lambda shown: shown["line"]["mode"] == "normal")
    # j picks the newest, and a line picked far down is scrolled into view.
    shell.send_key("j")
    shell.launcher_until(lambda shown: shown["line"]["picked"] == 0)
    # Past the lines the screen has room for at either scale: at 1.5x the ninth still fits.
    far = 15
    shell.send_chars(f"{far}j")
    shell.launcher_until(
        lambda shown: shown["line"]["picked"] == far and shown["line"]["scrolled"] > 0
    )
    # Return opens it as its thread, ready to type; after Escape, za opens its nerdy bits,
    # and - comes back to it picked.
    picked = shell.showing()["line"]["talks"][far]["line"]
    shell.send_key("ret")
    shell.launcher_until(
        lambda shown: (
            (shown["line"]["thread"] or {}).get("line") == picked
            and shown["line"]["mode"] == "insert"
        )
    )
    shell.send_key("esc")
    shell.launcher_until(lambda shown: shown["line"]["mode"] == "normal")
    shell.send_chars("za")
    # Pictured once niri has given it the fold's size, so a surface still at the last is not.
    shell.launcher_until(lambda shown: shown["line"]["nerdy"] and shown["line"]["sized"])
    shoot("thread")
    shell.send_chars("-")
    shell.launcher_until(
        lambda shown: shown["line"]["thread"] is None and shown["line"]["picked"] == far
    )
    shell.send_chars(f"{far + 1}k")
    shell.launcher_until(
        lambda shown: shown["line"]["picked"] == 0 and shown["line"]["scrolled"] == 0
    )
    # Pictured once the keys have come back round, so a surface still taking its size is not.
    shoot("many")
    shell.as_account(line)
    shell.launcher_until(lambda shown: not shown["line"]["up"])


@pytest.mark.usefixtures("said_over")
def test_super_s_line_sends_what_is_typed_in_an_open_thread_as_its_reply(shell: Shell) -> None:
    """What's typed in an open thread goes to the void as its reply, shown in it at once.

    Joel wanted to "continue those threads of conversation" (2026-11-13 17:48, [851e94b2]).
    A reply's first line names its thread by its key, which the void sends on to whoever has
    it and writes as `replied` (QCXZEB [5eaea432], 8GYNJ6 [0543317b]).

    Picked by Tab while typing, Return opens the line with no Escape first, the foot saying
    each key as it's wanted, and the reply stands as sent under it (Joel, 2026-11-21 10:23
    and 10:27: "I have no clue how to step into a thread", "enter does nothing").
    """
    inbox = STEER / "VOID"
    at = datetime.now().astimezone()
    clock = a_minute_of_its_own(at)
    key = f"{at.strftime('%Y-%m-%d')} {clock}"
    asked = "is the thread fix in?"

    def steered(words: str) -> dict[str, Any]:
        """Give the steer these words went to the void in, once it's in the inbox."""
        deadline = time.monotonic() + 10
        while not (
            sent := [
                steer
                for one in set(inbox.glob("*.json")) - before
                if str((steer := json.loads(one.read_text())).get("text", "")).endswith(words)
            ]
        ):
            assert time.monotonic() < deadline, "the void's inbox never had the reply"
            time.sleep(0.1)
        return cast("dict[str, Any]", sent[0])

    talk_laid(at, asked, clock)
    events = [
        {"msg": "t1", "owner": "WCJQSG", "who": "Your orchestrator", "event": "routed"},
        {"msg": "t2", "re": "t1", "who": "Your orchestrator", "event": "answered",
         "text": "Not yet; tonight."},
    ]  # fmt: skip
    answers_written(key, clock, events)
    before = set(inbox.glob("*.json"))
    line = shell.ipc("line")
    shell.as_account(line)
    shell.launcher_until(
        lambda shown: (
            shown["line"]["keys"] and asked in [one["line"] for one in shown["line"]["talks"]]
        )
    )
    # Typing, the foot says Tab picks a line; once one is picked, that Return opens it.
    shell.launcher_until(
        lambda shown: (
            shown["line"]["mode"] == "insert"
            and shown["line"]["footKeys"][:1] == [["Tab", "picks a line"]]
        )
    )
    at_line = [one["line"] for one in shell.showing()["line"]["talks"]].index(asked)
    # A key of another keymap first, as the cases before do, so the first Tab isn't lost.
    shell.send_key("F24")
    pick_by_tab(shell, at_line)
    typing_lets_the_pick_go(shell, at_line)
    shell.send_key("ret")
    # It opens ready to type, so the reply's first letter is its first letter, no i before.
    shell.launcher_until(
        lambda shown: (
            (shown["line"]["thread"] or {}).get("key") == key and shown["line"]["mode"] == "insert"
        )
    )
    words = "and the reply?"
    shell.send_chars(words)
    shell.launcher_until(lambda shown: shown["line"]["typed"] == words)
    shell.send_key("ret")
    # It shows in the thread as his at once, before the void has written it, sent under it,
    # and the foot says how to come back.
    shell.launcher_until(
        lambda shown: (
            [[step["text"], step["mine"]] for step in (shown["line"]["thread"] or {})["steps"]][-2:]
            == [[words, True], ["sent", False]]
            and shown["line"]["footKeys"][:1] == [["Esc -", "back to the lines"]]
        )
    )
    sent = steered(words)
    assert sent["text"] == f"reply {key}\n{words}", sent
    # Said now, so the void reads it into the run under way rather than after it.
    assert sent.get("now") is True, sent
    comes_back_picked(shell, asked)
    shell.as_account(line)
    shell.launcher_until(lambda shown: not shown["line"]["up"])


# The clocks three cases keep a line at by name, each as a report of his had it. The
# void's lines are kept at these, and at each minute a case has taken since
# (a_minute_of_its_own); a reply laid under its thread's own clock is no line and no more.
FIXED_CLOCKS = frozenset({"04:58", "07:42", "07:43", "07:50", "09:05"})
KEPT_AT = set(FIXED_CLOCKS)


def a_fixed_minute(clock: str) -> str:
    """Give a clock a case keeps a line at by name, which no other case may be given.

    One missing from FIXED_CLOCKS could be handed to another case by a_minute_of_its_own,
    at the one minute of the day a run meets it; so it fails here, at every run.
    """
    assert clock in FIXED_CLOCKS, f"{clock} is a fixed clock that FIXED_CLOCKS doesn't hold"
    return clock


def test_a_minute_of_its_own_is_given_once_and_steps_back_past_those_taken(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """A clock is given to one line alone: at a minute taken, it's the nearest one before.

    The cases meet a clash only at the minute of the day that brings one, so this replays
    it at any: asked at a fixed clock, and again, with the minute before taken too.
    """
    monkeypatch.setattr(sys.modules[__name__], "KEPT_AT", {"07:42", "07:43"})
    at = datetime(2026, 12, 15, 7, 43, 30, tzinfo=UTC)
    given = [a_minute_of_its_own(at), a_minute_of_its_own(at), a_minute_of_its_own(at)]
    assert given == ["07:41", "07:40", "07:39"], f"given {given} at 07:43, with 07:42 taken too"
    early = a_minute_of_its_own(datetime(2026, 12, 15, 0, 0, 30, tzinfo=UTC))
    again = a_minute_of_its_own(datetime(2026, 12, 15, 0, 0, 30, tzinfo=UTC))
    assert (early, again) == ("00:00", "00:01"), f"given {early} then {again} at midnight"


def a_minute_of_its_own(at: datetime) -> str:
    """Give the clock the void keeps a line said at `at` at: one no other line here has.

    A line's answers are filed under its day and the minute the void kept it at, the clock
    its reply says after «undo», so two lines kept at one minute read each other's answers.
    The cases took that minute from the wall clock, each a few minutes off the others,
    beside cases that keep theirs at fixed clocks, so whether two met hung on when the run
    began and how long each case took: run at 07:50, the case seven minutes back kept its
    line at 07:43, a fixed one's minute, and failed on that one's answer standing under
    its own (a gate, 2026-12-15). The clock given is the minute of `at`, or the nearest
    before it that no line is kept at. Only the clock moves: when the line was said stays
    `at`, which is what orders the list and what the void's copy of a line is known by.

    Before, since a key ahead of the minute a line was said lets a line with no routing of
    its own reach for one filed between the two (TalkLine.js, keyed), and a key behind it
    reaches for none. In the day's first minutes none before is that day's, so there
    alone it's the nearest after.
    """
    kept = at
    while kept.strftime("%H:%M") in KEPT_AT:
        kept -= timedelta(minutes=1)
    if kept.date() != at.date():
        kept = at
        while kept.strftime("%H:%M") in KEPT_AT:
            kept += timedelta(minutes=1)
    KEPT_AT.add(kept.strftime("%H:%M"))
    return kept.strftime("%H:%M")


def talk_laid(at: datetime, said: str, clock: str | None = None) -> Path:
    """Lay what the void kept of a talk said at `at`, as its inbox's replies hold it.

    It's kept at `clock`, or at a minute of its own where the caller reads no key of it.
    """
    replies = STEER / "VOID" / "replies"
    replies.mkdir(parents=True, exist_ok=True)
    (STATE / "void").mkdir(parents=True, exist_ok=True)
    clock = clock or a_minute_of_its_own(at)
    lines = [
        {"stage": "delivered", "at": at.isoformat(), "session": "s-void", "from": "joel",
         "text": said},
        {"stage": "replied", "at": at.isoformat(),
         "text": f"Your orchestrator has it \u00b7 undo {clock}"},
    ]  # fmt: skip
    laid = replies / f"talk-{int(at.timestamp() * 1000)}.jsonl.tmp"
    laid.write_text("".join(json.dumps(line) + "\n" for line in lines))
    return laid.rename(laid.with_suffix(""))


def answers_written(key: str, clock: str, events: list[Json]) -> None:
    """Write what the void did with the line `key`, as its answers file holds it."""
    with (STATE / "void" / "answers.jsonl").open("a") as file:
        file.writelines(json.dumps({"line": key, "at": clock} | one) + "\n" for one in events)


@pytest.mark.usefixtures("said_over")
def test_super_s_line_follows_an_open_thread_by_ctrl_bracket_to_the_cell_begun_from_it(
    shell: Shell, shoot: Callable[[str], None]
) -> None:
    """Ctrl+] in an open thread goes to the cell the void began for it, or says why it didn't.

    Joel: "things that spawn from the void that i can track and then dive into" (2026-12-05
    16:11). The foot offers it while typing as Esc Ctrl+], and once out of typing as Ctrl+],
    going to the cell by its session's own title, never the void's words. The cell runs in
    no window the sandbox can reach, so Go To refuses, which shows the key went to it;
    raising a window is the desktop VM tests'. A press refused stays in the thread and says
    why on its foot, inside the card and clear of the keys, the launcher left shut: the
    line used to go and the launcher open on Agents to say it. The next key takes the why
    off again.
    """
    # Kept at a minute of its own, so its thread holds its own events alone.
    at = datetime.now().astimezone() - timedelta(minutes=7)
    clock = a_minute_of_its_own(at)
    key = f"{at.strftime('%Y-%m-%d')} {clock}"
    asked = "is tern's fix begun?"
    talk_laid(at, asked, clock)
    # The cell in small letters, as an owner may write it, and named as the void names it,
    # which the foot never says (the void's spawned line of 4 December's shape). The
    # orchestrator's taking up, an answer unseen, keeps the line listed; the orchestrator is
    # here too, so the key goes to the cell only because it was begun after, by order.
    events = [
        {"msg": "f1", "owner": "BOSSES", "who": "Your orchestrator", "event": "routed"},
        {"msg": "f2", "re": "f1", "owner": "BOSSES", "who": "Your orchestrator",
         "event": "taken", "text": "On it."},
        {"event": "spawned", "cell": "listen", "who": "Tern's fix", "by": "WCJQSG"},
    ]  # fmt: skip
    answers_written(key, clock, events)

    def goes_to(line: Json, pressed: str) -> bool:
        """Whether the foot offers `pressed` whole, and it goes to the cell by its title.

        The thread says the void's beginning in its own words, then, pinned under its steps,
        the session the key goes to by that session's title, running, so not parked.
        """
        steps = [step["text"] for step in (line["thread"] or {}).get("steps", [])]
        return (
            [pressed, "follows it"] in line["footKeys"]
            and line["hintsInside"]
            and "Tern's fix began from it" in steps
            and line["onIt"] == ["Listening Quest is on it now"]
            and (line["follows"] or {})
            == {
                "address": "LISTEN",
                "who": "Listening Quest",
                "parked": False,
                "finished": False,
            }
        )

    line = shell.ipc("line")
    shell.as_account(line)
    try:
        # In the list the line waits on the cell begun for it, though the orchestrator said
        # words in taking it up first: those are an answer to read, not its end (council
        # 000002 over #8517: the wait went as the work started).
        shell.launcher_until(
            lambda shown: (
                shown["line"]["keys"]
                and [asked, ["On it."], "waiting on Tern's fix"]
                in [[one["line"], one["answers"], one["waiting"]] for one in shown["line"]["talks"]]
            )
        )
        at_line = [one["line"] for one in shell.showing()["line"]["talks"]].index(asked)
        # A key of another keymap first, as the cases before do, so the first Tab isn't lost.
        shell.send_key("F24")
        pick_by_tab(shell, at_line)
        shell.send_key("ret")
        shell.launcher_until(
            lambda shown: (
                (shown["line"]["thread"] or {}).get("key") == key
                and goes_to(shown["line"], "Esc Ctrl+]")
            )
        )
        shell.send_key("esc")
        shell.launcher_until(
            lambda shown: shown["line"]["mode"] == "normal" and goes_to(shown["line"], "Ctrl+]")
        )
        shoot("follows-offered")
        # Another session comes while the thread is open: the shell sorts its sessions anew,
        # and the thread as drawn, held by what it says, isn't made again (councils 000422
        # over #8439 and 000001 over #8470: its description said so and no case did).
        made = shell.showing()["line"]["drawnMade"]
        assert made >= 1, "the open thread was never counted as made"
        arrived_shut(
            shell, lambda: lay("BESIDE", "Beside Quest", {"state": "listening", "busy": False})
        )
        again = shell.showing()["line"]
        assert again["drawnMade"] == made, (
            f"the open thread was made {again['drawnMade'] - made} times as a session came"
        )
        assert goes_to(again, "Ctrl+]"), again
        # The line lands while its thread is open: nobody is on it now, and the cell begun
        # from it, still here, is said as a session that hasn't ended, the key still offered.
        landed = {"msg": "f3", "re": "f1", "owner": "BOSSES", "who": "Your orchestrator",
                  "event": "landed", "text": "Begun, and done."}  # fmt: skip
        answers_written(key, clock, [landed])
        shell.launcher_until(
            lambda shown: (
                shown["line"]["onIt"] == ["Listening Quest hasn't ended"]
                and ["Ctrl+]", "follows it"] in shown["line"]["footKeys"]
                and (shown["line"]["follows"] or {}).get("finished") is True
            )
        )
        refused_in_its_thread(shell, key, shoot)
    finally:
        # Taken away first, so a shell that answers nothing leaves no session for later cases.
        (PRESENCE / "beside.json").unlink(missing_ok=True)
        if shell.showing()["line"]["up"]:
            shell.as_account(line)
        shell.close_launcher()
        left_the_node("s-beside")


@pytest.mark.usefixtures("said_over")
def test_the_voids_drawer_names_its_acts_and_nothing_said_to_it(
    shell: Shell, shoot: Callable[[str], None]
) -> None:
    """The Void's drawer names its acts and none of what Joel said to it, which its page holds.

    A row that steps into rows has its drawer name what's inside it, and inside the Void are
    its acts and then every line he said to it, so its line of acts ran on into twenty of
    them with no gap, reading as the drawer's own words (WCJQSG's ruling [d769b455]). A
    cell's acts are rows of its page now, and what he said stands under Talk there, so the
    drawer names the acts its row serves, by their words, and none of what he said.
    """
    said = "is the drawer's gap there?"
    # Kept at a minute no other case keeps a line at, so no other's answers stand under it.
    laid = talk_laid(datetime.now().astimezone() - timedelta(minutes=5), said)

    try:
        # Something he said is inside first, his line here or an earlier case's, or a
        # drawer read before the daemon served any would name none whatever the drawer did.
        on_the_void(shell)
        shell.step_in("ctrl-bracketright")
        inside = {"Talk", "Go To", "Map", "Pause", "Close"}
        shell.launcher_until(lambda shown: set(shown["rows"]) > inside)
        shell.close_launcher()
        on_the_void(shell)
        shell.launcher_until(lambda shown: shown["drawer"]["shown"])
        drawer = shell.showing()["drawer"]
        assert drawer["title"] == "The Void", drawer
        acts = [str(act) for act in drawer["acts"]]
        assert acts[:1] == ["\u21b5 Talk"], (
            f"the Void's drawer doesn't lead with its Talk: {drawer}"
        )
        assert len(acts) < len(inside) + 3, f"the Void's drawer names more than its acts: {drawer}"
        assert said not in json.dumps(drawer), f"the Void's drawer says a line of his: {drawer}"
        shoot("void-drawer")
        shell.close_launcher()
    finally:
        # The cases after this one count and pick the lines they lay themselves.
        laid.unlink(missing_ok=True)


def refused_in_its_thread(shell: Shell, key: str, shoot: Callable[[str], None]) -> None:
    """Press Ctrl+] in the open thread `key`, and hold that its refusal is said where he is.

    Go To's why it couldn't go stands on the thread's own foot, without the session's name,
    which the step pinned above it says; the thread stays open with its keys, the launcher
    shut; the next key takes the why off; and the journal says the key went nowhere.
    """
    since = shell.mark()
    waiting = shell.showing()["toldWaiting"]
    shell.send_key("ctrl-bracketright")
    shell.launcher_until(
        lambda shown: (
            shown["line"]["refused"].startswith("not opened")
            and shown["line"]["about"] == shown["line"]["refused"]
        )
    )
    refused = shell.showing()
    stayed = refused["line"]
    assert stayed["up"], f"a press refused put the line away: {stayed}"
    assert stayed["keys"], f"a press refused took the keys from the line: {stayed}"
    assert (stayed["thread"] or {}).get("key") == key, f"a press refused left the thread: {stayed}"
    assert not refused["open"], "a press refused from a thread opened the launcher to say so"
    assert not refused["opening"], "a press refused from a thread began opening the launcher"
    # Said here, it's kept for no opening of the launcher, which would say it a second time
    # over whatever he opened it for.
    assert refused["toldWaiting"] == waiting, (
        f"a press refused from a thread left its why for the launcher's next opening: "
        f"{refused['toldWaiting']} waiting there, where {waiting} waited before"
    )
    # The why is said whole, none of it cut to fit, and where it's painted ends before the
    # keys begin, none drawn over.
    assert not stayed["footCut"], f"the why was cut to fit its foot: {stayed['about']!r}"
    assert 0 < stayed["footEnds"] <= stayed["footKeysAt"], (
        f"the why ends at {stayed['footEnds']}, the keys begin at {stayed['footKeysAt']}"
    )
    assert stayed["hintsInside"], f"the keys left the card to make room for the why: {stayed}"
    shoot("follows-refused")
    # The next key that does anything takes the why off, and the thread stays open.
    shell.send_key("j")
    shell.launcher_until(
        lambda shown: (
            shown["line"]["refused"] == ""
            and shown["line"]["up"]
            and (shown["line"]["thread"] or {}).get("key") == key
        )
    )
    # The journal says the key went nowhere, by the address alone.
    deadline = time.monotonic() + 10
    journal = "talk line: couldn't go from a thread to LISTEN"
    while journal not in launcher_on_niri.logged_since(shell, since):
        assert time.monotonic() < deadline, launcher_on_niri.logged_since(shell, since)
        time.sleep(0.1)


@pytest.mark.usefixtures("said_over")
def test_super_s_line_says_a_parked_cell_and_closes_its_line_as_the_cell_goes(
    shell: Shell,
) -> None:
    """A thread whose cell is parked says so in the step pinned under it, the key offered.

    A press wakes a parked session, so the step naming it says parked first. Whether one is
    parked is the shell's own sessions' to say, so one is laid parked as pi parks it, its
    process gone and its mark laid, and the step is read as it's drawn (council 000001 over
    #8470: no case saw it true). It's taken away after, as the parked session's own case does.

    In the list, the line waits on the cell begun for it by the name the void gave it, while
    that cell is still here, parked as much as running. Once the cell's session has gone the
    line says the cell ended and closes, falling under a line still waiting, and the pick
    goes down with it, so Return opens that line's thread and no other. The thread then says
    whoever had the line before as a session that hasn't ended, never as on it now (councils
    000002 and 000004 over #8517: no case saw a line close through the shell's own sessions,
    a pick follow its line, or the thread read the events as the list does).
    """
    # After every line any case lays, whatever the minute, so it's the list's newest and its
    # thread holds its own events alone; a minute under it, one of this case's own that
    # stays waiting, for the closed line to fall under whatever other cases left.
    at = datetime.now().astimezone() + timedelta(minutes=10)
    under = at - timedelta(minutes=1)
    clock, beneath = a_minute_of_its_own(at), a_minute_of_its_own(under)
    key = f"{at.strftime('%Y-%m-%d')} {clock}"
    asked = "is the parked one still on it?"
    still = "is anyone else on it?"
    routed = {"msg": "p1", "owner": "BOSSES", "who": "Your orchestrator", "event": "routed"}
    begun = {"event": "spawned", "cell": "PARKED", "who": "The parked one", "by": "WCJQSG"}
    waiting = [[asked, "waiting on The parked one"], [still, "waiting on your orchestrator"]]
    closed = [asked, "The parked one ended"]

    def lines(shown: dict[str, Any]) -> list[list[str]]:
        """Give each line of the list with whom it waits on, or else how it stands."""
        return [[one["line"], one["waiting"] or one["stands"]] for one in shown["line"]["talks"]]

    def fell_with_its_pick(shown: dict[str, Any]) -> bool:
        """Whether the line asked closed under the one still waiting, the pick on it."""
        listed = lines(shown)
        return (
            closed in listed
            and listed.index(closed) > listed.index(waiting[1])
            and shown["line"]["picked"] == listed.index(closed)
        )

    line = shell.ipc("line")
    laid: list[Path] = []
    try:
        PARKS.mkdir(parents=True, exist_ok=True)
        (PARKS / "s-parked.json").write_text("{}")
        lay("PARKED", "Parked Quest", {"state": "parked", "fence": "fence"}, closed=True)
        laid.extend([talk_laid(at, asked, clock), talk_laid(under, still, beneath)])
        answers_written(key, at.strftime("%H:%M"), [routed, begun])
        answers_written(
            f"{under.strftime('%Y-%m-%d')} {beneath}",
            under.strftime("%H:%M"),
            [routed | {"msg": "p2"}],
        )
        shell.as_account(line)
        shell.launcher_until(lambda shown: shown["line"]["keys"] and lines(shown)[:2] == waiting)
        # A key of another keymap first, as the cases before do, so the first Tab isn't lost.
        shell.send_key("F24")
        pick_by_tab(shell, 0)
        shell.send_key("ret")
        shell.launcher_until(
            lambda shown: (
                (shown["line"]["thread"] or {}).get("key") == key
                and shown["line"]["onIt"] == ["Parked Quest is on it now, parked"]
                and ["Esc Ctrl+]", "follows it"] in shown["line"]["footKeys"]
                and (shown["line"]["follows"] or {}).get("parked") is True
            )
        )
        # Back at the lines, this one picked, its cell's session goes, as one closed does.
        comes_back_picked(shell, asked)
        (PRESENCE / "parked.json").unlink()
        (PARKS / "s-parked.json").unlink()
        left_the_node("s-parked")
        shell.launcher_until(fell_with_its_pick)
        # Return opens the line the pick went down with, read as the list reads it.
        shell.send_key("ret")
        shell.launcher_until(
            lambda shown: (
                (shown["line"]["thread"] or {}).get("key") == key
                and shown["line"]["onIt"] == [f"{ORCHESTRATING} hasn't ended"]
                and (shown["line"]["follows"] or {}).get("finished") is True
            )
        )
    finally:
        # Taken away first, so a shell that answers nothing leaves no session for later cases,
        # and the lines with them, which would else lead every later case's list.
        (PRESENCE / "parked.json").unlink(missing_ok=True)
        (PARKS / "s-parked.json").unlink(missing_ok=True)
        for one in laid:
            one.unlink(missing_ok=True)
        if shell.showing()["line"]["up"]:
            shell.as_account(line)
        shell.close_launcher()
        left_the_node("s-parked")


@pytest.mark.usefixtures("said_over")
def test_super_s_line_waits_on_a_cell_named_by_an_address_its_session_only_goes_by(
    shell: Shell,
) -> None:
    """A cell the void names by an address its session goes by, not its first, is still here.

    The void names a cell by the address its owner's reply gave, which needn't be its
    session's first (8GYNJ6 [fe9ee10c]); read by the first alone, the line said the cell had
    ended while it ran. So a session is found by any address it goes by, and no case gave
    one a second (council 000006 over #8517). A session whose own address it is answers
    before one that only goes by it, so listing another's address never stands in for it.
    """
    # After every line any case lays, so it's the list's newest and its thread holds its own
    # events alone.
    at = datetime.now().astimezone() + timedelta(minutes=20)
    clock = a_minute_of_its_own(at)
    key = f"{at.strftime('%Y-%m-%d')} {clock}"
    asked = "is the twice named one on it?"
    routed = {"msg": "t1", "owner": "BOSSES", "who": "Your orchestrator", "event": "routed"}
    begun = {"event": "spawned", "cell": "later2", "who": "The twice named", "by": "WCJQSG"}
    listening = {"state": "listening", "busy": False}

    def on_it(who: str) -> Callable[[dict[str, Any]], bool]:
        """Give whether the open thread says `who` is on it now, the key going to LATER2."""
        going = {"address": "LATER2", "who": who, "parked": False, "finished": False}
        return lambda shown: (
            (shown["line"]["thread"] or {}).get("key") == key
            and shown["line"]["onIt"] == [f"{who} is on it now"]
            and (shown["line"]["follows"] or {}) == going
        )

    line = shell.ipc("line")
    laid: list[Path] = []
    try:
        arrived_shut(
            shell,
            lambda: lay("FIRST1", "Twice Quest", listening | {"addresses": ["FIRST1", "LATER2"]}),
        )
        laid.append(talk_laid(at, asked, clock))
        answers_written(key, clock, [routed, begun])
        shell.as_account(line)
        shell.launcher_until(
            lambda shown: (
                shown["line"]["keys"]
                and [asked, "waiting on The twice named"]
                in [[one["line"], one["waiting"]] for one in shown["line"]["talks"]]
            )
        )
        at_line = [one["line"] for one in shell.showing()["line"]["talks"]].index(asked)
        # A key of another keymap first, as the cases before do, so the first Tab isn't lost.
        shell.send_key("F24")
        pick_by_tab(shell, at_line)
        shell.send_key("ret")
        shell.launcher_until(on_it("Twice Quest"))
        # A session whose own address it is comes: the key and the step are its, from then.
        arrived_shut(shell, lambda: lay("LATER2", "Own Quest", listening))
        shell.launcher_until(on_it("Own Quest"))
    finally:
        # Taken away first, so a shell that answers nothing leaves no session for later cases,
        # and the line with them, which would else lead every later case's list.
        (PRESENCE / "first1.json").unlink(missing_ok=True)
        (PRESENCE / "later2.json").unlink(missing_ok=True)
        for one in laid:
            one.unlink(missing_ok=True)
        if shell.showing()["line"]["up"]:
            shell.as_account(line)
        shell.close_launcher()
        left_the_node("s-first1")
        left_the_node("s-later2")


@pytest.mark.usefixtures("said_over")
def test_super_s_line_keeps_its_pick_and_its_thread_as_the_void_keeps_what_was_just_said(
    shell: Shell,
) -> None:
    """A line just said keeps its pick, and its open thread, as the void's copy takes its place.

    A line said here is this shell's until the void keeps it, a moment after and under
    another time; the list then shows the void's in its place. The pick went with the
    shell's own, so a Return on its way sent what was typed as a new line, and `-` out of
    its thread came back to no pick (councils 000004 and 000005 over #8517). Every other
    case lays its lines as the void's already, so none saw a line change hands (council
    000006). Holding the pick is done once the list is made, never while it's told of, which
    Qt said as a binding loop at each pick; the journal is read for it.
    """
    kept = "waiting on your orchestrator"

    def kept_by_the_void(sent: str) -> None:
        """Lay the void's copy of what was sent, a second after it was said here.

        It stays, as the void keeps it, and as the lines of the case of two lines do. It's
        said when the shell's own was, give or take, which is what the launcher knows it
        as the same line by, and kept at a minute of its own.
        """
        talk_laid(datetime.now().astimezone() + timedelta(seconds=1), sent)

    def standing(shown: dict[str, Any], words: str) -> list[str]:
        """Give how each line of these words stands: whom it waits on, or how it ended."""
        return [one["waiting"] or one["stands"] for one in shown["line"]["talks"]
                if one["line"] == words]  # fmt: skip

    def picked(shown: dict[str, Any]) -> str:
        """Give the words of the line picked, or none."""
        at, talks = shown["line"]["picked"], shown["line"]["talks"]
        return talks[at]["line"] if 0 <= at < len(talks) else ""

    line = shell.ipc("line")
    since = shell.mark()
    try:
        shell.as_account(line)
        shell.launcher_until(
            lambda shown: shown["line"]["keys"] and shown["line"]["mode"] == "insert"
        )
        # A key of another keymap first, as the cases before do, so the first letter isn't lost.
        shell.send_key("F24")
        # Its thread open as the void's copy comes: the thread stays, and - comes back to it.
        opened = "does an open thread go with its line?"
        sent = said_here(shell, opened)
        assert standing(shell.showing(), opened) != [kept], "the void had kept it already"
        pick_by_tab(shell, 0)
        shell.send_key("ret")
        shell.launcher_until(lambda shown: shown["line"]["thread"] is not None)
        kept_by_the_void(sent)
        shell.launcher_until(
            lambda shown: standing(shown, opened) == [kept] and shown["line"]["thread"] is not None
        )
        comes_back_picked(shell, opened)
        # Put away and opened again, to type; then only picked, the pick goes with its line.
        shell.as_account(line)
        shell.launcher_until(lambda shown: not shown["line"]["up"])
        shell.as_account(line)
        shell.launcher_until(
            lambda shown: shown["line"]["keys"] and shown["line"]["mode"] == "insert"
        )
        shell.send_key("F24")
        only_picked = "does a pick go with its line?"
        sent = said_here(shell, only_picked)
        assert standing(shell.showing(), only_picked) != [kept], "the void had kept it already"
        pick_by_tab(shell, 0)
        kept_by_the_void(sent)
        shell.launcher_until(
            lambda shown: (
                standing(shown, only_picked) == [kept]
                and picked(shown) == only_picked
                and shown["line"]["footKeys"][:1] == [["\u21b5", "opens it"]]
            )
        )
        journal = launcher_on_niri.logged_since(shell, since)
        # Any loop the line made, not only the one over its talks that this began with.
        looped = [one for one in journal.splitlines() if "Binding loop" in one]
        assert not looped, (
            f"holding the pick told the list of itself while it was being made: {looped}"
        )
    finally:
        if shell.showing()["line"]["up"]:
            shell.as_account(line)
        shell.close_launcher()


def answered_minutes() -> set[str]:
    """Give the minutes the cases before wrote the void's answers under."""
    answers = STATE / "void" / "answers.jsonl"
    written = answers.read_text().splitlines() if answers.exists() else []
    return {str(json.loads(one).get("line", "")) for one in written}


def said_here(shell: Shell, words: str) -> str:
    """Say the words on Super+S's line, and give them as they reached the void's inbox.

    The void's answers go by the minute a line was said in, so a line said in a minute a
    case before wrote answers under would stand answered by them: it waits that minute
    out, and the moments after in which the void's copy is laid.
    """
    taken = answered_minutes()
    while {
        (datetime.now().astimezone() + timedelta(seconds=ahead)).strftime("%Y-%m-%d %H:%M")
        for ahead in (0, 5)
    } & taken:
        time.sleep(1)
    shell.send_chars(words)
    shell.launcher_until(lambda shown: shown["line"]["typed"] == words)
    shell.send_key("ret")
    shell.launcher_until(
        lambda shown: (
            shown["line"]["typed"] == ""
            and [one["line"] for one in shown["line"]["talks"]][:1] == [words]
        )
    )
    return reached(STEER / "VOID", words)[0]


def pick_by_tab(shell: Shell, at_line: int) -> None:
    """Pick Super+S's line at `at_line` by Tab, typing, till the foot says Return opens it."""
    for _ in range(at_line + 1):
        shell.send_key("tab")
    shell.launcher_until(
        lambda shown: (
            shown["line"]["picked"] == at_line
            and shown["line"]["mode"] == "insert"
            and shown["line"]["footKeys"][:1] == [["\u21b5", "opens it"]]
        )
    )


def typing_lets_the_pick_go(shell: Shell, at_line: int) -> None:
    """Type a letter, which lets a pick go so Return would send it, then pick again."""
    shell.send_chars("x")
    shell.launcher_until(
        lambda shown: (
            shown["line"]["picked"] == -1
            and shown["line"]["footKeys"][:1] == [["Tab", "picks a line"]]
        )
    )
    shell.send_key("backspace")
    shell.launcher_until(lambda shown: shown["line"]["typed"] == "")
    pick_by_tab(shell, at_line)


def comes_back_picked(shell: Shell, asked: str) -> None:
    """Come back from a thread by Esc -, its line still picked, a reply's clearing aside.

    The line is told by its words, not where it stood, since the list may move it while its
    thread is open.
    """

    def picked(shown: dict[str, Any]) -> str:
        at, talks = shown["line"]["picked"], shown["line"]["talks"]
        return talks[at]["line"] if 0 <= at < len(talks) else ""

    shell.send_key("esc")
    shell.launcher_until(lambda shown: shown["line"]["mode"] == "normal")
    shell.send_chars("-")
    shell.launcher_until(
        lambda shown: (
            shown["line"]["thread"] is None
            and picked(shown) == asked
            and shown["line"]["footKeys"][:1] == [["\u21b5", "opens it"]]
        )
    )


@pytest.mark.usefixtures("said_over")
def test_super_s_line_shows_a_reply_the_void_wrote_once_in_its_thread_and_not_as_a_line(
    shell: Shell, shoot: Callable[[str], None]
) -> None:
    """A reply the void kept and wrote as `replied` shows once, in its thread, as his.

    The void keeps a reply as a talk of its own, whose words name its thread first, and
    writes it to the thread's key as `replied` (QCXZEB [5eaea432], 8GYNJ6 [0543317b]); so
    the line shows it in its thread, never as a line of its own beside it.
    """
    replies = STEER / "VOID" / "replies"
    replies.mkdir(parents=True, exist_ok=True)
    (STATE / "void").mkdir(parents=True, exist_ok=True)
    # Kept at a minute of its own, so its thread and the case before's keep keys apart.
    at = datetime.now().astimezone() - timedelta(minutes=3)
    clock = a_minute_of_its_own(at)
    key = f"{at.strftime('%Y-%m-%d')} {clock}"
    asked = "is the reply fix in?"
    words = "and after the switch?"

    def lay(since: datetime, said: str) -> None:
        """Lay what the void kept of a talk, as its inbox's replies hold it, at the case's clock."""
        lines = [
            {"stage": "delivered", "at": since.isoformat(), "session": "s-void",
             "from": "joel", "text": said},
            {"stage": "replied", "at": since.isoformat(),
             "text": f"Your orchestrator has it \u00b7 undo {clock}"},
        ]  # fmt: skip
        laid = replies / f"talk-{int(since.timestamp() * 1000)}.jsonl.tmp"
        laid.write_text("".join(json.dumps(line) + "\n" for line in lines))
        laid.rename(laid.with_suffix(""))

    def mine(shown: dict[str, Any]) -> list[list[Any]]:
        """Give the open thread's steps in these words, whether his, and their fold."""
        steps = (shown["line"]["thread"] or {}).get("steps", [])
        return [[step["text"], step["mine"], step["nerd"]] for step in steps
                if step["text"] == words]  # fmt: skip

    lay(at, asked)
    lay(at + timedelta(seconds=20), f"reply {key}\n{words}")
    events = [
        {"msg": "w1", "owner": "WCJQSG", "who": "Your orchestrator", "event": "routed"},
        {"msg": "w2", "re": "w1", "who": "Your orchestrator", "event": "answered",
         "text": "Tonight, with the rest."},
        {"msg": "w3", "re": "w2", "owner": "WCJQSG", "who": "Your orchestrator",
         "event": "replied", "text": words},
    ]  # fmt: skip
    with (STATE / "void" / "answers.jsonl").open("a") as file:
        file.writelines(json.dumps({"line": key, "at": clock} | one) + "\n" for one in events)
    line = shell.ipc("line")
    shell.as_account(line)
    shell.launcher_until(
        lambda shown: (
            shown["line"]["keys"] and asked in [one["line"] for one in shown["line"]["talks"]]
        )
    )
    talks = [one["line"] for one in shell.showing()["line"]["talks"]]
    assert not [one for one in talks if one.startswith("reply ") or one == words], talks
    # A key of another keymap first, as the cases before do, so Escape isn't lost.
    shell.send_key("F24")
    shell.send_key("esc")
    shell.launcher_until(lambda shown: shown["line"]["mode"] == "normal")
    shell.send_chars(f"{talks.index(asked) + 1}j")
    shell.launcher_until(lambda shown: shown["line"]["picked"] == talks.index(asked))
    shell.send_key("ret")
    fold = "replied \u00b7 msg w3 \u00b7 re w2 \u00b7 to WCJQSG"
    # Written, it waits on whoever has the thread, by name and never the owner's address.
    shell.launcher_until(
        lambda shown: (
            mine(shown) == [[words, True, fold]]
            and [step["text"] for step in shown["line"]["thread"]["steps"]][-1:]
            == ["waiting on your orchestrator"]
        )
    )
    shell.send_key("esc")
    shell.launcher_until(lambda shown: shown["line"]["mode"] == "normal")
    shell.send_chars("za")
    shell.launcher_until(lambda shown: shown["line"]["nerdy"] and shown["line"]["sized"])
    shoot("replied")
    shell.as_account(line)
    shell.launcher_until(lambda shown: not shown["line"]["up"])


# What the line's foot says over a line that begins a start where the places to start in
# aren't listed, and why such a one starts nothing: the agents daemon lists places for
# the shell its service manager started alone (places.rs), which the sandbox's isn't.
STARTS_UNLISTED = "starts nothing: the repositories to start in aren't listed"
UNLISTED = "the repositories to start in weren't listed: only the launcher lists places here"
# What it says of an :in naming a place that's none listed, as none is here.
UNPICKED = "starts nothing: nowhere names no one repository or zone listed"


def test_super_s_line_starts_a_line_that_begins_a_start_and_tells_the_void_how_it_went(
    shell: Shell, said_over: str
) -> None:
    """A line that begins a start is the launcher's to start at Return, and the void is told.

    Joel, 2026-12-09: "I should not have to type post it when I explicitly asked it to
    review for me". A cell the void's model begins is the model's, so a line that begins by
    starting a cell is asked by the launcher itself at his own Return, the foot saying so
    before he presses, and any other line goes to the void as it always did. The void is
    then told how it went in the form it keeps for one (8GYNJ6 [984a4e65]): a first line of
    its own, then his words whole with what went with them. Here it's said over a window
    that's no pi session, the places to start in unlisted, so the foot says nothing would
    start, and the void hears that it failed and Agents' own why, where it was told to
    say which repository over a session's window; the words are never sent as a line of
    their own.
    """
    line = shell.ipc("line")
    shell.as_account(line)
    shell.launcher_until(
        lambda shown: (
            shown["line"]["keys"]
            and [row["text"] for row in shown["line"]["attached"]] == [said_over]
        )
    )
    # A line that only speaks of a start is the void's, and the foot says so.
    other = "is the start of this cell late"
    shell.send_chars(other)
    shell.launcher_until(lambda shown: shown["line"]["typed"] == other)
    assert shell.showing()["line"]["about"] == HEARS, shell.showing()["line"]
    shell.send_key("ctrl-u")
    shell.launcher_until(lambda shown: shown["line"]["typed"] == "")
    words = "startup a cell to holistically review the cut title"
    shell.send_chars(words)
    # The foot says before he presses that nothing would start, and is drawn.
    shell.launcher_until(
        lambda shown: (
            shown["line"]["typed"] == words
            and shown["line"]["about"] == STARTS_UNLISTED
            and shown["line"]["footEnds"] > 0
        )
    )
    shell.send_key("ret")
    told = f"start failed: {UNLISTED}\n{words}\n\nAttached:\n- window: "
    sent = reached(STEER / "VOID", "start failed: ")
    assert [one.startswith(told) and one.endswith(said_over) for one in sent] == [True], sent
    # His words left the line for the list, under the void's own first line, and wait on it.
    shell.launcher_until(
        lambda shown: (
            shown["line"]["typed"] == ""
            and [one["line"] for one in shown["line"]["talks"]][:1]
            == [told.split("\n\n", maxsplit=1)[0]]
            and shown["line"]["standing"] == "waiting on the void"
        )
    )
    # They went once, in that form, never beside it as a line for the void to route.
    inbox = (STEER / "VOID").glob("*.json")
    said = [str(json.loads(one.read_text()).get("text", "")) for one in inbox]
    assert not [one for one in said if one.startswith(words)], said
    assert shell.showing()["line"]["about"] == HEARS, shell.showing()["line"]
    # With a line listed the foot has keys to offer, and a start's words still show, whole,
    # the keys giving way to them: they gave way to the keys, so Return started a cell with
    # nothing said of it.
    shell.send_chars(words)
    shell.launcher_until(
        lambda shown: shown["line"]["typed"] == words and shown["line"]["about"] == STARTS_UNLISTED
    )
    led = shell.showing()["line"]
    assert led["talks"], led
    assert not led["footCut"], led
    assert 0 < led["footEnds"] <= led["footKeysAt"], led
    # Over a start the : line offers in, which says where it begins, as Return asks him
    # where one that says no place does; a place that's none listed starts nothing, says so
    # on the foot and leaves his words typed, the keys back in normal, where his : began.
    shell.send_key("esc")
    shell.send_chars(":")
    shell.launcher_until(lambda shown: shown["line"]["menu"][:1] == ["in"])
    shell.send_chars("in nowhere")
    shell.send_key("ret")
    shell.launcher_until(
        lambda shown: shown["line"]["refused"] == UNPICKED and not shown["line"]["commanding"]
    )
    unplaced = shell.showing()["line"]
    assert unplaced["typed"] == words, f"an :in that named no place took his words: {unplaced}"
    assert unplaced["mode"] == "normal", f"an :in left the line in {unplaced['mode']}"
    # His next : opens empty, never on the `in nowhere` the last one ran, which a bare
    # Return would run again.
    shell.send_chars(":")
    shell.launcher_until(lambda shown: shown["line"]["commanding"])
    again = shell.showing()["line"]
    assert again["command"] == "", f"a second : opened on what the first ran: {again}"
    shell.send_key("esc")
    shell.launcher_until(lambda shown: not shown["line"]["commanding"])
    shell.send_chars("A")
    shell.launcher_until(lambda shown: shown["line"]["mode"] == "insert")
    shell.send_key("ctrl-u")
    shell.launcher_until(lambda shown: shown["line"]["typed"] == "")
    shell.as_account(line)
    shell.launcher_until(lambda shown: not shown["line"]["up"])


ASKS_VOID_ALONE = "asks the void, and starts nothing"


def typed_on_the_line(shell: Shell, text: str, wanted: Callable[[Json], object]) -> None:
    """Type words on the talk line and wait for what they come to, counting the keys it took.

    The first letter typed here was lost twice in a day (2026-12-15: «start a cell to» read
    «tart a cell to», the line up with the keys and in insert), and nothing said whether the
    key reached the line. A wait that runs out now says how many keys the line took of those
    typed: one short, the key never came to it; all of them, the line took it and lost it.
    """
    before = shell.showing()["line"]["taken"]
    shell.send_chars(text)
    try:
        shell.launcher_until(wanted)
    except AssertionError as failed:
        took = shell.showing()["line"]["taken"] - before
        message = f"{failed}\nthe line took {took} keys for the {len(text)} letters typed"
        raise AssertionError(message) from failed


def test_super_s_line_says_a_start_that_asks_is_the_voids_and_what_starts_it(
    shell: Shell,
) -> None:
    """Over a line that names a cell yet asks, the foot says it's the void's, and no more here.

    A line that begins a start but bears a mark that asks goes to the void, since a paid
    cell started by a question costs more than a task the void is asked to start. The foot
    said over it what it says over any line, so a task that only bore the mark, as one
    naming `a ?? b` does, read as a start until none came (a council, 2026-12-10). It says
    which it is before his Return. The colon that would make a start of the same words is
    named only where that start would begin somewhere: here the places are unlisted, the
    colon'd line's own foot says nothing starts, and this case once waited for a telling
    that a colon after its cell starts it, then typed it and read that it doesn't (a
    council, 2026-12-10).
    """
    line = shell.ipc("line")
    task = "mend the a ?? b fallback"
    shell.as_account(line)
    shell.launcher_until(lambda shown: shown["line"]["keys"] and shown["line"]["about"] == HEARS)
    try:
        asks = f"start a cell to {task}"
        typed_on_the_line(
            shell,
            asks,
            lambda shown: (
                shown["line"]["typed"] == asks and shown["line"]["about"] == ASKS_VOID_ALONE
            ),
        )
        asked = shell.showing()["line"]
        # Said whole, the keys giving way to it, as a start's own words are: with no line
        # listed the foot has no keys to give way to, and this would prove nothing.
        assert asked["talks"], f"no line is listed, so the foot offers no keys: {asked}"
        assert not asked["footCut"], f"the foot's telling was cut: {asked}"
        assert 0 < asked["footEnds"] <= asked["footKeysAt"], (
            f"the foot's telling gave way to the keys, or ran under them: {asked}"
        )
        shell.send_key("ctrl-u")
        shell.launcher_until(
            lambda shown: shown["line"]["typed"] == "" and shown["line"]["about"] == HEARS
        )
        starts = f"start a cell: {task}"
        shell.send_chars(starts)
        shell.launcher_until(
            lambda shown: (
                shown["line"]["typed"] == starts and shown["line"]["about"] == STARTS_UNLISTED
            )
        )
        shell.send_key("ctrl-u")
        shell.launcher_until(
            lambda shown: shown["line"]["typed"] == "" and shown["line"]["about"] == HEARS
        )
        # A colon after its cell wouldn't start this one anywhere, so the foot names none.
        turned = "start a cell or wait?"
        shell.send_chars(turned)
        shell.launcher_until(
            lambda shown: (
                shown["line"]["typed"] == turned and shown["line"]["about"] == ASKS_VOID_ALONE
            )
        )
    finally:
        shell.send_key("ctrl-u")
        shell.launcher_until(lambda shown: shown["line"]["typed"] == "")
        shell.as_account(line)
        shell.launcher_until(lambda shown: not shown["line"]["up"])


# The carries the node ordered, as it keeps them (mycelium's carry::ordered), in its state.
CARRIES = STATE / "mycelium/carries.jsonl"


def here() -> str:
    """Give the name the node goes by, as it recorded it for every command on the machine."""
    return (STATE / "mycelium/machine").read_text().strip()


def touched(address: str) -> None:
    """Lay a session's presence again, its state said to have begun now, so the node reads anew.

    The node reads its carries again only as a session it holds changes, and a presence's
    `at` alone is none of a session's, so its `since` moves.
    """
    record = laid_record(address)
    record["at"] = datetime.now(UTC).isoformat()
    record["since"] = record["at"]
    laid_whole(address, record)


def kept(*carries: Json) -> None:
    """Keep these carries whole, as the node keeps those it ordered, and have it read them."""
    laid = CARRIES.with_suffix(".tmp")
    laid.parent.mkdir(parents=True, exist_ok=True)
    laid.write_text("".join(f"{json.dumps(carry)}\n" for carry in carries))
    laid.rename(CARRIES)
    touched("LISTEN")


def ordered(address: str, ago: int, **said: str) -> Json:
    """Give a carry of a session the node ordered `ago` seconds ago, by its orchestrator."""
    at = datetime.now(UTC) - timedelta(seconds=ago)
    return {
        "at": at.isoformat().replace("+00:00", "Z"),
        "by": "BOSSES",
        "session": f"s-{address.lower()}",
        "address": address,
        "quest": f"QEST-20261107-{address}",
        **said,
    }


def in_agents(shell: Shell) -> None:
    """Open Agents as it stands this late in the run, whatever sessions the cases before laid."""
    shell.as_account(shell.ipc("collection", "agents"))
    shell.launcher_ready()
    shell.launcher_until(lambda shown: shown["held"] == ["agents"])


def on_carried(shell: Shell, today: str) -> None:
    """Open Agents and rest on Health's Carried, once it says how many were carried today."""
    in_agents(shell)
    shell.down_to("Health")
    shell.step_in()
    shell.launcher_until(
        lambda shown: shown["held"] == ["agents", "Health"] and "Carried" in shown["rows"]
    )
    shell.down_to("Carried")
    shell.launcher_until(lambda shown: (shown["selected"] or {}).get("side") == today)


@pytest.fixture
def carried() -> Iterator[None]:
    """Keep two carries for one case: Listening Quest's arrived here, Paused Quest's to go.

    Each case's own, so no other case's rows count a carry. The node may keep the carry back
    it was asked for after, so the next case lays its own file whole rather than wait on none.
    """
    kept(
        ordered("LISTEN", 120, **{"from": "tern", "to": here(), "why": "it needs the camera"}),
        ordered("PAUSED", 60, **{"from": here(), "to": "tern", "why": "tern sits idle"}),
    )
    yield
    CARRIES.unlink(missing_ok=True)
    touched("LISTEN")


@pytest.mark.usefixtures("carried", "at_shots_scale")
def test_carried_lists_each_carry_newest_first_and_carries_an_arrived_one_back_in_one_act(
    shell: Shell, shoot: Callable[[str], None]
) -> None:
    """Carried lists each carry where it went, by whom and why; Return carries one back.

    An arrived carry offers Carry Back alone, asked of the node; one about to go only opens,
    offering no Carry Back, and Carry Back says so in place while the node is asked (DCU5J4,
    items 1 and 2).
    """
    # Health's check counts the day's carries this machine's node kept, on their way or
    # arrived, and says them as from here.
    on_carried(shell, "2 from here today")
    took = presented_after(shell, "ret")
    logging.getLogger(__name__).info("LAB the step into Carried was presented %s ms on", took)
    shell.launcher_until(lambda shown: shown["rows"][:2] == ["Paused Quest", "Listening Quest"])
    going = shell.showing()["selected"]
    assert going["note"] == "carried to tern by Orchestrating Quest \u00b7 tern sits idle", going
    assert not [act for act in going["told"] if act.endswith("carry back")], going
    shoot("agents-carried")
    shell.down_to("Listening Quest")
    arrived = shell.showing()["selected"]
    assert arrived["note"] == (
        f"carried to {here()} by Orchestrating Quest \u00b7 it needs the camera"
    ), arrived
    assert arrived["told"][:1] == ["\u21b5 carry back"], arrived
    # Carry Back changes where a session runs, so Return from the find only lands on it
    # (Launcher.qml's lands) and normal's Return asks the node, the row becoming "carrying
    # back" while it's asked. The node here answers tern, no machine of its, at once, and the
    # row reads as it did again before a poll may see it (the whole run, 2026-11-16), so the
    # shell's own reports say it: the row becoming, then not, in the node's words, which only
    # its answer gives. How each answer ends it is tests/carry-back.qml's.
    shell.normal()
    # An act's Return is no key the launcher times to its frame (Launcher.qml's keyTimed), so
    # this is the most it took: when the case read the report, its polls of the log in.
    since = shell.mark()
    began = time.monotonic()
    shell.send_key("ret")
    shell.reported(f"becoming {arrived['is']}", lambda rest: rest == "", since)
    took = round((time.monotonic() - began) * 1000)
    logging.getLogger(__name__).info("LAB Carry Back was reported becoming %s ms on", took)
    shell.reported(f"not become {arrived['is']}: ", bool, since)


@pytest.mark.usefixtures("carried")
def test_typing_in_carried_finds_a_carry_among_its_rows_and_return_carries_it_back(
    shell: Shell,
) -> None:
    """Typing in Carried finds among the carries it lists, and Return carries the one found back.

    The seam reaches a carry two ways: stepped down to under Health's Carried, and by typing
    among the rows Carried shows. The first is the case before this one's; this presses the
    second, since a carry found by its letters is still the daemon's row and must offer and do
    the act the listed one does.
    """
    on_carried(shell, "2 from here today")
    shell.step_in()
    shell.launcher_until(lambda shown: shown["rows"][:2] == ["Paused Quest", "Listening Quest"])
    shell.type_in("listening", selecting="Listening Quest")
    shown = shell.showing()
    assert "Paused Quest" not in shown["rows"], f"typing kept a carry it didn't find: {shown}"
    arrived = shown["selected"]
    assert arrived["note"] == (
        f"carried to {here()} by Orchestrating Quest \u00b7 it needs the camera"
    ), f"the carry found doesn't read as the one listed: {arrived}"
    assert arrived["told"][:1] == ["\u21b5 carry back"], f"it offers no Carry Back: {arrived}"
    # Return from the find only lands on a row whose act changes where a session runs, so the
    # act is pressed from normal, and the shell's own reports say it was asked of the node and
    # what the node answered, as in the case before this one.
    since = shell.mark()
    pressed_in_normal(shell)
    shell.reported(f"becoming {arrived['is']}", lambda rest: rest == "", since)
    shell.reported(f"not become {arrived['is']}: ", bool, since)


# How long For You's rows must stand unchanged before they count as made, and how long they
# may take to: For You is made again as Agents' rows are, which had drawn a carry within a
# poll of Carried serving it, but a loaded builder can be slower than any one watch.
FOR_YOU_STILL = 3
FOR_YOU_MADE = 30


def for_you_made(shell: Shell) -> list[str]:
    """Wait until For You's rows have stood unchanged a while, and give them."""
    deadline = time.monotonic() + FOR_YOU_MADE
    rows, still_since = cast("list[str]", shell.showing()["rows"]), time.monotonic()
    while time.monotonic() - still_since < FOR_YOU_STILL:
        assert time.monotonic() < deadline, f"For You never stopped changing: {rows}"
        time.sleep(0.2)
        now = cast("list[str]", shell.showing()["rows"])
        if now != rows:
            rows, still_since = now, time.monotonic()
    return rows


def quest_listed(quest: Json) -> str:
    """Add a quest to what the harness keeps of its quests, giving the file as it was before."""
    listed = WORKFLOW / "quests.json"
    before = listed.read_text()
    quests = json.loads(before)
    quests["quests"].append(quest)
    laid = listed.with_suffix(".tmp")
    laid.write_text(json.dumps(quests))
    laid.rename(listed)
    return before


def test_a_carry_asks_nothing_so_it_stays_out_of_for_you_and_goes_by_its_quest(
    shell: Shell,
) -> None:
    """A carry under way is in Health's Carried by its quest's title, and never in For You.

    It asks nothing of Joel: five in To Read read "A Session on Its Way" hours after they went
    (Joel, 2026-11-23 21:52: "how does it provide me with anything useful?"). A carried
    session runs elsewhere under another id, so no row of the tree's names it; its quest does.
    """
    before = quest_listed(
        {"id": "QEST-20261107-AFLOAT", "address": "AFLOAT", "title": "Afloat Quest",
         "status": "active"}
    )  # fmt: skip
    try:
        kept(
            ordered("AFLOAT", 90, **{"from": "tern", "to": here(), "why": "it needs the camera"}),
            ordered("PAUSED", 60, **{"from": here(), "to": "tern", "why": "tern sits idle"}),
        )
        # Served first, so a For You holding them is For You's own miss: these two, not the
        # case before's, which the node may not yet have read gone.
        on_carried(shell, "2 from here today")
        # Carried still holds the case before's two, and is watched again only as it's stepped
        # into, so the answer a frame after the step is the place being made, as it ships: the
        # bound, off for every other case, is set far out, and theirs never stand dimmed above.
        shell.as_account(shell.ipc("makingWithin", "600000"))
        shell.step_in()
        # Afloat Quest's session runs nowhere yet, so only its quest names its carry.
        shell.launcher_until(lambda shown: shown["rows"] == ["Paused Quest", "Afloat Quest"])
        shell.close_launcher()
        # Among what needs him, and among what is left for him to see.
        in_needs(shell)
        rows = for_you_made(shell)
        shell.close_launcher()
        in_interest(shell)
        rows += for_you_made(shell)
        # To Read holds the looks that ask nothing too, so only a carry's name in it fails.
        if "To Read" in rows:
            shell.down_to("To Read")
            shell.step_in()
            rows += for_you_made(shell)
        carries = {"Afloat Quest", "A Session on Its Way"} & set(rows)
        assert not carries, f"a carry stood in For You: {rows}"
    finally:
        shell.as_account(shell.ipc("makingWithin", "0"))
        CARRIES.unlink(missing_ok=True)
        laid = (WORKFLOW / "quests.json").with_suffix(".tmp")
        laid.write_text(before)
        laid.rename(WORKFLOW / "quests.json")
        touched("LISTEN")


def test_a_landing_read_finds_each_landings_session_in_one_look(shell: Shell) -> None:
    """A landing read keeps Landed's rows again looking through the sessions once, not each time.

    Reading one changes the landings, so each is kept again, and each looked for its session
    among all of Joel's: 2,600 landings by about 120 sessions took 40 of the 87 ms To Try's
    Return spent to its frame (2026-11-15). It's the module's last case, since the landing
    it reads, two days old, then reads as read.
    """
    # The cases before laid sessions of their own, so Agents' first rows are theirs by now.
    shell.as_account(shell.ipc("collection", "agents"))
    shell.launcher_ready()
    shell.launcher_until(lambda shown: shown["held"] == ["agents"] and "Landed" in shown["rows"])
    shell.down_to("Landed")
    shell.step_in()
    # It's two days old, so it's in its day.
    day, _ = earlier_days()[0]
    shell.launcher_until(lambda shown: day in shown["rows"])
    shell.down_to(day)
    shell.step_in()
    earliest = "Earlier change 0."
    shell.launcher_until(lambda shown: earliest in shown["rows"])
    shell.down_to(earliest)
    launcher_on_niri.weighed_held_still(shell)
    looked, sought = landings_looked(shell), sessions_sought(shell)
    # It goes nowhere, so normal's Return reads it and keeps the launcher.
    shell.normal()
    shell.send_key("ret")
    deadline = time.monotonic() + 10
    while landings_looked(shell) == looked:
        assert time.monotonic() < deadline, "reading a landing kept no landing again"
        time.sleep(0.1)
    launcher_on_niri.weighed_held_still(shell)
    # Each keeping looks at every landing and through the sessions once, where looking for
    # each landing's own looked through them all again, once a landing at least. The row
    # selected looks its own up live a few times besides, as its verbs are read: 4 times
    # once, when a walk soon after midnight left 7 landings in the day (2026-11-19). The day
    # holds all of EARLIER now, so half of them leaves room both ways.
    looked = landings_looked(shell) - looked
    sought = sessions_sought(shell) - sought
    times = sought / len(held_by_node())
    assert looked >= EARLIER, f"reading a landing kept {looked} landings, not its day's"
    assert times < looked / 2, (
        f"keeping {looked} landings looked through the sessions {times}x, not under half"
    )


def on_wake(shell: Shell, name: str) -> int:
    """Find a parked cell, step into its page and land on its Wake, and give a mark of then.

    Found by typing, it stands dormant and its Return goes to it. Its page's last row is Wake,
    which changes what runs, so Return from the find only lands on it (Launcher.qml's lands).
    """
    row = found(shell, name.lower(), name)
    assert (row["verb"], row["side"]) == ("go to", "dormant"), row
    shell.step_in("ctrl-bracketright")
    shell.launcher_until(
        lambda shown: shown["held"] == ["agents", "Cells", name] and shown["rows"][-1:] == ["Wake"]
    )
    # Park stands on a cell that listens, and never beside Wake.
    assert "Park" not in shell.showing()["rows"], shell.showing()["rows"]
    shell.down_to("Wake")
    assert shell.showing()["selected"]["told"][:1] == ["\u21b5 wake"], shell.showing()["selected"]
    first = shell.mark()
    shell.send_key("ret")
    shell.launcher_until(
        lambda shown: (
            shown["mode"] == "normal"
            and (shown["selected"] or {}).get("told", [])[:1] == ["\u21b5 wake"]
            and not shown["landedFresh"]
        )
    )
    return first


def test_a_parked_cells_page_holds_wake_which_a_return_lands_on_and_a_second_asks(
    shell: Shell,
) -> None:
    """Wake is a row of a parked cell's page: a Return lands on it, and a second asks the wake.

    A parked cell stands dormant and is gone to by Return, which wakes one asleep in its
    window; Wake is its page's last row, where Park stands on one that listens (the seam's
    "Where Today's Acts Go"). A parked session stands apart from the fixture's, so it's laid
    here and taken away after, leaving every other case's rows as they were. It's parked as
    pi parks one, its process gone and its mark laid, so the node holds it parked and the
    launcher waits for it to wake. Only its holder wakes it, and no holder keeps this one, so
    the node refuses the wake. It's fenced, and the shell brings no fenced session back by
    itself, so the launcher says why on its foot at once, Wake still its page's row.
    """
    PARKS.mkdir(parents=True, exist_ok=True)
    (PARKS / "s-parked.json").write_text("{}")
    lay("PARKED", "Parked Quest", {"state": "parked", "fence": "fence"}, closed=True)
    try:
        first = on_wake(shell, "Parked Quest")
        # A wake asked is said as becoming in the same call that asks it, before anything is
        # drawn (Agents' wakeNow), so none said by now shows the first Return only landed.
        landed, second = shell.said_since(first)
        assert not [one for one in landed if one.startswith("becoming agent:PARKED")], landed
        shell.send_key("ret")
        # Said without the address the node's refusal opens with, which means nothing to Joel
        # and which the row already stands for (SessionRow.reasonOf).
        unheld = "isn't parked with a holder to wake it this boot"
        # Fenced, with no holder, it's reopened by its own id under its fence instead, and
        # with no session file of its own that's refused too (Sessions' reopensUnwoken).
        shell.reported(
            "couldn't reopen PARKED: ",
            lambda why: why == "no session file or folder of its own",
            first,
        )
        # Its row, drawn as woken from the second Return, is taken back at once, not after
        # the half minute a wake is waited for.
        shell.reported(
            "not become agent:PARKED: ",
            lambda why: why == unheld,
            first,
            timeout=timedelta(seconds=5),
        )
        shell.launcher_until(
            lambda shown: (
                any(unheld in said.replace("\u00a0", " ") for said in shown["saying"])
                and not any("PARKED" in said for said in shown["saying"])
                and (shown["selected"] or {}).get("name") == "Wake"
            )
        )
        # The second Return asked the one wake: one becoming, one refusal.
        said, _ = shell.said_since(second)
        becoming = [one for one in said if one.startswith("becoming agent:PARKED")]
        assert len(becoming) == 1, said
    finally:
        (PRESENCE / "parked.json").unlink(missing_ok=True)
        (PARKS / "s-parked.json").unlink(missing_ok=True)
        shell.close_launcher()
        left_the_node("s-parked")


def test_a_wake_left_asleep_for_its_fence_is_taken_back_at_once_by_its_name(
    shell: Shell,
) -> None:
    """A Wake the shell won't do, since the session names no fence, is taken back at once.

    Its record names no fence it could come back under, so reopening it might bring it back
    looser than it ran, and the shell leaves it asleep (Sessions' reopensUnwoken). The row
    drawn as woken from Joel's Return is taken back as a refused Wake's is, rather than
    reading listening for the half minute a wake is waited for, and the foot says why by the
    session's name, never its address.
    """
    PARKS.mkdir(parents=True, exist_ok=True)
    (PARKS / "s-unsaid.json").write_text("{}")
    lay("UNSAID", "Unsaid Quest", {"state": "parked"}, closed=True)
    try:
        first = on_wake(shell, "Unsaid Quest")
        shell.send_key("ret")
        shell.reported(
            "left UNSAID asleep, ",
            lambda why: why == "whose record names no fence it can come back under",
            first,
        )
        sandbox = "it might come back outside its sandbox"
        shell.reported(
            "not become agent:UNSAID: ",
            lambda why: why == sandbox,
            first,
            timeout=timedelta(seconds=5),
        )
        shell.launcher_until(
            lambda shown: (
                any("Unsaid Quest" in said.replace("\u00a0", " ") for said in shown["saying"])
                and any(sandbox in said.replace("\u00a0", " ") for said in shown["saying"])
                and not any("UNSAID" in said for said in shown["saying"])
                and (shown["selected"] or {}).get("name") == "Wake"
            )
        )
    finally:
        (PRESENCE / "unsaid.json").unlink(missing_ok=True)
        (PARKS / "s-unsaid.json").unlink(missing_ok=True)
        shell.close_launcher()
        left_the_node("s-unsaid")


# How long the node is given to let go a session whose presence was taken away: its watch
# names the file, and it hands a change of presence on within half a second.
LEAVING = timedelta(seconds=10)
# How long a session still held then is watched on, only to say what became of it: past the
# minute at which the node lists its presence folder whole, which reads what no watch named.
LISTED_WHOLE = timedelta(seconds=65)


def left_the_node(session: str) -> None:
    """Wait until the node no longer holds a session laid for one case, as the next begins."""
    began = time.monotonic()
    while f"session:{session}" in held_by_node():
        if time.monotonic() - began >= LEAVING.total_seconds():
            pytest.fail(still_held(session, began))
        time.sleep(0.1)


def still_held(session: str, began: float) -> str:
    """Say what the node holds of a session it never let go, and whether it did a minute on.

    The wait ran out once in a gate that ran its cases no slower than any other, and said
    only that the node held the session (#13597's second step, 17 December): not whether
    its presence file was gone, what the node had read of it, or whether the node's own
    listing of the folder, made each minute, let go what its watch had not. Each is a
    cause of its own, the case's, the node's judgement or its watch, and a longer wait
    hides the last two. So it says all three, at the cost of a minute in a run that failed.
    """
    key = f"session:{session}"
    file = PRESENCE / f"{session.removeprefix('s-')}.json"
    stands = "still stands" if file.exists() else "is gone"
    record = next((one for one in said_by_node() if one.get("key") == key), {})
    says = {name: record.get(name) for name in ("state", "standing", "here", "at")}
    until = began + (LEAVING + LISTED_WHOLE).total_seconds()
    while (held := key in held_by_node()) and time.monotonic() < until:
        time.sleep(0.5)
    waited = f"{time.monotonic() - began:.1f} s after its wait began"
    became = f"was held still {waited}" if held else f"was let go {waited}"
    return (
        f"the node still holds {session} {LEAVING.total_seconds():.0f} s on: its presence "
        f"file {file.name} {stands}, its record says {says}, and it {became}"
    )


def test_an_asking_sessions_return_goes_to_it_with_its_question_in_sight(
    shell: Shell, shoot: Callable[[str], None]
) -> None:
    """A session asking Joel a question is gone to, where it asks, on one Return.

    Its Return is Go To, said so on its foot, and what it asked is its row's note, in sight
    before he presses it, so he knows what he's going to answer: found by typing, and listed
    in Cells among those that need him. Its drawer leads with what it needs him for, no fact
    between that and its ask. This one runs in no window the
    sandbox can reach, so Go To says so on the next opening, which shows Return did go to it;
    raising a window is the desktop VM tests'. What it says is drawn inside the room the
    foot has for it: by a long name it ran over the facts at its left and past the card's
    edge, unreadable (WCJQSG's ruling [d769b455]).
    """
    wants = {"kind": "question", "since": datetime.now(UTC).isoformat(), "said": "Which way?"}
    lay("ASKING", "Asking Quest", {"state": "listening", "busy": False, "wants": wants})
    try:
        # Listed in Cells, where those that need him stand under how the rest stand.
        opened(shell)
        shell.step_in()
        shell.launcher_until(lambda shown: "Asking Quest" in shown["rows"])
        shell.down_to("Asking Quest")
        # The row is the daemon's and leads with its Answer, and the shell's own record of
        # the session comes after the row is listed on a loaded machine: its foot said
        # answer until then (VQWU3R's gate, 2026-12-14). It says go to before the record
        # comes as after, which the case pressing Return in that moment holds, so this
        # waits only on the cursor's row being read.
        shell.launcher_until(lambda shown: (shown["selected"] or {}).get("verb") == "go to")
        listed = cast("Json", shell.showing()["selected"])
        assert (listed["verb"], listed["note"], listed["hue"]) == (
            "go to",
            "Which way?",
            "alert",
        ), listed
        shell.close_launcher()
        row = found(shell, "asking quest", "Asking Quest")
        assert row["verb"] == "go to", row
        assert row["told"][:1] == ["\u21b5 go to"], row
        assert row["note"] == "Which way?", f"the question is out of sight: {row}"
        shell.launcher_until(rested_on("Asking Quest"))
        shown = shell.showing()
        assert shown["drawer"]["facts"][:1] == ["Needs You For"], shown["drawer"]
        assert shown["selected"]["note"] == "Which way?", shown["selected"]
        # Its drawer's line says the Return its foot does, where it named the answer the
        # daemon leads its acts with, which a question with nothing to pick has none of here.
        named = acts_named(shown["drawer"])
        assert named[:1] == ["\u21b5 Go To"], named
        assert "Answer" not in named, named
        # In sight: drawn on its row, whole, not only held in the row's data.
        laid = json.loads(shell.as_account(shell.ipc("laidOut")))["rows"]
        asked = [
            word
            for one in laid
            for word in one["words"]
            if re.sub("<[^>]*>", "", word["text"]) == "Which way?"
        ]
        assert asked, laid
        assert not any(word["cut"] for word in asked), asked
        shell.send_key("ret")
        shell.launcher_until(lambda shown: not shown["open"])
        shell.as_account(shell.ipc("collection", "agents"))
        shell.launcher_ready()
        # Named by its row's name, not its address, which means nothing to Joel.
        shell.launcher_until(
            lambda shown: (
                any(
                    "Asking Quest not opened" in said.replace("\xa0", " ")
                    for said in shown["saying"]
                )
                and not any("ASKING" in said for said in shown["saying"])
            )
        )
        told = shell.showing()
        room = told["keysRoom"]
        # Told whole it's wider than its room, or this case would hold with nothing cut.
        assert room["told"] > room["left"], f"what it says fits whole, so nothing is cut: {room}"
        assert 0 < room["drawn"] <= room["left"], f"what it says runs past its room: {room}"
        # Cut at whole words behind an ellipsis, its name down to its first word at the least.
        drawn = [said.replace("\xa0", " ") for said in told["hints"]]
        assert len(drawn) == 1, f"the tell isn't alone on the foot: {drawn}"
        assert drawn[0].startswith("Asking"), f"the tell lost its name's first word: {drawn}"
        assert drawn[0].endswith("\u2026"), f"the tell was fitted without an ellipsis: {drawn}"
        shoot("tell-fits")
    finally:
        (PRESENCE / "asking.json").unlink(missing_ok=True)
        shell.close_launcher()
        left_the_node("s-asking")


# What a session asks at length, as the harness writes it in its want: paragraphs, a list
# indented under one, a run of blank lines, and the one line its row says last.
LONG_ASK = (
    "It's on main, and two ways lead on from here.\n\nTwo ways on:\n"
    "  - left, which keeps the old rows\n  - right, which draws them again\n\n\n\n"
    "The first is less to undo.\n\nThe second reads better.\n\nWhich way?"
)
# The same as its drawer says it: each run of blank lines one, its list indented as written.
LONG_ASK_DRAWN = LONG_ASK.replace("\n\n\n\n", "\n\n")
# A session's name too long for two lines of its drawer's title.
LONG_NAME = (
    "A quest of its own whose name runs on past the two lines a title is cut to,"
    " so that its end would be lost to a mark for as long as its session asks"
)
# How far apart a drawer's title sets its lines (Theme.level.title.pitch), and how near a
# reported length is, which the shell says to a hundredth.
TITLE_LEADING = 24
NEAR = 0.02
# The lines a drawer's prose shows while its fold is shut (Drawer.qml's proseMost).
PROSE_AT_REST = 5


def test_a_session_asking_at_length_says_all_of_it_in_its_drawer(shell: Shell) -> None:
    """A session asking at length says all of it in its drawer: five lines at rest, z a the rest.

    Its drawer said only its one line, so Joel opened a session that had asked for him and had
    to ask it what for (2026-12-11). Its name stays whole over the ask, as it is over what its
    quest is about, and the fold is left shut, as it was found. Here and not in a unit case,
    since only the shell's own drawer says how many lines Qt laid its name and its prose in.

    Its glance gives way to the ask: it says what it stands on and how full it is, which
    under a whole name laid the ask's first line below the drawer's foot, so he read every
    fact but what it asked ("You needed me for somtehing?", 2026-12-11). What it needs him
    for stands alone over the ask, and the rest leads its fold.
    """
    since = datetime.now(UTC).isoformat()
    wants = {"kind": "question", "since": since, "said": "Which way?", "asked": LONG_ASK}
    said = {"state": "listening", "busy": False, "wants": wants, "strip": STRIP, "usage": FULL}
    lay("ATLENGTH", LONG_NAME, said)

    def asks_at_rest(shown: Json) -> bool:
        drawer = shown["drawer"]
        return (
            (shown["selected"] or {}).get("name") == LONG_NAME
            and drawer["body"] == LONG_ASK_DRAWN
            and drawer["folded"] is True
            and drawer["bodyLines"] == PROSE_AT_REST
        )

    try:
        # By its name's first words, which no other cell the run left in Agents begins with.
        found(shell, "a quest of its own whose name", LONG_NAME)
        shell.launcher_until(asks_at_rest)
        drawer = shell.showing()["drawer"]
        drawn = str(drawer["bodyDrawn"])
        assert drawn.endswith("\u2026"), f"its ask isn't cut at rest: {drawer}"
        assert any(line.startswith("  - left") for line in drawn.splitlines()), (
            f"its list lost its indent as drawn: {drawn!r}"
        )
        lines = drawer["lines"]
        assert float(lines["titleLast"]) - float(lines["title"]) >= 2 * TITLE_LEADING - NEAR, (
            f"its name is cut to two lines while it asks: {lines}"
        )
        assert drawer["facts"] == ["Needs You For"], (
            f"a fact stands between what it needs him for and its ask: {drawer['facts']}"
        )
        # The drawer's last slot says what stands hidden under its foot, a fact or a line
        # of its words at rest: it says nothing, so every line of the ask at rest is in
        # sight, whatever pitch they are laid at.
        hidden = (float(lines["words"]) >= float(drawer["foot"]), drawer["moreSays"])
        assert hidden == (False, ""), (
            f"its ask at rest runs under its drawer's foot: {lines}, foot {drawer['foot']},"
            f" hiding {drawer['moreSays']!r}"
        )
        shell.normal()
        shell.send_chars("za")
        shell.launcher_until(
            lambda shown: (
                shown["drawer"]["folded"] is False
                and shown["drawer"]["bodyLines"] >= len(LONG_ASK_DRAWN.splitlines())
            )
        )
        # What gave way to the ask leads the fold, so none of it is lost.
        gave_way = ["Waiting On", "Last Landing"]
        opened = shell.showing()["drawer"]["nerd"]
        assert [*opened[: len(gave_way)], "Context" in opened] == [*gave_way, True], (
            f"what gave way to its ask doesn't lead its fold: {opened}"
        )
        shell.send_chars("za")
        shell.launcher_until(asks_at_rest)
        shell.on_find()
    finally:
        # The fold is the shell's and not a row's: left open by a failure between the two
        # z a, it would stand open under every case after this one.
        left = shell.showing()
        if left["open"] and left["drawer"]["folded"] is False:
            shell.normal()
            shell.send_chars("za")
        (PRESENCE / "atlength.json").unlink(missing_ok=True)
        shell.close_launcher()
        left_the_node("s-atlength")


def test_a_step_into_a_landing_to_try_leaves_it_unread_and_its_step_under_him(
    shell: Shell,
) -> None:
    """Ctrl+] into a landing in For You's To Try, its drawer out, leaves it unread.

    A landing was read once its drawer left it, and the drawer goes in as a row is stepped
    into, so the step read it: its row left To Try while Joel stood in its step, and To Try,
    then holding nothing, was left for For You, as a row there whose last row goes is, so the
    step went from under him. Its Open then walks to it in Landed, which reads it.
    """
    trying = "Step into what to try."
    landing = {
        "at": datetime.now(UTC).isoformat(),
        "ref": "core.nix#6051",
        "what": "A Step Keeps Its Landing",
        "person": f"{trying} It stays.",
        # Said as one to try: said after the daemon started, one of no kind asks nothing.
        "noticeKind": "interest",
    }
    lay("TRYSTP", "Trying Quest", {"state": "listening", "busy": False, "landings": [landing]})
    try:
        in_interest(shell)
        shell.launcher_until(lambda shown: "To Try" in shown["rows"])
        shell.down_to("To Try")
        shell.step_in()
        # The landing every case finds laid may stand here too: no rest reads it, so it
        # waits wherever no case before this one pressed Return on it.
        shell.launcher_until(lambda shown: trying in shown["rows"])
        shell.down_to(trying)
        shell.launcher_until(
            lambda shown: (
                (shown["drawer"] or {}).get("out") is True and shown["drawer"]["title"] == trying
            )
        )
        stood = [*shell.showing()["held"], trying]
        shell.normal()
        shell.step_in("ctrl-bracketright")
        shell.launcher_until(lambda shown: shown["held"] == stood and shown["rows"][:1] == ["Open"])
        # A read is a round trip to the agents daemon and back, so it's waited past.
        time.sleep(PAST_A_ROUND_TRIP)
        held = shell.showing()
        assert held["held"] == stood, f"the landing's step went from under him: {held}"
        assert held["rows"][:1] == ["Open"], f"the step's acts changed: {held}"
        # Its Open walks to it where it lives and reads it, so it's in History.
        shell.send_key("ret")
        shell.launcher_until(lambda shown: shown["held"] == ["agents", "Landed", trying])
        shell.close_launcher()
        in_history(shell)
        shell.launcher_until(lambda shown: trying in shown["rows"])
    finally:
        (PRESENCE / "trystp.json").unlink(missing_ok=True)
        shell.close_launcher()
        left_the_node("s-trystp")


def pointer_over_the_rows(shell: Shell) -> None:
    """Pass the pointer down the launcher's card, over every row, and rest it on the first.

    Through a virtual pointer (WLRCTL), which moves by a distance, so it's taken to the top
    left corner first and is at the same point from wherever it was left.
    """
    card = shell.showing()["card"]
    wlrctl = os.environ["WLRCTL"]
    corner = launcher_on_niri.TO_THE_CORNER
    across = (card["left"] + card["right"]) // 2
    tall = card["foot"] - card["top"]
    shell.as_account(f"{wlrctl} pointer move {corner} {corner}")
    shell.as_account(f"{wlrctl} pointer move {across} {int(card['top'])}")
    for _ in range(POINTER_STOPS - 1):
        shell.as_account(f"{wlrctl} pointer move 0 {int(tall // POINTER_STOPS)}")
    shell.as_account(f"{wlrctl} pointer move {corner} {corner}")
    shell.as_account(f"{wlrctl} pointer move {across} {int(card['top'] + tall // FIRST_ROW)}")


# dd on a row of For You that it ends nothing on says why in that row's own words, where it
# said "nothing to end" on every one (O3RDTN's design, 2026-12-18): a menu holds entries and
# is none, so its foot says what dd clears and how to step in.


def test_dd_on_a_menu_of_for_you_says_what_it_clears(shell: Shell) -> None:
    """Dd on Needs You's menu says dd clears an entry, not a menu, and that Return steps in."""
    in_for_you(shell)
    shell.down_to(NEEDS)
    shell.normal()
    shell.send_chars("dd")
    shell.launcher_until(
        lambda shown: shown["operated"].endswith("dd clears an entry, not a menu \u00b7 \u21b5 in")
    )
    shell.close_launcher()


def test_a_thing_to_try_is_read_by_his_return_alone_wherever_the_selection_or_pointer_rests(
    shell: Shell,
) -> None:
    """A landing in To Try is read by Joel's Return on it, and by nothing that only rests there.

    The selection resting on a row brings its drawer out unasked, and a landing was read once
    that drawer left it: an arrow past it took it out of To Try (Joel, 2026-12-18: "some just
    hovering over them marks them as read"). So the selection rests on one landing and moves
    on by his arrow, the pointer passes over every row and rests on one, and only the landing
    his Return is pressed on is read, which is also the one his keys left selected, the
    pointer having moved no selection. That it's unread is seen once the other's read has come
    back from the agents daemon, which was asked after it, so no wait is timed.
    """
    # Each line opens with an act the agents daemon reads as asking him to try (landed.rs's
    # ACTS), or it serves no try of it and the landing never waits in To Try.
    rested, pressed = "Move past what to try.", "Press Return on what to try."
    landed = datetime.now(UTC)
    landings = [
        {
            "at": (landed - timedelta(minutes=1)).isoformat(),
            "ref": "core.nix#6052",
            "what": "A Rest Reads Nothing",
            "person": f"{rested} It stays to try.",
            # Said as one to try: said after the daemon started, one of no kind asks nothing.
            "noticeKind": "interest",
        },
        {
            "at": landed.isoformat(),
            "ref": "core.nix#6053",
            "what": "A Return Reads",
            "person": f"{pressed} It goes to History.",
            "noticeKind": "interest",
        },
    ]
    lay("RESTED", "Resting Quest", {"state": "listening", "busy": False, "landings": landings})

    def drawn(title: str) -> Callable[[Json], bool]:
        return lambda shown: (
            (shown["drawer"] or {}).get("out") is True and shown["drawer"]["title"] == title
        )

    # The landing every case finds laid may stand in To Try beside these: no rest reads
    # it, so it waits wherever no case before this one pressed Return on it.
    def in_to_try(waiting: list[str], read: str = "") -> None:
        in_interest(shell)
        shell.launcher_until(lambda shown: "To Try" in shown["rows"])
        shell.down_to("To Try")
        shell.step_in()
        shell.launcher_until(
            lambda shown: set(waiting) <= set(shown["rows"]) and read not in shown["rows"]
        )

    try:
        in_to_try([rested, pressed])
        # The selection rests on the one, its drawer out unasked, and his arrow moves it on.
        shell.down_to(rested)
        shell.launcher_until(drawn(rested))
        shell.down_to(pressed)
        shell.launcher_until(drawn(pressed))
        pointer_over_the_rows(shell)
        # His Return goes to the one his keys left selected, whatever the pointer is over.
        shell.send_key("ret")
        shell.launcher_until(lambda shown: shown["held"] == ["agents", "Landed", pressed])
        shell.close_launcher()
        in_history(shell)
        shell.launcher_until(lambda shown: pressed in shown["rows"])
        history = shell.showing()["rows"]
        assert rested not in history, (
            "a thing to try was marked read with no key of his, by where the selection or "
            f"the pointer rested: {history}"
        )
        shell.close_launcher()
        # It waits in To Try until his own Return on it, which reads it.
        in_to_try([rested], read=pressed)
        shell.down_to(rested)
        shell.send_key("ret")
        shell.launcher_until(lambda shown: shown["held"] == ["agents", "Landed", rested])
        shell.close_launcher()
        in_history(shell)
        shell.launcher_until(lambda shown: rested in shown["rows"])
    finally:
        corner = launcher_on_niri.TO_THE_CORNER
        shell.as_account(f"{os.environ['WLRCTL']} pointer move {corner} {corner}")
        (PRESENCE / "rested.json").unlink(missing_ok=True)
        shell.close_launcher()
        left_the_node("s-rested")


def gone_from(shown: Json, thing: str) -> bool:
    """Say whether the launcher shows this thing as gone: where it left, dimmed."""
    return any(one["is"] == thing and one["gone"] for one in shown["things"])


def read_as(shown: Json, name: str) -> str:
    """Give what the row of this name reads as, its count and side among it, or nothing."""
    reads = (str(one["reads"]) for one in shown["things"])
    return next((read for read in reads if read.startswith(name)), "")


def foot_tells(act: str) -> Callable[[Json], bool]:
    """Give the test that the selected row's foot tells this act, as "d put off"."""
    return lambda shown: act in (shown["selected"] or {}).get("told", [])


def test_dd_on_a_sessions_ask_in_for_you_puts_it_off_until_it_asks_anew(shell: Shell) -> None:
    """D on what a session asks takes it out of For You, and only a new ask brings it back.

    Every row asking for Joel in For You goes on one key and stays gone until the thing itself
    changes (Joel, 2026-12-06: rows "that are not removable"). A session's ask stands inside
    Agents there; its foot says d puts it off, dd does, and with its last row gone the launcher
    steps back out to For You, Agents dimmed where it left, rather than keeping the step as it
    was as though the key had done nothing. The same ask laid again stays out; one asked anew
    is back. That it stays out past the agents daemon's hour is held where Sessions is
    (tests/sessions.qml), since no case here waits an hour.
    """
    fold = "on:waitingOnYou:kind:agent"
    wants = {"kind": "approval", "since": datetime.now(UTC).isoformat(), "said": "May I ship it?"}
    lay("LEAVES", "Leaving Quest", {"state": "listening", "busy": False, "wants": wants})
    try:
        in_needs(shell)
        shell.launcher_until(lambda shown: "Agents" in shown["rows"])
        shell.normal()
        shell.down_to("Agents")
        shell.step_in()
        shell.launcher_until(lambda shown: shown["held"] == ["now", "For You", NEEDS, "Agents"])
        shell.down_to("Leaving Quest")
        shell.launcher_until(foot_tells("d put off"))
        shell.send_chars("dd")
        shell.launcher_until(
            lambda shown: shown["held"] == ["now", "For You", NEEDS] and gone_from(shown, fold)
        )
        shell.close_launcher()
        # The same ask laid again, its quest only named anew, stays out: Agents finds the
        # new name, so the shell has heard it, and For You holds no Agents.
        lay("LEAVES", "Leaving Still Quest", {"state": "listening", "busy": False, "wants": wants})
        # A put-off has no undo, so one put off by a slip is still found: typing finds its
        # session in Agents, whose row still says what it asks, its Return going to it as
        # an asking session's does, though it shouts for him no longer.
        slipped = found(shell, "leaving still", "Leaving Still Quest")
        assert (slipped["note"], slipped["verb"]) == ("May I ship it?", "go to"), slipped
        shell.close_launcher()
        in_needs(shell)
        assert "Agents" not in shell.showing()["rows"], shell.showing()["rows"]
        # Asked anew, it needs him again, while For You is still open.
        anew = {"kind": "question", "since": datetime.now(UTC).isoformat(), "said": "Which way?"}
        lay("LEAVES", "Leaving Still Quest", {"state": "listening", "busy": False, "wants": anew})
        shell.launcher_until(lambda shown: "Agents" in shown["rows"])
    finally:
        (PRESENCE / "leaves.json").unlink(missing_ok=True)
        shell.close_launcher()
        left_the_node("s-leaves")


def to_do_now(shell: Shell) -> int:
    """Open Now on For You's row and give how many it says are to do, none where it says none."""
    shell.as_account(shell.ipc("collection", "on"))
    shell.launcher_ready()
    shell.launcher_until(lambda shown: shown["held"] == ["now"] and "For You" in shown["rows"])
    shell.down_to("For You")
    return to_do_said(shell.showing())


def still_out(shell: Shell, out: int) -> None:
    """See For You count `out` to do and hold no Agents row, as with the row taken out."""
    to_do_now(shell)
    shell.launcher_until(lambda shown: to_do_said(shown) == out)
    into_needs(shell)
    assert "Agents" not in shell.showing()["rows"], shell.showing()["rows"]
    shell.close_launcher()


def to_do_said(shown: Json) -> int:
    """Give how many the selected row's side says are to do, none where it says none."""
    side = str((shown["selected"] or {}).get("side", ""))
    return int(side.split(" to do", maxsplit=1)[0]) if " to do" in side else 0


def asking_in_agents(shell: Shell, typed: str, name: str) -> tuple[str, str]:
    """Find a session in Agents by typing, and give its row's note and hue."""
    shell.as_account(shell.ipc("collection", "agents"))
    shell.launcher_ready()
    shell.type_in(typed, selecting=name)
    found = cast("Json", shell.showing()["selected"])
    shell.close_launcher()
    return (str(found["note"]), str(found["hue"]))


def heard_leave(shell: Shell, *addresses: str) -> None:
    """Open Agents until the shell has heard these sessions leave, then shut it.

    Shut, the shell hears Agents' rows only once a pace, so sessions that left a moment ago
    stand at the next opening until it catches up, dimmed where they were, and one arriving
    comes below every row listed, past the twenty rows a case reads. A case that laid several
    ends here, so the next opens on the rows as they stand.
    """
    theirs = {f"agent:{address}" for address in addresses}
    shell.as_account(shell.ipc("collection", "agents"))
    shell.launcher_ready()
    shell.launcher_until(
        lambda shown: not any(one["is"] in theirs and not one["gone"] for one in shown["things"])
    )
    shell.close_launcher()


def into_needs(shell: Shell) -> None:
    """Step into For You from its row in Now, as to_do_now leaves it selected, and on in."""
    shell.step_in()
    shell.launcher_until(lambda shown: shown["held"] == ["now", "For You"])
    in_menu(shell, NEEDS)


def test_needs_you_opens_by_its_name_through_for_you_and_minus_climbs_out(shell: Shell) -> None:
    """Asked for by its name, Needs You opens inside For You holding what needs him.

    Super+N asks for it so on a thing that opens where it came from, since what needs him
    stands inside For You's first menu (launcher/LetterPile.qml). Now leads the name
    through For You (Now.qml's leadsTo), which a walk only passes, so the menu is listed for
    the walk rather than as For You is stepped into; and - climbs back onto For You's menus.
    What the pile asks of the launcher is tests/now-moment.qml's; this is the path through it.
    """
    wants = {"kind": "question", "since": datetime.now(UTC).isoformat(), "said": "Which way?"}
    lay("NAMED", "Named Quest", {"state": "listening", "busy": False, "wants": wants})
    try:
        shell.as_account(shell.ipc("collection", "needsYou"))
        shell.launcher_ready()
        shell.launcher_until(
            lambda shown: shown["held"] == ["now", "For You", NEEDS] and "Agents" in shown["rows"]
        )
        shell.normal()
        shell.send_chars("-")
        shell.launcher_until(
            lambda shown: shown["held"] == ["now", "For You"] and NEEDS in shown["rows"]
        )
    finally:
        (PRESENCE / "named.json").unlink(missing_ok=True)
        shell.close_launcher()
        left_the_node("s-named")


def test_dd_on_agents_in_for_you_takes_the_row_out_until_a_session_asks_anew(shell: Shell) -> None:
    """D on Agents in For You takes the row out, what it holds off the count, until a new ask.

    Every row at For You's top goes on one key and stays gone (Joel, 2026-12-06), a row that
    holds rows too: its foot says d clears it, dd takes it out with nothing it holds ended, and
    For You's row counts what it held no longer, since a count he can't clear demands him as
    the row did. u puts it back. Out, it stays out through the shell's restart, and each session
    is still found in Agents, asking as it was. A session that wasn't there asking brings the
    row back holding that one alone, and the count is one more: what he cleared stays out,
    whoever else asks (WCJQSG, 2026-12-07).
    """
    fold = "on:waitingOnYou:kind:agent"
    since = datetime.now(UTC).isoformat()

    def wanting(words: str) -> Json:
        wants = {"kind": "question", "since": since, "said": words}
        return {"state": "listening", "busy": False, "wants": wants}

    def on_agents(side: str) -> Callable[[Json], bool]:
        return lambda shown: (
            (shown["selected"] or {}).get("side") == side and not gone_from(shown, fold)
        )

    lay("OUTONE", "Out One Quest", wanting("Which one?"))
    lay("OUTTWO", "Out Two Quest", wanting("Which two?"))
    try:
        in_needs(shell)
        shell.launcher_until(lambda shown: "Agents" in shown["rows"])
        shell.normal()
        shell.down_to("Agents")
        shell.launcher_until(on_agents("2"))
        shell.close_launcher()
        both = to_do_now(shell)
        into_needs(shell)
        shell.normal()
        shell.down_to("Agents")
        shell.launcher_until(foot_tells("d clear"))
        shell.send_chars("dd")
        shell.launcher_until(lambda shown: gone_from(shown, fold))
        shell.send_chars("u")
        shell.launcher_until(on_agents("2"))
        shell.send_chars("dd")
        shell.launcher_until(lambda shown: gone_from(shown, fold))
        shell.close_launcher()
        still_out(shell, both - 2)
        # The row out is kept through the shell's restarts, as a switch restarts it: started
        # again, it hears the sessions asking as they were, found in Agents by typing, so
        # nothing it held is ended, and For You still counts neither and holds no Agents.
        shell.restart()
        found = asking_in_agents(shell, "out one", "Out One Quest")
        assert found == ("Which one?", "alert"), found
        still_out(shell, both - 2)
        # A third asks, one that wasn't there: the row is back with it alone, and it's counted.
        in_needs(shell)
        lay("OUTMORE", "Out More Quest", wanting("Which more?"))
        shell.launcher_until(lambda shown: "Agents" in shown["rows"])
        shell.normal()
        shell.down_to("Agents")
        shell.launcher_until(on_agents("1"))
        shell.close_launcher()
        back = to_do_now(shell)
        assert back == both - 1, (both, back)
    finally:
        for laid in ("outone", "outtwo", "outmore"):
            (PRESENCE / f"{laid}.json").unlink(missing_ok=True)
        shell.close_launcher()
        for laid in ("outone", "outtwo", "outmore"):
            left_the_node(f"s-{laid}")
        heard_leave(shell, "OUTONE", "OUTTWO", "OUTMORE")


def node_holds(session: str) -> None:
    """Wait until the realm's node holds `session`, one begun while Agents was shut."""
    deadline = time.monotonic() + 10
    while session not in held_by_node():
        assert time.monotonic() < deadline, f"the node never held {session}, begun while shut"
        time.sleep(0.1)


def catching_up_ends(shell: Shell, every: tuple[str, ...]) -> None:
    """Set the making's bound back off and take `every` session away, the launcher shut."""
    shell.as_account(shell.ipc("makingWithin", "0"))
    for address in every:
        (PRESENCE / f"{address.lower()}.json").unlink(missing_ok=True)
    shell.close_launcher()
    for address in every:
        left_the_node(f"s-{address.lower()}")
    heard_leave(shell, *every)


def test_a_cell_ending_under_his_eyes_dims_where_it_stood_among_cells(shell: Shell) -> None:
    """A cell ending while Cells is open, no key pressed, dims where it stood.

    A place stepped into is watched from that step, so it lists its cells as they stand; one
    ending past the half second an opening catches up in is a change under his eyes, held
    still where it was rather than closing the list up under his cursor (the launcher's
    lead, 2026-12-07). That the top of Agents holds still is no case's: its eight rows
    never come or go.
    """
    since = datetime.now(UTC).isoformat()
    asks = {"kind": "question", "since": since, "said": "Which now?"}
    # The harness switched the making off as the shell started; asked by nobody, the shell
    # went by half a second, as it ships.
    assert shell.making_shipped == "was 500", f"the shell started {shell.making_shipped}"
    # A builder under load answers later than any bound that suits a desk, and no case here
    # judges a time, so the bound, off for every other case, is set far out; Steady's own
    # cases hold it.
    shell.as_account(shell.ipc("makingWithin", "600000"))
    # It asks, so it leads Cells, where the step into Cells lists it.
    lay("CAMENEW", "Came New Quest", {"state": "listening", "busy": False, "wants": asks})
    try:
        node_holds("session:s-camenew")
        opened(shell)
        shell.step_in()

        def listed(shown: Json) -> int:
            keys = [one["is"] for one in shown["things"] if not one["gone"]]
            return keys.index("cell:CAMENEW") if "cell:CAMENEW" in keys else -1

        shell.launcher_until(
            lambda shown: shown["held"] == ["agents", "Cells"] and listed(shown) >= 0
        )
        at = [one["is"] for one in shell.showing()["things"]].index("cell:CAMENEW")
        # It ends now, open, no key pressed and past the bound, which this builder's far one
        # stands in for by coming down to a millisecond: a change under his eyes, dimmed
        # where it stood. Not off, which holds still whatever the launcher goes by: at a
        # millisecond it holds still only where the launcher bounds by the time since this
        # opening's frame. An opening that awaits no frame is the table's (steady.qml).
        shell.as_account(shell.ipc("makingWithin", "1"))
        (PRESENCE / "camenew.json").unlink()
        shell.launcher_until(
            lambda shown: (
                len(shown["things"]) > at
                and shown["things"][at]["is"] == "cell:CAMENEW"
                and shown["things"][at]["gone"]
            )
        )
    finally:
        catching_up_ends(shell, ("CAMENEW",))


def no_words_come_back(shell: Shell, drawn: Callable[[Json], bool], why: str) -> None:
    """Hold that the field stays empty once the Talk opened again has drawn what it held.

    Words kept are put back as the Talk lays out, so the wait is first for `drawn`, what
    that Talk shows, and only then is the field read empty, on every read for a second.
    """
    shell.launcher_until(drawn)
    deadline = time.monotonic() + 1
    while time.monotonic() < deadline:
        assert shell.showing()["typed"] == "", why
        time.sleep(0.1)


def foot_says(shell: Shell, words: str) -> None:
    """Wait for the foot to say `words` in the keys' place, where he reads them as Return lands.

    A field that asks draws no row, so what its row says of his words (the report's
    `footer`) reaches no eye until he steps back out; the foot is where it is read.
    """
    shell.launcher_until(lambda shown: words in " ".join(shown["saying"]).replace("\xa0", " "))


def answered_once(shell: Shell, inbox: Path, steered: set[Path]) -> list[Path]:
    """Wait for Joel's answer to reach the asking cell's inbox, the Talk reading it answered.

    It takes his first answer, so a second Return while it still asks goes nowhere. Gives the
    answer's steer, alone in the inbox beside what was there before.
    """
    deadline = time.monotonic() + 10
    while not (told := sorted(set(inbox.glob("*.json")) - steered)):
        assert time.monotonic() < deadline, "no answer reached the asking cell's inbox"
        time.sleep(0.1)
    # The Talk says the choice his words picked, by its label, so he sees which it took.
    shell.launcher_until(
        lambda shown: any(
            (one.get("line"), one.get("stands")) == ("Right", "answered")
            for one in cast("list[Json]", shown["talks"] or [])
        )
    )
    shell.launcher_until(lambda shown: shown["typed"] == "")
    shell.send_chars("left")
    shell.launcher_until(lambda shown: shown["typed"] == "left")
    shell.send_key("ret")
    shell.launcher_until(
        lambda shown: "you answered this already" in shown["footer"].replace("\xa0", " ")
    )
    foot_says(shell, "you answered this already")
    # Refused, nothing is kept, so the Talk still held shows his first answer and no other.
    shown = shell.showing()
    talks = [(one.get("line"), one.get("stands")) for one in shown["talks"] or []]
    assert shown["asking"], shown
    assert ("Right", "answered") in talks, talks
    assert not [one for one in talks if one[0] == "Left"], talks
    assert sorted(set(inbox.glob("*.json")) - steered) == told, sorted(inbox.glob("*.json"))
    # And his words go: the field empties on any Return, so only a Talk opened again shows it.
    shell.close_launcher()
    did = followed(shell, "talkTo", inbox.name)
    assert did["done"], did
    no_words_come_back(
        shell,
        lambda shown: (
            shown["asking"]
            and any(
                (one.get("line"), one.get("stands")) == ("Right", "answered")
                for one in cast("list[Json]", shown["talks"] or [])
            )
        ),
        "refused words came back",
    )
    return told


def answered_again(shell: Shell, inbox: Path, before: set[Path], wants: Json) -> list[Json]:
    """Raise the cell's next ask under the first's id and answer it, giving what reached it.

    The harness keeps a want's id through every ask of its kind, so an ask raised while the
    first stood is said under the first's id: his answer to it goes, where it was refused as
    his second to the first.
    """
    again = {**cast("Json", wants["ask"]), "question": "Which now?"}
    next_wants = {**wants, "said": "Which now?", "ask": again}
    lay("CHOOSE", "Choosing Quest", {"state": "listening", "busy": False, "wants": next_wants})
    shell.launcher_until(
        lambda shown: (
            shown["asking"]
            and "Which now?" in "".join((shown["talks"] or [{}])[0].get("answers") or [])
        )
    )
    shell.send_chars("left")
    shell.launcher_until(lambda shown: shown["typed"] == "left")
    shell.send_key("ret")
    deadline = time.monotonic() + 10
    while not (later := sorted(set(inbox.glob("*.json")) - before)):
        assert time.monotonic() < deadline, (
            f"his answer to its next ask under the same id never reached its inbox,"
            f" the foot {shell.showing()['footer']!r}"
        )
        time.sleep(0.1)
    return [cast("Json", json.loads(one.read_text())) for one in later]


def untaken_says_so(shell: Shell, inbox: Path, steer: Json) -> None:
    """Have the cell say it took nothing of his answer, and wait for its Talk to say so.

    The node says an answer is put as its steer is written, so its Talk read answered though
    its session, reading it after, took nothing of one to an ask it had raised again. The
    steer names a talk of its own, and the session says how it went on that talk's file, as
    pi does. Only that answer turns: one before it, whose talk says nothing, reads as it did,
    its Talk says the session's own why, and the journal says the turn by the talk, with
    that why, and counts it among the answers a session turned back. That it says it
    once, and which of the node's word and the session's comes first, aren't held here:
    each is talk-answers.qml's.
    The file is the caller's to take away, however this ends.
    """
    talk = str(steer.get("id", ""))
    assert talk.startswith("answer-"), f"his answer's steer names no talk of its own: {steer}"
    said = inbox / "replies" / f"{talk}.jsonl"
    said.parent.mkdir(parents=True, exist_ok=True)
    at = datetime.now(UTC).isoformat(timespec="milliseconds").replace("+00:00", "Z")
    failed = {"stage": "failed", "why": "nothing here waits for it any more", "at": at}
    said.write_text(json.dumps(failed) + "\n")
    untaken = f"not delivered \u00b7 {failed['why']}"
    stands: list[tuple[str, str]] = []

    def says_so(shown: Json) -> bool:
        stands[:] = [
            (str(one.get("line")), str(one.get("stands", "")).replace("\xa0", " "))
            for one in cast("list[Json]", shown["talks"] or [])
        ]
        return ("Left", untaken) in stands

    shell.launcher_until(says_so)
    others = [one for one in stands if one[0] != "Left" and one[1].startswith("not delivered")]
    assert not others, f"an answer whose talk said nothing reads not delivered too: {stands}"
    journal = f"took nothing of the answer {talk}, which the node"
    deadline = time.monotonic() + 10
    told: list[str] = []
    while not told:
        told = [
            line for line in launcher_on_niri.logged_since(shell, 0).splitlines() if journal in line
        ]
        assert told or time.monotonic() < deadline, f"the journal never said {journal!r}"
        time.sleep(0.1)
    assert failed["why"] in told[0], f"the journal's line lacks the session's why: {told}"
    counted = "launcher: answers of his a session turned back: "
    logged = launcher_on_niri.logged_since(shell, 0).splitlines()
    assert any(counted in line for line in logged), f"the journal never counted it: {told}"


def test_a_talk_to_an_asking_cell_shows_its_question_and_answers_it_from_return(
    shell: Shell,
) -> None:
    """A Talk opened from a link on a cell asking Joel shows its ask and answers it from Return.

    Joel opened a Talk on a cell asking him from the realm's map and found nothing of its
    question there, and nothing said after he typed (13:15 on 2026-11-24: "no feedback at
    all"). The Talk now leads with what it asks and the choices it takes; words naming none
    are let go, the foot saying what it takes, and a choice reaches its inbox as Joel's answer
    to the want he was shown, then reads answered.
    """
    # As the agents daemon writes a time (clock.rs's text_of), so the want it names is known.
    since = datetime.now(UTC).isoformat(timespec="milliseconds").replace("+00:00", "Z")
    choices = [{"value": "left", "label": "Left"}, {"value": "right", "label": "Right"}]
    ask = {"question": "Which way?", "choices": choices, "allowOther": False}
    wants = {"kind": "question", "since": since, "said": "Which way?", "ask": ask}
    lay("CHOOSE", "Choosing Quest", {"state": "listening", "busy": False, "wants": wants})
    inbox = STEER / "CHOOSE"
    inbox.mkdir(parents=True, exist_ok=True)
    steered = set(inbox.glob("*.json"))
    try:
        found(shell, "choosing", "Choosing Quest")
        shell.close_launcher()
        did = followed(shell, "talkTo", "CHOOSE")
        assert did["done"], did

        def first(shown: Json) -> Json:
            return cast("Json", (shown["talks"] or [{}])[0])

        shell.launcher_until(
            lambda shown: (
                shown["asking"]
                and first(shown).get("line") == "Choosing Quest asks you"
                and "Which way?" in "".join(first(shown).get("answers") or [])
                and first(shown).get("takes") == "Left \u00b7 Right"
                and first(shown).get("stands") == ""
            )
        )
        # Words naming none of its choices answer nothing, and aren't kept to answer a later ask.
        shell.send_chars("up")
        shell.launcher_until(lambda shown: shown["typed"] == "up")
        shell.send_key("ret")
        shell.launcher_until(
            lambda shown: "it takes only Left \u00b7 Right" in shown["footer"].replace("\xa0", " ")
        )
        foot_says(shell, "it takes only Left \u00b7 Right")
        assert set(inbox.glob("*.json")) == steered, sorted(inbox.glob("*.json"))
        shell.launcher_until(lambda shown: shown["typed"] == "")
        # Let go, they don't come back when the Talk opens again, as words kept would.
        shell.close_launcher()
        did = followed(shell, "talkTo", "CHOOSE")
        assert did["done"], did
        no_words_come_back(
            shell,
            lambda shown: (
                shown["asking"]
                and first(shown).get("line") == "Choosing Quest asks you"
                and first(shown).get("takes") == "Left \u00b7 Right"
            ),
            "words that answered nothing came back",
        )
        shell.send_chars("right")
        shell.launcher_until(lambda shown: shown["typed"] == "right")
        pressed = shell.mark()
        shell.send_key("ret")
        told = answered_once(shell, inbox, steered)
        # His Return in the Talk gave it, which the shell said as the answer went.
        journal_says(shell, pressed, "report[pressed answer keyed]")
        said = json.loads(told[0].read_text())
        assert (said["act"], said["value"], said["from"]) == ("answer", "right", "joel"), said
        assert said["want"] == f"question@{since}", said
        later = answered_again(shell, inbox, steered | set(told), wants)
        assert [(one["value"], one["want"]) for one in later] == [("left", f"question@{since}")], (
            later
        )
        untaken_says_so(shell, inbox, later[0])
    finally:
        (PRESENCE / "choose.json").unlink(missing_ok=True)
        # The receipt too, though the wait for it failed: a receipt alone is a record served,
        # which later cases, sharing this shell and node, would read as one they never laid.
        for one in (set(inbox.glob("*.json")) - steered) | set(
            inbox.glob("replies/answer-*.jsonl")
        ):
            one.unlink()
        shell.close_launcher()
        left_the_node("s-choose")


def daemon_asks(address: str, since: str) -> None:
    """Wait until the agents daemon serves this session's want raised at this second.

    A watch of its own, told at once what stands and then each change, so a case that must
    press only once the daemon holds a session's next ask waits on the daemon itself, whatever
    the shell has drawn of it.
    """
    key = f"want:agents:{address}"
    with socket.socket(socket.AF_UNIX) as rows:
        rows.settimeout(10)
        rows.connect(str(ROWS))
        rows.sendall(b'{"id": 1, "ask": "watch", "kind": "want", "place": "agents"}\n')
        lines = rows.makefile()
        while True:
            told = lines.readline()
            assert told, f"the agents daemon hung up before serving {key} raised at {since}"
            if key in told and since[:19] in told:
                return


def own_words_line(shell: Shell, name: str) -> None:
    """Open the line For You's row of a session's ask takes his own words on, and hold it."""
    in_needs(shell)
    shell.launcher_until(lambda shown: "Agents" in shown["rows"])
    shell.normal()
    shell.down_to("Agents")
    shell.step_in()
    shell.launcher_until(lambda shown: shown["held"] == ["now", "For You", NEEDS, "Agents"])
    shell.down_to(name)
    shell.step_in()
    shell.launcher_until(lambda shown: "In Your Own Words" in shown["rows"])
    shell.down_to("In Your Own Words")
    shell.step_in()
    shell.launcher_until(lambda shown: shown["asking"])


# What a Talk's entry of his words never sent says last while its Return sends them on.
SENDS_ON = "Return here sends it on as a line"


def asking_at(question: str, since: datetime) -> Json:
    """Give a session's presence asking a question with two choices, or his own words."""
    choices = [{"value": "left", "label": "Left"}, {"value": "right", "label": "Right"}]
    ask = {"question": question, "choices": choices, "allowOther": True}
    raised = since.isoformat(timespec="milliseconds").replace("+00:00", "Z")
    wants = {"kind": "question", "since": raised, "said": question, "ask": ask}
    return {"state": "listening", "busy": False, "wants": wants}


def stands_of(shown: Json, words: str) -> str:
    """Give how the first exchange under a Talk's field that says these words stands."""
    talks = cast("list[Json]", shown["talks"] or [])
    mine = next((one for one in talks if one.get("line") == words), {})
    return str(mine.get("stands", "")).replace("\xa0", " ")


def nothing_went(inbox: Path, held: set[Path], why: str) -> None:
    """Hold that, a round trip on, a session's inbox holds only what it held."""
    time.sleep(PAST_A_ROUND_TRIP)
    assert set(inbox.glob("*.json")) == held, f"{why}: {sorted(inbox.iterdir())}"


def refused_for_a_want_replaced(shell: Shell, to: Json, next_ask: Json, refused: str) -> None:
    """Have his words to a session refused for naming a want it asks no more.

    His line on For You's row of its ask stands open as its next ask comes under a want of
    its own, so the words he types there name the want the line was opened for, and the foot
    says the refusal as ever.
    """
    inbox = cast("Path", to["inbox"])
    held = set(inbox.glob("*.json"))
    own_words_line(shell, str(to["title"]))
    lay(str(to["address"]), str(to["title"]), next_ask)
    daemon_asks(str(to["address"]), str(next_ask["wants"]["since"]))
    assert shell.showing()["asking"], "the line he typed on went as its ask was replaced"
    shell.send_chars(str(to["words"]))
    shell.launcher_until(lambda shown: shown["typed"] == to["words"])
    shell.send_key("ret")
    shell.launcher_until(lambda shown: refused in foot(shown))
    nothing_went(inbox, held, "refused words reached its inbox")
    shell.close_launcher()


def picked_in_its_talk(shell: Shell, to: Json, stands: str) -> int:
    """Open a session's Talk and pick the entry of his words refused, giving its place.

    Nothing is picked for him, so a Return he didn't aim there sends nothing; picked, the
    foot says Return sends it and its drawer is named for that.
    """
    inbox, words = cast("Path", to["inbox"]), str(to["words"])
    held = set(inbox.glob("*.json"))
    did = followed(shell, "talkTo", str(to["address"]))
    assert did["done"], did
    shell.launcher_until(lambda shown: shown["asking"] and stands_of(shown, words) == stands)
    assert shell.showing()["talkPicked"] == -1, shell.showing()["talkPicked"]
    shell.send_key("ret")
    nothing_went(inbox, held, "a Return with no entry picked sent his words")
    shell.normal()
    lines = [one.get("line") for one in cast("list[Json]", shell.showing()["talks"])]
    at = lines.index(words)
    shell.send_chars("j" * (at + 1))
    shell.launcher_until(
        lambda shown: (
            shown["talkPicked"] == at
            and (shown["selected"] or {}).get("told", [])[:1] == ["\u21b5 send"]
            and (shown["drawer"] or {}).get("title") == "Send It On As a Line"
        )
    )
    return at


def sent_on_at_return(shell: Shell, to: Json) -> None:
    """Press Return on the entry picked and hold what reaches its session's inbox and Talk.

    His words whole, as a talk of his and no answer: the steer names no want, raising or
    choice. The entry then says they were sent on as a line and when, and the journal says
    so once, in the line the hour counts.
    """
    inbox, words = cast("Path", to["inbox"]), str(to["words"])
    held = set(inbox.glob("*.json"))
    pressed = shell.mark()
    shell.send_key("ret")
    deadline = time.monotonic() + 10
    while not (told := sorted(set(inbox.glob("*.json")) - held)):
        assert time.monotonic() < deadline, (
            f"his words never reached its inbox, the entry {stands_of(shell.showing(), words)!r},"
            f" the foot {foot(shell.showing())!r}"
        )
        time.sleep(0.1)
    said = json.loads(told[0].read_text())
    assert (said.get("text"), said.get("from")) == (words, "joel"), said
    assert str(said.get("id", "")).startswith("talk-"), said
    assert said.get("act") != "answer", said
    assert not {"want", "raised", "value", "other"} & set(said), said
    shell.launcher_until(
        lambda shown: re.fullmatch(r"sent on as a line \d\d:\d\d", stands_of(shown, words))
    )
    journal_says(shell, pressed, "report[pressed talk keyed]")
    journal_says(
        shell,
        pressed,
        f"launcher: his words to {to['address']}, not sent for another want,"
        " went on as a line at his Return",
    )


def goes_on_once(shell: Shell, to: Json, next_question: str, refused: str, why: str) -> None:
    """Hold that his words to a session, refused for a want replaced, go on at one Return.

    Its ask is laid, then replaced as `next_question` while his line stands open; the foot
    says `refused`; its Talk's entry says `why` and that Return there sends it on, and his
    Return on it, picked, sends his words once as a line and never again.
    """
    address, title = str(to["address"]), str(to["title"])
    inbox = cast("Path", to["inbox"])
    first = datetime.now(UTC) - timedelta(seconds=5)
    lay(address, title, asking_at("Which berth first?", first))
    inbox.mkdir(parents=True, exist_ok=True)
    steered = set(inbox.glob("*.json"))
    try:
        refused_for_a_want_replaced(shell, to, asking_at(next_question, datetime.now(UTC)), refused)
        at = picked_in_its_talk(shell, to, f"not delivered \u00b7 {why} \u00b7 {SENDS_ON}")
        sent_on_at_return(shell, to)
        # The key left at the handing: a Return doubling the first sends nothing, and the
        # entry picked again offers none.
        sent = set(inbox.glob("*.json"))
        shell.send_key("ret")
        nothing_went(inbox, sent, "a second Return sent his words again")
        shell.launcher_until(lambda shown: shown["talkPicked"] == -1)
        shell.send_chars("j" * (at + 1))
        shell.launcher_until(lambda shown: shown["talkPicked"] == at)
        assert shell.showing()["selected"] is None, shell.showing()["selected"]
        shell.send_key("ret")
        nothing_went(inbox, sent, "a Return on the entry handed on sent his words again")
    finally:
        (PRESENCE / f"{address.lower()}.json").unlink(missing_ok=True)
        for one in set(inbox.glob("*.json")) - steered:
            one.unlink()
        shell.close_launcher()
        left_the_node(f"s-{address.lower()}")


def test_his_words_the_daemon_refused_for_a_want_replaced_go_on_as_a_line_at_one_return(
    shell: Shell,
) -> None:
    """His words the daemon refused for naming a want replaced go on as a line at one Return.

    Typed as his answer to what a session asked, on a line opened before the session asked
    the same again under a want of its own, his words were refused by the agents daemon,
    naming a want it asks no more, and stood in its Talk not delivered: he typed them again
    (DM2UB0's ruling, 2026-12-18). Asked in the same words, the shell can't tell the two asks
    apart and sends them, so the refusal is the daemon's, which now says its kind, and the
    Talk's entry offers one Return while he has picked it himself: the words reach the
    session's inbox whole as a talk of his, naming no want, so they answer nothing; the entry
    says they were sent on as a line and when; and no second Return sends them again. What
    marks an entry, and each end a handing can have, are talk-answers.qml's.
    """
    to = {
        "address": "SENDON",
        "title": "Sending Quest",
        "inbox": STEER / "SENDON",
        "words": "hold the berth",
    }
    goes_on_once(
        shell,
        to,
        "Which berth first?",
        "asks something else now",
        "SENDON asks something else now",
    )


def test_his_words_the_shell_refused_for_an_ask_replaced_go_on_as_a_line_at_one_return(
    shell: Shell,
) -> None:
    """His words the shell itself refused, their ask replaced, go on as a line the same way.

    Where the session's next ask says other words, the shell sees it isn't what he was shown
    and refuses his words before the daemon hears them, keeping them in its Talk not
    delivered: the one refusal of its own that keeps an answer, and for the daemon's reason,
    so it gets the same Return (DM2UB0, 2026-12-18).
    """
    to = {
        "address": "SENTBY",
        "title": "Mooring Quest",
        "inbox": STEER / "SENTBY",
        "words": "take the far one",
    }
    goes_on_once(
        shell,
        to,
        "Which berth now?",
        "asks something else now",
        "it asked something else by then",
    )


def test_answer_pressed_on_an_asking_cells_row_opens_its_talk_and_a_choice_answers_it(
    shell: Shell,
) -> None:
    """Return on a cell asking with choices opens the Talk on its ask, and a choice answers it.

    Answer leads the acts the daemon serves on a cell asking what his words can pick, and no
    case pressed it on the row: the Talk was opened from a link (the case above), and the
    rows' cases read the foot and went no further (the seam's Where Today's Acts Go). Found
    by typing, its foot and its drawer's line say Answer once its session is heard, his
    Return opens the Talk leading with what it asks, and the choice he types there reaches
    its inbox as his answer to the want he was shown.
    """
    since = datetime.now(UTC).isoformat(timespec="milliseconds").replace("+00:00", "Z")
    choices = [{"value": "left", "label": "Left"}, {"value": "right", "label": "Right"}]
    ask = {"question": "Which tack?", "choices": choices, "allowOther": False}
    wants = {"kind": "question", "since": since, "said": "Which tack?", "ask": ask}
    lay("TACKER", "Tacking Quest", {"state": "listening", "busy": False, "wants": wants})
    inbox = STEER / "TACKER"
    inbox.mkdir(parents=True, exist_ok=True)
    steered = set(inbox.glob("*.json"))
    try:
        row = found_reading(shell, "tacking", "Tacking Quest", "answer")
        assert row["told"][:1] == ["\u21b5 answer"], row
        shell.launcher_until(rested_on("Tacking Quest"))
        named = [str(act) for act in shell.showing()["drawer"]["acts"]]
        assert named[:1] == ["\u21b5 Answer"], f"its drawer's line says another Return: {named}"
        pressed_in_normal(shell)

        def first(shown: Json) -> Json:
            return cast("Json", (shown["talks"] or [{}])[0])

        shell.launcher_until(
            lambda shown: (
                shown["asking"]
                and first(shown).get("line") == "Tacking Quest asks you"
                and "Which tack?" in "".join(first(shown).get("answers") or [])
                and first(shown).get("takes") == "Left \u00b7 Right"
                and first(shown).get("stands") == ""
            )
        )
        shell.send_chars("right")
        shell.launcher_until(lambda shown: shown["typed"] == "right")
        shell.send_key("ret")
        told = answered_once(shell, inbox, steered)
        said = json.loads(told[0].read_text())
        assert (said["act"], said["value"], said["from"]) == ("answer", "right", "joel"), said
        assert said["want"] == f"question@{since}", said
    finally:
        (PRESENCE / "tacker.json").unlink(missing_ok=True)
        # The receipt too, as the case above takes its own back, for the cases after.
        for one in (set(inbox.glob("*.json")) - steered) | set(
            inbox.glob("replies/answer-*.jsonl")
        ):
            one.unlink()
        shell.launcher_left_closed()
        left_the_node("s-tacker")


def daemon_said(words: str) -> None:
    """Wait for the agents daemon's own journal to hold a line that is `words`, whole.

    The check runs the daemon with its journal in a file, where its unit's is the machine's.
    """
    journal = Path(os.environ["LOGS"]) / "agents.log"
    deadline = time.monotonic() + 30
    while words not in journal.read_text().splitlines():
        assert time.monotonic() < deadline, (
            f"the agents daemon's journal never said {words!r}: "
            f"{[one for one in journal.read_text().splitlines() if 'turned back' in one]}"
        )
        time.sleep(0.2)


def answered_in_talk(shell: Shell, inbox: Path, before: set[Path], typed: str) -> Json:
    """Type one of the ask's choices in the Talk held and press Return, giving its steer."""
    shell.launcher_until(lambda shown: shown["asking"] and shown["typed"] == "")
    shell.send_chars(typed)
    shell.launcher_until(lambda shown: shown["typed"] == typed)
    shell.send_key("ret")
    deadline = time.monotonic() + 10
    while not (told := sorted(set(inbox.glob("*.json")) - before)):
        assert time.monotonic() < deadline, (
            f"his answer {typed!r} never reached its inbox, the foot {shell.showing()['footer']!r}"
        )
        time.sleep(0.1)
    assert len(told) == 1, f"one Return steered {len(told)} answers: {told}"
    steer = cast("Json", json.loads(told[0].read_text()))
    assert (steer["act"], steer["value"], steer["from"]) == ("answer", typed, "joel"), steer
    return steer


def turned_back(inbox: Path, steer: Json, why: str) -> None:
    """Have the session say it took nothing of the answer `steer` gave it, and `why`.

    On the lines of the talk that answer named, as pi does (the harness's answerSteered).
    """
    talk = str(steer.get("id", ""))
    assert talk.startswith("answer-"), f"his answer's steer names no talk of its own: {steer}"
    said = inbox / "replies" / f"{talk}.jsonl"
    said.parent.mkdir(parents=True, exist_ok=True)
    at = datetime.now(UTC).isoformat(timespec="milliseconds").replace("+00:00", "Z")
    said.write_text(json.dumps({"stage": "failed", "why": why, "at": at}) + "\n")


def turned_back_is_read_and_cleared(shell: Shell, address: str, title: str, chose: str) -> None:
    """Read the answer `address` turned back, its ask gone, as a row to read, and clear it.

    The daemon keeps it as an answer that reached nobody, by the sentence a turning back is
    said in and no word of its kind. Its row, by the ask's `title`, says what he `chose`,
    which the daemon was told as the node took the answer, and his Return clears it there.
    """
    ours = [one for one in unreached_kept() if one["address"] == address]
    whys = [(one.get("answerRefused"), one.get("answerRefusedBy")) for one in ours]
    assert whys == [("its session turned the answer back", None)], (
        f"the daemon keeps his answer turned back as {ours}"
    )
    in_to_read_holding(shell, title)
    row = rested_on_unreached(shell, title, "it reached nobody", "Why It Reached Nobody")
    side = str(row["side"]).replace("\xa0", " ")
    assert side == f"you answered {chose} \u00b7 it reached nobody", (
        f"his answer turned back says {side!r} at its side"
    )
    assert row["verb"] == "clear", f"Return on his answer turned back says {row['verb']!r}"
    shell.send_key("ret")
    shell.launcher_until(
        lambda shown: all(
            one["gone"]
            for name, one in zip(shown["rows"], shown["things"], strict=False)
            if name == title
        )
    )
    kept = [one["address"] for one in unreached_kept()]
    assert address not in kept, f"the daemon still keeps {kept} once his was cleared"


def test_an_answer_its_session_turns_back_is_said_by_the_daemon_each_way_it_can_be(
    shell: Shell,
) -> None:
    """The real daemon says an answer turned back, turned back again, and one to an ask gone.

    The node says an answer is put as its steer is written, and its session may still take
    nothing of it. The agents daemon reads what the session says on that answer's talk and
    says it in its journal, by the ask where one stands and by the session alone where it
    asks that no more, and until this no run held any of it against a real node, daemon and
    shell (core#14414's landing, 17 December). He answers from the Talk, as he does, and
    the session here says three times that it took nothing: of his first answer, of the
    second he gives the same ask, which the shell lets him give since the first never
    went, and of a third it reads only after it lowered the ask. That last is the common
    order, a session reading his answer after it stopped asking, and the daemon said
    nothing of it unless the node's word of the talk and of the session reached it in one
    waking, which no case can arrange: it keeps the talk of an ask that left and reads
    it after (modules/agents/src/wants/kept/turned/parted.rs). No ask is left to bear that
    one, so it is a row to read that says what he chose, and his Return clears it.
    """
    since = datetime.now(UTC).isoformat(timespec="milliseconds").replace("+00:00", "Z")
    choices = [{"value": "left", "label": "Left"}, {"value": "right", "label": "Right"}]
    ask = {"question": "Which berth?", "choices": choices, "allowOther": False}
    wants = {"kind": "question", "since": since, "said": "Which berth?", "ask": ask}
    quiet: Json = {"state": "listening", "busy": False}
    lay("TURNER", "Turning Quest", {**quiet, "wants": wants})
    inbox = STEER / "TURNER"
    inbox.mkdir(parents=True, exist_ok=True)
    steered = set(inbox.glob("*.json"))
    whose = f"agents: TURNER's question at {since}"

    def stands(label: str, how: str) -> Callable[[Json], bool]:
        """Whether the Talk says of his answer by `label` that it stands `how`."""
        return lambda shown: any(
            (one.get("line"), str(one.get("stands", "")).replace("\xa0", " ")) == (label, how)
            for one in cast("list[Json]", shown["talks"] or [])
        )

    def not_delivered(label: str, why: str) -> Callable[[Json], bool]:
        """Whether the Talk says his answer by `label` was not delivered, and `why`."""
        return stands(label, f"not delivered \u00b7 {why}")

    try:
        found(shell, "turning", "Turning Quest")
        shell.close_launcher()
        did = followed(shell, "talkTo", "TURNER")
        assert did["done"], did
        first = answered_in_talk(shell, inbox, steered, "right")
        turned_back(inbox, first, "raised again since")
        daemon_said(f"{whose} had the person's answer turned back: 18 letters of why")
        # Not delivered, it is his to answer again, and the same ask takes his second.
        shell.launcher_until(not_delivered("Right", "raised again since"))
        told = set(inbox.glob("*.json"))
        second = answered_in_talk(shell, inbox, told, "left")
        turned_back(inbox, second, "nothing here waits for it")
        daemon_said(
            f"{whose} had the person's answer turned back again, 2 times: 25 letters of why"
        )
        shell.launcher_until(not_delivered("Left", "nothing here waits for it"))
        told = set(inbox.glob("*.json"))
        third = answered_in_talk(shell, inbox, told, "right")
        # Answered once the daemon has the node's word that it took it, so the ask is one
        # he answered before its session lowers it.
        shell.launcher_until(stands("Right", "answered"))
        # Its session lowers the ask, which leaves as he answered it, and only then reads
        # his answer and takes nothing of it.
        lay("TURNER", "Turning Quest", quiet)
        daemon_said(f"{whose} left: answered by the person and taken")
        turned_back(inbox, third, "it asks that no more")
        daemon_said(
            "agents: TURNER turned back an answer of the person's to an ask it asks no more: "
            "20 letters of why"
        )
        # No ask is left to bear that, so it stands to read as one that reached nobody.
        shell.close_launcher()
        turned_back_is_read_and_cleared(shell, "TURNER", "Turning Quest", "Right")
    finally:
        (PRESENCE / "turner.json").unlink(missing_ok=True)
        # Each steer and receipt too, as the cases above take theirs back.
        for one in (set(inbox.glob("*.json")) - steered) | set(
            inbox.glob("replies/answer-*.jsonl")
        ):
            one.unlink()
        shell.close_launcher()
        left_the_node("s-turner")


def test_cells_found_by_typing_follow_the_cells_as_they_come_and_change(
    shell: Shell,
) -> None:
    """Cells found by typing follow the cells with no key: one come since, one changed since.

    The tree of sessions matched what the shell held, so a session that came or changed
    while words stood typed was found and read as it stood at once. The daemon finds a
    cell now, and it was asked once for each word typed: a cell the node heard a second
    after its name was typed was never found («Nothing answers to "choosing"» for thirty
    seconds, 2026-12-14), and one found kept the side it was found with however it stood
    since. Its words are asked again as the cells change, what was found standing
    meanwhile, so the cursor keeps its row.
    """
    try:
        opened(shell)
        shell.type_in("drifting")
        shell.launcher_until(lambda shown: shown["typed"] == "drifting" and not shown["rows"])
        lay("DRIFT", "Drifting Quest", {"state": "listening", "busy": False})

        def reads(side: str) -> Callable[[Json], bool]:
            return lambda shown: (
                shown["typed"] == "drifting"
                and shown["rows"] == ["Drifting Quest"]
                and (shown["selected"] or {}).get("name") == "Drifting Quest"
                and str(shown["selected"]["side"]).startswith(side)
            )

        shell.launcher_until(reads("quiet"))
        lay("DRIFT", "Drifting Quest", {"state": "busy", "busy": True})
        shell.launcher_until(reads("moving"))
    finally:
        (PRESENCE / "drift.json").unlink(missing_ok=True)
        shell.close_launcher()
        left_the_node("s-drift")


def found_cell_fills_with_no_key(shell: Shell, quiet: Json) -> None:
    """Find two cells laid as `quiet` says, fill the first with no key, and want it said in place.

    Said in place is the rows where they stood and the cursor on its row. The seam's pace is
    a second and a round trip; the case gives it five, on a builder shared with other checks.

    What's found is waited for as it was laid, roomy: a cell laid anew under a name the case
    before filled is found as that case left it until its new record is heard. On a builder
    at load it was found reading the 84% of the case before, and the case failed on what it
    had not yet done (core#15027's road, 18 December).
    """
    today = datetime.now().astimezone().date().isoformat()
    roomy = {**FULL, "day": today, "context": {"used": 100000, "limit": 1000000}}

    def fills(shown: Json) -> bool:
        return any(
            thing["reads"].startswith("Ebbing Quest \u00b7 84% full") for thing in shown["things"]
        )

    try:
        lay("EBBONE", "Ebbing Quest", {**quiet, "usage": roomy})
        lay("EBBTWO", "Ebbing Tide", quiet)
        opened(shell)
        shell.type_in("ebbing")
        shell.launcher_until(
            lambda shown: (
                shown["typed"] == "ebbing"
                and sorted(shown["rows"]) == ["Ebbing Quest", "Ebbing Tide"]
                and not fills(shown)
            )
        )
        shell.down_to("Ebbing Tide")
        stood = shell.showing()
        assert not fills(stood), f"found roomy, it already reads full: {stood['things']}"
        lay("EBBONE", "Ebbing Quest", {**quiet, "usage": {**FULL, "day": today}})
        shell.launcher_until(fills, timedelta(seconds=5))
        shown = shell.showing()
        kept = [(one["typed"], one["rows"], one["selected"]["is"]) for one in (stood, shown)]
        assert kept[0] == kept[1], f"said again, the rows or the cursor moved: {kept}"
    finally:
        for one in ("ebbone", "ebbtwo"):
            (PRESENCE / f"{one}.json").unlink(missing_ok=True)
        shell.close_launcher()
        for one in ("ebbone", "ebbtwo"):
            left_the_node(f"s-{one}")


def test_a_cell_found_that_no_row_of_cells_lists_says_what_changed_with_no_key(
    shell: Shell,
) -> None:
    """A cell found by typing that no row of Cells lists says how full it grew, no key typed.

    Cells' rows count the cells by how they stand, so a found cell filling its context moves
    none of them, and no watch serves a row for a cell that isn't shown: its found row kept
    what it was found with until the next letter typed. Cells' headline says a stamp as
    anything a found row says changes (the seam's Cells), at most once a second, and the
    words found are asked again as it moves, said in place.
    """
    found_cell_fills_with_no_key(shell, {"state": "listening", "busy": False})


def test_a_cell_found_that_cells_lists_too_says_what_changed_with_no_key(shell: Shell) -> None:
    """A cell found by typing that Cells lists as well says how full it grew, no key typed.

    Cells lists a cell that needs him, so its watch serves that cell's row, and a found row
    the watch serves is drawn from the watch's record, not the answer's. What's found is
    drawn again only where the answer asked for it differs, so a row the watch told anew
    once an answer had found the cell as it now stood was never drawn: a cell found a moment
    after its record was laid read without its fullness until the next key, in 9 of 40 turns
    of two cases run one after the other (2026-12-15). This walk fills the cell once what's
    found has settled: it holds that a listed cell found is said anew at all, and passed
    twelve turns with that mend taken out, so the order itself is held by
    tests/documents.qml, which is red without it.
    """
    wants = {"kind": "question", "since": datetime.now(UTC).isoformat(), "said": "Which way?"}
    found_cell_fills_with_no_key(shell, {"state": "listening", "busy": False, "wants": wants})


def stepped_into_its_acts(shell: Shell, name: str) -> None:
    """Open Agents, find the cell named and step into its page, where its acts stand."""
    rows = into_page(shell, name)
    assert "Go To" in rows, f"{name}'s page offers no Go To: {rows}"


def journal_says(shell: Shell, since: int, words: str) -> None:
    """Wait for the shell's journal to say the words since the mark, which bounds no act."""
    deadline = time.monotonic() + 30
    while words not in launcher_on_niri.logged_since(shell, since):
        assert time.monotonic() < deadline, f"the journal never said {words!r}: {shell.tail()}"
        time.sleep(0.2)


def went_nowhere(address: str, heard: str) -> str:
    """Give Agents' journal line for a Go To that found no session, none here heard yet."""
    return (
        f'Go To found no session at "{address}", the sessions here not heard yet, heard by: {heard}'
    )


def walked_go_to_unheard_stays_shut(shell: Shell, name: str, address: str) -> None:
    """Walk the Go To of a session not heard yet from outside, the launcher shut: it stays so.

    The act waits for the launcher to be gone and runs as walked, so its why is told to its
    walk, answered by then, and the journal alone says it was refused. Opened to say it, as
    his own Go To is, the launcher came up over what he typed in, its first keys held back
    and its foot empty, the why dropped as a walk's is (a council, 2026-12-10). Agents'
    own line says who heard, so a report of a Go To that did nothing reads why.
    """
    since = shell.mark()
    asked = json.dumps({"steps": ["Agents", "Cells", name, "Go To"], "sure": True})
    did = json.loads(shell.as_account(shell.ipc("doing", shlex.quote(asked))))
    assert did.get("done"), f"a Go To walked from outside wasn't answered done: {did}"
    journal_says(shell, since, "run once the launcher was gone, was refused as it ran")
    journal_says(shell, since, went_nowhere(address, "late"))
    shown = shell.showing()
    up = shown["open"] or shown["opening"]
    assert not up, f"a walked Go To's refusal opened the launcher, saying {shown['saying']}"


# What the foot says of a Go To whose session isn't heard yet, as far as a case reads it.
UNHEARD_YET = "its session isn't heard yet"


@contextlib.contextmanager
def one_row_held(shell: Shell) -> Iterator[None]:
    """Hold the rows waiting for the launcher to be gone while the body lays what stands.

    Leaving lets them go, the one row the body asked running at once, its moment over.
    """
    held = gone_held(shell, hold=True)
    try:
        assert held == "held, 0 waiting, not due", f"holding the rows answered {held!r}"
        yield
        shell.launcher_until(lambda shown: shown["goneWaiting"] == 1 and shown["goneDue"])
    finally:
        let = gone_held(shell, hold=False)
    assert let == "let go, 1 waiting, due", f"letting the row go answered {let!r}"


def chord_pressed(shell: Shell) -> None:
    """Press the launcher's chord as niri runs it, down the socket launcher-say writes."""
    with socket.socket(socket.AF_UNIX) as said:
        said.connect(str(Path(os.environ["XDG_RUNTIME_DIR"]) / "launcher.sock"))
        said.sendall(b"toggle\n")
    shell.launcher_ready()


def word_let_go(shell: Shell) -> None:
    """Type a key so the foot lets the word go, and close the launcher."""
    shell.send_chars("x")
    shell.launcher_until(lambda shown: shown["open"] and UNHEARD_YET not in foot(shown))
    shell.close_launcher()


def pressed_go_to(shell: Shell, name: str) -> int:
    """Press a session's Go To, which shuts the launcher, and give the journal's mark before."""
    stepped_into_its_acts(shell, name)
    shell.down_to("Go To")
    pressed = shell.mark()
    shell.send_key("ret")
    shell.launcher_until(lambda shown: not shown["open"] and shown["goneWaiting"] == 1)
    return pressed


def late_go_to_stays_where_he_opened(shell: Shell, name: str, address: str) -> None:
    """Run his Go To of a session not heard yet once he has the launcher open again.

    The press shuts the launcher and its row waits; by the time it runs he has opened the
    launcher by his chord, so its word is said on that foot and the launcher stays.
    """
    with one_row_held(shell):
        pressed = pressed_go_to(shell, name)
        chord_pressed(shell)
    journal_says(shell, pressed, went_nowhere(address, "stayed"))
    shell.launcher_until(lambda shown: shown["open"] and UNHEARD_YET in foot(shown))
    word_let_go(shell)


def late_walk_says_nothing_where_he_opened(shell: Shell, name: str, address: str) -> None:
    """Run a Go To walked from outside once he has the launcher open: his foot stays as it was.

    A walk is a program's, so its word goes to its walk, answered by then, and the journal:
    nothing is said on a launcher he has up, and nothing kept for an opening of his.
    """
    asked = json.dumps({"steps": ["Agents", "Cells", name, "Go To"], "sure": True})
    with one_row_held(shell):
        since = shell.mark()
        did = json.loads(shell.as_account(shell.ipc("doing", shlex.quote(asked))))
        assert did.get("done"), f"a Go To walked from outside wasn't answered done: {did}"
        chord_pressed(shell)
        stood = shell.showing()
    journal_says(shell, since, went_nowhere(address, "late"))
    shown = shell.showing()
    before, after = (
        (one["open"], one["saying"], one["toldWaiting"], one["toldKept"]) for one in (stood, shown)
    )
    assert after == before, f"a walk's late word reached him: {before} became {after}"
    assert after[0], f"the launcher he opened didn't stay up: {after}"
    assert after[-1] == 0, f"a walk's late word was kept for his opening: {after}"
    shell.close_launcher()


def late_go_to_waits_out_a_links_launcher(shell: Shell, name: str, address: str) -> None:
    """Run his Go To of a session not heard yet over a launcher a link opened meanwhile.

    That launcher's first keys are held from him and its foot says the link's own word, so
    his waits: kept apart, left kept by the next opening a link makes, and said at the
    first his chord makes, by the road niri's binds take.
    """
    with one_row_held(shell):
        pressed = pressed_go_to(shell, name)
        did = followed(shell, "goTo", "GONE44")
        assert did == {"done": False, "said": NOT_HEARD}, did
        told_in_agents(shell, UNHEARD_YET)
        stood = shell.showing()
    journal_says(shell, pressed, went_nowhere(address, "waits"))
    shown = shell.showing()
    told = (shown["open"], shown["saying"], shown["toldKept"] - stood["toldKept"])
    assert told == (True, stood["saying"], 1), f"his late word didn't wait over a link's: {told}"
    word_let_go(shell)
    did = followed(shell, "goTo", "GONE44")
    assert did == {"done": False, "said": NOT_HEARD}, did
    told_in_agents(shell, UNHEARD_YET)
    kept = shell.showing()["toldKept"]
    assert kept == 1, f"an opening a link made left {kept} kept for his own, not the one"
    word_let_go(shell)
    taken = shell.mark()
    chord_pressed(shell)
    shell.launcher_until(
        lambda shown: shown["open"] and UNHEARD_YET in foot(shown) and shown["toldKept"] == 0
    )
    journal_says(shell, taken, "1 kept for an opening of his own taken in")
    word_let_go(shell)


def late_go_tos_reach_who_hears(shell: Shell, name: str, address: str) -> None:
    """Run a Go To of a session not heard yet late each way its word can go.

    Each waits for the launcher to be gone, held there (holdGone) while the case lays what
    stands as it runs, which the moment's length left no time for.
    """
    late_go_to_stays_where_he_opened(shell, name, address)
    late_walk_says_nothing_where_he_opened(shell, name, address)
    late_go_to_waits_out_a_links_launcher(shell, name, address)


def test_a_cells_page_made_before_the_sessions_were_heard_goes_to_its_session(
    shell: Shell,
) -> None:
    """Go To on a cell's page an opening made before its session was heard goes to it.

    The row took the daemon's own Go To as it was made, which does nothing, and nothing made
    it again once the sessions were heard (the round on #9124); made again as they were, a
    row he had stepped into by then still held the dead one (the round on #9133). The node
    is held stopped as the shell starts and Agents is opened and stepped into the cell's
    page, so its acts are made with no session heard. Pressed then, its Go To has nowhere
    to go and says so on Agents, as a session not heard yet and never as one that has ended,
    which nothing has said (the round on #9154). Stepped into again and left there, once the
    node goes on the sessions are said heard, which this waits on and on no time, and the
    same Go To, made before, goes to the session: it runs in no window the sandbox can
    reach, so Go To says so on the next opening, which shows the key did go to it.
    """
    wants = {"kind": "question", "since": datetime.now(UTC).isoformat(), "said": "Early?"}
    lay("EARLYQ", "Early Quest", {"state": "listening", "busy": False, "wants": wants})
    try:
        found(shell, "early quest", "Early Quest")
        shell.close_launcher()
        with launcher_on_niri.stopped(NODE_RAN[-1]):
            shell.restart()
            launcher_on_niri.warmed(shell)
            stepped_into_its_acts(shell, "Early Quest")
            shell.down_to("Go To")
            pressed = shell.mark()
            shell.send_key("ret")
            # Judged on the reading the wait passed on, not on a later one.
            seen: list[str] = []

            def said_gone(shown: Json) -> bool:
                foot = " ".join(shown["saying"]).replace("\xa0", " ")
                if shown["open"] and "its session isn't" in foot:
                    seen.append(foot)
                return bool(seen)

            shell.launcher_until(said_gone)
            early = seen[0]
            assert "its session isn't heard yet" in early, (
                f"a Go To pressed before any session was heard wasn't said as not heard: {early}"
            )
            assert "ended" not in early, f"it was said ended on no evidence: {early}"
            journal_says(shell, pressed, went_nowhere("EARLYQ", "opened"))
            shell.close_launcher()
            walked_go_to_unheard_stays_shut(shell, "Early Quest", "EARLYQ")
            late_go_tos_reach_who_hears(shell, "Early Quest", "EARLYQ")
            # A link's Go To and its carry, asked meanwhile of a session nothing names, say the
            # same: whichever key asks, nothing has said it ended.
            for verb in ("goTo", "carryTo"):
                did = followed(shell, verb, "GONE43")
                assert did == {"done": False, "said": NOT_HEARD}, did
                told_in_agents(shell, "its session isn't heard yet")
                refusal_fits_the_foot(shell, "its session isn't heard yet")
                shell.close_launcher()
            stepped_into_its_acts(shell, "Early Quest")
            since = shell.mark()
        shell.reported(
            "rows let go as the sessions were heard: ", lambda rest: int(rest) > 0, since
        )
        shell.down_to("Go To")
        shell.send_key("ret")
        shell.launcher_until(lambda shown: not shown["open"])
        shell.as_account(shell.ipc("collection", "agents"))
        shell.launcher_ready()
        shell.launcher_until(
            lambda shown: any(
                "Early Quest not opened" in said.replace("\xa0", " ") for said in shown["saying"]
            )
        )
    finally:
        (PRESENCE / "earlyq.json").unlink(missing_ok=True)
        shell.close_launcher()
        left_the_node("s-earlyq")


def test_an_asking_cells_return_before_its_session_is_heard_goes_to_it_and_into_no_page(
    shell: Shell,
) -> None:
    """Return on an asking cell's row, pressed before its session is heard, is a Go To.

    The row is the daemon's and leads with its Answer, served as a step into the cell's
    page, and the shell made that Return its own only of a session it held: in its first
    moments it holds none, so the foot said answer and Return stepped into the page, which
    answers nothing (B3QV1X's ruling, 2026-12-14). The node is held stopped as the shell
    starts, so the cell is listed with no session heard: its foot and its drawer's line
    both say Go To, and Return is that Go To, which has nowhere to go yet and says so, no
    page stepped into. Once the node goes on and the sessions are heard, the same row is
    made again: this one's ask has a choice to pick, so its foot and its drawer's line say
    Answer.
    """
    since = datetime.now(UTC).isoformat(timespec="milliseconds").replace("+00:00", "Z")
    choices = [{"value": "north", "label": "The North Berth"}]
    ask = {"question": "Which berth?", "choices": choices, "allowOther": False}
    wants = {"kind": "question", "since": since, "said": "Which berth?", "ask": ask}
    lay("BERTHQ", "Berthing Quest", {"state": "listening", "busy": False, "wants": wants})
    try:
        found(shell, "berthing quest", "Berthing Quest")
        shell.close_launcher()
        with launcher_on_niri.stopped(NODE_RAN[-1]):
            shell.restart()
            launcher_on_niri.warmed(shell)
            early = found(shell, "berthing quest", "Berthing Quest")
            assert early["verb"] == "go to", f"its foot says another Return than Go To: {early}"
            assert early["told"][:1] == ["\u21b5 go to"], early
            shell.launcher_until(rested_on("Berthing Quest"))
            named = [str(act) for act in shell.showing()["drawer"]["acts"]]
            assert named[:1] == ["\u21b5 Go To"], f"its drawer's line says another Return: {named}"
            assert "Answer" not in named, named
            pressed = shell.mark()
            shell.send_key("ret")
            # Judged on the reading the wait passed on, not on a later one.
            seen: list[Json] = []

            def said_unheard(shown: Json) -> bool:
                foot = " ".join(shown["saying"]).replace("\xa0", " ")
                if shown["open"] and UNHEARD_YET in foot:
                    seen.append(shown)
                return bool(seen)

            shell.launcher_until(said_unheard)
            assert seen[0]["held"][-1:] != ["Berthing Quest"], (
                f"Return stepped into the cell's page: {seen[0]['held']}"
            )
            journal_says(shell, pressed, went_nowhere("BERTHQ", "opened"))
            shell.close_launcher()
        found(shell, "berthing quest", "Berthing Quest")
        shell.launcher_until(lambda shown: (shown["selected"] or {}).get("verb") == "answer")
        shell.launcher_until(rested_on("Berthing Quest"))
        heard = shell.showing()
        assert heard["selected"]["told"][:1] == ["\u21b5 answer"], heard["selected"]
        named = [str(act) for act in heard["drawer"]["acts"]]
        assert named[:1] == ["\u21b5 Answer"], f"its drawer's line says another Return: {named}"
    finally:
        (PRESENCE / "berthq.json").unlink(missing_ok=True)
        shell.close_launcher()
        left_the_node("s-berthq")


def starts_asked(act: str) -> bool:
    """Ask the realm's node to stop, resume or list agents' starts, and say whether they're stopped.

    As his own `mycelium starts` does, which the node answers for his login alone.
    """
    asked = subprocess.run(
        [os.environ["MYCELIUM"], "--realm", REALM, "starts", act],
        capture_output=True,
        text=True,
        timeout=30,
        check=False,
    )
    assert asked.returncode == 0, f"the node refused to {act} starts: {asked.stderr}"
    stood = json.loads(asked.stdout)["Ok"]["Starts"]["stopped"]
    assert isinstance(stood, bool), asked.stdout
    return stood


def on_healths(shell: Shell, name: str) -> None:
    """Open Agents, step into Health and rest on the check named."""
    in_agents(shell)
    shell.down_to("Health")
    shell.step_in()
    shell.launcher_until(
        lambda shown: shown["held"] == ["agents", "Health"] and name in shown["rows"]
    )
    shell.down_to(name)


# A change whose link is known, landed by a cell of the case's own: none the paused session
# landed names a link, so none of those offers Open the Change.
LINKED = "A Landing Opens Its Change"
LINK = "https://example.org/core.nix/pull/2150"


def into_landing(shell: Shell, name: str, act: str) -> None:
    """Open Agents, step into Landed and into the landing named, and rest on one of its acts.

    Return on a landing does its first act, so its acts are stepped into from normal.
    """
    opened(shell)
    shell.down_to("Landed")
    shell.step_in()
    shell.launcher_until(lambda shown: name in shown["rows"])
    shell.down_to(name)
    shell.normal()
    shell.step_in("ctrl-bracketright")
    shell.launcher_until(
        lambda shown: shown["held"] == ["agents", "Landed", name] and act in shown["rows"]
    )
    shell.down_to(act)


def test_a_landings_open_the_change_opens_its_link_and_no_go_to_is_offered_with_no_window(
    shell: Shell,
) -> None:
    """A landing's own step holds Open the Change, which opens its link, and no dead Go To.

    Landed stayed the shell's own through the switch, its landings the daemon's records, and
    its acts were pressed on no real launcher: Open the Change asks for the landing's link
    to be opened, which the check's stand-in for xdg-open writes down. Go To the Session is
    offered only where the cell that landed it has a window to go to (Agents.qml's
    windowedOf), so a press never does nothing; the sandbox gives a laid cell none, so the
    step holds no such row here, and that act pressed is held by no check yet.
    """
    landing = {
        "at": (LANDED - timedelta(minutes=10)).isoformat(),
        "ref": "core.nix#2150",
        "what": LINKED,
        "url": LINK,
    }
    lay("MOORED", "Mooring Quest", {"state": "listening", "busy": False, "landings": [landing]})
    try:
        before = opened_before()
        into_landing(shell, LINKED, "Open the Change")
        acts = shell.showing()["rows"]
        assert acts[:1] == ["Open the Change"], (
            f"a landing with a link doesn't lead with it: {acts}"
        )
        assert "Go To the Session" not in acts, (
            f"Go To the Session is offered for a cell with no window to go to: {acts}"
        )
        shell.send_key("ret")
        shell.launcher_until(lambda shown: not shown["open"])
        asked = opened_since(before)
        assert asked == [LINK], f"Open the Change asked for another link than its own: {asked}"
    finally:
        (PRESENCE / "moored.json").unlink(missing_ok=True)
        shell.launcher_left_closed()
        left_the_node("s-moored")


def test_let_them_start_under_healths_starts_asks_the_daemon_at_his_own_return(
    shell: Shell,
) -> None:
    """Let Them Start, pressed under Health's Starts, asks the daemon to lift his stop.

    Starts Stopped stood at the old top and Return on it let them start; the places took the
    top over, so it stands under Health's Starts for as long as starts are stopped, and a
    stop could otherwise be lifted from no row (the seam's Where Today's Acts Go). His stop
    is put on the real node as his own command does, Health's Starts says so, the step into
    it lands on the one row, and his Return there asks the daemon. The daemon lifts a stop
    only for the shell's own process in the shell's own unit (asker.rs), and the sandbox
    runs the shell under no unit, so here it refuses: the row is taken back, saying only
    that it couldn't, the daemon's journal says why, and the stop stands. That a proved
    shell's ask lifts it is held where a machine runs the shell as its unit, in the
    reopens-under-orchestrators desktop test.
    """
    assert starts_asked("stop"), "the node took his stop and says starts aren't stopped"
    try:
        on_healths(shell, "Starts")
        # The daemon asks the node how starts stand every few seconds.
        shell.launcher_until(lambda shown: (shown["selected"] or {}).get("side") == "stopped")
        shell.step_in()
        shell.launcher_until(
            lambda shown: (
                shown["held"] == ["agents", "Health", "Starts"]
                and (shown["selected"] or {}).get("name") == "Starts Stopped"
            )
        )
        lifts = cast("Json", shell.showing()["selected"])
        assert lifts["verb"] == "start", f"Return on Starts Stopped isn't Let Them Start: {lifts}"
        assert lifts["told"][:1] == ["\u21b5 start"], lifts
        since = shell.mark()
        pressed_in_normal(shell)
        shell.reported("becoming ", bool, since)
        shell.reported("not become row:health:starts:stopped", bool, since)
        assert starts_asked("list"), "an ask the daemon refused lifted his stop all the same"
    finally:
        starts_asked("resume")
        shell.launcher_left_closed()


def test_dd_on_sessions_to_reopen_in_for_you_puts_the_last_boots_off(shell: Shell) -> None:
    """D on Sessions to Reopen in For You takes it out, as its Not Now does, and it stays out.

    Its foot says d puts it off, dd asks the agents daemon to put the last boot's off, the row
    dims where it stood, and For You opened next holds none (Joel, 2026-12-06: every row asking
    for him there is removable). Last in this file, since the last boot's stay put off for the
    rest of the run and the cases above list them.
    """
    try:
        in_needs(shell)
        shell.launcher_until(lambda shown: "Sessions to Reopen" in shown["rows"])
        shell.normal()
        shell.down_to("Sessions to Reopen")
        shell.launcher_until(foot_tells("d put off"))
        shell.send_chars("dd")
        shell.launcher_until(lambda shown: gone_from(shown, "agents:to-reopen"))
        shell.close_launcher()
        in_needs(shell)
        assert "Sessions to Reopen" not in shell.showing()["rows"], shell.showing()["rows"]
    finally:
        shell.close_launcher()


def test_an_answer_come_late_takes_the_place_of_the_cells_that_stood_for_it(shell: Shell) -> None:
    """A cell's name typed lists that cell, its answer come after its key was listed.

    While an answer is asked, the cells the words before found that still hold the letters
    stand for it. Among 5,000 cells the answer came 235 ms after the last key, and was taken
    in place, under the fifty «lat 49» had found: «lat 4999» stood on Lat 4901 Quest for as
    long as it stayed typed, the one cell asked for never listed (a hand run, 2026-12-14).
    At home, where Agents has one row, the best of what stood stayed dimmed under the cursor
    with the cell asked for below it, so Return went nowhere: «lat 1998» among 2,000 led
    with Lat 1990 Quest. The tree of sessions matched what the shell held, so it listed what
    was typed at once.

    Laid among thousands, the last key's answer came inside the eight milliseconds its list
    waits on a builder at rest, so the case held nothing of a late one (a council,
    2026-12-14). Two cells are found by all but the last letter, each holding the other's
    last letter too, and the agents daemon is held stopped as the last is typed: the one
    that led stands for the answer, and the other is asked for, so the answer let go must
    take the first one's place and the cursor with it.
    """
    quiet = {"state": "listening", "busy": False}
    cells = {"Neap 12 Tide 3": "neap 12", "Neap 13 Tide 2": "neap 13"}

    def late(*, at_home: bool) -> None:
        if at_home:
            shell.as_account(shell.ipc("toggle"))
            shell.launcher_ready()
        else:
            opened(shell)
        shell.type_in("neap 1", selecting="Neap 1")
        stood = shell.showing()["selected"]["name"]
        asked = next(name for name in cells if name != stood)
        words = cells[asked]
        since = shell.mark()
        with launcher_on_niri.stopped(ROWS_RAN[-1]):
            shell.send_chars(words[-1])
            # The key's list made without the answer, as its journal says, so what's
            # listed now stands for it.
            journal_says(shell, since, f'"{words}" listed without ')
            shell.launcher_until(
                lambda shown: shown["typed"] == words and shown["selected"]["name"] == stood
            )
        journal_says(shell, since, f'agents answered "{words}"')
        shell.launcher_until(
            lambda shown: (
                shown["typed"] == words
                and shown["rows"] == [asked]
                and shown["selected"]["name"] == asked
            )
        )
        shell.close_launcher()

    try:
        for at, title in enumerate(cells, 1):
            lay(f"NEAP{at:02d}", title, quiet)
        late(at_home=False)
        late(at_home=True)
    finally:
        for at, _ in enumerate(cells, 1):
            (PRESENCE / f"neap{at:02d}.json").unlink(missing_ok=True)
        shell.close_launcher()
        for at, _ in enumerate(cells, 1):
            left_the_node(f"s-neap{at:02d}")
