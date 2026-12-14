"""The machines' page reads live from the system daemon, through the sites' server, in a browser.

The page is the one Nix builds, served by the real local-sites server beside a
stand-in system daemon (modules/local-sites/tests/stand_in_daemon.py), trimmed
to the kinds home.nix declares (SYSTEM_KINDS). The stand-in holds either
system.json, two machines at hand and a builder under test names, or the scale
the page was drawn at (`fleet`): one machine at hand and 106 in the cloud, 15
at work, 32 idle and 59 out of reach, six of those still holding cells, and
one more stopped on purpose.

It must say it's live as one outline, a row for each machine at hand and the
parts across them, with no row for a part of the cloud that holds nothing;
open a row in place at a press or a key and shut it again; step the cursor
through every row; end what is open deepest on its ways out, each leading
where it says and taken by its key; keep focus on a way out through a drawing,
and the keys with it; give the cursor to the row the pointer moves onto; open
for a machine's address, for one drawn, one in a part of the cloud, one only
counted, one stopped and one the page doesn't have, say what such a landing
has to say inside the window, beside the cursor, seen as it is heard, through
a scroll and until a key or a press on a row, which still grows or folds, or
until a reading makes it untrue, and through a machine named before its record
and a daemon gone; wait for one still coming, stop waiting at the reader's
move on the drawn page or its patience, whatever the clock on the wall says,
say that at the foot where it moves no row, keep the ask through a move before
the first drawing, and never leave the address naming a machine that isn't
open; leave the rows and the one open where the reader has them through a
reading, at hand and in a part of the cloud, whose rows stand by name, and
list none anew where nothing was read; set what a reading changed in place,
under a selection and a press, a row that goes taking only itself, so a
selection or focus in a row after it stays, a note that goes leaving the
block open under it, a way out that goes making no other link into it, a
reorder moving the fewest rows, the outline reading through all of it as its
last drawing written fresh, and a drawing that fails part-way made whole by
the next; follow a machine that turns, one that goes out of reach with what it
still carries, one that goes, a builder on its own watch and a part read from
a kept answer;
say broken when the daemon stops and live again when it's back, and stale when
the server goes; hold still as it draws; be shown at a reader's first key,
press or Tab while it waits, the press only showing it, and at its cap when
nothing draws; keep to its budget; at the scale it was drawn at, draw only the
rows that are open, say at rest the room a machine has left and stand a part of
the cloud on the cells it could hold, its ground just under it and said in
words on a phone and where no pointer can rest, say a machine's fullest reading
in words only where it is
filling, hold each of the drawing's six states, the line naming
those stopped and a machine named before its record to the skill's rules at
rest and its words to their contrast at a phone's width and a desk's, with
every mark on the first line of its words and every figure ending at one edge;
hold the fold of more than eight at hand to the same; stand to the drawing's measures;
grow a row open and fold it shut, and move nothing where less motion is asked
for; bring the cursor's sprig in only where a key moved it; keep a long name
inside its row; and pass the web-design skill's page checks at both widths in
both looks. Anything the page logs fails it, since that is how it drew four
empty parts unseen on 16 November. The server, the browser and the tab are
modules/local-sites/tests/live_page.py's.

Long because every case reads the one page against the one stand-in daemon and
its two fixtures, which a split would copy into each half.
"""

import json
import os
import re
from contextlib import contextmanager
from datetime import UTC, datetime, timedelta
from pathlib import Path
from typing import TYPE_CHECKING

import live_page
import pytest
from live_page import (
    CAP_HELD,
    CAPPED_MS,
    DESK,
    FIRST_SEEN,
    LOOKS,
    PHONE,
    SIZES,
    TABBED,
    Budget,
    Opened,
    Served,
    a_press_with_no_click_lets_a_key_act,
    first_press_only_shows,
    readied,
    serving,
    shown_by_its_cap,
    shows_at_a_key,
    shows_at_a_press,
    shows_at_a_tab,
)
from playwright.sync_api import Browser, Locator, Page, expect
from stand_in_daemon import StandIn

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator

type Record = dict[str, object]
type Kinds = dict[str, list[Record]]

HERE = Path(__file__).parent
# The system daemon reads its sources every few seconds, so a change must show well inside this.
PACE_MS = 6000
# The feed waits up to 30 seconds between tries once the daemon has been gone a while.
RETRY_MS = 35000
# A clock time, which moves each minute, and so never in a live region a reader hears.
CLOCK = re.compile(r"\d\d:\d\d")
# What a first visit to the page may cost, drawn from system.json's two machines at hand and the
# parts across them, as measured with its keys' groups stood in columns: 31 files, 493.0 KB (504,860
# bytes) and 178 elements, where the page before it, on which minus goes up to his sites, was held
# to 31 files, 486 KB and 195 elements and cost 485.9 KB (497,589 bytes), the page whose row going
# moved no row that stays to 31 files, 485 KB and 195 elements and cost 485.0 KB (496,610 bytes),
# the page that first set a reading in place to the same and cost 484.8 KB (496,486 bytes), the page
# that first said and drew the room a machine has left to 31 files, 481 KB and 195 elements and cost
# 480.4 KB (491,938 bytes), the outline that said what it read to 30 files, 475 KB and 182 elements,
# and the page before it, of bridges and boxes, to 26 files, 462 KB and 420 elements. The 4,090
# bytes more are the list of keys': 2,739 in the kit's sheet, which draws it for every redrawn page,
# 1,341 in keys.js, which closes it at a press outside and gives it focus, and 10 in markup that
# asks. Of the 979 before them, 968 are what minus costs, the kit's step out of what is open, or up
# the way home, and the page's asking of it, and 11 came after it. The 124 before them are page.js:
# what is drawn no more taken out before anything moves, a row and a way out known again by name and
# anything else by its kind and class, and a reorder moving the fewest, less the lines that found a
# way out again to give it back its focus, which it now keeps. The 4,548 before them are the page's
# own modules and sheets: 1,802 of them the outline set in place, node by node, where it was written
# whole, so a reading takes no selection and no press with it; the rest a machine kept in the row
# the reader holds it in, at hand or in the cloud, a part's ground counted over its machines in
# reach and said in words on a phone, a machine's fullest reading said only where it is filling, a
# link to the launcher held to its row's name, and words made safe wherever a drawing says them. The
# files are the page, three faces, the theme's two sheets, the kit's two and the page's two, eight
# of the kit's modules, the page's twelve and the sprig. Four of them are what every outline reads
# of the kit: its outline.ts and walk.ts, the steps.ts the walk steps by, and the sprig the head and
# the cursor are masked with, a file since a site carried off as a folder loads no data: address.
# The kilobytes are those files' bodies, 332 of them the three faces, with 996 bytes of room. The
# elements are the list of keys and its switch, the document's head, the page's head, the outline's
# three rows with their drawings, each of a machine's three bars in a group with its words and what
# is heard of them, and the foot's two parts, the one seen and the one heard, with none of room.
BUDGET = Budget(files=31, kilobytes=494, elements=195)
# How far the page may shift unasked: a tenth of the web's "good" bound, which a font
# swapping in stays under, and a row arriving doesn't.
STILL = 0.01
# Every shift of the page the reader didn't cause, from its first paint on.
SHIFTS = """globalThis.shifted = 0;
new PerformanceObserver((list) => {
  for (const each of list.getEntries()) {
    globalThis.shifted += each.hadRecentInput ? 0 : each.value;
  }
}).observe({ type: "layout-shift", buffered: true });"""
# What site.css makes of the body's opacity while the page is held, and once it is shown.
UNSEEN = "0"
SEEN = "1"
# The mark index.html sets on the page and site.ts clears once it first draws, and the mark
# draw.ts sets on a row opened in place.
WAITS = re.compile(r"\bwaits\b")
OPEN = re.compile(r"\bopen\b")
# The marks the kit's outline.ts sets on the row the cursor is on, and on it once it has
# stayed there through a drawing.
UNDER = re.compile(r"\bhere\b")
STAYED = re.compile(r"\bstill\b")
# The mark draw.ts sets on the row open deepest, whose ways out are drawn and its keys taken.
DEEPEST = re.compile(r"\bdeepest\b")
# What the outline draws first, which nothing but a draw puts on the page.
DRAWN = "#outline [role=treeitem]"
# How the page is held, read the way it sets it: the mark index.html sets and site.ts clears,
# what site.css makes of the body's opacity under it, whether a row is drawn, and when. It's
# read once as the page loads, before a watch can draw, and once as the mark goes, since by
# the time a test looks the cap may have shown the page anyway.
HELD = f"""const heldOf = () => ({{
  waits: document.documentElement.classList.contains("waits"),
  opacity: getComputedStyle(document.body).opacity,
  drawn: document.querySelector("{DRAWN}") !== null,
  at: performance.now(),
}});
document.addEventListener("DOMContentLoaded", () => {{
  globalThis.loaded = heldOf();
}});
new MutationObserver((_, watching) => {{
  const waits = document.documentElement.classList.contains("waits");
  if (globalThis.loaded !== undefined && !waits) {{
    globalThis.shown = heldOf();
    watching.disconnect();
  }}
}}).observe(document, {{ attributes: true, attributeFilter: ["class"], subtree: true }});"""
# The rows that stand for many machines, as outline.ts names them, and the two that stand
# for none.
WORK, IDLE, AWAY, STOPPED, ACROSS = "work", "idle", "away", "stopped", "across"
# What every cloud machine's name opens with at the scale the page was drawn at, a made-up
# word, and the digits its machines are told apart by.
CLOUD = "nest-cloud-k4t9wq-1796"
# The cloud's machines at work at that scale, as the drawing has them: the last six digits
# of each one's name, the cells it holds, and how busy its processor, how full its memory
# and how full its disk are. The first has a disk nearly full, which the daemon judges bad.
# A processor is told to the core, as the daemon tells one of more than ten.
AT_WORK = [
    ("417287", 6, 0.07, 0.1, 0.96),
    ("531904", 15, 0.41, 0.2, 0.71),
    ("602118", 12, 0.22, 0.14, 0.62),
    ("588340", 9, 0.13, 0.13, 0.55),
    ("611672", 7, 0.09, 0.11, 0.48),
    ("574026", 7, 0.11, 0.1, 0.8),
    ("620455", 6, 0.08, 0.08, 0.33),
    ("498213", 4, 0.05, 0.08, 0.44),
    ("633901", 3, 0.04, 0.07, 0.29),
    ("641187", 3, 0.04, 0.06, 0.31),
    ("655730", 2, 0.03, 0.06, 0.26),
    ("659264", 2, 0.02, 0.05, 0.23),
    ("668019", 1, 0.01, 0.05, 0.4),
    ("671552", 1, 0.01, 0.05, 0.18),
    ("674806", 1, 0.0, 0.05, 0.08),
]
# The most cells each of the cloud's machines declares it holds, so a part of the cloud is
# drawn against the cells it could hold: 79 of 300 at work, and none of 640 idle.
CELLS_AT_MOST = 20
NEARLY_FULL = f"{CLOUD}417287"
# The six out of reach that still hold cells: each one's digits, its cells and how many days
# ago it was last heard. And how many machines were last heard each day, today last, those
# six among them: 59 in all.
STRANDED = [
    ("275904", 5, 7),
    ("402277", 2, 3),
    ("389120", 1, 3),
    ("455018", 1, 2),
    ("470663", 1, 1),
    ("481139", 1, 1),
]
HEARD_A_DAY = [4, 23, 3, 0, 3, 9, 9, 7, 1]
# How many of the cloud's machines are ready and hold nothing, and how many of those the row
# names once it is open.
IDLE_COUNT = 32
IDLE_NAMED = 9
# The one machine more the fleet holds, stopped on purpose with a disk nearly full: no row and
# no square, a name in the quiet line, and what it still carries said there.
HALTED = f"{CLOUD}300042"
GIGABYTE = 1_000_000_000
# The rows the fleet draws at rest: the drawing's five, and the line naming the one stopped.
AT_REST = ["machine:kestrel", WORK, IDLE, AWAY, STOPPED, ACROSS]
# The figures the daemon tells of every machine, in its order (ties.rs's `figures`), each none
# for a machine whose node says no more of it than its name.
FIGURES = [
    "model",
    "system",
    "os",
    "disk",
    "disk_free",
    "cores",
    "cpu_busy",
    "memory",
    "memory_available",
    "charge",
    "on_battery",
    "updated_at",
    "update_step",
    "update_why",
    "costs_money",
    "lent",
    "cells_at_most",
]
# The longest name the daemon gives a way into the launcher for, as mycelium-link takes one.
LINKED_AT_MOST = 64
# The most elements the page may draw at rest at that scale: 316 as measured, 106 of them a
# square a machine, where the page before it drew 420 for two machines. Fifteen more than
# the outline first drew: the three bars of the machine at hand, each saying itself, what is
# heard of them, and the ground under two parts of the cloud with its words.
AT_REST_AT_SCALE = 320


def cloud_machine(digits: str, **ties: object) -> Record:
    """Make a cloud machine's record, as the daemon would send one for the name ending `digits`."""
    name = f"{CLOUD}{digits}"
    return {
        "key": f"machine:{name}",
        "kind": "machine",
        "part": "machines",
        "name": name,
        "health": "good",
        "says": "is ready",
        "side": [],
        "looks": [],
        "address": f"system/#machine={name}",
        "ties": {
            "reached": True,
            "stopped": False,
            "heard_at": None,
            "cells": {"busy": 0, "idle": 0, "ended": 0},
            "network": [],
            "code": None,
            "acts": {"link": f"mycelium:machine/{name}?from=system", "commands": []},
            **ties,
        },
    }


def cloud_figures(cores: int, memory: int, used: tuple[float, float, float]) -> Record:
    """Give a cloud machine's figures: its size, and how much of each of its three is in use."""
    busy, held, full = used
    disk = 492 * GIGABYTE
    return {
        "model": None,
        "system": "linux",
        "os": "NixOS 26.11 (Zokor)",
        "cores": cores,
        "cpu_busy": round(busy * cores) / cores,
        "cells_at_most": CELLS_AT_MOST,
        "memory": memory * GIGABYTE,
        "memory_available": round(memory * (1 - held)) * GIGABYTE,
        "disk": disk,
        "disk_free": round(492 * (1 - full)) * GIGABYTE,
        "updated_at": "2026-12-11T13:27:00Z",
        "update_step": "done",
        "costs_money": True,
        "lent": True,
    }


def at_hand(kestrel: Record) -> Record:
    """Give `kestrel`, system.json's machine at hand, as the drawing has it: ready, 18 cells."""
    ties = kestrel["ties"]
    assert isinstance(ties, dict), f"system.json's kestrel has no ties: {ties!r}"
    figures = {
        **ties["figures"],
        "cpu_busy": 0.1,
        "memory": 67 * GIGABYTE,
        "memory_available": 31 * GIGABYTE,
        "disk": 1023 * GIGABYTE,
        "disk_free": 369 * GIGABYTE,
        "charge": 74,
    }
    cells = {"busy": 6, "idle": 12, "ended": 0}
    told = {"health": "good", "says": "is ready", "side": [], "looks": []}
    return {**kestrel, **told, "ties": {**ties, "figures": figures, "cells": cells}}


def days_ago(days: int) -> str:
    """Give a moment `days` days back that is on its own day wherever the clock stands.

    Noon of that day, or the start of today for none, so no test is red by the hour it runs.
    """
    today = datetime.now(UTC).replace(hour=0, minute=0, second=0, microsecond=0)
    at = today if days == 0 else today - timedelta(days=days) + timedelta(hours=12)
    return at.isoformat().replace("+00:00", "Z")


def fleet() -> Kinds:
    """Give the records of the scale the page was drawn at: 107 machines, 106 of them the cloud's.

    One machine at hand over system.json's parts and builder; 15 of the cloud's at work, 79
    cells between them and one with a disk nearly full; 32 idle; and 59 out of reach, six of
    them still holding 11 cells. One more is stopped on purpose, which the drawing doesn't
    show, so the line naming those stopped is held to the look's rules as the rows are.
    """
    small: Kinds = json.loads((HERE / "system.json").read_text())["kinds"]
    hand = at_hand(next(each for each in small["machine"] if each["name"] == "kestrel"))
    work = []
    for digits, cells, busy, held, full in AT_WORK:
        told = {"busy": max(1, cells // 3), "idle": cells - max(1, cells // 3), "ended": 0}
        work.append(
            cloud_machine(digits, cells=told, figures=cloud_figures(96, 378, (busy, held, full)))
        )
    look = {
        "side": "nearly full disk, 20 GB free",
        "matters": "Builds and sessions there fail once it fills.",
        "health": "bad",
    }
    work[0] |= {"health": "bad", "side": [look["side"]], "looks": [look]}
    idle = [
        cloud_machine(
            f"7{each:05d}",
            figures=cloud_figures(*((96, 378) if each % 2 else (88, 346)), (0.0, 0.05, 0.1)),
        )
        for each in range(IDLE_COUNT)
    ]
    gone = {"side": "out of reach", "matters": "Nothing there can be steered.", "health": "bad"}
    lost: Record = {"health": "bad", "says": "is out of reach", "side": ["out of reach"]}
    # A machine the node can't reach keeps the record it last gave, so the daemon tells the
    # figures it said then, what it declared of itself among them.
    kept = cloud_figures(96, 378, (0.0, 0.05, 0.1))
    away = [
        cloud_machine(
            digits,
            reached=False,
            heard_at=days_ago(days),
            cells={"busy": 0, "idle": cells, "ended": 0},
            figures=kept,
        )
        for digits, cells, days in STRANDED
    ]
    for day, heard in enumerate(reversed(HEARD_A_DAY)):
        named = sum(1 for _, _, days in STRANDED if days == day)
        away += [
            cloud_machine(
                f"9{day}{each:04d}",
                reached=False,
                heard_at=days_ago(day),
                figures=kept,
            )
            for each in range(heard - named)
        ]
    halted = cloud_machine("300042", reached=False, stopped=True, figures=kept)
    brim = look | {"side": "nearly full disk, 7 GB free"}
    halted |= {"health": "bad", "says": "is stopped", "side": [brim["side"]], "looks": [brim]}
    reached = [hand, *work, *idle]
    machines = [*reached, *(each | lost | {"looks": [gone]} for each in away), halted]
    things = [*(each["key"] for each in machines), "builder:heron"]
    parts = [
        each | {"things": things} if each["key"] == "part:machines" else each
        for each in small["part"]
    ]
    return {**small, "part": parts, "machine": machines}


def all_his_own(kinds: Kinds) -> Kinds:
    """Give `kinds` with every machine one of Joel's own, so more than eight are at hand.

    Every machine's record as it was, its node's entry saying it isn't lent and costs nothing,
    so the fleet is 107 machines at hand: eight rows and the fold.
    """
    machines: list[Record] = []
    for each in kinds["machine"]:
        ties = each["ties"]
        assert isinstance(ties, dict), f"a machine of the fleet has no ties: {each!r}"
        figures = {**(ties.get("figures") or {}), "lent": False, "costs_money": False}
        machines.append({**each, "ties": {**ties, "figures": figures}})
    return {**kinds, "machine": machines}


@contextmanager
def served_with(folder: Path, kinds: Kinds) -> Iterator[tuple[Served, StandIn]]:
    """Serve the page beside a stand-in daemon holding `kinds`, giving the server and the daemon."""
    daemon = StandIn(folder / "system.sock", "system", kinds).start()
    # The kinds home.nix declares for the feed, so one it leaves out fails here.
    declared: dict[str, dict[str, object]] = json.loads(os.environ["SYSTEM_KINDS"])
    feed = {"socket": str(daemon.path), "kinds": declared}
    try:
        with serving(folder, {"system": os.environ["SYSTEM_SITE"]}, {"system": feed}) as served:
            yield served, daemon
    finally:
        daemon.leave()


@pytest.fixture
def system_daemon(tmp_path: Path) -> Iterator[tuple[Served, StandIn]]:
    """Serve the page beside a stand-in holding system.json's two machines at hand."""
    with served_with(tmp_path, json.loads((HERE / "system.json").read_text())["kinds"]) as both:
        yield both


@pytest.fixture
def system_served(system_daemon: tuple[Served, StandIn]) -> Served:
    """Give the server the page is served by, beside system.json's stand-in."""
    return system_daemon[0]


@pytest.fixture
def daemon(system_daemon: tuple[Served, StandIn]) -> StandIn:
    """Give the stand-in daemon holding system.json, for a test to move."""
    return system_daemon[1]


@pytest.fixture
def system_opened(browser: Browser, system_served: Served) -> Iterator[Opened]:
    """Open the page at a desk's width in the dark look, failing at the end on what it logged."""
    root, _ = system_served
    opened = Opened(browser, f"{root}system/", SIZES[-1], "dark")
    yield opened
    opened.close()


@pytest.fixture
def system_page(system_opened: Opened) -> Page:
    """Hand over the page live and drawn, since a press on a page still waiting only shows it."""
    reads_whole(system_opened.page)
    return system_opened.page


@pytest.fixture
def fleet_served(tmp_path: Path) -> Iterator[tuple[Served, StandIn]]:
    """Serve the page beside a stand-in holding the scale it was drawn at."""
    with served_with(tmp_path, fleet()) as both:
        yield both


def says_it_stands(page: Page, state: str, timeout: int = PACE_MS) -> None:
    """Expect the foot to say the page stands as `state`."""
    expect(page.locator("#asof"), f"the page never said it was {state}").to_have_attribute(
        "data-state", state, timeout=timeout
    )


def reads_whole(page: Page, last: str = ACROSS) -> None:
    """Read the page live, shown and drawn down to its row `last`, the parts across by default."""
    says_it_stands(page, "live")
    expect(row(page, last), f"the row {last} was never drawn").to_be_visible(timeout=PACE_MS)
    expect(page.locator("html"), "the page was never shown").not_to_have_class(
        WAITS, timeout=PACE_MS
    )


def row(page: Page, name: str) -> Locator:
    """Find the row the outline names `name`: a machine's key, or the name of a row for many."""
    return page.locator(f'#outline [role=treeitem][data-id="{name}"]')


def machine(page: Page, name: str) -> Locator:
    """Find the row of the machine the node names `name`."""
    return row(page, f"machine:{name}")


def line(of: Locator) -> Locator:
    """Find the row `of`'s own line, which is pressed, apart from what the row holds once open."""
    return of.locator(":scope > :is(.line, .kid)")


def held_by(of: Locator) -> Locator:
    """Find what the row `of` holds once it is open."""
    return of.locator(":scope > [role=group]")


def cursor(page: Page) -> Locator:
    """Find the row the cursor is on."""
    return page.locator("#outline [role=treeitem].here")


def pressed_open(of: Locator, what: str) -> Locator:
    """Press the row `of` on its own line and give it back once a screen reader hears it open."""
    line(of).click()
    expect(of, f"a press on {what} left it shut").to_have_attribute(
        "aria-expanded", "true", timeout=PACE_MS
    )
    return of


def settled(page: Page) -> None:
    """Wait until nothing on the page is still arriving or folding away, so it's read at rest."""
    page.wait_for_function("() => document.getAnimations().length === 0", timeout=PACE_MS)


def titled(page: Page, title: str) -> None:
    """Expect the tab to count what is worth a look as `title` does."""
    expect(page, f"the tab never said {title}").to_have_title(title, timeout=PACE_MS)


def heard(page: Page, address: str) -> None:
    """Follow `address` on the open page, once the page has heard it."""
    # The page's own listener was added first, so it has run when this one does.
    page.evaluate(
        """(address) => new Promise((done) => {
            addEventListener("hashchange", () => done(), { once: true });
            location.hash = address;
        })""",
        address,
    )


def fragment(page: Page) -> str:
    """Read the address's fragment in the page itself, once a key's own handlers have run.

    The tab's own word for its address comes by an event of the browser's, which may land
    after a key's press has answered, so an address a key should leave alone is read here.
    """
    said: str = page.evaluate("() => location.hash")
    return said


def ties_of(name: str, **said: object) -> Record:
    """Give the ties the daemon tells of `name`, one of Joel's own its node says little of.

    Every tie is told, as ties.rs tells them: in reach, holding no cells, on no network the
    net names, its code read elsewhere, every figure none but that it isn't lent, and its way
    into the launcher where its name is one mycelium-link takes. `said` is told over them.
    """
    acts = {
        "link": f"mycelium:machine/{name}?from=system",
        "commands": [f"mycelium sprout --on {name}", f"mycelium update {name}"],
    }
    return {
        "reached": True,
        "stopped": False,
        "heard_at": None,
        "cells": {"busy": 0, "idle": 0, "ended": 0},
        "network": [],
        "code": None,
        "figures": dict.fromkeys(FIGURES) | {"lent": False},
        "acts": acts if len(name) <= LINKED_AT_MOST else None,
        **said,
    }


def machine_called(name: str) -> Record:
    """Make a fine machine's record, as the daemon would send one of Joel's own for `name`."""
    return {
        "key": f"machine:{name}",
        "kind": "machine",
        "part": "machines",
        "name": name,
        "health": "good",
        "says": "is fine",
        "side": [],
        "ties": ties_of(name),
    }


def named_by_the_part(daemon: StandIn, *names: str) -> None:
    """Have the machines part name `names` after system.json's own, as a new machine's does."""
    things = ["machine:kestrel", "machine:osprey", *(f"machine:{name}" for name in names)]
    daemon.tell("part", changed=[{"key": "part:machines", "things": [*things, "builder:heron"]}])


def awaits_one(page: Page) -> None:
    """Expect the outline to say the part names one machine more than it has read."""
    expect(
        page.locator("#outline > .empty"), "a machine named before its record went unsaid"
    ).to_have_text("One more machine named, not read yet.", timeout=PACE_MS)


def test_the_machines_page_draws_its_outline_live(system_page: Page) -> None:
    """Live, each machine at hand is a row, the parts across them the last, and the foot says so."""
    titled(system_page, "Your Machines: 4 worth a look")
    rows = system_page.locator("#outline > [role=treeitem]")
    named = [each.get_attribute("data-id") for each in rows.all()]
    assert named == ["machine:kestrel", "machine:osprey", ACROSS], (
        f"with no machine in the cloud the outline drew {named}"
    )
    kestrel = line(machine(system_page, "kestrel"))
    expect(kestrel.locator(".name"), "kestrel's row didn't name it").to_have_text("kestrel")
    expect(kestrel.locator(".says"), "kestrel's row didn't say what asks").to_contain_text(
        "this machine · booted 3 hours ago after a firmware error"
    )
    expect(kestrel.locator(".when"), "kestrel's row didn't say its cells").to_have_text("9 cells")
    expect(system_page.locator("#asof"), "the line a reader hears said the minute").to_have_text(
        re.compile(r"^Live since \d\d:\d\d\.$")
    )
    expect(system_page.locator("#read-at"), "the page didn't say when and where").to_have_text(
        re.compile(r"^ Read \d\d:\d\d on kestrel\.$")
    )
    live = system_page.locator("[role=status], [aria-live]")
    expect(live, "the page holds more than its one live region").to_have_count(1)


def test_a_press_opens_a_row_in_place_and_a_second_shuts_it(system_page: Page) -> None:
    """A press opens a row under itself, one open at a time, and a second press shuts it."""
    kestrel = pressed_open(machine(system_page, "kestrel"), "kestrel")
    expect(kestrel, "the row opened wasn't the one open deepest").to_have_class(DEEPEST)
    expect(held_by(kestrel).locator(".what").first, "kestrel opened to no reading").to_have_text(
        "Processor"
    )
    expect(cursor(system_page), "a press didn't put the cursor on its row").to_have_attribute(
        "data-id", "machine:kestrel"
    )
    osprey = pressed_open(machine(system_page, "osprey"), "osprey")
    expect(kestrel, "opening osprey left kestrel open beside it").not_to_have_class(OPEN)
    expect(osprey, "the row opened after it wasn't the one open deepest").to_have_class(DEEPEST)
    line(osprey).click()
    expect(osprey, "a second press didn't shut osprey").not_to_have_class(OPEN)
    expect(system_page.locator("#outline"), "a press took focus off the outline").to_be_focused()


def test_minus_steps_out_and_with_nothing_open_goes_up_to_your_sites(system_page: Page) -> None:
    """Minus shuts the open row and stays; pressed again it follows the way home."""
    pressed_open(machine(system_page, "kestrel"), "kestrel")
    live_page.goes_up_on_minus(system_page, ['[role="treeitem"][aria-expanded="true"]'])


def test_the_keys_step_the_cursor_and_open_what_it_is_on(system_page: Page) -> None:
    """The keys step through every row drawn, open the one the cursor is on and step out."""
    system_page.locator("#outline").focus()
    keyboard = system_page.keyboard
    expect(cursor(system_page), "the cursor didn't open on the first row").to_have_attribute(
        "data-id", "machine:kestrel"
    )
    for key, lands in [("j", "machine:osprey"), ("G", ACROSS), ("k", "machine:osprey")]:
        keyboard.press(key)
        expect(cursor(system_page), f"{key} didn't step to {lands}").to_have_attribute(
            "data-id", lands
        )
    keyboard.press("g")
    keyboard.press("Enter")
    kestrel = machine(system_page, "kestrel")
    expect(kestrel, "Return didn't open the row the cursor is on").to_have_class(OPEN)
    keyboard.press("ArrowRight")
    # A shutting row folds away over a moment, so one that stayed is read once nothing moves.
    settled(system_page)
    expect(kestrel, "the right arrow shut what Return opened").to_have_class(OPEN)
    # Escape is the one key of the kit's walk the page leaves out. A step out bares the address
    # before its row has folded away, so the address still naming kestrel says there was none.
    keyboard.press("Escape")
    said = fragment(system_page)
    assert said == "#machine=kestrel", f"Escape stepped out of kestrel, leaving the address {said}"
    keyboard.press("-")
    expect(kestrel, "- didn't step out of kestrel").not_to_have_class(OPEN)
    keyboard.press("ArrowRight")
    expect(kestrel, "the right arrow didn't open the row").to_have_class(OPEN)
    keyboard.press("ArrowLeft")
    expect(kestrel, "the left arrow didn't step out of kestrel").not_to_have_class(OPEN)
    selected = system_page.locator("#outline [aria-selected=true]")
    expect(selected, "a screen reader isn't told the one row the cursor is on").to_have_count(1)


# Notes each way out a key or a press follows, by the key it wears and where it leads, and
# follows none, so the page stays where it is and no link asks the browser for a program.
WAYS_KEPT = """() => {
  globalThis.taken = [];
  const kept = (event) => {
    const way = event.target.closest?.("a[data-way]");
    if (way) {
      event.preventDefault();
      globalThis.taken.push([way.dataset.way, way.getAttribute("href")]);
    }
  };
  document.addEventListener("click", kept, true);
}"""
# The keys that take a way out, as the list of keys names them, and the ways out of a machine
# at hand, read on itself, by the key each wears: its row in the launcher, its place on the
# map and on the network, the code and its disk.
WAY_KEYS = ["l", "m", "n", "c", "d", "b"]
KESTREL_WAYS = {
    "l": "mycelium:machine/kestrel?from=system",
    "m": "../mycelium/#machine=kestrel",
    "n": "../network/#device=mac%3A0a",
    "c": "../code/",
    "d": "../disk/",
}


def test_a_machine_at_hand_opens_to_its_readings_and_its_ways_out(system_page: Page) -> None:
    """Opened, a machine at hand draws each reading, its pairs and its ways out, a key each."""
    kestrel = pressed_open(machine(system_page, "kestrel"), "kestrel")
    lines = held_by(kestrel).locator(":scope > p.kid .what")
    expect(lines, "kestrel's lines weren't its readings in order").to_have_text(
        ["Processor", "Memory", "Disk", "Battery", "Cells", "Network", "Code"]
    )
    figures = held_by(kestrel).locator(":scope > p.kid .num")
    expect(figures, "each line's figure wasn't at its far edge").to_have_text(
        ["2 free", "20 GB free", "135 GB free", "80%", "9", "180 Mb/s", "40 trees"]
    )
    said = held_by(kestrel).locator(":scope > p.kid .quiet").first
    expect(said, "its processor wasn't said at its own scale, in cores").to_have_text("of 16 cores")
    signal = held_by(kestrel).locator(":scope > p.kid", has_text="Network").locator(".meter")
    expect(signal, "its radio's signal wasn't drawn as a meter like the others").to_have_count(1)
    worth = held_by(kestrel).locator(":scope > .worth")
    expect(worth, "what is worth a look wasn't said on the row it belongs to").to_contain_text(
        "booted 3 hours ago after a firmware error"
    )
    pairs = held_by(kestrel).locator(".facts dt")
    expect(pairs, "kestrel's pairs weren't its model, system and update").to_have_text(
        ["model", "system", "updated"]
    )
    ways = system_page.locator("#outline .ways a[data-way]")
    drawn = {each.get_attribute("data-way"): each.get_attribute("href") for each in ways.all()}
    assert drawn == KESTREL_WAYS, f"kestrel's ways out lead to {drawn}, not {KESTREL_WAYS}"
    for each in ways.all():
        key = each.get_attribute("data-way") or ""
        expect(each.locator("kbd"), f"the way {key} didn't wear its key").to_have_text(key)
    address = system_page.url
    system_page.evaluate(WAYS_KEPT)
    for key in WAY_KEYS:
        system_page.keyboard.press(key)
    taken = system_page.evaluate("() => globalThis.taken")
    wanted = [[key, KESTREL_WAYS[key]] for key in WAY_KEYS if key in KESTREL_WAYS]
    assert taken == wanted, f"the keys {WAY_KEYS} on kestrel took {taken}, not {wanted}"
    assert system_page.url == address, f"a way out's key left the page for {system_page.url}"
    # Another machine's code is read on itself, so it has no line of it here, and its disk is
    # not this page's to lead to. A wire has no signal to draw.
    osprey = pressed_open(machine(system_page, "osprey"), "osprey")
    others = [each.get_attribute("data-way") for each in ways.all()]
    assert others == ["l", "m", "n"], f"osprey, read from kestrel, offered the ways {others}"
    expect(
        held_by(osprey).locator(":scope > p.kid .what"),
        "osprey's lines weren't what its record holds",
    ).to_have_text(["Processor", "Memory", "Disk", "Cells", "Network"])
    wire = held_by(osprey).locator(":scope > p.kid", has_text="Network").locator(".meter")
    expect(wire, "a machine on a wire drew a signal").to_have_count(0)


def test_the_parts_across_the_machines_open_to_a_line_each(system_page: Page) -> None:
    """The last row opens to the mycelium, the network, the code and the builders, a line each."""
    across = row(system_page, ACROSS)
    expect(line(across).locator(".asks"), "the row didn't name what asks").to_have_text(
        "the mycelium and the network"
    )
    pressed_open(across, "the parts across the machines")
    names = held_by(across).locator("p.kid .what")
    expect(names, "the parts weren't a line each").to_have_text(
        ["Mycelium", "Network", "Code", "Builders"]
    )
    said = held_by(across).locator("p.kid .quiet")
    expect(said, "each part didn't say what is worth a look in it").to_have_text(
        [
            "4 sessions say they run with their processes gone",
            "the attic's radio is busy 53% of the time, and 3 more",
            "nothing in it is worth a look",
            "heron answers and takes 4 builds at once",
        ]
    )
    figures = held_by(across).locator("p.kid .num")
    expect(figures, "each part didn't say its one figure").to_have_text(
        ["15 cells", "12 devices", "40 trees", "1"]
    )
    ways = held_by(across).locator(".ways a[data-way]")
    led = {each.get_attribute("data-way"): each.get_attribute("href") for each in ways.all()}
    wanted = {
        "m": "../mycelium/",
        "n": "../network/",
        "c": "../code/",
        "b": "../mycelium/#builder=heron",
    }
    assert led == wanted, f"the parts' ways out lead to {led}, not {wanted}"


def test_a_machines_address_opens_it_in_the_outline(
    browser: Browser, system_served: Served
) -> None:
    """A machine's address opens its row with the cursor on it, and one for none says so."""
    root, _ = system_served
    opened = Opened(browser, f"{root}system/#machine=osprey", SIZES[-1], "dark")
    page = opened.page
    try:
        reads_whole(page)
        osprey = machine(page, "osprey")
        expect(osprey, "osprey's address didn't open it").to_have_class(OPEN)
        expect(cursor(page), "osprey's address didn't put the cursor on it").to_have_attribute(
            "data-id", "machine:osprey"
        )
        expect(page, "the address stopped naming what is open").to_have_url(
            f"{root}system/#machine=osprey"
        )
        heard(page, "#machine=heron")
        foot = page.locator("#asof")
        nobody = "No machine here is called heron."
        expect(foot, "an address for no machine here didn't say so").to_contain_text(nobody)
        # Heard at the foot, where it takes no room, and seen in the outline, under the line
        # of the row the cursor is on, since the reader's own act asked.
        seen = page.locator("#outline .landed")
        expect(seen, "a sighted reader was told nothing of a landing with no row").to_have_text(
            nobody
        )
        expect(
            seen, "the note of a landing with no row stands outside the window"
        ).to_be_in_viewport()
        under = line(osprey).evaluate("(line) => line.nextElementSibling.textContent")
        assert under == nobody, f"the note doesn't stand under the cursor's line, which has {under}"
        expect(osprey, "an address for no machine here shut what was open").to_have_class(OPEN)
        # Answered, the address says what is open again, so it never names a machine that
        # isn't, and following the same one again is a change the page hears.
        expect(page, "the address kept naming a machine that isn't open").to_have_url(
            f"{root}system/#machine=osprey"
        )
        page.keyboard.press("k")
        expect(foot, "the reader's key left the note standing").not_to_contain_text("heron")
        heard(page, "#machine=heron")
        expect(foot, "the same address followed again said nothing").to_contain_text(nobody)
        heard(page, "#machine=kestrel")
        kestrel = machine(page, "kestrel")
        expect(kestrel, "a new address on the open page didn't open its machine").to_have_class(
            OPEN
        )
        expect(foot, "a landing with nothing to say left the last note").not_to_contain_text(
            "heron"
        )
        # Shut by hand, the address goes bare, so following it again is heard.
        line(kestrel).click()
        expect(page, "the address kept naming a machine that was shut").to_have_url(
            f"{root}system/"
        )
        heard(page, "#machine=kestrel")
        expect(kestrel, "following the same address again didn't open it").to_have_class(OPEN)
        page.reload()
        reads_whole(page)
        expect(
            machine(page, "kestrel"), "a reload didn't open what the address names"
        ).to_have_class(OPEN, timeout=PACE_MS)
    finally:
        opened.close()


# What the page says of a machine it waited its patience for, and where each row of the outline
# stands in the page, by its name: its line's top, to the pixel.
OVERDUE = "No machine read here yet is called finch; the machines may not all be read."
ROWS_STAND = """() => Object.fromEntries(
  [...document.querySelectorAll("#outline [role=treeitem]")].map((row) => [
    row.dataset.id,
    Math.round(row.firstElementChild.getBoundingClientRect().top + scrollY),
  ]),
)"""


def test_an_address_for_a_machine_still_coming_lands_when_it_comes(
    system_page: Page, daemon: StandIn
) -> None:
    """A machine the part names before its record waits unsaid, and opens once its record comes."""
    # The part names wren a push before wren's own record comes, as a new machine's can be.
    named_by_the_part(daemon, "wren")
    awaits_one(system_page)
    heard(system_page, "#machine=wren")
    # An ask the page answers leaves the address saying what is open, so one still naming wren
    # is one still waited for.
    said = fragment(system_page)
    assert said == "#machine=wren", f"a machine still coming wasn't waited for: {said}"
    expect(
        system_page.locator("#asof"), "a machine still coming was said not to be here"
    ).not_to_contain_text("wren")
    daemon.tell("machine", changed=[machine_called("wren")])
    expect(
        machine(system_page, "wren"), "the machine the address waited for didn't open when it came"
    ).to_have_class(OPEN, timeout=PACE_MS)
    expect(cursor(system_page), "the cursor didn't land on it").to_have_attribute(
        "data-id", "machine:wren"
    )


def test_a_wait_ends_on_the_readers_move_or_its_patience(
    system_page: Page, daemon: StandIn
) -> None:
    """A wait for a machine ends at the reader's own move, and past its patience says so."""
    named_by_the_part(daemon, "wren")
    awaits_one(system_page)
    heard(system_page, "#machine=wren")
    system_page.keyboard.press("Shift")
    said = fragment(system_page)
    assert said == "#machine=wren", f"a modifier held alone ended the wait, leaving {said}"
    system_page.keyboard.press("j")
    expect(system_page, "the reader's move left the address waiting").to_have_url(
        re.compile(r"/system/$")
    )
    daemon.tell("machine", changed=[machine_called("wren")])
    wren = machine(system_page, "wren")
    expect(wren, "wren's record never came").to_be_visible(timeout=PACE_MS)
    expect(wren, "a wait the reader ended still opened").not_to_have_class(OPEN)
    # finch is named and never sent, so the page waits its patience, says so, and still opens
    # for finch when it comes, the reader not having moved.
    named_by_the_part(daemon, "wren", "finch")
    awaits_one(system_page)
    heard(system_page, "#machine=finch")
    stood = system_page.evaluate(ROWS_STAND)
    foot = system_page.locator("#asof")
    expect(foot, "a wait past its patience said nothing").to_contain_text(
        OVERDUE, timeout=2 * PACE_MS
    )
    # It came on a timer, with no act of the reader's, so it stands where it moves nothing: at
    # the foot, seen there as it is heard, and no row of the outline under it.
    seen = system_page.locator("#landed")
    expect(seen, "the note that came on a timer is heard and never seen").not_to_have_class(
        re.compile(r"\bsr\b")
    )
    expect(seen, "the note that came on a timer stands outside the window").to_be_in_viewport()
    expect(
        system_page.locator("#outline .landed"), "a timer wrote a paragraph into the outline"
    ).to_have_count(0)
    stands = system_page.evaluate(ROWS_STAND)
    assert stands == stood, f"the wait running out moved the rows from {stood} to {stands}"
    daemon.tell("machine", changed=[machine_called("finch")])
    expect(
        machine(system_page, "finch"), "a machine that came past the patience didn't open"
    ).to_have_class(OPEN, timeout=PACE_MS)
    expect(foot, "the late note outlived its machine").not_to_contain_text("finch")


def test_a_note_goes_once_a_reading_makes_it_untrue(system_page: Page, daemon: StandIn) -> None:
    """A note the reader scrolled past is taken away by the record that makes it untrue."""
    named_by_the_part(daemon, "finch")
    awaits_one(system_page)
    heard(system_page, "#machine=finch")
    foot = system_page.locator("#asof")
    expect(foot, "a wait past its patience said nothing").to_contain_text(
        OVERDUE, timeout=2 * PACE_MS
    )
    # A scroll ends the ask and leaves the note, so only a reading can take it away now.
    system_page.mouse.move(700, 450)
    system_page.mouse.wheel(0, 120)
    expect(system_page, "the reader's scroll left the address waiting").to_have_url(
        re.compile(r"/system/$")
    )
    expect(foot, "a scroll took the note away").to_contain_text(OVERDUE)
    daemon.tell("machine", changed=[machine_called("finch")])
    finch = machine(system_page, "finch")
    expect(finch, "finch's record never came").to_be_visible(timeout=PACE_MS)
    expect(finch, "an ask the reader ended still opened").not_to_have_class(OPEN)
    expect(
        foot, "the page still says no machine is called finch, beside finch's row"
    ).not_to_contain_text("finch")
    # One that names no machine here goes when a machine by that name is read.
    heard(system_page, "#machine=heron")
    nobody = "No machine here is called heron."
    drawn = system_page.locator("#outline .landed")
    expect(drawn, "an address for no machine here didn't say so").to_have_text(nobody)
    system_page.mouse.wheel(0, 120)
    daemon.tell("machine", changed=[machine_called("heron")])
    named_by_the_part(daemon, "finch", "heron")
    expect(machine(system_page, "heron"), "heron's record never came").to_be_visible(
        timeout=PACE_MS
    )
    expect(
        drawn, "the page still says no machine is called heron, beside heron's row"
    ).to_have_count(0)
    expect(foot, "and it is still heard at the foot").not_to_contain_text("heron")


def test_a_true_note_stays_while_the_records_only_stop_coming(
    system_page: Page, daemon: StandIn
) -> None:
    """A note still true stands through a machine named before its record and a daemon gone."""
    heard(system_page, "#machine=heron")
    nobody = "No machine here is called heron."
    drawn = system_page.locator("#outline .landed")
    foot = system_page.locator("#asof")
    expect(drawn, "an address for no machine here didn't say so").to_have_text(nobody)
    # The part names finch a push before finch's record, the ordinary case: nothing read
    # says a machine here is called heron.
    named_by_the_part(daemon, "finch")
    awaits_one(system_page)
    expect(
        drawn, "a machine named before its record took away a note it says nothing of"
    ).to_have_text(nobody)
    stood = system_page.evaluate(ROWS_STAND)
    daemon.leave()
    says_it_stands(system_page, "broken")
    expect(drawn, "the daemon stopping took a true note out of the outline").to_have_text(nobody)
    expect(foot, "and it is no longer heard at the foot").to_contain_text(nobody)
    stands = system_page.evaluate(ROWS_STAND)
    assert stands == stood, f"the daemon stopping moved the rows from {stood} to {stands}"


# Sets the clock on the wall back by `back` milliseconds from now on, as a clock corrected
# after a resume is, while the page's timers run on.
CLOCK_SET_BACK = """(back) => {
  const now = Date.now;
  Date.now = () => now() - back;
}"""


def test_a_wait_ends_at_its_patience_though_the_clock_on_the_wall_is_set_back(
    system_page: Page, daemon: StandIn
) -> None:
    """The wait for a machine is over when its timer says so, whatever the wall clock says."""
    named_by_the_part(daemon, "finch")
    awaits_one(system_page)
    heard(system_page, "#machine=finch")
    system_page.evaluate(CLOCK_SET_BACK, 3000)
    expect(
        system_page.locator("#asof"),
        "a clock set back under the wait left the address naming a machine in silence",
    ).to_contain_text(OVERDUE, timeout=2 * PACE_MS)


def test_a_move_before_the_page_draws_keeps_the_ask_and_the_address(
    browser: Browser, system_daemon: tuple[Served, StandIn]
) -> None:
    """A reader's move before the first drawing takes nothing from them, so the ask stands."""
    (root, _), daemon = system_daemon
    # Every watch is held back, as a daemon slow to read is, so the page has drawn nothing
    # when the reader's key shows it.
    kinds = ["summary", "part", "machine", "builder"]
    for kind in kinds:
        daemon.withhold(kind)
    opened = Opened(
        browser, f"{root}system/#machine=osprey", SIZES[-1], "dark", before=readied(CAP_HELD)
    )

    def reading(page: Page) -> None:
        # There is nothing under them for a late record to take, and the address is all that
        # says which machine they came for.
        page.keyboard.press("j")
        page.mouse.wheel(0, 120)
        expect(page.locator("html"), "the key never showed the page").not_to_have_class(WAITS)
        assert page.locator(DRAWN).count() == 0, "the page drew before its watches answered"
        said = fragment(page)
        assert said == "#machine=osprey", (
            f"a key before the page drew wiped the machine asked for from the address: {said!r}"
        )
        # The ask is kept as the address is: once the records come, the page opens for it.
        for kind in kinds:
            daemon.answer(kind)
        osprey = machine(page, "osprey")
        expect(
            osprey, "a key before the page drew ended the ask, so the machine never opened"
        ).to_have_class(OPEN, timeout=PACE_MS)
        expect(cursor(page), "the cursor didn't land on the machine asked for").to_have_attribute(
            "data-id", "machine:osprey"
        )
        said = fragment(page)
        assert said == "#machine=osprey", f"the first drawing wiped the address: {said!r}"

    opened.first(reading)
    opened.close()


# Where the words of a note are seen: each thing whose own words they are and that takes room
# on the page, with how far it stands above or below the window, nothing for one inside it.
# The copy a screen reader hears takes no room, so it is none of them.
NOTE_SEEN = """(note) => {
  const seen = [];
  for (const each of document.querySelectorAll("body *")) {
    const own = [...each.childNodes]
      .filter((node) => node.nodeType === Node.TEXT_NODE)
      .map((node) => node.textContent)
      .join("");
    const box = each.getBoundingClientRect();
    if (own.includes(note) && box.width * box.height > 16) {
      seen.push({
        where: each.id || each.className,
        above: Math.max(0, -box.top),
        below: Math.max(0, box.bottom - innerHeight),
      });
    }
  }
  return seen;
}"""


def test_a_landings_note_stands_inside_the_window_beside_the_cursor(
    browser: Browser, fleet_served: tuple[Served, StandIn]
) -> None:
    """On a phone, a landing that has something to say says it in the window, and only once."""
    (root, _), _ = fleet_served
    quiet = f"{CLOUD}900000"
    note = (
        f"{quiet} is out of reach and holds no cells, so it is only counted here; the map has it."
    )
    opened = Opened(browser, f"{root}system/#machine={quiet}", SIZES[0], "dark")
    page = opened.page
    try:
        opened.first(reads_whole)
        expect(cursor(page), "one only counted didn't land on its row").to_have_attribute(
            "data-id", AWAY
        )
        expect(page.locator("#asof"), "the note wasn't said where it is heard").to_contain_text(
            note
        )
        settled(page)
        seen = page.evaluate(NOTE_SEEN, note)
        assert len(seen) == 1, f"the note is seen in {len(seen)} places, not one: {seen}"
        outside = max(seen[0]["above"], seen[0]["below"])
        assert outside < 1, f"the note stands outside the window as it is said: {seen[0]}"
        under = line(row(page, AWAY)).evaluate("(line) => line.nextElementSibling.textContent")
        assert under == note, f"the note doesn't stand under the line landed on, which has {under}"
        found = opened.probed("rest.js")
        assert found == [], f"rest.js with a landing's note standing found {found}"
        # In a window too short to hold the row landed on, the line is brought in at its foot,
        # and the note under it comes with it. The address went bare with the landing, so the
        # same one followed again is heard.
        page.keyboard.press("g")
        expect(page.locator("#outline .landed"), "a key left the note standing").to_have_count(0)
        page.set_viewport_size({"width": SIZES[0][0], "height": 320})
        page.evaluate("() => scrollTo({ top: 0, behavior: 'instant' })")
        heard(page, f"#machine={quiet}")
        expect(page.locator("#outline .landed"), "the same address said nothing").to_have_text(note)
        settled(page)
        seen = page.evaluate(NOTE_SEEN, note)
        # Brought in to the window's own foot, which a browser rounds to a pixel.
        assert [each["below"] < 1 for each in seen] == [True], (
            f"in a short window the note stands under its fold as it is said: {seen}"
        )
    finally:
        opened.close()


def test_a_scroll_leaves_a_landings_note_and_a_key_or_a_press_puts_it_away(
    system_page: Page, daemon: StandIn
) -> None:
    """A wheel or a paging key leaves the note where it stands; a key or a press answers it."""
    stopped: Record = {
        **machine_called("wren"),
        "says": "is stopped",
        "ties": ties_of("wren", reached=False, stopped=True),
    }
    daemon.tell("machine", changed=[stopped])
    named_by_the_part(daemon, "wren")
    expect(row(system_page, STOPPED), "the line never came").to_be_visible(timeout=PACE_MS)
    note = "wren is stopped on purpose, so it is only named here; the map has it."
    foot = system_page.locator("#asof")
    drawn = system_page.locator("#outline .landed")
    heard(system_page, "#machine=wren")
    expect(foot, "its address didn't say why").to_contain_text(note)
    system_page.mouse.move(700, 450)
    system_page.mouse.wheel(0, 120)
    system_page.keyboard.press("PageDown")
    system_page.keyboard.press("PageUp")
    # Each of those is the reader's own input, heard by the page before this reads it.
    system_page.evaluate("() => new Promise((done) => requestAnimationFrame(() => done()))")
    expect(foot, "a scroll to reach the note took it away").to_contain_text(note)
    expect(drawn, "a scroll took the note out of the outline").to_have_text(note)
    system_page.keyboard.press("j")
    expect(foot, "a key left the note for a landing it answered").not_to_contain_text("wren is")
    expect(drawn, "a key left the note standing in the outline").to_have_count(0)
    heard(system_page, "#machine=kestrel")
    heard(system_page, "#machine=wren")
    expect(drawn, "the address followed again didn't say its note again").to_have_text(note)
    # A press on the note's own words, as to select the name in it, is no press on a row.
    drawn.click()
    system_page.locator(".purpose").click()
    expect(drawn, "a press that is on no row took the note away").to_have_text(note)
    pressed_open(machine(system_page, "osprey"), "osprey")
    expect(drawn, "a press left the note standing in the outline").to_have_count(0)
    expect(foot, "a press left the note at the foot").not_to_contain_text("wren is")


# Keeps, for each press, what the page did in answer before the press was over: each drawing
# of the outline and each travel it started, in order. The page writes its outline through a
# template, so markup read into one is a drawing. A drawing after a travel takes out or puts
# back what was travelling, so the row stands whole or gone at once.
PRESSES_KEPT = """() => {
  const did = [];
  globalThis.pressed = [];
  const animate = Element.prototype.animate;
  Element.prototype.animate = function (...given) {
    did.push("travel");
    return animate.apply(this, given);
  };
  const inner = Object.getOwnPropertyDescriptor(Element.prototype, "innerHTML");
  Object.defineProperty(Element.prototype, "innerHTML", {
    ...inner,
    set(markup) {
      if (this.id === "outline" || this instanceof HTMLTemplateElement) {
        did.push("drawn");
      }
      inner.set.call(this, markup);
    },
  });
  // The window hears a press last, after the page's own listeners have answered it; what the
  // page did before the press began is no part of its answer.
  addEventListener("pointerdown", () => did.splice(0), true);
  addEventListener("click", () => globalThis.pressed.push(did.splice(0).join(" ")));
}"""
# A press's answer that ends on a travel still going: none, or one drawing, and then travels.
TRAVELS_ON = re.compile(r"^(drawn )?travel( travel)*$")


def test_a_press_with_a_note_standing_still_grows_and_folds_its_row(
    browser: Browser, fleet_served: tuple[Served, StandIn]
) -> None:
    """A press on a row with a note standing draws the outline once, so the row still travels."""
    (root, _), _ = fleet_served
    quiet = f"{CLOUD}900000"
    opened = Opened(browser, f"{root}system/#machine={quiet}", SIZES[-1], "dark")
    page = opened.page
    try:
        opened.first(reads_whole)
        away = row(page, AWAY)
        note = page.locator("#outline .landed")
        expect(note, "one only counted didn't say so under its row").to_have_count(1)
        settled(page)
        page.evaluate(PRESSES_KEPT)
        # Shutting the row the note stands under: it folds away, and the note goes with it.
        line(away).click()
        did = page.evaluate("() => globalThis.pressed.at(-1)")
        assert TRAVELS_ON.match(did), (
            f"a row shut with a note standing was drawn again under its own fold: {did!r}"
        )
        expect(away, "a press with a note standing didn't shut its row").not_to_have_class(OPEN)
        expect(note, "a press on a row left the note standing").to_have_count(0)
        settled(page)
        heard(page, f"#machine={quiet}")
        expect(note, "the address followed again didn't say its note again").to_have_count(1)
        settled(page)
        pressed_open(row(page, WORK), "the cloud at work")
        did = page.evaluate("() => globalThis.pressed.at(-1)")
        assert TRAVELS_ON.match(did), (
            f"a row opened with a note standing was drawn again under its own growing: {did!r}"
        )
        expect(note, "a press on another row left the note standing").to_have_count(0)
    finally:
        opened.close()


def test_focus_on_a_way_out_stays_through_a_drawing_and_keeps_the_keys_its_own(
    system_page: Page, daemon: StandIn
) -> None:
    """Focus on a way out stays where a record draws over it, and Return there follows it.

    A link in focus keeps the keys, as every control does, so the outline's own do nothing
    until focus is the outline's again.
    """
    kestrel = pressed_open(machine(system_page, "kestrel"), "kestrel")
    way = held_by(kestrel).locator(".ways a[data-way=m]")
    way.focus()
    expect(way, "the way to the map didn't take focus").to_be_focused()
    daemon.tell("machine", changed=[{"key": "machine:kestrel", "side": [], "health": "good"}])
    titled(system_page, "Your Machines: 3 worth a look")
    expect(way, "a record that redrew the outline dropped focus off the way out").to_be_focused()
    system_page.evaluate(WAYS_KEPT)
    system_page.keyboard.press("Enter")
    taken = system_page.evaluate("() => globalThis.taken")
    wanted = [["m", KESTREL_WAYS["m"]]]
    assert taken == wanted, f"Return on the way to the map took {taken}, not {wanted}"
    settled(system_page)
    expect(kestrel, "Return on a way out shut the row it leaves").to_have_class(OPEN)
    for key in ("j", "-", "l"):
        system_page.keyboard.press(key)
    settled(system_page)
    expect(kestrel, "a key of the outline's answered with focus on a way out").to_have_class(OPEN)
    expect(cursor(system_page), "j moved the cursor with focus on a way out").to_have_attribute(
        "data-id", "machine:kestrel"
    )
    taken = system_page.evaluate("() => globalThis.taken")
    assert taken == wanted, f"l with focus on another way out took a way too: {taken}"


# Keeps where the pointer last moved to, as the page was told it.
POINTER_KEPT = """() => {
  const kept = (event) => {
    globalThis.pointedAt = [event.clientX, event.clientY];
  };
  document.addEventListener("pointermove", kept, true);
}"""
# Tells the row's line that the pointer moved over it, `by` pixels from where it last was, as
# the browser does of a page scrolling under a still pointer: a move a real pointer can't make.
POINTED_AGAIN = """(row, by) => {
  const [x, y] = globalThis.pointedAt;
  const moved = new PointerEvent("pointermove", { bubbles: true, clientX: x + by, clientY: y });
  row.firstElementChild.dispatchEvent(moved);
}"""


def test_the_pointer_gives_the_cursor_to_the_row_it_moves_onto_and_a_still_one_moves_none(
    system_page: Page,
) -> None:
    """A pointer moving onto a row puts the cursor there, opening nothing; a still one doesn't."""
    system_page.locator("#outline").focus()
    system_page.evaluate(POINTER_KEPT)
    osprey = machine(system_page, "osprey")
    line(osprey).hover()
    expect(cursor(system_page), "the pointer didn't give the cursor to its row").to_have_attribute(
        "data-id", "machine:osprey"
    )
    expect(osprey, "a pointer moving onto a row opened it").not_to_have_class(OPEN)
    # The page scrolling under a still pointer tells of a move to where the pointer already is.
    system_page.keyboard.press("k")
    expect(cursor(system_page), "k didn't step off the row pointed at").to_have_attribute(
        "data-id", "machine:kestrel"
    )
    osprey.evaluate(POINTED_AGAIN, 0)
    expect(
        cursor(system_page), "a move to where the pointer already was took the cursor back"
    ).to_have_attribute("data-id", "machine:kestrel")
    osprey.evaluate(POINTED_AGAIN, 3)
    expect(cursor(system_page), "a move that is one didn't give the cursor").to_have_attribute(
        "data-id", "machine:osprey"
    )


def test_a_machine_that_turns_is_counted_and_drawn_in_its_tone(
    system_page: Page, daemon: StandIn
) -> None:
    """A machine turning bad is counted in the tab, its row saying so in the alert's hue."""
    titled(system_page, "Your Machines: 4 worth a look")
    look = {"side": "nearly full disk, 54 GB free", "matters": "Builds fail.", "health": "bad"}
    daemon.tell(
        "machine",
        changed=[
            {"key": "machine:osprey", "health": "bad", "side": [look["side"]], "looks": [look]}
        ],
    )
    asks = line(machine(system_page, "osprey")).locator(".asks")
    expect(asks, "osprey's row didn't say its trouble").to_have_text(
        "nearly full disk, 54 GB free", timeout=PACE_MS
    )
    expect(asks, "what is in trouble wasn't told from what is worth a look").to_have_class(
        re.compile(r"\btrouble\b")
    )
    daemon.tell("machine", changed=[{"key": "machine:kestrel", "side": [], "health": "good"}])
    titled(system_page, "Your Machines: 3 worth a look")


def test_a_machine_at_hand_out_of_reach_says_so_and_when_it_was_heard(
    system_page: Page, daemon: StandIn
) -> None:
    """One at hand the node can't reach keeps its row, said out of reach with when it was heard.

    What else it carries, a battery that ran low before it went quiet, is said on its row and
    inside it, since the tab counts it.
    """
    battery = {
        "side": "on battery at 9%",
        "matters": "It stops when its battery runs out.",
        "health": "watch",
    }
    gone: Record = {
        **machine_called("wren"),
        "health": "bad",
        "says": "is out of reach, is on battery at 9%",
        "side": ["out of reach", battery["side"]],
        "looks": [{"side": "out of reach", "matters": "", "health": "bad"}, battery],
        "ties": ties_of(
            "wren",
            reached=False,
            heard_at="2026-11-16T11:00:00Z",
            cells={"busy": 1, "idle": 0, "ended": 0},
        ),
    }
    daemon.tell("machine", changed=[gone])
    named_by_the_part(daemon, "wren")
    wren = machine(system_page, "wren")
    expect(line(wren).locator(".says"), "wren wasn't said out of reach").to_contain_text(
        "out of reach · last heard 16 Nov", timeout=PACE_MS
    )
    expect(
        line(wren).locator(".asks"), "its cells, or what else it carries, went unsaid"
    ).to_have_text("1 cell still on it · on battery at 9%")
    titled(system_page, "Your Machines: 5 worth a look")
    expect(row(system_page, AWAY), "a machine at hand was counted into the cloud").to_have_count(0)
    pressed_open(wren, "wren")
    drawn = held_by(wren).locator(".meter")
    expect(drawn, "a machine out of reach drew readings it doesn't have").to_have_count(0)
    expect(
        held_by(wren).locator(".worth"), "opened, it didn't say why its battery matters"
    ).to_have_text("on battery at 9% It stops when its battery runs out.")


def test_a_machine_stopped_on_purpose_is_named_in_one_quiet_line(
    system_page: Page, daemon: StandIn
) -> None:
    """One stopped on purpose is named in its own line, never a row or out of reach."""
    stopped: Record = {
        **machine_called("wren"),
        "says": "is stopped",
        "ties": ties_of("wren", reached=False, stopped=True),
    }
    daemon.tell("machine", changed=[stopped])
    named_by_the_part(daemon, "wren")
    said = line(row(system_page, STOPPED))
    expect(said, "the line didn't name the machine stopped").to_have_text(
        "One machine stopped: wren.", timeout=PACE_MS
    )
    expect(machine(system_page, "wren"), "a stopped machine drew a row").to_have_count(0)
    heard(system_page, "#machine=wren")
    expect(cursor(system_page), "its address didn't land on the line").to_have_attribute(
        "data-id", STOPPED
    )
    expect(system_page.locator("#asof"), "its address didn't say why").to_contain_text(
        "wren is stopped on purpose, so it is only named here; the map has it."
    )
    pressed_open(row(system_page, STOPPED), "the line naming those stopped")
    way = held_by(row(system_page, STOPPED)).locator(".ways a[data-way=m]")
    expect(way, "the line didn't lead to the map").to_have_attribute("href", "../mycelium/")


def test_a_reading_leaves_the_rows_and_the_one_open_where_the_reader_has_them(
    system_page: Page, daemon: StandIn
) -> None:
    """A reading that tells the machines in another order, or folds one away, moves none.

    Ten are at hand: kestrel, osprey, seven terns and gull, which is out of reach, so the
    eight drawn whole end on tern5 and the fold holds gull and tern6.
    """
    terns = [f"tern{each}" for each in range(7)]
    lost = ties_of("gull", reached=False, heard_at="2026-11-16T11:00:00Z")
    gull: Record = machine_called("gull") | {"health": "bad", "side": ["out of reach"]}
    daemon.tell("machine", changed=[*map(machine_called, terns), gull | {"ties": lost}])
    named_by_the_part(daemon, "gull", *terns)
    whole = ["kestrel", "osprey", *terns[:6]]
    rows = system_page.locator("#outline > [role=treeitem]")
    order = [*(f"machine:{name}" for name in whole), "more", ACROSS]
    expect(row(system_page, "more"), "the fold never came").to_be_visible(timeout=PACE_MS)
    named = [each.get_attribute("data-id") for each in rows.all()]
    assert named == order, f"ten at hand weren't this machine, the rest by name and a fold: {named}"
    tern5 = pressed_open(machine(system_page, "tern5"), "the eighth row")
    settled(system_page)
    # As the daemon tells them once tern4 turns: the worst first, then by name.
    turned: Record = {"key": "machine:tern4", "health": "watch", "side": ["on battery at 9%"]}
    daemon.tell("machine", changed=[turned])
    rest = [name for name in ["kestrel", "osprey", *terns] if name != "tern4"]
    # The order comes in the part's own push, on another watch than tern4's record, so it
    # names one machine more, never sent: the words for it say that push has been drawn.
    told = [*(f"machine:{name}" for name in ["tern4", "gull", *rest]), "machine:wren"]
    daemon.tell("part", changed=[{"key": "part:machines", "things": [*told, "builder:heron"]}])
    titled(system_page, "Your Machines: 5 worth a look")
    awaits_one(system_page)
    named = [each.get_attribute("data-id") for each in rows.all()]
    assert named == order, f"a machine whose health turned moved the rows under it: {named}"
    # gull comes back in reach, and by name it stands ahead of every tern, so tern5 would fold.
    daemon.tell("machine", changed=[machine_called("gull")])
    expect(
        system_page.locator('#outline > [role=treeitem][data-id="machine:gull"]'),
        "gull never came back to a row of its own",
    ).to_be_visible(timeout=PACE_MS)
    expect(tern5, "the row the reader has open was folded away under them").to_have_class(OPEN)
    expect(
        system_page.locator('#outline > [role=treeitem][data-id="machine:tern5"]'),
        "the row the reader has open left the first level",
    ).to_have_count(1)
    expect(cursor(system_page), "the cursor was sent off the row it was on").to_have_attribute(
        "data-id", "machine:tern5"
    )
    said = fragment(system_page)
    assert said == "#machine=tern5", f"the address stopped naming the machine open: {said!r}"
    # The reader leaves the row. Nothing is read, so nothing is listed anew: the daemon
    # stopping draws the page again, as the minute does, and the ninth row stays whole.
    line(tern5).click()
    expect(tern5, "a second press didn't shut the row").not_to_have_class(OPEN)
    system_page.keyboard.press("g")
    expect(cursor(system_page), "g didn't leave the row").to_have_attribute(
        "data-id", "machine:kestrel"
    )
    settled(system_page)
    stood = system_page.evaluate(ROWS_STAND)
    daemon.leave()
    says_it_stands(system_page, "broken")
    stands = system_page.evaluate(ROWS_STAND)
    assert stands == stood, (
        f"a drawing with nothing read folded the row the reader left, moving the rows "
        f"from {stood} to {stands}"
    )


def tells_again(daemon: StandIn, name: str, **ties: object) -> None:
    """Tell the machine `name` again with `ties` over its own, as a reading that moved it does."""
    kept = daemon.records["machine"][f"machine:{name}"]["ties"]
    assert isinstance(kept, dict), f"{name} has no ties to tell again: {kept!r}"
    daemon.tell("machine", changed=[{"key": f"machine:{name}", "ties": {**kept, **ties}}])


def test_a_cloud_machine_the_reader_holds_stays_in_its_part_through_a_reading(
    browser: Browser, fleet_served: tuple[Served, StandIn]
) -> None:
    """A machine under the cursor stays in its part while it takes a cell or goes out of reach."""
    (root, _), daemon = fleet_served
    opened = Opened(browser, f"{root}system/", SIZES[-1], "dark")
    page = opened.page
    name = f"{CLOUD}700003"
    cells = {"busy": 1, "idle": 0, "ended": 0}
    try:
        opened.first(reads_whole)
        idle = pressed_open(row(page, IDLE), "the idle")
        settled(page)
        mine = machine(page, name)
        kept = held_by(idle).locator(f'[data-id="machine:{name}"]')
        line(mine).hover()
        expect(cursor(page), "the pointer didn't give the cursor to the machine").to_have_attribute(
            "data-id", f"machine:{name}"
        )
        stood = page.evaluate(ROWS_STAND)
        # The machine under the cursor takes its first cell, which makes it one at work.
        tells_again(daemon, name, cells=cells)
        expect(
            line(mine).locator(".num"), "the machine's own row didn't say the cell it took"
        ).to_have_text("1 cell", timeout=PACE_MS)
        expect(kept, "the machine the cursor is on left the part it is read in").to_have_count(1)
        expect(cursor(page), "the cursor was sent off its machine").to_have_attribute(
            "data-id", f"machine:{name}"
        )
        stands = page.evaluate(ROWS_STAND)
        assert stands == stood, f"a machine taking a cell moved the rows from {stood} to {stands}"
        expect(
            line(idle).locator(".says"),
            "a machine holding a cell was counted ready, holding nothing",
        ).to_contain_text("31 ready, holding nothing")
        # Out of reach, it still stays, said so on its own row, its cell left on it.
        tells_again(daemon, name, cells=cells, reached=False, heard_at=days_ago(0))
        expect(
            line(mine).locator(".says"), "the machine kept in its part wasn't said out of reach"
        ).to_contain_text("last heard", timeout=PACE_MS)
        expect(
            line(idle).locator(".asks"), "the cell left on it went unsaid on the part's row"
        ).to_have_text("one out of reach still holds cells")
        expect(kept, "the machine left its part when it went out of reach").to_have_count(1)
        expect(cursor(page), "the cursor was sent off its machine").to_have_attribute(
            "data-id", f"machine:{name}"
        )
        # The reader leaves it, and the next reading lists it where it falls.
        tells_again(daemon, name, cells=cells, reached=True, heard_at=None)
        expect(line(mine).locator(".tri"), "the machine never came back").to_have_count(
            1, timeout=PACE_MS
        )
        page.keyboard.press("g")
        tells_again(daemon, f"{CLOUD}700004", cells=cells)
        expect(
            line(row(page, WORK)).locator(".says"), "the machines left weren't listed anew"
        ).to_contain_text("17 machines", timeout=PACE_MS)
        expect(mine, "a machine the reader left stayed among the idle").to_have_count(0)
    finally:
        opened.close()


def test_a_parts_rows_stand_by_name_through_another_machines_cells_or_trouble(
    browser: Browser, fleet_served: tuple[Served, StandIn]
) -> None:
    """At work, a machine's cells and another's trouble move no row: they stand by name."""
    (root, _), daemon = fleet_served
    opened = Opened(browser, f"{root}system/", SIZES[-1], "dark")
    page = opened.page
    try:
        opened.first(reads_whole)
        work = pressed_open(row(page, WORK), "the cloud at work")
        settled(page)
        names = sorted(digits for digits, *_ in AT_WORK)
        tails = held_by(work).locator(".tail")
        expect(tails, "the machines at work weren't rows by name").to_have_text(names)
        look = {"side": "nearly full disk, 9 GB free", "matters": "Builds fail.", "health": "bad"}
        last = f"machine:{CLOUD}{names[-1]}"
        turned: Record = {"key": last, "health": "bad", "side": [look["side"]], "looks": [look]}
        daemon.tell("machine", changed=[turned])
        tells_again(daemon, f"{CLOUD}{names[-2]}", cells={"busy": 19, "idle": 0, "ended": 0})
        titled(page, "Your Machines: 11 worth a look")
        expect(
            line(machine(page, f"{CLOUD}{names[-2]}")).locator(".num"),
            "the machine's own row didn't say the cells it took",
        ).to_have_text("19 cells", timeout=PACE_MS)
        expect(
            tails, "a machine's trouble, or another's cells, moved the rows around it"
        ).to_have_text(names)
    finally:
        opened.close()


# Keeps the row `name` as it is drawn, with what it holds open, and selects the words
# `selector` finds in it, as a reader dragging over a name to copy it does; and says whether
# that row and what it holds open are still the ones drawn, and what is still selected.
ROW_KEPT = """([name, selector]) => {
  const row = document.querySelector(`#outline [role=treeitem][data-id="${name}"]`);
  globalThis.keptRow = row;
  globalThis.keptBlock = row.querySelector(":scope > [role=group]");
  getSelection().selectAllChildren(row.querySelector(selector));
}"""
ROW_STANDS = """(name) => {
  const row = document.querySelector(`#outline [role=treeitem][data-id="${name}"]`);
  const block = row?.querySelector(":scope > [role=group]") ?? null;
  return {
    same: row === globalThis.keptRow && block === globalThis.keptBlock,
    selected: getSelection().toString(),
  };
}"""
# Keeps each row and each way out a drawing takes out of the outline from now on, by its
# name or its key, and answers them when asked, the list begun again: those `moved`, taken
# out and put back, apart from those `gone`, drawn no more.
NAMED_TAKEN = """() => {
  const taken = [];
  const watching = new MutationObserver((records) => taken.push(...records));
  watching.observe(document.querySelector("#outline"), { childList: true, subtree: true });
  const name = (node) => node.dataset?.id ?? node.dataset?.way;
  globalThis.namedTaken = () => {
    const named = [...taken.splice(0), ...watching.takeRecords()]
      .flatMap((record) => [...record.removedNodes])
      .filter((node) => name(node) !== undefined);
    const still = (drawn) => named.filter((node) => node.isConnected === drawn).map(name);
    return { moved: still(true), gone: still(false) };
  };
}"""


def test_a_reading_sets_what_changed_in_place_and_takes_no_selection_or_press(
    browser: Browser, fleet_served: tuple[Served, StandIn]
) -> None:
    """A reading that moves a figure of an open row sets it there, the row left standing."""
    (root, _), daemon = fleet_served
    opened = Opened(browser, f"{root}system/", SIZES[-1], "dark")
    page = opened.page
    name = f"machine:{NEARLY_FULL}"

    def busy(cores: int) -> None:
        """Tell it again with `cores` of its 96 busy, as each reading of a machine moves."""
        ties = daemon.records["machine"][name]["ties"]
        assert isinstance(ties, dict), f"the machine has no ties to tell again: {ties!r}"
        tells_again(daemon, NEARLY_FULL, figures={**ties["figures"], "cpu_busy": cores / 96})

    try:
        opened.first(reads_whole)
        pressed_open(row(page, WORK), "the cloud at work")
        settled(page)
        full = pressed_open(machine(page, NEARLY_FULL), "the machine with a disk nearly full")
        settled(page)
        free = held_by(full).locator(":scope > p.kid").first.locator(".num")
        expect(free, "the machine didn't say the cores it has free").to_have_text("89 free")
        page.evaluate(ROW_KEPT, [name, ".code"])
        busy(40)
        expect(free, "the reading never came").to_have_text("56 free", timeout=PACE_MS)
        stands = page.evaluate(ROW_STANDS, name)
        assert stands == {"same": True, "selected": NEARLY_FULL}, (
            f"a reading of an open machine drew its row anew, or took the selection in it: {stands}"
        )
        # A press begun on a row's line, a reading under it, then let go: the row still shuts.
        box = line(full).bounding_box()
        assert box is not None, "the open machine's line takes no room"
        page.mouse.move(box["x"] + box["width"] / 2, box["y"] + box["height"] / 2)
        page.mouse.down()
        busy(7)
        expect(free, "the reading under the press never came").to_have_text("89 free")
        page.mouse.up()
        expect(full, "a reading under a press took the press with it").not_to_have_class(OPEN)
    finally:
        opened.close()


def test_a_row_going_moves_no_row_that_stays_nor_a_selection_or_focus_in_one(
    browser: Browser, fleet_served: tuple[Served, StandIn]
) -> None:
    """A machine leaving an open part takes its own row out and no other, so those after it stand.

    A name selected in a later machine, and focus on that machine's line, as a press with a key
    held leaves it, are both where the reader had them.
    """
    (root, _), daemon = fleet_served
    opened = Opened(browser, f"{root}system/", SIZES[-1], "dark")
    page = opened.page
    names = sorted(digits for digits, *_ in AT_WORK)
    middle, last = names[len(names) // 2], names[-1]
    try:
        opened.first(reads_whole)
        work = pressed_open(row(page, WORK), "the cloud at work")
        settled(page)
        page.evaluate(ROW_KEPT, [f"machine:{CLOUD}{last}", ".tail"])
        line(machine(page, f"{CLOUD}{last}")).evaluate(
            "(line) => { globalThis.keptLine = line; line.focus(); }"
        )
        page.evaluate(NAMED_TAKEN)
        # A machine earlier by name lets its last cell go, which makes it one of the idle.
        tells_again(daemon, f"{CLOUD}{middle}", cells={"busy": 0, "idle": 0, "ended": 0})
        stayed = [each for each in names if each != middle]
        expect(
            held_by(work).locator(".tail"), "the machine holding no cell stayed among those at work"
        ).to_have_text(stayed, timeout=PACE_MS)
        stands = page.evaluate(ROW_STANDS, f"machine:{CLOUD}{last}")
        stands["focused"] = page.evaluate("() => document.activeElement === globalThis.keptLine")
        assert stands == {"same": True, "selected": last, "focused": True}, (
            f"a machine leaving its part took the selection or the focus in one after it: {stands}"
        )
        taken = page.evaluate("() => globalThis.namedTaken()")
        assert taken == {"moved": [], "gone": [f"machine:{CLOUD}{middle}"]}, (
            f"a machine leaving its part took out more rows than its own: {taken}"
        )
    finally:
        opened.close()


def test_a_note_going_leaves_the_block_open_under_it_and_a_selection_in_it(
    system_page: Page, daemon: StandIn
) -> None:
    """A note a reading takes from under an open row's line leaves what the row holds as it was."""
    pressed_open(machine(system_page, "osprey"), "osprey")
    settled(system_page)
    heard(system_page, "#machine=heron")
    note = system_page.locator('#outline [data-id="machine:osprey"] > .landed')
    expect(note, "the note didn't stand under the open row's line").to_have_text(
        "No machine here is called heron."
    )
    system_page.evaluate(ROW_KEPT, ["machine:osprey", ":scope > [role=group] .what"])
    system_page.evaluate(NAMED_TAKEN)
    # A machine by that name is read, which makes the note untrue, and its row comes above.
    daemon.tell("machine", changed=[machine_called("heron")])
    named_by_the_part(daemon, "heron")
    expect(machine(system_page, "heron"), "heron's record never came").to_be_visible(
        timeout=PACE_MS
    )
    expect(note, "the note outlived the reading that made it untrue").to_have_count(0)
    stands = system_page.evaluate(ROW_STANDS, "machine:osprey")
    assert stands == {"same": True, "selected": "Processor"}, (
        f"a note going wrote the open block under it anew, or took the selection in it: {stands}"
    )
    taken = system_page.evaluate("() => globalThis.namedTaken()")
    assert taken == {"moved": [], "gone": []}, f"a note going and a row coming took rows: {taken}"


# The way out that has focus, by the key it wears, and whether it is the link kept; no key
# where focus is on no way out.
WAY_FOCUSED = """() => [
  document.activeElement === globalThis.keptWay,
  document.activeElement?.dataset.way ?? null,
]"""


def test_a_way_out_going_leaves_each_other_way_the_link_it_was(
    system_page: Page, daemon: StandIn
) -> None:
    """A way out taken away makes no other link into it: focus stays on its link, or on none."""
    kestrel = pressed_open(machine(system_page, "kestrel"), "kestrel")
    ways = held_by(kestrel).locator(".ways a[data-way]")
    expect(ways, "kestrel's ways out weren't all five").to_have_count(len(KESTREL_WAYS))
    held_by(kestrel).locator(".ways a[data-way=c]").evaluate(
        "(way) => { globalThis.keptWay = way; way.focus(); }"
    )
    system_page.evaluate(NAMED_TAKEN)
    # The network names no device of kestrel's now, so the way before the one in focus goes.
    tells_again(daemon, "kestrel", network=[])
    expect(ways, "the way to the network outlived its device").to_have_count(
        len(KESTREL_WAYS) - 1, timeout=PACE_MS
    )
    focused = system_page.evaluate(WAY_FOCUSED)
    assert focused == [True, "c"], (
        f"a way out going before the one in focus made another link of it: {focused}"
    )
    taken = system_page.evaluate("() => globalThis.namedTaken()")
    assert taken == {"moved": [], "gone": ["n"]}, (
        f"a way out going took out more than itself, the words between them kept: {taken}"
    )
    # Then the way in focus goes itself, its code read no more: the next is not made into it.
    tells_again(daemon, "kestrel", code=None)
    expect(ways, "the way to the code outlived its reading").to_have_count(
        len(KESTREL_WAYS) - 2, timeout=PACE_MS
    )
    focused = system_page.evaluate(WAY_FOCUSED)
    assert focused == [False, None], (
        f"focus on a way out that went is on another way now, which Return follows: {focused}"
    )


# Keeps the markup of each drawing from now on: the page writes its outline through a
# template, so the last markup read into one is the outline as it was last drawn.
DRAWINGS_KEPT = """() => {
  const inner = Object.getOwnPropertyDescriptor(Element.prototype, "innerHTML");
  Object.defineProperty(Element.prototype, "innerHTML", {
    ...inner,
    set(markup) {
      if (this instanceof HTMLTemplateElement) {
        globalThis.lastDrawn = markup;
      }
      inner.set.call(this, markup);
    },
  });
}"""
# Where the outline as it stands, set in place through every drawing, reads other than its
# last drawing does written fresh: each node's kind, its attributes in any order and what it
# holds, without what the kit sets on a row and the markup never writes. Nothing where they
# read alike.
SET_AS_DRAWN = """() => {
  const read = (node) => {
    if (!(node instanceof Element)) {
      return node.nodeValue;
    }
    const row = node.getAttribute("role") === "treeitem";
    const attributes = [...node.attributes]
      .filter((each) => !(row && each.name === "id"))
      .map((each) => {
        const marks = row && each.name === "class" ? /\\s+(here|still)\\b/g : /^$/;
        const selected = row && each.name === "aria-selected";
        return `${each.name}=${selected ? "false" : each.value.replace(marks, "")}`;
      });
    return [node.nodeName, attributes.sort(), [...node.childNodes].map(read)];
  };
  const fresh = document.createElement("template");
  fresh.innerHTML = globalThis.lastDrawn;
  const held = (by) => JSON.stringify([...by.childNodes].map(read));
  const drawn = held(fresh.content);
  const stands = held(document.querySelector("#outline"));
  if (stands === drawn) {
    return "";
  }
  const from = Math.max(0, [...drawn].findIndex((letter, at) => letter !== stands[at]) - 80);
  return `drawn ${drawn.slice(from, from + 240)} but stands ${stands.slice(from, from + 240)}`;
}"""


def test_the_outline_set_in_place_reads_as_its_last_drawing_written_fresh(
    system_page: Page, daemon: StandIn
) -> None:
    """Through readings that add, take away, reorder and change rows and notes, nothing drifts.

    A reorder moves the fewest rows: the one that changed its place, focus kept in it.
    """
    page = system_page
    page.evaluate(DRAWINGS_KEPT)
    page.evaluate(NAMED_TAKEN)
    rows = page.locator("#outline > [role=treeitem]")

    def reads_as_drawn(after: str) -> None:
        differs = page.evaluate(SET_AS_DRAWN)
        assert differs == "", (
            f"after {after} the outline no longer reads as it was drawn: {differs}"
        )

    def read_on(name: str) -> None:
        """Tell the summary as read on the machine `name`, whose row then stands first."""
        daemon.tell("summary", changed=[{"key": "summary", "machine": name}])
        expect(rows.first, f"{name}, read on, didn't stand first").to_have_attribute(
            "data-id", f"machine:{name}", timeout=PACE_MS
        )

    pressed_open(machine(page, "osprey"), "osprey")
    settled(page)
    reads_as_drawn("a row opened")
    heard(page, "#machine=heron")
    expect(page.locator("#outline .landed"), "the note never stood").to_have_count(1)
    reads_as_drawn("a note stood under a row's line")
    # wren comes as one the sites say is at home on this page, which its row then says.
    homed = machine_called("wren") | {"address": "system/#machine=wren"}
    daemon.tell("machine", changed=[homed])
    named_by_the_part(daemon, "wren")
    wren = machine(page, "wren")
    expect(wren, "wren's record never came").to_have_attribute(
        "data-home", "system/#machine=wren", timeout=PACE_MS
    )
    reads_as_drawn("a machine came")
    calmed: Record = {"key": "machine:kestrel", "side": [], "health": "good"}
    daemon.tell("machine", changed=[calmed, {"key": "machine:wren", "address": None}])
    titled(page, "Your Machines: 3 worth a look")
    reads_as_drawn("a row's words changed and another's home went")
    read_on("wren")
    reads_as_drawn("a row moved up")
    page.evaluate("() => globalThis.namedTaken()")
    line(wren).focus()
    read_on("kestrel")
    taken = page.evaluate("() => globalThis.namedTaken()")
    assert taken == {"moved": ["machine:wren"], "gone": []}, (
        f"one row going back down under two that stay moved more than itself: {taken}"
    )
    expect(line(wren), "a row a reorder moved lost the focus on its line").to_be_focused()
    reads_as_drawn("a row moved down")
    daemon.tell("machine", changed=[machine_called("heron")])
    named_by_the_part(daemon, "wren", "heron")
    expect(machine(page, "heron"), "heron's record never came").to_be_visible(timeout=PACE_MS)
    reads_as_drawn("a note went and a row came above it")
    daemon.tell("machine", gone=["machine:osprey"])
    expect(machine(page, "osprey"), "the gone machine was still drawn").to_have_count(
        0, timeout=PACE_MS
    )
    reads_as_drawn("the open row went")


# Makes the next node put into the outline fail, once, as a setting that throws part-way
# does; a node put anywhere else goes in as ever.
FAILS_ONCE = """() => {
  const put = Node.prototype.insertBefore;
  Node.prototype.insertBefore = function (...given) {
    if (!(this instanceof Element && this.closest("#outline"))) {
      return put.apply(this, given);
    }
    Node.prototype.insertBefore = put;
    throw new Error("a node the test refused, once");
  };
}"""


def test_a_drawing_that_fails_part_way_is_made_whole_by_the_next(
    system_opened: Opened, daemon: StandIn
) -> None:
    """A drawing that throws as it is set isn't taken for drawn: the same one comes again whole."""
    page = system_opened.page
    reads_whole(page)
    # Named before its record, on the part's own watch, so the record's drawing is the next.
    named_by_the_part(daemon, "wren")
    awaits_one(page)
    page.evaluate(FAILS_ONCE)
    daemon.tell("machine", changed=[machine_called("wren")])
    page.wait_for_function("() => Node.prototype.insertBefore.name === 'insertBefore'")
    # The throw is this test's own, so it isn't held against the page.
    thrown = ["thrown: a node the test refused, once"]
    logged = system_opened.logged
    assert logged == thrown, f"the drawing didn't fail as the test told it to: {logged}"
    system_opened.logged.clear()
    # The record is told again as it stands, which draws the same outline.
    daemon.tell("machine", changed=[machine_called("wren")])
    expect(
        machine(page, "wren"), "a drawing that failed part-way was taken for drawn, and left torn"
    ).to_be_visible(timeout=PACE_MS)


def test_a_builder_comes_on_its_own_watch(system_page: Page, daemon: StandIn) -> None:
    """A builder turning is said on the builders' line, across the machines."""
    gull: Record = {
        "key": "builder:gull",
        "kind": "builder",
        "name": "gull",
        "health": "watch",
        "says": "isn't answering (connection refused)",
        "side": ["not answering"],
        "ties": None,
    }
    daemon.tell("builder", changed=[gull])
    things = ["machine:kestrel", "machine:osprey", "builder:heron", "builder:gull"]
    daemon.tell("part", changed=[{"key": "part:machines", "things": things}])
    across = row(system_page, ACROSS)
    expect(line(across).locator(".asks"), "the builders weren't named as asking").to_have_text(
        "the mycelium, the network and the builders", timeout=PACE_MS
    )
    pressed_open(across, "the parts across the machines")
    builders = held_by(across).locator("p.kid", has_text="Builders")
    expect(builders.locator(".quiet"), "gull's line didn't lead the builders").to_have_text(
        "gull isn't answering (connection refused), and 1 more"
    )
    expect(builders.locator(".num"), "the builders weren't counted").to_have_text("2")


def test_a_machine_that_goes_leaves_the_outline(system_page: Page, daemon: StandIn) -> None:
    """A machine whose record goes is drawn no more, and what it held open shuts with it."""
    osprey = pressed_open(machine(system_page, "osprey"), "osprey")
    daemon.tell("machine", gone=["machine:osprey"])
    expect(osprey, "the gone machine was still drawn").to_have_count(0, timeout=PACE_MS)
    expect(system_page, "the address kept naming a machine that went").to_have_url(
        re.compile(r"/system/$")
    )


def test_a_kept_answer_is_said_where_the_page_says_how_live_it_is(
    system_page: Page, daemon: StandIn
) -> None:
    """A part read from a kept answer says so: the machines' at the foot, a part's on its line."""
    kept = "as read at 00:19; just now mycelium machines gave no answer in 20 s"
    code = "as read at 00:19; just now repos --json gave no answer in 20 s"
    daemon.tell(
        "part",
        changed=[
            {"key": "part:machines", "side": [kept]},
            {"key": "part:code", "side": [code]},
        ],
    )
    expect(system_page.locator("#asof"), "the machines' kept answer went unsaid").to_contain_text(
        f"Machines {kept}.", timeout=PACE_MS
    )
    across = pressed_open(row(system_page, ACROSS), "the parts across the machines")
    said = held_by(across).locator("p.kid", has_text="Code").locator(".quiet")
    expect(said, "the code part's kept answer went unsaid").to_have_text(
        f"nothing in it is worth a look; {code}"
    )
    expect(line(across).locator(".asks"), "a kept answer was named as asking").not_to_contain_text(
        "code"
    )


def test_a_system_daemon_that_stops_is_said_broken_then_live(
    system_page: Page, daemon: StandIn
) -> None:
    """With its daemon stopped the page says so, keeps its outline, and is live when it's back."""
    daemon.leave()
    says_it_stands(system_page, "broken")
    expect(
        system_page.locator("#asof"), "a stopped daemon wasn't said in the kit's words"
    ).to_have_text(re.compile(r"^Not live since \d\d:\d\d: .* This is how it stood then\.$"))
    expect(machine(system_page, "kestrel"), "the outline went with the daemon").to_be_visible()
    daemon.start()
    says_it_stands(system_page, "live", RETRY_MS)


def test_a_sites_server_that_goes_is_said_stale(
    system_opened: Opened, system_served: Served
) -> None:
    """With the sites' server gone the page says it isn't live and that it is trying again."""
    reads_whole(system_opened.page)
    _, server = system_served
    system_opened.loses(server)
    says_it_stands(system_opened.page, "stale")
    expect(system_opened.page.locator("#asof"), "a stale page wasn't said so").to_contain_text(
        "the sites' server can't be reached. This is how it stood then. Trying again."
    )


def test_the_machines_page_keeps_to_its_budget(system_opened: Opened) -> None:
    """A first visit costs no more files, bytes and elements than the budget, and no body twice."""
    reads_whole(system_opened.page)
    system_opened.keeps_to(BUDGET)
    says_it_stands(system_opened.page, "live")


@pytest.mark.parametrize("size", SIZES)
def test_the_machines_page_holds_still_as_it_draws(
    browser: Browser, system_served: Served, size: tuple[int, int]
) -> None:
    """The page is held unseen until its outline draws, and nothing shifts once it is shown."""
    root, _ = system_served
    width, _ = size
    opened = Opened(browser, f"{root}system/", size, "dark", before=readied(SHIFTS, HELD, CAP_HELD))

    def reading(page: Page) -> None:
        reads_whole(page)
        loaded = page.evaluate("() => globalThis.loaded")
        assert loaded is not None, "the page was never read as it loaded"
        assert not loaded["drawn"], "the page drew as it loaded, so its hold went unread"
        assert loaded["waits"], "the page wasn't marked to wait as it loaded"
        opacity = loaded["opacity"]
        assert opacity == UNSEEN, f"the page was at opacity {opacity} before it drew"
        shown = page.evaluate("() => globalThis.shown")
        assert shown is not None, "the page's mark went before the page had loaded"
        assert shown["drawn"], "the page was shown before its outline drew"
        opacity = shown["opacity"]
        assert opacity == SEEN, f"the page was at opacity {opacity} once shown"
        # A second for a late feed's draw or a face swapping in to land, which a shift follows.
        page.wait_for_timeout(1000)
        shifted = page.evaluate("() => globalThis.shifted")
        assert shifted < STILL, f"the page at {width} px shifted {shifted} as it drew"

    opened.first(reading)
    opened.close()


def test_a_tab_while_the_page_waits_shows_it_and_its_ring(
    browser: Browser, system_served: Served
) -> None:
    """A Tab pressed while the page waits shows it, with focus and its ring on the skip link."""
    root, _ = system_served
    ready = readied(TABBED, CAP_HELD, silent=True)
    opened = Opened(browser, f"{root}system/", SIZES[-1], "dark", before=ready)
    opened.first(lambda page: shows_at_a_tab(page, "Skip to your machines"))
    opened.close()


def test_a_key_while_the_page_waits_shows_it(browser: Browser, system_served: Served) -> None:
    """A key that moves no focus, pressed while the page waits, shows it all the same."""
    root, _ = system_served
    opened = Opened(
        browser, f"{root}system/", SIZES[-1], "dark", before=readied(CAP_HELD, silent=True)
    )
    opened.first(shows_at_a_key)
    opened.close()


def test_a_press_while_the_page_waits_shows_it(browser: Browser, system_served: Served) -> None:
    """A press on what takes no focus, while the page waits, shows it."""
    root, _ = system_served
    opened = Opened(
        browser, f"{root}system/", SIZES[-1], "dark", before=readied(CAP_HELD, silent=True)
    )
    opened.first(lambda page: shows_at_a_press(page, ".purpose"))
    opened.close()


def test_the_press_that_shows_the_page_only_shows_it(
    browser: Browser, system_served: Served
) -> None:
    """The press that shows a waiting page does nothing else, and the next one acts."""
    root, _ = system_served
    opened = Opened(
        browser, f"{root}system/", SIZES[-1], "dark", before=readied(CAP_HELD, silent=True)
    )
    listed = "() => document.getElementById('keys').matches(':popover-open')"
    opened.first(lambda page: first_press_only_shows(page, ".page-head .way-keys", listed))
    opened.close()


def test_a_press_with_no_click_that_shows_the_page_lets_a_key_act(
    browser: Browser, system_served: Served
) -> None:
    """A press that makes no click shows the page and leaves the reader's next key its own."""
    root, _ = system_served
    opened = Opened(
        browser, f"{root}system/", SIZES[-1], "dark", before=readied(CAP_HELD, silent=True)
    )
    skipped = "() => location.hash === '#outline'"
    opened.first(
        lambda page: a_press_with_no_click_lets_a_key_act(page, ".purpose", ".skip", skipped)
    )
    opened.close()


def test_a_page_whose_feeds_are_silent_is_shown_at_its_cap(
    browser: Browser, system_served: Served
) -> None:
    """With nothing feeding it the page is shown at its cap, saying it is reaching its daemon."""
    root, _ = system_served
    ready = readied(HELD, FIRST_SEEN, silent=True)
    opened = Opened(browser, f"{root}system/", SIZES[-1], "dark", before=ready)

    def reading(page: Page) -> None:
        shown_by_its_cap(page, DRAWN, "with its feeds silent")
        # Shown, the mark is gone too, so what reads it reads the page as it is.
        expect(page.locator("html"), "the page kept its mark once shown").not_to_have_class(
            WAITS, timeout=CAPPED_MS
        )
        expect(page.locator("#asof"), "an unfed page didn't say what it waits on").to_have_text(
            re.compile(r"^Reaching (its|the system) daemon\.$")
        )

    opened.first(reading)
    opened.passes_the_skills_checks(fed=False)
    opened.close()


def test_a_page_whose_script_never_runs_is_shown_at_its_cap(
    browser: Browser, system_served: Served
) -> None:
    """A page whose script never runs is shown at its cap all the same, never left blank."""
    root, _ = system_served
    ready = readied(HELD, FIRST_SEEN, emptied="**/system/site.js")
    opened = Opened(browser, f"{root}system/", SIZES[-1], "dark", before=ready)
    opened.first(lambda page: shown_by_its_cap(page, DRAWN, "whose script never ran"))
    opened.close()


def test_at_the_scale_it_was_drawn_at_a_row_draws_its_machines_only_once_open(
    browser: Browser, fleet_served: tuple[Served, StandIn]
) -> None:
    """With 107 machines the outline is five rows, and a part's machines are drawn as it opens.

    The sixth is the line naming the one stopped, which says what it still carries.
    """
    (root, _), _ = fleet_served
    opened = Opened(browser, f"{root}system/", SIZES[-1], "dark")
    page = opened.page
    try:
        opened.first(reads_whole)
        titled(page, "Your Machines: 10 worth a look")
        rows = page.locator(DRAWN)
        named = [each.get_attribute("data-id") for each in rows.all()]
        assert named == AT_REST, f"at the scale it was drawn at the outline drew {named}"
        expect(line(row(page, STOPPED)), "the one stopped wasn't named with its disk").to_have_text(
            f"One machine stopped: \u2026{HALTED[-6:]}. nearly full disk, 7 GB free"
        )
        squares = {
            name: row(page, name).locator(".storey rect").count() for name in (WORK, IDLE, AWAY)
        }
        wanted = {WORK: len(AT_WORK), IDLE: IDLE_COUNT, AWAY: sum(HEARD_A_DAY)}
        assert squares == wanted, f"a heap didn't draw a square a machine: {squares}"
        elements = page.evaluate("document.getElementsByTagName('*').length")
        assert elements <= AT_REST_AT_SCALE, (
            f"107 machines at rest drew {elements} elements, past {AT_REST_AT_SCALE}"
        )
        work = pressed_open(row(page, WORK), "the cloud at work")
        expect(rows, "the cloud at work didn't open to a row a machine").to_have_count(
            len(AT_REST) + len(AT_WORK)
        )
        tails = held_by(work).locator(".tail")
        expect(tails.first, "a cloud machine didn't go by its last six digits").to_have_text(
            AT_WORK[0][0]
        )
        expect(held_by(work).locator(".facts"), "what they share wasn't said once").to_have_text(
            re.compile(rf"each.*96 cores.*named.*{CLOUD}.*and the digits shown")
        )
        settled(page)
        full = pressed_open(machine(page, NEARLY_FULL), "the machine with a disk nearly full")
        expect(held_by(full).locator(".code"), "its whole name wasn't said").to_have_text(
            NEARLY_FULL
        )
        expect(page, "the address didn't name the cloud machine open").to_have_url(
            f"{root}system/#machine={NEARLY_FULL}"
        )
        # The machine is the row open deepest, not the part holding it, so a way's key is its.
        expect(full, "the machine opened inside wasn't the one open deepest").to_have_class(DEEPEST)
        expect(work, "the part holding it was open deepest beside it").not_to_have_class(DEEPEST)
        page.evaluate(WAYS_KEPT)
        page.keyboard.press("m")
        taken = page.evaluate("() => globalThis.taken")
        its_way = [["m", f"../mycelium/#machine={NEARLY_FULL}"]]
        assert taken == its_way, f"m on a cloud machine open inside its part took {taken}"
        settled(page)
        idle = pressed_open(row(page, IDLE), "the idle")
        expect(work, "opening the idle left the cloud at work open beside it").not_to_have_class(
            OPEN
        )
        expect(held_by(idle).locator("[role=treeitem]"), "nine weren't named").to_have_count(
            IDLE_NAMED
        )
        expect(held_by(idle).locator(".more"), "the rest weren't counted").to_have_text(
            f"and {IDLE_COUNT - IDLE_NAMED} more, each ready and holding nothing"
        )
    finally:
        opened.close()


def test_at_rest_a_machine_says_the_room_it_has_left_and_a_part_its_cells_against_its_most(
    browser: Browser, fleet_served: tuple[Served, StandIn]
) -> None:
    """At rest a machine says which of its three is nearest full, and a part stands on its ground.

    Opened, a cloud machine says its processor at its own scale, in cores, and its cells against
    the most it declares it holds.
    """
    (root, _), _ = fleet_served
    opened = Opened(browser, f"{root}system/", SIZES[-1], "dark")
    page = opened.page
    try:
        opened.first(reads_whole)
        kestrel = line(machine(page, "kestrel"))
        expect(kestrel.locator(".says"), "kestrel didn't say the room it has left").to_have_text(
            "this machine · disk 64% full"
        )
        bright = kestrel.locator(".storey .near")
        expect(bright, "the bar nearest full wasn't the one drawn brightest").to_have_count(1)
        expect(
            bright.locator("xpath=preceding-sibling::*[local-name()='title']"),
            "the brightest bar wasn't the one its row's words name",
        ).to_have_text("disk 64% full")
        held = {
            name: (
                line(row(page, name)).locator(".when").inner_text(),
                row(page, name).locator(".storey :is(.ground, .held)").count(),
                row(page, name).locator(".says .most").text_content() if name != AWAY else "",
            )
            for name in (WORK, IDLE, AWAY)
        }
        most = CELLS_AT_MOST * len(AT_WORK), CELLS_AT_MOST * IDLE_COUNT
        wanted_held = {
            WORK: ("79 cells", 2, f"79 of the {most[0]} cells they hold at most"),
            IDLE: ("", 1, f"none of the {most[1]} cells they hold at most"),
            AWAY: ("11 cells", 0, ""),
        }
        assert held == wanted_held, f"a part's cells against those it could hold: {held}"
        clear = page.evaluate(GROUND_CLEAR)
        assert all(0 < each <= GROUND_CLEAR_MOST for each in clear.values()), (
            f"a ground lies away from the heap standing on it, by these pixels: {clear}"
        )
        # Where a pointer can rest on the drawing its words are heard and not seen.
        words = row(page, WORK).locator(".says .most")
        assert not page.evaluate(SEEN_WHOLE, words.element_handle()), (
            "at a desk the ground's words stand in the row beside what the pointer finds"
        )
        expect(
            row(page, WORK).locator(".storey title"),
            "the ground doesn't say what it shows where the pointer rests on it",
        ).to_have_text(wanted_held[WORK][2])
        work = pressed_open(row(page, WORK), "the cloud at work")
        expect(
            held_by(work).locator(".facts"), "what its ground draws wasn't said in words"
        ).to_contain_text(f"cells79 of the {most[0]} they hold at most")
        first = line(machine(page, NEARLY_FULL))
        expect(
            first.locator(".short"), "at a desk its row didn't say the room it has left"
        ).to_have_text("disk 96% full")
        settled(page)
        assert page.evaluate(SEEN_WHOLE, first.locator(".short").element_handle()), (
            "the words stand outside their line, wrapped under it and cut off"
        )
        said = held_by(work).locator(".short")
        expect(
            said, "a machine with room to spare said so in words, down the whole column"
        ).to_have_text(["disk 96% full", "disk 80% full"])
        # On a phone the line has no room for them, and the ground's own words are seen.
        page.set_viewport_size({"width": SIZES[0][0], "height": SIZES[0][1]})
        expect(first.locator(".short"), "on a phone the words crowd the line").to_be_hidden()
        assert page.evaluate(SEEN_WHOLE, words.element_handle()), (
            "on a phone nothing says what the ground under a part measures"
        )
        expect(words, "the ground's words on a phone").to_have_text(wanted_held[WORK][2])
        page.set_viewport_size({"width": SIZES[-1][0], "height": SIZES[-1][1]})
        settled(page)
        full = pressed_open(machine(page, NEARLY_FULL), "the machine with a disk nearly full")
        expect(
            held_by(full).locator(":scope > p.kid").first,
            "a machine's processor wasn't said at its own scale: seven of 96 cores busy",
        ).to_have_text("Processorof 96 cores89 free")
        expect(
            held_by(full).locator(":scope > p.kid", has_text="Cells").locator(".num"),
            "its cells weren't said against the most it declares it holds",
        ).to_have_text(f"6 of {CELLS_AT_MOST}")
        # At a desk's width the ground's words are seen too where no pointer can rest, as on
        # a screen that is touched: last, since the tab stays told so.
        assert not page.evaluate(SEEN_WHOLE, words.element_handle()), (
            "back at a desk the ground's words stayed in the row"
        )
        opened.context.new_cdp_session(page).send(
            "Emulation.setTouchEmulationEnabled", {"enabled": True}
        )
        assert page.evaluate("() => matchMedia('(hover: none)').matches"), (
            "the browser, told its screen is touched, still says a pointer can rest"
        )
        assert page.evaluate(SEEN_WHOLE, words.element_handle()), (
            "where no pointer can rest nothing says what the ground under a part measures"
        )
    finally:
        opened.close()


# Whether the words of `element` are seen whole: every box of its letters inside the box of
# each thing that holds it and clips, so words wrapped under a line that hides what runs over
# aren't taken for seen, as a box that only takes room is.
SEEN_WHOLE = """(element) => {
  const letters = document.createRange();
  letters.selectNodeContents(element);
  const boxes = [...letters.getClientRects()].filter((each) => each.width * each.height > 1);
  let inside = boxes.length > 0;
  for (let at = element; at !== null && inside; at = at.parentElement) {
    if (getComputedStyle(at).overflow !== "visible") {
      const clip = at.getBoundingClientRect();
      inside = boxes.every((each) => each.top >= clip.top - 1 && each.bottom <= clip.bottom + 1);
    }
  }
  return inside;
}"""
# How far under the lowest square of its heap each ground lies, in pixels, by its row's name,
# and the most it may: a few pixels, so the heap stands on it.
GROUND_CLEAR = """() => Object.fromEntries(
  [...document.querySelectorAll("#outline .storey:has(.ground)")].map((drawing) => {
    const foot = Math.max(
      ...[...drawing.querySelectorAll("rect")].map((each) => each.getBoundingClientRect().bottom),
    );
    const ground = drawing.querySelector(".ground").getBoundingClientRect();
    return [drawing.closest("[role=treeitem]").dataset.id, (ground.top + ground.bottom) / 2 - foot];
  }),
)"""
GROUND_CLEAR_MOST = 4


def test_an_address_opens_a_cloud_machine_inside_its_part_of_the_cloud(
    browser: Browser, fleet_served: tuple[Served, StandIn]
) -> None:
    """A cloud machine's address opens its part of the cloud and it; one only counted says so."""
    (root, _), _ = fleet_served
    stranded = f"{CLOUD}{STRANDED[0][0]}"
    opened = Opened(browser, f"{root}system/#machine={stranded}", SIZES[-1], "dark")
    page = opened.page
    try:
        opened.first(reads_whole)
        expect(row(page, AWAY), "its part of the cloud didn't open for it").to_have_class(OPEN)
        expect(machine(page, stranded), "the machine itself didn't open").to_have_class(OPEN)
        expect(cursor(page), "the cursor didn't land on it").to_have_attribute(
            "data-id", f"machine:{stranded}"
        )
        last_idle = f"{CLOUD}7{IDLE_COUNT - 1:05d}"
        heard(page, f"#machine={last_idle}")
        expect(
            machine(page, last_idle), "an idle machine past those named didn't open"
        ).to_have_class(OPEN)
        quiet = f"{CLOUD}900000"
        heard(page, f"#machine={quiet}")
        expect(cursor(page), "one only counted didn't land on its row").to_have_attribute(
            "data-id", AWAY
        )
        expect(page.locator("#asof"), "one only counted didn't say why").to_contain_text(
            f"{quiet} is out of reach and holds no cells, so it is only counted here; "
            "the map has it."
        )
    finally:
        opened.close()


# The row folding the machines at hand past the eight drawn whole, as outline.ts names it.
MORE = "more"


@pytest.mark.parametrize("look", LOOKS)
@pytest.mark.parametrize("size", SIZES)
def test_more_than_eight_at_hand_fold_into_one_row_held_to_the_looks_rules(
    browser: Browser, tmp_path: Path, size: tuple[int, int], look: str
) -> None:
    """A fleet all Joel's own is rows and a fold that opens, held to the look's rules.

    What the fold counts and names is tried in Node (fold.test.ts); what only a browser shows
    is tried here: its words' contrast, its marks and figures on one edge, no row past the
    window, and a machine in it opening as any machine does.
    """
    with served_with(tmp_path, all_his_own(fleet())) as ((root, _), _):
        opened = Opened(browser, f"{root}system/", size, look)
        page = opened.page
        try:
            opened.first(lambda page: reads_whole(page, MORE))
            pressed_open(row(page, MORE), "the fold")
            settled(page)
            for probe in ("rest.js", "words.js", "floor.js"):
                found = opened.probed(probe)
                assert found == [], f"{probe} with the fold open at {size} in {look} found {found}"
            astray = page.evaluate(MARKS_AND_FIGURES)
            assert astray == [], f"with the fold open at {size}: {astray}"
            wide = page.evaluate("() => document.documentElement.scrollWidth - innerWidth")
            assert wide <= 0, f"with the fold open at {size} the page runs {wide} px too wide"
            last_idle = machine(page, f"{CLOUD}7{IDLE_COUNT - 1:05d}")
            pressed_open(last_idle, "a machine in the fold")
            expect(
                held_by(last_idle).locator(".what"), "it didn't open as any machine does"
            ).to_contain_text(["Processor", "Memory", "Disk", "Cells", "Network"])
        finally:
            opened.close()


# Each state the page was drawn in, and three it wasn't, the idle opened, the line naming
# those stopped opened, and a machine named before its record: the rows to open for it, the
# outermost first.
AWAITED = "a machine named before its record"
STATES = {
    "at rest": [],
    "the machine at hand opened": ["machine:kestrel"],
    "the cloud at work opened": [WORK],
    "a cloud machine opened inside it": [WORK, f"machine:{NEARLY_FULL}"],
    "the idle opened": [IDLE],
    "out of reach opened": [AWAY],
    "those stopped opened": [STOPPED],
    AWAITED: [],
    "the parts across them opened": [ACROSS],
}
# Every mark inside an opened row that doesn't sit on the first line of its words, and every
# figure that doesn't end at the outline's far edge, each said with how far astray it is.
MARKS_AND_FIGURES = """() => {
  const astray = [];
  const far = document.querySelector("#outline").getBoundingClientRect().right;
  const said = (line) => line.textContent.trim().replace(/\\s+/g, " ").slice(0, 40);
  for (const line of document.querySelectorAll("#outline :is(.line, .kid)")) {
    const figure = line.querySelector(":scope > :is(.when, .num)");
    if (figure !== null && figure.textContent.trim() !== "") {
      const short = far - figure.getBoundingClientRect().right;
      if (Math.abs(short) > 1) {
        astray.push(`the figure of "${said(line)}" ends ${short.toFixed(1)} px short`);
      }
    }
    const mark = line.querySelector(":scope > .g > svg");
    const words = line.querySelector(":scope > :is(.what, .says)");
    if (mark === null || words === null || words.textContent.trim() === "") {
      continue;
    }
    const letters = document.createRange();
    letters.selectNodeContents(words);
    const [first] = [...letters.getClientRects()].filter((each) => each.width > 0);
    const drawn = mark.getBoundingClientRect();
    const middle = (drawn.top + drawn.bottom) / 2;
    if (first !== undefined && (middle < first.top - 1 || middle > first.bottom + 1)) {
      astray.push(`the mark of "${said(line)}" is at ${middle.toFixed(1)} px, off its first ` +
        `line, ${first.top.toFixed(1)} to ${first.bottom.toFixed(1)} px`);
    }
  }
  return astray;
}"""


@pytest.mark.parametrize("look", LOOKS)
@pytest.mark.parametrize("size", SIZES)
@pytest.mark.parametrize("state", list(STATES))
def test_each_state_it_was_drawn_in_keeps_the_looks_rules(
    browser: Browser,
    fleet_served: tuple[Served, StandIn],
    state: str,
    size: tuple[int, int],
    look: str,
) -> None:
    """In each state the page breaks no rule at rest, reads, and keeps one line and one edge."""
    (root, _), daemon = fleet_served
    opened = Opened(browser, f"{root}system/", size, look)
    page = opened.page
    try:
        opened.first(reads_whole)
        page.locator("#outline").focus()
        if state == AWAITED:
            told = [str(each["key"]) for each in fleet()["machine"]]
            things = [*told, "machine:wren", "builder:heron"]
            daemon.tell("part", changed=[{"key": "part:machines", "things": things}])
            awaits_one(page)
        for name in STATES[state]:
            pressed_open(row(page, name), name)
            settled(page)
        for probe in ("rest.js", "words.js", "floor.js"):
            found = opened.probed(probe)
            assert found == [], f"{probe} with {state} at {size} in the {look} look found {found}"
        astray = page.evaluate(MARKS_AND_FIGURES)
        assert astray == [], f"with {state} at {size}: {astray}"
        wide = page.evaluate("() => document.documentElement.scrollWidth - innerWidth")
        assert wide <= 0, f"with {state} at {size} the page runs {wide} px past its window"
    finally:
        opened.close()


# What the drawing's own styles come to at each window: how wide a row's drawing and its
# column are, the room a row's line keeps above and under its words, the column an opened
# row's marks stand in, how tall a cloud machine's row is (a phone's holding its three columns
# under its name), how wide a meter on a line of its own is, read with the machine at hand
# open, and each of the three columns, read off their own tracks, and how far the sprig stands
# in the margin.
DRAWN_AT = {
    DESK: {
        "drawing": 92,
        "column": 7,
        "line": 13,
        "marks": 1.75,
        "pitch": 35.6,
        "meter": 4.5,
        "tri": 5,
        "sprig": 1.5,
    },
    PHONE: {
        "drawing": 66,
        "column": 5,
        "line": 12,
        "marks": 1.6,
        "pitch": 54.1,
        "meter": 4.5,
        "tri": 4.6,
        "sprig": 1.25,
    },
}
# The measures in rem, each told in the page's own, since the kit's type steps move a rem.
IN_REM = ["column", "marks", "meter", "tri", "sprig"]
# How far a measure may stand from the drawing's and still be it, and how far the room a line
# keeps may, which a desk and a phone tell apart by one pixel.
WITHIN = 1.5
WITHIN_A_LINE = 0.4
# The most of the first window the head may take before the first row starts.
HEAD_SHARE = 1 / 4
# The page's measures as DRAWN_AT names them, with the cloud at work open and the cursor on
# it, and where the ink of each thing on the one left edge starts.
MEASURED = """() => {
  scrollTo({ top: 0, left: 0, behavior: "instant" });
  const one = (selector) => document.querySelector(selector);
  const box = (selector) => one(selector).getBoundingClientRect();
  const rem = Number.parseFloat(getComputedStyle(document.documentElement).fontSize);
  const line = getComputedStyle(one("#outline > .node > .line"));
  const tracks = getComputedStyle(one("#outline")).gridTemplateColumns.split(" ");
  const inside = getComputedStyle(one("#outline .in")).gridTemplateColumns.split(" ");
  const sprig = getComputedStyle(one("#outline > .here > .line"), "::before");
  const ink = (selector) => {
    let left = Number.POSITIVE_INFINITY;
    for (const shape of document.querySelectorAll(`${selector} svg *`)) {
      const drawn = shape.getBoundingClientRect();
      left = drawn.width + drawn.height > 0 ? Math.min(left, drawn.left) : left;
    }
    return left;
  };
  return {
    rem,
    first: box("#outline [role=treeitem]").top,
    window: innerHeight,
    edges: {
      "the mark": ink(".crest-mark"),
      "the title": box("#title").left,
      "the sentence": box(".purpose").left,
      "the first row's drawing": ink("#outline > .node > .line .sap"),
      "the foot": box(".foot .dot").left,
    },
    measures: {
      drawing: box("#outline .storey").width,
      column: Number.parseFloat(tracks[0]),
      line: Number.parseFloat(line.paddingTop),
      marks: Number.parseFloat(inside[0]),
      pitch: box("#outline .in > .node > .kid").height,
      tri: Number.parseFloat(getComputedStyle(one("#outline .tri")).gridTemplateColumns),
      sprig: -Number.parseFloat(sprig.left),
    },
  };
}"""
# How wide a meter on a line of its own is drawn, the first of an opened machine's readings.
METER_WIDE = """() => {
  const meter = document.querySelector("#outline .in > p.kid .meter");
  return meter.getBoundingClientRect().width;
}"""


@pytest.mark.parametrize("size", SIZES)
def test_the_page_keeps_the_measures_it_was_drawn_to(
    browser: Browser, fleet_served: tuple[Served, StandIn], size: tuple[int, int]
) -> None:
    """The head, the one left edge, a row and an opened row's lines stand where the drawing's do."""
    (root, _), _ = fleet_served
    opened = Opened(browser, f"{root}system/", size, "dark")
    page = opened.page
    try:
        opened.first(reads_whole)
        pressed_open(row(page, WORK), "the cloud at work")
        settled(page)
        said = page.evaluate(MEASURED)
        pressed_open(machine(page, "kestrel"), "kestrel")
        settled(page)
        said["measures"]["meter"] = page.evaluate(METER_WIDE)
        wanted = {
            name: measure * (said["rem"] if name in IN_REM else 1)
            for name, measure in DRAWN_AT[size[0]].items()
        }
        astray = {
            name: (round(said["measures"][name], 1), round(measure, 1))
            for name, measure in wanted.items()
            if abs(said["measures"][name] - measure) > (WITHIN_A_LINE if name == "line" else WITHIN)
        }
        assert astray == {}, (
            f"at {size} these stand apart from the drawing, as (drawn, it): {astray}"
        )
        edge = said["edges"]["the title"]
        off = {
            name: round(left, 1)
            for name, left in said["edges"].items()
            if abs(left - edge) > 2 * WITHIN
        }
        assert off == {}, f"at {size} these start off the one left edge, {edge} px: {off}"
        assert said["first"] <= said["window"] * HEAD_SHARE, (
            f"at {size} the first row starts {said['first']} px down, past a quarter of the window"
        )
    finally:
        opened.close()


# Counts every animation the page's script starts from now on, as an opening's travel is: one
# started and already over would be missed by looking for it afterwards.
TRAVELS_COUNTED = """() => {
  globalThis.travelled = 0;
  const animate = Element.prototype.animate;
  Element.prototype.animate = function (...given) {
    globalThis.travelled += 1;
    return animate.apply(this, given);
  };
}"""


def travels_of(page: Page, act: Callable[[], object]) -> int:
    """Count the animations the page's script starts while `act` is done, from none."""
    page.evaluate("() => { globalThis.travelled = 0; }")
    act()
    travelled: int = page.evaluate("() => globalThis.travelled")
    return travelled


def test_a_row_grows_open_and_folds_shut_and_with_less_motion_does_both_at_once(
    system_page: Page,
) -> None:
    """A row grows as it opens and folds away as it shuts, and less motion moves neither."""
    kestrel = machine(system_page, "kestrel")

    def shut() -> None:
        line(kestrel).click()
        expect(kestrel, "a second press didn't shut kestrel").not_to_have_class(OPEN)

    system_page.evaluate(TRAVELS_COUNTED)
    travelled = travels_of(system_page, lambda: pressed_open(kestrel, "kestrel"))
    assert travelled > 0, "an opening travelled nowhere with motion allowed, proving nothing"
    settled(system_page)
    travelled = travels_of(system_page, shut)
    assert travelled > 0, "a shutting row folded nothing away with motion allowed"
    settled(system_page)
    system_page.emulate_media(reduced_motion="reduce")
    travelled = travels_of(system_page, lambda: pressed_open(kestrel, "kestrel"))
    assert travelled == 0, f"with less motion asked for an opening still travelled {travelled}"
    travelled = travels_of(system_page, shut)
    assert travelled == 0, f"with less motion asked for a shutting still travelled {travelled}"
    moving = system_page.evaluate("() => document.getAnimations().length")
    assert moving == 0, f"with less motion asked for {moving} things were still moving"


# What the sprig in the cursor's margin runs as it comes in, which only the sheet says.
SPRIG_RUNS = """() => {
  const here = document.querySelector("#outline .here > :is(.line, .kid)");
  return getComputedStyle(here, "::before").animationName;
}"""


def test_the_sprig_comes_in_where_a_key_moved_the_cursor_and_stands_through_a_drawing(
    system_page: Page, daemon: StandIn
) -> None:
    """A cursor a key moved brings its sprig in; drawn again under the reader, it stands still."""
    system_page.locator("#outline").focus()
    system_page.keyboard.press("j")
    osprey = machine(system_page, "osprey")
    expect(osprey, "j didn't step to osprey").to_have_class(UNDER)
    ran = system_page.evaluate(SPRIG_RUNS)
    assert ran == "sprig-in", f"the sprig of a cursor a key moved ran {ran}, not its arrival"
    daemon.tell("machine", changed=[{"key": "machine:kestrel", "side": [], "health": "good"}])
    titled(system_page, "Your Machines: 3 worth a look")
    expect(osprey, "a drawing took the cursor off its row").to_have_class(UNDER)
    expect(osprey, "a drawing didn't mark the cursor's row as one that stayed").to_have_class(
        STAYED
    )
    ran = system_page.evaluate(SPRIG_RUNS)
    assert ran == "none", f"a drawing under the reader ran {ran} on the sprig again"


# A name with nowhere to break, longer than a phone is wide, on a machine that isn't the
# cloud's and so is shown whole.
LONG_NAME = "harbourmasterworkstation" * 3
# How far past its row and past the window the long name's letters run, and how many lines
# they take.
NAME_DRAWN = """(name) => {
  const row = document.querySelector(`#outline [data-id="machine:${name}"] > .line`);
  const drawn = row.querySelector(".name");
  const letters = document.createRange();
  letters.selectNodeContents(drawn);
  const boxes = [...letters.getClientRects()];
  return {
    said: drawn.textContent,
    lines: new Set(boxes.map((each) => Math.round(each.top))).size,
    past: Math.max(...boxes.map((each) => each.right)) - row.getBoundingClientRect().right,
    wide: document.documentElement.scrollWidth - innerWidth,
  };
}"""


@pytest.mark.parametrize("size", SIZES)
def test_a_long_name_on_a_machine_at_hand_wraps_inside_its_row(
    browser: Browser,
    system_served: Served,
    daemon: StandIn,
    size: tuple[int, int],
) -> None:
    """A machine at hand with a long name says it whole, wrapped, and never widens the page."""
    root, _ = system_served
    opened = Opened(browser, f"{root}system/", size, "dark")
    page = opened.page
    try:
        opened.first(reads_whole)
        daemon.tell("machine", changed=[machine_called(LONG_NAME)])
        named_by_the_part(daemon, LONG_NAME)
        expect(machine(page, LONG_NAME), "the long-named machine never came").to_be_visible(
            timeout=PACE_MS
        )
        said = page.evaluate(NAME_DRAWN, LONG_NAME)
        assert said["said"] == LONG_NAME, f"the name was cut to {said['said']}"
        assert said["lines"] > 1, f"a name wider than its row stayed on one line: {said}"
        assert said["past"] <= 0, f"at {size} the name ran {said['past']} px past its row"
        assert said["wide"] <= 0, f"at {size} the name widened the page by {said['wide']} px"
        faint = opened.probed("words.js")
        assert faint == [], f"words.js at {size} with a long name found {faint}"
    finally:
        opened.close()


@pytest.mark.parametrize("look", LOOKS)
@pytest.mark.parametrize("size", SIZES)
def test_the_machines_page_passes_the_skills_page_checks(
    browser: Browser, system_served: Served, size: tuple[int, int], look: str
) -> None:
    """At rest the page holds every pixel and breaks none of the skill's rules."""
    root, _ = system_served
    opened = Opened(browser, f"{root}system/", size, look)
    try:
        opened.first(reads_whole)
        opened.holds_every_pixel()
        opened.passes_the_skills_checks()
    finally:
        # Closed whatever failed, so what the page logged is said too.
        opened.close()
