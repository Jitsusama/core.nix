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
what was told while shut, and nowhere once a key took the cursor. Shut, a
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
import time
from datetime import UTC, datetime, timedelta
from functools import partial
from pathlib import Path
from typing import TYPE_CHECKING, Any, cast

import launcher_on_niri
import pytest

if TYPE_CHECKING:
    from collections.abc import Callable, Collection, Iterator, Mapping

    from launcher_on_niri import Json, Shell

REALM = "harbour"
STATE = Path(os.environ["XDG_STATE_HOME"])
PRESENCE = STATE / "pi/agentic-harness.pi/mesh-workflow/presence"
STEER = STATE / "pi/agentic-harness.pi/steer"
# Where the harness marks each session it parks, a JSON file named by its id, which the node
# reads to call one whose owner is gone parked rather than closed.
PARKS = STATE / "pi/agentic-harness.pi/park-workflow/parked"
NODE = Path(os.environ["XDG_RUNTIME_DIR"]) / "mycelium" / f"{REALM}.sock"
# The node's process once the shell's fixture started it, for a case that holds it stopped.
NODE_RAN: list[int] = []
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


# What spend-watch writes for the launcher, here only the day's whole spend.
SPEND = Path(os.environ["XDG_RUNTIME_DIR"]) / "spend-watch" / "collection.json"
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
# The two seconds a session's drawer must stay on its row to read its answer, and a while longer.
A_STAY = 2.0
PAST_A_STAY = 2.5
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


def held_by_node() -> list[str]:
    """Give the sessions the node holds alive, by their keys, asked over its daemon interface."""
    with socket.socket(socket.AF_UNIX) as node:
        node.connect(str(NODE))
        node.sendall(b'{"id": 1, "ask": "hello"}\n{"id": 2, "ask": "list", "kind": "session"}\n')
        said = node.makefile()
        while True:
            answer = json.loads(said.readline())
            if answer.get("id") == 2:  # noqa: PLR2004
                return sorted(
                    record["key"]
                    for record in answer.get("records", [])
                    if record.get("state") != "ended"
                )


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
    SPEND.write_text(json.dumps({"v": 2, "agentsToday": "$214"}))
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
    with (logs / "agents.log").open("w") as log:
        # The agents daemon makes Agents' rows from the node, the store's own as the check
        # names it, as the account's unit runs it, and the sessions to reopen from what
        # the harness kept; this sandbox has no to-do daemon, nor any windows daemon.
        rows = subprocess.Popen(
            [os.environ["AGENTS"], "--vocabulary", os.environ["WORDS"], "--node", str(NODE),
             "--to-do", str(ROWS.parent / "to-do.sock"),
             "--windows", str(ROWS.parent / "windows.sock"), "--spend", str(SPEND),
             "--orchestrators", str(WORKFLOW / "orchestrators.json"),
             "--restore", str(RESTORE),
             "--kept", str(STATE / "agents/reopen.json"),
             "--landed", str(STATE / "agents/landed.json"), "--steer", str(STEER),
             "--shells", str(STATE / "quickshell/by-shell"), "--map", MAP,
             "--socket", str(ROWS)],
            stdout=log, stderr=log,
        )  # fmt: skip
    while not ROWS.exists():
        assert rows.poll() is None, (logs / "agents.log").read_text()
        assert time.monotonic() < deadline, "the agents daemon never listened"
        time.sleep(0.1)
    NODE_RAN.append(node.pid)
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


FOLD = "1 listening, 1 paused"


def into_orchestration(shell: Shell) -> None:
    """Open Agents and step into its orchestration: its own acts, Talk first, then its fold.

    Its acts lead what's inside, as a meeting's do, so Ctrl+] and the command line reach
    them as the tree's orchestrator row did (KP0L6A, 2026-11-12).
    """
    opened(shell)
    shell.step_in("ctrl-bracketright")
    shell.launcher_until(
        lambda shown: (
            shown["rows"][:1] == ["Talk"]
            and FOLD in shown["rows"]
            and "Stop" in shown["rows"][: shown["rows"].index(FOLD)]
        )
    )


def found(shell: Shell, typed: str, name: str) -> Json:
    """Open Agents, find a session's row there by its quest's name, and give the row.

    Typing finds it in its orchestration's fold as well.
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


def test_a_listening_sessions_return_asks_what_to_say_and_its_acts_stay_inside(
    shell: Shell,
) -> None:
    """A listening session's Return asks what to say to it; Ctrl+] holds every act, Talk too."""
    row = found(shell, "listening quest", "Listening Quest")
    assert row["verb"] == "talk", row
    assert row["told"][:1] == ["\u21b5 talk"], row
    # Asking changes nothing, so Return from the find asks at once.
    shell.send_key("ret")
    shell.launcher_until(
        lambda shown: shown["asking"] and shown["held"] == ["agents", "Listening Quest"]
    )
    # :q typed alone leaves the line rather than going to it as words, as Joel's vi keys
    # mean it: words given keep it asking for more, saying whom they went to.
    shell.send_chars(":q")
    shell.send_key("ret")
    shell.launcher_until(lambda shown: not shown["asking"])
    assert "Listening Quest" not in shell.showing()["footer"], shell.showing()
    shell.close_launcher()
    found(shell, "listening quest", "Listening Quest")
    shell.step_in("ctrl-bracketright")
    # Its acts are as the agents daemon serves them: one held here has a window to go to,
    # its kitty's, so Go To comes first, and the daemon was told of the realm's map, so its
    # place there comes after Talk, here and not on its drawer's line.
    shell.launcher_until(lambda shown: shown["rows"][:4] == ["Go To", "Talk", "Map", "Pause"])
    assert not shell.showing()["asking"], shell.showing()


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


def test_a_sessions_map_act_a_step_inside_opens_its_place_there_and_closes_the_launcher(
    shell: Shell,
) -> None:
    """A session's Map act, a step inside, opens the link its row was served, and closes.

    Joel, 2026-12-05: "go from it to the web or a terminal (most likely a terminal) easily".
    The link is the daemon's, whole, the session's address after the map's `#cell=`; the
    check's stand-in for xdg-open writes each link it's asked to open, a line each. Its
    drawer's line of acts leaves Map to the step inside: a fifth act there took a second line
    from the drawer's prose, where its turn is read (Y2YBTS, 2026-12-05).
    """
    before = opened_before()
    found(shell, "listening quest", "Listening Quest")
    # Waited for whole, since the drawer follows the row found once the letters rest, and the
    # orchestration's is out until then.
    shell.launcher_until(
        lambda shown: shown["drawer"]["acts"] == ["Go To", "\u21b5 Talk", "Pause", "Close"]
    )
    shell.step_in("ctrl-bracketright")
    shell.launcher_until(lambda shown: "Map" in shown["rows"])
    shell.down_to("Map")
    shell.send_key("ret")
    shell.launcher_until(lambda shown: not shown["open"])
    assert opened_since(before) == [f"{MAP}#cell=LISTEN"]


def test_an_orchestrations_map_is_a_row_inside_it_that_opens_its_place_there(
    shell: Shell,
) -> None:
    """Inside an orchestration Map is a row among its acts, served as a link the row opens.

    Its drawer names what's inside it but Map, so its acts lie as they did
    (test_an_orchestrators_acts_split_evenly_none_alone_on_a_line).
    """
    before = opened_before()
    opened(shell)
    lined = ["\u21b5 Talk", "Go To", "Pause", "Stop", "Close", FOLD]
    shell.launcher_until(lambda shown: shown["drawer"]["acts"] == lined)
    shell.step_in("ctrl-bracketright")
    shell.launcher_until(lambda shown: shown["rows"][:3] == ["Talk", "Go To", "Map"])
    shell.down_to("Map")
    shell.send_key("ret")
    shell.launcher_until(lambda shown: not shown["open"])
    assert opened_since(before) == [f"{MAP}#cell=BOSSES"]


def test_a_folded_sessions_drawer_leaves_its_map_to_the_step_inside(shell: Shell) -> None:
    """A session in its orchestration's fold names no Map on its drawer's line; its step does.

    Its row there is the daemon's, its acts named on its drawer as they're served, so the line
    leaves Map out by the one rule a session's own row does (SessionRow.lined). Return there
    does what it did before the map was offered, the first of its acts, and the drawer's mark
    is on that one: the daemon serves its Map last, since Go To and Talk are left out there
    and Map, which follows Talk, would lead.
    """
    names = into_the_fold(shell)
    shell.down_to(names[0])
    shell.launcher_until(rested_on(names[0]))
    shell.launcher_until(lambda shown: shown["drawer"]["acts"] == ["\u21b5 Pause", "Close"])
    returns = shell.showing()["selected"]["told"][:1]
    assert returns == ["\u21b5 pause"], f"Return on a session in the fold: {returns}"
    shell.step_in("ctrl-bracketright")
    shell.launcher_until(lambda shown: "Map" in shown["rows"] and "Pause" in shown["rows"])


def test_talk_to_opens_a_sessions_talk_empty_and_sends_nothing_until_joel_does(
    shell: Shell,
) -> None:
    """TalkTo and an address opens the launcher on that session's Talk, its field empty.

    A cell on the realm's map asks it (XUBK2E, 2026-11-15 [2b5c927a]): it lands where Return
    on the session's row does, and words after the address are never typed in, so a page can't
    say anything for Joel. An address no session has is said as one the launcher hasn't, and
    opens nothing. Whom each word names is tests/talk-to.qml's.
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
    did = followed(shell, "talkTo", "GONE42", quiet=False)
    assert did == {"error": "the launcher has nothing called GONE42"}, did
    assert not shell.showing()["open"], shell.showing()


def listed_afresh(shown: Json) -> bool:
    """Say whether Agents is listed as it opens: nothing typed, the cursor on its first row."""
    return (
        not shown["asking"]
        and shown["held"] == ["agents"]
        and shown["typed"] == ""
        and shown["rows"][:2] == ["Orchestrating Quest", "Closed"]
        and (shown["selected"] or {}).get("name") == "Orchestrating Quest"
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
            and (shown["selected"] or {}).get("name") not in (None, "Orchestrating Quest")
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
    into_orchestration(shell)
    before = len(launcher_on_niri.keys_presented_settled(shell))
    shell.normal()
    with shell.told("key framed Ctrl+t"):
        shell.send_key("ctrl-t")
    shell.launcher_until(lambda shown: shown["held"] == ["agents"])
    tagged = launcher_on_niri.keys_presented_settled(shell)[before:]
    keys = [(one.get("step"), (one.get("listed") or 0) > 0) for one in tagged]
    assert keys == [("", True)], f"Ctrl+T back from the orchestration: {tagged}"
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
    found(shell, "listening quest", "Listening Quest")
    shell.send_key("ret")
    shell.launcher_until(lambda shown: shown["asking"])
    shell.send_chars(words)
    shell.launcher_until(lambda shown: shown["typed"] == words)
    caret = shell.showing()["caret"]
    shells = STATE / "quickshell/by-shell"
    deadline = time.monotonic() + 10
    while not any(words in kept.read_text() for kept in shells.glob("*/launcher-drafts.json")):
        assert time.monotonic() < deadline, f"his words were never kept in {shells}"
        time.sleep(0.05)
    shell.restart()
    found(shell, "listening quest", "Listening Quest")
    shell.send_key("ret")
    shell.launcher_until(lambda shown: shown["asking"])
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
    found(shell, "listening quest", "Listening Quest")
    shell.send_key("ret")
    shell.launcher_until(lambda shown: shown["asking"])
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
    found(shell, "listening quest", "Listening Quest")
    shell.send_key("ret")
    shell.launcher_until(lambda shown: shown["asking"])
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
    found(shell, "listening quest", "Listening Quest")
    shell.send_key("ret")
    shell.launcher_until(lambda shown: shown["asking"])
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
    """Open Listening Quest's talk again from a shut launcher, typing as it opens."""
    found(shell, "listening quest", "Listening Quest")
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
        found(shell, "listening quest", "Listening Quest")
        shell.send_key("ret")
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


def test_a_sessions_drawer_names_the_repo_its_record_says_over_its_folder(shell: Shell) -> None:
    """The drawer's eyebrow says the repo a record names, not the folder it works in."""
    found(shell, "listening quest", "Listening Quest")
    shell.launcher_until(
        lambda shown: (
            (shown["drawer"] or {}).get("eyebrow", "").startswith("LISTEN \u00b7 core.nix \u00b7")
        )
    )


def test_a_session_past_80_percent_full_says_so_first_and_its_drawer_its_figures(
    shell: Shell,
) -> None:
    """Past 80% of its context, a row says how full before how it stands, in the warning's hue."""
    usage_dated_today("LISTEN")
    row = found(shell, "listening quest", "Listening Quest")
    # Found by typing, whom it's under leads, before what's its own.
    assert row["side"].endswith(" \u00b7 84% full \u00b7 listening"), row
    assert row["hue"] == "warning", row
    # Its drawer's glance gives its last turn and how full its context is, the figures that
    # move as it works, and folds the rest under z a by gen_ai's names (VKCF3Z, 2b03e43c).
    moving = ["Last Turn", "Context"]
    folded = ["Model", "Turns Today", "Tokens", "Cache"]
    shell.launcher_until(
        lambda shown: (
            [fact for fact in shown["drawer"]["facts"] if fact in moving] == moving
            and shown["drawer"]["nerd"][: len(folded)] == folded
        )
    )
    # Context alone draws a figure beside its value, Meter's stroke of how full.
    shell.launcher_until(lambda shown: drawn_figures(shown) == {"Context": "stroke"})
    # Once spend-watch says how its day went, its spend today carries its hours as a
    # spark, and what rebuilding its context cost follows, with no key pressed.
    day = {"graph": {"shape": "spark", "values": [0, 0.4, 1]}, "rebuilt": "$1.20"}
    spent = {"sessions": {"s-listen": "$4.20"}, "sessionsToday": {"s-listen": day}}
    SPEND.write_text(json.dumps({"v": 2, "agentsToday": "$214", **spent}))
    try:
        shell.launcher_until(
            lambda shown: (
                drawn_figures(shown) == {"Context": "stroke", "Spent Today": "spark"}
                and "Context Rebuilt" in shown["drawer"]["nerd"]
            )
        )
    finally:
        SPEND.write_text(json.dumps({"v": 2, "agentsToday": "$214"}))


def shown_first(drawer: Json) -> list[str]:
    """Give the facts a drawer's first screen shows, each laid above its foot.

    Its more line counts what runs below its words as well as its facts, so the facts are
    read by where each is laid rather than by that count.
    """
    facts = cast("list[str]", drawer["facts"])
    lines = cast("list[float]", drawer["lines"]["facts"])
    foot = cast("float", drawer["foot"])
    return [fact for fact, line in zip(facts, lines, strict=True) if line < foot]


@pytest.mark.usefixtures("at_shots_scale")
def test_a_sessions_drawer_glances_at_six_facts_at_most_and_folds_the_rest(
    shell: Shell, shoot: Callable[[str], None]
) -> None:
    """Its glance says its last turn and how full, all on its first screen, its quest's prose under.

    How it stands is its row's, so with no step it says no Doing. What its quest is about
    is the drawer's prose, not a fact, since it runs long (VKCF3Z, a2101591), and leaves out
    the title the drawer already says, drawn whole rather than cut, since z a opens the fold
    rather than reading on (VKCF3Z, e3bb38e5). Its glance holds six facts at most, in
    VKCF3Z's order (2b03e43c); the rest, its quest and machine among them, is folded under
    z a after its figures, so none is lost.
    """
    usage_dated_today("LISTEN")
    found(shell, "listening quest", "Listening Quest")
    glance = ["Last Turn", "Context"]
    # Its figures folded too, so a drawer from before its usage was laid again isn't read.
    shell.launcher_until(
        lambda shown: (
            shown["drawer"]["shown"]
            and shown["drawer"]["facts"] == glance
            and "Cache" in shown["drawer"]["nerd"]
        )
    )
    drawer = shell.showing()["drawer"]
    assert shown_first(drawer) == glance, f"its first screen hides some: {drawer}"
    summary = WORKS_ON.removeprefix("Listening Quest: ")
    assert drawer["body"] == summary, drawer
    assert drawer["bodyDrawn"] == summary, drawer
    unfolded(shell, shoot, "agents-drawer-glance")
    nerd = drawer["nerd"]
    assert "Doing" not in nerd, drawer
    assert nerd.index("Quest") > nerd.index("Cache"), drawer
    # Nor does its row's note, under the same title; found by typing, whom it's under leads.
    note = shell.showing()["selected"]["note"]
    assert note == f"under BOSSES \u00b7 {summary}", note
    # One that says where it stands leads its glance with its own three lines, what it does,
    # what it waits on and what it landed last, each in its words on its first screen. The
    # landing it recorded is folded under z a where its own words took its place, so the
    # change it names is never lost.
    found(shell, "paused quest", "Paused Quest")
    stands = ["Doing", "Waiting On", "Last Landing"]
    shell.launcher_until(
        lambda shown: (
            shown["drawer"]["shown"]
            and shown["drawer"]["facts"][:3] == stands
            and "Last Landing" in shown["drawer"]["nerd"]
        )
    )
    stood = shell.showing()["drawer"]
    assert shown_first(stood)[:3] == stands, f"its first screen hides where it stands: {stood}"
    # Each as it's drawn, by its name, its words before when it said them.
    drawn = dict(zip(stood["drawnFacts"], stood["values"], strict=True))
    parts = [str(drawn.get(name)).split(" \u00b7 ") for name in stands]
    lines = [text["text"] for text in STRIP.values()]
    assert [said[0] for said in parts] == lines, f"its own words are not its glance's: {stood}"
    whens = [said[1:] for said in parts]
    timed = all(len(when) == 1 and any(digit.isdigit() for digit in when[0]) for when in whens)
    assert timed, f"a line of its own is drawn without when it said it: {whens}"


def test_za_shows_a_sessions_fold_above_its_more_line_its_prose_giving_way(shell: Shell) -> None:
    """Opened by z a, the fold's line and its first bit stand above the more line.

    A session's prose runs past its card, so opened, the fold would stand under it, out of
    sight, and z a would change nothing seen. The prose gives up whole lines from its end for
    the fold instead, its rest counted under the more line (VKCF3Z, bfdad751).
    """
    found(shell, "listening quest", "Listening Quest")
    shell.launcher_until(lambda shown: shown["drawer"]["shown"] and shown["drawer"]["nerd"])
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


def test_a_paused_sessions_glyph_is_never_drawn_in_a_live_ones_colour(shell: Shell) -> None:
    """A paused row's glyph is muted, never the listening row's colour (#2052)."""
    # Both only wait under the orchestrator, so they're drawn inside its fold.
    into_orchestration(shell)
    shell.down_to("1 listening, 1 paused")
    shell.step_in()
    names = ("Listening Quest", "Paused Quest")
    shell.launcher_until(lambda shown: all(name in shown["rows"] for name in names))
    laid = json.loads(shell.as_account(shell.ipc("laidOut")))
    inks = {
        name: row["words"][0]["ink"]
        for row in laid["rows"]
        for name in names
        if any(word["text"] == name for word in row["words"])
    }
    assert set(inks) == set(names), laid["rows"]
    assert inks["Paused Quest"] != inks["Listening Quest"], f"paused looks live: {inks}"


def test_a_sessions_drawer_lists_its_acts_and_arrows_past_it_make_none_of_its_rows(
    shell: Shell,
) -> None:
    """A session's drawer lists only its acts, and moving between sessions makes no rows.

    Listing them by making the row's verbs made its facts and acts as rows, about nine for each
    arrow resting on a session, 891 in a held arrow's turns (keeps-up, 2026-11-12), and named
    each fact as an act. The sessions are inside their orchestration's fold.
    """
    names = into_the_fold(shell)
    shell.down_to(names[0])
    shell.launcher_until(rested_on(names[0]))
    acts = shell.showing()["drawer"]["acts"]
    # Inside its orchestration a session needing nothing of Joel isn't talked to there
    # (VKCF3Z, 3a742b67), so Return's act leads whichever the daemon serves first.
    assert acts[0].startswith("\u21b5 "), acts
    assert not {"Quest", "Address"} & {act.split(" ")[-1] for act in acts}, acts
    before = made_by_agents(shell)
    for _ in range(ARROWS_PAST):
        for key, name in (("down", names[1]), ("up", names[0])):
            shell.send_key(key)
            shell.launcher_until(rested_on(name))
    made = made_by_agents(shell) - before
    assert made == 0, f"arrows between two sessions made {made} of Agents' rows"


# The fold's sessions, in the order it lists them.
FOLDED = ("Listening Quest", "Paused Quest")


def into_the_fold(shell: Shell) -> tuple[str, str]:
    """Step into the orchestration's fold, and give its sessions' names once both are listed."""
    into_orchestration(shell)
    shell.down_to(FOLD)
    shell.step_in()
    shell.launcher_until(lambda shown: all(name in shown["rows"] for name in FOLDED))
    return FOLDED


def rested_on(name: str) -> Callable[[Json], bool]:
    """Test that the session named is selected, its drawer out and listing its acts."""
    return lambda shown: (
        (shown["selected"] or {}).get("name") == name
        and bool((shown["drawer"] or {}).get("shown"))
        and bool((shown["drawer"] or {}).get("acts"))
    )


def test_a_sessions_drawer_beside_the_one_drawn_comes_with_its_key(shell: Shell) -> None:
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
    names = into_the_fold(shell)
    rows = cast("list[str]", shell.showing()["rows"])
    assert rows.index(names[1]) == rows.index(names[0]) + 1, f"the fold's rows: {rows}"
    shell.down_to(names[0])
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


def test_a_paused_sessions_return_lands_on_resume_and_a_second_sends_it(shell: Shell) -> None:
    """A paused session's Return lands on Resume, which changes how it stands; a second resumes."""
    row = found(shell, "paused quest", "Paused Quest")
    assert row["verb"] == "resume", row
    # From the find its foot names the act Return leads to, though the first
    # press only lands: no Return hint is the glyph alone (VKCF3Z, 2026-11-07).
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
    shell.launcher_until(lambda shown: not shown["open"])
    inbox = STEER / "PAUSED"
    deadline = time.monotonic() + 10
    while not any(inbox.glob("*.json")):
        assert time.monotonic() < deadline, "nothing reached the paused session's inbox"
        time.sleep(0.1)
    told = [json.loads(one.read_text()) for one in inbox.glob("*.json")]
    assert [one["act"] for one in told] == ["resume"], told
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


def test_a_sessions_drawer_marks_return_on_the_act_return_does(shell: Shell) -> None:
    """Each session's drawer marks Return on the act its Return does, whatever its state.

    The drawer marked the first of the shell's own acts, Talk or Go To, while Return did the
    daemon's act for its state, Resume for one paused (2026-11-19), so the drawer said one act
    and Return did another; Joel answers a session in any state with one Return.
    """
    for typed, name, act in (("paused quest", "Paused Quest", "Resume"),
                             ("listening quest", "Listening Quest", "Talk")):  # fmt: skip
        row = found(shell, typed, name)
        shell.launcher_until(rested_on(name))
        acts = shell.showing()["drawer"]["acts"]
        marked = [one for one in acts if one.startswith("\u21b5 ")]
        assert marked == [f"\u21b5 {act}"], (row["verb"], acts)
        shell.close_launcher()


def test_a_sessions_stop_is_an_ending_return_writes_and_a_second_steers(shell: Shell) -> None:
    """Return on Stop writes :interrupt rather than stopping; a second steers a stop, unasked."""
    into_orchestration(shell)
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
    """Close, last among a session's acts, asks what it leaves, and Return steers it a close.

    The ask is answered as an armed row is (Joel, 2026-11-13): a Return more does it, its foot
    saying so, and any other key, y among them, lets it go without reaching the line.

    It pins the ask and its keys to one clock: askOnce puts the ask on the field's keyNow,
    KeyTimes' monotonic clock, which times the Return too. Were the ask put on the wall clock
    while its keys kept KeyTimes', that Return would read as early for as long as the ask
    stands, and nothing would be steered.
    """
    into_orchestration(shell)
    rows = shell.showing()["rows"]
    assert rows[: rows.index(FOLD)][-1:] == ["Close"], rows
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
    in_for_you(shell)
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
    in_for_you(shell)
    shell.launcher_until(lambda shown: "To Try" not in shown["rows"])
    shell.down_to("History")
    shell.step_in()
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


def test_an_orchestrations_waiting_sessions_fold_into_one_row_return_steps_into(
    shell: Shell,
) -> None:
    """Those only waiting fold into one row saying each state it holds; Return steps in to them."""
    into_orchestration(shell)
    shell.down_to("1 listening, 1 paused")
    assert shell.showing()["selected"]["told"][:1] == ["\u21b5 open"], shell.showing()
    shell.step_in()
    shell.launcher_until(lambda shown: shown["rows"][:2] == ["Listening Quest", "Paused Quest"])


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
def test_agents_top_level_is_the_rows_its_daemon_serves_ready(
    shell: Shell, shoot: Callable[[str], None]
) -> None:
    """Agents opens on the orchestration rows the agents daemon serves as agents-top.

    The shell draws them as served rather than laying them out (VKCF3Z, 3a742b67).
    """
    opened(shell)
    row = shell.showing()["selected"]
    # The daemon says how its sessions stand together; the tree said only its own state.
    assert row["side"] == "1 of 3 working", row
    assert row["told"][:1] == ["\u21b5 talk"], row

    # Its drawer is its session's, worded as every session's is: the daemon
    # serves that eyebrow as items and its facts as labels and values, which
    # read as a ready row's drew "[object" over blank facts.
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


def test_an_orchestrators_acts_split_evenly_none_alone_on_a_line(shell: Shell) -> None:
    """Acts too wide for one line split evenly over two, none alone on one.

    The orchestrator's five acts left Close alone under the other four at 288 pixels, a wrap
    as gross as any (VKCF3Z, 448f6cc6).
    """
    opened(shell)
    shell.launcher_until(lambda shown: shown["drawer"]["shown"] and shown["drawer"]["acts"])
    drawer = shell.showing()["drawer"]
    laid = cast("list[int]", drawer["actsLaid"])
    assert sum(laid) == len(drawer["acts"]), f"its acts aren't all laid: {drawer}"
    # Its step into its sessions, last, is too wide to share a line with
    # Close, so it stands alone; the five before it split evenly over two,
    # Return's act leading the longer.
    assert laid == [3, 2, 1], f"its acts aren't split evenly, one alone only as it must: {drawer}"


def test_an_identifier_in_a_fold_is_never_broken_its_name_standing_above_it(shell: Shell) -> None:
    """A quest's id too wide for the fold's value column stands whole under its name.

    At twenty letters, QEST-20261107-BOSSES won't fit beside Quest in a 288-pixel drawer and
    broke at its hyphen; it stands under its name at the full measure instead, as the
    glance's facts do (VKCF3Z, bfdad751).
    """
    opened(shell)
    shell.launcher_until(
        lambda shown: shown["drawer"]["shown"] and "Quest" in shown["drawer"]["nerd"]
    )
    shell.normal()
    shell.send_chars("za")
    shell.launcher_until(lambda shown: shown["drawer"]["folded"] is False)
    drawer = shell.showing()["drawer"]
    shell.send_chars("za")
    shell.launcher_until(lambda shown: shown["drawer"]["folded"] is True)
    shell.on_find()
    bits = dict(zip(drawer["nerd"], drawer["nerdDrawn"], strict=True))
    assert bits["Quest"] == {"lines": 1, "under": True}, f"its quest's id breaks: {bits}"


def test_a_session_whose_folder_is_gone_says_so_before_return_and_is_forgotten(
    shell: Shell,
) -> None:
    """One to reopen whose folder is gone says so on its row and holds only Forget It.

    Reopen Them All counts what it will reopen, the other alone, rather than a notice saying
    after that one wasn't (VKCF3Z, 2026-11-07).
    """
    opened(shell)
    shell.down_to("Sessions to Reopen")
    shell.step_in()
    shell.launcher_until(
        lambda shown: (
            shown["rows"] == ["Reopen Them All", "Harbour", "Given Back", "Not Now"]
            and (shown["selected"] or {}).get("side") == "1 of 2 \u00b7 1 folder gone"
        )
    )
    shell.down_to("Given Back")
    row = shell.showing()["selected"]
    gone = (row["side"], row["alerts"], row["hue"])
    assert gone == ("~/trees/given-back is gone", True, "alert"), row
    # The count of what failed wears the ink the row that failed says it in,
    # and "1 of 2" the side's own.
    words = [w for r in json.loads(shell.as_account(shell.ipc("laidOut")))["rows"]
             for w in r["words"]]  # fmt: skip
    alert = next(w["ink"] for w in words if w["text"] == "~/trees/given-back is gone")
    count = next(w["styled"] for w in words if w["text"] == "1 of 2 \u00b7 1 folder gone")
    assert f'<font color="{alert}">1 folder gone</font>' in count, (alert, count)
    assert count.startswith("1 of 2 "), count
    # It holds no Reopen: Return steps in, to Forget It alone.
    assert row["told"][:1] == ["\u21b5 open"], row
    shell.step_in()
    shell.launcher_until(lambda shown: shown["rows"] == ["Forget It"])
    # Forgetting ends what's offered, so Return writes :forget, which runs at once on a
    # session whose folder has gone, since it couldn't be reopened anyway.
    shell.send_key("ret")
    shell.launcher_until(
        lambda shown: (shown["command"] or {}).get("line") == "forget" and not shown["linedFresh"]
    )
    shell.send_key("ret")
    shell.launcher_until(lambda shown: not shown["open"])
    # Forgotten, it's no longer offered, and the harness's record is as it wrote it.
    opened(shell)
    shell.down_to("Sessions to Reopen")
    assert shell.showing()["selected"]["side"] == "1 session", shell.showing()
    shell.step_in()
    shell.launcher_until(lambda shown: shown["rows"] == ["Reopen Them All", "Harbour", "Not Now"])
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
    in_for_you(shell)
    shell.launcher_until(lambda shown: "Sessions to Reopen" in shown["rows"])
    # The same row as in Agents: Return steps in to Reopen Them All.
    shell.down_to("Sessions to Reopen")
    shell.step_in()
    shell.launcher_until(lambda shown: shown["rows"][:1] == ["Reopen Them All"])


def test_agents_says_how_its_sessions_stand_together_at_home_and_found_by_name(
    shell: Shell,
) -> None:
    """Home's Agents row and the row "agents" finds say "1 working \u00b7 $214 today" at the right.

    At home, as everywhere a place's row stands, nothing is said after its name, how its sessions
    stand together is said at its right, and they're named in its drawer (VKCF3Z, dae7fb67).
    """
    together = "1 working \u00b7 $214 today"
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
    # spend-watch's next sum reaches the open row, with no key pressed.
    SPEND.write_text(json.dumps({"v": 2, "agentsToday": "$215"}))
    shell.launcher_until(lambda shown: shown["selected"]["side"] == "1 working \u00b7 $215 today")
    shell.step_in()
    shell.launcher_until(lambda shown: shown["held"] == ["agents"])


def agents_at_home(shell: Shell) -> str:
    """Give what home's Agents row says, the launcher opened at home."""
    shown = shell.showing()
    reads = [thing["reads"] for thing in shown["things"] if thing["is"] == "collection:agents"]
    return reads[0] if reads else ""


def passed_over_unread(
    shell: Shell, talk: Path, unread: str, answering: Callable[[Json], bool]
) -> None:
    """Pass over a session's drawer, found and gone again, and see the talk left unread."""
    # Typing went past the session's row a letter at a time, its drawer out for as long as
    # the letters took, which a loaded builder stretches past a stay: that's a read, as the
    # shell is right to say (Y2YBTS, 2026-11-12). With nothing selected now no stay runs, so
    # once any read begun while typing has landed, the talk is made unread again.
    time.sleep(PAST_A_STAY)
    talk.write_text(unread)
    # Passed over: found, then gone again at one more letter. The shell's drawer is out only
    # between the Backspace sent and its going seen, so that bounds it: under a stay, a read
    # is wrong. A loaded builder can stretch it past one, where a read is right, so that pass
    # proves nothing and is tried again with the talk unread.
    for _ in range(3):
        sent = time.monotonic()
        shell.send_key("backspace")
        shell.launcher_until(answering)
        shell.send_chars("x")
        shell.launcher_until(lambda shown: not answering(shown))
        out = time.monotonic() - sent
        # Past a stay, the shell would have read it by now if it reads a pass-over.
        time.sleep(PAST_A_STAY)
        read = '"stage":"read"' in talk.read_text()
        if out < A_STAY:
            assert not read, f"a drawer out at most {out:.1f} s was read"
            return
        talk.write_text(unread)
    slow = "no pass over a drawer took under two seconds in three"
    raise AssertionError(slow)


def test_an_answered_talk_is_counted_at_home_until_joel_reads_it_in_its_drawer(
    shell: Shell,
) -> None:
    """A session that answered Joel's talk is counted at home, calmly, until he reads it.

    Its drawer leads with what he asked and what came back; keeping it there two seconds is
    reading it, which the daemon says in the talk's own file, so the count goes, but the drawer
    keeps it there while he reads (Joel, 2026-11-11: "how do i know when a sessions answers a
    talk?"). A drawer only passed over isn't read (VKCF3Z, 2026-11-12, on #3547).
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
        # One letter past its name finds no session, so its drawer shows only from the
        # Backspace below, for as long as the test takes to type the letter again.
        opened(shell)
        shell.type_in("listening questx")
        # The answer says when it came after it, as a landing does.
        answered = f"{answer} \u00b7 Wed 11 Nov, 21:01"

        def answering(shown: Json) -> bool:
            drawer = cast("Json", shown["drawer"] or {})
            facts = cast("list[str]", drawer.get("facts", []))
            values = cast("list[str]", drawer.get("values", []))
            return facts[:2] == ["You Asked", "Its Answer"] and values[:2] == [asked, answered]

        assert shell.showing()["selected"] is None, shell.showing()
        passed_over_unread(shell, talk, unread, answering)
        shell.send_key("backspace")
        shell.launcher_until(answering)
        deadline = time.monotonic() + 10
        while '"stage":"read"' not in talk.read_text():
            assert time.monotonic() < deadline, talk.read_text()
            time.sleep(0.1)
        # Read, it's still there to read on.
        assert shell.showing()["drawer"]["values"][:2] == [asked, answered], shell.showing()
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
    session down to its talk's parts, with the path, the rows, their sides and the drawer
    filled with long words and a word too long for any line, asks the launcher which words
    broke out (Contained.js), and none may. Where words are drawn needs no system service,
    so it's proven here rather than in a VM (docs/testing.md, The Pyramid).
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
        none_broke_out("the session found, its drawer out")
        shell.step_in("ctrl-bracketright")
        shell.launcher_until(
            lambda shown: any(row.startswith("why did the launcher") for row in shown["rows"])
        )
        name = next(
            row for row in shell.showing()["rows"] if row.startswith("why did the launcher")
        )
        none_broke_out("inside the session")
        shell.down_to(name)
        none_broke_out("its talk selected, its drawer out")
        shell.step_in()
        shell.launcher_until(lambda shown: shown["rows"][:2] == ["You Said", "How It Went"])
        none_broke_out("its parts, what Joel said selected")
        shell.down_to("How It Went")
        none_broke_out("its parts, how it went selected")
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


def test_a_closed_orchestrator_stands_dimmed_at_the_trees_end_the_last_live_first(
    shell: Shell,
) -> None:
    """The closed are one row after every live one, holding the last live first, dimmed.

    Return on one reopens it (VKCF3Z, 3a742b67: "Closed is one row at the end").
    """
    # Lamplight's orchestration spent today; Beacon's spent nothing.
    family = {"all": "$14.20", "own": "$3.10", "under": "$11.10"}
    SPEND.write_text(
        json.dumps({"v": 2, "agentsToday": "$214", "families": {"QEST-20261107-LAMPLT": family}})
    )
    opened(shell)
    shell.down_to("Closed")
    shell.step_in()
    shell.launcher_until(lambda shown: shown["rows"][:2] == ["Lamplight", "Beacon"])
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
    assert shell.showing()["selected"]["side"] == "closed", shell.showing()["selected"]
    # Its acts: Reopen, then its talks, of which it has none.
    shell.step_in("ctrl-bracketright")
    shell.launcher_until(lambda shown: shown["rows"] == ["Reopen"])


HEADINGS = {"Repositories", "Quests", "Groups", "Machines"}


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
def test_networks_is_one_row_after_the_tree_its_kinds_under_headings_never_selected(
    shell: Shell, shoot: Callable[[str], None]
) -> None:
    """One Networks row after the tree steps into every other network, under its kind's heading.

    A heading is never selected: the selection lands on the first network, j and k step over
    headings, and the gutter numbers only the rows (VKCF3Z, e1eb0ebe; Y2YBTS, fc1b8044).
    """
    opened(shell)
    shell.down_to("Networks")
    took = presented_after(shell, "ret")
    logging.getLogger(__name__).info("LAB the step into Networks was presented %s ms on", took)
    shell.launcher_until(
        lambda shown: shown["rows"][:4] == ["Repositories", "core.nix", "Groups", "harbour"]
    )
    assert shell.showing()["selected"]["name"] == "core.nix", shell.showing()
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
    shell.launcher_until(lambda shown: shown["selected"]["name"] == "harbour")
    shoot("agents-networks-stepped")
    shell.send_chars("k")
    shell.launcher_until(lambda shown: shown["selected"]["name"] == "core.nix")
    # G lands on the last network, the list scrolled so the Machines heading shows above it.
    shell.send_chars("G")
    shell.launcher_until(lambda shown: shown["selected"]["name"] == "machines")
    shoot("agents-networks-scrolled")
    shell.send_chars("gg")
    shell.launcher_until(lambda shown: shown["selected"]["name"] == "core.nix")
    # Return on a network steps into its cells, each its session's own row.
    shell.step_in()
    shell.launcher_until(lambda shown: sorted(shown["rows"]) == ["Listening Quest", "Paused Quest"])
    shell.close_launcher()


# A network's drawer's glance, in VKCF3Z's order, what none says left out (e1eb0ebe).
NETWORK_GLANCE = [
    "Standing",
    "Spent Today",
    "Busiest",
    "Machines",
    "Branched From",
    "Last Changed",
]


def test_a_networks_drawer_glances_in_its_order_and_y_copies_its_short_name(
    shell: Shell,
) -> None:
    """A network's drawer says how it stands and when it changed, and y copies its short name.

    It's served in ready-rows' own drawer shape, so it's drawn as any ready-rows drawer is,
    titled by its row's name, its short name folded under z a (VKCF3Z, e1eb0ebe).
    """
    opened(shell)
    shell.down_to("Networks")
    shell.step_in()
    shell.launcher_until(lambda shown: shown["selected"]["name"] == "core.nix")
    shell.normal()
    shell.send_chars("j")
    shell.launcher_until(
        lambda shown: (
            shown["selected"]["name"] == "harbour"
            and bool((shown["drawer"] or {}).get("shown"))
            and shown["drawer"]["title"] == "harbour"
        )
    )
    drawer = shell.showing()["drawer"]
    facts = cast("list[str]", drawer["facts"])
    assert facts == [fact for fact in NETWORK_GLANCE if fact in facts], drawer
    assert {"Standing", "Last Changed"} <= set(facts), drawer
    assert "Short Name" in drawer["nerd"], drawer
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
TOP_ROWS = ("core.nix", "harbour")


@pytest.mark.usefixtures("at_twice")
def test_networks_never_rests_with_a_row_or_a_heading_cut(shell: Shell) -> None:
    """Where Networks' rows overflow the card, each step leaves no row or heading cut.

    A view rests on a row's top and draws only what's wholly in it, a heading only with its
    first row (VKCF3Z, c09d8222), and the gutter numbers only the rows it draws. A row is whole
    when what it draws fits: its ground selected, its words otherwise (VKCF3Z, 889f9a7d), so
    harbour, whose words fit above the foot though its ground wouldn't, is drawn at the top.
    """
    opened(shell)
    shell.down_to("Networks")
    shell.step_in()
    shell.launcher_until(lambda shown: shown["selected"]["name"] == "core.nix")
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
    # core.nix and harbour, each numbered, neither cut.
    assert top["drawnRows"] == len(top["gutter"]["numbers"]) == len(TOP_ROWS), top
    assert [name for name in top["rows"] if name in TOP_ROWS] == list(TOP_ROWS), top
    assert top["cut"] == [], top
    steps = [("j", "harbour"), ("j", "machines"), ("k", "harbour"), ("k", "core.nix")]
    for key, name in [*steps, ("G", "machines"), ("gg", "core.nix")]:

        def rested(shown: Json, name: str = name) -> bool:
            return bool(
                shown["selected"]["name"] == name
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
    Core.nix's network is among the rows the Networks row holds, not the tree's (KP0L6A,
    2fed5a19), and is found there all the same.
    """
    did = followed(shell, "talkTo", "repo.core-nix")
    assert did == {"done": False, "said": "didn't talk: a network has no one lead"}, did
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


def test_network_opens_on_its_row_in_networks_selected_and_on_nothing_none_has(
    shell: Shell,
) -> None:
    """Network and a network's name opens Agents' Networks, that network's row selected.

    A mycelium: link to a network on the realm's map asks it (XUBK2E, 2026-11-15 [2b5c927a]),
    landing where a step into Networks and a walk down to it would. Only the first word names
    one; a name no network has is said as one the launcher hasn't, and opens nothing.
    """

    def on(name: str) -> Callable[[Json], bool]:
        return lambda shown: (
            shown["open"]
            and shown["held"] == ["agents", "Networks"]
            and (shown["selected"] or {}).get("name") == name
        )

    for said, name in (("repo.core-nix", "core.nix"), ("machines go", "machines")):
        did = followed(shell, "network", said)
        assert did["done"], did
        shell.launcher_until(on(name))
        shell.close_launcher()
    did = followed(shell, "network", "repo.gone", quiet=False)
    assert did == {"error": "the launcher has nothing called repo.gone"}, did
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


# What the foot says of a carry step naming a session whose row offers no Carry Home.
NO_CARRY_HOME = (
    "the link named a session with no Carry Home to open: one is listed only while it"
    " runs on another machine in reach, on a quest, and a session runs on this machine"
)
NOT_HERE = "its session isn't here: it has ended, or runs where this launcher can't see it"
NOT_HEARD = (
    "its session isn't heard yet: nothing is heard of the sessions here yet, so it may be"
    " running still"
)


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
        in_for_you(shell)
        shell.launcher_until(lambda shown: "To Look At" in shown["rows"])
        shell.close_launcher()
        did = followed(shell, "look", "linked")
        assert did["done"], did
        assert did["said"].endswith("To Look At \u203a look linked"), did
        shell.launcher_until(
            lambda shown: (
                shown["open"]
                and shown["held"] == ["now", "For You", "To Look At"]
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
                    and shown["held"] == ["now", "For You", "To Look At"]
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
        shell.launcher_until(lambda shown: "To Look At" in shown["rows"])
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


def test_recent_holds_the_sessions_closed_this_boot_after_landed_and_before_start(
    shell: Shell,
) -> None:
    """Recent holds a session closed this boot, never one to reopen; Return reopens it."""
    # When it closed, as its row would say it before any of Recent is made, since a run begun
    # before midnight reads it after, saying its day too (XY9H5C, 1b5eff6c).
    before = closed_side("CLOSED")
    opened(shell)
    shell.launcher_until(lambda shown: "Recent" in shown["rows"])
    rows = shell.showing()["rows"]
    assert rows.index("Landed") < rows.index("Recent") < rows.index("Start a Session"), rows
    shell.down_to("Recent")
    # Nothing after Recent's name, how many at its right, and its sessions in its drawer, a
    # place's (VKCF3Z, dafc2199).
    recent = shell.showing()["selected"]
    assert (recent["count"], recent["side"]) == ("", "1"), recent
    shell.launcher_until(
        lambda shown: (
            (shown["drawer"]["eyebrow"], shown["drawer"]["body"]) == ("place", "Closed Quest")
        )
    )
    shell.step_in()
    # Only the one closed: the last boot's are Sessions to Reopen's, and the closed
    # orchestrators stand at the tree's end.
    shell.launcher_until(lambda shown: shown["rows"] == ["Closed Quest"])
    # By its time alone only on the day it closed: as before the row was made, or as now,
    # should the day turn in between.
    row = shell.showing()["selected"]
    assert row["side"] in {before, closed_side("CLOSED")}, row
    # Its note never says its name again, but where it ran.
    assert row["note"].endswith("\u00b7 tidepool"), row
    assert (row["verb"], row["told"][:1]) == ("reopen", ["\u21b5 reopen"]), row


def drawers_in(shell: Shell, path: str) -> dict[str, Json]:
    """Give each row a place lists by its name, with the drawer it shows, as the shell says."""
    asked = f"qs -p {shell.folder} ipc call -- launcher drawers {shlex.quote(path)}"
    rows = cast("list[Json]", json.loads(shell.as_account(asked)).get("rows", []))
    return {str(row.get("name")): cast("Json", row.get("drawer") or {}) for row in rows}


def test_each_of_agents_places_says_what_it_holds_in_a_drawer(shell: Shell) -> None:
    """Landed, Recent, Start a Session and the rest each have a drawer saying what they hold.

    Every row has a drawer giving a little more than its line (Joel, 2026-11-11 22:00), a
    place's saying what it holds even while it holds nothing, as Windows' does. AI Spend's Start
    the Watch shows only while the watch is down, so spend-served.qml beside this holds its case.
    """
    opened(shell)
    shell.launcher_until(lambda shown: "Start a Session" in shown["rows"])
    places = ("Landed", "Recent", "Start a Session", "Quests", "Queue", "Runs", "AI Spend")
    drawers = drawers_in(shell, "\u203aagents")
    bare = [
        name
        for name in places
        if not (drawers.get(name, {}).get("body") or drawers.get(name, {}).get("facts"))
    ]
    assert bare == [], {name: drawers.get(name) for name in bare}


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
    names = ("Waiting Quest", "Idle Quest")
    try:
        shell.as_account(shell.ipc("collection", "agents"))
        shell.launcher_ready()
        shell.launcher_until(lambda shown: all(name in shown["rows"] for name in names))
        shell.down_to("Waiting Quest")
        assert shell.showing()["selected"]["hue"] == "alert", shell.showing()["selected"]
        laid = json.loads(shell.as_account(shell.ipc("laidOut")))
        # A row's first word is its mark.
        marks = {
            name: row["words"][0]
            for row in laid["rows"]
            for name in names
            if any(word["text"] == name for word in row["words"])
        }
        assert set(marks) == set(names), laid["rows"]
        waiting, idle = marks["Waiting Quest"], marks["Idle Quest"]
        assert waiting["text"] != idle["text"], f"a waiting row wears the agent's mark: {marks}"
        assert waiting["ink"] != idle["ink"], f"a waiting row's mark is a live one's ink: {marks}"
        shoot("launcher-agents-waiting-on-joel")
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
        in_for_you(shell)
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
        in_for_you(shell)
        shell.launcher_until(
            lambda shown: "To Look At" not in shown["rows"], timeout=timedelta(seconds=5)
        )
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
        on_a_looks_open(shell, "To Look At", "Two Replies", "a copy of its file, written here")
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
        # a look in To Look At that offers Post Both.
        shell.launcher_closed()
        once = opened_before()
        on_a_looks_open(shell, "To Look At", "Two Replies", "a copy of its file, written here")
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


def on_a_looks_open(shell: Shell, group: str, title: str, opens: str) -> None:
    """Walk For You to the look `title` under `group` and rest on its Open, among its acts.

    On the way its drawer says `opens` of what its Open opens.
    """
    in_for_you(shell)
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
        in_for_you(shell)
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
    in_for_you(shell)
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
    asked = json.dumps({"steps": ["Now", "For You", "To Read", title, "Open"], "sure": True})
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


def read_at_return(shell: Shell, address: str, title: str, since: str) -> None:
    """Press Return on a To Read row that only shows him its session's terminal: read, and gone.

    No window is gone to, so nothing says it wasn't opened; its session is told once that
    he saw it; and its row leaves To Read at that press, the launcher still up, while its
    session wants him still, as one slow or deaf to the word does for good.
    """
    told = steers(address)
    in_for_you(shell)
    shell.launcher_until(lambda shown: "To Read" in shown["rows"])
    shell.down_to("To Read")
    shell.step_in()
    shell.launcher_until(lambda shown: title in shown["rows"])
    shell.down_to(title)
    shell.send_key("ret")
    shell.launcher_until(lambda shown: title not in shown["rows"])
    shown = shell.showing()
    assert shown["open"], f"the launcher shut on a Return that read a look: {shown}"
    assert "not opened" not in foot(shown), f"a look read in place was said unopened: {shown}"
    shell.launcher_until(lambda _: len(steers(address) - told) > 0)
    answered = [json.loads(one.read_text()) for one in steers(address) - told]
    assert len(answered) == 1, f"one Return that read a look told its session: {answered}"
    assert wanting_since(shell, address) == since, (
        f"{address}'s want was lowered, so its row left by that and not by his press"
    )
    shell.close_launcher()
    in_for_you(shell)
    shell.launcher_until(lambda shown: "To Look At" in shown["rows"])
    if "To Read" in shell.showing()["rows"]:
        shell.down_to("To Read")
        shell.step_in()
    rows = shell.showing()["rows"]
    assert title not in rows, (
        f"a look read at Return is listed again while its session wants him still: {rows}"
    )


def picked_by_a_return_of_its_own(shell: Shell, address: str, title: str) -> None:
    """Step in to an asking look at Return, and answer it only by a Return past that one.

    The step in lands on the look's row, so the same Return doubled does nothing (the
    launcher's landedJustNow, which arming.qml holds Arming.js to); once the landing is no
    longer fresh, Return on the answer rested on is a press of its own, and answers.
    """
    told = steers(address)
    in_for_you(shell)
    shell.launcher_until(lambda shown: "To Look At" in shown["rows"])
    shell.down_to("To Look At")
    shell.step_in()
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
    him its session's terminal asks nothing, so Return is the reading of it
    (read_at_return).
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
        in_for_you(shell)
        shell.launcher_until(lambda shown: "To Look At" in shown["rows"])
        shell.down_to("To Look At")
        shell.step_in()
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
        read_at_return(shell, "ROOMR2", "Read Terminal", since)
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
    """Shut, a session arriving with a landing makes no row of Agents'; opened, it's there.

    Joel's shut launcher made 312 of Agents' rows in 240 s that nobody saw, and each burst is
    what his openings wait behind (2026-11-10).
    """
    shell.launcher_closed()
    # Warming wraps every session's row shut, a new one's too, so it fell inside this count as
    # an arrival's rows (`agent:ARRIVE shut` made from warmNext, 2026-11-13).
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
    shell.as_account(shell.ipc("collection", "agents"))
    shell.launcher_ready()
    shell.launcher_until(lambda shown: "Arriving Quest" in shown["rows"])
    shell.launcher_until(lambda shown: "Landed" in shown["rows"])
    shell.down_to("Landed")
    shell.step_in()
    shell.launcher_until(lambda shown: "Arrived" in shown["rows"])


def test_a_step_into_agents_from_home_makes_its_rows_once(shell: Shell) -> None:
    """A step into Agents by arrow, a session moved since it was last shown, makes its rows once.

    Home makes none of Agents' rows with nothing typed, since Agents says what it holds itself,
    so the step makes them before it's held. Held, Agents found them moved from what it said
    when last wanted, and the launcher made them again before the step's frame: each of Joel's
    steps into Agents by \u2193 and Return waited 16 to 25 ms for its frame, where other steps
    as long waited a median 2 (his journal, 2026-11-19 and 20).
    """
    shell.launcher_closed()
    arrived_shut(shell, lambda: lay("STEPIN", "Stepped Into Quest", {"state": "listening"}))
    shell.as_account(shell.ipc("toggle"))
    shell.launcher_ready()
    shell.down_to("Agents")
    # Return comes once the arrow's frames are drawn, as Joel's hand comes after his arrow.
    assert shell.held_still(), "the launcher never held still after the arrow"
    since = shell.mark()
    shell.step_in()
    shell.launcher_until(lambda shown: "Stepped Into Quest" in shown["rows"])
    # The step's frame and any made after it are drawn before what they said is read.
    assert shell.held_still(), "the launcher never held still after the step"
    said, _ = shell.said_since(since)
    again = [line for line in said if line.startswith("act moved in agents")]
    assert not again, f"the step into Agents made its rows again: {again}"
    # A precondition, not the claim: Agents did say its rows moved as the step was held, so
    # the case stands where Joel's steps did rather than passing on a change never said.
    assert "agents said only what its step read" in said, f"Agents said no change: {said}"
    # Only the step's own change is let by: one Agents says once it's held still shows.
    lay("AFTERSTEP", "After the Step Quest", {"state": "listening"})
    shell.launcher_until(lambda shown: "After the Step Quest" in shown["rows"])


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
    """Wait until the agents daemon tells a watch of its own, told at once, Agents' summary."""
    with socket.socket(socket.AF_UNIX) as rows:
        rows.settimeout(10)
        rows.connect(str(ROWS))
        rows.sendall(b'{"id": 1, "ask": "watch", "kind": "summary"}\n')
        lines = rows.makefile()
        while True:
            told = json.loads(lines.readline())
            records = told.get("records", told.get("changed", []))
            if any(said in record["summary"]["said"] for record in records):
                return


def test_a_shut_launcher_hears_agents_rows_once_a_pace_and_opening_is_told_at_once(
    shell: Shell,
) -> None:
    """Shut, a change to Agents' rows isn't told the shell at once; opened, it's told it at once.

    A spend side ticking or a session turning to listen moved a row about every three seconds,
    each line waking Joel's shut shell for nothing it showed (RO9YDD, 21 lines in 60 s on
    2026-11-11), so the shut launcher paces its watch at ten seconds.
    """
    shell.launcher_closed()
    before = agents_lines(shell)
    SPEND.write_text(json.dumps({"v": 2, "agentsToday": "$216"}))
    daemon_says("$216 today")
    # The span measured, for a line told at once to reach the shell, not a wait for it.
    time.sleep(1)
    heard = agents_lines(shell) - before
    assert heard == 0, f"the shut shell heard {heard} lines of Agents' rows within a second"
    shell.as_account(shell.ipc("toggle"))
    shell.launcher_ready()
    shell.launcher_until(
        lambda shown: any(
            thing["is"] == "collection:agents" and thing["reads"].endswith("$216 today")
            for thing in shown["things"]
        ),
        timedelta(seconds=5),
    )


def test_the_first_letter_typed_at_home_makes_no_rows_after_one_arrived_while_shut(
    shell: Shell,
) -> None:
    """A session arriving while the launcher's shut is wrapped as it opens, so typing makes none.

    Its coming moves every row after it, but only in order, so they keep their wraps; its own rows
    are made the frame after home is drawn, not by the letter. Joel's first letter once made 176 to
    185 rows, 11 to 17 ms of letters that took 56 to 81 (RCTRF8, 2026-11-12), and then the arriving
    one's five. That home makes no row unseen while things change is vm-desktop-launcher-keeps-up's
    to prove, by its own count; opening here warms Agents, which that count leaves out.
    """
    shell.launcher_closed()
    arrived_shut(
        shell, lambda: lay("TIDEPL", "Tidepool Quest", {"state": "listening", "busy": False})
    )
    shell.as_account(shell.ipc("toggle"))
    shell.launcher_ready()
    made_settled(shell)
    opened = made_by_agents(shell)
    shell.type_in("tidepool", selecting="Tidepool Quest")
    made = made_by_agents(shell) - opened
    assert made == 0, f"typing at home made {made} of Agents' rows: {made_lately(shell)}"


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
    in_for_you(shell)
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
                shown["held"] == ["now", "For You"]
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
    # Only that Agents has heard of the void, whatever else earlier cases laid beside it.
    shell.as_account(shell.ipc("collection", "agents"))
    shell.launcher_ready()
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
    shell.launcher_until(
        lambda shown: shown["line"]["keys"] and shown["line"]["hears"] == "to the void"
    )
    # Under what's typed, the window it's said over, by its title, once niri has said it to
    # the shell; the foot names who hears it, in words rather than a stray name (VKCF3Z,
    # 2026-11-13 [00c78048]).
    shell.launcher_until(
        lambda shown: [row["text"] for row in shown["line"]["attached"]] == [said_over]
    )
    about = shell.showing()["line"]["about"]
    assert about == "to the void", about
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
    replied(sent, "\u2192 Delta \u00b7 undo 04:58\nFiled under the cut title's fix.")
    shell.launcher_until(
        lambda shown: (
            shown["line"]["talk"] == "answered"
            and [":take", "take it back"] in shown["line"]["footKeys"]
        )
    )
    assert shell.showing()["line"]["standing"].startswith("\u2192 Delta\n"), shell.showing()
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


def test_return_on_the_void_in_agents_opens_super_s_line_over_the_window_left(
    shell: Shell, said_over: str
) -> None:
    """Return on The Void in Agents opens Super+S's line, over the window the launcher left.

    The void is said to in one place, the line (QCXZEB, 2026-11-13 [ae5dfdb6], d): Talk to
    It, The Void's Return, puts the launcher away and brings the line up, its talk kept and
    the window under it attached, rather than asking in the launcher's own field.
    """
    shell.as_account(shell.ipc("collection", "agents"))
    shell.launcher_ready()
    shell.launcher_until(lambda shown: "The Void" in shown["rows"])
    shell.down_to("The Void")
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
        {"line": f"{before} 09:05", "msg": "y1", "who": "Delta", "event": "routed"},
        {"line": f"{before} 09:05", "msg": "y2", "who": "Delta", "event": "answered",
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
    assert (talks[1]["answers"], talks[1]["by"]) == (["Fixed, and merged."], "Delta"), talks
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
        clock = at.strftime("%H:%M")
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
            {"line": key, "msg": f"a{back}", "who": "Delta", "event": "answered",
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
    clock = at.strftime("%H:%M")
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

    talk_laid(at, asked)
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


def talk_laid(at: datetime, said: str) -> Path:
    """Lay what the void kept of a talk said at `at`, as its inbox's replies hold it."""
    replies = STEER / "VOID" / "replies"
    replies.mkdir(parents=True, exist_ok=True)
    (STATE / "void").mkdir(parents=True, exist_ok=True)
    clock = at.strftime("%H:%M")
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
    # Minutes before the cases either side of it, so its thread holds its own events alone.
    at = datetime.now().astimezone() - timedelta(minutes=7)
    clock = at.strftime("%H:%M")
    key = f"{at.strftime('%Y-%m-%d')} {clock}"
    asked = "is tern's fix begun?"
    talk_laid(at, asked)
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
    """The Void's drawer names its own acts on their line, and none of what Joel said to it.

    A row that steps into rows has its drawer name what's inside it, and inside the Void are
    its acts and then every line he said to it, so its line of acts ran on into twenty of
    them with no gap, reading as the drawer's own words (WCJQSG's ruling [d769b455]). What
    he said is inside, a step in, and the line names its acts alone.
    """
    said = "is the drawer's gap there?"
    # At a minute no other case lays a line at, so no other's answers stand under it.
    laid = talk_laid(datetime.now().astimezone() - timedelta(minutes=5), said)

    def on_the_void() -> None:
        shell.as_account(shell.ipc("collection", "agents"))
        shell.launcher_ready()
        shell.launcher_until(lambda shown: "The Void" in shown["rows"])
        shell.down_to("The Void")

    try:
        # Something he said is inside first, his line here or an earlier case's, or a
        # drawer read before the daemon served any would name none whatever the drawer did.
        on_the_void()
        shell.step_in("ctrl-bracketright")
        inside = {"Talk", "Go To", "Map", "Pause", "Close"}
        shell.launcher_until(lambda shown: set(shown["rows"]) > inside)
        shell.close_launcher()
        on_the_void()
        shell.launcher_until(lambda shown: shown["drawer"]["shown"] and shown["drawer"]["acts"])
        acts = shell.showing()["drawer"]["acts"]
        assert acts == ["\u21b5 Talk", "Go To", "Pause", "Close"], (
            f"the Void's drawer names more than its acts, or other than them: {acts}"
        )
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
    key = f"{at.strftime('%Y-%m-%d')} {at.strftime('%H:%M')}"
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
        laid.extend([talk_laid(at, asked), talk_laid(under, still)])
        answers_written(key, at.strftime("%H:%M"), [routed, begun])
        answers_written(
            f"{under.strftime('%Y-%m-%d')} {under.strftime('%H:%M')}",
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
    clock = at.strftime("%H:%M")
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
        laid.append(talk_laid(at, asked))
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

        It stays, as the void keeps it, and as the lines of the case of two lines do.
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
    # Minutes before the case before it, so the two threads keep keys apart.
    at = datetime.now().astimezone() - timedelta(minutes=3)
    clock = at.strftime("%H:%M")
    key = f"{at.strftime('%Y-%m-%d')} {clock}"
    asked = "is the reply fix in?"
    words = "and after the switch?"

    def lay(since: datetime, said: str) -> None:
        """Lay what the void kept of a talk, as its inbox's replies hold it."""
        lines = [
            {"stage": "delivered", "at": since.isoformat(), "session": "s-void",
             "from": "joel", "text": said},
            {"stage": "replied", "at": since.isoformat(),
             "text": f"Your orchestrator has it \u00b7 undo {since.strftime('%H:%M')}"},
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
    assert shell.showing()["line"]["about"] == "to the void", shell.showing()["line"]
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
    assert shell.showing()["line"]["about"] == "to the void", shell.showing()["line"]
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
    shell.launcher_until(
        lambda shown: shown["line"]["keys"] and shown["line"]["about"] == "to the void"
    )
    try:
        asks = f"start a cell to {task}"
        shell.send_chars(asks)
        shell.launcher_until(
            lambda shown: (
                shown["line"]["typed"] == asks and shown["line"]["about"] == ASKS_VOID_ALONE
            )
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
            lambda shown: shown["line"]["typed"] == "" and shown["line"]["about"] == "to the void"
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
            lambda shown: shown["line"]["typed"] == "" and shown["line"]["about"] == "to the void"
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
    in_agents(shell)
    shell.launcher_until(lambda shown: "Carried" in shown["rows"])
    shell.down_to("Carried")
    # The group counts ordered and carrying as one, on their way.
    assert shell.showing()["selected"]["side"] == "1 on its way \u00b7 1 arrived", shell.showing()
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
    """A carry under way is in Agents' Carried by its quest's title, and never in For You.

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
        in_agents(shell)
        shell.launcher_until(lambda shown: "Carried" in shown["rows"])
        shell.down_to("Carried")
        shell.launcher_until(lambda shown: shown["selected"]["side"] == "2 on their way")
        shell.step_in()
        # Afloat Quest's session runs nowhere yet, so only its quest names its carry.
        shell.launcher_until(lambda shown: shown["rows"][:2] == ["Paused Quest", "Afloat Quest"])
        shell.close_launcher()
        in_for_you(shell)
        rows = for_you_made(shell)
        # To Read holds the looks that ask nothing too, so only a carry's name in it fails.
        if "To Read" in rows:
            shell.down_to("To Read")
            shell.step_in()
            rows = for_you_made(shell)
        carries = {"Afloat Quest", "A Session on Its Way"} & set(rows)
        assert not carries, f"a carry stood in For You: {rows}"
    finally:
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


def test_a_parked_sessions_return_lands_on_wake_and_a_second_asks_the_wake(shell: Shell) -> None:
    """A parked session's Return lands on Wake, its drawer marking it; a second asks the wake.

    Joel answers a session in any state with one Return (his ask of 19 November). A parked
    session stands apart from the fixture's, so it's laid here and taken away after, leaving
    every other case's rows as they were. It's parked as pi parks one, its process gone and
    its mark laid, so the node holds it parked and the launcher waits for it to wake. Only its
    holder wakes it, and no holder keeps this one, so the node refuses the wake. It's fenced,
    and the shell brings no fenced session back by itself, so the launcher says why on its
    foot at once, its row reading parked again rather than woken.
    """
    PARKS.mkdir(parents=True, exist_ok=True)
    (PARKS / "s-parked.json").write_text("{}")
    lay("PARKED", "Parked Quest", {"state": "parked", "fence": "fence"}, closed=True)
    try:
        # It's listed beside the fixture's rows, so Agents is opened on it here, not by opened.
        shell.as_account(shell.ipc("collection", "agents"))
        shell.launcher_ready()
        shell.launcher_until(lambda shown: "Parked Quest" in shown["rows"])
        shell.type_in("parked quest", selecting="Parked Quest")
        row = cast("Json", shell.showing()["selected"])
        assert row["verb"] == "wake", row
        assert row["told"][:1] == ["\u21b5 wake"], row
        asleep = row["side"]
        shell.launcher_until(rested_on("Parked Quest"))
        acts = shell.showing()["drawer"]["acts"]
        marked = [one for one in acts if one.startswith("\u21b5 ")]
        assert marked == ["\u21b5 Wake"], acts
        first = shell.mark()
        shell.send_key("ret")
        shell.launcher_until(
            lambda shown: (
                shown["mode"] == "normal"
                and (shown["selected"] or {}).get("told", [])[:1] == ["\u21b5 wake"]
                and not shown["landedFresh"]
            )
        )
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
                and (shown["selected"] or {}).get("side") == asleep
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
        shell.as_account(shell.ipc("collection", "agents"))
        shell.launcher_ready()
        shell.launcher_until(lambda shown: "Unsaid Quest" in shown["rows"])
        shell.type_in("unsaid quest", selecting="Unsaid Quest")
        row = cast("Json", shell.showing()["selected"])
        assert row["verb"] == "wake", row
        asleep = row["side"]
        shell.launcher_until(rested_on("Unsaid Quest"))
        first = shell.mark()
        shell.send_key("ret")
        shell.launcher_until(
            lambda shown: (
                shown["mode"] == "normal"
                and (shown["selected"] or {}).get("told", [])[:1] == ["\u21b5 wake"]
                and not shown["landedFresh"]
            )
        )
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
                and (shown["selected"] or {}).get("side") == asleep
            )
        )
    finally:
        (PRESENCE / "unsaid.json").unlink(missing_ok=True)
        (PARKS / "s-unsaid.json").unlink(missing_ok=True)
        shell.close_launcher()
        left_the_node("s-unsaid")


def left_the_node(session: str) -> None:
    """Wait until the node no longer holds a session laid for one case, as the next begins."""
    deadline = time.monotonic() + 10
    while f"session:{session}" in held_by_node():
        assert time.monotonic() < deadline, f"the node still holds {session}"
        time.sleep(0.1)


def test_a_drawer_reads_an_answer_only_once_it_leads_with_it(shell: Shell) -> None:
    """A drawer kept on a session asking at length reads no answer until it leads with one.

    One asking at length folds its talk under what it asks, and a stay on its row told the
    answer read all the same, two seconds into his reading the ask, the answer never drawn.
    The drawer names the answer its glance leads with, and the shell counts a stay only on
    what is named: none under the fold, and one from when the ask is answered and the drawer
    comes to lead with the answer, the cursor never having left the row (a council,
    2026-12-11). Here and not in a unit case, since the stay is the shell's own.
    """
    asked, answer = "is the ebb past the bar?", "Not yet, another hour."
    replies = STEER / "FOLDS" / "replies"
    replies.mkdir(parents=True, exist_ok=True)
    talk = replies / "talk-1794414593810.jsonl"
    lines = [
        {"stage": "delivered", "at": "2026-11-11T21:00:00.000Z", "session": "s-folds",
         "from": "joel", "text": asked},
        {"stage": "replied", "at": "2026-11-11T21:01:00.000Z", "text": answer},
    ]  # fmt: skip
    talk.write_text("".join(json.dumps(line) + "\n" for line in lines))
    line = {"kind": "question", "since": datetime.now(UTC).isoformat(), "said": "Which way?"}
    at_length = {**line, "asked": LONG_ASK}
    lay("FOLDS", "Folding Quest", {"state": "listening", "busy": False, "wants": at_length})

    def drawn(shown: Json) -> tuple[bool, list[str], object]:
        drawer = cast("Json", shown["drawer"] or {})
        on_it = (shown["selected"] or {}).get("name") == "Folding Quest"
        return on_it, cast("list[str]", drawer.get("facts", []))[:2], drawer.get("body")

    try:
        shell.close_launcher()
        shell.as_account(shell.ipc("toggle"))
        shell.launcher_ready()
        # The daemon holds the answer, unread, before any stay is weighed.
        shell.launcher_until(lambda _: "answer" in agents_at_home(shell))
        shell.close_launcher()
        shell.as_account(shell.ipc("collection", "agents"))
        shell.launcher_ready()
        shell.launcher_until(lambda shown: "Folding Quest" in shown["rows"])
        shell.type_in("folds", selecting="Folding Quest")
        shell.launcher_until(
            lambda shown: drawn(shown) == (True, ["Needs You For"], LONG_ASK_DRAWN)
        )
        # Past a stay on a drawer that folds the answer: the shell would have said it read
        # by now if it counted a stay there. A slow builder only stretches the stay, which
        # proves less and never fails a shell that is right.
        time.sleep(PAST_A_STAY)
        assert '"stage":"read"' not in talk.read_text(), (
            f"a stay on a drawer that folds its answer told it read: {talk.read_text()}"
        )
        # The ask answered, its drawer leads with the talk, under a cursor that stayed.
        lay("FOLDS", "Folding Quest", {"state": "listening", "busy": False, "wants": line})
        leads = (True, ["You Asked", "Its Answer"])
        shell.launcher_until(lambda shown: drawn(shown)[:2] == leads)
        deadline = time.monotonic() + 10
        while '"stage":"read"' not in talk.read_text():
            assert time.monotonic() < deadline, (
                f"a drawer come to lead with its answer wasn't read: {talk.read_text()}"
            )
            time.sleep(0.1)
    finally:
        talk.unlink()
        (PRESENCE / "folds.json").unlink(missing_ok=True)
        shell.close_launcher()
        left_the_node("s-folds")


def test_an_asking_sessions_return_goes_to_it_with_its_question_in_sight(
    shell: Shell, shoot: Callable[[str], None]
) -> None:
    """A session asking Joel a question is gone to, where it asks, on one Return.

    Its Return is Go To, marked so in its drawer, and what it asked is its row's note, in sight
    before he presses it, so he knows what he's going to answer. This one runs in no window the
    sandbox can reach, so Go To says so on the next opening, which shows Return did go to it;
    raising a window is the desktop VM tests'. What it says is drawn inside the room the
    foot has for it: by a long name it ran over the facts at its left and past the card's
    edge, unreadable (WCJQSG's ruling [d769b455]).
    """
    wants = {"kind": "question", "since": datetime.now(UTC).isoformat(), "said": "Which way?"}
    lay("ASKING", "Asking Quest", {"state": "listening", "busy": False, "wants": wants})
    try:
        shell.as_account(shell.ipc("collection", "agents"))
        shell.launcher_ready()
        shell.launcher_until(lambda shown: "Asking Quest" in shown["rows"])
        shell.type_in("asking quest", selecting="Asking Quest")
        row = cast("Json", shell.showing()["selected"])
        assert row["verb"] == "go to", row
        assert row["told"][:1] == ["\u21b5 go to"], row
        assert row["note"] == "Which way?", f"the question is out of sight: {row}"
        shell.launcher_until(rested_on("Asking Quest"))
        shown = shell.showing()
        marked = [one for one in shown["drawer"]["acts"] if one.startswith("\u21b5 ")]
        assert marked == ["\u21b5 Go To"], shown["drawer"]
        assert shown["selected"]["note"] == "Which way?", shown["selected"]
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
        shell.as_account(shell.ipc("collection", "agents"))
        shell.launcher_ready()
        shell.launcher_until(lambda shown: LONG_NAME in shown["rows"])
        # By its address, so whatever else the run left in Agents, the row is this session's.
        shell.type_in("atlength", selecting=LONG_NAME)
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

    A landing is read once its drawer leaves it, and the drawer goes in as a row is stepped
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
    }
    lay("TRYSTP", "Trying Quest", {"state": "listening", "busy": False, "landings": [landing]})
    try:
        in_for_you(shell)
        shell.launcher_until(lambda shown: "To Try" in shown["rows"])
        shell.down_to("To Try")
        shell.step_in()
        shell.launcher_until(
            lambda shown: (
                shown["rows"] == [trying]
                and (shown["drawer"] or {}).get("out") is True
                and shown["drawer"]["title"] == trying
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
        # Its Open walks to it where it lives and reads it, so it's left To Try.
        shell.send_key("ret")
        shell.launcher_until(lambda shown: shown["held"] == ["agents", "Landed", trying])
        shell.close_launcher()
        in_for_you(shell)
        shell.launcher_until(lambda shown: "To Try" not in shown["rows"])
    finally:
        (PRESENCE / "trystp.json").unlink(missing_ok=True)
        shell.close_launcher()
        left_the_node("s-trystp")


def gone_from(shown: Json, thing: str) -> bool:
    """Say whether the launcher shows this thing as gone: where it left, dimmed."""
    return any(one["is"] == thing and one["gone"] for one in shown["things"])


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
        in_for_you(shell)
        shell.launcher_until(lambda shown: "Agents" in shown["rows"])
        shell.normal()
        shell.down_to("Agents")
        shell.step_in()
        shell.launcher_until(lambda shown: shown["held"] == ["now", "For You", "Agents"])
        shell.down_to("Leaving Quest")
        shell.launcher_until(foot_tells("d put off"))
        shell.send_chars("dd")
        shell.launcher_until(
            lambda shown: shown["held"] == ["now", "For You"] and gone_from(shown, fold)
        )
        shell.close_launcher()
        # The same ask laid again, its quest only named anew, stays out: Agents lists the
        # new name, so the shell has heard it, and For You holds no Agents.
        lay("LEAVES", "Leaving Still Quest", {"state": "listening", "busy": False, "wants": wants})
        shell.as_account(shell.ipc("collection", "agents"))
        shell.launcher_ready()
        shell.launcher_until(lambda shown: "Leaving Still Quest" in shown["rows"])
        # A put-off has no undo, so one put off by a slip is still found: typing finds its
        # session in Agents, whose row still says what it asks, its Return going to it as
        # an asking session's does, though it shouts for him no longer.
        shell.type_in("leaving still", selecting="Leaving Still Quest")
        slipped = cast("Json", shell.showing()["selected"])
        assert (slipped["note"], slipped["verb"]) == ("May I ship it?", "go to"), slipped
        shell.close_launcher()
        in_for_you(shell)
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
    into_for_you(shell)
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


def into_for_you(shell: Shell) -> None:
    """Step into For You from its row in Now, as to_do_now leaves it selected."""
    shell.step_in()
    shell.launcher_until(lambda shown: shown["held"] == ["now", "For You"])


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
        in_for_you(shell)
        shell.launcher_until(lambda shown: "Agents" in shown["rows"])
        shell.normal()
        shell.down_to("Agents")
        shell.launcher_until(on_agents("2"))
        shell.close_launcher()
        both = to_do_now(shell)
        into_for_you(shell)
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
        in_for_you(shell)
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


def agents_stand(shell: Shell, went: set[str], began: str) -> int:
    """Wait until Agents lists `began` among its sessions, none of `went` there; say where."""

    def among_sessions(shown: Json) -> int:
        listed = [one["is"] for one in shown["things"]]
        others = [at for at, one in enumerate(listed) if not one.startswith("agent:")]
        at = listed.index(began) if began in listed else len(listed)
        return at if at < min(others, default=len(listed)) else -1

    def as_it_stands(shown: Json) -> bool:
        return among_sessions(shown) >= 0 and not any(one["is"] in went for one in shown["things"])

    shell.launcher_until(as_it_stands)
    return among_sessions(shell.showing())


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


def test_agents_opened_lists_sessions_as_they_stand_not_as_they_were_shut(shell: Shell) -> None:
    """Agents opened just after sessions ended and one began lists them as they stand.

    Shut, the shell hears Agents' rows only once a pace, so an opening draws what it held and
    catches up once its frame is drawn. Held still as a change under his eyes is, the ended
    stood dimmed among the sessions and the one begun came last, below Start New Work, until
    his next key (the launcher's lead, 2026-12-07). The catching up is the place still being
    made: it lists the one begun among the sessions with the ended gone. The catching up
    comes in more than one change (the daemon tells what the watch held back, then what it
    makes as it hears the launcher open), so one more ending inside the bound, no key
    pressed, goes too: taken once, the first change spent it and a session ended in the
    last second stood dimmed. A session ending past that half second, with Agents open
    and no key pressed, still dims where it stood.
    """
    went = ("WENTONE", "WENTTWO", "WENTMORE")
    last = "WENTLAST"
    every = (*went, last, "CAMENEW")
    since = datetime.now(UTC).isoformat()
    asks = {"kind": "question", "since": since, "said": "Which now?"}
    # The harness switched the making off as the shell started; asked by nobody, the shell
    # went by half a second, as it ships.
    assert shell.making_shipped == "was 500", f"the shell started {shell.making_shipped}"
    # A builder under load answers later than any bound that suits a desk, and no case here
    # judges a time, so the bound, off for every other case, is set far out; Steady's own
    # cases hold it.
    shell.as_account(shell.ipc("makingWithin", "600000"))
    for address in (*went, last):
        lay(address, f"{address.title()} Quest", {"state": "listening", "busy": False})
    try:
        shell.as_account(shell.ipc("collection", "agents"))
        shell.launcher_ready()
        theirs = {f"agent:{address}" for address in went}
        shell.launcher_until(
            lambda shown: theirs <= {one["is"] for one in shown["things"] if not one["gone"]}
        )
        shell.close_launcher()
        # Shut, and inside one pace: three end and one begins.
        for address in went:
            (PRESENCE / f"{address.lower()}.json").unlink()
        for address in went:
            left_the_node(f"s-{address.lower()}")
        lay("CAMENEW", "Came New Quest", {"state": "listening", "busy": False, "wants": asks})
        node_holds("session:s-camenew")
        shell.as_account(shell.ipc("collection", "agents"))
        shell.launcher_ready()
        agents_stand(shell, theirs, "agent:CAMENEW")
        # One more ends, a later change inside the bound and no key pressed: it goes too.
        (PRESENCE / f"{last.lower()}.json").unlink()
        left_the_node(f"s-{last.lower()}")
        at = agents_stand(shell, {*theirs, f"agent:{last}"}, "agent:CAMENEW")
        # It ends now, open, no key pressed and past the bound, which this builder's far one
        # stands in for by coming down to a millisecond: a change under his eyes, dimmed
        # where it stood. Not off, which holds still whatever the launcher goes by: at a
        # millisecond it holds still only where the launcher bounds by the time since this
        # opening's frame. An opening that awaits no frame is the table's (steady.qml).
        shell.as_account(shell.ipc("makingWithin", "1"))
        (PRESENCE / "camenew.json").unlink()
        shell.launcher_until(
            lambda shown: (
                shown["things"][at]["is"] == "agent:CAMENEW" and shown["things"][at]["gone"]
            )
        )
    finally:
        catching_up_ends(shell, every)


def test_agents_opened_keeps_a_cursor_nobody_moved_on_its_first_row(shell: Shell) -> None:
    """Agents catching up with its opening leaves a cursor no key has moved on the first row.

    An opening rests the cursor on the first row of what the shell held. Said afresh as the
    place catches up, the rows took their own order and the cursor followed the row it stood
    on, so where a session had begun asking while Agents was shut, or the one shown first had
    stopped, the cursor and the view went down the list with the row that had been first: to
    row 150 of 309 in three of the net's nine runs of the desktop's held arrow (2026-12-08),
    and on his desk Agents opened and a blink later stood mid-list on a session he never
    chose. Nobody chose the first row either, so the cursor stays on it, whichever session
    stands there now.
    """
    every = ("CAMEFIRST",)
    since = datetime.now(UTC).isoformat()
    asks = {"kind": "question", "since": since, "said": "Which now?"}
    # Far out, as the case above sets it and for its reason: no case here judges a time.
    shell.as_account(shell.ipc("makingWithin", "600000"))
    try:
        # Shut, and inside one pace: a session begins that asks, so it stands above every other.
        lay("CAMEFIRST", "Came First Quest", {"state": "listening", "busy": False, "wants": asks})
        node_holds("session:s-camefirst")
        shell.as_account(shell.ipc("collection", "agents"))
        shell.launcher_ready()
        shell.launcher_until(lambda shown: shown["things"][0]["is"] == "agent:CAMEFIRST")
        shown = shell.showing()
        on = (shown["selected"] or {}).get("is")
        assert shown["current"] == 0, (
            f"the cursor no key moved went to row {shown['current']}, {on},"
            f" of {[one['is'] for one in shown['things']]}"
        )
    finally:
        catching_up_ends(shell, every)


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
    and the journal says the turn by the talk, with the session's own why. That it says it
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
    untaken = "not delivered \u00b7 its session took nothing of it"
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
        shell.as_account(shell.ipc("collection", "agents"))
        shell.launcher_ready()
        shell.launcher_until(lambda shown: "Choosing Quest" in shown["rows"])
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
        shell.send_key("ret")
        told = answered_once(shell, inbox, steered)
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


# The sessions that come while the launcher's shut, more than a frame wraps, each named for a
# tree so a word typed finds one alone.
GROVES = (
    "Alder",
    "Birch",
    "Cedar",
    "Dogwood",
    "Elm",
    "Fir",
    "Ginkgo",
    "Hazel",
    "Ironwood",
    "Juniper",
)


# How many openings may wrap what the one before left before one owes nothing.
OPENINGS_TRIED = 4


def ended_at_home(ended: list[str]) -> Callable[[str], bool]:
    """Give what keeps a run's last report where it ended with home standing, passing a left one.

    A run still turning as its launcher shut ends a turn later and says it was left, which
    may be after the next opening's mark. That one is an earlier opening's: an opening that
    stays at home ends its own otherwise, or takes up the one still turning.
    """

    def kept(rest: str) -> bool:
        if rest.endswith(" and left"):
            return False
        ended.append(rest)
        return True

    return kept


def test_an_opening_at_home_says_its_wrapping_ended_though_it_owed_no_row(shell: Shell) -> None:
    """An opening at home tells a case its run of wrapping ended, whatever it wrapped.

    A case that holds an arrow at home counts the rows made for nobody only once the opening's
    own share of Agents' rows is over (vm-desktop-launcher-keeps-up), and waits for that on
    this report rather than on a time. So it comes for every opening at home: opened again
    with nothing moved since, one owes no row and still says its run ended, as none of none.
    An opening before it may wrap what the one before left, so a few are tried.
    """
    ended: list[str] = []
    shell.launcher_closed()
    launcher_on_niri.warmed(shell)
    for _ in range(OPENINGS_TRIED):
        since = shell.mark()
        shell.as_account(shell.ipc("toggle"))
        try:
            shell.launcher_ready()
            shell.reported("agents wrapped ahead: ", ended_at_home(ended), since)
        finally:
            shell.close_launcher()
        if ended[-1].startswith("none of 0 "):
            break
    assert ended[-1].startswith("none of 0 "), f"every opening owed rows: {ended}"


def test_the_first_opening_at_home_after_a_start_owes_none_of_agents_rows(shell: Shell) -> None:
    """The first opening at home after the shell starts finds the top level's rows made.

    The top level's rows are read only at home, so nothing made them until an opening there,
    which makes eight a frame: after each switch the first opening made every one, all 141 of
    the keys lab's over its first 18 frames, in the longest stall of each first opening still
    slow once the foot's verbs were weighed ahead (9 of 70, 2026-12-09). The shell makes them
    as it starts, the launcher shut, and says how many once none is left, so this waits on
    that report and on no time, and the opening after it owes none.
    """
    ended: list[str] = []
    shell.launcher_closed()
    since = shell.mark()
    shell.restart()
    launcher_on_niri.warmed(shell)
    shell.reported("top rows made as the shell started: ", lambda rest: int(rest) > 0, since)
    since = shell.mark()
    shell.as_account(shell.ipc("toggle"))
    try:
        shell.launcher_ready()
        shell.reported("agents wrapped ahead: ", ended_at_home(ended), since)
    finally:
        shell.close_launcher()
    assert ended[-1].startswith("none of 0 "), f"the first opening owed Agents' rows: {ended}"


def test_agents_top_rows_are_made_ahead_only_once_the_nodes_sessions_are_heard(
    shell: Shell,
) -> None:
    """The top level's rows are made ahead only once the shell has heard the node's sessions.

    A session's row takes what its Return does from its session as the row is made, so one
    made before the shell heard the node's sessions kept the daemon's own Go To, which does
    nothing, until the daemon told the row again (the round on #9114). The node is held
    stopped as the shell starts, the agents daemon serving what it held, so the shell warms
    with no session heard; the rows are said made only once the node goes on, after the mark,
    which this waits on and on no time.
    """
    shell.launcher_closed()
    with launcher_on_niri.stopped(NODE_RAN[-1]):
        shell.restart()
        launcher_on_niri.warmed(shell)
        since = shell.mark()
    shell.reported("top rows made as the shell started: ", lambda rest: int(rest) > 0, since)


def stepped_into_its_acts(shell: Shell, name: str) -> None:
    """Open Agents and step into the acts of the row named, as the right arrow does.

    The row is reached by arrows: typed for, a session is found among the tree's rows, which
    were never the daemon's; and Return on a row at the top talks to it.
    """
    shell.as_account(shell.ipc("collection", "agents"))
    shell.launcher_ready()
    shell.launcher_until(lambda shown: name in shown["rows"])
    shell.down_to(name)
    shell.step_in("ctrl-bracketright")
    shell.launcher_until(lambda shown: "Go To" in shown["rows"])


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
    asked = json.dumps({"steps": ["Agents", name, "Go To"], "sure": True})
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
    asked = json.dumps({"steps": ["Agents", name, "Go To"], "sure": True})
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


def test_a_top_row_an_opening_made_before_the_sessions_were_heard_goes_to_its_session(
    shell: Shell,
) -> None:
    """Go To on a session's row an opening made before its session was heard goes to it.

    The row took the daemon's own Go To as it was made, which does nothing, and nothing made
    it again once the sessions were heard (the round on #9124); made again as they were, a
    row he had stepped into by then still held the dead one (the round on #9133). The node
    is held stopped as the shell starts and Agents is opened and stepped into the row, so
    its acts are made with no session heard. Pressed then, its Go To has nowhere to go and
    says so on Agents, as a session not heard yet and never as one that has ended, which
    nothing has said (the round on #9154). Stepped into again and left there, once the node
    goes on the
    sessions are said heard, which this waits on and on no time, and the same Go To, made
    before, goes to the session: it runs in no window the sandbox can reach, so Go To says
    so on the next opening, which shows the key did go to it.
    """
    wants = {"kind": "question", "since": datetime.now(UTC).isoformat(), "said": "Early?"}
    lay("EARLYQ", "Early Quest", {"state": "listening", "busy": False, "wants": wants})
    try:
        shell.as_account(shell.ipc("collection", "agents"))
        shell.launcher_ready()
        shell.launcher_until(lambda shown: "Early Quest" in shown["rows"])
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
                shell.close_launcher()
            stepped_into_its_acts(shell, "Early Quest")
            since = shell.mark()
        shell.reported(
            "top rows let go as the sessions were heard: ", lambda rest: int(rest) > 0, since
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


def wrap_quiet_for(shell: Shell, ms: int) -> str:
    """Set how long after a key a run at home gives way, 0 for the shell's own, and say it."""
    call = f"qs -p {shell.folder} ipc call agents wrapQuietFor {ms}"
    return shell.as_account(call).strip()


# A quiet no case outlasts, in milliseconds: an hour.
QUIET_HELD = 3_600_000
# The shell's own quiet, in milliseconds (WrapAhead.js's QUIET), which it begins with.
QUIET_OWN = 250
# How the shell says each, with the keys it counts: its own any key, one held open those since.
SAID_HELD = f"{QUIET_HELD} ms of keys since"
SAID_OWN = f"{QUIET_OWN} ms of any key"


def wrapped_of(ended: str) -> tuple[int, int]:
    """Give how many rows a run's last report says it wrapped, and of how many owed."""
    said = ended.split()
    shares = sum(int(share.split("@")[0]) for share in said if "@" in share)
    return shares, int(said[said.index("of") + 1])


def test_an_openings_wrapping_at_home_gives_way_to_an_arrow_the_launcher_timed(
    shell: Shell,
) -> None:
    """A run of wrapping at home makes no row after an arrow just heard, and all it owed after.

    An arrow held as home opens shared its frames with the opening's wrapping, eight rows a
    turn (vm-desktop-launcher-keeps-up, 2026-12-05). Whether a key was just heard is read in
    the view, from the launcher's own clock, where the offscreen check has a stand-in. So the
    quiet is held open here, no time judged, and held open it counts only keys heard since.
    A session comes while the launcher is shut, and the opening after, no key heard since the
    quiet was held, wraps its rows and gives no turn away: the keys before count for nothing.
    One arrow is pressed there, and the launcher is shut by no key. Another session comes, and
    the opening after gives its first turn away and says so, on that arrow alone, makes no row
    of Agents' while the quiet holds, and only with it set back wraps what it owed and ends,
    saying it gave turns to keys.
    """
    ended: list[str] = []
    listening: Json = {"state": "listening", "busy": False}
    shell.launcher_closed()
    launcher_on_niri.warmed(shell)
    try:
        arrived_shut(shell, partial(lay, "BROOK", "Brook Quest", listening))
        held = wrap_quiet_for(shell, QUIET_HELD)
        assert held == f"quiet for {SAID_HELD}, from {SAID_OWN}", (
            f"the shell didn't begin with its own quiet, or didn't hold it open: {held}"
        )
        since = shell.mark()
        shell.as_account(shell.ipc("toggle"))
        try:
            shell.launcher_ready()
            shell.reported("agents wrapped ahead: ", ended_at_home(ended), since)
            rows = shell.showing()["rows"]
            assert len(rows) > 1, f"home has no row to arrow down to: {rows}"
            shell.down_to(rows[1])
        finally:
            shell.as_account(shell.ipc("toggle"))
            shell.launcher_closed()
        arrived_shut(shell, partial(lay, "CREEK", "Creek Quest", listening))
        made, since = made_by_agents(shell), shell.mark()
        shell.as_account(shell.ipc("toggle"))
        try:
            shell.launcher_ready()
            shell.reported("agents wrapping gave a turn to a key", lambda rest: rest == "", since)
            made_settled(shell)
            under = made_by_agents(shell) - made
            assert under == 0, f"{under} of Agents' rows were made under it: {made_lately(shell)}"
            # Marked again, so the run's end is one that came once the quiet was set back.
            since = shell.mark()
            back = wrap_quiet_for(shell, 0)
            assert back == f"quiet for {SAID_OWN}, from {SAID_HELD}", (
                f"the quiet wasn't set back to the shell's own: {back}"
            )
            shell.reported("agents wrapped ahead: ", ended_at_home(ended), since)
        finally:
            shell.close_launcher()
    finally:
        wrap_quiet_for(shell, 0)
        for name in ("brook", "creek"):
            (PRESENCE / f"{name}.json").unlink(missing_ok=True)
            left_the_node(f"s-{name}")
    assert " given to keys" not in ended[0], f"a key from before the hold counted: {ended}"
    assert wrapped_of(ended[0])[0] > 0, f"the opening with no key since wrapped no row: {ended}"
    assert " given to keys" in ended[1], f"the run gave no turn to the arrow: {ended}"
    wrapped, owed = wrapped_of(ended[1])
    assert wrapped >= owed > 0, f"the run left rows owed once the quiet was set back: {ended}"


def test_sessions_come_while_shut_are_wrapped_a_few_a_frame_once_home_is_drawn(
    shell: Shell,
) -> None:
    """Ten sessions arriving while the launcher's shut are wrapped eight rows a frame as it opens.

    Wrapped all in the one frame after home was drawn, the rows that moved while it was shut held
    20 to 86 ms of eight of Joel's openings (his journal, 2026-12-03 and 04). The shell says each
    frame's count and the frame it ran in once the last is wrapped, as `8@101 8@102 4@103 of 20
    at most 8 drawn`, so this holds counts and no time: every share but the last what a frame
    takes, each in a frame of its own after the one before, or on the fallback's timer where no
    frame came, which shows only its count; and the word typed after them makes no row. Its last
    word is how the launcher stood as its opening asked: home is kept here and fills once its
    frame is drawn, so the run is asked as one drawn already, with the fallback beside its first
    turn, the frame after a fill being one niri may not send. Last in the file, and its sessions
    taken away again, so no other case counts them.
    """
    frames: list[str] = []

    def came(nth: int) -> None:
        lay(f"GROVE{nth}", f"{GROVES[nth]} Grove Quest", {"state": "listening", "busy": False})

    def wrapped(said: str) -> bool:
        frames.extend(said.split())
        return True

    shell.launcher_closed()
    launcher_on_niri.warmed(shell)
    try:
        for nth in range(len(GROVES)):
            arrived_shut(shell, partial(came, nth))
        since = shell.mark()
        shell.as_account(shell.ipc("toggle"))
        shell.launcher_ready()
        shell.reported("agents wrapped ahead: ", wrapped, since)
        assert "left" not in frames, f"the frames stopped at home with rows owed: {frames}"
        shares = [share.split("@") for share in frames if "@" in share]
        counts, most = [int(count) for count, _ in shares], int(frames[frames.index("most") + 1])
        assert sum(counts) >= len(GROVES), f"the frames wrapped fewer rows than came: {frames}"
        assert len(counts) > 1, f"every row was wrapped in one frame: {frames}"
        assert all(count == most for count in counts[:-1]), (
            f"a share before the last wrapped other than {most} rows: {frames}"
        )
        assert 0 < counts[-1] <= most, f"the last share wrapped too many: {frames}"
        # A share run by neither a frame nor the fallback says "?", as one run inside another's
        # turn would.
        assert all(at == "timer" or at.isdigit() for _, at in shares), (
            f"a share ran outside any frame: {frames}"
        )
        # The word after the most a turn takes, whatever the run says past it of turns it gave
        # to a key.
        stood = frames[frames.index("most") + 2]
        assert stood == "drawn", f"a kept opening's run wasn't asked as one drawn: {frames}"
        drawn = [int(at) for _, at in shares if at != "timer"]
        assert drawn == sorted(set(drawn)), f"two shares ran in one frame: {frames}"
        made_settled(shell)
        opened = made_by_agents(shell)
        shell.type_in("juniper", selecting="Juniper Grove Quest")
        made = made_by_agents(shell) - opened
        assert made == 0, f"typing at home made {made} of Agents' rows: {made_lately(shell)}"
    finally:
        shell.close_launcher()
        for nth in range(len(GROVES)):
            (PRESENCE / f"grove{nth}.json").unlink(missing_ok=True)
            left_the_node(f"s-grove{nth}")


def test_dd_on_sessions_to_reopen_in_for_you_puts_the_last_boots_off(shell: Shell) -> None:
    """D on Sessions to Reopen in For You takes it out, as its Not Now does, and it stays out.

    Its foot says d puts it off, dd asks the agents daemon to put the last boot's off, the row
    dims where it stood, and For You opened next holds none (Joel, 2026-12-06: every row asking
    for him there is removable). Last in this file, since the last boot's stay put off for the
    rest of the run and the cases above list them.
    """
    try:
        in_for_you(shell)
        shell.launcher_until(lambda shown: "Sessions to Reopen" in shown["rows"])
        shell.normal()
        shell.down_to("Sessions to Reopen")
        shell.launcher_until(foot_tells("d put off"))
        shell.send_chars("dd")
        shell.launcher_until(lambda shown: gone_from(shown, "agents:to-reopen"))
        shell.close_launcher()
        in_for_you(shell)
        assert "Sessions to Reopen" not in shell.showing()["rows"], shell.showing()["rows"]
    finally:
        shell.close_launcher()
