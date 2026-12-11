"""The mycelium map reads live from its node, through the sites' server, in a real browser.

The page is the one Nix builds, served by the real local-sites server beside a
stand-in node (modules/local-sites/tests/stand_in_daemon.py) holding a small
realm under test names, node.json, through the node feed exactly as home.nix
declares it for a machine in a realm (NODE_KINDS). It must say it's live with
the realm drawn, its networks and the lines joining them and their cells
in one window that opens a cell clicked, follow a change within its pace,
two cells sharing a title moving among them, tell a network titled as one
of its own groups from the group, say broken when the node
stops while keeping the realm drawn, and live again when it's back, say
broken when a reading fails to draw and live again once the next draws, say
stale when the server goes, draw a record's words as words and never as markup,
list what each cell, machine, network and branch spent today, most first,
say what waits on a cell and what holds stand, as the node judges them,
draw every cell until one is too small to read, thin every line as the map
steps out past its own size, gather the talk between two networks into one
line until it or a cell it touches opens,
draw a receptor's feeding of a cell while the node says it and not after,
grow one network out of another while a forage says a cell of the one
started a cell of the other, and across machines while the cell's own
record says so, draw itself in shapes alone, with no raster picture fetched,
shown, styled, decoded or painted onto its canvases, whatever its address,
answer a key of each kind keys.ts decides (the keys dialog, find and its
field, stepping through what was found, Escape's order, the walk, the
machines, Now and Escape closing it, the view zoomed about its middle,
panned across and down and fitted, -
climbing from a cell to its network, the tree's steps, branches and
Return, and the theme switch), draw a realm of ten thousand cells and answer
Return, j then Return and Now there without making the map again, and pass the web-design
skill's page checks and the map's own (site-checks.js) at a phone's width
and a desk's in both looks. Those cases read the layout by quest the map
had first, at `?by=quests`, until they are carried over. The layout it has
now, by its cells, must put a cell by the cell the node says made it or the
one it talks with most and nowhere else, draw one line for each making and
one arc for each two cells that talk, move no cell when every quest is
taken from the realm or a little more talk goes elsewhere, run no line to
a machine shown, say in a cell's drawer which cell it stands by and why,
never say of a node serving no ties that a cell talked with none, land an
address naming a network on its cells, reach every cell, and pass the same
page checks at both widths in both looks. Any error the page logs fails it, since that is
how the map froze on "reading" unseen, and how the drawing says a key
keys.ts can ask does nothing. The server, the browser and the tab are
modules/local-sites/tests/live_page.py's.

Long because every case reads the one page against the one stand-in realm and
its fixtures, and splitting the cases by what they press or watch would give
each file a copy of that realm's serving.
"""

import copy
import json
import math
import os
import re
import time
from contextlib import contextmanager
from datetime import UTC, datetime, timedelta
from pathlib import Path
from typing import TYPE_CHECKING, Any

import pytest
from live_page import LOOKS, SIZES, Budget, Opened, Served, readied, serving
from playwright.sync_api import Browser, Locator, Page, expect
from playwright.sync_api import TimeoutError as PlaywrightTimeoutError
from stand_in_daemon import StandIn, standing_in

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator, Mapping

    from playwright.sync_api import Request, Response

HERE = Path(__file__).parent
# The map lays its cells out by who made whom and who talks with whom. The
# checks below that open it this way were written against the drawing by
# orchestration it replaced, which the page still makes when asked, and they
# hold that drawing until each is carried over to the one a visit gets.
BY_QUESTS = "?by=quests"
# The map redraws at most every 2 seconds, so a change must show well inside this.
PACE_MS = 6000
# The server watches a daemon that went again every 2 seconds (upstream.rs's
# AGAIN) while the page stays connected to it, so a node back is live well
# inside this.
BACK_MS = 12000
# A page hands the map a reading at most every 2 seconds (site.ts's FLOOR_MS),
# so waiting past one hand-over lets a page that dropped what it drew on a
# change show it, before the test looks for what should have stayed.
REDRAWN_MS = 2500
# What node.json's realm comes to on the map, every part of the count.
COUNTED = "8 cells, 2 moving, 1 stuck"
CELLS = 8
# What the map may cost to open, drawn from the stand-in's cells: its
# measured cost when this line was last set, 41 files, 758.8 KB and 626
# elements, once who a cell's node found asking for it is said and drawn by
# a module of its own (found.ts), after the talk between two rings was
# gathered into strands (strands.ts), with the layout by quest still carried
# beside the layout by cells for the older cases. The files and kilobytes are
# what any visit loads; the elements are counted on the layout by quest
# (?by=quests), not the one a visit gets, whose count is the next change's
# to measure and hold. To that is added room for four
# files, 8 KB and 16 elements, so most changes never touch the line and
# parallel ones never clash on it. The room lets the
# map grow that much unnoticed. Every run's summary says what the map cost, and
# a change that grows it says in its commit what it cost and why that's worth
# it. One that would pass the line sets it again to its measured cost plus the
# room, writing that cost here. Two that each fit can pass it together, as
# neither moves this file, so a change that grows the map runs this test again
# at its head over main once main's moves have changed this check's derivation
# since (local-sites/AGENTS.md).
BUDGET = Budget(files=45, kilobytes=767, elements=642)
# The twin's size, past which the map once misdrew, and its orchestrations.
TWIN_CELLS = 10_000
TWIN_NETWORKS = 200
TWIN_RECEPTORS = 4
# How long the checks wait for a twin of ten thousand cells to be read and judged, which is
# patience, not a budget: a busy builder takes what it takes.
TWIN_MS = 60_000


# A crowd of networks, past the seven names a screen holds, around one cell
# that needs him, which must take a name before any of them.
CROWD_NETWORKS = 20
CROWD_ASKING = "cell:ASKS01"
# Two machines lent from one basin, a cell moved onto each.
BASIN = "shoal"
BASIN_MARK = f"{BASIN} basin"
BASIN_MACHINES = ("pool-a", "pool-b")
BASIN_CELLS = ("HERON1", "HERON2")
# A cloud machine made for the person to keep declares its end in this year.
KEPT_UNTIL = "9999-01-01T00:00:00Z"
# A cell find is asked for by name, and the title its drawer heads it with.
SOUGHT = "TERN03"
SOUGHT_TITLE = "Count the Cleats"
# A receptor of node.json's feeding one of its cells a call's summary, as the
# node says a feeding under its `fed` kind.
FED_RECEPTOR = "calls@kestrel"
FED_CELL = "SKIFF1"
FED_KEY = f"fed:{FED_RECEPTOR}~{FED_CELL}"
FED_SAID = "a call's summary"
# The names the two ends' drawers head them with: the receptor's title, and
# the cell's short name, from its window in node.json.
FED_RECEPTOR_TITLE = "Calls"
FED_CELL_TITLE = "Rig The Skiff"
# How long before its ten minutes end a second feeding is told, to see the
# map let it go on its own clock with the node saying nothing more. Its line
# may take FED_DRAWN_MS to be drawn, twice the map's pace for a busy builder,
# and two seconds more are left so it is drawn before it goes.
FED_DRAWN_MS = 2 * PACE_MS
FED_ENDING_S = FED_DRAWN_MS // 1000 + 2
# TERN03's question to HERON1, ten minutes old and unanswered, and GULL01's
# hold on the skiff's network and the harbour repository, five minutes old
# with most of an hour left; and the names Now and HERON1's drawer give each.
ASKER, WAITED, HOLDER = "TERN03", "HERON1", "GULL01"
ASKED_AGO, HELD_AGO, HELD_FOR = timedelta(minutes=10), timedelta(minutes=5), timedelta(hours=1)
HELD_ON = ["#orchestration/skiff1", "#repo/harbour"]
WAITS = ("asked", "held")
MINUTE = timedelta(minutes=1)
ASKER_SHORT, WAITED_SHORT, HOLDER_SHORT = "Count the Cleats", "Chart The Harbour", "Paint The Hull"
ASKED_WORDS = f"owes {ASKER_SHORT} an answer: asked {{}} min ago, with no answer yet"
HELD_WORDS = "holding Rig the Skiff for the Season and the harbour repository"
# HERON1, which leads node.json's Chart the Harbour, said by its forage to
# have been started by SKIFF1, which leads Rig the Skiff, so the one network
# grows out of the other; and the names the two drawers head them with.
GROWN = "orchestration.heron1"
GROWN_FROM = "orchestration.skiff1"
GROWN_FROM_TITLE = "Rig the Skiff for the Season"
GROWN_CELL = "HERON1"
GROWN_BY = "SKIFF1"
GROWN_BY_TITLE = "Rig The Skiff"
# A network of ties the node weaves round SKIFF1 from who works with whom:
# SKIFF1, TERN03 of Mend the Sails and HERON1 of Chart the Harbour, HERON1
# bridging it to its own network, each two of them tied; and the title the
# node gives its network, as a repository holding half its cells would.
WOVEN = "ties.skiff1"
WOVEN_KEY = "woven:skiff1"
WOVEN_TITLE = "Scrape the Keel"
WOVEN_CELLS = ["SKIFF1", "TERN03", "HERON1"]
WOVEN_BRIDGES = ["HERON1"]
# Each two of its cells tied, the strongest first.
WOVEN_TIES = [("HERON1", "SKIFF1"), ("SKIFF1", "TERN03"), ("HERON1", "TERN03")]
WOVEN_KNOT = f'#world g.knot[data-key="n:{WOVEN}"]'
# A network of ties woven of two cells of one orchestration, HERON1 and
# HERON2, so all its cells stand on one ground and no knot is drawn for it.
KNOTLESS = "ties.heron1"
KNOTLESS_CELLS = ["HERON1", "HERON2"]
# A cell's membrane in the map's units (view.js's R), the radius on screen it
# draws from (view.js's FOLD_PX), and the radius one step out from node.json's
# whole map stays under at a desk's width, 8 px across, where a hundred cells
# on a laptop's whole map once all folded.
CELL_R = 11
FOLD_PX = 2.5
STEPPED_PX = 4
# The least a line thins to as the map steps out (view.js's HAIRLINE), and a
# zoom far enough out that a line thins to well under what it carries.
HAIRLINE_PX = 1
THINNED_UNDER = 0.25
THICKER_BY = 0.05  # px a thinned line is told from a hairline or its own width by
# Two cells of Chart the Harbour who just told TERN03, of Mend the Sails,
# something, so their talk runs between two networks: HERON1 three times, as
# warm as view.js's second step (WARM_AT), and HERON2 once.
TALKERS = {"HERON1": 3, "HERON2": 1}
HEARD = "TERN03"
TALKED_WITH = "orchestration.heron1"


@pytest.fixture
def mycelium_node(tmp_path: Path) -> Iterator[StandIn]:
    yield from standing_in(tmp_path / "node.sock", "node", HERE / "node.json")


def twin() -> dict[str, list[dict[str, object]]]:
    """Node.json's realm grown to TWIN_CELLS sessions in TWIN_NETWORKS orchestrations.

    Every tenth orchestration nests in the one before it, and every seventh
    has no leader, as a network does when its cells hear its group while
    none answers to it, titled by its quest as the node titles one. The
    shapes that once misdrew on a real realm are in it too: orchestrations
    run from both machines, every eleventh cell hearing the next
    orchestration's group as well, a cell both machines still list as it
    moves, and TWIN_RECEPTORS receptors at the realm's edge.
    """
    reading = json.loads((HERE / "node.json").read_text())["kinds"]
    session = next(cell for cell in reading["cell"] if cell["type"] == "session")
    receptor = next(cell for cell in reading["cell"] if cell["type"] == "receptor")
    network = next(each for each in reading["network"] if each["shape"] == "orchestration")
    networks, cells = [], []
    for n in range(TWIN_NETWORKS):
        address = f"skf{n:03d}"
        networks.append(
            {
                **copy.deepcopy(network),
                "key": f"network:orchestration.{address}",
                "name": f"orchestration.{address}",
                "short": f"skiff-{n}",
                "title": f"Rig Skiff {n} for the Season",
                "within": f"orchestration.skf{n - 1:03d}" if n % 10 else None,
                "cells": [],
            }
        )
    per = TWIN_CELLS // TWIN_NETWORKS
    for n in range(TWIN_CELLS):
        hub = networks[n // per]
        name = f"T{n:05d}"
        leads = [hub["name"]] if n % per == 0 and (n // per) % 7 else []
        heard = [hub["name"]]
        if n % 11 == 0:
            beside = networks[(n // per + 1) % TWIN_NETWORKS]
            heard.append(beside["name"])
            beside["cells"].append(name)
        hub["cells"].append(name)
        cells.append(
            {
                **copy.deepcopy(session),
                "key": f"cell:{name}",
                "id": f"01a1a877-0000-7000-8000-{n:012d}",
                "name": name,
                "machine": "osprey" if (n // per + n) % 3 == 0 else "kestrel",
                "quest": f"QEST-20261116-{name}",
                "leads": leads,
                "networks": heard,
            }
        )
    # Still listed by the machine it left, an hour older, under a key of its
    # own, so the page holds both copies and has to choose.
    left = {**copy.deepcopy(cells[1]), "machine": "osprey", "since": "2026-11-16T08:00:00Z"}
    cells.append({**left, "key": f"{left['key']}@osprey"})
    for n in range(TWIN_RECEPTORS):
        name = f"radio{n}@kestrel"
        cells.append({**copy.deepcopy(receptor), "key": f"cell:{name}", "name": name})
    others = [each for each in reading["network"] if each["shape"] != "orchestration"]
    return {**reading, "network": others + networks, "cell": cells}


def crowd() -> dict[str, list[dict[str, object]]]:
    """Node.json's realm as CROWD_NETWORKS orchestrations of two quiet cells, and one that asks.

    More networks than the seven names a screen holds, so the cap is reached
    at the whole map, and the asking cell is the one the cap must not take.
    """
    reading = json.loads((HERE / "node.json").read_text())["kinds"]
    quiet = next(cell for cell in reading["cell"] if cell["standing"] == "quiet")
    asking = next(cell for cell in reading["cell"] if cell["standing"] == "needs-you")
    network = next(each for each in reading["network"] if each["shape"] == "orchestration")
    networks, cells = [], []
    for n in range(CROWD_NETWORKS):
        name = f"orchestration.crowd{n:02d}"
        members = [f"Q{n:02d}A", f"Q{n:02d}B"]
        for at, member in enumerate(members):
            cells.append(
                {
                    **copy.deepcopy(quiet),
                    "key": f"cell:{member}",
                    "id": f"01a1a877-0000-7000-8001-{n * 2 + at:012d}",
                    "name": member,
                    "leads": [],
                    "networks": [name],
                }
            )
        networks.append(
            {
                **copy.deepcopy(network),
                "key": f"network:{name}",
                "name": name,
                "short": f"crowd-{n}",
                "title": f"Crowd {n}",
                "within": None,
                "cells": members,
            }
        )
    address = CROWD_ASKING.removeprefix("cell:")
    cells.append(
        {
            **copy.deepcopy(asking),
            "key": CROWD_ASKING,
            "id": "01a1a877-0000-7000-8002-000000000001",
            "name": address,
            "leads": [],
            "networks": [networks[0]["name"]],
        }
    )
    networks[0]["cells"].append(address)
    others = [each for each in reading["network"] if each["shape"] != "orchestration"]
    return {**reading, "network": others + networks, "cell": cells}


def basins() -> dict[str, list[dict[str, object]]]:
    """Node.json's realm with the BASIN_MACHINES lent from one basin, a cell on each."""
    reading = json.loads((HERE / "node.json").read_text())["kinds"]
    lent = next(machine for machine in reading["machine"] if machine["name"] == "osprey")
    declared = {"reach": ["internet"], "leaves_at": None, "basin": BASIN}
    pool = [
        {**copy.deepcopy(lent), "key": f"machine:{name}", "name": name, "declared": declared}
        for name in BASIN_MACHINES
    ]
    cells = copy.deepcopy(reading["cell"])
    moved = (cell for cell in cells if cell["name"] in BASIN_CELLS)
    for cell, machine in zip(moved, BASIN_MACHINES, strict=True):
        cell["machine"] = machine
    return {**reading, "machine": reading["machine"] + pool, "cell": cells}


def lent() -> dict[str, list[dict[str, object]]]:
    """Node.json's realm with osprey a cloud machine the person keeps."""
    reading = json.loads((HERE / "node.json").read_text())["kinds"]
    machines = copy.deepcopy(reading["machine"])
    for machine in machines:
        if machine["name"] == "osprey":
            machine["declared"] = {"reach": ["internet"], "leaves_at": KEPT_UNTIL}
    return {**reading, "machine": machines}


def feeding(cell: str, ago: timedelta = timedelta()) -> dict[str, object]:
    """FED_RECEPTOR feeding `cell` a call's summary, `ago` before now, as the node serves it."""
    said = datetime.now(UTC) - ago
    return {
        "key": f"fed:{FED_RECEPTOR}~{cell}",
        "kind": "fed",
        "heard": int(said.timestamp() * 1000),
        "receptor": FED_RECEPTOR,
        "cell": cell,
        "at": said.isoformat().replace("+00:00", "Z"),
        # The node moves a field named as the interface's own under source.
        "source": {"kind": "summary"},
    }


def fed() -> dict[str, list[dict[str, object]]]:
    """Node.json's realm with FED_RECEPTOR having just fed FED_CELL a call's summary."""
    reading = json.loads((HERE / "node.json").read_text())["kinds"]
    return {**reading, "fed": [feeding(FED_CELL)]}


def unanswered(key: str, sender: str, ago: timedelta, **said: object) -> dict[str, object]:
    """Make what the node judges waits on the mesh, sent by `sender` `ago` before now."""
    since = datetime.now(UTC) - ago
    return {
        "key": f"unanswered:{key}",
        "kind": "unanswered",
        "heard": int(since.timestamp() * 1000),
        "id": key,
        "from": sender,
        "since": since.isoformat().replace("+00:00", "Z"),
        "text": "what was said",
        **said,
    }


def waiting() -> dict[str, list[dict[str, object]]]:
    """Node.json's realm with ASKER's question waiting on WAITED and HOLDER's hold standing."""
    reading = json.loads((HERE / "node.json").read_text())["kinds"]
    asked = unanswered("asked", ASKER, ASKED_AGO, intent="question", groups=[f"@{WAITED}"])
    held = unanswered("held", HOLDER, HELD_AGO, intent="hold", groups=HELD_ON)
    until = datetime.now(UTC) + HELD_FOR
    return {
        **reading,
        "unanswered": [
            {**asked, "waiting_on": [WAITED]},
            {**held, "waiting_on": [], "until": until.isoformat().replace("+00:00", "Z")},
        ],
    }


def namesakes() -> dict[str, list[dict[str, object]]]:
    """Node.json's realm with ASKER's question waiting on both NAMESAKES."""
    reading = json.loads((HERE / "node.json").read_text())["kinds"]
    groups = [f"@{cell}" for cell in NAMESAKES]
    asked = unanswered("namesakes", ASKER, ASKED_AGO, intent="question", groups=groups)
    return {**reading, "unanswered": [{**asked, "waiting_on": list(NAMESAKES)}]}


# A network titled as one of the page's own groups, and what tells the two
# apart: its id after its title. The groups are the receptors at the realm's
# edge, and the sessions in no network gathered by a machine, as LONER is on
# osprey, so the page tells a network from each it draws. Every cell of
# node.json's own is in a network, so the page draws no machine's group
# without LONER.
OWN_TITLED = "orchestration.tern01"
LONER = "TERN09"
OWN_GROUPS = {
    "Receptors": "Receptors (TERN01)",
    "Sessions on osprey": "Sessions on osprey (TERN01)",
}


def with_loner() -> dict[str, list[dict[str, object]]]:
    """Node.json's realm with LONER, in no network, on osprey."""
    reading = json.loads((HERE / "node.json").read_text())["kinds"]
    on_osprey = next(cell for cell in reading["cell"] if cell["name"] == "GULL01")
    loner = {
        **copy.deepcopy(on_osprey),
        "key": f"cell:{LONER}",
        "id": "01a1a877-0000-7000-8000-200000000001",
        "name": LONER,
        "networks": [],
        "leads": [],
    }
    return {**reading, "cell": [*reading["cell"], loner]}


def own_titled(group: str) -> dict[str, list[dict[str, object]]]:
    """Node.json's realm with OWN_TITLED titled as the page's own `group`, and LONER."""
    reading = with_loner()
    networks = copy.deepcopy(reading["network"])
    for network in networks:
        if network["name"] == OWN_TITLED:
            network["title"] = group
    return {**reading, "network": networks}


# Sessions in no network that say nothing of themselves but one thing each,
# as a node said them before it said titles: a plan's next step, a subject,
# a quest, a tree in the harbour repository, who started it, and nothing
# but its folder, with pi's own window title, as its window or, as World
# sends it, its title; and a lane in a window start-world titled, saying
# its quest, its owner and its title. Each one the map can name by
# its one thing but gather only by its machine, the map's check names
# ungrouped; the one it can name only by its place, unnamed; and none for
# the one its repository gathers, nor the one its starter's network holds.
# None has a starter, so each is said with no owner: the hour then asks its
# own owner once for them all, rather than each cell for itself.
STARTER = "TERN03"
SAID: dict[str, dict[str, object]] = {
    "PLAN01": {"plan": {"plan": "PLAN-20261116-HULL", "item": 3, "next": "Caulk the Hull"}},
    "SUBJ01": {"subjects": ["Tide tables for the bay"]},
    "QUES01": {"quest": "QEST-20261116-QUES01"},
    "TREE01": {"trees": [{"key": "t", "repo": "github:shore/harbour", "branch": "jsama/tides"}]},
    "STRT01": {"started_by": STARTER},
    "WORLD1": {"cwd": "/home/tester/world", "window": "π - world", "machine": "osprey"},
    "WORLD2": {"cwd": "/home/tester/world", "title": "π - world", "machine": "osprey"},
    "LANE01": {"window": "π - QEST-20261116-LANE01 TERN03 Caulk the Hull - Port Side"},
}
UNSAID = {"quest": None, "repo": None, "title": None, "window": None, "plan": None}
UNSAID_FAILURES = {
    "PLAN01": "ungrouped",
    "SUBJ01": "ungrouped",
    "QUES01": "ungrouped",
    "WORLD1": "unnamed",
    "WORLD2": "unnamed",
    "LANE01": "ungrouped",
}


def unsaid() -> dict[str, list[dict[str, object]]]:
    """Node.json's realm with each of SAID a session in no network, saying only its one thing."""
    reading = json.loads((HERE / "node.json").read_text())["kinds"]
    session = next(cell for cell in reading["cell"] if cell["name"] == STARTER)
    cells = [
        {
            **copy.deepcopy(session),
            **UNSAID,
            "key": f"cell:{name}",
            "id": f"01a1a877-0000-7000-8000-1000000000{n:02d}",
            "name": name,
            "cwd": "/home/tester",
            "networks": [],
            "leads": [],
            **said,
        }
        for n, (name, said) in enumerate(SAID.items())
    ]
    return {**reading, "cell": reading["cell"] + cells}


def foraging() -> dict[str, list[dict[str, object]]]:
    """Node.json's realm with forages served, none of them yet, as a node serves the kind."""
    reading = json.loads((HERE / "node.json").read_text())["kinds"]
    return {**reading, "forage": []}


def woven_by(cells: list[str], bridges: list[str]) -> dict[str, object]:
    """Make the network of ties WOVEN of `cells`, as the node serves its woven kind."""
    return {
        "key": WOVEN_KEY,
        "kind": "woven",
        "heard": int(datetime.now(UTC).timestamp() * 1000),
        "name": WOVEN.removeprefix("ties."),
        "cells": cells,
        "bridges": bridges,
    }


def weaving() -> dict[str, list[dict[str, object]]]:
    """Node.json's realm with WOVEN woven of WOVEN_CELLS, each two tied, and its network titled."""
    reading = json.loads((HERE / "node.json").read_text())["kinds"]
    heard = int(datetime.now(UTC).timestamp() * 1000)
    ties = [
        {"key": f"tie:{one}~{other}", "heard": heard, "strength": strength, "today": [1, 1]}
        for (one, other), strength in zip(WOVEN_TIES, [3, 2, 1], strict=True)
    ]
    # The node names the network as it names the woven record, and the map
    # takes only its title from it, so the network is drawn once.
    network = {
        "key": f"network:{WOVEN}",
        "name": WOVEN,
        "shape": "ties",
        "short": WOVEN,
        "title": WOVEN_TITLE,
        "within": None,
        "glyph": None,
        "machines": ["kestrel", "osprey"],
        "cells": WOVEN_CELLS,
    }
    return {
        **reading,
        "network": [*reading["network"], network],
        "tie": ties,
        "woven": [woven_by(WOVEN_CELLS, WOVEN_BRIDGES)],
    }


def knotless() -> dict[str, list[dict[str, object]]]:
    """Node.json's realm with KNOTLESS woven of KNOTLESS_CELLS, the two tied."""
    reading = json.loads((HERE / "node.json").read_text())["kinds"]
    heard = int(datetime.now(UTC).timestamp() * 1000)
    one, other = KNOTLESS_CELLS
    tie = {"key": f"tie:{one}~{other}", "heard": heard, "strength": 2, "today": [1, 1]}
    name = KNOTLESS.removeprefix("ties.")
    woven = {
        "key": f"woven:{name}",
        "kind": "woven",
        "heard": heard,
        "name": name,
        "cells": KNOTLESS_CELLS,
        "bridges": [],
    }
    return {**reading, "tie": [tie], "woven": [woven]}


def told(sender: str, nth: int) -> dict[str, object]:
    """Make `sender`'s `nth` finding for HEARD, a minute old, as node.json holds a message."""
    said = datetime.now(UTC) - MINUTE
    return {
        "key": f"message:{sender}:{nth}",
        "at": said.isoformat().replace("+00:00", "Z"),
        "from": sender,
        "intent": "finding",
        "groups": [f"peer.{HEARD.lower()}"],
    }


def talking() -> dict[str, list[dict[str, object]]]:
    """Node.json's realm with each of TALKERS having just told HEARD something."""
    reading = json.loads((HERE / "node.json").read_text())["kinds"]
    said = [told(sender, nth) for sender, times in TALKERS.items() for nth in range(times)]
    return {**reading, "message": said}


def serve(folder: Path, node: StandIn) -> Iterator[Served]:
    """Serve the map through the real server beside `node`, its feed as home.nix declares."""
    feed = {"socket": str(node.path), "kinds": json.loads(os.environ["NODE_KINDS"])}
    with serving(folder, {"mycelium": os.environ["MYCELIUM_SITE"]}, {"node": feed}) as served:
        yield served


@pytest.fixture
def mycelium_served(tmp_path: Path, mycelium_node: StandIn) -> Iterator[Served]:
    yield from serve(tmp_path, mycelium_node)


@pytest.fixture
def twin_served(tmp_path: Path) -> Iterator[Served]:
    stand_in = StandIn(tmp_path / "twin.sock", "node", twin()).start()
    yield from serve(tmp_path, stand_in)
    stand_in.leave()


@pytest.fixture
def crowd_served(tmp_path: Path) -> Iterator[Served]:
    stand_in = StandIn(tmp_path / "crowd.sock", "node", crowd()).start()
    yield from serve(tmp_path, stand_in)
    stand_in.leave()


@pytest.fixture
def basins_served(tmp_path: Path) -> Iterator[Served]:
    stand_in = StandIn(tmp_path / "basins.sock", "node", basins()).start()
    yield from serve(tmp_path, stand_in)
    stand_in.leave()


@pytest.fixture
def lent_served(tmp_path: Path) -> Iterator[Served]:
    stand_in = StandIn(tmp_path / "lent.sock", "node", lent()).start()
    yield from serve(tmp_path, stand_in)
    stand_in.leave()


@pytest.fixture
def fed_node(tmp_path: Path) -> Iterator[StandIn]:
    stand_in = StandIn(tmp_path / "fed.sock", "node", fed()).start()
    yield stand_in
    stand_in.leave()


@pytest.fixture
def fed_served(tmp_path: Path, fed_node: StandIn) -> Iterator[Served]:
    yield from serve(tmp_path, fed_node)


@pytest.fixture
def waiting_node(tmp_path: Path) -> Iterator[StandIn]:
    stand_in = StandIn(tmp_path / "waiting.sock", "node", waiting()).start()
    yield stand_in
    stand_in.leave()


@pytest.fixture
def waiting_served(tmp_path: Path, waiting_node: StandIn) -> Iterator[Served]:
    yield from serve(tmp_path, waiting_node)


@pytest.fixture
def namesakes_node(tmp_path: Path) -> Iterator[StandIn]:
    stand_in = StandIn(tmp_path / "namesakes.sock", "node", namesakes()).start()
    yield stand_in
    stand_in.leave()


@pytest.fixture
def namesakes_served(tmp_path: Path, namesakes_node: StandIn) -> Iterator[Served]:
    yield from serve(tmp_path, namesakes_node)


@pytest.fixture
def own_titled_node(tmp_path: Path, request: pytest.FixtureRequest) -> Iterator[StandIn]:
    stand_in = StandIn(tmp_path / "own-titled.sock", "node", own_titled(request.param)).start()
    yield stand_in
    stand_in.leave()


@pytest.fixture
def own_titled_served(tmp_path: Path, own_titled_node: StandIn) -> Iterator[Served]:
    yield from serve(tmp_path, own_titled_node)


@pytest.fixture
def loner_served(tmp_path: Path) -> Iterator[Served]:
    stand_in = StandIn(tmp_path / "loner.sock", "node", with_loner()).start()
    try:
        yield from serve(tmp_path, stand_in)
    finally:
        stand_in.leave()


@pytest.fixture
def forage_node(tmp_path: Path) -> Iterator[StandIn]:
    stand_in = StandIn(tmp_path / "forage.sock", "node", foraging()).start()
    yield stand_in
    stand_in.leave()


@pytest.fixture
def forage_served(tmp_path: Path, forage_node: StandIn) -> Iterator[Served]:
    yield from serve(tmp_path, forage_node)


@pytest.fixture
def woven_node(tmp_path: Path) -> Iterator[StandIn]:
    stand_in = StandIn(tmp_path / "woven.sock", "node", weaving()).start()
    yield stand_in
    stand_in.leave()


@pytest.fixture
def woven_served(tmp_path: Path, woven_node: StandIn) -> Iterator[Served]:
    yield from serve(tmp_path, woven_node)


@pytest.fixture
def knotless_served(tmp_path: Path) -> Iterator[Served]:
    stand_in = StandIn(tmp_path / "knotless.sock", "node", knotless()).start()
    yield from serve(tmp_path, stand_in)
    stand_in.leave()


@pytest.fixture
def unsaid_served(tmp_path: Path) -> Iterator[Served]:
    stand_in = StandIn(tmp_path / "unsaid.sock", "node", unsaid()).start()
    yield from serve(tmp_path, stand_in)
    stand_in.leave()


@pytest.fixture
def talking_served(tmp_path: Path) -> Iterator[Served]:
    stand_in = StandIn(tmp_path / "talking.sock", "node", talking()).start()
    yield from serve(tmp_path, stand_in)
    stand_in.leave()


# The address the machine's own check opens (live-reach-test.py), read out
# of that file: it runs only against a live machine, so these tests open
# the very address it does, and one that stopped asking for the layout by
# quest would fail the cases below that only that layout can say.
LIVE_ASKS = re.compile(r'page\.goto\(f"\{ROOT\}([^"]+)"\)')


def reach(browser: Browser, root: str, timeout: int = PACE_MS) -> dict[str, Any]:
    """Say what the map opened as the machine's check opens it says of its reach."""
    # Read here and not as the module loads, so a check file that is missing
    # fails the tests that open it, by name, and not every test in this file.
    check = Path(__file__).with_name("live-reach-test.py")
    assert check.is_file(), f"the machine's check is not beside these tests at {check}"
    asks = LIVE_ASKS.search(check.read_text())
    assert asks, "the machine's check opens no address these tests can read"
    opened = Opened(browser, f"{root}{asks[1]}", SIZES[-1], "dark")
    expect(opened.page.locator("html"), "the map never said its reach").to_have_attribute(
        "data-reach", re.compile("."), timeout=timeout
    )
    said: dict[str, Any] = json.loads(
        opened.page.locator("html").get_attribute("data-reach") or "{}"
    )
    opened.close()
    assert said.get("by") == "quests", f"the map answered for its layout by {said.get('by')}"
    return said


@pytest.fixture
def mycelium_opened(browser: Browser, mycelium_served: Served) -> Iterator[Opened]:
    root, _ = mycelium_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}", SIZES[-1], "dark")
    yield opened
    opened.close()


def the_map_stands(page: Page, state: str, timeout: int = PACE_MS) -> None:
    expect(page.locator("#asof"), f"the map never said it was {state}").to_have_attribute(
        "data-state", state, timeout=timeout
    )


def the_map_counts(page: Page, counted: str, why: str, timeout: int = PACE_MS) -> None:
    expect(page.locator("#status-words"), why).to_have_text(counted, timeout=timeout)


def test_the_map_draws_the_realm_live(mycelium_opened: Opened) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    expect(page.locator("#world .hub").first, "the map drew no network").to_be_visible()
    the_map_counts(page, COUNTED, "the map miscounted the realm")


# On 26 November Joel asked why the map wasn't working, then said "oh, it's
# just really, really slow": the node took 14 s to first answer its watch of
# messages, 12,179 of them, and the map drew nothing until it had. Where the
# node serves the ties the map draws talk from, it draws without them, and
# says it is still reading them.
READING_TALK = "Reading what passed between cells."
# A pair the node serves no tie for, so its drawer counts the talk from the
# messages, and the words its drawer says that in.
UNTIED = f"c:HERON2|c:{HEARD}"
UNTIED_TALK = "Talk on the mesh in the last ten minutes"
# A pair the node ties, so its drawer counts the talk from the tie.
TIED = f"c:HERON1|c:{HEARD}"
# How node.json's cells head their drawers and name a talk's ends (view.js's
# shortName): by their window's middle where one is open, else by their title.
HEADED = {
    "TERN01": "Mend the Sails",
    "HERON1": "Chart the Harbour",
    "HERON2": "Sound the Channel",
    HEARD: "Count the Cleats",
}


def the_drawer_is(page: Page, *named: str, why: str) -> None:
    """Wait until the drawer shown is the one headed by each of `named`, in order.

    A drawer keeps its words on screen until the one opened is drawn, and Now,
    a cell's drawer and another talk's say the same of messages yet to answer,
    so a drawer's words are read only once its heading shows it is the one meant.
    """
    heading = re.compile(".*".join(map(re.escape, named)), re.IGNORECASE)
    expect(page.locator("#panel-title"), why).to_have_text(heading)


def cell_opens(page: Page, cell: str) -> None:
    """Open `cell`'s drawer by its hash, and wait until it is the drawer shown."""
    page.evaluate(f"location.hash = '#cell={cell}'")
    the_drawer_is(page, HEADED[cell], why=f"{cell}'s drawer never opened")


def talk_opens(page: Page, pair: str) -> None:
    """Open the talk drawer of `pair` by its hash, and wait until it is the drawer shown."""
    page.evaluate(f"location.hash = '#talk=' + encodeURIComponent('{pair}')")
    ends = [HEADED[end.removeprefix("c:")] for end in pair.split("|")]
    the_drawer_is(page, *ends, why=f"the talk drawer of {pair} never opened")


@pytest.fixture
def slow_talk_node(tmp_path: Path) -> Iterator[StandIn]:
    heard = int(datetime.now(UTC).timestamp() * 1000)
    tie = {"key": f"tie:HERON1~{HEARD}", "heard": heard, "strength": 1, "today": [3, 0]}
    stand_in = StandIn(tmp_path / "slow.sock", "node", {**talking(), "tie": [tie]}).start()
    stand_in.withhold("message")
    yield stand_in
    stand_in.leave()


@pytest.fixture
def slow_talk_served(tmp_path: Path, slow_talk_node: StandIn) -> Iterator[Served]:
    yield from serve(tmp_path, slow_talk_node)


def test_the_map_draws_before_the_node_says_what_passed(
    browser: Browser, slow_talk_served: Served, slow_talk_node: StandIn
) -> None:
    root, _ = slow_talk_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}", SIZES[-1], "dark")
    page = opened.page
    the_map_stands(page, "live")
    the_map_counts(page, COUNTED, "the map waited for the messages to draw the realm")
    expect(page.locator("#asof"), "the map didn't say it was reading what passed").to_contain_text(
        READING_TALK
    )
    x, y = aimed(page, '#world circle.cell[data-key="c:TERN01"]', "c:TERN01", "TERN01's click")
    clicked_open(page, x, y, "TERN01")
    the_drawer_is(page, HEADED["TERN01"], why="a click on TERN01 didn't open its drawer")
    drawer = page.locator("#panel-body")
    expect(drawer, "a cell's drawer said nothing passed before it was heard").to_contain_text(
        "Still reading"
    )
    # HERON2 has no tie, so its talk is counted from the messages alone, and
    # the counts line stays hidden rather than saying none passed.
    talk_opens(page, UNTIED)
    expect(drawer, "an untied talk's drawer didn't say it was untied").to_contain_text(UNTIED_TALK)
    expect(
        drawer, "an untied talk's drawer said nothing passed before it was heard"
    ).to_contain_text("Still reading")
    expect(
        drawer.locator(".counts"), "an untied talk counted messages before they were heard"
    ).to_have_count(0)
    talk_opens(page, TIED)
    expect(drawer, "a talk's drawer said nothing passed before it was heard").to_contain_text(
        "Still reading"
    )
    slow_talk_node.answer("message")
    expect(
        page.locator("#asof"), "the map still said it was reading what passed"
    ).not_to_contain_text(READING_TALK, timeout=PACE_MS)
    # The drawer open as the messages first answer lists them, rather than
    # saying nothing passed until the next change draws it again.
    expect(
        drawer.locator(".lately li"), "a talk's drawer open as messages answered listed none"
    ).to_have_count(TALKERS["HERON1"])
    talk_opens(page, UNTIED)
    expect(drawer.locator(".counts"), "an untied talk didn't count what was heard").to_have_text(
        re.compile(rf"^{TALKERS['HERON2']} message\b")
    )
    opened.close()


# A node that serves no waits leaves who owes an answer to be guessed from
# its messages (view.js), so before they answer Now says it doesn't know yet
# rather than that nobody owes one.
OWED_UNKNOWN = "Not known: Still reading the node's latest messages."


def test_now_says_who_owes_an_answer_is_unknown_until_messages_answer(
    browser: Browser, slow_talk_served: Served, slow_talk_node: StandIn
) -> None:
    root, _ = slow_talk_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}", SIZES[-1], "dark")
    page = opened.page
    the_map_stands(page, "live")
    page.keyboard.press(".")
    expect(page.locator("#panel-title"), ". didn't open Now").to_have_text("Now")
    drawer = page.locator("#panel-body")
    expect(drawer, "Now said nobody owed an answer before it could know").to_contain_text(
        OWED_UNKNOWN
    )
    slow_talk_node.answer("message")
    expect(drawer, "Now still didn't know who owed once the messages answered").not_to_contain_text(
        OWED_UNKNOWN, timeout=PACE_MS
    )
    expect(drawer, "Now said owed answers where none are owed").not_to_contain_text("Answers Owed")
    opened.close()


# Who owes an answer is unknown for as long as the messages are unread, said as the line and
# every drawer say how they stand: waited on past the patience, unreadable once the map isn't
# live.
OWED_WAITING = "Not known: Still waiting on the node's latest messages."
OWED_BROKEN = "Not known: Couldn't read the node's latest messages."


def test_who_owes_an_answer_is_unknown_as_the_messages_stand(
    browser: Browser, slow_talk_served: Served
) -> None:
    root, server = slow_talk_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}", SIZES[-1], "dark")
    page = opened.page
    the_map_stands(page, "live")
    page.keyboard.press(".")
    expect(page.locator("#panel-title"), ". didn't open Now").to_have_text("Now")
    drawer = page.locator("#panel-body")
    expect(drawer, "Now said who owes was unknown as reading past its patience").to_contain_text(
        OWED_WAITING, timeout=TALK_PATIENCE_MS + PACE_MS
    )
    opened.loses(server)
    the_map_stands(page, "stale")
    expect(drawer, "Now said who owes was unknown as reading on a stale map").to_contain_text(
        OWED_BROKEN, timeout=PACE_MS
    )
    opened.close()


# Messages that never answer leave the map drawn, and past ten seconds it
# says it is still waiting on them rather than reading them for good. A
# busy node took 14 s on 26 November, so a slow one is said as waited on too.
WAITING_TALK = "Still waiting on what passed between cells."
TALK_PATIENCE_MS = 10_000
# What a drawer says of messages yet to answer, as the line says it (view.js).
DRAWER_READING = "Still reading the node's latest messages."
DRAWER_WAITING = "Still waiting on the node's latest messages."
DRAWER_BROKEN = "Couldn't read the node's latest messages."
# Counts each reading handed to the drawing from here on (site.ts's mycelium:now), each of
# which draws the whole map again.
COUNT_READINGS = """() => {
  window.readings = 0;
  document.addEventListener("mycelium:now", () => { window.readings += 1; });
}"""


def test_now_and_a_network_say_their_talk_is_still_read(
    browser: Browser, slow_talk_served: Served, slow_talk_node: StandIn
) -> None:
    root, _ = slow_talk_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}", SIZES[-1], "dark")
    page = opened.page
    the_map_stands(page, "live")
    page.keyboard.press(".")
    expect(page.locator("#panel-title"), ". didn't open Now").to_have_text("Now")
    drawer = page.locator("#panel-body")
    # Before the messages answer, a talk line would be missing rather than
    # saying none passed, so Now says they are still read in its place.
    expect(drawer, "Now said nothing of talk yet to be read").to_contain_text(DRAWER_READING)
    page.evaluate(f"location.hash = '#net={TALKED_WITH}'")
    the_drawer_is(page, "Chart the Harbour", why=f"{TALKED_WITH}'s drawer never opened")
    expect(drawer, "a network said nothing of talk yet to be read").to_contain_text(DRAWER_READING)
    slow_talk_node.answer("message")
    expect(
        drawer.locator(".talk-line"), "a network open as messages answered said no talk"
    ).to_be_visible(timeout=PACE_MS)
    expect(drawer, "a network still read talk that had answered").not_to_contain_text(
        DRAWER_READING
    )
    # With nothing chosen the drawer is Now again, since . opened it.
    page.evaluate("location.hash = ''")
    expect(page.locator("#panel-title"), "Now didn't open again").to_have_text("Now")
    expect(drawer.locator(".talk-line"), "Now said no talk once it answered").to_be_visible()
    expect(drawer, "Now still read talk that had answered").not_to_contain_text(DRAWER_READING)
    opened.close()


def test_the_map_says_it_still_waits_on_messages_that_never_answer(
    browser: Browser, slow_talk_served: Served
) -> None:
    root, _ = slow_talk_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}", SIZES[-1], "dark")
    page = opened.page
    the_map_stands(page, "live")
    asof = page.locator("#asof")
    expect(asof, "the map didn't say it was reading what passed").to_contain_text(READING_TALK)
    # A drawer open as the line passes its patience says what the line says.
    cell_opens(page, "TERN01")
    drawer = page.locator("#panel-body")
    expect(drawer, "a cell's drawer didn't say it was reading").to_contain_text(DRAWER_READING)
    # With the node still, once a reading already timed has landed, the drawer's words move
    # with no reading handed over: one would draw the whole map again for a line of words.
    page.wait_for_timeout(FLOOR_MS + 500)
    page.evaluate(COUNT_READINGS)
    expect(asof, "the map still said it was reading what never answered").to_contain_text(
        WAITING_TALK, timeout=TALK_PATIENCE_MS + PACE_MS
    )
    expect(asof, "the map said it was reading and waiting at once").not_to_contain_text(
        READING_TALK
    )
    expect(asof, "a map waiting on its messages wasn't said live").to_contain_text("Live from")
    expect(drawer, "a cell's drawer was still reading what the line waits on").to_contain_text(
        DRAWER_WAITING, timeout=PACE_MS
    )
    expect(drawer, "a cell's drawer said reading and waiting at once").not_to_contain_text(
        DRAWER_READING
    )
    readings = page.evaluate("() => window.readings")
    assert readings == 0, f"the map was drawn again {readings} times for its drawer's words"
    talk_opens(page, TIED)
    expect(drawer, "a talk's drawer was still reading what the line waits on").to_contain_text(
        DRAWER_WAITING
    )
    opened.close()


# What the map's line says when a reading fails to draw (view.js).
COULDNT_DRAW = "The map couldn't draw"
# The least time between two readings handed to the drawing (site.ts).
FLOOR_MS = 2000
# The page as hidden, as a tab put behind another is, and shown again.
HIDDEN = "Object.defineProperty(document, 'hidden', { configurable: true, get: () => true })"
SHOWN = "delete document.hidden; document.dispatchEvent(new Event('visibilitychange'))"


def test_a_line_saying_the_map_couldnt_draw_outlasts_its_patience_with_messages(
    browser: Browser, slow_talk_served: Served, slow_talk_node: StandIn
) -> None:
    root, _ = slow_talk_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}", SIZES[-1], "dark")
    opened.expecting("a reading failed to draw")
    page = opened.page
    the_map_stands(page, "live")
    asof = page.locator("#asof")
    expect(asof, "the map didn't say it was reading what passed").to_contain_text(READING_TALK)
    # A hidden page hands the drawing nothing, so no reading that draws comes between the one
    # that fails and the patience; one already timed lands within the floor.
    page.evaluate(HIDDEN)
    page.wait_for_timeout(FLOOR_MS + 500)
    # A reading with nothing in it fails to draw, as a broken one would.
    page.evaluate("document.dispatchEvent(new CustomEvent('mycelium:now', { detail: null }))")
    expect(asof, "a reading that failed to draw wasn't said").to_contain_text(COULDNT_DRAW)
    # Past the patience the line would move to waiting, and a second more is enough to see it.
    page.wait_for_timeout(TALK_PATIENCE_MS + 1000)
    expect(asof, "the patience with messages wiped what the drawing said").to_contain_text(
        COULDNT_DRAW
    )
    # It is that reading's line alone: the next, which draws, says how the map stands again.
    page.evaluate(SHOWN)
    slow_talk_node.tell("cell", changed=[{"key": f"cell:{HEARD}", "standing": "moving"}])
    expect(asof, "a reading that drew kept the line of one that couldn't").not_to_contain_text(
        COULDNT_DRAW, timeout=PACE_MS
    )
    expect(asof, "a reading that drew didn't say the map live again").to_contain_text("Live from")
    opened.close()


# A tab's timers can run late, as Chrome throttles a hidden one's, so the map's patience with
# its messages can pass before its own timer (site.ts's, at TALK_PATIENCE_MS + 1) says so; this
# holds that timer back by PATIENCE_LATE_MS, from before the page's first script.
PATIENCE_LATE_MS = 6000
PATIENCE_RUNS_LATE = f"""(() => {{
  const set = globalThis.setTimeout;
  globalThis.setTimeout = (run, wait, ...rest) =>
    set(run, wait === {TALK_PATIENCE_MS + 1} ? wait + {PATIENCE_LATE_MS} : wait, ...rest);
}})();"""
# The next reading handed to the drawing fails to draw, as a broken one would, once site.ts
# has handed it over: what the drawing first reads of it throws.
BREAK_NEXT_READING = """() => {
  const broken = { get() { throw new Error("a broken reading"); } };
  const breaks = (e) => Object.defineProperty(e.detail, "machines", broken);
  addEventListener("mycelium:now", breaks, { capture: true, once: true });
}"""


def test_a_drawer_hears_its_messages_waited_on_after_a_reading_that_couldnt_draw(
    browser: Browser, slow_talk_served: Served, slow_talk_node: StandIn
) -> None:
    root, _ = slow_talk_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}", SIZES[-1], "dark")
    opened.expecting("a reading failed to draw")
    page = opened.page
    page.add_init_script(PATIENCE_RUNS_LATE)
    page.reload()
    the_map_stands(page, "live")
    cell_opens(page, "TERN01")
    drawer = page.locator("#panel-body")
    expect(drawer, "a cell's drawer didn't say it was reading").to_contain_text(DRAWER_READING)
    # Past the patience, with its timer yet to say so, a reading handed over says the messages
    # are waited on, and fails to draw, so the drawer still says they are read.
    page.wait_for_timeout(TALK_PATIENCE_MS + 500)
    page.evaluate(BREAK_NEXT_READING)
    slow_talk_node.tell("cell", changed=[{"key": f"cell:{HEARD}", "standing": "moving"}])
    asof = page.locator("#asof")
    expect(asof, "a reading that failed to draw wasn't said").to_contain_text(
        COULDNT_DRAW, timeout=PACE_MS
    )
    # Once the timer says the patience has passed, the drawer is told, as the reading that
    # would have told it never drew.
    expect(drawer, "a drawer kept reading what a reading that never drew waits on").to_contain_text(
        DRAWER_WAITING, timeout=PATIENCE_LATE_MS + PACE_MS
    )
    opened.close()


def test_a_stale_map_says_nothing_of_reading_its_messages(
    browser: Browser, slow_talk_served: Served
) -> None:
    root, server = slow_talk_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}", SIZES[-1], "dark")
    page = opened.page
    the_map_stands(page, "live")
    asof = page.locator("#asof")
    expect(asof, "the map didn't say it was reading what passed").to_contain_text(READING_TALK)
    cell_opens(page, "TERN01")
    drawer = page.locator("#panel-body")
    expect(drawer, "a cell's drawer didn't say it was reading").to_contain_text(DRAWER_READING)
    opened.loses(server)
    the_map_stands(page, "stale")
    expect(asof, "a stale map said it was reading what it can't").not_to_contain_text(READING_TALK)
    expect(drawer, "a stale map's drawer said it was reading what it can't").to_contain_text(
        DRAWER_BROKEN, timeout=PACE_MS
    )
    opened.close()


def test_a_stale_map_says_nothing_of_waiting_on_its_messages(
    browser: Browser, slow_talk_served: Served
) -> None:
    root, server = slow_talk_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}", SIZES[-1], "dark")
    page = opened.page
    the_map_stands(page, "live")
    asof = page.locator("#asof")
    cell_opens(page, "TERN01")
    drawer = page.locator("#panel-body")
    # Past its patience the line waits on the messages, and so does the drawer.
    expect(asof, "the map never said it was waiting on its messages").to_contain_text(
        WAITING_TALK, timeout=TALK_PATIENCE_MS + PACE_MS
    )
    expect(drawer, "a cell's drawer never said it was waiting").to_contain_text(
        DRAWER_WAITING, timeout=PACE_MS
    )
    opened.loses(server)
    the_map_stands(page, "stale")
    expect(asof, "a stale map said it was waiting on what it can't read").not_to_contain_text(
        WAITING_TALK
    )
    expect(
        drawer, "a stale map's drawer said it was waiting on what it can't read"
    ).to_contain_text(DRAWER_BROKEN, timeout=PACE_MS)
    expect(drawer, "a stale map's drawer said waiting and broken at once").not_to_contain_text(
        DRAWER_WAITING
    )
    opened.close()


def asked_of(node: StandIn, kind: str) -> dict[str, object]:
    """Give what the server's watch of `kind` asked `node`, once it has, within PACE_MS."""
    deadline = time.monotonic() + PACE_MS / 1000
    while (asked := node.asked.get(kind)) is None:
        assert time.monotonic() < deadline, f"the server never watched {kind} on the node"
        time.sleep(0.05)
    return asked


# The map keeps the latest LATEST_MESSAGES messages (model.ts), and the node
# feed asks the node for its `latest` (home.nix), so a node with 12,179 of
# them sends only those. The two numbers live in two files, so the watch the
# server opens is held to what the served page keeps: a node asked for fewer
# leaves the map short of talk, and one asked for more sends what it drops.
KEPT = re.compile(r"const LATEST_MESSAGES = (\d+);")


def test_the_message_watch_asks_for_as_many_as_the_map_keeps(
    browser: Browser, slow_talk_served: Served, slow_talk_node: StandIn
) -> None:
    root, _ = slow_talk_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}", SIZES[-1], "dark")
    kept = KEPT.search((Path(os.environ["MYCELIUM_SITE"]) / "model.js").read_text())
    assert kept, "the served model.js keeps no LATEST_MESSAGES"
    asked = asked_of(slow_talk_node, "message")
    assert asked.get("latest") == int(kept[1]), (
        f"the message watch asked {asked} of the node, but the map keeps {kept[1]}"
    )
    opened.close()


# A node too old to serve ties gives the map its talk only from its messages,
# so there the map waits for them before it draws, as every map did before it
# learnt to draw ahead of them: a map drawn without them would say nobody
# talked rather than that it hadn't heard yet.
@pytest.fixture
def tieless_node(tmp_path: Path) -> Iterator[StandIn]:
    stand_in = StandIn(tmp_path / "tieless.sock", "node", talking()).start()
    stand_in.withhold("message")
    yield stand_in
    stand_in.leave()


@pytest.fixture
def tieless_served(tmp_path: Path, tieless_node: StandIn) -> Iterator[Served]:
    yield from serve(tmp_path, tieless_node)


def test_a_node_serving_no_ties_has_the_map_wait_for_its_messages(
    browser: Browser, tieless_served: Served, tieless_node: StandIn
) -> None:
    root, _ = tieless_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}", SIZES[-1], "dark")
    page = opened.page
    for kind in ("network", "cell", "machine"):
        asked_of(tieless_node, kind)
    # Past one hand-over a map that drew without its messages would show.
    page.wait_for_timeout(REDRAWN_MS)
    expect(
        page.locator("#world .hub"), "the map drew before the messages it draws talk from"
    ).to_have_count(0)
    expect(
        page.locator("#asof"), "a map not yet drawn said it was reading what passed"
    ).not_to_contain_text(READING_TALK)
    tieless_node.answer("message")
    the_map_counts(page, COUNTED, "the map never drew once its messages answered")
    expect(page.locator("#world .hub").first, "the map drew no network").to_be_visible()
    opened.close()


# What the standing line says of a watch that isn't live (kit/status.ts).
NOT_LIVE = "Not live since"


# A message watch that breaks before it first answers leaves the map drawn
# from its ties, and the line says the map isn't live and why, as it says any
# broken watch, rather than that it is reading or waiting on what passed: the
# server tells it broken until the node answers a watch asked again.
def test_messages_broken_before_they_answer_are_said_broken(
    browser: Browser, slow_talk_served: Served, slow_talk_node: StandIn
) -> None:
    root, _ = slow_talk_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}", SIZES[-1], "dark")
    page = opened.page
    the_map_stands(page, "live")
    asof = page.locator("#asof")
    expect(asof, "the map didn't say it was reading what passed").to_contain_text(READING_TALK)
    cell_opens(page, "TERN01")
    drawer = page.locator("#panel-body")
    expect(drawer, "a cell's drawer didn't say it was reading").to_contain_text(DRAWER_READING)
    slow_talk_node.cut("message")
    the_map_stands(page, "broken")
    expect(asof, "broken messages weren't said as not live").to_contain_text(NOT_LIVE)
    expect(asof, "broken messages were said as read for").not_to_contain_text(READING_TALK)
    expect(asof, "broken messages were said as waited on").not_to_contain_text(WAITING_TALK)
    the_map_counts(page, COUNTED, "the map dropped the realm when its messages broke")
    # The drawer open as they broke says so, as the line does, and one opened since.
    expect(drawer, "a cell's drawer was still reading what broke").to_contain_text(
        DRAWER_BROKEN, timeout=PACE_MS
    )
    talk_opens(page, TIED)
    expect(drawer, "a talk's drawer was still reading what broke").to_contain_text(DRAWER_BROKEN)
    expect(drawer, "a talk's drawer said reading what broke").not_to_contain_text(DRAWER_READING)
    opened.close()


# A map that isn't live reads nothing, whatever its message watch says, so a cell watch breaking
# while the messages are still read leaves the line saying nothing of reading them and the
# drawer open beside it saying it can't; once the cells answer again, neither says so.
def test_a_map_not_live_says_its_messages_unread_alike_in_the_line_and_drawer(
    browser: Browser, slow_talk_served: Served, slow_talk_node: StandIn
) -> None:
    root, _ = slow_talk_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}", SIZES[-1], "dark")
    page = opened.page
    the_map_stands(page, "live")
    asof = page.locator("#asof")
    expect(asof, "the map didn't say it was reading what passed").to_contain_text(READING_TALK)
    cell_opens(page, "TERN01")
    drawer = page.locator("#panel-body")
    expect(drawer, "a cell's drawer didn't say it was reading").to_contain_text(DRAWER_READING)
    slow_talk_node.withhold("cell")
    slow_talk_node.cut("cell")
    the_map_stands(page, "broken")
    expect(asof, "a broken cell watch wasn't said as not live").to_contain_text(NOT_LIVE)
    expect(asof, "a map not live was said reading its messages").not_to_contain_text(READING_TALK)
    expect(drawer, "a drawer read the messages of a map the line says isn't live").to_contain_text(
        DRAWER_BROKEN, timeout=PACE_MS
    )
    expect(drawer, "a drawer said reading and broken at once").not_to_contain_text(DRAWER_READING)
    slow_talk_node.answer("cell")
    the_map_stands(page, "live", timeout=BACK_MS)
    # Past its patience by now or not, the line and the drawer no longer say the map can't read.
    expect(asof, "a map live again was still said not live").not_to_contain_text(NOT_LIVE)
    expect(drawer, "a drawer still couldn't read with the map live again").not_to_contain_text(
        DRAWER_BROKEN, timeout=PACE_MS
    )
    opened.close()


# Messages that answered and then lose their watch, as when the node drops it,
# are said broken while the server watches again, and live once they answer
# again. They were read once, so the line never says it is reading them.
def test_messages_watched_again_after_answering_are_said_broken_then_live(
    browser: Browser, slow_talk_served: Served, slow_talk_node: StandIn
) -> None:
    root, _ = slow_talk_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}", SIZES[-1], "dark")
    page = opened.page
    the_map_stands(page, "live")
    asof = page.locator("#asof")
    slow_talk_node.answer("message")
    expect(asof, "messages that answered were still read for").not_to_contain_text(
        READING_TALK, timeout=PACE_MS
    )
    slow_talk_node.withhold("message")
    slow_talk_node.cut("message")
    the_map_stands(page, "broken")
    expect(asof, "a dropped message watch wasn't said as not live").to_contain_text(NOT_LIVE)
    expect(asof, "messages read once were said as read for again").not_to_contain_text(READING_TALK)
    slow_talk_node.answer("message")
    the_map_stands(page, "live", timeout=BACK_MS)
    expect(asof, "messages back weren't said live").to_contain_text("Live from")
    expect(asof, "messages back were said as read for").not_to_contain_text(READING_TALK)
    opened.close()


# The networks node.json's realm leads, each drawn as a hub, and the one
# branching from another, as a mind map branches.
NETWORKS = ("orchestration.skiff1", "orchestration.tern01", "orchestration.heron1")
BRANCH, BRANCHED_FROM = "orchestration.tern01", "orchestration.skiff1"
# Each cell's box, and the box of the view they're drawn in.
IN_VIEW = """[document.getElementById('map-view'),
  ...document.querySelectorAll('#world circle.cell')]
  .map((e) => e.getBoundingClientRect())
  .map(({ left, right, top, bottom }) => ({ left, right, top, bottom }))"""


# On 14 November 2026 the first live map went on Joel's look list checked
# for its layout alone, and he said of it: "it shows no network at all ...
# no mind map like structure of how things connect ... i click on a thing
# and nothing changes in front of me ... i have to scroll so much." Each of
# those asks is held here at a desk's size, on the realm fitted to its
# window; the talk between cells is held where talk is (the talk test), and
# text too small or too faint by the page checks.
def test_the_map_draws_how_cells_connect_and_answers_a_click_in_one_window(
    mycelium_opened: Opened,
) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    the_map_counts(page, COUNTED, "the map miscounted the realm")
    page.locator("#map-view").focus()
    page.keyboard.press("0")
    settled(page, "the view never stood still after 0")
    for network in NETWORKS:
        hub = page.locator(f'#world .hub[data-key="h:{network}"]')
        expect(hub, f"the map didn't draw the network {network}").to_be_visible()
    branch = page.locator(f'#world .hub[data-key="h:{BRANCH}"]')
    expect(branch, f"{BRANCH} wasn't drawn branching from {BRANCHED_FROM}").to_have_attribute(
        "data-branch-of", BRANCHED_FROM
    )
    expect(page.locator("#world circle.cell"), "the map left cells out").to_have_count(CELLS)
    across = page.evaluate(f"{PAINTED}.across")
    assert across > 0, "the map drew no line across networks, though cells share some"
    view, *cells = page.evaluate(IN_VIEW)
    outside = [
        cell
        for cell in cells
        if cell["left"] < view["left"]
        or cell["right"] > view["right"]
        or cell["top"] < view["top"]
        or cell["bottom"] > view["bottom"]
    ]
    assert not outside, f"0 left {len(outside)} cells outside the view {view}"
    window = page.evaluate(
        "[innerHeight, document.scrollingElement.scrollHeight,"
        " document.getElementById('map-view').getBoundingClientRect().bottom]"
    )
    assert window[1] <= window[0], f"the map's page scrolls: {window[1]} px in {window[0]}"
    assert window[2] <= window[0], f"the map runs {window[2]} px down a {window[0]} px window"
    x, y = aimed(page, '#world circle.cell[data-key="c:TERN03"]', "c:TERN03", "TERN03's click")
    clicked_open(page, x, y, "TERN03")
    expect(
        page.locator('#panel-body a[href^="mycelium:cell/TERN03"][href$="/go"]'),
        "a click on a cell left its drawer shut",
    ).to_be_visible()


# On 15 November 2026 Joel said of the map: "clicking on networks is
# confusing, often the entire line isn't put into view", and "when I select a
# network lane, nodes directly connected to it should be more prominent". The
# skiff's network, opened from the heron's, which leaves it out of view, is
# fitted whole with its branch, clear of its drawer; the cells it joins stay
# strong while the heron's step back. Opened from the whole map instead, the
# whole map's own fit would hold it in view with no network fit at all.
SKIFF_TITLE = "Rig the Skiff for the Season"
SKIFF_JOINS = ("SKIFF1", "TERN01", "TERN02", "GULL01", "TERN03")
SKIFF_LEAVES = ("HERON1", "HERON2")
HERONS = "orchestration.heron1"
HERONS_TITLE = "Chart the Harbour"
# The alpha a cell's marks are drawn at, strong and stepped back (site.css's
# .focused .far is 0.22), with room either side for a mark's own opacity.
STRONG_ALPHA = 0.9
STEPPED_BACK_ALPHA = 0.5
# The view's box, the drawer's and each named cell's, read in one task. A cell
# found in one call and measured in the next can be redrawn between the two,
# and a circle taken out of the page measures all zeros, as on 27 November.
BOXES = """(keys) => [document.getElementById('map-view'), document.getElementById('panel'),
  ...keys.map((key) => document.querySelector(`#world circle.cell[data-key="c:${key}"]`))]
  .map((e) => { if (!e || !e.isConnected) return null; const r = e.getBoundingClientRect();
    return [r.left, r.top, r.right, r.bottom]; })"""
DRAWN = f"(keys) => ({BOXES})(keys).every((box) => box !== null && box[2] > box[0])"
# A health said for one thing: its verdict, then why.
HEALTH_SAID = re.compile(r"^(Well|Watch|Tend): \S")
# The middle of a mark and what a pointer let go there opens, read in one
# task as the map's own release reads it: under elementFromPoint, the
# nearest data-key, else data-mark, copied from view.js's keyUnder. The two
# must agree, or the aim waits on a key the map's release never opens, or
# passes one it doesn't. A mark taken out, drawn with no width or covered
# by another mark is aimed at nowhere. This narrows the gap between reading
# and clicking but doesn't close it: the click is a task of its own, so a
# redraw between the two can still put another mark under the point, and
# clicked_open checks what the click opened.
AIM = """([selector, key]) => { const e = document.querySelector(selector);
  const r = e && e.isConnected ? e.getBoundingClientRect() : null;
  if (!r || !(r.right > r.left && r.bottom > r.top)) return { at: null, under: null };
  const x = (r.left + r.right) / 2; const y = (r.top + r.bottom) / 2;
  const hit = document.elementFromPoint(x, y);
  const under = hit?.closest('[data-key]')?.dataset.key
    || hit?.closest('[data-mark]')?.dataset.mark;
  return { at: [x, y], under: under || null }; }"""
# The wait keeps the last reading it judged, so a wait that times out says
# what it saw rather than what a later read of AIM finds once the map moved.
AIMED = f"""(aim) => {{ const seen = ({AIM})(aim); window.lastAimed = seen;
  return seen.under === aim[1] ? seen.at : null; }}"""


def is_drawn(box: list[float] | None) -> bool:
    """Say whether a box read from the page holds a mark as drawn, with width."""
    return box is not None and box[2] > box[0]


def drawn_boxes(page: Page, cells: list[str], why: str) -> list[list[float]]:
    """Give the view's box, the drawer's and each cell's, once every cell is drawn.

    A cell that never draws, or one redrawn away or to no width between the
    wait and the read, fails by name.
    """
    try:
        page.wait_for_function(DRAWN, arg=cells, timeout=PACE_MS)
    except PlaywrightTimeoutError as undrawn:
        boxes = page.evaluate(BOXES, cells)[2:]
        missing = [cell for cell, box in zip(cells, boxes, strict=True) if not is_drawn(box)]
        message = f"{why}: {missing or cells} undrawn"
        raise AssertionError(message) from undrawn
    view, drawer, *boxes = page.evaluate(BOXES, cells)
    assert view, f"{why}: the map's view went from the page"
    assert drawer, f"{why}: the drawer went from the page"
    gone = [cell for cell, box in zip(cells, boxes, strict=True) if not is_drawn(box)]
    assert not gone, f"{why}: {gone} redrawn away once drawn"
    return [view, drawer, *boxes]


def aimed(page: Page, selector: str, key: str, why: str) -> tuple[float, float]:
    """Give the point a pointer opens the mark keyed key at, once the map opens it there.

    A mark never drawn there fails saying what its middle opened when the wait
    last read it.
    """
    page.evaluate("window.lastAimed = { at: null, under: null }")
    try:
        at = page.wait_for_function(AIMED, arg=[selector, key], timeout=PACE_MS).json_value()
    except PlaywrightTimeoutError as missed:
        seen = page.evaluate("window.lastAimed")
        message = f"{why}: the middle of {selector}, at {seen['at']}, opens {seen['under']}"
        raise AssertionError(message) from missed
    return at[0], at[1]


# The drawer a click opened, by the cell its hash names, kept as the wait
# last read it, as AIMED keeps its aim.
CLICK_OPENED = "(want) => { window.lastOpened = location.hash; return location.hash === want; }"


def clicked_open(page: Page, x: float, y: float, cell: str) -> None:
    """Click at x, y and wait until the drawer it opened is `cell`'s own.

    The aim and the click run as tasks of their own, so a redraw between the
    two can put another mark under the point. A click that opens another
    cell's drawer, or none, fails saying what it opened.
    """
    page.evaluate("window.lastOpened = null")
    page.mouse.click(x, y)
    try:
        page.wait_for_function(CLICK_OPENED, arg=f"#cell={cell}", timeout=PACE_MS)
    except PlaywrightTimeoutError as missed:
        opened = page.evaluate("window.lastOpened") or "nothing"
        message = f"a click aimed at {cell} opened {opened}, not #cell={cell}"
        raise AssertionError(message) from missed


def strongest(page: Page, cell: str) -> float:
    """Say the alpha of the strongest mark a cell is drawn with."""
    return max(float(mark["alpha"] or 0) for mark in marks_of(page, f"c:{cell}"))


def inside(view: list[float], box: list[float]) -> bool:
    """Say whether a box measured as left, top, right and bottom is wholly inside the view's."""
    left, top, right, bottom = box
    return view[0] <= left and right <= view[2] and view[1] <= top and bottom <= view[3]


def test_a_network_opened_is_put_into_view_whole_and_what_it_joins_stands_out(
    mycelium_opened: Opened,
) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    the_map_counts(page, COUNTED, "the map miscounted the realm")
    page.locator("#map-view").focus()
    page.keyboard.press("0")
    settled(page, "0 didn't fit the whole map")
    for cell in SKIFF_LEAVES:
        assert strongest(page, cell) >= STRONG_ALPHA, f"{cell} stepped back with nothing open"
    page.evaluate(f"location.hash = '#net={HERONS}'")
    expect(page.locator("#panel-title"), "the heron's drawer never opened").to_contain_text(
        HERONS_TITLE
    )
    settled(page, "the heron's network never stood still once opened")
    view, _, *joins = drawn_boxes(page, list(SKIFF_JOINS), "opening the heron's left cells")
    out = [cell for cell, box in zip(SKIFF_JOINS, joins, strict=True) if not inside(view, box)]
    assert out, (
        "the heron's network, opened, left every cell of the skiff's in view: opening a "
        "network no longer fits the view to it, or the stand-in's skiff no longer lies outside"
    )
    page.evaluate(f"location.hash = '#net={BRANCHED_FROM}'")
    expect(page.locator("#panel-title"), "the skiff's drawer never opened").to_have_text(
        SKIFF_TITLE
    )
    settled(page, "the skiff's network never stood still once opened")
    view, drawer, *boxes = drawn_boxes(page, list(SKIFF_JOINS), "opening the skiff left cells")
    for cell, (left, top, right, bottom) in zip(SKIFF_JOINS, boxes, strict=True):
        box = [left, top, right, bottom]
        assert inside(view, box), f"opening the skiff left {cell} at {box} outside {view}"
        under = left < drawer[2] and drawer[0] < right and top < drawer[3] and drawer[1] < bottom
        assert not under, f"opening the skiff left {cell} under its drawer at {drawer}"
        assert strongest(page, cell) >= STRONG_ALPHA, f"{cell}, joined to the skiff, stepped back"
    for cell in SKIFF_LEAVES:
        assert strongest(page, cell) <= STEPPED_BACK_ALPHA, (
            f"{cell}, joined to nothing of the skiff's, stood out as strong as its cells"
        )
    hub = page.locator(f'#world .hub[data-key="h:{HERONS}"]')
    expect(hub, "the heron's network stood out beside the skiff's").to_have_class(
        re.compile(r"\bfar\b")
    )
    branch = page.locator(f'#world .hub[data-key="h:{BRANCH}"]')
    expect(branch, "the skiff's branch stepped back").not_to_have_class(re.compile(r"\bfar\b"))


# The same day: "i want to be able to hover over a network and have some small
# bit hover giving me awareness of its purpose without drilling in." Pointing
# at the heron's network says its name, what it is for and how it stands,
# and opens nothing.
def test_a_network_pointed_at_says_what_it_is_for_and_how_it_stands_unopened(
    mycelium_opened: Opened,
) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    peek = page.locator("#peek")
    expect(peek, "a peek stood with nothing pointed at").to_be_hidden()
    # The map taking focus walks to the first thing the feed names, with
    # the machines hidden the skiff's network, and peeks at it in the
    # corner, so only the heron's name in the peek shows the pointer's.
    page.locator("#map-view").focus()
    page.keyboard.press("0")
    settled(page, "0 didn't fit the whole map")
    said = peek.locator("p")
    expect(said.first, "the walk's own peek already named the heron's").not_to_have_text(
        HERONS_TITLE
    )
    before = page.url
    ring = f'#world .hub[data-key="h:{HERONS}"] .m-hub'
    x, y = aimed(page, ring, f"h:{HERONS}", "the heron's network to point at")
    page.mouse.move(x, y)
    expect(said.first, "pointing at the heron's network never peeked at it").to_have_text(
        HERONS_TITLE
    )
    expect(peek, "the pointer's peek was hidden").to_be_visible()
    expect(said, "the peek should say a name, a purpose and a health").to_have_count(3)
    expect(said.nth(1), "the peek said nothing of what it is for").to_have_text(re.compile(r"\S"))
    expect(said.nth(2), "the peek said nothing of how it stands").to_have_text(re.compile(r": \S"))
    assert page.url == before, f"pointing at a network went from {before} to {page.url}"


# The same day: "i need to be able to get an overview at any cell about its
# purpose, what is is doing, it's health at various levels and other stuff.
# this also includes networks, and collections of cells that are celled off
# of a parent." A cell's drawer and a network's each open on its purpose,
# what it is doing and its health, the network's by its own cells, each
# branch and the whole.
def test_a_cell_and_a_network_each_open_on_its_purpose_doing_and_health(
    mycelium_opened: Opened,
) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    glance = page.locator("#panel-body dl.glance").first
    page.evaluate("location.hash = '#cell=TERN01'")
    # A cell's drawer is titled by its window's name, which node.json writes
    # "Mend The Sails" for TERN02 too; what it's doing tells the two apart.
    expect(page.locator("#panel-title"), "TERN01's drawer never opened").to_contain_text(
        "Mend The Sails"
    )
    expect(glance.locator("dt"), "a cell's drawer opened on no glance").to_have_text(
        ["Purpose", "Doing", "Health"]
    )
    told = glance.locator("dd")
    expect(told.nth(1), "the cell's glance missed what it's doing").to_contain_text(
        "Stitch the jib"
    )
    expect(told.nth(0), "the cell's glance said nothing of what it's for").to_have_text(
        re.compile(r"\S")
    )
    expect(told.nth(2), "the cell's glance said no health").to_have_text(HEALTH_SAID)
    # Its turns and their cost are words.ts's to say, wired here by hand.
    expect(told.nth(2), "the cell's sum read as the bill, or went unsaid").to_contain_text(
        "12 turns and $1.25 today at list prices"
    )
    page.evaluate(f"location.hash = '#net={BRANCHED_FROM}'")
    expect(page.locator("#panel-title"), "the skiff's drawer never opened").to_have_text(
        SKIFF_TITLE
    )
    expect(glance.locator("dt"), "a network's drawer opened on no glance").to_have_text(
        ["Purpose", "Doing", "Health"]
    )
    for n, what in ((0, "what it's for"), (1, "what it's doing")):
        said = glance.locator("dd").nth(n)
        expect(said, f"the skiff's glance said nothing of {what}").to_have_text(re.compile(r"\S"))
    levels = glance.locator("dd").nth(2).locator(".row .name")
    expect(levels, "the skiff's health wasn't said by its cells, its branch and all").to_have_text(
        [
            re.compile(r"^Its own \d+ cells?$"),
            re.compile(r", \d+ cells?$"),
            re.compile(r"^All \d+ together$"),
        ]
    )
    glance.locator(f'dd .row[data-go="net={BRANCH}"]').click()
    expect(page, "the branch's health row didn't open the branch").to_have_url(
        re.compile(rf"#net={re.escape(BRANCH)}$")
    )


def test_a_cell_that_moves_is_drawn_moving(mycelium_opened: Opened, mycelium_node: StandIn) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    the_map_counts(page, COUNTED, "the map miscounted the realm")
    mycelium_node.tell("cell", changed=[{"key": "cell:TERN03", "standing": "moving"}])
    the_map_counts(page, "8 cells, 3 moving, 1 stuck", "the moved cell wasn't drawn moving")


# The wall clock set back an hour, as a clock corrected can be. The floor between readings runs
# on the page's own clock, which never steps back, so the map still moves within its pace.
CLOCK_SET_BACK = """() => {
  const wall = Date.now;
  Date.now = () => wall() - 3_600_000;
}"""


def test_a_wall_clock_set_back_leaves_the_map_moving(
    mycelium_opened: Opened, mycelium_node: StandIn
) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    the_map_counts(page, COUNTED, "the map miscounted the realm")
    # The readings first drawn land before the clock moves, so none already timed carries the next.
    page.wait_for_timeout(FLOOR_MS + 500)
    page.evaluate(CLOCK_SET_BACK)
    mycelium_node.tell("cell", changed=[{"key": "cell:TERN03", "standing": "moving"}])
    the_map_counts(
        page, "8 cells, 3 moving, 1 stuck", "a wall clock set back held the map's next reading"
    )


# The two cells node.json names "Mend the Sails": the first moving, the
# second needing Joel.
NAMESAKES = ("TERN01", "TERN02")
NAMESAKES_OWE = f"hasn't answered {ASKER_SHORT}'s question of"


def standing_of(page: Page, cell: str) -> set[str]:
    """Read the classes a cell's marks are painted with, which say how it stands."""
    return {str(mark["cls"]) for mark in marks_of(page, f"c:{cell}")}


def still_owe(page: Page, why: str) -> None:
    """Hold that the question waiting on each of NAMESAKES is still said, age and all."""
    for cell in NAMESAKES:
        assert "m-waits" in standing_of(page, cell), f"{cell} lost its wait {why}"
        page.evaluate(f"location.hash = '#cell={cell}'")
        expect(page.locator("#panel-body"), f"{cell}'s drawer lost its wait {why}").to_contain_text(
            NAMESAKES_OWE
        )


# On 15 November 2026 the live map froze on "reading": two cells sharing a
# title moved, a reading left one's waits unset, working out how long they
# had waited threw, and a bare catch swallowed it, so the page kept its old
# counts and logged nothing. Here a question waits on both NAMESAKES, so
# each move works out its age. A reading that throws now logs, which fails
# the tab; one that's dropped leaves the counts or a cell's marks stale;
# and one that lands on the other cell of the two leaves the wrong marks.
def test_cells_sharing_a_title_that_move_are_drawn_moving(
    browser: Browser, namesakes_served: Served, namesakes_node: StandIn
) -> None:
    root, _ = namesakes_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}", SIZES[-1], "dark")
    try:
        page = opened.page
        first, second = NAMESAKES
        the_map_stands(page, "live")
        the_map_counts(page, COUNTED, "the map miscounted the realm")
        still_owe(page, "before either moved")
        namesakes_node.tell("cell", changed=[{"key": f"cell:{second}", "standing": "moving"}])
        why = f"the map froze as {second}, sharing {first}'s title, moved"
        the_map_counts(page, "8 cells, 3 moving, 1 stuck", why)
        asks = page.locator(f'#world circle.cell[data-key="c:{second}"]')
        expect(asks, f"{second} still needs Joel once moving").not_to_have_attribute(
            "data-asks", ""
        )
        expect(page.locator("#asks-words"), "the map still says one needs Joel").to_have_text("")
        still_owe(page, f"once {second} moved")
        namesakes_node.tell("cell", changed=[{"key": f"cell:{first}", "standing": "quiet"}])
        the_map_counts(page, COUNTED, f"the map froze as {first} went quiet")
        assert "m-quiet" in standing_of(page, first), f"{first} wasn't drawn quiet"
        assert "m-nucleus" in standing_of(page, second), f"{second} stopped being drawn moving"
        still_owe(page, f"once {first} went quiet")
        the_map_stands(page, "live")
    finally:
        opened.close()


@pytest.mark.parametrize(
    ("own_titled_node", "told_as"), OWN_GROUPS.items(), indirect=["own_titled_node"]
)
def test_a_network_titled_as_the_pages_own_group_carries_its_id(
    browser: Browser, own_titled_served: Served, told_as: str
) -> None:
    root, _ = own_titled_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}#net={OWN_TITLED}", SIZES[-1], "dark")
    try:
        page = opened.page
        the_map_stands(page, "live")
        expect(
            page.locator("#panel-title"), "a network titled as the page's own group read as it"
        ).to_have_text(told_as)
    finally:
        opened.close()


# The builders node.json's machine sends its builds to, by name as the map
# draws them under the map, and the one of them that takes none.
BUILDERS = ("b:gull", "b:heron", "b:tern")
IDLE_BUILDER = "gull"
IDLE_SAYS = "Nobody has heard how it stands: it is reached through another, which isn't dialled."
# What the lent builder's mark says under its name, from the fields the feed passes.
LENT_WORDS = "lent · running · 16 builds at once"
# Each mark among the machines, by its key, with its class and its box's corners.
MARKS_DRAWN = """[...document.querySelectorAll('.labels .t-mark')].map((g) => [
  g.dataset.mark, g.getAttribute('class'), getComputedStyle(g.querySelector('.t-box')).rx])"""
# Where each builder's mark stands against the view and against the
# lowest of everything else drawn: every other word on the map, the
# machines' marks and the networks' names among them, each network's
# hub, and each cell.
FOOT_SEEN = """(() => {
  const view = document.querySelector('#map-view').getBoundingClientRect();
  const box = (el) => el.getBoundingClientRect();
  const drawn = '.labels .tag:not(.t-builder), #world g.hub, #world circle.cell';
  const lowest = Math.max(...[...document.querySelectorAll(drawn)].map((g) => box(g).bottom));
  return [...document.querySelectorAll('.labels .t-builder')].map((g) => [
    g.dataset.mark, box(g).top >= lowest, box(g).top >= view.top && box(g).bottom <= view.bottom]);
})()"""


def test_the_builders_stand_under_the_machines_in_a_shape_of_their_own(
    mycelium_opened: Opened,
) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    builders = page.locator(".labels .t-builder")
    expect(builders, "builders were drawn with the machines hidden").to_have_count(0)
    page.locator("#map-view").focus()
    page.keyboard.press("m")
    expect(builders, "m didn't draw the builders").to_have_count(len(BUILDERS))
    marks = page.evaluate(MARKS_DRAWN)
    keys = [key for key, _, _ in marks]
    assert keys[-len(BUILDERS) :] == list(BUILDERS), f"builders not after the machines: {keys}"
    # Under everything the ring draws, and still in view with the whole map.
    page.keyboard.press("0")
    settled(page, "the whole map never stood still")
    for key, under, seen in page.evaluate(FOOT_SEEN):
        assert under, f"{key} stood among the machines or the networks"
        assert seen, f"{key} fell out of the whole map's view"
    for key, look, corner in marks:
        if key in BUILDERS:
            assert corner == "7px", f"{key} isn't a box with rounded corners: {corner}"
            idle = key == f"b:{IDLE_BUILDER}"
            assert ("off" in look.split()) == idle, f"{key} drawn {look}, idle {idle}"
        else:
            assert corner != "7px", f"the machine {key} took a builder's corners"
    # With nothing open, each builder's mark says how it stands under its name.
    expect(
        page.locator('.labels .t-builder[data-mark="b:tern"]'), "a builder's mark misread it"
    ).to_contain_text(LENT_WORDS)
    page.evaluate(f"location.hash = '#builder={IDLE_BUILDER}'")
    expect(page.locator("#panel-title"), "#builder= didn't open its drawer").to_have_text(
        IDLE_BUILDER
    )
    expect(
        page.locator("#panel-body [data-builder-says]"), "the drawer misread the builder"
    ).to_have_text(IDLE_SAYS)
    # Hiding the machines lets go of a builder's drawer, and a builder's
    # link shows them again.
    page.locator("#map-view").focus()
    page.keyboard.press("m")
    expect(builders, "m didn't hide the builders").to_have_count(0)
    expect(page.locator("#panel-title"), "m kept a hidden builder open").not_to_have_text(
        IDLE_BUILDER
    )
    page.evaluate("location.hash = '#builder=heron'")
    expect(page.locator("#panel-title"), "#builder= didn't open heron").to_have_text("heron")
    expect(builders, "#builder= didn't show the builders").to_have_count(len(BUILDERS))


def test_the_keys_dialog_and_find_answer_their_keys(mycelium_opened: Opened) -> None:
    page = mycelium_opened.page
    title, find_line = page.locator("#panel-title"), page.locator("#find-line")
    the_map_stands(page, "live")
    page.locator("#map-view").focus()
    page.keyboard.press("?")
    expect(page.locator("#keys"), "? didn't open the keys").to_be_visible()
    page.keyboard.press("?")
    expect(page.locator("#keys"), "? didn't close the keys").to_be_hidden()
    page.keyboard.press("/")
    expect(page.locator("#find"), "/ didn't open find").to_be_focused()
    # A letter typed into find is find's: m here shows no machines.
    page.keyboard.press("m")
    expect(page.locator("#find"), "m typed into find didn't stay there").to_have_value("m")
    expect(page.locator("#where"), "m typed into find acted").not_to_contain_text("machines")
    # Escape in find's own field closes the line, and the map takes focus.
    page.keyboard.press("Escape")
    expect(find_line, "Escape in find didn't close it").to_be_hidden()
    expect(page.locator("#map-view"), "closing find left focus nowhere").to_be_focused()
    page.keyboard.press("/")
    page.keyboard.type(SOUGHT)
    page.keyboard.press("Enter")
    expect(title, "Return didn't open what was found").to_have_text(SOUGHT_TITLE)
    # Several match the start of its name, and n and N step between them.
    page.keyboard.press("/")
    page.keyboard.type(SOUGHT[:-1])
    page.keyboard.press("Enter")
    expect(title, "Return found nothing").not_to_have_text("")
    first = title.inner_text()
    page.keyboard.press("n")
    expect(title, "n didn't go to the next match").not_to_have_text(first)
    page.keyboard.press("Shift+N")
    expect(title, "N didn't go back to the match before").to_have_text(first)
    # Escape closes the find line and only that, then lets go.
    page.keyboard.press("Escape")
    expect(find_line, "Escape didn't close find first").to_be_hidden()
    expect(title, "the first Escape let go too").to_have_text(first)
    page.keyboard.press("Escape")
    expect(page, "Escape didn't let go of the cell").to_have_url(
        re.compile(r"/mycelium/\?by=quests$")
    )


def test_the_walk_the_tree_and_the_switch_answer_their_keys(mycelium_opened: Opened) -> None:
    page = mycelium_opened.page
    where = page.locator("#where")
    the_map_stands(page, "live")
    page.locator("#map-view").focus()
    # Focus starts the walk somewhere, so Return opens what it reached, and a
    # step with j then opens something else.
    page.keyboard.press("Enter")
    expect(where, "Return didn't open what the walk reached").to_contain_text("Opened")
    opened = where.inner_text()
    page.keyboard.press("j")
    page.keyboard.press("Enter")
    expect(where, "j didn't walk anywhere new").not_to_have_text(opened)
    expect(where, "Return didn't open where j walked").to_contain_text("Opened")
    page.keyboard.press("m")
    expect(where, "m didn't show the machines").to_contain_text("machines are shown")
    page.keyboard.press(".")
    expect(page.locator("#panel-title"), ". didn't open Now").to_have_text("Now")
    items = page.locator("#tree [role=treeitem]")
    items.first.focus()
    page.keyboard.press("j")
    expect(items.nth(1), "j didn't step down the tree").to_be_focused()
    page.keyboard.press("Shift+G")
    expect(items.last, "G didn't go to the tree's last").to_be_focused()
    page.keyboard.press("g")
    expect(items.first, "g didn't go to the tree's first").to_be_focused()
    # h closes an open branch and l opens it again, then steps into it; h
    # steps back out, and Return opens the row the keys are on. The branch is
    # one whose first row is closed, since h on an open row closes it rather
    # than stepping out.
    key = page.evaluate(
        """[...document.querySelectorAll("#tree [role=treeitem][aria-expanded=true]")]
          .find((b) => b.querySelector("[role=treeitem]")
            ?.getAttribute("aria-expanded") !== "true")?.dataset.key ?? null""",
    )
    assert isinstance(key, str), f"no open branch whose first row is closed, but {key!r}"
    branch = page.locator(f'#tree [role=treeitem][data-key="{key}"]')
    branch.focus()
    page.keyboard.press("h")
    expect(branch, "h didn't close the open branch").to_have_attribute("aria-expanded", "false")
    page.keyboard.press("l")
    expect(branch, "l didn't open the closed branch").to_have_attribute("aria-expanded", "true")
    page.keyboard.press("l")
    under = branch.locator("[role=treeitem]").first
    expect(under, "l didn't step into the open branch").to_be_focused()
    page.keyboard.press("h")
    expect(branch, "h didn't step out to the branch above").to_be_focused()
    page.keyboard.press("Enter")
    expect(branch, "Return didn't open the row the keys are on").to_have_attribute(
        "aria-current",
        "true",
    )
    # The switch is in the list of keys, which the head's "?" opens for a finger.
    page.locator(".page-head button.help").click()
    themes = page.locator("#keys .switch button")
    themes.first.focus()
    page.keyboard.press("ArrowLeft")
    expect(themes.last, "the theme switch didn't wrap round").to_be_focused()


# What the view's transform says it shows: where its corner sits and how far in it is.
VIEWED = re.compile(r"translate\((-?[\d.]+),(-?[\d.]+)\) scale\(([\d.]+)\)")

# How far one Shift and a direction moves the map, in pixels, as view.js's PAN.
PANNED = 80


def viewed(page: Page) -> tuple[float, float, float]:
    """Where the map's view stands now, as its world's transform says."""
    transform = page.locator("#world").get_attribute("transform") or ""
    found = VIEWED.fullmatch(transform)
    assert found, f"the map's world is drawn at {transform!r}, no translate and scale"
    x, y, k = found.groups()
    return float(x), float(y), float(k)


# How long the view must read the same to stand still: three polls a fifth of a second apart,
# twice the fit's glide (view.js's GLIDE_MS, 320), so a glide whose first frame is late still
# moves between them.
STILL_POLLS = 3
STILL_POLL_MS = 200


def settled(page: Page, why: str) -> tuple[float, float, float]:
    """Where the view stands once it has stopped moving, as a fit glides there."""
    page.evaluate("window.viewedStill = 0; window.lastViewed = null")
    try:
        page.wait_for_function(
            """(polls) => {
              const now = document.getElementById("world").getAttribute("transform");
              const still = now !== null && now === window.lastViewed;
              window.viewedStill = still ? window.viewedStill + 1 : 0;
              window.lastViewed = now;
              return window.viewedStill >= polls;
            }""",
            arg=STILL_POLLS,
            polling=STILL_POLL_MS,
            timeout=PACE_MS,
        )
    except PlaywrightTimeoutError as moving:
        message = f"{why}: the view never stood still, last at {viewed(page)}"
        raise AssertionError(message) from moving
    return viewed(page)


def stepped_out_past_cells(page: Page) -> float:
    """Fit the map whole, step out until a cell is too small to read, and say the scale."""
    page.locator("#map-view").focus()
    page.keyboard.press("0")
    *_, k = settled(page, "0 didn't fit the whole map")
    while k * CELL_R >= FOLD_PX:
        page.keyboard.press("o")
        *_, further = settled(page, "o didn't step further out")
        assert further < k, f"the map stopped stepping out at a cell {k * CELL_R:.2f} px round"
        k = further
    return k


def pivot(before: tuple[float, float, float], after: tuple[float, float, float]) -> float:
    """Read the height a zoom from `before` to `after` kept in place from how it moved."""
    by = after[2] / before[2]
    return (after[1] - before[1] * by) / (1 - by)


def test_the_view_and_now_answer_their_keys(mycelium_opened: Opened) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    expect(page.locator("#world"), "the map was never drawn").to_have_attribute(
        "transform",
        VIEWED,
    )
    middle = page.evaluate(
        "document.getElementById('world').ownerSVGElement.getBoundingClientRect().height / 2",
    )
    page.locator("#map-view").focus()
    page.keyboard.press("0")
    whole = settled(page, "0 didn't fit the whole map")
    page.keyboard.press("i")
    zoomed = viewed(page)
    assert zoomed[2] > whole[2], f"i didn't zoom in from {whole}: {zoomed}"
    assert pivot(whole, zoomed) == pytest.approx(middle, abs=1), (
        f"i didn't zoom about the view's middle, {middle}: from {whole} to {zoomed}"
    )
    page.keyboard.press("o")
    assert viewed(page) == pytest.approx(whole, abs=0.05), (
        f"o didn't zoom back out to {whole}: {viewed(page)}"
    )
    page.keyboard.press("+")
    assert viewed(page)[2] > whole[2], f"+ didn't zoom in from {whole}: {viewed(page)}"
    page.keyboard.press("0")
    assert settled(page, "0 didn't fit after a zoom") == pytest.approx(whole, abs=0.05), (
        "0 didn't fit the whole map again"
    )
    page.keyboard.press("Shift+L")
    panned = (whole[0] - PANNED, whole[1], whole[2])
    assert viewed(page) == pytest.approx(panned, abs=0.05), (
        f"Shift and l didn't move the map one step from {whole}: {viewed(page)}"
    )
    page.keyboard.press("Shift+J")
    panned = (whole[0] - PANNED, whole[1] - PANNED, whole[2])
    assert viewed(page) == pytest.approx(panned, abs=0.05), (
        f"Shift and j didn't move the map one step down from {whole}: {viewed(page)}"
    )
    page.keyboard.press("0")
    assert settled(page, "0 didn't fit after a pan") == pytest.approx(whole, abs=0.05), (
        "0 didn't fit the map after a pan"
    )
    # Escape closes Now when nothing is open over it, and the drawer with it.
    now = page.locator("#now-control")
    page.keyboard.press(".")
    expect(now, ". didn't open Now").to_have_attribute("aria-expanded", "true")
    page.keyboard.press("Escape")
    expect(now, "Escape didn't close Now").to_have_attribute("aria-expanded", "false")
    expect(page.locator("#where"), "Escape didn't say Now closed").to_have_text("Now is closed.")
    # - climbs from a cell to the network it's in.
    page.keyboard.press("/")
    page.keyboard.type(SOUGHT)
    page.keyboard.press("Enter")
    expect(page.locator("#panel-title"), "find didn't open its cell").to_have_text(SOUGHT_TITLE)
    page.keyboard.press("-")
    expect(page, "- didn't climb to the cell's network").to_have_url(
        re.compile(r"/mycelium/\?by=quests#net=orchestration\.tern01$"),
    )


# The map's width and the drawer's, in pixels: a fit is made for the map's width less the
# drawer's while the drawer is open, and for the whole of it while shut.
WIDTHS = """[document.getElementById("world").ownerSVGElement.getBoundingClientRect().width,
  document.getElementById("panel").offsetWidth]"""


# How far the window narrows under a view moved by hand.
NARROWED_PX = 80


def fitted_about(view: tuple[float, float, float], wide: float) -> float:
    """Say which point of the map a view `wide` pixels across fits in its middle (viewOf)."""
    tx, _, k = view
    return (wide / 2 - tx) / k


def test_a_fit_takes_the_whole_width_until_the_drawer_opens(mycelium_opened: Opened) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    page.locator("#map-view").focus()
    page.keyboard.press("0")
    shut = settled(page, "0 didn't fit the whole map")
    whole, drawer = page.evaluate(WIDTHS)
    middle = fitted_about(shut, whole)
    # Opening Now opens the drawer, and a view following the whole map fits it again clear of
    # it, about the same middle; a gutter kept while shut would put that middle a half a
    # drawer off, and a glide stopped part way would leave it somewhere between.
    page.keyboard.press(".")
    expect(page.locator("#now-control"), ". didn't open Now").to_have_attribute(
        "aria-expanded", "true"
    )
    opened = settled(page, "the map never stood still once Now opened")
    clear = max(whole - drawer, whole / 2)
    assert fitted_about(opened, clear) == pytest.approx(middle, abs=1), (
        f"shut, the map was fitted about {middle} across {whole} px, and open about "
        f"{fitted_about(opened, clear)} across the {clear} px the drawer leaves"
    )
    assert opened[2] <= shut[2], f"the map grew from {shut} as the drawer took room: {opened}"
    page.keyboard.press(".")
    expect(page.locator("#now-control"), ". didn't close Now").to_have_attribute(
        "aria-expanded", "false"
    )
    assert settled(page, "the map never stood still once Now shut") == pytest.approx(
        shut, abs=0.05
    ), "shutting the drawer didn't fit the map across the whole width again"
    # Moved by hand, the view keeps its middle through a resize by the map's own change in
    # width, the drawer open or not: measured by the room the drawer leaves, it would jump
    # half a drawer the first resize after the drawer opened.
    # Unmoved, the view would follow the whole map and fit it afresh, which can shift it the same
    # way, so the pan is checked to have landed.
    page.keyboard.press("Shift+ArrowLeft")
    moved = settled(page, "the map never stood still once moved")
    assert moved == pytest.approx((shut[0] + PANNED, shut[1], shut[2]), abs=0.05), (
        f"Shift+Left didn't pan the map {PANNED} px from {shut}: {moved}"
    )
    page.keyboard.press(".")
    expect(page.locator("#now-control"), ". didn't open Now again").to_have_attribute(
        "aria-expanded", "true"
    )
    held = settled(page, "the moved map never stood still once Now opened")
    width, height = SIZES[-1]
    page.set_viewport_size({"width": width - NARROWED_PX, "height": height})
    resized = settled(page, "the moved map never stood still once the window narrowed")
    narrowed, _ = page.evaluate(WIDTHS)
    assert resized[0] - held[0] == pytest.approx((narrowed - whole) / 2, abs=1), (
        f"the map narrowed from {whole} to {narrowed} px with the drawer open, and the view "
        f"moved from {held} to {resized}, not by half that"
    )


# Node.json's cells that need the reader, as Now lists them: the one asking
# something, then the one stuck. Node.json lists them in that order too, so
# waits.test.ts is what proves the order; this proves the page follows it.
NEEDING = ("TERN02", "HERON1")
# The machine the last of them runs on, in node.json, which its link names.
NEEDING_ON = "osprey"
NEEDING_SAID = ("One needs you:", "One is stuck:")
# The first line after Now's heading, and the next line over a list.
NOW_LEADS = """(() => {
  const first = document.getElementById("panel-title").nextElementSibling;
  const next = first.nextElementSibling.nextElementSibling;
  return [first.textContent, next.textContent];
})()"""
# Holds a click on a link to the Launcher, saying where it went, since a
# test browser has nothing to open it with.
TALK_HELD = """document.addEventListener("click", (event) => {
  const link = event.target.closest?.('a[href^="mycelium:"]');
  if (!link) return;
  event.preventDefault();
  window.talkedTo = link.getAttribute("href");
  window.talks = (window.talks || 0) + 1;
}, true)"""


def test_now_leads_with_who_needs_you_and_a_and_t_reach_them(mycelium_opened: Opened) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    page.locator("#map-view").focus()
    page.keyboard.press(".")
    body = page.locator("#panel-body")
    expect(body, "Now never said who needs you").to_contain_text(NEEDING_SAID[0])
    led = page.evaluate(NOW_LEADS)
    assert led == list(NEEDING_SAID), f"Now didn't lead with who needs you: {led}"
    for n, each in enumerate(NEEDING):
        rows = body.locator("ul.rows").nth(n).locator("[data-go]")
        expect(rows, f"Now's list under {NEEDING_SAID[n]} misread").to_have_count(1)
        expect(rows, f"Now's list under {NEEDING_SAID[n]} misread").to_have_attribute(
            "data-go", f"cell={each}"
        )
    # a steps through them in Now's order; t talks to the one open, which
    # by then is no longer the first, and a goes round to the first again.
    for each in NEEDING:
        page.keyboard.press("a")
        expect(page, f"a didn't open {each}").to_have_url(re.compile(rf"#cell={each}$"))
    page.evaluate(TALK_HELD)
    page.keyboard.press("t")
    talked = page.evaluate("window.talkedTo")
    assert talked == f"mycelium:cell/{NEEDING[-1]}@{NEEDING_ON}", (
        f"t talked to {talked}, not the open cell on its machine"
    )
    page.keyboard.press("a")
    expect(page, "a didn't go round to the first").to_have_url(re.compile(rf"#cell={NEEDING[0]}$"))
    # A receptor is a cell the Launcher can't talk to, and t says so.
    page.evaluate(f"location.hash = '#cell={FED_RECEPTOR}'")
    expect(page.locator("#panel-title"), "the receptor's drawer never opened").to_contain_text(
        FED_RECEPTOR_TITLE
    )
    page.locator("#map-view").focus()
    page.keyboard.press("t")
    expect(page.locator("#where"), "t on a receptor didn't say it can't talk").to_contain_text(
        "The Launcher can't talk to"
    )
    # Nor has it a window, and g says so.
    page.keyboard.press("g")
    expect(page.locator("#where"), "g on a receptor didn't say it has no window").to_contain_text(
        "There is no window to go to for"
    )
    page.keyboard.press("Escape")
    expect(page, "Escape didn't let the cell go").not_to_have_url(re.compile("#cell="))
    page.keyboard.press("t")
    expect(page.locator("#where"), "t with no cell open didn't say so").to_have_text(
        "No cell is open to talk to; a opens the next that needs you."
    )
    page.keyboard.press("g")
    expect(page.locator("#where"), "g with no cell open didn't say so").to_have_text(
        "No cell is open to go to; a opens the next that needs you."
    )


# A cell named the ways another page or a notice names it, each with what
# may follow its address: its whole link, its address on its machine, and
# its link as a page escapes it into the hash.
NAMED = (
    f"mycelium:cell/{NEEDING[-1]}@{NEEDING_ON}#notice:4",
    f"{NEEDING[-1]}@{NEEDING_ON}",
    f"mycelium%3Acell%2F{NEEDING[-1]}%40{NEEDING_ON}%2Fgo",
)


def test_a_cell_opens_by_its_whole_link_as_its_address(mycelium_opened: Opened) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    talk = page.locator('#panel-body a[href^="mycelium:cell/"]:not([data-go-to])')
    for named in NAMED:
        page.evaluate("location.hash = ''")
        expect(talk, "the last cell's drawer stayed open").to_have_count(0)
        page.evaluate(f"location.hash = '#cell={named}'")
        expect(talk, f"#cell={named} didn't open its cell's drawer").to_have_attribute(
            "href", f"mycelium:cell/{NEEDING[-1]}@{NEEDING_ON}"
        )
        expect(page, f"#cell={named} wasn't said as its address").to_have_url(
            re.compile(f"#cell={NEEDING[-1]}$")
        )
    # A stray % typed by hand names nothing, and the map still answers after it.
    page.evaluate("location.hash = '#cell=%E0%A4%A'")
    expect(talk, "a stray % opened a cell").to_have_count(0)
    page.evaluate(f"location.hash = '#cell={NAMED[1]}'")
    expect(talk, "the map stopped answering after a stray %").to_have_count(1)


# What node.json's TERN02 asks, whole, a paragraph a line, where its `asks`
# holds only the last; and where its Go to It goes, on the machine it runs on.
ASKED_WHOLE = (
    (
        "The waxed thread holds in salt but stiffens in the cold.\n"
        "The plain runs smoother and wears sooner."
    ),
    "Which thread: the waxed or the plain?",
)
GONE_TO = f"mycelium:cell/{NEEDING[0]}@kestrel/go"
# The drawer's first act, past its way back: the first link or button after it.
FIRST_ACT = """(() => {
  const act = document.querySelector("#panel-body a, #panel-body button:not(.back)");
  return [act?.textContent, act?.getAttribute("href")];
})()"""
# Whether the question comes after Go to It, each of its paragraphs' line
# breaks, which to_have_text folds away, and whether its lines keep their
# indentation, as pre-wrap sets them.
ASKED_SHAPE = """(() => {
  const body = document.querySelector("#panel-body");
  const go = body.querySelector("a[data-go-to]");
  const asked = body.querySelector(".asked");
  const after = !!go && !!asked
    && !!(go.compareDocumentPosition(asked) & Node.DOCUMENT_POSITION_FOLLOWING);
  const paragraphs = [...body.querySelectorAll(".asked p")];
  return [
    after,
    paragraphs.map((p) => p.querySelectorAll("br").length),
    paragraphs.map((p) => getComputedStyle(p).whiteSpace),
  ];
})()"""


def test_a_cell_that_needs_you_leads_with_its_question_whole_and_go_to_it(
    mycelium_opened: Opened,
) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    page.evaluate(f"location.hash = '#cell={NEEDING[0]}'")
    body = page.locator("#panel-body")
    expect(body.locator("#panel-title"), "the asking cell's drawer never opened").to_be_visible()
    # Its words, whitespace folded: ASKED_SHAPE counts its line breaks.
    expect(body.locator(".asked p"), "its question wasn't said whole").to_have_text(
        list(ASKED_WHOLE), use_inner_text=True
    )
    first = page.evaluate(FIRST_ACT)
    assert first == ["Go to It", GONE_TO], f"the drawer's first act was {first}"
    shape = page.evaluate(ASKED_SHAPE)
    breaks = [paragraph.count("\n") for paragraph in ASKED_WHOLE]
    kept = ["pre-wrap"] * len(ASKED_WHOLE)
    assert shape == [True, breaks, kept], f"after Go to It, its breaks and spaces were {shape}"
    # g goes there as the link does, and t still talks rather than goes.
    page.evaluate(TALK_HELD)
    page.locator("#map-view").focus()
    page.keyboard.press("g")
    gone = page.evaluate("window.talkedTo")
    assert gone == GONE_TO, f"g went to {gone}"
    page.keyboard.press("t")
    talked = page.evaluate("window.talkedTo")
    assert talked == f"mycelium:cell/{NEEDING[0]}@kestrel", f"t talked to {talked}"
    # The tree's g is the tree's alone: it goes to its first row, and the
    # page's g never also answers it. . lets the cell go to show the tree,
    # so with no cell open the page's g would only refuse, saying so in the
    # status line a screen reader reads out over the tree's own step.
    talks = page.evaluate("window.talks")
    page.locator("#panel-title").press(".")
    items = page.locator("#tree [role=treeitem]")
    items.last.focus()
    page.keyboard.press("g")
    expect(items.first, "g didn't go to the tree's first").to_be_focused()
    expect(page.locator("#where"), "the page's g answered the tree's").not_to_contain_text(
        "No cell is open to go to"
    )
    after = page.evaluate("window.talks")
    assert after == talks, f"the tree's g opened a link: {after} links, not {talks}"


# What new work's line hands the Launcher, said back once the line closes,
# and what it ends with.
HANDED = "Sent to the Launcher's Start New Work"
HANDED_END = (
    "; nothing starts until you press Return there."
    " If it didn't open, wait a moment, then s brings the words back."
)
# What the map says when the machine the open line names leaves before Return.
LEFT_OSPREY = (
    "osprey has left the map, so the work won't start there;"
    " Return starts it where new work starts."
)
# Where a box lies on the page, scrolled or not: left, top, width, height.
PLACED = """(selector) => {
  const r = document.querySelector(selector).getBoundingClientRect();
  return [r.left + scrollX, r.top + scrollY, r.width, r.height];
}"""
# Whether the drawer has slid all the way in, on a page it fills.
SLID_IN = "() => document.getElementById('panel').getBoundingClientRect().left === 0"
# How far apart the middles of new work's drawn parts sit, up and down,
# which one row keeps near nothing, to within ONE_ROW_PX.
ONE_ROW_PX = 2
ROW_APART = """(() => {
  const middles = [...document.querySelectorAll("#sprout-line > *")]
    .map((e) => e.getBoundingClientRect())
    .filter((r) => r.width > 1 && r.height > 1)
    .map((r) => r.top + r.height / 2);
  return Math.max(...middles) - Math.min(...middles);
})()"""
# Gives the offered cell a name as long as an agent might write.
LONG_NAMED = """document.getElementById("sprout-from-words").textContent =
  "From " + "A Long Cell Name An Agent Wrote ".repeat(3)"""
# What the page says once the line has left letters off.
FULL_WORDS = "The line holds 1000 letters; any past that were left off."
# What the page says to Return with no words, and to Escape on the line.
NO_WORDS = "Say what the new work is first; the Launcher needs its words."
CLOSED_WORDS = "New work closed; nothing was handed on."
# Whether a repeat of the key whose code it's given, pressed now in new
# work's field, is held off: a function, so evaluate hands it the code.
REPEAT_HELD = """(code) => {
  const e = new KeyboardEvent("keydown", {
    code, repeat: true, bubbles: true, cancelable: true,
  });
  document.getElementById("sprout").dispatchEvent(e);
  return e.defaultPrevented;
}"""
# Where the field's chosen words start and end.
CHOSEN = """(() => {
  const f = document.getElementById("sprout");
  return [f.selectionStart, f.selectionEnd];
})()"""


def test_s_hands_new_work_to_the_launcher_in_its_own_words(mycelium_opened: Opened) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    page.evaluate(TALK_HELD)
    line = page.locator("#sprout-line")
    # With no cell open, s hands the words alone, and Return with none
    # hands nothing at all.
    page.locator("#map-view").focus()
    page.keyboard.press("s")
    expect(line, "s didn't open new work's line").to_be_visible()
    expect(page.locator("#trail"), "the trail stood beside the line").to_be_hidden()
    expect(page.locator("#sprout-from-line"), "a cell was offered with none open").to_be_hidden()
    page.keyboard.press("Enter")
    assert page.evaluate("window.talkedTo") is None, "Return with no words handed something on"
    expect(page.locator("#where"), "Return with no words wasn't said").to_have_text(NO_WORDS)
    page.keyboard.type("tidy the rows & more")
    page.keyboard.press("Enter")
    handed = page.evaluate("window.talkedTo")
    assert handed == "mycelium:sprout?words=tidy%20the%20rows%20%26%20more", f"s handed {handed}"
    expect(line, "the line stayed open once it handed the work on").to_be_hidden()
    expect(page.locator("#where"), "the hand-off wasn't said").to_have_text(HANDED + HANDED_END)
    # The control beside Now opens and closes the line, and says which.
    control = page.locator("#sprout-control")
    control.click()
    expect(line, "New Work didn't open the line").to_be_visible()
    expect(control, "New Work didn't say it's open").to_have_attribute("aria-expanded", "true")
    control.click()
    expect(line, "New Work didn't close the line").to_be_hidden()
    expect(control, "New Work didn't say it's shut").to_have_attribute("aria-expanded", "false")


def test_new_work_from_a_cell_takes_its_address_until_unticked(mycelium_opened: Opened) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    page.evaluate(TALK_HELD)
    # From a cell's drawer, its address goes with the words, though the
    # line was opened on the whole map, and a tick lets it go.
    page.locator("#map-view").focus()
    page.keyboard.press("s")
    expect(page.locator("#sprout"), "the line's field has no cap").to_have_attribute(
        "maxlength", "1000"
    )
    page.locator("#map-view").focus()
    page.keyboard.press("a")
    expect(page, "a didn't open a cell").to_have_url(re.compile(rf"#cell={NEEDING[0]}$"))
    drawer = page.locator("#panel-body").get_by_role("button", name="Start New Work From It")
    drawer.click()
    offered = page.locator("#sprout-from-words")
    expect(offered, "the drawer's cell wasn't offered on the open line").to_be_visible()
    short = offered.inner_text().removeprefix("From ")
    page.keyboard.type("follow up")
    page.keyboard.press("Enter")
    handed = page.evaluate("window.talkedTo")
    want = f"mycelium:sprout?words=follow%20up&from={NEEDING[0]}"
    assert handed == want, f"the drawer handed {handed}, not {want}"
    expect(page.locator("#where"), "the hand-off didn't name its cell").to_have_text(
        f"{HANDED}, from {short}{HANDED_END}"
    )
    expect(drawer, "the keys didn't go back to the drawer's button").to_be_focused()
    # The words handed on come back chosen, so Return hands them again.
    drawer.click()
    expect(page.locator("#sprout"), "the handed words didn't come back").to_have_value("follow up")
    assert page.evaluate(CHOSEN) == [0, 9], "the handed words came back unchosen"
    page.keyboard.press("Escape")
    expect(drawer, "Escape didn't give the keys back to the drawer").to_be_focused()
    page.locator("#map-view").focus()
    page.keyboard.press("s")
    expect(page.locator("#sprout-from-line"), "s didn't offer the open cell").to_be_visible()
    expect(page.locator("#sprout"), "Escape kept the words it let go of").to_have_value("")
    page.locator("#sprout-from").uncheck()
    # s again while the line is open only takes the keys back, the tick
    # still cleared.
    page.locator("#map-view").focus()
    page.keyboard.press("s")
    expect(page.locator("#sprout"), "s didn't take the keys back to the line").to_be_focused()
    expect(page.locator("#sprout-from"), "s again ticked the cell back").not_to_be_checked()
    page.locator("#sprout").fill("on its own")
    page.locator("#sprout").press("Enter")
    handed = page.evaluate("window.talkedTo")
    assert handed == "mycelium:sprout?words=on%20its%20own", f"the cleared tick handed {handed}"


def test_escape_closes_only_new_works_line(mycelium_opened: Opened) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    page.evaluate(TALK_HELD)
    line = page.locator("#sprout-line")
    # Escape on the line's button, or on the map while it's open, closes
    # only the line: the cell stays open.
    page.locator("#map-view").focus()
    page.keyboard.press("a")
    expect(page, "a didn't open a cell").to_have_url(re.compile(rf"#cell={NEEDING[0]}$"))
    page.keyboard.press("s")
    page.locator(".sprout-go").focus()
    page.keyboard.press("Escape")
    expect(line, "Escape on the button didn't close the line").to_be_hidden()
    expect(page, "Escape on the button let the cell go").to_have_url(re.compile("#cell="))
    expect(page.locator("#map-view"), "the keys didn't go back to the map").to_be_focused()
    page.keyboard.press("s")
    page.locator("#map-view").focus()
    page.keyboard.press("Escape")
    expect(line, "Escape on the map didn't close the line").to_be_hidden()
    expect(page, "Escape closing the line let the cell go").to_have_url(re.compile("#cell="))
    # Escape closes the line and hands nothing; a receptor is never
    # offered as the cell work starts from.
    page.evaluate(f"location.hash = '#cell={FED_RECEPTOR}'")
    expect(page.locator("#panel-title"), "the receptor's drawer never opened").to_contain_text(
        FED_RECEPTOR_TITLE
    )
    page.locator("#map-view").focus()
    page.keyboard.press("s")
    expect(line, "s on a receptor didn't open the line").to_be_visible()
    expect(page.locator("#sprout-from-line"), "a receptor was offered").to_be_hidden()
    page.keyboard.type("not this")
    page.keyboard.press("Escape")
    expect(line, "Escape didn't close new work's line").to_be_hidden()
    expect(page.locator("#where"), "Escape's close wasn't said").to_have_text(CLOSED_WORDS)
    expect(page.locator("#trail"), "the trail didn't come back").to_be_visible()
    assert page.evaluate("window.talkedTo") is None, "Escape handed the words on"
    # Opened by the control, Escape gives the keys back to it.
    control = page.locator("#sprout-control")
    control.click()
    page.keyboard.press("Escape")
    expect(control, "the keys didn't go back to New Work").to_be_focused()


def test_find_and_new_work_never_stand_together(mycelium_opened: Opened) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    line, finding, trail = (page.locator(f"#{e}") for e in ("sprout-line", "find-line", "trail"))
    page.locator("#map-view").focus()
    page.keyboard.press("s")
    expect(line, "s didn't open new work's line").to_be_visible()
    page.locator("#map-view").focus()
    page.keyboard.press("/")
    expect(finding, "/ didn't open find").to_be_visible()
    expect(line, "find stood beside new work").to_be_hidden()
    expect(trail, "the trail stood beside find").to_be_hidden()
    page.locator("#map-view").focus()
    page.keyboard.press("s")
    expect(line, "s didn't open new work over find").to_be_visible()
    expect(finding, "new work stood beside find").to_be_hidden()
    expect(trail, "the trail stood beside new work").to_be_hidden()


def sent_again(page: Page, want: str) -> None:
    """Open new work's line from the map and send its kept words again, as `want`."""
    page.evaluate("window.talkedTo = null")
    page.locator("#map-view").focus()
    page.keyboard.press("s")
    page.keyboard.press("Enter")
    handed = page.evaluate("window.talkedTo")
    assert handed == want, f"sent again as {handed}, not {want}"


def sent_as(page: Page, words: str, want: str) -> None:
    """Write `words` over new work's open line and send them, as `want`."""
    page.locator("#sprout").fill(words)
    page.locator("#sprout").press("Enter")
    handed = page.evaluate("window.talkedTo")
    assert handed == want, f"{words} was sent as {handed}, not {want}"


def test_new_work_sends_again_from_the_cell_it_went_from(mycelium_opened: Opened) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    page.evaluate(TALK_HELD)
    field, tick = page.locator("#sprout"), page.locator("#sprout-from")
    drawer = page.locator("#panel-body").get_by_role("button", name="Start New Work From It")

    # Words sent again go from the cell they went from, whatever is open,
    # and the tick names that cell's address where it can be seen.
    page.evaluate(f"location.hash = '#cell={NEEDING[0]}'")
    drawer.click()
    expect(page.locator("#sprout-from-line"), "the tick hid the address").to_have_attribute(
        "title", re.compile(rf"\({NEEDING[0]}\)$")
    )
    page.keyboard.type("first")
    page.keyboard.press("Enter")
    page.evaluate(f"location.hash = '#cell={NEEDING[1]}'")
    expect(page, "the second cell didn't open").to_have_url(re.compile(rf"#cell={NEEDING[1]}$"))
    sent_again(page, f"mycelium:sprout?words=first&from={NEEDING[0]}")
    # New words over kept ones are new work, from the cell open now.
    page.locator("#map-view").focus()
    page.keyboard.press("s")
    expect(field, "the handed words didn't come back").to_have_value("first")
    page.keyboard.type("second")
    page.keyboard.press("Enter")
    handed = page.evaluate("window.talkedTo")
    assert handed == f"mycelium:sprout?words=second&from={NEEDING[1]}", f"new words: {handed}"
    # A drawer's button on its own cell's open line ticks it back.
    drawer.click()
    page.keyboard.press("Escape")
    drawer.click()
    tick.uncheck()
    drawer.click()
    expect(tick, "the drawer's button left its own cell unticked").to_be_checked()


def test_new_works_kept_words_keep_a_cleared_tick_and_let_a_gone_cell_go(
    mycelium_opened: Opened, mycelium_node: StandIn
) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    page.evaluate(TALK_HELD)
    field, tick = page.locator("#sprout"), page.locator("#sprout-from")
    drawer = page.locator("#panel-body").get_by_role("button", name="Start New Work From It")
    page.evaluate(f"location.hash = '#cell={NEEDING[1]}'")
    drawer.click()
    # A tick cleared on kept words stays cleared as new words go over them.
    page.keyboard.type("third")
    field.press("Enter")
    sent_again(page, f"mycelium:sprout?words=third&from={NEEDING[1]}")
    page.locator("#map-view").focus()
    page.keyboard.press("s")
    tick.uncheck()
    field.press_sequentially("x")
    expect(tick, "typing over kept words ticked a cleared cell back").not_to_be_checked()
    page.keyboard.press("Escape")
    drawer.click()
    # Words sent from no cell go again from none, though a cell is open.
    page.keyboard.type("bare")
    tick.uncheck()
    field.press("Enter")
    sent_again(page, "mycelium:sprout?words=bare")
    page.locator("#map-view").focus()
    page.keyboard.press("s")
    expect(page.locator("#sprout-from-line"), "a cell came back unasked").to_be_hidden()
    page.keyboard.press("Escape")
    # Kept words whose cell has left the map go again from the cell open now.
    drawer.click()
    page.keyboard.type("last")
    page.keyboard.press("Enter")
    page.evaluate(f"location.hash = '#cell={NEEDING[0]}'")
    expect(page, "the first cell didn't open").to_have_url(re.compile(rf"#cell={NEEDING[0]}$"))
    mycelium_node.tell("cell", gone=[f"cell:{NEEDING[1]}"])
    the_map_counts(page, "7 cells, 2 moving", "the gone cell was still counted")
    sent_again(page, f"mycelium:sprout?words=last&from={NEEDING[0]}")


def test_new_works_line_holds_its_keys(mycelium_opened: Opened) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    field = page.locator("#sprout")
    # A held s opens the line once, its repeats typing nothing, and once
    # it comes up, even off the line, keys held in the field repeat.
    page.locator("#map-view").focus()
    for _ in range(3):
        page.keyboard.down("s")
    expect(field, "a held s typed into the line").to_have_value("")
    assert page.evaluate(REPEAT_HELD, "KeyS"), "a held s's repeat wasn't held off"
    # Another key coming up leaves it held; its own, even off the line,
    # lets it go.
    page.keyboard.down("Shift")
    page.keyboard.up("Shift")
    assert page.evaluate(REPEAT_HELD, "KeyS"), "another key coming up let a held s go"
    page.locator("#map-view").focus()
    page.keyboard.up("s")
    field.focus()
    page.keyboard.down("s")
    page.keyboard.down("s")
    page.keyboard.up("s")
    expect(field, "s coming up off the line didn't let it go").to_have_value("ss")
    field.fill("")
    # A key still held as the page gets the keys back, its press unheard,
    # repeats nowhere.
    page.locator("#map-view").focus()
    page.keyboard.press("Escape")
    page.keyboard.down("s")
    page.evaluate("window.dispatchEvent(new Event('blur'))")
    page.keyboard.down("s")
    expect(field, "a key held as the keys came back typed").to_have_value("")
    page.keyboard.up("s")
    field.focus()
    page.keyboard.down("x")
    page.keyboard.down("x")
    page.keyboard.up("x")
    expect(field, "a key held in the line didn't repeat").to_have_value("xx")
    # The cap is said only when something was left off.
    field.fill("x" * 1000)
    expect(page.locator("#where"), "the cap was said with nothing left off").not_to_have_text(
        FULL_WORDS
    )
    page.keyboard.press("y")
    expect(page.locator("#where"), "a letter left off wasn't said").to_have_text(FULL_WORDS)
    # On the line's own button, / leaves the words be.
    page.locator(".sprout-go").focus()
    page.keyboard.press("/")
    expect(page.locator("#find-line"), "/ on the line's button opened find").to_be_hidden()
    expect(field, "a key on the line's button let the words go").to_have_value("x" * 1000)
    field.focus()
    # Opened from find, which the line hides, Escape gives the keys to
    # the map.
    page.keyboard.press("Escape")
    page.locator("#map-view").focus()
    page.keyboard.press("/")
    page.evaluate("document.getElementById('sprout-control').click()")
    expect(field, "New Work didn't take the keys from find").to_be_focused()
    page.keyboard.press("Escape")
    expect(page.locator("#map-view"), "the keys went to the hidden find").to_be_focused()


def test_a_held_return_sends_new_work_once(mycelium_opened: Opened) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    page.evaluate(TALK_HELD)
    before = page.url
    # Its repeats land on the map once the line closes, and neither reopen
    # the line nor open anything over what was said, though the last
    # letter, rolled over, comes up under it.
    page.locator("#map-view").focus()
    page.keyboard.press("s")
    page.keyboard.type("onc")
    page.keyboard.down("e")
    page.keyboard.down("Enter")
    page.keyboard.up("e")
    for _ in range(3):
        page.keyboard.down("Enter")
    page.keyboard.up("Enter")
    assert page.evaluate("window.talks") == 1, "a held Return sent more than once"
    handed = page.evaluate("window.talkedTo")
    assert handed == "mycelium:sprout?words=once", f"a held Return sent {handed}"
    expect(page.locator("#sprout-line"), "a held Return reopened the line").to_be_hidden()
    expect(page.locator("#where"), "a held Return said over the send").to_have_text(
        re.compile(r"^Sent to the Launcher's Start New Work;")
    )
    expect(page, "a held Return opened what the map points at").to_have_url(before)
    # On a drawer's button it opens the line, and sends nothing.
    page.evaluate(f"location.hash = '#cell={NEEDING[0]}'")
    page.locator("#panel-body").get_by_role("button", name="Start New Work From It").focus()
    for _ in range(3):
        page.keyboard.down("Enter")
    page.keyboard.up("Enter")
    expect(page.locator("#sprout"), "a drawer's button didn't open the line").to_be_focused()
    assert page.evaluate("window.talks") == 1, "a held Return on a drawer's button sent"


def test_a_held_escape_or_new_work_closes_the_line_once(mycelium_opened: Opened) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    line, control = page.locator("#sprout-line"), page.locator("#sprout-control")
    page.evaluate(f"location.hash = '#cell={NEEDING[0]}'")
    opened = re.compile(rf"#cell={NEEDING[0]}$")
    expect(page, "the cell didn't open").to_have_url(opened)
    # A held Escape closes the line and lets go of nothing more.
    page.locator("#map-view").focus()
    page.keyboard.press("s")
    for _ in range(3):
        page.keyboard.down("Escape")
    page.keyboard.up("Escape")
    expect(line, "a held Escape left the line open").to_be_hidden()
    expect(page, "a held Escape let go of the open cell").to_have_url(opened)
    # A held Return on New Work, which opened the line, closes it for good.
    control.click()
    expect(line, "New Work didn't open the line").to_be_visible()
    control.focus()
    for _ in range(3):
        page.keyboard.down("Enter")
    page.keyboard.up("Enter")
    expect(line, "a held Return on New Work opened the line again").to_be_hidden()


@pytest.mark.parametrize("width", [SIZES[0][0], 560, 700, 780, 900])
def test_new_works_line_holds_one_row_over_a_full_drawer(
    browser: Browser, mycelium_served: Served, width: int
) -> None:
    root, _ = mycelium_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}", (width, SIZES[0][1]), "dark")
    try:
        page = opened.page
        the_map_stands(page, "live")
        page.locator("#map-view").focus()
        page.keyboard.press("a")
        expect(page, "a didn't open a cell").to_have_url(re.compile(rf"#cell={NEEDING[0]}$"))
        # Measured once the drawer has slid in and shows its button, as
        # the click would scroll it there.
        page.wait_for_function(SLID_IN)
        start = page.locator("#panel-body").get_by_role("button", name="Start New Work From It")
        start.scroll_into_view_if_needed()
        was = [page.evaluate(PLACED, s) for s in ("#map", "#panel-body")]
        start.click()
        expect(page.locator("#sprout-from-words"), "the open cell wasn't offered").to_be_visible()
        # An agent names its cell at any length.
        page.evaluate(LONG_NAMED)
        # Wherever the drawer takes the page's width, the line says less
        # as it needs and holds one row, so it neither covers the drawer
        # nor moves it or the map.
        go = page.locator(".sprout-go")
        expect(go, "the button lost its whole name").to_have_accessible_name(
            "Start It in the Launcher"
        )
        if width == SIZES[0][0]:
            expect(go, "the button kept its long words").to_have_text("Start", use_inner_text=True)
        _, top, _, tall = page.evaluate(PLACED, "#sprout-line")
        # The drawer scrolls, so its edge, not its words, is where it shows.
        _, edge, _, _ = page.evaluate(PLACED, "#panel")
        apart = page.evaluate(ROW_APART)
        assert apart <= ONE_ROW_PX, (
            f"the line's parts sit {apart} px apart, so it took more than a row"
        )
        assert top + tall - 1 <= edge, f"the line, to {top + tall}, covers the drawer from {edge}"
        now = [page.evaluate(PLACED, s) for s in ("#map", "#panel-body")]
        assert now == was, f"the line moved the map or the drawer: {was} to {now}"
    finally:
        opened.close()


def test_the_map_reaches_every_cell(browser: Browser, mycelium_served: Served) -> None:
    root, _ = mycelium_served
    said = reach(browser, root)
    assert said["cells"] == CELLS, f"the map judged {said['cells']} of node.json's {CELLS} cells"
    assert said["failures"] == [], f"the map misses {said['failures']}"


def test_the_map_reaches_every_cell_of_ten_thousand(browser: Browser, twin_served: Served) -> None:
    root, _ = twin_served
    said = reach(browser, root, TWIN_MS)
    judged = TWIN_CELLS + TWIN_RECEPTORS
    assert said["cells"] == judged, f"the map judged {said['cells']} of {judged} cells"
    assert said["failures"] == [], f"the map misses {said['failures'][:5]} of {said['count']}"


def test_the_map_says_which_cells_saying_little_it_can_name_or_group(
    browser: Browser, unsaid_served: Served
) -> None:
    root, _ = unsaid_served
    said = reach(browser, root)
    assert said["cells"] == CELLS + len(SAID), f"the map judged {said['cells']} cells"
    failures = {each["cell"]: each for each in said["failures"]}
    expected = {
        cell: {"cell": cell, "orchestration": None, "why": why}
        for cell, why in UNSAID_FAILURES.items()
    }
    assert failures == expected, f"the map misses {said['failures']}"


# The group TREE01 gathers in, by its tree's whole repository, and what its
# drawer says it is: in no network, said once.
TREE_GROUP = "#repository.github:shore/harbour"
TREE_GROUP_SAYS = (
    "1 cell on kestrel, in no network: cells working in the harbour repository at "
    "github:shore/harbour."
)
# The group WORLD1 and WORLD2 gather in, on their machine, whose drawer says
# the same once, its own words ending without saying so again.
MACHINE_GROUP = "#machine.osprey"
MACHINE_GROUP_SAYS = re.compile(r"^\d+ cells on .+, in no network: cells on osprey\.$")


def test_a_group_in_no_network_says_so_once(browser: Browser, unsaid_served: Served) -> None:
    root, _ = unsaid_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}", SIZES[-1], "light")
    try:
        page = opened.page
        the_map_stands(page, "live")
        page.evaluate("(key) => { location.hash = `#net=${encodeURIComponent(key)}`; }", TREE_GROUP)
        expect(
            page.locator("#panel-body .carries").first, "a group's drawer said what it is twice"
        ).to_have_text(TREE_GROUP_SAYS)
        page.evaluate(
            "(key) => { location.hash = `#net=${encodeURIComponent(key)}`; }", MACHINE_GROUP
        )
        expect(
            page.locator("#panel-body .carries").first, "a machine's drawer said what it is twice"
        ).to_have_text(MACHINE_GROUP_SAYS)
    finally:
        opened.close()


# How the map names LANE01, by the title start-world gave its window whole,
# its " - " read as part of the title rather than as the window's parts.
LANE01_NAMED = "Caulk the Hull - Port Side"


def test_a_lane_is_named_by_its_start_world_title(browser: Browser, unsaid_served: Served) -> None:
    root, _ = unsaid_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}", SIZES[-1], "light")
    try:
        page = opened.page
        the_map_stands(page, "live")
        page.evaluate("location.hash = '#cell=LANE01'")
        expect(
            page.locator("#panel-title"), "a lane wasn't named by its start-world title"
        ).to_have_text(LANE01_NAMED)
    finally:
        opened.close()


# The map's own measure of taking a reading (view.js): its model, its draw, the drawer and the
# status line, named so a run's log and a profile read alike.
DRAW_MEASURE = "mycelium-redraw"
# Once a frame first shows every one of the twin's networks as a hub on the map, when the reader
# first saw them: the next frame's start, which comes only once this frame has painted, on the
# page's own clock from its opening, and how long from the reading being taken to then, or null
# where the map left no measure. #6620 holds the budget to what the reader sees, so it counts
# the drawer, the status line and the paint, not the draw alone. Watched from each frame, as the
# feed may draw the realm in parts, and the measure read at once, since each take replaces it.
WATCH_DRAWN = """({ networks, measure }) => {
  const twin = '#world .hub[data-key^="h:orchestration.skf"]';
  const look = () => {
    if (document.querySelectorAll(twin).length < networks) return requestAnimationFrame(look);
    const taken = performance.getEntriesByName(measure, "measure").at(-1);
    requestAnimationFrame(() => {
      const painted = performance.now();
      window.drawn = taken ? { at: painted, took: painted - taken.startTime } : null;
    });
  };
  requestAnimationFrame(look);
}"""
# Every long task the page runs from here on, and when the last key of each answer went down,
# both on the page's own clock: the reader waits from the key that asks, not from the walk's
# key before it, whose own tasks the longest still counts.
WATCH_LONG = """() => {
  window.longTasks = [];
  window.longWatch = new PerformanceObserver((list) => {
    for (const task of list.getEntries()) window.longTasks.push(task);
  });
  window.longWatch.observe({ type: "longtask" });
  addEventListener("keydown", (e) => { window.keyDown = e.timeStamp; }, { capture: true });
}"""
# Before the keys, a watch on the element the answer is said in: once its words hold `has`, or
# are `is`, and differ from `unlike`, the frame after the one that showed them. Timed in the page,
# so the driver's round trips to press the keys and see the answer count for nothing. The watch is
# on `within`, the answer's own element unless it's said, and the answer is found again at each
# change, since an answer can be a new element, as Now's title replaces a cell's in the panel, and
# a watch on the old one would never hear it.
ARM = """({ selector, has, is, unlike, within }) => {
  const said = () =>
    (document.querySelector(selector)?.textContent ?? "").replace(/\\s+/gu, " ").trim();
  const answers = (words) => (is ? words === is : words.includes(has)) && words !== unlike;
  window.answered = new Promise((done) => {
    const seen = new MutationObserver(() => {
      if (!answers(said())) return;
      seen.disconnect();
      requestAnimationFrame(() => requestAnimationFrame(() => done(performance.now())));
    });
    const watched = document.querySelector(within || selector);
    seen.observe(watched, { childList: true, characterData: true, subtree: true });
  });
}"""
# When the answer's frame was painted, from the last key, and the longest task from the first
# key to then, taken from the observer's records rather than waiting on its delivery. The
# check before it saw the answer read, so one never painted within `pace` ms fails the case;
# evaluate has no clock of its own, and a wait on it would hold the build to its limit. The
# clock is stopped once the race settles, so no timer outlives the answer it timed.
KEY_PAINTED = """async (pace) => {
  let clock;
  const late = new Promise((_, missed) => {
    clock = setTimeout(() => missed(new Error(`no answer painted within ${pace} ms`)), pace);
  });
  const painted = await Promise.race([window.answered, late]).finally(() => clearTimeout(clock));
  window.longTasks.push(...window.longWatch.takeRecords());
  const within = window.longTasks.filter(
    (task) => task.startTime + task.duration > window.firstKey && task.startTime < painted,
  );
  return { took: painted - window.keyDown, longest: Math.max(0, ...within.map((t) => t.duration)) };
}"""


# Every element the map (#world) makes from here on, each one added with all it holds, and
# of them the hubs and the nodes' layer, which only a map made again writes. It counts work
# rather than timing it, since a builder's load moved the twin past every fixed time budget it
# once held (Return in 804 ms against 500 at main's own head, 29 November). The drawer and the
# tree are written whole by design, so only the map is watched. A network that unfolds adds its
# cells' marks to the layer already there (view.js's refoldMarks), while making the map again
# writes the layer whole with every hub in it, so the hubs say a remake whatever a key unfolds,
# and the count of elements says how much else a key made. Every mark carries its data-key, so
# each key's puts are counted too, beside the keys the map held when the count began: a fold
# takes its home's marks out, a network's or a gathering of loose cells', and an unfold puts
# each of them in once, where the map held none, but a mark written again, in place of the old
# one or beside it, puts in a key the map already held or puts the same key in twice, however
# few.
COUNT_MADE = """() => {
  window.made = { elements: 0, hubs: 0 };
  window.marksHeld = () =>
    new Set([...document.querySelectorAll("#world [data-key]")].map((mark) => mark.dataset.key));
  window.marksBefore = window.marksHeld();
  window.marksIn = new Map();
  const remade = ".hub, g.nodes";
  const put = (into, key) => into.set(key, (into.get(key) ?? 0) + 1);
  const keysOf = (node, into) => {
    if (node.matches("[data-key]")) put(into, node.dataset.key);
    for (const mark of node.querySelectorAll("[data-key]")) put(into, mark.dataset.key);
  };
  window.tallyMade = (changes) => {
    for (const change of changes) {
      for (const node of change.addedNodes) {
        if (node.nodeType !== Node.ELEMENT_NODE) continue;
        window.made.elements += 1 + node.getElementsByTagName("*").length;
        window.made.hubs += (node.matches(remade) ? 1 : 0) + node.querySelectorAll(remade).length;
        keysOf(node, window.marksIn);
      }
    }
  };
  window.madeWatch = new MutationObserver(window.tallyMade);
  window.madeWatch.observe(document.getElementById("world"), { childList: true, subtree: true });
}"""
# The work the map puts off past a paint (view.js's afterPaint, a frame and then a task), and one
# task more, waited out. A page that never paints again would hold it for ever, so it fails after
# `patience` ms, which only guards against a hang; its clock is cleared once the wait is over, so
# it can't fire later.
SETTLED = """async (patience) => {
  let clock;
  const hung = new Promise((_, fail) => {
    clock = setTimeout(() => fail(new Error(`no frame came within ${patience} ms`)), patience);
  });
  const settled = (async () => {
    await new Promise((done) => requestAnimationFrame(() => setTimeout(done, 0)));
    await new Promise((done) => setTimeout(done, 0));
  })();
  try {
    await Promise.race([settled, hung]);
  } finally {
    clearTimeout(clock);
  }
}"""
# The elements made since it was last asked. It waits first until the map has settled, so a key's
# late work counts; then the observer's records are taken, so a change not yet delivered counts.
# One settle reaches every write to the map a key can cause, since view.js writes the map only
# in draw(), which a key runs at once or puts off a single frame (refold); and past GLIDE_UNDER
# cells, as the twin is, the view steps rather than glides, so no glide's frames come between.
# A write put off deeper than that would escape its key, and only the page saying it has a redraw
# pending would catch it at any depth.
MADE_SINCE = (
    """async (patience) => {
  await ("""
    + SETTLED
    + """)(patience);
  window.tallyMade(window.madeWatch.takeRecords());
  const rewritten = [...window.marksIn].filter(
    ([key, puts]) => puts > 1 || window.marksBefore.has(key),
  ).length;
  const made = { ...window.made, rewritten };
  window.made = { elements: 0, hubs: 0 };
  window.marksBefore = window.marksHeld();
  window.marksIn = new Map();
  return made;
}"""
)


def words_of(at: Locator) -> str:
    """Read the words `at` holds, spaced as ARM reads them."""
    return " ".join((at.text_content() or "").split())


def answered_in(
    page: Page, keys: str, answer: dict[str, str], check: Callable[[], object]
) -> dict[str, float]:
    """How long the last of the keys took to be answered and painted, and the longest task.

    `answer` says what the answer reads (see ARM); `check` says, readably, when it never came.
    """
    page.evaluate(ARM, {"has": "", "is": "", "unlike": "", "within": "", **answer})
    page.evaluate("() => { window.firstKey = performance.now(); }")
    for key in keys.split():
        page.keyboard.press(key)
    check()
    answered: dict[str, float] = page.evaluate(KEY_PAINTED, PACE_MS)
    return {measure: round(value) for measure, value in answered.items()}


def test_the_map_answers_its_keys_at_ten_thousand(
    browser: Browser, twin_served: Served, capsys: pytest.CaptureFixture[str]
) -> None:
    root, _ = twin_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}", SIZES[-1], "dark")

    def stands_drawn(page: Page) -> None:
        page.evaluate(WATCH_DRAWN, {"networks": TWIN_NETWORKS, "measure": DRAW_MEASURE})
        the_map_stands(page, "live", TWIN_MS)
        page.wait_for_function("() => window.drawn !== undefined", timeout=TWIN_MS)

    try:
        # The heaviest page here, so a renderer a busy builder kills is opened once more.
        opened.first(stands_drawn)
        page = opened.page
        drew = page.evaluate("() => window.drawn")
        assert drew is not None, f"the map drew ten thousand cells with no {DRAW_MEASURE} measure"
        drawn, took = round(drew["at"]), round(drew["took"])
        # The builders are watched apart, and their first answer lays the map out again, so
        # the keys are counted only once m has shown them standing on it and hidden them again.
        # Of the kinds the site watches apart, the builders and the forages both move what the
        # layout hangs on (layout.ts's layoutKeyOf, the forages through a hub's within and the
        # starters' homes), and the twin serves no forage, as node.json holds none. So once m
        # has settled the builders, no late answer can lay the map out again. A twin that
        # serves a forage has to settle it the same way. Each m lays out all ten thousand
        # cells, so it waits with the twin's patience.
        page.locator("#map-view").focus()
        builders = page.locator(".labels .t-builder")
        page.keyboard.press("m")
        expect(builders, "the builders never stood").to_have_count(len(BUILDERS), timeout=TWIN_MS)
        page.keyboard.press("m")
        expect(builders, "m didn't hide the builders").to_have_count(0, timeout=TWIN_MS)
        page.evaluate(SETTLED, TWIN_MS)
        marks = page.evaluate("() => document.querySelectorAll('#world *').length")
        page.evaluate(WATCH_LONG)
        page.evaluate(COUNT_MADE)
        where = page.locator("#where")
        # Return opens the network the walk starts on, and goes down to its middle cell.
        made = []
        first = answered_in(
            page,
            "Enter",
            {"selector": "#where", "has": "Opened", "unlike": words_of(where)},
            lambda: expect(where, "Return opened nothing").to_contain_text(
                "Opened", timeout=PACE_MS
            ),
        )
        made.append(("Return", page.evaluate(MADE_SINCE, TWIN_MS)))
        # Return again opens that cell; j then walks to its neighbour and Return opens that one.
        # The twin's cells all read alike, so the address tells the two apart: j went somewhere
        # only if the cell opened isn't the first. Saying it again is a mutation of its own, so
        # the answer is the first words to say Opened after the keys.
        opened_network = words_of(where)
        page.keyboard.press("Enter")
        expect(where, "Return opened no cell").not_to_have_text(opened_network, timeout=PACE_MS)
        opened_first = page.evaluate("() => location.hash")
        made.append(("Return on its cell", page.evaluate(MADE_SINCE, TWIN_MS)))
        step = answered_in(
            page,
            "j Enter",
            {"selector": "#where", "has": "Opened"},
            lambda: page.wait_for_function(
                "(was) => location.hash !== was", arg=opened_first, timeout=PACE_MS
            ),
        )
        made.append(("j and Return", page.evaluate(MADE_SINCE, TWIN_MS)))
        title = page.locator("#panel-title")
        now = answered_in(
            page,
            ".",
            {"selector": "#panel-title", "is": "Now", "within": "#panel"},
            lambda: expect(title, ". opened no Now").to_have_text("Now", timeout=PACE_MS),
        )
        made.append((".", page.evaluate(MADE_SINCE, TWIN_MS)))
        # The times are said, past pytest's capture, for whoever reads how fast the map is, and
        # judged by no assert: a time on a shared builder measures the builder as much as the
        # map. What is judged is the work each key did.
        with capsys.disabled():
            print(
                f"drawn at {drawn} ms, in {took}, as {marks} elements; Return {first}; "
                f"j Return {step}; . {now}; made in the map {made}"
            )
        # Return unfolds a network, which adds its cells' marks, so a watch that saw nothing
        # Return made was watching nothing, and every count of none after it would prove nothing.
        assert made[0][1]["elements"] > 0, f"the count saw Return make nothing: {made[0]}"
        for keys, count in made:
            assert count["hubs"] == 0, f"{keys} made the map again, {count} of its {marks}"
        # A key could also write marks again without making the map again, which the hubs can't
        # see and no count of elements can tell from a correct unfold: opening a cell centres it,
        # and a pan may rightly unfold what comes into view. So each key is judged by whether it
        # put in a mark the map already held, or put one in twice. A key that folded a network and
        # unfolded it again within its window would read as a rewrite too, failing a map that may
        # be correct rather than passing one that isn't, and nothing here tells the two apart.
        for keys, count in made:
            assert count["rewritten"] == 0, f"{keys} wrote marks again: {count} of its {marks}"
        # Showing the machines lays the map out anew (view.js draws again whole when the
        # machines' showing changes), so the count is seen to catch a remake it is meant to.
        page.keyboard.press("m")
        expect(builders, "m drew no builders").to_have_count(len(BUILDERS), timeout=TWIN_MS)
        remade = page.evaluate(MADE_SINCE, TWIN_MS)
        assert remade["hubs"] > 0, f"the count never saw m make the map again: {remade}"
        assert remade["rewritten"] > 0, f"the count never saw m write marks again: {remade}"
    finally:
        opened.close()


def test_a_cell_that_needs_you_takes_a_name_before_the_networks(
    browser: Browser, crowd_served: Served
) -> None:
    root, _ = crowd_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}", SIZES[-1], "light")
    try:
        the_map_stands(opened.page, "live")
        labels = opened.page.locator("#labels")
        # With more networks than names, the cap leaves some off.
        expect(labels, "the crowd never reached the cap").to_have_attribute(
            "data-capped", re.compile("."), timeout=PACE_MS
        )
        # Names are laid out in the order the cap takes them: the cell that
        # needs him comes before every network, so the cap never leaves it.
        order = labels.evaluate(
            "(el) => [...el.querySelectorAll(':scope > .tag:not(.t-mark)')]"
            ".map((g) => g.dataset.name)"
        )
        asking = CROWD_ASKING.replace("cell:", "c:")
        assert order[0] == asking, f"the cell that needs him is named after {order[:3]}"
        # Drawn at the whole map, small as it is, it is named there.
        expect(
            labels.locator(f'.tag[data-name="{asking}"]'), "the cell that needs him went unnamed"
        ).to_be_visible()
    finally:
        opened.close()


def test_a_basins_machines_are_drawn_as_one(browser: Browser, basins_served: Served) -> None:
    root, _ = basins_served
    # Other sites link a machine by its own name, so a link to a basin's
    # machine opens the basin it is drawn as, and the address says so.
    opened = Opened(
        browser, f"{root}mycelium/{BY_QUESTS}#machine={BASIN_MACHINES[0]}", SIZES[-1], "light"
    )
    try:
        page = opened.page
        the_map_stands(page, "live")
        the_map_counts(page, COUNTED, "the map miscounted the realm")
        # Two machines of their own and the basin: its machines are never
        # drawn apart, and its mark is named by the basin, open at the top.
        expect(page.locator("#world g.machine"), "the basin was drawn apart").to_have_count(3)
        expect(
            page.locator(f'#labels .tag.t-basin[data-mark="m:{BASIN_MARK}"]'),
            "the basin had no mark of its own",
        ).to_have_count(1)
        # Its drawer lists each of its machines, its cells counted on each.
        title = page.locator("#panel-title")
        expect(title, "the basin's machine didn't open the basin").to_have_text(BASIN_MARK)
        expect(page, "the address kept the machine's name").to_have_url(
            re.compile(f"#machine={re.escape(BASIN)}%20basin$")
        )
        body = page.locator("#panel-body")
        said = "A basin, drawn as one machine: 2 machines"
        expect(body, "the drawer didn't say it was a basin").to_contain_text(said)
        # The Launcher's Machines has a row for each of its machines, none for
        # it: its name holds a space, which no machine's name does, so the
        # map never offers a link to a row that isn't there.
        expect(
            body.locator('a[href^="mycelium:machine/"]'), "the basin linked a row it has none of"
        ).to_have_count(0)
        # New work from it starts on any of the cloud's machines.
        cloud = body.get_by_role("button", name="Start New Work on the Cloud")
        expect(cloud, "the basin didn't start work on the cloud").to_have_attribute(
            "data-sprout-on", "cloud"
        )
        page.evaluate(TALK_HELD)
        cloud.click()
        on = page.locator("#sprout-on-words")
        expect(on, "the basin's button didn't offer the cloud").to_have_text("On the cloud")
        page.keyboard.type("tidy")
        page.keyboard.press("Enter")
        handed = page.evaluate("window.talkedTo")
        assert handed == "mycelium:sprout?words=tidy&on=cloud", f"the basin handed {handed}"
        for name in BASIN_MACHINES:
            exactly = page.locator(".name", has_text=re.compile(f"^{re.escape(name)}$"))
            row = body.locator(".health .row", has=exactly)
            expect(row, f"the drawer left {name} out").to_contain_text(": 1 cell;")
        # A cell on one says the machine it runs on, and the basin it's in.
        page.evaluate(f"location.hash = '#cell={BASIN_CELLS[0]}'")
        expect(body, "the cell lost its own machine").to_contain_text(
            f"on {BASIN_MACHINES[0]}, in the {BASIN} basin", timeout=PACE_MS
        )
        # Words kept for the cloud go there again, though no machine is it.
        page.locator("#map-view").focus()
        page.keyboard.press("s")
        expect(on, "the kept words lost the cloud").to_have_text("On the cloud")
        page.keyboard.press("Escape")
        # Its links to the Launcher name that machine too, never the basin.
        expect(
            body.locator('a[href^="mycelium:cell/"]:not([data-go-to]):not([data-carry])'),
            "the cell's link lost its machine",
        ).to_have_attribute("href", f"mycelium:cell/{BASIN_CELLS[0]}@{BASIN_MACHINES[0]}")
        expect(body.locator("a[data-go-to]"), "its Go to It lost its machine").to_have_attribute(
            "href", f"mycelium:cell/{BASIN_CELLS[0]}@{BASIN_MACHINES[0]}/go"
        )
        # A basin's machine is never home, so its cell's drawer offers to
        # carry its quest home: a link for the launcher, which carries only
        # on his own Return there. The map itself carries nothing.
        carry = body.locator("a[data-carry]")
        expect(carry, "a cell on a basin's machine offered no carry").to_have_text("Carry It Home")
        expect(carry, "its Carry It Home lost its machine or its step").to_have_attribute(
            "href", f"mycelium:cell/{BASIN_CELLS[0]}@{BASIN_MACHINES[0]}/carry"
        )
        # A cell on a machine of no basin may be at home, so it is offered none.
        page.evaluate("location.hash = '#cell=TERN02'")
        expect(body, "the cell on a machine of no basin never opened").to_contain_text(
            "on kestrel", timeout=PACE_MS
        )
        expect(
            body.locator("a[data-carry]"), "a cell on no basin's machine offered a carry"
        ).to_have_count(0)
        # Now counts every machine, a basin's each its own, not each mark.
        page.locator("#now-control").click()
        expect(title, "Now never opened").to_have_text("Now")
        machines = len(BASIN_MACHINES) + 2
        expect(body, "Now counted the basin as one machine").to_contain_text(
            f"of {machines} machines."
        )
    finally:
        opened.close()


def test_a_basin_passes_the_maps_own_checks(browser: Browser, basins_served: Served) -> None:
    root, _ = basins_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}", SIZES[-1], "light")
    try:
        the_map_stands(opened.page, "live")
        the_map_counts(opened.page, COUNTED, "the map didn't draw")
        # They open every machine's drawer, the basin's among them.
        found = opened.page.evaluate((HERE / "site-checks.js").read_text())
        assert found == [], f"site-checks.js on a realm with a basin found {found}"
    finally:
        opened.close()


def test_sessions_in_no_network_pass_the_maps_own_checks(
    browser: Browser, unsaid_served: Served
) -> None:
    root, _ = unsaid_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}", SIZES[-1], "light")
    try:
        the_map_stands(opened.page, "live")
        # They open the drawer of each group its sessions in no network gather in.
        found = opened.page.evaluate((HERE / "site-checks.js").read_text())
        assert found == [], f"site-checks.js on a realm with sessions in no network found {found}"
    finally:
        opened.close()


def test_a_receptor_feeding_a_cell_something_is_drawn_between_the_two(
    browser: Browser, fed_served: Served, fed_node: StandIn
) -> None:
    root, _ = fed_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}#cell={FED_RECEPTOR}", SIZES[-1], "light")
    try:
        page = opened.page
        the_map_stands(page, "live")
        the_map_counts(page, COUNTED, "a feeding changed the count")
        page.wait_for_function(
            "document.getElementById('map-ground').painted().fed === 1", timeout=PACE_MS
        )
        # Each end's drawer says what was fed, the cell's by whom.
        title = page.locator("#panel-title")
        body = page.locator("#panel-body")
        expect(title, "the receptor's drawer never opened").to_contain_text(FED_RECEPTOR_TITLE)
        receptor = title.inner_text()
        page.evaluate(f"location.hash = '#cell={FED_CELL}'")
        expect(title, "the cell's drawer never opened").to_contain_text(FED_CELL_TITLE)
        cell = title.inner_text()
        expect(body, "the cell's drawer left out what it was fed").to_contain_text(
            f"{FED_SAID}, by {receptor}", timeout=PACE_MS
        )
        page.evaluate(f"location.hash = '#cell={FED_RECEPTOR}'")
        expect(body, "the receptor's drawer left out what it fed to whom").to_contain_text(
            f"{cell}, {FED_SAID}", timeout=PACE_MS
        )
        found = page.evaluate((HERE / "site-checks.js").read_text())
        assert found == [], f"site-checks.js on a realm with a feeding found {found}"
        # A feeding near its ten minutes' end goes on the map's own clock,
        # with the node saying nothing more of it.
        ending = feeding("TERN03", timedelta(minutes=10) - timedelta(seconds=FED_ENDING_S))
        fed_node.tell("fed", changed=[ending])
        page.wait_for_function(
            "document.getElementById('map-ground').painted().fed === 2", timeout=FED_DRAWN_MS
        )
        page.wait_for_function(
            "document.getElementById('map-ground').painted().fed === 1",
            timeout=PACE_MS + FED_ENDING_S * 1000,
        )
        # Once the node stops saying one, its line goes too.
        fed_node.tell("fed", gone=[FED_KEY])
        page.wait_for_function(
            "document.getElementById('map-ground').painted().fed === 0", timeout=PACE_MS
        )
    finally:
        opened.close()


# Who works with whom now, as the node weaves it (mycelium's networks of
# ties): the map draws each network of ties once, as a knot of its own
# joined to its cells by their ties, finds it by its title and its whole
# name, says which of its cells bridge it to others, and follows the node
# as it weaves the network anew or lets it go.
def test_a_network_of_ties_is_drawn_found_and_followed(
    browser: Browser, woven_served: Served, woven_node: StandIn
) -> None:
    root, _ = woven_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}", SIZES[-1], "dark")
    try:
        page = opened.page
        the_map_stands(page, "live")
        the_map_counts(page, COUNTED, "a network of ties changed the count")
        knot = page.locator(WOVEN_KNOT)
        expect(knot, "the network of ties wasn't drawn once").to_have_count(1)
        # Its own ties join its cells, as few as join them all at least, and
        # its knot hangs from its strongest cell alone.
        # Waited for, since the knot can be drawn before the ties are heard.
        page.wait_for_function(
            f"(p => p.ties >= {len(WOVEN_CELLS) - 1} && p.hung === 1)"
            "(document.getElementById('map-ground').painted())",
            timeout=PACE_MS,
        )
        ties = page.evaluate("document.getElementById('map-ground').painted().ties")
        found = page.evaluate((HERE / "site-checks.js").read_text())
        assert found == [], f"site-checks.js on a realm with a network of ties found {found}"
        # Find finds it by its title, as its knot is labelled, and by its
        # whole name, and opens its drawer, which names its bridges.
        title, body = page.locator("#panel-title"), page.locator("#panel-body")
        for sought in (WOVEN_TITLE, WOVEN):
            page.locator("#map-view").focus()
            page.keyboard.press("/")
            page.keyboard.type(sought)
            page.keyboard.press("Enter")
            expect(title, f"find never opened the network of ties by {sought}").to_have_text(WOVEN)
            expect(body, "its drawer named none of its bridges").to_contain_text("Its Bridges")
            expect(body, "its drawer didn't say what wove it").to_contain_text(
                "who works with whom"
            )
            # Escape closes find, then lets go, so the next find opens it afresh.
            page.keyboard.press("Escape")
            page.keyboard.press("Escape")
            expect(page, "Escape didn't let go of the network").to_have_url(
                re.compile(r"/mycelium/\?by=quests$")
            )
        # Woven anew without TERN03, it loses that cell's lines; let go, its knot.
        woven_node.tell("woven", changed=[woven_by(["SKIFF1", "HERON1"], WOVEN_BRIDGES)])
        page.wait_for_function(
            f"document.getElementById('map-ground').painted().ties < {ties}", timeout=PACE_MS
        )
        expect(knot, "the network woven anew wasn't drawn").to_have_count(1)
        # Its ties lapsed, each of its cells hangs from its knot instead.
        woven_node.tell("tie", gone=[f"tie:{one}~{other}" for one, other in WOVEN_TIES])
        page.wait_for_function(
            "(p => p.ties === 0 && p.hung === 2)(document.getElementById('map-ground').painted())",
            timeout=PACE_MS,
        )
        woven_node.tell("woven", gone=[WOVEN_KEY])
        expect(knot, "the network let go was still drawn").to_have_count(0, timeout=PACE_MS)
    finally:
        opened.close()


# A network of ties whose cells fold into their grounds, as the map steps
# out past reading them, still draws its ties, each from the edge of the
# ground its end folded into, rather than losing them to the fold.
def test_a_folded_network_of_ties_draws_its_ties_from_its_folds(
    browser: Browser, woven_served: Served
) -> None:
    root, _ = woven_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}", SIZES[-1], "dark")
    try:
        page = opened.page
        the_map_stands(page, "live")
        page.wait_for_function(f"{PAINTED}.ties >= {len(WOVEN_CELLS) - 1}", timeout=PACE_MS)
        assert page.evaluate(f"{PAINTED}.tiesFromFolds") == 0, "a tie ran from a fold unfolded"
        stepped_out_past_cells(page)
        page.wait_for_function(
            f"(p => p.folded > 0 && p.tiesFromFolds > 0 && p.hung === 1)({PAINTED})",
            timeout=PACE_MS,
        )
    finally:
        opened.close()


# The loose cells a machine gathers fold as a network does once the map steps out past reading
# them, so LONER's mark goes, and it comes back once as the map steps in again, never beside a
# mark the fold left behind.
def test_a_gathering_of_loose_cells_folds_and_unfolds_its_marks(
    browser: Browser, loner_served: Served
) -> None:
    root, _ = loner_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}", SIZES[-1], "dark")
    try:
        page = opened.page
        the_map_stands(page, "live")
        mark = page.locator(f'#world circle.cell[data-key="c:{LONER}"]')
        expect(mark, "the loose cell was never marked").to_have_count(1, timeout=PACE_MS)
        k = stepped_out_past_cells(page)
        page.wait_for_function(f"{PAINTED}.folded > 0", timeout=PACE_MS)
        expect(mark, "the gathering folded and kept its cell's mark").to_have_count(0)
        while k * CELL_R < FOLD_PX:
            page.keyboard.press("i")
            *_, nearer = settled(page, "i didn't step further in")
            assert nearer > k, f"the map stopped stepping in at a cell {k * CELL_R:.2f} px round"
            k = nearer
        page.wait_for_function(f"{PAINTED}.folded === 0", timeout=PACE_MS)
        expect(mark, "the gathering unfolded its cell's mark twice").to_have_count(1)
    finally:
        opened.close()


# A network of ties whose cells all stand on one ground has no knot drawn,
# so its first cell stands in for one; its ties are drawn all the same, and
# nothing hangs, since they already join its cells.
def test_a_network_of_ties_with_no_knot_still_draws_its_ties(
    browser: Browser, knotless_served: Served
) -> None:
    root, _ = knotless_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}", SIZES[-1], "light")
    try:
        page = opened.page
        the_map_stands(page, "live")
        page.wait_for_function(f"(p => p.ties === 1 && p.hung === 0)({PAINTED})", timeout=PACE_MS)
        knot = page.locator(f'#world g.knot[data-key="n:{KNOTLESS}"]')
        expect(knot, "a network of ties on one ground was drawn a knot").to_have_count(0)
    finally:
        opened.close()


def test_a_network_whose_cell_another_started_grows_out_of_it(
    browser: Browser, forage_served: Served, forage_node: StandIn
) -> None:
    root, _ = forage_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}#net={GROWN}", SIZES[-1], "light")
    try:
        page = opened.page
        the_map_stands(page, "live")
        hub = page.locator(f'#world [data-key="h:{GROWN}"]')
        expect(hub, "the network to grow was never drawn").to_have_count(1, timeout=PACE_MS)
        page.wait_for_timeout(REDRAWN_MS)
        expect(hub, "a network nobody else started was drawn as a branch").not_to_have_attribute(
            "data-branch-of", re.compile(".")
        )
        # Where it stood before it grew: a branch is laid out further out,
        # so a layout kept from before the forage would leave it there.
        stood = hub.get_attribute("transform")
        started = {"started_by": GROWN_BY, "split_from": None, "parent": None}
        key = f"forage:{GROWN_CELL}"
        heard = int(datetime.now(UTC).timestamp() * 1000)
        forage = {"key": key, "kind": "forage", "heard": heard, "cell": GROWN_CELL}
        forage_node.tell("forage", changed=[{**forage, "lineage": started}])
        expect(hub, "the network never grew out of the one that started it").to_have_attribute(
            "data-branch-of", GROWN_FROM, timeout=PACE_MS
        )
        expect(hub, "the branch was drawn where it stood before it grew").not_to_have_attribute(
            "transform", stood or ""
        )
        the_map_counts(page, COUNTED, "a branch grown changed the count")
        # Its drawer says what it grew out of and whose start grew it, and
        # the cell's says who started it.
        body = page.locator("#panel-body")
        expect(body, "the branch's drawer never said what it grew out of").to_contain_text(
            f"Grown out of {GROWN_FROM_TITLE}", timeout=PACE_MS
        )
        expect(body, "the branch's drawer never said whose start grew it").to_contain_text(
            f"Started by {GROWN_BY_TITLE}: 1 of its 2 cells"
        )
        found = page.evaluate((HERE / "site-checks.js").read_text())
        assert found == [], f"site-checks.js on a realm with a branch grown found {found}"
        page.evaluate(f"location.hash = '#cell={GROWN_CELL}'")
        expect(body, "the cell's drawer never said who started it").to_contain_text(
            f"by {GROWN_BY_TITLE}", timeout=PACE_MS
        )
        # A cell with a forage opens the forage page on it, and one without
        # doesn't, since the forage page would have nothing to show.
        foraged = body.locator(f'a[href="../forage/#cell={GROWN_CELL}"]')
        expect(foraged, "the cell's drawer never opened its forage").to_have_count(1)
        # Once its forage goes, so does the branch it grew.
        forage_node.tell("forage", gone=[key])
        expect(hub, "the branch outlived the forage that grew it").not_to_have_attribute(
            "data-branch-of", re.compile("."), timeout=PACE_MS
        )
        expect(foraged, "the cell's drawer kept a forage that went").to_have_count(0)
        # A forage saying only what the cell split from grows the same branch,
        # since a sprout's start can go unsaid while its split stays, and both
        # drawers say it split, never that anybody started it.
        split = {"started_by": None, "split_from": GROWN_BY, "parent": None}
        forage_node.tell("forage", changed=[{**forage, "lineage": split}])
        expect(hub, "the network never grew out of the one it split from").to_have_attribute(
            "data-branch-of", GROWN_FROM, timeout=PACE_MS
        )
        page.evaluate(f"location.hash = '#net={GROWN}'")
        expect(body, "the branch's drawer never said what its cell split from").to_contain_text(
            f"Split from {GROWN_BY_TITLE}: 1 of its 2 cells", timeout=PACE_MS
        )
        expect(body, "the branch's drawer said a split was a start").not_to_contain_text(
            "Started by"
        )
        page.evaluate(f"location.hash = '#cell={GROWN_CELL}'")
        said = body.locator("dl.facts > div", has=page.locator("dt", has_text="Split from"))
        expect(said, "the cell's drawer never said what it split from").to_contain_text(
            GROWN_BY_TITLE, timeout=PACE_MS
        )
        expect(body, "a split was said to be a start").not_to_contain_text(f"by {GROWN_BY_TITLE}")
        forage_node.tell("forage", gone=[key])
        expect(hub, "the branch outlived the split that grew it").not_to_have_attribute(
            "data-branch-of", re.compile("."), timeout=PACE_MS
        )
        expect(said, "the cell's drawer kept a split that went").to_have_count(0)
    finally:
        opened.close()


def test_a_cell_whose_own_record_names_its_starter_grows_a_branch_with_no_forage(
    browser: Browser, mycelium_served: Served, mycelium_node: StandIn
) -> None:
    # This node serves no forages, so only the cell's record can say who
    # started it. That is all a map has for a cell on another machine, where
    # no forage reaches; the geometry is the forage case's, osprey to kestrel.
    root, _ = mycelium_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}#net={GROWN}", SIZES[-1], "light")
    try:
        page = opened.page
        the_map_stands(page, "live")
        hub = page.locator(f'#world [data-key="h:{GROWN}"]')
        expect(hub, "the network to grow was never drawn").to_have_count(1, timeout=PACE_MS)
        page.wait_for_timeout(REDRAWN_MS)
        expect(hub, "a network nobody else started was drawn as a branch").not_to_have_attribute(
            "data-branch-of", re.compile(".")
        )
        heard = int(datetime.now(UTC).timestamp() * 1000)
        said = {"key": f"cell:{GROWN_CELL}", "kind": "cell", "heard": heard}
        mycelium_node.tell(
            "cell", changed=[{**said, "started_by": GROWN_BY, "started_by_from": "book"}]
        )
        expect(hub, "a starter on another machine never grew the branch").to_have_attribute(
            "data-branch-of", GROWN_FROM, timeout=PACE_MS
        )
        the_map_counts(page, COUNTED, "a branch grown across machines changed the count")
        body = page.locator("#panel-body")
        expect(body, "the branch's drawer never said whose start grew it").to_contain_text(
            f"Started by {GROWN_BY_TITLE}: 1 of its 2 cells", timeout=PACE_MS
        )
        found = page.evaluate((HERE / "site-checks.js").read_text())
        assert found == [], f"site-checks.js on a branch grown across machines found {found}"
        # The cell's drawer says who started it from the record alone.
        page.evaluate(f"location.hash = '#cell={GROWN_CELL}'")
        expect(body, "the cell's drawer never said who its record named").to_contain_text(
            f"by {GROWN_BY_TITLE}", timeout=PACE_MS
        )
        # While it moves, the machine it left may list it too, under a key of
        # its own. The map draws the copy started latest and names that copy's
        # starter, so what it draws and the branch it grows change together.
        kinds = json.loads((HERE / "node.json").read_text())["kinds"]
        heron = next(cell for cell in kinds["cell"] if cell["name"] == GROWN_CELL)
        left = {
            **heron,
            "key": f"cell:{GROWN_CELL}@kestrel",
            "kind": "cell",
            "heard": heard,
            "machine": "kestrel",
        }
        mycelium_node.tell("cell", changed=[{**left, "since": "2026-11-16T09:00:00Z"}])
        expect(body, "the map never drew the copy started latest").to_contain_text(
            "network, on kestrel", timeout=PACE_MS
        )
        expect(body, "a copy the map doesn't draw named the starter").not_to_contain_text(
            f"by {GROWN_BY_TITLE}"
        )
        expect(hub, "a copy the map doesn't draw kept the branch").not_to_have_attribute(
            "data-branch-of", re.compile(".")
        )
        the_map_counts(page, COUNTED, "a cell two machines list was counted twice")
        # Told again as started earlier, it keeps its place as the copy told
        # last, so only the later copy standing gives the branch back.
        mycelium_node.tell("cell", changed=[{**left, "since": "2026-11-16T07:00:00Z"}])
        expect(body, "the map drew a copy started earlier").to_contain_text(
            "network, on osprey", timeout=PACE_MS
        )
        expect(hub, "the branch never came back with the copy that names it").to_have_attribute(
            "data-branch-of", GROWN_FROM, timeout=PACE_MS
        )
        expect(body, "the copy that stands never named its starter").to_contain_text(
            f"by {GROWN_BY_TITLE}", timeout=PACE_MS
        )
        mycelium_node.tell("cell", gone=[left["key"]])
        # Once the record stops naming its starter, the branch goes, and so
        # does the cell's word of who started it.
        mycelium_node.tell("cell", changed=[{**said, "started_by": None, "started_by_from": None}])
        expect(hub, "the branch outlived the word that grew it").not_to_have_attribute(
            "data-branch-of", re.compile("."), timeout=PACE_MS
        )
        expect(body, "the cell's drawer kept a starter its record dropped").not_to_contain_text(
            f"by {GROWN_BY_TITLE}"
        )
    finally:
        opened.close()


def test_a_cell_that_goes_leaves_the_map(mycelium_opened: Opened, mycelium_node: StandIn) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    the_map_counts(page, COUNTED, "the map miscounted the realm")
    mycelium_node.tell("cell", gone=["cell:HERON1"])
    the_map_counts(page, "7 cells, 2 moving", "the gone cell was still counted")


def test_a_node_that_stops_is_said_broken_with_the_realm_kept_then_live(
    mycelium_opened: Opened, mycelium_node: StandIn
) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    the_map_counts(page, COUNTED, "the map miscounted the realm")
    mycelium_node.leave()
    the_map_stands(page, "broken")
    expect(page.locator("#asof"), "the map didn't say it wasn't live").to_contain_text(
        "Not live since"
    )
    page.wait_for_timeout(REDRAWN_MS)
    expect(page.locator("#world .hub").first, "the broken map dropped the realm").to_be_visible()
    the_map_counts(page, COUNTED, "the broken map lost count of the realm")
    mycelium_node.start()
    the_map_stands(page, "live", BACK_MS)
    # A change after it's back shows the watch delivers again, not just the old map.
    mycelium_node.tell("cell", changed=[{"key": "cell:TERN03", "standing": "moving"}])
    the_map_counts(page, "8 cells, 3 moving, 1 stuck", "the map back live missed a change")


# A reading the drawing can make nothing of, handed it as site.ts hands each, as a fault in the
# drawing would leave one.
UNDRAWABLE = """() => document.dispatchEvent(new CustomEvent("mycelium:now", { detail: null }))"""
# Longer than site.ts's floor between two readings handed over (FLOOR_MS), so a quiet that long
# leaves none queued.
QUIET_MS = 2500
# The same, once no reading has been drawn for `quiet` milliseconds, so none handed over already
# can clear the failure before it's read.
UNDRAWABLE_ONCE_QUIET = """(quiet) => new Promise((done) => {
  const drawn = () => {
    clearTimeout(waiting);
    waiting = setTimeout(fail, quiet);
  };
  const fail = () => {
    document.removeEventListener("mycelium:modelled", drawn);
    document.dispatchEvent(new CustomEvent("mycelium:now", { detail: null }));
    done();
  };
  let waiting = setTimeout(fail, quiet);
  document.addEventListener("mycelium:modelled", drawn);
})"""
# Every reading from now on, handed the drawing as one it can make nothing of, so none drawn
# whole can clear the failure while a feed's standing moves. A listener on the document that
# captures runs before view.js's.
UNDRAWABLE_FROM_NOW = """() => {
  document.addEventListener("mycelium:now", (event) => {
    if (event.detail === null) return;
    event.stopImmediatePropagation();
    document.dispatchEvent(new CustomEvent("mycelium:now", { detail: null }));
  }, { capture: true });
  document.dispatchEvent(new CustomEvent("mycelium:now", { detail: null }));
}"""


def test_a_reading_that_fails_to_draw_is_said_broken_until_the_next_draws(
    mycelium_opened: Opened, mycelium_node: StandIn
) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    the_map_counts(page, COUNTED, "the map miscounted the realm")
    mycelium_opened.expecting("mycelium: a reading failed to draw")
    page.evaluate(UNDRAWABLE_ONCE_QUIET, QUIET_MS)
    the_map_stands(page, "broken")
    asof = page.locator("#asof")
    expect(asof, "the map didn't say it couldn't draw").to_contain_text("The map couldn't draw")
    # The node stays live throughout, so only the next reading drawn whole can say so again.
    mycelium_node.tell("cell", changed=[{"key": "cell:TERN03", "standing": "moving"}])
    the_map_counts(page, "8 cells, 3 moving, 1 stuck", "the map missed the next reading")
    the_map_stands(page, "live")
    expect(asof, "the map still said it couldn't draw").not_to_contain_text("couldn't draw")


def test_a_reading_that_fails_to_draw_is_said_though_a_feeds_standing_moves(
    mycelium_opened: Opened, mycelium_served: Served
) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    # Only once the first reading is drawn can none but the next clear the failure.
    the_map_counts(page, COUNTED, "the map miscounted the realm")
    mycelium_opened.expecting("mycelium: a reading failed to draw")
    page.evaluate(UNDRAWABLE_FROM_NOW)
    the_map_stands(page, "broken")
    asof = page.locator("#asof")
    expect(asof, "the map didn't say it tries again").to_contain_text("It tries again")
    # Every watch goes stale once the server goes, and no change can come: the
    # line says both, and stays broken.
    _, server = mycelium_served
    mycelium_opened.loses(server)
    expect(asof, "the failure hid that the server went").to_contain_text(
        "the sites' server can't be reached", timeout=PACE_MS
    )
    the_map_stands(page, "broken")
    expect(asof, "a feed's standing hid that the map couldn't draw").to_contain_text(
        "The map couldn't draw"
    )
    expect(asof, "the map promised a change that can't come").not_to_contain_text("It tries again")


def test_a_reading_that_fails_to_draw_is_said_though_the_node_stops(
    mycelium_opened: Opened, mycelium_node: StandIn
) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    the_map_counts(page, COUNTED, "the map miscounted the realm")
    mycelium_opened.expecting("mycelium: a reading failed to draw")
    page.evaluate(UNDRAWABLE_FROM_NOW)
    the_map_stands(page, "broken")
    asof = page.locator("#asof")
    # The node going leaves the server reached and every watch broken, so no
    # change can come: the line says how the feeds stand, and stays broken.
    mycelium_node.leave()
    expect(asof, "the failure hid that the node went").to_contain_text(
        "Not live since", timeout=PACE_MS
    )
    the_map_stands(page, "broken")
    expect(asof, "a feed's standing hid that the map couldn't draw").to_contain_text(
        "The map couldn't draw"
    )
    expect(asof, "the map promised a change that can't come").not_to_contain_text("It tries again")


# Every reading site.ts hands over, held back from the map, the last kept, until the test lets them
# through; run ahead of the page's own scripts, so even the first is held.
READINGS_HELD = """
window.held = null;
const holding = (event) => {
  if (event.detail === null) return;
  event.stopImmediatePropagation();
  window.held = event.detail;
};
document.addEventListener("mycelium:now", holding, { capture: true });
window.letReadingsThrough = () => {
  document.removeEventListener("mycelium:now", holding, { capture: true });
  document.dispatchEvent(new CustomEvent("mycelium:now", { detail: window.held }));
};
window.passHeld = () => {
  document.removeEventListener("mycelium:now", holding, { capture: true });
  document.dispatchEvent(new CustomEvent("mycelium:now", { detail: window.held }));
  document.addEventListener("mycelium:now", holding, { capture: true });
};
"""

# A drawer that refuses its next `panelFails` writings, so a whole reading fails part way
# through the first path, after it was read and sown, as no reading of nothing can.
PANEL_FAILS = """
window.panelFails = 0;
const inner = Object.getOwnPropertyDescriptor(Element.prototype, "innerHTML");
Object.defineProperty(Element.prototype, "innerHTML", {
  ...inner,
  set(html) {
    if (this.id === "panel-body" && window.panelFails > 0) {
      window.panelFails -= 1;
      throw new Error("a drawer that can't be written");
    }
    inner.set.call(this, html);
  },
});
"""


def test_a_first_reading_that_fails_twice_still_opens_the_cell_the_address_names(
    browser: Browser, mycelium_served: Served
) -> None:
    root, _ = mycelium_served
    address = f"{root}mycelium/{BY_QUESTS}#cell={SOUGHT}"
    opened = Opened(
        browser, address, SIZES[-1], "dark", before=readied(READINGS_HELD + PANEL_FAILS)
    )
    try:
        page = opened.page
        page.wait_for_function("window.held !== null", timeout=PACE_MS)
        # Two whole readings that fail inside the first path leave it to the ordinary one.
        opened.expecting("mycelium: a reading failed to draw")
        page.evaluate("window.panelFails = 2; passHeld(); passHeld()")
        the_map_stands(page, "broken")
        failed = page.evaluate("window.panelFails")
        assert failed == 0, f"the first path wasn't failed twice, {failed} failings left"
        page.evaluate("letReadingsThrough()")
        # Its cells are heard as a first rather than compared with none, so it draws whole.
        the_map_counts(page, COUNTED, "the first reading drawn whole failed")
        the_map_stands(page, "live")
        talk = page.locator(f'#panel-body a[href^="mycelium:cell/{SOUGHT}"]')
        expect(talk.first, "the address's cell wasn't opened").to_be_visible()
    finally:
        opened.close()


def test_a_first_reading_that_fails_once_is_drawn_whole_by_the_first_path(
    browser: Browser, mycelium_served: Served
) -> None:
    root, _ = mycelium_served
    opened = Opened(
        browser,
        f"{root}mycelium/{BY_QUESTS}#cell={SOUGHT}",
        SIZES[-1],
        "dark",
        before=readied(READINGS_HELD),
    )
    try:
        page = opened.page
        page.wait_for_function("window.held !== null", timeout=PACE_MS)
        # One first reading that fails leaves the first path to try the next whole once more.
        opened.expecting("mycelium: a reading failed to draw")
        page.evaluate(UNDRAWABLE)
        the_map_stands(page, "broken")
        page.evaluate("letReadingsThrough()")
        # The first path's second try draws it whole, choosing the address's cell as it goes.
        the_map_counts(page, COUNTED, "the first path's second try failed")
        the_map_stands(page, "live")
        talk = page.locator(f'#panel-body a[href^="mycelium:cell/{SOUGHT}"]')
        expect(talk.first, "the address's cell wasn't opened").to_be_visible()
    finally:
        opened.close()


def test_a_server_that_goes_is_said_stale(mycelium_opened: Opened, mycelium_served: Served) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    _, server = mycelium_served
    mycelium_opened.loses(server)
    the_map_stands(page, "stale")
    page.wait_for_timeout(REDRAWN_MS)
    expect(page.locator("#world .hub").first, "the stale map dropped the realm").to_be_visible()
    the_map_counts(page, COUNTED, "the stale map lost count of the realm")


def test_a_records_words_are_drawn_as_words(
    mycelium_opened: Opened, mycelium_node: StandIn
) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    the_map_counts(page, COUNTED, "the map miscounted the realm")
    # Markup, and a quote that would break out of an attribute it's written into.
    hostile = "Paint the <b>Hull</b> & \"oars\" ' onmouseover='x' <img src=x>"
    mycelium_node.tell("cell", changed=[{"key": "cell:GULL01", "title": hostile}])
    page.evaluate("location.hash = '#cell=GULL01'")
    # The panel says a cell's title as what it's for, so the words show there.
    expect(page.locator("#panel-body"), "the cell's words never reached its panel").to_contain_text(
        "<b>Hull</b>", timeout=PACE_MS
    )
    # Past a hand-over, so every other place the title is drawn has drawn it too.
    page.wait_for_timeout(REDRAWN_MS)
    drawn = page.locator('b:has-text("Hull"), img[src="x"], [onmouseover]')
    expect(drawn, "a cell's title was drawn as markup somewhere on the map").to_have_count(0)


# Marks the map's marks and the drawer's first element as drawn now, and
# counts the readings drawn after it, so a later look can say whether a
# reading built them again.
MARK_DRAWN = """() => {
  document.querySelector('#world g.nodes').dataset.kept = 'yes';
  document.querySelector('#panel-body').firstElementChild.dataset.kept = 'yes';
  const legend = document.querySelector('#panel-body details[data-keep="legend"]');
  legend.open = true;
  legend.querySelector('summary').focus();
  const mark = document.querySelector('.labels g.t-hub:not([display])');
  mark.dataset.kept = 'yes';
  mark.setAttribute('transform', 'translate(0.5,0.5)');
  document.addEventListener('mycelium:modelled', (e) => {
    window.tern = e.detail.model.cells.find((s) => s.address === 'TERN03') || null;
  });
}"""
# Whether the marks and the drawer marked by MARK_DRAWN are still the ones drawn,
# and whether the legend it opened is open and its summary focused.
STILL_DRAWN = """() => {
  const legend = document.querySelector('#panel-body details[data-keep="legend"]');
  return [
    document.querySelector('#world g.nodes').dataset.kept === 'yes',
    document.querySelector('#panel-body').firstElementChild.dataset.kept === 'yes',
    !!legend?.open,
    document.activeElement === legend?.querySelector('summary')];
}"""
# Whether the first network's name shown is the one MARK_DRAWN marked, and
# where it stands: placed again, it would stand by its network rather than
# where MARK_DRAWN nudged it, and written but never placed it has no place.
# None when no network's name is shown at all.
LABEL_KEPT = """() => {
  const mark = document.querySelector('.labels g.t-hub:not([display])');
  return mark ? [mark.dataset.kept === 'yes', mark.getAttribute('transform')] : null;
}"""
NUDGED = "translate(0.5,0.5)"
# Whether the name MARK_DRAWN nudged has been placed since: moved off the
# nudge, or hidden for want of room.
NUDGE_PLACED = """(() => {
  const mark = document.querySelector('.labels g[data-kept]');
  return !!mark && (mark.getAttribute('transform') !== 'translate(0.5,0.5)'
    || mark.hasAttribute('display'));
})()"""
# Where the name MARK_DRAWN nudged stands, None once it is no longer on the
# map, and where the view stands, for a wait on NUDGE_PLACED that ends unmet.
NUDGE_STOOD = """() => {
  const mark = document.querySelector('.labels g[data-kept]');
  return [mark ? mark.getAttribute('transform') ?? 'no place' : null,
    document.querySelector('#world').getAttribute('transform')];
}"""


def zoomed_in(page: Page) -> None:
    """Zoom the map in by its key and wait until the name MARK_DRAWN nudged is placed again.

    The map places the names as it takes the key. A wait that ends unmet says
    which it was: the marked name gone, as names written again leave it, or the
    view where it stood, as a key the map never took leaves it.
    """
    page.locator("#map-view").focus()
    _, view_was = page.evaluate(NUDGE_STOOD)
    page.keyboard.press("+")
    try:
        page.wait_for_function(NUDGE_PLACED, timeout=PACE_MS)
    except PlaywrightTimeoutError as unplaced:
        name_at, view_at = page.evaluate(NUDGE_STOOD)
        name = "is no longer on the map" if name_at is None else f"stands at {name_at}"
        message = (
            f"a zoom never placed the names again: the marked name {name}, "
            f"and the view went from {view_was} to {view_at}"
        )
        raise AssertionError(message) from unplaced


# What TERN03 was in the reading last drawn, for a wait on the one told.
TERN_USED = "window.tern?.usage?.context?.used === 12000"
TERN_MOVING = "window.tern?.standing === 'moving'"
TERN_GONE = "window.tern === null"


def test_a_reading_that_moves_no_shape_is_painted_over_the_map_as_drawn(
    mycelium_opened: Opened, mycelium_node: StandIn
) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    the_map_counts(page, COUNTED, "the map miscounted the realm")
    # The builders are watched apart, and their first answer lays the map
    # out again, so the case marks the map only once they stand on it.
    page.locator("#map-view").focus()
    page.keyboard.press("m")
    builders = page.locator(".labels .t-builder")
    expect(builders, "the builders never stood on the map").to_have_count(len(BUILDERS))
    # Now open, so its legend can be opened and focused as he would.
    page.keyboard.press(".")
    legend = page.locator('#panel-body details[data-keep="legend"] > summary')
    expect(legend, ". never opened Now with its legend").to_be_visible()
    # Opening the drawer fits the whole map clear of it, a glide that places the names as it
    # goes, so the case marks them only once the view stands still.
    settled(page, "the map never stood still once Now opened")
    page.evaluate(MARK_DRAWN)
    *_, focused = page.evaluate(STILL_DRAWN)
    assert focused, "the legend's summary took no focus"
    # The ring is said as an answer the cell owes, and never as one waiting on him,
    # which is what a question waiting once made him read it as.
    expect(
        page.locator('#panel-body details[data-keep="legend"] dd', has_text="An answer owed:"),
        "the legend never said a ring is an answer owed, or let it read as his",
    ).to_contain_text(re.compile("a cell another cell asked something.*, never one waiting on you"))
    # A turn's worth of context, which moves no cell and no network.
    used = {"limit": 1000000, "used": 12000}
    last = "2026-11-16T10:00:00Z"
    turned = {"cost_today": 0.1, "context": used, "turns_today": 2, "last_turn": last}
    mycelium_node.tell("cell", changed=[{"key": "cell:TERN03", "usage": turned}])
    page.wait_for_function(TERN_USED, timeout=PACE_MS)
    kept_marks, kept_drawer, kept_fold, kept_focus = page.evaluate(STILL_DRAWN)
    assert kept_marks, "a reading that moved no shape built the map's marks again"
    assert kept_drawer, "a reading that left the drawer's words built the drawer again"
    assert kept_fold, "a reading that left the drawer's words shut the fold left open"
    assert kept_focus, "a reading that left the drawer's words took the focus off the fold"
    shown = page.evaluate(LABEL_KEPT)
    assert shown, "no network's name was shown after a reading that moved none"
    label_kept, label_at = shown
    assert label_kept, "a reading that named the same things wrote the map's names again"
    assert label_at == NUDGED, f"a reading that moved no name placed the names again: {label_at}"
    # A zoom moves the view, so the same names are placed again.
    zoomed_in(page)
    # TERN03 set moving beside TERN01, which already moves, keeps the shape
    # but not the inks: its nucleus is painted over the marks as drawn.
    mycelium_node.tell("cell", changed=[{"key": "cell:TERN03", "standing": "moving"}])
    page.wait_for_function(TERN_MOVING, timeout=PACE_MS)
    kept_marks, *_ = page.evaluate(STILL_DRAWN)
    assert kept_marks, "a cell set moving in a moving network built the map's marks again"
    painted = [mark["cls"] for mark in page.evaluate(MARKS.format("c:TERN03"))]
    assert "m-nucleus" in painted, f"a restyle left TERN03 unpainted as moving: {painted}"
    # A cell gone changes the shape, so the map is drawn again.
    mycelium_node.tell("cell", gone=["cell:TERN03"])
    page.wait_for_function(TERN_GONE, timeout=PACE_MS)
    kept_marks, *_ = page.evaluate(STILL_DRAWN)
    assert not kept_marks, "a cell gone left the map as it was drawn"
    shown = page.evaluate(LABEL_KEPT)
    assert shown, "no network's name was shown after a cell went"
    label_kept, label_at = shown
    assert not label_kept, "a cell gone left the map's names as they were written"
    assert (label_at or "").startswith("translate("), "the names written again were never placed"
    assert label_at != NUDGED, "the names written again stand where the old ones were nudged"


# The samples in the legend's What Moves, each with how many animations it runs.
SAMPLES_PLAYING = """() => Object.fromEntries(
  [...document.querySelectorAll('#panel-body .moves [data-moves]')].map((row) => [
    row.dataset.moves,
    [...row.querySelectorAll('svg *')].reduce((n, el) => n + el.getAnimations().length, 0)]))"""
SAMPLES = {"flight", "birth", "ended"}
# Two frames on, so whatever a frame would have started has started.
TWO_FRAMES = """() => new Promise((done) =>
  requestAnimationFrame(() => requestAnimationFrame(done)))"""
SAMPLES_STILL = f"Object.values(({SAMPLES_PLAYING})()).every((n) => n === 0)"
# A toggle with no click, as code opening the legend makes, never his hand.
REOPENED = """() => {
  const legend = document.querySelector('#panel-body details[data-keep="legend"]');
  legend.open = false;
  legend.open = true;
}"""
# Marks the legend drawn now, and notes TERN03 in each reading drawn after.
LEGEND_MARKED = """() => {
  document.querySelector('#panel-body details.legend').dataset.kept = 'yes';
  document.addEventListener('mycelium:modelled', (e) => {
    window.tern = e.detail.model.cells.find((s) => s.address === 'TERN03') || null;
  });
}"""
# Whether the legend marked by LEGEND_MARKED is the one drawn, and open.
LEGEND_KEPT = """() => {
  const legend = document.querySelector('#panel-body details.legend');
  return [legend?.dataset.kept === 'yes', !!legend?.open];
}"""
# Scrolls the drawer so the row of `kind` stands at its top, and says where
# its words are: the point a resting pointer sits under once the drawer has
# scrolled back by SCROLLED_PX.
ROW_AT_TOP = """(kind) => {
  const words = document.querySelector(`#panel-body [data-moves="${kind}"] dd`);
  words.scrollIntoView({ block: 'start' });
  const box = words.getBoundingClientRect();
  return [box.x + box.width / 2, box.y + box.height / 2];
}"""
SCROLLED_PX = 120
# When the ended sample's run began, so a run started over on top shows.
ENDED_BEGAN = """() => document.querySelector('#panel-body [data-moves="ended"] svg')
  .getAnimations({ subtree: true }).map((run) => run.startTime)"""
# Which sample's row is under the point given, or null.
ROW_UNDER = """([x, y]) =>
  document.elementFromPoint(x, y)?.closest('[data-moves]')?.dataset.moves ?? null"""


def playing_after_two_frames(page: Page) -> dict[str, int]:
    """How many animations each legend sample runs, two frames on."""
    page.evaluate(TWO_FRAMES)
    playing: dict[str, int] = page.evaluate(SAMPLES_PLAYING)
    return playing


def point_at(page: Page, kind: str) -> dict[str, int]:
    """Point at the words of the sample `kind`, and say what plays two frames on."""
    page.locator(f'#panel-body .moves [data-moves="{kind}"] dd').hover()
    return playing_after_two_frames(page)


def scrolled_under(page: Page, kind: str) -> dict[str, int]:
    """Scroll the row of `kind` under a resting pointer, and say what plays two frames on."""
    x, y = page.evaluate(ROW_AT_TOP, kind)
    page.mouse.move(x, y + SCROLLED_PX)
    page.mouse.wheel(0, -SCROLLED_PX)
    page.wait_for_function(f"({ROW_UNDER})([{x}, {y + SCROLLED_PX}]) === '{kind}'", timeout=PACE_MS)
    return playing_after_two_frames(page)


def test_the_legend_shows_what_moves_moving_only_at_his_word(
    mycelium_opened: Opened, mycelium_node: StandIn
) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    page.locator("#map-view").focus()
    page.keyboard.press(".")
    summary = page.locator('#panel-body details[data-keep="legend"] > summary')
    expect(summary, ". never opened Now with its legend").to_be_visible()
    # Opened by him, the legend plays every sample once.
    summary.click()
    playing = playing_after_two_frames(page)
    assert set(playing) == SAMPLES, f"the legend's What Moves holds {sorted(playing)}"
    idle = sorted(sample for sample, n in playing.items() if not n)
    assert not idle, f"opening the legend left samples still: {idle}"
    page.wait_for_function(SAMPLES_STILL, timeout=PACE_MS)
    # Pointed at, a row plays its own sample and no other; pointed at again
    # while it plays, it carries on rather than starting over on top.
    playing = point_at(page, "ended")
    moving = sorted(sample for sample, n in playing.items() if n)
    assert moving == ["ended"], f"pointing at Ended played {moving}"
    began = page.evaluate(ENDED_BEGAN)
    point_at(page, "birth")
    point_at(page, "ended")
    again = page.evaluate(ENDED_BEGAN)
    assert again == began, f"Ended started over on top of itself: {began} then {again}"
    page.wait_for_function(SAMPLES_STILL, timeout=PACE_MS)
    # A row scrolled under a resting pointer isn't pointed at: Ended, the
    # last, with the marks' rows under it to rest on first.
    playing = scrolled_under(page, "ended")
    assert not any(playing.values()), f"a row scrolled under a resting pointer played {playing}"
    # A toggle with no click plays nothing.
    page.evaluate(REOPENED)
    playing = playing_after_two_frames(page)
    assert not any(playing.values()), f"opening the legend with no click played {playing}"
    # A reading that changes the drawer's words leaves the legend drawn.
    page.evaluate(LEGEND_MARKED)
    mycelium_node.tell("cell", gone=["cell:TERN03"])
    page.wait_for_function(TERN_GONE, timeout=PACE_MS)
    kept, still_open = page.evaluate(LEGEND_KEPT)
    assert kept, "a reading that left the legend's words drew the legend again"
    assert still_open, "a reading shut the legend left open"
    # Asked for less motion, what plays stops, and pointing plays nothing.
    summary.click()
    summary.click()
    page.emulate_media(reduced_motion="reduce")
    playing = playing_after_two_frames(page)
    assert not any(playing.values()), f"less motion asked for left samples moving: {playing}"
    playing = point_at(page, "flight")
    assert not any(playing.values()), f"a sample moved with less motion asked for: {playing}"


# What node.json's cells spent today, as the Spent Today fold lists it under
# its sum, line by line: by machine and network in Now, by network on osprey
# with only the cells that run there, and by branch in the skiff's network.
SPENT_NOW = ["$8.10", "By Machine", "kestrel", "$5.60, 5 cells", "osprey", "$2.50, 3 cells"]
SPENT_NOW_NETWORKS = ["By Network", "Rig the Skiff for the Season", "$6.10, 5 cells"]
SPENT_NOW_CELLS = ["Chart the Harbour", "$2.00, 2 cells", "Its Cells", "Rig The Skiff"]
SPENT_ON_OSPREY = ["$2.50", "By Network", "Chart the Harbour", "$2.00, 2 cells"]
SPENT_ON_OSPREY_CELLS = ["Rig the Skiff for the Season", "$0.50, 1 cell", "Its Cells"]
SPENT_IN_SKIFF = ["$6.10", "By Branch", "Its own cells", "$4.75, 3 cells"]
SPENT_IN_SKIFF_BRANCHES = ["Mend the Sails", "$1.35, 2 cells", "Its Cells", "Rig The Skiff"]


def spent(page: Page) -> list[str]:
    """Open the drawer's Spent Today fold and read its lines after its heading and hint."""
    fold = page.locator("#panel details.spend")
    # A click landing while the drawer is redrawn can be lost, and a redraw
    # keeps an open fold open, so press only while it is shut and wait for it.
    # Shut, the fold says its sum alone, so its heading says what the sum is.
    heading = fold.locator("summary")
    expect(heading, "no Spent Today fold drew, or its sum read as the bill").to_contain_text(
        "at List Prices"
    )
    if fold.get_attribute("open") is None:
        heading.click()
    expect(fold.locator("ul.rows").first, "the Spent Today fold never opened").to_be_visible()
    lines = [line for line in fold.inner_text().splitlines() if line.strip()]
    return lines[1:2] + lines[3:]


def test_a_machines_drawer_opens_its_row_in_the_launcher(mycelium_opened: Opened) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    page.evaluate("location.hash = '#machine=osprey'")
    expect(page.locator("#panel-title"), "osprey's drawer never opened").to_have_text("osprey")
    # Its row's acts are where Joel starts work on it, as the system page's link is.
    link = page.locator("#panel-body").get_by_role("link", name="Open It in the Launcher")
    expect(link, "osprey's drawer didn't open its row").to_have_attribute(
        "href", "mycelium:machine/osprey"
    )


# The skiff's network as two machines feed it in node.json, each cell
# counted where it is drawn: TERN01 is listed in the skiff and in its
# branch but drawn in the branch, so the skiff draws SKIFF1, TERN02 and
# GULL01 as its own. kestrel runs two of those and both of the branch's,
# osprey runs GULL01.
FED_NETWORK = "orchestration.skiff1"
FED_BY = ["kestrel", "feeds it 4 cells", "osprey", "feeds it 1 cell"]


def test_a_network_fed_by_two_machines_lists_each_with_its_cells(
    mycelium_opened: Opened,
) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    page.evaluate(f"location.hash = '#net={FED_NETWORK}'")
    body = page.locator("#panel-body")
    expect(body, "the skiff's drawer miscounted its cells or machines").to_contain_text(
        "A network of 3 cells, with 2 more in 1 branch, fed by 2 machines.", timeout=PACE_MS
    )
    # A network belongs to no machine, so its drawer lists every one that
    # feeds it, its branch's cells counted in.
    rows = body.locator("h3:text-is('Its Machines') + ul.rows li")
    expect(rows, "the skiff's drawer didn't list both machines").to_have_count(2)
    lines = [line for row in rows.all_inner_texts() for line in row.splitlines() if line]
    assert lines == FED_BY, f"Its Machines read {lines}, not {FED_BY}"
    # Each opens that machine's own drawer.
    rows.nth(1).get_by_role("button").click()
    expect(page.locator("#panel-title"), "osprey's row didn't open osprey").to_have_text("osprey")


def test_a_kept_cloud_machine_says_so_and_opens_its_row(
    browser: Browser, lent_served: Served
) -> None:
    root, _ = lent_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}#machine=osprey", SIZES[-1], "light")
    try:
        page = opened.page
        the_map_stands(page, "live")
        body = page.locator("#panel-body")
        expect(body.locator(".carries"), "osprey didn't say it was kept").to_contain_text(
            "A cloud machine, kept until you let it go. A cord runs from it"
        )
        expect(
            body.locator(".health"), "osprey's health counted down a kept lease"
        ).to_contain_text("kept until you let it go")
        link = body.get_by_role("link", name="Open It in the Launcher")
        expect(link, "a cloud machine's drawer didn't open its row").to_have_attribute(
            "href", "mycelium:machine/osprey"
        )
        # It is no device on the home network, so the network page has no row.
        expect(
            body.get_by_role("link", name="osprey on the network page"),
            "a cloud machine linked the home network's page",
        ).to_have_count(0)
        # A cell on it says so where it says the machine it runs on, and in
        # its machine's row.
        page.evaluate("location.hash = '#cell=GULL01'")
        kept = "on osprey, a cloud machine, kept until you let it go"
        expect(body, "GULL01 didn't say its machine was kept").to_contain_text(kept)
        row = body.locator(".rows .row", has=page.locator(".name", has_text=re.compile("^osprey$")))
        expect(row, "GULL01's machine row counted down a kept lease").to_contain_text(
            "a cloud machine, kept until you let it go"
        )
    finally:
        opened.close()


def test_new_work_from_a_machines_drawer_starts_on_it_until_unticked(
    mycelium_opened: Opened,
) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    page.evaluate(TALK_HELD)
    page.evaluate("location.hash = '#machine=osprey'")
    expect(page.locator("#panel-title"), "osprey's drawer never opened").to_have_text("osprey")
    here = page.locator("#panel-body").get_by_role("button", name="Start New Work Here")
    here.click()
    expect(page.locator("#sprout-on-words"), "osprey wasn't offered").to_have_text("On osprey")
    expect(page.locator("#sprout-from-line"), "a machine offered a cell").to_be_hidden()
    page.keyboard.type("tidy the rows")
    page.keyboard.press("Enter")
    handed = page.evaluate("window.talkedTo")
    want = "mycelium:sprout?words=tidy%20the%20rows&on=osprey"
    assert handed == want, f"the machine's drawer handed {handed}, not {want}"
    expect(page.locator("#where"), "the hand-off didn't name its machine").to_have_text(
        f"{HANDED}, on osprey{HANDED_END}"
    )
    expect(here, "the keys didn't go back to the drawer's button").to_be_focused()
    # Words kept to send again go back to the machine they went to, even
    # under another machine's drawer, as they go from the cell they did.
    on = page.locator("#sprout-on-words")
    page.evaluate("location.hash = '#machine=kestrel'")
    expect(page.locator("#panel-title"), "kestrel's drawer never opened").to_have_text("kestrel")
    sent_again(page, want)
    page.locator("#map-view").focus()
    page.keyboard.press("s")
    expect(on, "the kept words lost their machine").to_have_text("On osprey")
    # New words over them are new work, on the machine open now.
    page.locator("#sprout").fill("fresh")
    expect(on, "new words kept the old machine").to_have_text("On kestrel")
    sent_as(page, "fresh", "mycelium:sprout?words=fresh&on=kestrel")
    # Escape lets the words go, so s offers the open drawer's machine.
    page.locator("#map-view").focus()
    page.keyboard.press("s")
    page.keyboard.press("Escape")
    page.locator("#map-view").focus()
    page.keyboard.press("s")
    expect(page.locator("#sprout"), "Escape kept the words").to_have_value("")
    expect(on, "s didn't offer the open machine").to_have_text("On kestrel")
    sent_as(page, "here", "mycelium:sprout?words=here&on=kestrel")
    # A tick lets it go, so the work starts where new work does when Joel
    # names none.
    page.locator("#map-view").focus()
    page.keyboard.press("s")
    page.locator("#sprout-on").uncheck()
    sent_as(page, "anywhere", "mycelium:sprout?words=anywhere")
    # Words that went on no machine come back on none, under any drawer.
    page.locator("#map-view").focus()
    page.keyboard.press("s")
    expect(page.locator("#sprout-on-line"), "unticked words found a machine").to_be_hidden()
    page.keyboard.press("Escape")
    # The whole map names no machine.
    page.evaluate("location.hash = ''")
    expect(page.locator("#panel-body [data-sprout-on]"), "a drawer stayed").to_have_count(0)
    page.locator("#map-view").focus()
    page.keyboard.press("s")
    expect(page.locator("#sprout-on-line"), "the whole map offered a machine").to_be_hidden()


def test_new_works_words_kept_for_a_machine_that_left_go_with_it(
    mycelium_opened: Opened, mycelium_node: StandIn
) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    page.evaluate(TALK_HELD)
    page.evaluate("location.hash = '#machine=osprey'")
    expect(page.locator("#panel-title"), "osprey's drawer never opened").to_have_text("osprey")
    page.locator("#panel-body").get_by_role("button", name="Start New Work Here").click()
    page.keyboard.type("last")
    page.keyboard.press("Enter")
    page.evaluate("location.hash = '#machine=kestrel'")
    expect(page.locator("#panel-title"), "kestrel's drawer never opened").to_have_text("kestrel")
    osprey = page.locator('#world [data-key="m:osprey"]')
    expect(osprey, "the map didn't draw osprey").to_have_count(1)
    mycelium_node.tell("machine", gone=["machine:osprey"])
    expect(osprey, "the map kept a machine that left").to_have_count(0, timeout=PACE_MS)
    # Sent to the machine open now, they'd start work where Joel didn't ask.
    page.locator("#map-view").focus()
    page.keyboard.press("s")
    expect(page.locator("#sprout"), "words for a gone machine came back").to_have_value("")
    expect(page.locator("#sprout-on-words"), "s didn't offer the open machine").to_have_text(
        "On kestrel"
    )


def test_new_works_words_from_a_gone_cell_never_take_the_open_machine(
    mycelium_opened: Opened, mycelium_node: StandIn
) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    page.evaluate(TALK_HELD)
    page.evaluate(f"location.hash = '#cell={NEEDING[1]}'")
    page.locator("#panel-body").get_by_role("button", name="Start New Work From It").click()
    page.keyboard.type("orphan")
    page.keyboard.press("Enter")
    page.evaluate("location.hash = '#machine=kestrel'")
    expect(page.locator("#panel-title"), "kestrel's drawer never opened").to_have_text("kestrel")
    mycelium_node.tell("cell", gone=[f"cell:{NEEDING[1]}"])
    the_map_counts(page, "7 cells, 2 moving", "the gone cell was still counted")
    # Words that went on no machine go again on none, though their cell
    # has left and a machine's drawer is open: sent on kestrel, they'd
    # start work where Joel never asked.
    sent_again(page, "mycelium:sprout?words=orphan")
    # New words typed over ones kept from a gone cell are new work, so
    # they go on the open drawer's machine, as a fresh line's would.
    page.evaluate("location.hash = '#cell=HERON2'")
    page.locator("#panel-body").get_by_role("button", name="Start New Work From It").click()
    page.keyboard.type("stray")
    page.keyboard.press("Enter")
    mycelium_node.tell("cell", gone=["cell:HERON2"])
    heron = page.locator('#world [data-key="c:HERON2"]')
    expect(heron, "the map kept a cell that left").to_have_count(0, timeout=PACE_MS)
    page.evaluate("location.hash = '#machine=kestrel'")
    expect(page.locator("#panel-title"), "kestrel's drawer never opened").to_have_text("kestrel")
    page.locator("#map-view").focus()
    page.keyboard.press("s")
    expect(page.locator("#sprout"), "the gone cell's words never came back").to_have_value("stray")
    expect(page.locator("#sprout-on-line"), "kept words took the open machine").to_be_hidden()
    page.locator("#sprout").fill("mended")
    expect(page.locator("#sprout-on-words"), "new words didn't take the open machine").to_have_text(
        "On kestrel"
    )
    page.evaluate("window.talkedTo = null")
    sent_as(page, "mended", "mycelium:sprout?words=mended&on=kestrel")


def test_new_works_machine_that_leaves_while_the_line_is_open_is_let_go_at_return(
    mycelium_opened: Opened, mycelium_node: StandIn
) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    page.evaluate(TALK_HELD)
    page.evaluate("location.hash = '#machine=osprey'")
    expect(page.locator("#panel-title"), "osprey's drawer never opened").to_have_text("osprey")
    page.locator("#panel-body").get_by_role("button", name="Start New Work Here").click()
    page.keyboard.type("late")
    osprey = page.locator('#world [data-key="m:osprey"]')
    mycelium_node.tell("machine", gone=["machine:osprey"])
    expect(osprey, "the map kept a machine that left").to_have_count(0, timeout=PACE_MS)
    page.evaluate("window.talkedTo = null")
    # A Return held a little long repeats; the repeat must send nothing
    # before Joel has read why the machine went.
    page.locator("#sprout").focus()
    page.keyboard.down("Enter")
    page.keyboard.down("Enter")
    page.keyboard.up("Enter")
    assert page.evaluate("window.talkedTo") is None, "the words went on, held Return or not"
    expect(page.locator("#sprout-on-line"), "the gone machine stayed offered").to_be_hidden()
    expect(page.locator("#where"), "the map didn't say the machine left").to_have_text(LEFT_OSPREY)
    sent_as(page, "late", "mycelium:sprout?words=late")


def test_what_each_spent_today_is_listed_most_first(mycelium_opened: Opened) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    page.locator("#map-view").focus()
    page.keyboard.press(".")
    now = SPENT_NOW + SPENT_NOW_NETWORKS + SPENT_NOW_CELLS
    said = spent(page)
    assert said[: len(now)] == now, f"Now's fold misread what was spent: {said}"
    page.evaluate("location.hash = '#machine=osprey'")
    expect(page.locator("#panel-title"), "osprey's drawer never opened").to_have_text("osprey")
    osprey = SPENT_ON_OSPREY + SPENT_ON_OSPREY_CELLS
    said = spent(page)
    assert said[: len(osprey)] == osprey, (
        f"osprey's fold should count only the cells that run there: {said}"
    )
    page.evaluate("location.hash = '#net=orchestration.skiff1'")
    expect(page.locator("#panel-title"), "the skiff's drawer never opened").to_have_text(
        "Rig the Skiff for the Season"
    )
    skiff = SPENT_IN_SKIFF + SPENT_IN_SKIFF_BRANCHES
    said = spent(page)
    assert said[: len(skiff)] == skiff, (
        f"the skiff's fold should count its own cells beside its branch: {said}"
    )


def day_clock(said: object, now: datetime) -> str:
    """Say a time within a day of `now` as when.ts's dayClock does, in the browser's zone."""
    t = datetime.fromisoformat(str(said)).astimezone()
    days = (t.date() - now.astimezone().date()).days
    assert abs(days) <= 1, f"day_clock says only times within a day of now, not {said!r}"
    hm = f"{t:%H:%M}"
    return {0: hm, -1: f"yesterday at {hm}", 1: f"tomorrow at {hm}"}[days]


def test_what_waits_and_what_holds_are_said_as_the_node_judges(
    browser: Browser, waiting_served: Served, waiting_node: StandIn
) -> None:
    root, _ = waiting_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}", SIZES[-1], "dark")
    try:
        page = opened.page
        the_map_stands(page, "live")
        page.locator("#map-view").focus()
        page.keyboard.press(".")
        body = page.locator("#panel-body")
        expect(body, "Now never listed the holds standing").to_contain_text("Holds Standing")
        lines = [line for line in body.inner_text().splitlines() if line.strip()]
        # The page says each against its reading's time, which falls between
        # the realm being built and now, so either end's words will do.
        read = datetime.now(UTC)
        asked, held = (waiting_node.records["unanswered"][f"unanswered:{k}"] for k in WAITS)
        since = datetime.fromisoformat(str(asked["since"]))
        ends = (since + ASKED_AGO, read)
        ages = range(round(ASKED_AGO / MINUTE), round((read - since) / MINUTE) + 1)
        reach = [f"{HELD_WORDS} since {day_clock(held['since'], at)}" for at in ends]
        until = [f"until {day_clock(held['until'], at)} at most" for at in ends]
        first = lines.index("Answers Owed") if "Answers Owed" in lines else len(lines)
        glance = next(n for n, line in enumerate(lines) if line.startswith("Your whole network"))
        assert first < glance, f"Now should say what holds the flow before the glance: {lines}"
        said = lines[first : first + 6]
        assert said[:2] == ["Answers Owed", WAITED_SHORT], f"Now misread who owes: {said}"
        assert said[2:3] in [[ASKED_WORDS.format(age)] for age in ages], (
            f"Now misread the question waiting: {said}"
        )
        assert said[3:5] == ["Holds Standing", HOLDER_SHORT], f"Now misread who holds: {said}"
        held_words = [f"{one}, {other}" for one, other in zip(reach, until, strict=True)]
        assert said[5:] in [[words] for words in held_words], f"Now misread the hold: {said}"
        page.evaluate(f"location.hash = '#cell={WAITED}'")
        title = page.locator("#panel-title")
        expect(title, f"{WAITED}'s drawer never opened").to_have_text(WAITED_SHORT)
        waits = f"hasn't answered {ASKER_SHORT}'s question of"
        owed = [f"{waits} {day_clock(asked['since'], at)}" for at in ends]
        expect(body, f"{WAITED}'s health left out the question waiting on it").to_contain_text(
            re.compile("|".join(map(re.escape, owed)))
        )
    finally:
        opened.close()


PAINTED = "document.getElementById('map-ground').painted()"


def test_every_cell_is_drawn_until_too_small_to_read(mycelium_opened: Opened) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    page.locator("#map-view").focus()
    page.keyboard.press("0")
    settled(page, "0 didn't fit the whole map")
    page.keyboard.press("o")
    *_, k = settled(page, "o didn't step out from the whole map")
    assert FOLD_PX <= k * CELL_R < STEPPED_PX, (
        f"one step out drew a cell {k * CELL_R:.2f} px round, not the case this reads"
    )
    cells = page.locator("#world circle.cell")
    expect(cells, "a step out folded cells big enough to read").to_have_count(CELLS)
    assert page.evaluate(f"{PAINTED}.folded") == 0, "a step out folded a network"
    # Far enough out, a cell is too small to read as one and its network
    # folds, all but the one the walk points at.
    while k * CELL_R >= FOLD_PX:
        page.keyboard.press("o")
        *_, further = settled(page, "o didn't step further out")
        assert further < k, f"the map stopped stepping out at a cell {k * CELL_R:.2f} px round"
        k = further
    page.wait_for_function(f"{PAINTED}.folded > 0", timeout=PACE_MS)
    assert cells.count() < CELLS, "every cell was drawn too small to read"


# One cell of each kind node.json holds: a receptor, a moving session
# leading a network, a stuck one leading another, and a quiet one that
# leads none.
SENSOR = f"c:{FED_RECEPTOR}"
LEADER = f"c:{FED_CELL}"
STUCK_LEADER = f"c:{GROWN_CELL}"
WORKER = "c:TERN03"
MARKS = "document.getElementById('map-ground').marksOf({!r})"
LOOKED = "(look) => { document.documentElement.dataset.theme = look; }"

type Mark = dict[str, str | float | None]


def marks_of(page: Page, key: str) -> list[Mark]:
    """Read what one cell's marks are painted in, failing when none were drawn."""
    marks: list[Mark] = page.evaluate(MARKS.format(key))
    assert marks, f"{key} wasn't drawn"
    return marks


def paints(marks: list[Mark]) -> set[str | float | None]:
    """Every ink a cell's marks are painted in, fill or stroke."""
    return {ink for mark in marks for ink in (mark["fill"], mark["stroke"]) if ink}


def membrane_of(marks: list[Mark]) -> Mark:
    """Find a session's membrane among its marks."""
    membrane = next((mark for mark in marks if str(mark["cls"]).startswith("m-membrane")), None)
    assert membrane, f"a session was drawn with no membrane: {marks}"
    return membrane


# A cell keeps its strokes' widths as the map steps out while the cell
# shrinks, so what tells one kind from another a few pixels across is its
# inks and widths, which read the same at every zoom; these are read in
# each look, since each sets its own.
@pytest.mark.parametrize("look", ["dark", "light"])
def test_each_kind_of_cell_is_painted_apart(
    mycelium_opened: Opened, mycelium_node: StandIn, look: str
) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    opened_in = next(m for m in marks_of(page, WORKER) if m["cls"] == "m-quiet")["stroke"]
    page.evaluate(LOOKED, look)
    worker = marks_of(page, WORKER)
    dot = next((mark for mark in worker if mark["cls"] == "m-quiet"), None)
    assert dot, f"the quiet worker {WORKER} was drawn with no quiet dot: {worker}"
    gold = dot["stroke"]
    assert gold, f"the worker's quiet dot had no ink: {worker}"
    # The page opens dark, so the light look must have changed the inks,
    # or every comparison below would only read the dark ones again.
    assert (gold == opened_in) == (look == "dark"), (
        f"the {look} look painted the dot {gold}, opened in {opened_in}"
    )
    # A session's dot is its gold, which is most of what shows of a cell
    # a few pixels across, so a receptor carries none of it, quiet or
    # reading.
    quiet = marks_of(page, SENSOR)
    assert any(mark["cls"] == "m-sensed" and mark["stroke"] for mark in quiet), (
        f"a quiet receptor was drawn with no dot: {quiet}"
    )
    assert gold not in paints(quiet), f"a quiet receptor was painted in a session's ink: {quiet}"
    mycelium_node.tell("cell", changed=[{"key": f"cell:{FED_RECEPTOR}", "state": "reading"}])
    # Waited on by the quiet dot going, whatever the reading one is drawn as.
    page.wait_for_function(
        f"!{MARKS.format(SENSOR)}.some((mark) => mark.cls === 'm-sensed')", timeout=PACE_MS
    )
    reading = marks_of(page, SENSOR)
    assert gold not in paints(reading), (
        f"a reading receptor was painted in a session's ink: {reading}"
    )
    # A leader's membrane is in that gold, and heavier than a worker's.
    led, worked = membrane_of(marks_of(page, LEADER)), membrane_of(worker)
    assert led["stroke"] == gold, f"the leader's membrane wasn't in its dot's ink: {led}"
    assert worked["stroke"] != gold, f"a worker's membrane was in a leader's ink: {worked}"
    assert float(led["width"] or 0) > float(worked["width"] or 0), (
        f"the leader's membrane was no heavier than a worker's: {led}, {worked}"
    )
    # A leader that is stuck keeps the ring that says so.
    stuck = membrane_of(marks_of(page, STUCK_LEADER))
    assert stuck["stroke"] not in {gold, worked["stroke"]}, (
        f"a stuck leader lost its stuck ring: {stuck}"
    )
    # The drawer's rows mark a leader as the map does.
    page.evaluate("location.hash = '#net=orchestration.skiff1'")
    expect(
        page.locator(f".row[data-go='cell={FED_CELL}'] .glyph .m-leads").first,
        "the drawer's row didn't mark the leader",
    ).to_be_attached()


def test_a_line_thins_as_the_map_steps_out_past_its_own_size(mycelium_opened: Opened) -> None:
    page = mycelium_opened.page
    the_map_stands(page, "live")
    page.locator("#map-view").focus()
    page.keyboard.press("0")
    *_, k = settled(page, "0 didn't fit the whole map")
    while k < 1:
        page.keyboard.press("i")
        *_, nearer = settled(page, "i didn't step in")
        assert nearer > k, f"the map stopped stepping in at {k:.3f}"
        k = nearer
    painted = page.evaluate(PAINTED)
    assert painted["widestCarried"] > HAIRLINE_PX, (
        f"at {k:.3f} the widest line carried {painted['widestCarried']} px, too few to tell"
    )
    # A canvas holds a line's width at single precision, so widths match to
    # a hundredth rather than exactly.
    assert painted["widest"] == pytest.approx(painted["widestCarried"], abs=0.01), (
        f"at its own size or nearer, {k:.3f}, a line was drawn {painted['widest']} px"
        f" though it carries {painted['widestCarried']} px"
    )
    while k >= THINNED_UNDER:
        page.keyboard.press("o")
        *_, further = settled(page, "o didn't step out")
        assert further < k, f"the map stopped stepping out at {k:.3f}"
        k = further
    painted = page.evaluate(PAINTED)
    carried, drawn = painted["widestCarried"], painted["widest"]
    assert carried > HAIRLINE_PX, f"the widest line carried {carried} px, too few to thin"
    # How far each line thins is the unit cases' (lines.test.ts); here, that
    # the drawing thins the heaviest under what it carries but over the
    # hairline the lighter ones are drawn at, so it still reads heavier.
    assert HAIRLINE_PX + THICKER_BY < drawn < carried - THICKER_BY, (
        f"stepped out to {k:.3f}, the widest line, {carried:.2f} px for what it carries,"
        f" was drawn {drawn:.2f} px, not thinned between a hairline and that"
    )
    cell, cell_carried = painted["cellWidest"], painted["cellWidestCarried"]
    assert cell == pytest.approx(cell_carried, abs=0.01), (
        f"stepped out to {k:.3f}, a cell's mark carrying {cell_carried:.2f} px was drawn"
        f" {cell:.2f} px, though a cell's marks shrink with it and never thin"
    )


def test_talk_between_two_networks_is_one_line_until_it_or_a_cell_it_touches_opens(
    browser: Browser, talking_served: Served
) -> None:
    root, _ = talking_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}", SIZES[-1], "dark")
    try:
        page = opened.page
        the_map_stands(page, "live")
        page.wait_for_function(f"{PAINTED}.said === {len(TALKERS)}", timeout=PACE_MS)
        cells = page.locator("#world circle.cell")
        expect(cells, "the realm's cells folded").to_have_count(CELLS)
        painted = page.evaluate(PAINTED)
        assert painted["folded"] == 0, "a network folded, so one line proves no gathering"
        assert painted["talks"] == ["m-talk warm2 faint"], (
            f"the talk between two networks was drawn as {painted['talks']}, not one faint"
            " line as warm as its warmest pair"
        )
        ends = painted["talkEnds"]
        assert all(end.startswith("h:") for end in ends), f"gathered talk ran to {ends}, not hubs"
        # A network open brightens the line it touches, and keeps it one.
        page.evaluate(f"location.hash = '#net={TALKED_WITH}'")
        page.wait_for_function(
            f"!{PAINTED}.talks.some((t) => t.includes('faint'))", timeout=PACE_MS
        )
        drawn = page.evaluate(f"{PAINTED}.talks")
        assert drawn == ["m-talk warm2"], f"a network open drew its talk as {drawn}"
        # The line open spreads into the pairs it stands for, its own lit.
        pair = "encodeURIComponent('c:HERON2|c:TERN03')"
        page.evaluate(f"location.hash = '#talk=' + {pair}")
        page.wait_for_function(f"{PAINTED}.talk === {len(TALKERS)}", timeout=PACE_MS)
        drawn = sorted(page.evaluate(f"{PAINTED}.talks"))
        assert drawn == ["m-talk warm1 lit", "m-talk warm2"], f"a talk open drew {drawn}"
        ends = page.evaluate(f"{PAINTED}.talkEnds")
        assert all(end.startswith("c:") for end in ends), f"a talk open drew lines to {ends}"
        page.evaluate(f"location.hash = '#cell={HEARD}'")
        page.wait_for_function(
            f"{PAINTED}.talks.filter((t) => !t.includes('faint')).length === {len(TALKERS)}",
            timeout=PACE_MS,
        )
        found = page.evaluate((HERE / "site-checks.js").read_text())
        assert found == [], f"site-checks.js on a realm with talk found {found}"
    finally:
        opened.close()


def test_the_map_keeps_to_its_budget(browser: Browser, mycelium_served: Served) -> None:
    root, _ = mycelium_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}", SIZES[-1], "dark")
    try:
        the_map_stands(opened.page, "live")
        the_map_counts(opened.page, COUNTED, "the map didn't draw")
        opened.keeps_to(BUDGET)
        the_map_stands(opened.page, "live")
    finally:
        opened.close()


# A watch set before the page's own scripts run, since what they paint onto
# a canvas or load off the document leaves nothing to read afterwards. It
# notes each picture painted onto a canvas, by drawImage or as a pattern:
# an image, a bitmap, a video, or a canvas that holds one, though a canvas
# of paths, text and gradients alone draws freely. It notes each bitmap
# decoded, each address an image is given, in the document or not, and
# what each blob address made holds, which is all a blob's address says.
WATCHING_RASTERS = r"""(() => {
  const watch = { painted: [], decoded: [], given: [], blobs: {} };
  watch.absolute = (address) => {
    try {
      return new URL(address, document.baseURI).href;
    } catch {
      return address;
    }
  };
  // A srcset's candidates are split by commas after an address, never in
  // one, since a data address holds commas of its own.
  watch.candidates = (srcset) => {
    const found = [];
    let wanted = true;
    for (const token of srcset.match(/\S+/gu) ?? []) {
      if (wanted) {
        found.push(token.replace(/,+$/u, ""));
        wanted = token.endsWith(",");
      } else if (token.endsWith(",")) {
        wanted = true;
      }
    }
    return found.filter(Boolean);
  };
  Object.defineProperty(window, "rasterWatch", { value: watch });
  const named = (source) =>
    `${source?.constructor?.name ?? source} ${source?.currentSrc || source?.src || ""}`.trim();
  const holding = new WeakSet();
  const canvases = [globalThis.HTMLCanvasElement, globalThis.OffscreenCanvas].filter(Boolean);
  const picture = (source) =>
    canvases.some((kind) => source instanceof kind) ? holding.has(source) : source != null;
  const contexts = [
    globalThis.CanvasRenderingContext2D,
    globalThis.OffscreenCanvasRenderingContext2D,
  ].filter(Boolean);
  for (const context of contexts) {
    for (const method of ["drawImage", "createPattern"]) {
      const own = context.prototype[method];
      context.prototype[method] = function (source, ...rest) {
        if (picture(source)) {
          watch.painted.push(`${method} of ${named(source)}`);
          holding.add(this.canvas);
        }
        return own.call(this, source, ...rest);
      };
    }
  }
  const decode = globalThis.createImageBitmap;
  globalThis.createImageBitmap = function (source, ...rest) {
    watch.decoded.push(source instanceof Blob ? `Blob ${source.type}` : named(source));
    return decode.call(this, source, ...rest);
  };
  const objectURL = URL.createObjectURL;
  URL.createObjectURL = function (made) {
    const address = objectURL.call(this, made);
    watch.blobs[address] = made instanceof Blob ? made.type.toLowerCase() : "media";
    return address;
  };
  const give = (name, value) => {
    const said = String(value);
    const addresses = /srcset/iu.test(name) ? watch.candidates(said) : [said];
    watch.given.push(...addresses.filter(Boolean).map(watch.absolute));
  };
  for (const name of ["src", "srcset"]) {
    const own = Object.getOwnPropertyDescriptor(HTMLImageElement.prototype, name);
    Object.defineProperty(HTMLImageElement.prototype, name, {
      ...own,
      set(value) {
        give(name, value);
        own.set.call(this, value);
      },
    });
  }
  const setAttribute = Element.prototype.setAttribute;
  Element.prototype.setAttribute = function (name, value) {
    if (this instanceof HTMLImageElement && /^src(set)?$/iu.test(name)) {
      give(name, value);
    }
    return setAttribute.call(this, name, value);
  };
})();"""
# What the watch saw, with every picture the document shows as an image and
# every address a style paints from, on an element or its ::before and
# ::after, in each property that takes a picture; or null when no watch was
# set. Which of them is a raster is judged by what each address holds.
RASTERS = r"""() => {
  const watch = window.rasterWatch;
  if (watch === undefined) {
    return null;
  }
  const shown = [...document.querySelectorAll("img, picture source, image, input[type=image]")]
    .flatMap((each) => [
      each.currentSrc,
      each.getAttribute("src"),
      each.getAttribute("href") ?? each.getAttribute("xlink:href"),
      ...watch.candidates(each.getAttribute("srcset") ?? ""),
    ])
    .filter(Boolean)
    .map((address) => ["shown", watch.absolute(address)]);
  const given = watch.given.map((address) => ["given", address]);
  const url = /url\("?([^")]*)"?\)/gu;
  const properties = [
    "background-image",
    "content",
    "list-style-image",
    "border-image-source",
    "mask-image",
    "cursor",
  ];
  const styled = [...document.querySelectorAll("*")].flatMap((each) =>
    [null, "::before", "::after"].flatMap((pseudo) => {
      const style = getComputedStyle(each, pseudo);
      return properties.flatMap((property) =>
        [...style.getPropertyValue(property).matchAll(url)].map((found) => [
          `${each.localName}${pseudo ?? ""} ${property}`,
          found[1],
        ])
      );
    })
  );
  return {
    painted: watch.painted,
    decoded: watch.decoded,
    blobs: watch.blobs,
    shown: [...shown, ...given],
    styled,
  };
}"""
# What an SVG says it is, in its answer or its data address; every other
# picture is a raster, and one with no answer yet can't show it isn't one.
VECTOR = "image/svg+xml"
UNANSWERED = "unanswered"


class Fetched:
    """Every file a tab asks for from when this is made, and what kind each answer says it is."""

    def __init__(self, page: Page) -> None:
        """Listen on `page` for what it asks for and what it's answered."""
        self.asked: list[tuple[str, str]] = []
        self.kinds: dict[str, str] = {}
        page.on("request", self._asked)
        page.on("response", self._answered)

    def _asked(self, request: Request) -> None:
        self.asked.append((request.url, request.resource_type))

    def _answered(self, response: Response) -> None:
        said = response.headers.get("content-type", "")
        self.kinds[response.url] = said.split(";", 1)[0].strip().lower()


def kind_of(address: str, kinds: Mapping[str, str]) -> str:
    """Say what `address` holds: what its data says, else what its blob or its answer said."""
    if address.startswith("data:"):
        return address.removeprefix("data:").split(",", 1)[0].split(";", 1)[0].strip().lower()
    return kinds.get(address.split("#", 1)[0], UNANSWERED)


def rasters(page: Page, fetched: Fetched) -> dict[str, list[str]]:
    """Say each raster the page fetched, showed, styled, decoded or painted on a canvas."""
    seen = page.evaluate(RASTERS)
    assert seen is not None, "no raster watch was set before the page loaded, so none was seen"
    kinds = fetched.kinds | seen["blobs"]

    def raster(address: str) -> bool:
        return kind_of(address, kinds) != VECTOR

    # A file is a picture when the browser fetched it as one, from an image
    # or a style, or when its answer says it is, whatever its name.
    pictures = [
        address
        for address, fetched_as in fetched.asked
        if fetched_as == "image" or kinds.get(address, "").startswith("image/")
    ]
    return {
        "fetched": [address for address in pictures if raster(address)],
        "shown": [f"{how} {address}" for how, address in seen["shown"] if raster(address)],
        "styled": [f"{where} {address}" for where, address in seen["styled"] if raster(address)],
        "decoded": seen["decoded"],
        "painted": seen["painted"],
    }


def test_the_map_is_drawn_as_vectors_with_no_raster_picture(
    browser: Browser, mycelium_served: Served
) -> None:
    """The map is drawn from shapes, never a picture (Joel, 14 November: "stick to svgs")."""
    root, _ = mycelium_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}", SIZES[-1], "dark")
    try:
        page = opened.page
        # Opened loads the page as it opens, before a script can be set to
        # run ahead of the page's own, so the page is loaded once more with
        # the watch in place, and heard from then on.
        fetched = Fetched(page)
        page.add_init_script(WATCHING_RASTERS)
        page.reload()
        the_map_stands(page, "live")
        the_map_counts(page, COUNTED, "the map didn't draw")
        found = rasters(page, fetched)
        assert not any(found.values()), f"the map fetched, showed or painted a raster: {found}"
    finally:
        opened.close()


@pytest.mark.parametrize("look", LOOKS)
@pytest.mark.parametrize("size", SIZES)
def test_the_map_passes_the_skills_page_checks_and_its_own(
    browser: Browser, mycelium_served: Served, size: tuple[int, int], look: str
) -> None:
    root, _ = mycelium_served
    opened = Opened(browser, f"{root}mycelium/{BY_QUESTS}", size, look)
    try:
        the_map_stands(opened.page, "live")
        the_map_counts(opened.page, COUNTED, "the map didn't draw")
        opened.passes_the_skills_checks()
        # The map's own, after the skill's, since it opens things through the hash.
        found = opened.page.evaluate((HERE / "site-checks.js").read_text())
        assert found == [], f"site-checks.js at {size} in the {look} look found {found}"
    finally:
        opened.close()


# On 5 December Joel said the map "seems to rely on hub and spoke quest
# hierarchies. that was never our intent. the map should show which cells
# create which cells, and which cells have formed communication pathways."
# So the map, opened at its own address, lays its cells out by those two
# and nothing else. The realm above with who made whom and who talks with
# whom said: SKIFF1 made TERN01 and TERN02, TERN01 made TERN03, HERON2
# talks most with HERON1, and HERON1 with TERN02 as well, which places
# nothing since TERN02 stands by its maker. GULL01 made none, was made by none and
# talks with none, and stands alone though its orchestrator started it:
# the node says that of a cell from its quest (`presence`), which is quest
# parentage under another name.
MADE_BY = {"TERN01": "SKIFF1", "TERN02": "SKIFF1", "TERN03": "TERN01"}
TALKING = {("HERON1", "HERON2"): 2, ("HERON1", "TERN02"): 1}
STOOD_BY = ["HERON1", "SKIFF1", "TERN01"]
ON_ITS_OWN = "GULL01"
ON_ITS_OWN_TITLE = "Paint the Hull"
STANDS = (
    "3 stand by the cell that made them, 1 by a cell they talk with, "
    "2 by no other and 1 alone. The node says which cell made 3 of the 7"
)
# What the map says where the node says nothing of who talks with whom.
NOT_TOLD_OF_TALK = "this node does not say who talked with whom over the last day"
# What a cell kept where it stood says, once it talks more with another.
STOOD_SINCE = "a cell it talks with, where it has stood since it talked with that one most"
# A tie too faint to be drawn for itself, between the cell that otherwise
# stands alone and one standing by its maker.
FAINT = {(ON_ITS_OWN, HEARD): 0.1}
# Words for what a map laid out by its cells never draws.
NEVER_DRAWN = re.compile(r"\b(cord|hub|hypha|hyphae)s?\b", re.IGNORECASE)
PAINTED = "document.getElementById('map-ground').painted()"
# Where the middle of each cell's mark is on the page, by its key.
EACH_CELL_PLACED = """() => Object.fromEntries(
  [...document.querySelectorAll('#world circle.cell.m-hit')].map((mark) => {
    const box = mark.getBoundingClientRect();
    const [x, y] = [box.x + box.width / 2, box.y + box.height / 2];
    return [mark.dataset.key, [Math.round(x), Math.round(y)]];
  }),
)"""
# Where each cell's mark is on the map itself, by its key: its seat, which
# no pan, zoom or line of the page above the map moves.
EACH_CELL_SEATED = """() => Object.fromEntries(
  [...document.querySelectorAll('#world circle.cell.m-hit')].map((mark) => {
    return [mark.dataset.key, [mark.getAttribute('cx'), mark.getAttribute('cy')]];
  }),
)"""


def tie(one: str, other: str, strength: float) -> dict[str, object]:
    """Say the tie between `one` and `other` as the node does, heard now."""
    heard = int(datetime.now(UTC).timestamp() * 1000)
    return {"key": f"tie:{one}~{other}", "heard": heard, "strength": strength, "today": [1, 1]}


def made_and_talking(
    *, quests: bool = True, talk: Mapping[tuple[str, str], float] | None = TALKING
) -> dict[str, list[dict[str, object]]]:
    """Node.json's realm with MADE_BY in the book of starts and `talk` tied.

    Without `quests`, no session is in an orchestration, a quest or a
    repository's network, none leads one, no orchestrator started any, none
    says a quest, and each is named so that the cells read by name come in
    the opposite order to their addresses. With no `talk`, the node serves
    no ties at all, as an older one does.
    """
    reading = json.loads((HERE / "node.json").read_text())["kinds"]
    started = {name: (by, "book") for name, by in MADE_BY.items()}
    if quests:
        started[ON_ITS_OWN] = ("SKIFF1", "presence")
    sessions = sorted(cell["name"] for cell in reading["cell"] if cell["type"] == "session")
    bare: dict[str, dict[str, object]] = {
        name: {"networks": [], "leads": [], "quest": None, "window": None, "title": f"Watch {mark}"}
        for name, mark in zip(sessions, reversed("ABCDEFGHIJKLMNOPQRSTUVWXYZ"), strict=False)
    }
    cells = [
        {
            **cell,
            "started_by": started.get(cell["name"], (None, None))[0],
            "started_by_from": started.get(cell["name"], (None, None))[1],
            **({} if quests else bare.get(cell["name"], {})),
        }
        for cell in reading["cell"]
    ]
    if not quests:
        outside = [each for each in reading["network"] if each["name"].startswith("outside.")]
        reading = {**reading, "network": outside}
    if talk is None:
        return {**reading, "cell": cells}
    return {
        **reading,
        "cell": cells,
        "tie": [tie(*ends, strength) for ends, strength in talk.items()],
    }


@pytest.fixture
def made_node(tmp_path: Path) -> Iterator[StandIn]:
    stand_in = StandIn(tmp_path / "made.sock", "node", made_and_talking()).start()
    yield stand_in
    stand_in.leave()


@pytest.fixture
def made_served(tmp_path: Path, made_node: StandIn) -> Iterator[Served]:
    yield from serve(tmp_path, made_node)


@pytest.fixture
def faint_node(tmp_path: Path) -> Iterator[StandIn]:
    realm = made_and_talking(talk={**TALKING, **FAINT})
    stand_in = StandIn(tmp_path / "faint.sock", "node", realm).start()
    yield stand_in
    stand_in.leave()


@pytest.fixture
def faint_served(tmp_path: Path, faint_node: StandIn) -> Iterator[Served]:
    yield from serve(tmp_path, faint_node)


@pytest.fixture
def untied_served(tmp_path: Path) -> Iterator[Served]:
    stand_in = StandIn(tmp_path / "untied.sock", "node", made_and_talking(talk=None)).start()
    try:
        yield from serve(tmp_path, stand_in)
    finally:
        stand_in.leave()


@pytest.fixture
def tied_late(tmp_path: Path) -> Iterator[tuple[Served, StandIn]]:
    """Serve the realm from a node that holds back who talks with whom until asked."""
    stand_in = StandIn(tmp_path / "late.sock", "node", made_and_talking()).start()
    stand_in.withhold("tie")
    try:
        for served in serve(tmp_path, stand_in):
            yield served, stand_in
    finally:
        stand_in.leave()


# Talk that stands two older cells by SKIFF1, beside the younger one it made.
SEATED_BY_TALK = {("SKIFF1", "HERON1"): 3, ("SKIFF1", "HERON2"): 2}


@pytest.fixture
def seated(tmp_path: Path) -> Iterator[tuple[str, str, StandIn]]:
    """Serve the realm with SEATED_BY_TALK twice, by a server of its own each time.

    The first node holds its messages back, so a page's first drawing is of
    its ties; the second holds its ties back until a test asks for them. A
    server keeps one watch of each kind for all its pages, so a second page
    of one server would hear at once what its first had waited for.
    """
    at_once = StandIn(tmp_path / "at-once.sock", "node", made_and_talking(talk=SEATED_BY_TALK))
    late = StandIn(tmp_path / "late.sock", "node", made_and_talking(talk=SEATED_BY_TALK))
    at_once.start().withhold("message")
    late.start().withhold("tie")
    folders = [tmp_path / "heard-at-once", tmp_path / "heard-late"]
    for folder in folders:
        folder.mkdir()
    try:
        for first, _ in serve(folders[0], at_once):
            for second, _ in serve(folders[1], late):
                yield first, second, late
    finally:
        at_once.leave()
        late.leave()


def laid_out(
    page: Page, talk: int = len(TALKING), lines: int | None = None
) -> dict[str, list[int]]:
    """Say where the map puts each cell, once it has drawn who made whom and who talks.

    It holds `talk` ties by then and draws them as `lines`, which is one
    for each unless some gather into a strand.
    """
    drawn = talk if lines is None else lines
    page.wait_for_function(
        f"(p => p.made === {len(MADE_BY)} && p.said === {talk} && p.talk === {drawn})({PAINTED})",
        timeout=PACE_MS,
    )
    page.wait_for_timeout(REDRAWN_MS)
    where: dict[str, list[int]] = page.evaluate(EACH_CELL_PLACED)
    return where


def seats(page: Page, made: int = len(MADE_BY), talk: int | None = None) -> dict[str, list[str]]:
    """Say each cell's seat on the map, once it has drawn `made` made lines and `talk` arcs.

    A seat is read off the map itself, so two pages are compared by where
    their cells sit and not by where their views or their words left them.
    """
    arcs = "" if talk is None else f" && p.talk === {talk}"
    page.wait_for_function(f"(p => p.made === {made}{arcs})({PAINTED})", timeout=PACE_MS)
    page.wait_for_timeout(REDRAWN_MS)
    where: dict[str, list[str]] = page.evaluate(EACH_CELL_SEATED)
    return where


# The map draws once the cells and either the messages or the ties have
# answered, so which a load hears first is the sockets' to say. A ground's
# cells take its seats oldest first, and a cell that came to a ground a
# reading later, because the ties did, took the seat after the last: the
# same realm then seated its cells by which socket answered first.
def test_ties_heard_late_seat_each_cell_where_ties_heard_at_once_do(
    browser: Browser, seated: tuple[str, str, StandIn]
) -> None:
    first, second, node = seated
    at_once = Opened(browser, f"{first}mycelium/", SIZES[-1], "dark")
    try:
        heard_at_once = seats(at_once.page, talk=len(SEATED_BY_TALK))
        sown_at_once = at_once.page.evaluate(f"{PAINTED}.sowings")
    finally:
        at_once.close()
    assert len(heard_at_once) == CELLS, f"the map placed {len(heard_at_once)} of {CELLS} cells"
    assert sown_at_once == 0, f"the page meant to hear ties at once sowed afresh {sown_at_once}x"
    late = Opened(browser, f"{second}mycelium/", SIZES[-1], "dark")
    try:
        the_map_counts(late.page, COUNTED, "the map didn't draw before the ties were heard")
        late.page.wait_for_timeout(REDRAWN_MS)
        node.answer("tie")
        heard_late = seats(late.page, talk=len(SEATED_BY_TALK))
    finally:
        late.close()
    assert heard_late == heard_at_once, "which socket answered first seated a cell"


# The oldest cell, which a forage says split from TERN01, a cell that made
# a younger one: it stands by SKIFF1 through talk until that is heard.
SPLIT_CELL, SPLIT_FROM = "HERON2", "TERN01"


def split_and_talking() -> dict[str, list[dict[str, object]]]:
    """Give the realm with SEATED_BY_TALK and a forage saying SPLIT_CELL split from SPLIT_FROM."""
    heard = int(datetime.now(UTC).timestamp() * 1000)
    lineage = {"started_by": None, "split_from": SPLIT_FROM, "parent": None}
    forage = {"key": f"forage:{SPLIT_CELL}", "kind": "forage", "heard": heard, "cell": SPLIT_CELL}
    return {**made_and_talking(talk=SEATED_BY_TALK), "forage": [{**forage, "lineage": lineage}]}


@pytest.fixture
def split_late(tmp_path: Path) -> Iterator[tuple[str, str, StandIn, StandIn]]:
    """Serve the realm with a split twice, as `seated` does, the second holding its forages back.

    A real node serves forages, so a visit there hears who talks with whom
    and who split from whom apart, in either order. A first drawing waits
    on the cells and never on the forages, so the first node holds its
    cells back too, for a test to answer once the rest is heard.
    """
    at_once = StandIn(tmp_path / "split-at-once.sock", "node", split_and_talking())
    late = StandIn(tmp_path / "split-late.sock", "node", split_and_talking())
    at_once.start().withhold("message")
    at_once.withhold("cell")
    late.start().withhold("forage")
    folders = [tmp_path / "split-heard-at-once", tmp_path / "split-heard-late"]
    for folder in folders:
        folder.mkdir()
    try:
        for first, _ in serve(folders[0], at_once):
            for second, _ in serve(folders[1], late):
                yield first, second, at_once, late
    finally:
        at_once.leave()
        late.leave()


# How long a page is given to take what its sockets have already been
# sent, before the one answer its first drawing waits on is let through.
HEARD_MS = 1000


# The other socket a first drawing doesn't wait on: the forages, which say
# who split from whom. A split is a made line and a seat in the ground of
# the cell split from, heard late as heard at once. The page that hears it
# at once is held to having sown no hub afresh, so the two pages compared
# are never two late ones. That page is given a fixed HEARD_MS to take its
# forages and ties before its cells are let through, since a page says
# nothing of what it has heard until it draws: a builder too slow for that
# fails here, on the count of sowings, and never passes falsely.
def test_a_split_heard_late_seats_and_joins_each_cell_as_one_heard_at_once_does(
    browser: Browser, split_late: tuple[str, str, StandIn, StandIn]
) -> None:
    first, second, whole, node = split_late
    joined = len(MADE_BY) + 1
    at_once = Opened(browser, f"{first}mycelium/", SIZES[-1], "dark")
    try:
        asked_of(whole, "forage")
        asked_of(whole, "tie")
        at_once.page.wait_for_timeout(HEARD_MS)
        whole.answer("cell")
        heard_at_once = seats(at_once.page, made=joined)
        sown_at_once = at_once.page.evaluate(f"{PAINTED}.sowings")
    finally:
        at_once.close()
    assert len(heard_at_once) == CELLS, f"the map placed {len(heard_at_once)} of {CELLS} cells"
    assert sown_at_once == 0, f"the page meant to hear it all at once sowed afresh {sown_at_once}x"
    late = Opened(browser, f"{second}mycelium/", SIZES[-1], "dark")
    try:
        before = seats(late.page, talk=len(SEATED_BY_TALK))
        sown_before = late.page.evaluate(f"{PAINTED}.sowings")
        node.answer("forage")
        heard_late = seats(late.page, made=joined)
        painted = late.page.evaluate(PAINTED)
    finally:
        late.close()
    key = f"c:{SPLIT_CELL}"
    assert before[key] != heard_late[key], "the split moved its cell to no other ground"
    # Counted from before the forages answered, since the ties heard after
    # the messages sow afresh too, and that would stand in for the split's.
    assert painted["sowings"] == sown_before + 1, (
        f"the split heard late sowed afresh {painted['sowings'] - sown_before}x, not once"
    )
    assert painted["split"] == 1, f"{painted['split']} lines were a split's, where one cell split"
    assert painted["madeDashed"] == 1, (
        f"{painted['madeDashed']} made lines were stroked in dashes, where one is a split's"
    )
    assert heard_late == heard_at_once, "which socket answered first seated a cell"


# A cell that stands by another through talk and is then said to have been
# made by it stands where it stood: only the line between them changes, to
# a made line, and a reading that moves no cell still draws it.
def test_a_cell_made_by_the_cell_it_stood_by_through_talk_gains_its_made_line(
    browser: Browser, made_served: Served, made_node: StandIn
) -> None:
    root, _ = made_served
    opened = Opened(browser, f"{root}mycelium/", SIZES[-1], "dark")
    try:
        page = opened.page
        before = seats(page, talk=len(TALKING))
        made: dict[str, object] = {"key": "cell:HERON2", "started_by": "HERON1"}
        made["started_by_from"] = "book"
        made_node.tell("cell", changed=[made])
        after = seats(page, made=len(MADE_BY) + 1)
        assert after == before, "a cell moved though it stands by the cell it stood by"
        made_node.tell("cell", changed=[{**made, "started_by": None, "started_by_from": None}])
        page.wait_for_function(f"{PAINTED}.made === {len(MADE_BY)}", timeout=PACE_MS)
    finally:
        opened.close()


# A cell whose start names the cell that asked for it stands by that one
# on a made line, as one the node's book names a maker for does, and says
# in its drawer and in Now that this is the asker's word: the book named a
# starter for 5 of 467 cells on 8 December 2026, so a seat a hub asked
# for hung by talk alone.
def test_a_cell_stands_by_the_cell_that_asked_for_it_and_says_so(
    browser: Browser, made_served: Served, made_node: StandIn
) -> None:
    root, _ = made_served
    opened = Opened(browser, f"{root}mycelium/", SIZES[-1], "dark")
    try:
        page = opened.page
        body = page.locator("#panel-body")
        seats(page, talk=len(TALKING))
        asked: dict[str, object] = {"key": f"cell:{ON_ITS_OWN}", "made_by": {"cell": "HERON1"}}
        made_node.tell("cell", changed=[asked])
        page.wait_for_function(f"{PAINTED}.made === {len(MADE_BY) + 1}", timeout=PACE_MS)
        page.evaluate(f"location.hash = '#cell={ON_ITS_OWN}'")
        the_drawer_is(page, ON_ITS_OWN_TITLE, why=f"{ON_ITS_OWN}'s drawer never opened")
        expect(body, "a cell didn't say which cell asked for it").to_contain_text(
            re.compile(
                f"standing by {re.escape(HEADED['HERON1'])}.*, which is said to have asked for it",
                re.IGNORECASE,
            )
        )
        said = body.locator("dl.facts > div", has=page.locator("dt", has_text="Asked for by"))
        expect(said, "the asker was not among a cell's facts").to_contain_text(
            re.compile(re.escape(HEADED["HERON1"]) + ", as its start said", re.IGNORECASE)
        )
        page.keyboard.press("Escape")
        page.locator("#now-control").click()
        the_drawer_is(page, "Now", why="Now never opened")
        expect(body, "Now counted an asking as the node's own knowledge").to_contain_text(
            "4 stand by the cell that made them or is said to have asked for them, "
            "1 by a cell they talk with, "
            "2 by no other and 0 alone. The node says which cell made 3 of the 7, "
            "1 more name a cell as having asked for them, and the map guesses at none of the rest"
        )
        # The cell that asked says so of the cell standing by it, apart
        # from the one that only talks with it.
        page.keyboard.press("Escape")
        page.evaluate("location.hash = '#net=cell.HERON1'")
        expect(body, "a cell said it made the cell it only asked for").to_contain_text(
            "A cell with 2 cells standing by it: "
            "1 it is said to have asked for and 1 that talk with it",
            timeout=PACE_MS,
        )
        page.keyboard.press("Escape")
        page.locator("#now-control").click()
        the_drawer_is(page, "Now", why="Now never opened again")
        # A person asking, said of the same cell, hangs it from none.
        made_node.tell("cell", changed=[{**asked, "made_by": "person"}])
        page.wait_for_function(f"{PAINTED}.made === {len(MADE_BY)}", timeout=PACE_MS)
        expect(body, "Now still counted an asking no cell made").to_contain_text(STANDS)
        expect(body, "Now still said a cell was asked for").not_to_contain_text("asked for them")
        # A cell the book names a maker for stays in the node's count
        # though another is said to have asked for it, and is said once.
        booked: dict[str, object] = {"key": "cell:TERN02", "made_by": {"cell": "HERON1"}}
        made_node.tell("cell", changed=[booked])
        expect(body, "a cell the book names a maker for was counted twice").to_contain_text(
            "is said to have asked for them, 1 by a cell they talk with, "
            "2 by no other and 1 alone. The node says which cell made 3 of the 7, "
            "and the map guesses at none of the rest",
            timeout=PACE_MS,
        )
        made_node.tell("cell", changed=[{**booked, "made_by": None}])
        expect(body, "an asking taken back was still said").not_to_contain_text(
            "asked for them", timeout=PACE_MS
        )
        made_node.tell("cell", changed=[{**asked, "made_by": None}])
    finally:
        opened.close()


# Joel, 5 December 2026: the map shows which cell asked for which. A
# cell whose record says who its node found asking for it (`asked_by`,
# read off that node's own book) says so in its drawer, apart from who
# its start said, and is joined to that cell by a line of its own where
# it doesn't stand by it on a made line. It stands where it stood, since
# the node's reading is no proof and the map is laid out by none of it.
def test_a_cell_says_who_its_node_found_asking_and_stands_where_it_stood(
    browser: Browser, made_served: Served, made_node: StandIn
) -> None:
    root, _ = made_served
    opened = Opened(browser, f"{root}mycelium/", SIZES[-1], "dark")
    try:
        page = opened.page
        body = page.locator("#panel-body")
        before = seats(page, talk=len(TALKING))
        found: dict[str, object] = {"key": f"cell:{ON_ITS_OWN}", "asked_by": {"cell": "HERON1"}}
        made_node.tell("cell", changed=[found])
        # The reading moves no cell and no made line, and still draws
        # the map whole: the line appears, in dashes by the canvas's ink.
        page.wait_for_function(
            f"(p => p.foundAsking === 1 && p.foundDashed === 1)({PAINTED})", timeout=PACE_MS
        )
        assert seats(page, talk=len(TALKING)) == before, "who a node found asking moved a cell"
        assert page.evaluate(f"{PAINTED}.foundLit") == 0, "a line was lit with no cell chosen"
        page.evaluate(f"location.hash = '#cell={ON_ITS_OWN}'")
        the_drawer_is(page, ON_ITS_OWN_TITLE, why=f"{ON_ITS_OWN}'s drawer never opened")
        # Chosen, the cell lights its line, which keeps its dashes.
        page.wait_for_function(
            f"(p => p.foundLit === 1 && p.foundDashed === 1)({PAINTED})", timeout=PACE_MS
        )
        said = body.locator("dl.facts > div", has=page.locator("dt", has_text="Found asking"))
        expect(said, "a cell didn't say which cell its node found asking").to_contain_text(
            re.compile(
                "the cell " + re.escape(HEADED["HERON1"]) + ", by its node's book", re.IGNORECASE
            )
        )
        expect(body, "a node's reading was said as the start's word").not_to_contain_text(
            "as its start said"
        )
        # A person found asking is said, and joins the cell to none.
        made_node.tell("cell", changed=[{**found, "asked_by": "person"}])
        expect(said, "a person found asking wasn't said").to_contain_text(
            "you, by its node's book", timeout=PACE_MS
        )
        page.wait_for_function(f"{PAINTED}.foundAsking === 0", timeout=PACE_MS)
        made_node.tell("cell", changed=[{**found, "asked_by": None}])
        expect(said, "a reading taken back was still said").to_have_count(0, timeout=PACE_MS)
        # A cell already standing by that cell on a made line says it and
        # gains no second line (found.test.ts holds each case of that): the
        # drawer is written by the reading that draws the map whole, so
        # once it says so the lines are that reading's.
        stands: dict[str, object] = {"key": "cell:TERN01", "asked_by": {"cell": "SKIFF1"}}
        made_node.tell("cell", changed=[stands])
        page.evaluate("location.hash = '#cell=TERN01'")
        the_drawer_is(page, HEADED["TERN01"], why="TERN01's drawer never opened")
        expect(
            said, "a cell standing by its maker didn't say who was found asking"
        ).to_contain_text("by its node's book", timeout=PACE_MS)
        painted = page.evaluate(PAINTED)
        assert painted["foundAsking"] == 0, "a cell hanging from its asker gained a line"
        assert painted["made"] == len(MADE_BY), "who a node found asking changed the made lines"
        made_node.tell("cell", changed=[{**stands, "asked_by": None}])
    finally:
        opened.close()


# Joel, 9 December 2026: two sessions of his held on other machines lost
# their windows, and nothing said which they were. A cell whose holder
# counts the terminals joined to it (`joined`, `unjoined_since`) says so
# in its drawer, and one that had a terminal and has none now wears a
# ring and is listed in Now. A cell nobody ever joined wears none, and a
# cell whose record says no count is said as not known, never as none.
def test_a_cell_that_lost_its_window_is_marked_and_no_count_is_said_as_not_known(
    browser: Browser, made_served: Served, made_node: StandIn
) -> None:
    root, _ = made_served
    opened = Opened(browser, f"{root}mycelium/", SIZES[-1], "dark")
    try:
        page = opened.page
        body = page.locator("#panel-body")
        cell = f"cell:{ON_ITS_OWN}"
        started = "2026-12-09T01:00:00Z"
        # No record says a count: nothing is marked, and Now says once
        # for how many cells it is not known.
        page.keyboard.press(".")
        expect(page.locator("#panel-title"), "Now didn't open").to_have_text("Now")
        expect(body, "Now didn't say for how many cells no count is said").to_contain_text(
            "Whether a terminal is joined is not known for 7 cells"
        )
        assert page.evaluate(f"{PAINTED}.unwindowed") == 0, "a cell saying no count was marked"
        page.evaluate(f"location.hash = '#cell={ON_ITS_OWN}'")
        the_drawer_is(page, ON_ITS_OWN_TITLE, why=f"{ON_ITS_OWN}'s drawer never opened")
        said = body.locator("dl.facts > div", has=page.locator("dt", has_text="Terminals"))
        go = body.locator("a[data-go-to]")
        expect(said, "no count wasn't said as not known").to_contain_text("not known")
        expect(go, "a cell saying no count offered to open a window").to_have_text("Go to It")
        # Nobody ever joined it: its holder says its own start, no later
        # than the session's. It is said, and never marked as a loss.
        never = {"key": cell, "since": started, "joined": 0, "unjoined_since": started}
        made_node.tell("cell", changed=[never])
        expect(said, "a cell nobody joined didn't say so").to_contain_text(
            "none has been since it last started", timeout=PACE_MS
        )
        expect(go, "a cell with no terminal didn't offer one").to_have_text("Open a Window on It")
        assert page.evaluate(f"{PAINTED}.unwindowed") == 0, "a cell nobody joined was marked"
        # One was joined and left: the ring, the words and its row in Now.
        lost = {**never, "unjoined_since": "2026-12-09T03:30:00Z"}
        made_node.tell("cell", changed=[lost])
        page.wait_for_function(f"{PAINTED}.unwindowed === 1", timeout=PACE_MS)
        expect(said, "a lost window wasn't said").to_contain_text("none joined since its last left")
        page.evaluate("location.hash = ''")
        expect(page.locator("#panel-title"), "Now didn't open again").to_have_text("Now")
        expect(body, "Now didn't list the cell that lost its window").to_contain_text(
            "One has lost its window:"
        )
        expect(body, "Now still counted a cell that says a count").to_contain_text(
            "not known for 6 cells"
        )
        # A terminal joined again: the ring goes, and the drawer counts it.
        made_node.tell("cell", changed=[{**lost, "joined": 1, "unjoined_since": None}])
        page.wait_for_function(f"{PAINTED}.unwindowed === 0", timeout=PACE_MS)
        expect(body, "a cell joined again stayed listed").not_to_contain_text("has lost its window")
        page.evaluate(f"location.hash = '#cell={ON_ITS_OWN}'")
        the_drawer_is(page, ON_ITS_OWN_TITLE, why=f"{ON_ITS_OWN}'s drawer never opened")
        expect(said, "a joined terminal wasn't counted").to_contain_text("one terminal joined")
        expect(go, "a cell with a terminal offered to open one").to_have_text("Go to It")
    finally:
        opened.close()


# How far a mark brought to the middle again may sit from where it was,
# in pixels: a place is rounded to one, on each side.
NEAR_PX = 2


@contextmanager
def drawn_before_the_ties(
    browser: Browser, tied_late: tuple[Served, StandIn], address: str
) -> Iterator[tuple[Page, StandIn]]:
    """Open the map at `address` and give its page once drawn, the ties not yet heard."""
    (root, _), node = tied_late
    opened = Opened(browser, f"{root}mycelium/{address}", SIZES[-1], "dark")
    try:
        the_map_counts(opened.page, COUNTED, "the map didn't draw before the ties were heard")
        yield opened.page, node
    finally:
        opened.close()


# A link to a cell brings the view close up on it, and the view follows
# nothing after. The reading that first says who talks with whom seats
# the cell elsewhere, and the view is brought to it again.
def test_a_cell_opened_by_its_address_stays_in_view_when_late_ties_seat_it_elsewhere(
    browser: Browser, tied_late: tuple[Served, StandIn]
) -> None:
    key = "c:HERON2"
    with drawn_before_the_ties(browser, tied_late, "#cell=HERON2") as (page, node):
        page.wait_for_timeout(REDRAWN_MS)
        seat, shown = page.evaluate(EACH_CELL_SEATED)[key], page.evaluate(EACH_CELL_PLACED)[key]
        node.answer("tie")
        assert seats(page, talk=len(TALKING))[key] != seat, "the ties seated the cell where it sat"
        still = page.evaluate(EACH_CELL_PLACED)[key]
        assert all(abs(now - was) <= NEAR_PX for now, was in zip(still, shown, strict=True)), (
            f"the cell was brought to {shown} and is at {still} once the ties seated it"
        )


# How far the wheel is turned to zoom the map, in pixels.
WHEELED_PX = 240
# How far a pointer held down draws the map aside, in pixels: well past
# the few a press that is no drag may wander.
DRAGGED_PX = 60
# The map's view itself: how far it is moved and how close it is, as the
# page sets them on the map, which no seat of any cell moves.
VIEW = "document.getElementById('world').getAttribute('transform')"


def view_of(page: Page) -> list[float]:
    """Give the map's view as its numbers: how far across, how far down, how close."""
    said: str = page.evaluate(VIEW)
    return [float(number) for number in re.findall(r"-?\d+(?:\.\d+)?", said)]


def middle_of_the_map(page: Page) -> tuple[float, float]:
    """Give where the middle of the map is on the page."""
    box = page.locator("#map-view").bounding_box()
    assert box is not None, "the map has no place on the page"
    return box["x"] + box["width"] / 2, box["y"] + box["height"] / 2


def pan_by_key(page: Page) -> None:
    """Move the map as Shift and an arrow do."""
    page.locator("#map-view").focus()
    page.keyboard.press("Shift+ArrowLeft")


def zoom_by_wheel(page: Page) -> None:
    """Bring the map closer as the wheel does, turned over its middle."""
    page.mouse.move(*middle_of_the_map(page))
    page.mouse.wheel(0, -WHEELED_PX)


def drag_by_pointer(page: Page) -> None:
    """Draw the map aside as a pointer pressed on it and moved does."""
    across, down = middle_of_the_map(page)
    page.mouse.move(across, down)
    page.mouse.down()
    page.mouse.move(across + DRAGGED_PX, down, steps=4)
    page.mouse.up()


HIS_HAND = pytest.mark.parametrize(
    "by_hand",
    [pan_by_key, zoom_by_wheel, drag_by_pointer],
    ids=["a key that pans", "the wheel that zooms", "a pointer that drags"],
)


def moved_by_hand(page: Page, by_hand: Callable[[Page], None]) -> list[float]:
    """Move the map by `by_hand` once it rests, and give the view he left it at."""
    page.wait_for_timeout(REDRAWN_MS)
    brought = view_of(page)
    by_hand(page)
    page.wait_for_timeout(REDRAWN_MS)
    his = view_of(page)
    assert his != brought, f"his hand didn't move the map: its view is still {his}"
    return his


# The view is brought back only while it is where the link left it. Once
# he moves the map himself it is his: the late ties seat the cell
# elsewhere and the view stays exactly where he put it. The view itself is
# read, since a cell seated elsewhere moves on the page either way.
@HIS_HAND
def test_a_map_he_moved_is_left_where_he_put_it_when_late_ties_seat_its_cell_elsewhere(
    browser: Browser, tied_late: tuple[Served, StandIn], by_hand: Callable[[Page], None]
) -> None:
    key = "c:HERON2"
    with drawn_before_the_ties(browser, tied_late, "#cell=HERON2") as (page, node):
        seat = page.evaluate(EACH_CELL_SEATED)[key]
        his = moved_by_hand(page, by_hand)
        node.answer("tie")
        assert seats(page, talk=len(TALKING))[key] != seat, "the ties seated the cell where it sat"
        assert view_of(page) == his, (
            f"the view he moved to {his} was brought back to the cell: it is {view_of(page)}"
        )


def the_ground_awaited_opens(page: Page, node: StandIn) -> None:
    """Let the ties be heard, and wait until the ground awaited is open and at rest."""
    node.answer("tie")
    expect(
        page.locator("#panel-body"), "the ground never opened once the ties were heard"
    ).to_contain_text("A cell with 1 cell standing by it", timeout=PACE_MS)
    page.wait_for_timeout(REDRAWN_MS)


# An address naming a ground that is none yet is awaited, the cell's own
# drawer open meanwhile and the view on the cell. Once the ties are heard
# the ground opens, and the view goes to it only if he left the view where
# the address put it: a map he moved meanwhile is his, as above.
@HIS_HAND
def test_a_map_he_moved_is_left_where_he_put_it_when_the_ground_awaited_opens(
    browser: Browser, tied_late: tuple[Served, StandIn], by_hand: Callable[[Page], None]
) -> None:
    with drawn_before_the_ties(browser, tied_late, "#net=cell.HERON1") as (page, node):
        the_drawer_is(page, HEADED["HERON1"], why="the cell's drawer wasn't open meanwhile")
        his = moved_by_hand(page, by_hand)
        the_ground_awaited_opens(page, node)
        assert view_of(page) == his, (
            f"the view he moved to {his} was taken to the ground: it is {view_of(page)}"
        )


# The other half of the same choice: with no hand on the map, the ground
# awaited takes the view once it opens, from the cell it was close up on
# to the whole ground, as a link to a ground that stands already does.
def test_a_map_he_left_alone_is_taken_to_the_ground_awaited_once_it_opens(
    browser: Browser, tied_late: tuple[Served, StandIn]
) -> None:
    with drawn_before_the_ties(browser, tied_late, "#net=cell.HERON1") as (page, node):
        the_drawer_is(page, HEADED["HERON1"], why="the cell's drawer wasn't open meanwhile")
        page.wait_for_timeout(REDRAWN_MS)
        on_the_cell = view_of(page)
        the_ground_awaited_opens(page, node)
        assert view_of(page) != on_the_cell, (
            f"the ground opened and the view stayed on the cell, at {on_the_cell}"
        )


# Told within one page, so both layouts come of one hearing of the realm:
# two loads can hear ties and cells in different orders, and a cell that
# moved for that would read as a quest having placed it.
def test_taking_every_quest_from_the_realm_moves_no_cell(
    browser: Browser, made_served: Served, made_node: StandIn
) -> None:
    root, _ = made_served
    opened = Opened(browser, f"{root}mycelium/", SIZES[-1], "dark")
    try:
        page = opened.page
        the_map_stands(page, "live")
        with_quests = laid_out(page)
        assert len(with_quests) == CELLS, f"the map placed {len(with_quests)} of {CELLS} cells"
        bare = made_and_talking(quests=False)
        kept = {each["key"] for each in bare["network"]}
        gone = [each["key"] for each in made_and_talking()["network"] if each["key"] not in kept]
        made_node.tell("network", gone=[str(key) for key in gone])
        # One cell is told moving too, so the count says the reading landed.
        made_node.tell(
            "cell",
            changed=[
                {**cell, "standing": "moving"} if cell["name"] == HEARD else cell
                for cell in bare["cell"]
            ],
        )
        the_map_counts(page, "8 cells, 3 moving, 1 stuck", "the map never heard its quests go")
        without = laid_out(page)
        assert without == with_quests, (
            "a quest, an orchestration, a repository or a name placed a cell"
        )
    finally:
        opened.close()


# The weave keeps a cell where it stood while its tie there still carries
# half its strongest (weave.ts). HERON2 stands by HERON1; told a stronger
# tie with TERN02, it carries more talk than HERON1 and a map drawn fresh
# stands HERON1 by it instead. The page that saw the first must move none.
def test_a_little_more_talk_elsewhere_moves_no_cell(
    browser: Browser, made_served: Served, made_node: StandIn
) -> None:
    root, _ = made_served
    opened = Opened(browser, f"{root}mycelium/", SIZES[-1], "dark")
    try:
        page = opened.page
        the_map_stands(page, "live")
        before = laid_out(page)
        made_node.tell("tie", changed=[tie("HERON2", "TERN02", 3)])
        # The tie is the second between the same two rings, so the two
        # are drawn as one strand and the lines stay as many.
        moved = laid_out(page, len(TALKING) + 1, len(TALKING))
        assert moved == before, "one tie more moved a cell"
        cell_opens(page, "HERON2")
        body = page.locator("#panel-body")
        expect(
            body, "a cell kept where it stood said it talks with that cell most"
        ).to_contain_text(
            re.compile(
                f"standing by {re.escape(HEADED['HERON1'])}, {re.escape(STOOD_SINCE)}",
                re.IGNORECASE,
            )
        )
        expect(body, "a kept cell still claimed the most talk").not_to_contain_text(
            "the cell it talks with most"
        )
    finally:
        opened.close()
    # Drawn fresh from the same realm, the same talk is laid out the other
    # way round, so what held the first page still was what it had drawn.
    fresh = Opened(browser, f"{root}mycelium/", SIZES[-1], "dark")
    try:
        the_map_stands(fresh.page, "live")
        laid_out(fresh.page, len(TALKING) + 1, len(TALKING))
        heads = fresh.page.locator("#world g.hub.family").evaluate_all(
            "marks => marks.map((mark) => mark.dataset.head).sort()"
        )
        assert heads == ["HERON2", "SKIFF1", "TERN01"], f"a fresh map stood the cells by {heads}"
    finally:
        fresh.close()


def test_the_map_lays_cells_out_by_who_made_whom_and_who_talks(
    browser: Browser, made_served: Served
) -> None:
    root, _ = made_served
    opened = Opened(browser, f"{root}mycelium/", SIZES[-1], "dark")
    try:
        page = opened.page
        the_map_stands(page, "live")
        the_map_counts(page, COUNTED, "laying cells out by who made whom changed the count")
        # A ring round each cell others stand by, and round nothing else:
        # no quest, orchestration, repository or network of ties is drawn.
        rings = page.locator("#world g.hub.family")
        expect(rings, "each cell others stand by wasn't drawn once").to_have_count(len(STOOD_BY))
        heads = rings.evaluate_all("marks => marks.map((mark) => mark.dataset.head).sort()")
        assert heads == STOOD_BY, f"the cells others stand by were drawn as {heads}"
        placed_by_quest = page.locator(
            '#world g.hub[data-key^="h:orchestration."], #world g.hub[data-key^="h:quest."], '
            '#world g.hub[data-key^="h:repo."], #world g.knot'
        )
        expect(placed_by_quest, "a quest or a network still placed cells").to_have_count(0)
        alone = page.locator('#world g.hub[data-key="h:#alone"]')
        expect(alone, "the cells standing alone weren't gathered once").to_have_count(1)
        # One line for each making and one for each two cells that talk,
        # and none else where no receptor fed a cell. Waited for, since
        # ties can be heard after cells.
        page.wait_for_function(
            f"(p => p.made === {len(MADE_BY)} && p.talk === {len(TALKING)})({PAINTED})",
            timeout=PACE_MS,
        )
        painted = page.evaluate(PAINTED)
        others = painted["across"] + painted["fed"] + painted["cords"] + painted["hyphae"]
        assert others == 0, f"a line that is no making and no talk was painted: {painted}"
        found = page.evaluate((HERE / "site-checks.js").read_text())
        assert found == [], f"site-checks.js on a map laid out by its cells found {found}"
        # Nor with the machines shown: they stand beside the map, and no
        # cord runs to one.
        page.locator("#map-view").focus()
        page.keyboard.press("m")
        expect(page.locator("#world g.machine").first, "m showed no machine").to_be_visible()
        expect(page.locator("#where"), "m didn't say no line runs to a machine").to_contain_text(
            "no line runs to a machine"
        )
        page.wait_for_timeout(REDRAWN_MS)
        painted = page.evaluate(PAINTED)
        others = painted["across"] + painted["fed"] + painted["cords"] + painted["hyphae"]
        assert others == 0, f"a line ran to a machine, which places no cell: {painted}"
        assert painted["made"] == len(MADE_BY), f"showing the machines lost a making: {painted}"
    finally:
        opened.close()


# Two cells of one ring that each talk with a cell of another make one way
# between the two rings, drawn as one strand from ring to ring and as wide
# as all it carries (strands.ts), so the busiest way reads first. Chosen, it
# opens its strongest pair and draws each pair it stood for cell to cell.
# The strand carries 6.4, a step warmer than its strongest pair alone, 5.4,
# so a strand as warm as its strongest pair reads apart from one as warm as
# all it carries.
# A tie of 5.4 also trades the ring's head: HERON2 then carries more than
# twice what HERON1 does, so HERON1 stands by it and the ring is keyed by
# HERON2 in the reading the strand first appears in. The ring holds the
# same cells, so what is read of the strand holds either way; the case
# before this one tells the tie at 3, where nothing moves.
STRAND = {("HERON2", "TERN02"): 5.4}
STRAND_PX = 2 + 1.5 * math.log2(1 + 5.4 + 1)
STRAND_ENDS = 2
# Talk that stands HERON1's ring by TERN02, a cell of another ring, with two
# more ties between the two rings: GULL01 and HERON2 stand by HERON1 and each
# talks with TERN02 too.
# TERN02, with a ring standing by it, heads a ring of one, so both
# gathered pairs end at that one cell: no case here sees a strand beside
# a stem whose pairs end at different cells of the far ring.
STOOD_BY_TALK = {
    ("HERON1", "TERN02"): 5,
    ("HERON1", "HERON2"): 2,
    ("HERON2", "TERN02"): 1,
    ("TERN01", "TERN02"): 4,
    ("GULL01", "HERON1"): 1,
    ("GULL01", "TERN02"): 0.5,
}
STOOD_BY_STRAND_PX = 2 + 1.5 * math.log2(1 + 1 + 0.5)


def talk_drawn(page: Page, said: int, lines: int) -> dict[str, Any]:
    """Say what the map painted once it holds `said` ties and draws them as `lines`."""
    page.wait_for_function(
        f"(p => p.made === {len(MADE_BY)} && p.said === {said} && p.talk === {lines})({PAINTED})",
        timeout=PACE_MS,
    )
    painted: dict[str, Any] = page.evaluate(PAINTED)
    return painted


def lines_by_pair(painted: Mapping[str, Any]) -> dict[str, tuple[str, list[str]]]:
    """Say each talk line's ink and two ends by the pair it opens."""
    ends: list[str] = painted["talkEnds"]
    each = [ends[at : at + 2] for at in range(0, len(ends), 2)]
    return dict(zip(painted["talkOpens"], zip(painted["talks"], each, strict=True), strict=True))


def inks(painted: Mapping[str, Any]) -> list[str]:
    """Say how each talk line is drawn but for its warmth, in order.

    A tie fades from the moment it is heard, so one told at a strength a
    step of warmth begins at is a step cooler a moment later.
    """
    return sorted(re.sub(r" warm\d", "", ink) for ink in painted["talks"])


def test_talk_between_two_rings_is_one_strand_as_wide_as_all_it_carries(
    browser: Browser, made_served: Served, made_node: StandIn
) -> None:
    root, _ = made_served
    opened = Opened(browser, f"{root}mycelium/", SIZES[-1], "dark")
    try:
        page = opened.page
        the_map_stands(page, "live")
        painted = talk_drawn(page, len(TALKING), len(TALKING))
        assert painted["strands"] == [], f"one tie between two rings was a strand: {painted}"
        assert all(end.startswith("c:") for end in painted["talkEnds"]), (
            f"a tie alone between two rings ran to {painted['talkEnds']}, not its two cells"
        )
        made_node.tell("tie", changed=[tie(*ends, n) for ends, n in STRAND.items()])
        painted = talk_drawn(page, len(TALKING) + len(STRAND), len(TALKING))
        assert inks(painted) == ["m-talk", "m-talk m-strand"], (
            f"two ties between the same two rings were drawn as {painted['talks']}"
        )
        assert "m-talk m-strand warm3" in painted["talks"], (
            f"a strand carrying 6.4 was drawn as {painted['talks']}, not as warm as all it carries"
        )
        # A tie fades from the moment it is heard, so the width is a little
        # under what its strengths as told would carry.
        assert painted["strands"] == [pytest.approx(STRAND_PX, abs=0.05)], (
            f"a strand carrying 6.4 was drawn {painted['strands']} px wide"
        )
        rings = sorted(end for end in painted["talkEnds"] if end.startswith("g:"))
        assert len(rings) == len(set(rings)) == STRAND_ENDS, (
            f"the strand ran to {painted['talkEnds']}, not from one ring to another"
        )
        # Where the line is drawn, not what its ends are called: each end
        # on its ring's edge, which a line to the ring's head is not.
        assert painted["talkReach"] == [pytest.approx(1, abs=0.01)] * STRAND_ENDS, (
            f"the strand's ends were drawn {painted['talkReach']} of the way to their rings' edges"
        )
        found = page.evaluate((HERE / "site-checks.js").read_text())
        assert found == [], f"site-checks.js on a map with a strand found {found}"
        # What the strand opens when chosen is its strongest pair: the map
        # says so of the line itself. Opened by that address, the pair is
        # lit and the other pair the strand stood for is drawn beside it,
        # each from cell to cell.
        opens = [pair for pair, (ink, _) in lines_by_pair(painted).items() if "m-strand" in ink]
        assert opens == ["c:HERON2|c:TERN02"], f"the strand opens {opens}, not its strongest pair"
        pair = "encodeURIComponent('c:HERON2|c:TERN02')"
        page.evaluate(f"location.hash = '#talk=' + {pair}")
        page.wait_for_function(f"{PAINTED}.talk === {len(TALKING) + len(STRAND)}", timeout=PACE_MS)
        painted = page.evaluate(PAINTED)
        assert inks(painted) == ["m-talk", "m-talk far", "m-talk lit"], (
            f"a strand chosen drew {painted['talks']}"
        )
        assert "m-talk warm2 lit" in painted["talks"], (
            f"the strand's strongest pair was drawn as {painted['talks']}, not lit and as warm"
        )
        assert painted["strands"] == [], f"a strand chosen was still drawn: {painted}"
        assert all(end.startswith("c:") for end in painted["talkEnds"]), (
            f"a strand chosen drew lines to {painted['talkEnds']}"
        )
    finally:
        opened.close()


@pytest.fixture
def stood_by_talk_served(tmp_path: Path) -> Iterator[Served]:
    stand_in = StandIn(tmp_path / "stood.sock", "node", made_and_talking(talk=STOOD_BY_TALK))
    stand_in.start()
    try:
        yield from serve(tmp_path, stand_in)
    finally:
        stand_in.leave()


# The tie a ring's head stands by says why the ring is where it is, as a
# made line does, so it keeps its own arc from cell to cell beside the
# strand that gathers the rest of the talk between the two rings.
def test_the_tie_a_ring_stands_by_keeps_its_own_arc_beside_the_strand(
    browser: Browser, stood_by_talk_served: Served
) -> None:
    root, _ = stood_by_talk_served
    opened = Opened(browser, f"{root}mycelium/", SIZES[-1], "dark")
    try:
        page = opened.page
        the_map_stands(page, "live")
        painted = talk_drawn(page, len(STOOD_BY_TALK), len(STOOD_BY_TALK) - 1)
        lines = lines_by_pair(painted)
        ink, ends = lines["c:HERON1|c:TERN02"]
        assert "m-strand" not in ink, f"the tie HERON1 stands by was gathered: {painted}"
        assert sorted(ends) == ["c:HERON1", "c:TERN02"], (
            f"the tie HERON1 stands by ran to {ends}, not its two cells"
        )
        ink, ends = lines["c:HERON2|c:TERN02"]
        assert "m-strand" in ink, f"the rest of the two rings' talk was no strand: {painted}"
        assert all(end.startswith("g:") for end in ends), (
            f"the strand ran to {ends}, not from one ring to another"
        )
        assert painted["strands"] == [pytest.approx(STOOD_BY_STRAND_PX, abs=0.05)], (
            f"a strand of 1.5 beside the tie its ring stands by was drawn {painted['strands']}"
        )
        # A cell opened draws its own talk from cell to cell: the strand
        # it was part of gives up its pair and, one pair left, is an arc.
        cell_opens(page, "HERON2")
        page.wait_for_function(f"{PAINTED}.strands.length === 0", timeout=PACE_MS)
        painted = page.evaluate(PAINTED)
        assert all(end.startswith("c:") for end in painted["talkEnds"]), (
            f"a cell opened beside a strand drew lines to {painted['talkEnds']}"
        )
        # Each of the two opens without the other: the tie stood by, lit,
        # leaves the strand whole and stepped back, and the strand opened
        # draws its own pairs and steps the tie back.
        stem = "encodeURIComponent('c:HERON1|c:TERN02')"
        page.evaluate(f"location.hash = '#talk=' + {stem}")
        page.wait_for_function(f"{PAINTED}.strands.length === 1", timeout=PACE_MS)
        lines = lines_by_pair(page.evaluate(PAINTED))
        assert lines["c:HERON1|c:TERN02"][0].endswith(" lit"), (
            f"the tie opened was drawn as {lines}"
        )
        ink, ends = lines["c:HERON2|c:TERN02"]
        assert "m-strand" in ink, f"the strand beside the tie opened was drawn as {ink} to {ends}"
        assert ink.endswith(" far"), (
            f"opening the tie a ring stands by drew the strand beside it as {ink} to {ends}"
        )
        strand = "encodeURIComponent('c:HERON2|c:TERN02')"
        page.evaluate(f"location.hash = '#talk=' + {strand}")
        page.wait_for_function(f"{PAINTED}.strands.length === 0", timeout=PACE_MS)
        lines = lines_by_pair(page.evaluate(PAINTED))
        assert lines["c:HERON1|c:TERN02"][0].endswith(" far"), (
            f"opening the strand drew the tie its ring stands by as {lines['c:HERON1|c:TERN02']}"
        )
        assert lines["c:HERON2|c:TERN02"][0].endswith(" lit"), f"the strand opened drew {lines}"
        assert not lines["c:GULL01|c:TERN02"][0].endswith(" far"), (
            f"a pair the strand stood for was stepped back: {lines}"
        )
        # A cell opened that the strand doesn't touch steps the strand back:
        # the canvas draws it half as wide, which no stylesheet rule does
        # for a line whose width the view works out.
        page.evaluate("location.hash = '#cell=TERN01'")
        page.wait_for_function(
            f"{PAINTED}.strands.length === 1 && {PAINTED}.strands[0] < {STOOD_BY_STRAND_PX * 0.75}",
            timeout=PACE_MS,
        )
        painted = page.evaluate(PAINTED)
        assert painted["strands"] == [pytest.approx(STOOD_BY_STRAND_PX / 2, abs=0.05)], (
            f"a strand the cell opened doesn't touch was drawn {painted['strands']} wide"
        )
        ink, _ = lines_by_pair(painted)["c:HERON2|c:TERN02"]
        assert "m-strand" in ink, f"the strand beside the cell opened was drawn as {ink}"
        assert ink.endswith(" faint"), f"a strand the cell opened doesn't touch was drawn as {ink}"
    finally:
        opened.close()


# A cell that talks, stands by none and has none standing by it is no cell
# others stand by: it takes its place with no ring, says so, and the faint
# tie that keeps it from standing alone is drawn, since it is why.
def test_a_cell_that_only_talks_has_no_ring_and_says_so(
    browser: Browser, faint_served: Served, faint_node: StandIn
) -> None:
    root, _ = faint_served
    opened = Opened(browser, f"{root}mycelium/#net=cell.{ON_ITS_OWN}", SIZES[-1], "dark")
    try:
        page = opened.page
        the_map_stands(page, "live")
        page.wait_for_function(
            f"(p => p.talk === {len(TALKING) + len(FAINT)})({PAINTED})", timeout=PACE_MS
        )
        rings = page.locator("#world g.hub.family")
        expect(rings, "a cell nobody stands by was ringed").to_have_count(len(STOOD_BY))
        lone = page.locator(f'#world g.hub.lone[data-head="{ON_ITS_OWN}"]')
        expect(lone, "the cell that only talks took no place of its own").to_have_count(1)
        expect(lone.locator(".m-hub"), "it was ringed all the same").to_have_count(0)
        expect(
            page.locator('#world g.hub[data-key="h:#alone"]'), "it was still gathered as alone"
        ).to_have_count(0)
        body = page.locator("#panel-body")
        expect(body, "its ground didn't say what it is").to_contain_text(
            "A cell standing by no other, with none standing by it. It talks with 1 cell."
        )
        expect(body, "its ground counted cells standing by it").not_to_contain_text("0 cells")
        page.evaluate(f"location.hash = '#cell={ON_ITS_OWN}'")
        the_drawer_is(page, ON_ITS_OWN_TITLE, why=f"{ON_ITS_OWN}'s drawer never opened")
        expect(body, "the cell didn't say how it stands").to_contain_text(
            "stands by no other, with none standing by it, and talks with 1 cell"
        )
        # A second tie fainter still is one the map may not draw, and the
        # cell talks with two all the same: its words, its drawer's count,
        # its rows and its ground's words all go by the ties the node said.
        fainter = tie(ON_ITS_OWN, "TERN02", 0.05)
        faint_node.tell("tie", changed=[fainter])
        expect(body, "the cell's words didn't count a tie undrawn").to_contain_text(
            "and talks with 2 cells", timeout=PACE_MS
        )
        fold = body.locator("details.where")
        expect(fold.locator("summary .sum"), "the summary counted otherwise").to_contain_text(
            "talks with 2"
        )
        if fold.get_attribute("open") is None:
            fold.locator("summary").click()
        rows = fold.locator("h3:text-is('Talks With') + ul.rows > li")
        expect(rows, "the rows listed other cells than were counted").to_have_count(2)
        page.evaluate(f"location.hash = '#net=cell.{ON_ITS_OWN}'")
        expect(body, "its ground counted otherwise").to_contain_text("It talks with 2 cells.")
        faint_node.tell("tie", gone=[str(fainter["key"])])
        expect(body, "its ground kept a tie that went").to_contain_text("It talks with 1 cell.")
        # Its ground is its own only while it talks. Open as the tie
        # ends, the ground gives way to the cell and says so, rather
        # than shutting with no word and leaving an address that opens nothing.
        faint_node.tell("tie", gone=[f"tie:{one}~{other}" for one, other in FAINT])
        expect(body, "the cell's own drawer didn't take its ground's place").to_contain_text(
            "standing alone", timeout=PACE_MS
        )
        the_drawer_is(page, ON_ITS_OWN_TITLE, why="the ground shut instead of giving way")
        assert page.evaluate("location.hash") == f"#cell={ON_ITS_OWN}", (
            "the address kept the ground"
        )
        expect(page.locator("#where"), "nothing said why the drawer changed").to_contain_text(
            "No cell stands by"
        )
    finally:
        opened.close()


# A ground formed by talk is none until the node has said who talks with
# whom, and the map draws its first reading without waiting for that. An
# address naming such a ground is kept as given until then, the cell's own
# drawer open meanwhile, so which socket answered first never decides
# whether a link to a ground opens it.
def test_an_address_naming_a_ground_is_kept_until_the_ties_are_heard(
    browser: Browser, tied_late: tuple[Served, StandIn]
) -> None:
    (root, _), node = tied_late
    address = "#net=cell.HERON1"
    opened = Opened(browser, f"{root}mycelium/{address}", SIZES[-1], "dark")
    try:
        page = opened.page
        the_map_counts(page, COUNTED, "the map didn't draw before the ties were heard")
        the_drawer_is(page, HEADED["HERON1"], why="the cell's drawer wasn't open meanwhile")
        page.wait_for_timeout(REDRAWN_MS)
        assert page.evaluate("location.hash") == address, (
            "the address was rewritten before the ties were heard"
        )
        node.answer("tie")
        expect(
            page.locator("#panel-body"), "the ground never opened once the ties were heard"
        ).to_contain_text("A cell with 1 cell standing by it", timeout=PACE_MS)
        assert page.evaluate("location.hash") == address, "the ground's address was let go"
    finally:
        opened.close()


# A node too old to serve ties says nothing of who talks with whom. The
# map lays its cells out by who made whom alone, and says it wasn't told,
# never that a cell talked with none.
def test_a_node_serving_no_ties_is_never_said_to_have_cells_that_talk_with_none(
    browser: Browser, untied_served: Served
) -> None:
    root, _ = untied_served
    opened = Opened(browser, f"{root}mycelium/", SIZES[-1], "dark")
    try:
        page = opened.page
        the_map_stands(page, "live")
        the_map_counts(page, COUNTED, "the map didn't draw without ties")
        heads = page.locator("#world g.hub.family").evaluate_all(
            "marks => marks.map((mark) => mark.dataset.head).sort()"
        )
        assert heads == ["SKIFF1", "TERN01"], f"with no ties the cells others stand by were {heads}"
        body = page.locator("#panel-body")
        cell_opens(page, "HERON2")
        expect(body, "a cell didn't say the node is silent on talk").to_contain_text(
            NOT_TOLD_OF_TALK
        )
        expect(body, "a cell was said to have talked with none").not_to_contain_text(
            "talked with none"
        )
        page.evaluate("location.hash = '#net=%23alone'")
        the_drawer_is(page, "Alone", why="the cells alone never opened")
        expect(body, "the cells alone didn't say the node is silent on talk").to_contain_text(
            NOT_TOLD_OF_TALK
        )
        expect(body, "the cells alone were said to have talked with none").not_to_contain_text(
            re.compile("talked with none|nothing joins")
        )
        page.keyboard.press("Escape")
        page.locator("#now-control").click()
        the_drawer_is(page, "Now", why="Now never opened")
        expect(body, "Now didn't say none stands by talk").to_contain_text(
            f"none by a cell it talks with, since {NOT_TOLD_OF_TALK}"
        )
    finally:
        opened.close()


# A quest, a repository and an orchestration are words on a cell here and
# no place, so an address that once opened one brings its cells forward
# through find, which reads those words, and says so.
def test_an_address_naming_a_network_brings_its_cells_forward(
    browser: Browser, made_served: Served
) -> None:
    root, _ = made_served
    opened = Opened(browser, f"{root}mycelium/#net=repo.harbour", SIZES[-1], "dark")
    try:
        page = opened.page
        the_map_stands(page, "live")
        expect(page.locator("#find"), "find didn't take the network's name").to_have_value(
            "repo.harbour", timeout=PACE_MS
        )
        expect(page.locator("#find-count"), "find didn't count its cells").to_have_text("3 matches")
        where = page.locator("#where")
        expect(where, "the page didn't say where the address went").to_contain_text(
            "find reads repo.harbour on 3 cells"
        )
        assert page.evaluate("location.hash") == "", "the address still named a place not drawn"
        # The count said is find's own, of whatever find reads the name
        # on, so the words and the cells brought forward never differ.
        page.evaluate("location.hash = '#net=quest.skiff1.tern02'")
        expect(where, "the page counted by another rule than find").to_contain_text(
            "find reads quest.skiff1.tern02 on 2 cells"
        )
        expect(page.locator("#find-count"), "find counted otherwise").to_have_text("2 matches")
    finally:
        opened.close()


# An address that names nothing now says what became of it and is let go:
# a network no cell carries, the ground of a cell that has left the map,
# and the cells alone once none stands alone, open or not.
def test_an_address_naming_nothing_now_says_so_and_is_let_go(
    browser: Browser, made_served: Served, made_node: StandIn
) -> None:
    root, _ = made_served
    opened = Opened(browser, f"{root}mycelium/#net=quest.gone", SIZES[-1], "dark")
    try:
        page = opened.page
        the_map_stands(page, "live")
        where = page.locator("#where")
        expect(where, "a network no cell carries wasn't said so").to_contain_text(
            "find reads quest.gone on no cell here", timeout=PACE_MS
        )
        expect(page.locator("#find"), "find opened on nothing").to_be_hidden()
        assert page.evaluate("location.hash") == "", "the address still named a network"
        page.evaluate("location.hash = '#net=cell.GONE00'")
        expect(where, "the ground of a cell not here was read as a network").to_contain_text(
            "The cell GONE00 is not on the map now"
        )
        assert page.evaluate("location.hash") == "", "the address still named a cell not here"
        # Open as the last cell alone comes to talk, the cells alone say
        # that none is left, rather than shutting with no word.
        page.wait_for_function(f"(p => p.talk === {len(TALKING)})({PAINTED})", timeout=PACE_MS)
        page.evaluate("location.hash = '#net=%23alone'")
        the_drawer_is(page, "Alone", why="the cells alone never opened")
        made_node.tell("tie", changed=[tie(ON_ITS_OWN, HEARD, 0.1)])
        expect(where, "the cells alone shut with no word").to_contain_text(
            "No cell stands alone now", timeout=PACE_MS
        )
        assert page.evaluate("location.hash") == "", "the address kept a ground that is none"
    finally:
        opened.close()


# What the page says before anything is opened: the walk's help, the keys,
# and Now's reading of the marks, with the machines shown and hidden.
def test_the_page_promises_nothing_it_never_draws(browser: Browser, made_served: Served) -> None:
    root, _ = made_served
    opened = Opened(browser, f"{root}mycelium/", SIZES[-1], "dark")
    try:
        page = opened.page
        the_map_stands(page, "live")
        page.locator("#now-control").click()
        the_drawer_is(page, "Now", why="Now never opened")
        for where in ("#map-help", "#keys", "#panel-body"):
            said = page.locator(where).evaluate("node => node.textContent")
            found = NEVER_DRAWN.search(said)
            assert found is None, f"{where} still speaks of a {found.group(0)}: {said[:200]}"
        expect(page.locator("#panel-body"), "the legend lost its machine").to_contain_text(
            "no line runs to it"
        )
    finally:
        opened.close()


def test_a_cell_says_which_cell_it_stands_by_and_why(browser: Browser, made_served: Served) -> None:
    root, _ = made_served
    opened = Opened(browser, f"{root}mycelium/", SIZES[-1], "dark")
    try:
        page = opened.page
        the_map_stands(page, "live")
        body, steps = page.locator("#panel-body"), page.locator("#trail-steps .step")
        # A cell made by another stands by its maker, and the trail climbs
        # through each cell it stands by in turn to the whole map.
        cell_opens(page, HEARD)
        expect(body, "a cell didn't say which cell made it").to_contain_text(
            re.compile(f"standing by {re.escape(HEADED['TERN01'])}.*, which made it", re.IGNORECASE)
        )
        expect(body, "a cell's quest was no longer among its facts").to_contain_text("Quest")
        expect(steps, "the trail didn't climb by who made whom").to_have_count(4)
        # A cell others stand by is one step of the trail, never its ring
        # and then itself.
        cell_opens(page, "TERN01")
        expect(body, "a cell didn't say who stands by it").to_contain_text(
            "with 1 cell standing by it"
        )
        expect(steps, "a cell others stand by was two steps of the trail").to_have_count(3)
        # With no maker said, a cell stands by the cell it talks with most,
        # where that one carries more talk than it does.
        cell_opens(page, "HERON2")
        expect(body, "a cell didn't say it stands by talk").to_contain_text(
            re.compile(
                f"standing by {re.escape(HEADED['HERON1'])}, the cell it talks with most",
                re.IGNORECASE,
            )
        )
        cell_opens(page, "HERON1")
        expect(body, "a cell others stand by didn't say it stands by none").to_contain_text(
            "stands by no other, with 1 cell standing by it"
        )
        # One that made none, was made by none and talks with none says so.
        page.evaluate(f"location.hash = '#cell={ON_ITS_OWN}'")
        the_drawer_is(page, ON_ITS_OWN_TITLE, why=f"{ON_ITS_OWN}'s drawer never opened")
        expect(body, "a cell alone didn't say it stands alone").to_contain_text("standing alone")
        # Now counts how the cells stand, and of how many the node says a maker.
        page.keyboard.press("Escape")
        page.locator("#now-control").click()
        the_drawer_is(page, "Now", why="Now never opened")
        expect(body, "Now didn't count how the cells stand").to_contain_text(STANDS)
        expect(body, "Now still counted orchestrations").not_to_contain_text("orchestration")
    finally:
        opened.close()


def test_a_machine_says_no_line_runs_to_it(browser: Browser, made_served: Served) -> None:
    root, _ = made_served
    opened = Opened(browser, f"{root}mycelium/#machine=osprey", SIZES[-1], "dark")
    try:
        page = opened.page
        the_map_stands(page, "live")
        the_drawer_is(page, "osprey", why="the machine's drawer never opened")
        body = page.locator("#panel-body")
        # A machine places no cell, so its drawer says where its cells
        # stand and promises no line the map does not draw.
        expect(body, "a machine didn't say no line runs to it").to_contain_text(
            "no line runs to it"
        )
        expect(body, "a machine didn't count its cells alone").to_contain_text(
            "Runs 3 cells, 1 of them standing alone."
        )
        expect(body, "a machine still spoke of cords").not_to_contain_text("cord")
        expect(body, "a machine still spoke of networks").not_to_contain_text(
            re.compile("network(?! page)")
        )
        # Shown, a machine still holds nothing: in the tree it is a row
        # beside the cells alone, and the trail to a cell alone climbs
        # through them to the whole map, by no machine.
        expect(
            page.locator('#tree [data-key="h:#alone"]'), "the cells alone hung from a machine"
        ).to_have_attribute("aria-level", "1", timeout=PACE_MS)
        expect(
            page.locator('#tree [data-key="m:osprey"]'), "a machine held cells in the tree"
        ).not_to_have_attribute("aria-expanded", re.compile("."))
        page.evaluate(f"location.hash = '#cell={ON_ITS_OWN}'")
        the_drawer_is(page, ON_ITS_OWN_TITLE, why=f"{ON_ITS_OWN}'s drawer never opened")
        steps = page.locator("#trail-steps .step")
        expect(steps, "the trail hung the cells alone from a machine").to_have_count(3)
        expect(steps.first, "the trail didn't start at the whole map").to_contain_text(
            "The whole map"
        )
        # Opening a ground frames its cells and nothing more: no line runs
        # to a machine, so with the machines shown the ground fills as much
        # of the map as with them hidden.
        shown = alone_framed(page)
        page.locator("#map-view").focus()
        page.keyboard.press("m")
        expect(page.locator("#world g.machine").first, "m hid no machine").not_to_be_visible()
        hidden = alone_framed(page)
        assert abs(shown - hidden) <= hidden / 50, (
            f"the cells alone were framed {shown:.0f} px wide with the machines shown "
            f"and {hidden:.0f} px with them hidden"
        )
    finally:
        opened.close()


def alone_framed(page: Page) -> float:
    """Open the cells alone afresh and say how wide the map then draws their ground."""
    page.evaluate("location.hash = ''")
    page.evaluate("location.hash = '#net=%23alone'")
    the_drawer_is(page, "Alone", why="the cells alone never opened")
    page.wait_for_timeout(REDRAWN_MS)
    box = page.locator('#world g.hub[data-key="h:#alone"]').bounding_box()
    assert box is not None, "the cells alone weren't drawn"
    return float(box["width"])


def test_a_map_laid_out_by_its_cells_reaches_every_cell(
    browser: Browser, made_served: Served
) -> None:
    root, _ = made_served
    opened = Opened(browser, f"{root}mycelium/?reach", SIZES[-1], "dark")
    try:
        html = opened.page.locator("html")
        # The answer is waited for until it has judged talk: a reading
        # drawn before the ties were heard judges none, and says so.
        expect(html, "the map never said a reach that judged talk").to_have_attribute(
            "data-reach", re.compile(rf'"talk":{len(TALKING)}\b'), timeout=PACE_MS
        )
        said = json.loads(html.get_attribute("data-reach") or "{}")
        assert said["by"] == "cells", f"the map answered for its layout by {said['by']}"
        assert said["cells"] == CELLS, f"the map reached {said['cells']} of {CELLS} cells"
        assert said["failures"] == [], f"a cell standing where it stands was missed: {said}"
    finally:
        opened.close()


@pytest.mark.parametrize("look", LOOKS)
@pytest.mark.parametrize("size", SIZES)
def test_a_map_laid_out_by_its_cells_passes_the_page_checks(
    browser: Browser, made_served: Served, size: tuple[int, int], look: str
) -> None:
    root, _ = made_served
    opened = Opened(browser, f"{root}mycelium/", size, look)
    try:
        the_map_stands(opened.page, "live")
        the_map_counts(opened.page, COUNTED, "the map didn't draw")
        opened.passes_the_skills_checks()
        found = opened.page.evaluate((HERE / "site-checks.js").read_text())
        assert found == [], f"site-checks.js at {size} in the {look} look found {found}"
    finally:
        opened.close()
