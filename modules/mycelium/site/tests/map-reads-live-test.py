"""The mycelium map reads live from its node, through the sites' server, in a real browser.

The page is the one Nix builds, served by the real local-sites server beside a
stand-in node (modules/local-sites/tests/stand_in_daemon.py) holding a small
realm under test names, node.json, through the node feed exactly as home.nix
declares it for a machine in a realm (NODE_KINDS), and where a case needs a
day's talk or a thousand cells, beside a realm grown from it. What stands the
page up, the realms, the server, the tab and the waits, is map_live.py's,
beside this, which the check loads as a pytest plugin for its fixtures; the
server, the browser and the tab's checks are
modules/local-sites/tests/live_page.py's.

Each case holds one thing the page does and is named for it. They stand in
the order the page is met: what it draws at rest, what a reading may and may
not move, its keys and its pointer, a cell opened, the same cells as an
outline, its addresses, its foot, its feeds, its size and cost, its look, and
the web-design skill's page checks. The names on a fleet's realm stand after a
day's, and going closer after the keys, the view that follows them last of it. A
wait is on what the page says of
itself, its `data-state`, a count or a word, never on the clock, and what was
painted is read off the canvas's own pixels. Anything the page logs fails the
case that opened it, but for the browser's own lines once a case takes the
server away.

Long because each case is one thing the page does, and they read the one page
on the one stand-in realm: split by what they press or watch, each file would
hold a copy of the names that realm is known by.
"""

import json
import math
import re
import statistics
from dataclasses import dataclass
from itertools import pairwise
from typing import TYPE_CHECKING

import pytest
from fleet_live import LINES_READ, Reading, crosses
from live_page import LOOKS, SIZES, Budget, Opened, Served, goes_up_on_minus, readied
from map_live import (
    DAY_CELLS,
    DAY_MARKS,
    DAY_PAIRS,
    DESK_SIZE,
    FED,
    FLEET_MARKS,
    GROWN_NEEDS,
    HERE,
    MARKS,
    PHONE_SIZE,
    RECEPTOR,
    RECEPTORS,
    SOON_MS,
    THOUSAND,
    THOUSAND_PAIRS,
    Record,
    address,
    at_rest,
    balance,
    closer,
    drawn_whole,
    feeding,
    fleet,
    fleet_names,
    fleet_needs,
    fleet_picture,
    fleet_plain,
    fleet_strong,
    foot,
    grown,
    here,
    home,
    is_told,
    lines_of,
    mark,
    moved,
    now_ms,
    own_of,
    placed,
    rested_on,
    stands,
    visiting,
    visiting_the_fleet,
)
from playwright.sync_api import Browser, Locator, Page, expect

if TYPE_CHECKING:
    from collections.abc import Iterator

    from stand_in_daemon import StandIn

# The server watches a node that went again every 2 seconds, so its return shows inside this.
BACK_MS = 30_000
# node.json's realm: of its seven sessions one needs him, one is stuck and one is the
# busiest; five pairs talk in it, and three cells were made by another.
PAIRS = 5
MAKINGS = 3
NEEDS = "TERN02"
STUCK = "HERON1"
BUSIEST = "SKIFF1"
# What node.json's cells are called on the map (names.ts): by their window's middle where
# they have one, else by their title. Two share a name, as two cells of one work do.
NAMED = {
    "SKIFF1": "Rig The Skiff",
    "TERN01": "Mend The Sails",
    "TERN02": "Mend The Sails",
    "TERN03": "Count the Cleats",
    "GULL01": "Paint The Hull",
    "HERON1": "Chart The Harbour",
    "HERON2": "Sound the Channel",
    RECEPTOR: "Calls",
}
# How web.ts draws each of them: at work, waiting, talking with no one, or a receptor.
DRAWN = {
    "SKIFF1": "moving",
    "TERN01": "moving",
    "TERN02": "idle",
    "TERN03": "idle",
    "GULL01": "idle",
    "HERON1": "idle",
    "HERON2": "silent",
    RECEPTOR: "receptor",
}
# The foot's line at rest on node.json's realm, at a desk and on a phone, which leaves out the
# pairs and when it was read; osprey runs short of processor there, so it is counted. Each dot
# is the part's it leads (rows.ts's part), cut away where that part starts a line.
FOOT = re.compile(r"^7 cells · 5 pairs talking · 1 needs you n · read \d\d:\d\d · 1 wants tending$")
PHONE_FOOT = "7 cells · 1 needs you n · 1 wants tending"
REACHING = "Reaching this machine's node."


# Where each name stands, by its cell, with the cell the keys hold, or none.
NAMES_PLACED = """() => ({
  names: Object.fromEntries([...document.querySelectorAll("#names [data-name]")].map((each) =>
    [each.dataset.name, [each.getAttribute("x"), each.getAttribute("y")]])),
  here: document.querySelector("#cells [data-here]")?.dataset.key ?? null,
})"""


# Every value the map said for its count of marks, from before its own script ran, so a web
# drawn in part, or drawn before the ties were heard, is seen however briefly it stood.
MARKS_SAID = """globalThis.marksSaid = [];
new MutationObserver((records) => {
  for (const each of records) {
    globalThis.marksSaid.push(each.target.getAttribute("data-marks"));
  }
}).observe(document, { attributes: true, subtree: true, attributeFilter: ["data-marks"] });"""


def test_the_page_says_it_is_reaching_until_the_ties_are_heard_then_draws_the_whole_web(
    browser: Browser, served: Served, node: StandIn
) -> None:
    node.withhold("tie")
    with visiting(browser, home(served), before=readied(MARKS_SAID)) as tab:
        page = tab.page
        # The cells and the machines have answered, so only the ties are waited on.
        stands(page, "live")
        expect(foot(page), "the foot didn't say it was reaching").to_have_text(REACHING)
        expect(page.locator("h1"), "the head wasn't drawn").to_have_text("Your Mycelium, Now")
        expect(page.locator(".purpose"), "the sentence wasn't drawn").to_contain_text(
            "Every cell at work for you, set where its talk puts it"
        )
        expect(page.locator("#cells [data-key]"), "a mark was drawn unplaced").to_have_count(0)
        expect(page.locator("#web"), "an empty map was a list").not_to_have_attribute(
            "role", "listbox"
        )
        node.answer("tie")
        at_rest(page)
        said = page.evaluate("() => globalThis.marksSaid")
        assert set(said) == {str(MARKS)}, f"the web was drawn as {said} marks, not whole at once"


def test_the_web_at_rest_draws_a_mark_for_each_cell_as_it_stands(page: Page) -> None:
    drawn = page.evaluate(
        """() => Object.fromEntries([...document.querySelectorAll("#cells [data-key]")].map(
          (each) => [each.dataset.key.slice(2), each.querySelector(".cell").classList[1]]))"""
    )
    assert drawn == DRAWN, f"the marks were drawn {drawn}"
    expect(mark(page, RECEPTOR).locator("rect.receptor"), "a receptor is a square").to_have_count(1)
    expect(mark(page, NEEDS).locator(".asks-ring"), "no ring said it needs him").to_have_count(1)
    expect(mark(page, STUCK).locator(".stuck-ring"), "no ring said it is stuck").to_have_count(1)
    expect(page.locator("#cells :is(.asks-ring, .stuck-ring)"), "a ring too many").to_have_count(2)
    # A mark is as large as the number of cells it talks with: four, two, one and none.
    radii = [
        float(mark(page, cell).locator(".cell").get_attribute("r") or 0)
        for cell in (BUSIEST, "TERN01", NEEDS, "HERON2")
    ]
    assert radii == sorted(radii, reverse=True), f"the marks' sizes ran {radii}"
    assert len(set(radii)) == len(radii), f"marks talking with more were no larger: {radii}"


def test_the_foot_counts_the_cells_the_pairs_and_who_needs_him(page: Page) -> None:
    expect(foot(page), "the foot miscounted the realm").to_have_text(FOOT)
    expect(page, "the tab's title didn't say who needs him").to_have_title(
        "Your Mycelium: 1 needs you"
    )
    expect(page.locator("#lines"), "the canvas miscounted its lines").to_have_attribute(
        "data-strokes", str(PAIRS + MAKINGS)
    )


def test_the_map_is_a_list_of_named_marks_with_the_keys_on_the_one_that_needs_him(
    page: Page,
) -> None:
    web = page.locator("#web")
    expect(web, "the map is no list").to_have_attribute("role", "listbox")
    expect(web, "the map has no name").to_have_attribute("aria-label", re.compile("Your cells"))
    expect(page.get_by_role("option"), "a mark is no option").to_have_count(MARKS)
    assert rested_on(page) == NEEDS, "the keys didn't take the cell that needs him"
    resting = mark(page, NEEDS).get_attribute("id") or ""
    expect(web, "the map didn't say where the keys are").to_have_attribute(
        "aria-activedescendant", resting
    )
    expect(mark(page, NEEDS), "the mark didn't say what it is").to_have_attribute(
        "aria-label", "Mend The Sails, needs you, talks with 1 cell"
    )
    expect(mark(page, RECEPTOR), "the receptor didn't say what it is").to_have_attribute(
        "aria-label", "Calls, a receptor, no cell listens"
    )


# A maker the node holds no cell for, which the map still draws, with the cell it made.
HUSK = "WREN99"
MADE_BY_A_HUSK: Record = {"key": "cell:GULL01", "started_by": HUSK, "started_by_from": "book"}


def test_a_husk_and_a_receptor_are_drawn_and_not_counted(page: Page, node: StandIn) -> None:
    node.tell("cell", changed=[MADE_BY_A_HUSK])
    at_rest(page, MARKS + 1)
    expect(mark(page, HUSK).locator(".cell.husk"), "the ended maker is no husk").to_have_count(1)
    expect(mark(page, HUSK), "the husk didn't say what it is").to_have_attribute(
        "aria-label", "A cell that has ended"
    )
    expect(foot(page), "a husk or a receptor was counted as a cell").to_have_text(FOOT)
    expect(page.locator("#lines"), "the husk's making drew no line").to_have_attribute(
        "data-strokes", str(PAIRS + MAKINGS + 1)
    )


def test_a_feeding_is_a_line_from_its_receptor_while_the_node_says_it(
    page: Page, node: StandIn
) -> None:
    lines = page.locator("#lines")
    node.tell("fed", changed=[feeding(BUSIEST)])
    expect(lines, "the feeding drew no line").to_have_attribute(
        "data-strokes", str(PAIRS + MAKINGS + 1), timeout=SOON_MS
    )
    expect(mark(page, RECEPTOR), "the receptor didn't count whom it fed").to_have_attribute(
        "aria-label", "Calls, a receptor, talks with 1 cell"
    )
    node.tell("fed", gone=[f"fed:{RECEPTOR}~{BUSIEST}"])
    expect(lines, "the feeding's line outlived it").to_have_attribute(
        "data-strokes", str(PAIRS + MAKINGS), timeout=SOON_MS
    )


# How long a feeding's line is drawn, as the node serves one (model.ts's FED_SHOWN_MS), and
# how long before that a case says one, so a loaded builder has time to draw it first.
FED_SHOWN_S = 600
FED_LEFT_S = 12


def test_a_feedings_line_goes_ten_minutes_after_it_was_said_with_nothing_told(
    page: Page, node: StandIn
) -> None:
    lines = page.locator("#lines")
    node.tell("fed", changed=[feeding(BUSIEST, FED_SHOWN_S - FED_LEFT_S)])
    expect(lines, "a feeding said minutes ago drew no line").to_have_attribute(
        "data-strokes", str(PAIRS + MAKINGS + 1), timeout=SOON_MS
    )
    # The node says nothing more: the page lets the line go when its ten minutes end.
    expect(lines, "the feeding's line outlived its ten minutes").to_have_attribute(
        "data-strokes", str(PAIRS + MAKINGS), timeout=SOON_MS + FED_LEFT_S * 1000
    )


# The canvas's own pixels, copied once so the page's canvas is never read back, and what they
# hold: `inked` says whether any ink was painted in a box of the window's CSS px, and `ink`
# the strongest pixel there as red, green, blue and how solid. What a case reads through
# these is what was painted, never what the page says it painted.
PAINTED = """const canvas = document.querySelector("#lines");
const ground = canvas.getBoundingClientRect();
const scale = canvas.width / ground.width;
const copy = document.createElement("canvas");
[copy.width, copy.height] = [canvas.width, canvas.height];
const pen = copy.getContext("2d", { willReadFrequently: true });
pen.drawImage(canvas, 0, 0);
const pixels = pen.getImageData(0, 0, copy.width, copy.height).data;
const ink = (left, top, width, height) => {
  const x0 = Math.floor((left - ground.left) * scale);
  const y0 = Math.floor((top - ground.top) * scale);
  const [x1, y1] = [x0 + Math.ceil(width * scale), y0 + Math.ceil(height * scale)];
  let strongest = [0, 0, 0, 0];
  for (let y = Math.max(0, y0); y < Math.min(copy.height, y1); y += 1) {
    for (let x = Math.max(0, x0); x < Math.min(copy.width, x1); x += 1) {
      const at = (y * copy.width + x) * 4;
      if (pixels[at + 3] > strongest[3]) {
        strongest = [...pixels.slice(at, at + 4)];
      }
    }
  }
  return strongest;
};
const inked = (...box) => ink(...box)[3] > 0;"""
# What the map says and paints of its names and lines: each name said, each two names lying
# over each other by more than a px each way, each name the canvas painted ink under, and of
# the lines the canvas says it drew, how many it painted no ink along.
NAMES_AND_LINES = f"""() => {{
  {PAINTED}
  const names = [...document.querySelectorAll("#names text")].map((each) => ({{
    words: each.dataset.name ?? each.textContent,
    box: each.getBoundingClientRect(),
  }}));
  const over = [];
  for (const [at, one] of names.entries()) {{
    for (const other of names.slice(at + 1)) {{
      const across =
        Math.min(one.box.right, other.box.right) - Math.max(one.box.left, other.box.left);
      const down =
        Math.min(one.box.bottom, other.box.bottom) - Math.max(one.box.top, other.box.top);
      if (across > 1 && down > 1) {{
        over.push(`${{one.words}} over ${{other.words}}`);
      }}
    }}
  }}
  const said = canvas.lines();
  const unpainted = said.filter((line) => {{
    const middle = line[Math.floor(line.length / 2)];
    return !inked(middle.x - 2, middle.y - 2, 4, 4);
  }});
  return {{
    said: names.map((each) => each.words),
    over,
    under: names
      .filter(({{ box }}) => inked(box.left, box.top, box.width, box.height))
      .map((each) => each.words),
    lines: said.length,
    unpainted: unpainted.length,
  }};
}}"""


# The most names a desk's window says at rest: the cell the keys are on, each of the five
# that need him or are stuck, and the eight busiest others; a phone says three. And the
# fewest: a desk says one beside the keys' own, since a day's realm leaves one that needs
# him a clear place by its mark or a hair's reach off it; a phone, which stands no name off
# its mark, may say the keys' own alone.
MOST_NAMES = {DESK_SIZE[0]: 14, PHONE_SIZE[0]: 3}
FEWEST_NAMES = {DESK_SIZE[0]: 2, PHONE_SIZE[0]: 1}


@pytest.mark.parametrize("size", SIZES)
def test_a_days_names_lie_over_no_other_name_and_no_line(
    browser: Browser, day_served: Served, size: tuple[int, int]
) -> None:
    with visiting(browser, home(day_served), size) as tab:
        tab.first(lambda page: drawn_whole(page, DAY_MARKS))
        cursor = rested_on(tab.page)
        found = tab.page.evaluate(NAMES_AND_LINES)
        assert cursor in found["said"], f"the cell the keys are on, {cursor}, wasn't named"
        names = [each for each in found["said"] if each.startswith("C")]
        fewest, most = FEWEST_NAMES[size[0]], MOST_NAMES[size[0]]
        assert fewest <= len(names) <= most, f"the map said {len(names)} names: {names}"
        assert found["over"] == [], f"names lie over each other: {found['over']}"
        assert found["under"] == [], f"ink was painted under the names {found['under']}"


# His desk's two windows, where the map failed him on 12 December 2026, the narrowest
# window that is a desk's, where its hairs ran longest, and a phone's.
NARROWEST = (1024, 700)
FLEET_SIZES = [(1728, 1000), (1280, 800), NARROWEST, PHONE_SIZE]
# How many of the fleet's nine that need him each desk's window says in words at the least,
# the keys' own among them: the rest are said by their rings. Measured on the one picture
# each window lays out of the fleet as told, so a count under it is a name lost to a change.
FLEET_WORDED = {1728: 9, 1280: 9, 1024: 7}
# The most characters a name at rest says, and the most the name the keys are on does; and
# a cell of the fleet that has said nothing, in open ground, whose name is between the two.
SHORT_NAME = 28
WHOLE_NAME = 64
LONG_NAMED = "F0076"
# How far past the ground a name's ink may reach: the room layout.ts's groundOf leaves round
# a name's box, and a px of a letter's own overhang. The ground's edges on a phone, the
# width under which a page is one, and how far round the head's words no name may stand,
# beside them and under them (layout.ts's groundOf and keepOf, page.ts). And the longest a
# hair from a mark to its name may run, in px (hairs.ts's HAIR_MOST).
NAME_EDGE = 8
PHONE_EDGE = 12
HAIR_MOST = 120
PHONE_UNDER = 640
HEAD_BESIDE = 30
HEAD_UNDER = 14
# What the map says of its names and marks: each name by its cell, its words without what
# follows them, the box of its ink and how it is drawn; each mark's box, and which wear the
# ring of one that needs him; each hair from a mark to a name stood off it, by its two ends,
# and whether it takes the pointer; where the ink of the head's words ends; and the page's
# width and the window's height.
NAMES_READ = """() => {
  const box = (each) => {
    const edges = each.getBoundingClientRect();
    return [edges.left, edges.top, edges.right, edges.bottom];
  };
  const ink = (found) => {
    const range = document.createRange();
    range.selectNodeContents(document.querySelector(found));
    return box(range);
  };
  const head = [ink("#title"), ink(".purpose")];
  return {
    names: [...document.querySelectorAll("#names text[data-name]")].map((each) => ({
      cell: each.dataset.name,
      words: each.firstChild.textContent,
      box: box(each),
      quiet: each.classList.contains("minor"),
      here: each.classList.contains("here"),
    })),
    marks: Object.fromEntries([...document.querySelectorAll("#cells [data-key]")].map((each) =>
      [each.dataset.key.slice(2), box(each.querySelector(".cell"))])),
    ringed: [...document.querySelectorAll("#cells [data-key]:has(.asks-ring)")]
      .map((each) => each.dataset.key.slice(2)),
    hairs: [...document.querySelectorAll("#names .hair")].map((each) => {
      const to = each.getScreenCTM();
      const [x1, y1, x2, y2] = ["x1", "y1", "x2", "y2"].map((end) => each[end].baseVal.value);
      const under = each.previousElementSibling;
      return {
        ends: [to.a * x1 + to.e, to.d * y1 + to.f, to.a * x2 + to.e, to.d * y2 + to.f],
        pressed: getComputedStyle(each).pointerEvents !== "none",
        bare: !(under?.matches(".hair-ground") &&
          under.x1.baseVal.value === x1 && under.y2.baseVal.value === y2 &&
          Number.parseFloat(getComputedStyle(under).strokeWidth) >
            3 * Number.parseFloat(getComputedStyle(each).strokeWidth)),
      };
    }),
    head: [Math.max(head[0][2], head[1][2]), head[1][3]],
    ground: [document.querySelector(".page").clientWidth,
      document.documentElement.clientHeight],
  };
}"""

type Box = list[float]


@dataclass(frozen=True)
class Name:
    """A name as the map drew it: whose, its words, the box of its ink and how it is drawn."""

    cell: str
    words: str
    box: Box
    quiet: bool
    here: bool


@dataclass(frozen=True)
class Names:
    """What the map drew of its names, with what a name may not lie over or leave."""

    names: list[Name]
    marks: dict[str, Box]
    ringed: list[str]
    hairs: list[Box]
    pressed: int
    bare: int
    head: tuple[float, float]
    ground: tuple[float, float]

    @property
    def phone(self) -> bool:
        """Say whether the page is a phone's, as page.ts judges it by its width."""
        return self.ground[0] < PHONE_UNDER

    @property
    def quiet(self) -> list[Name]:
        """Give the names of the busiest others, drawn quietly."""
        return [each for each in self.names if each.quiet]


def names_read(page: Page) -> Names:
    """Read the map's names and marks as it drew them."""
    found = page.evaluate(NAMES_READ)
    return Names(
        [Name(**each) for each in found["names"]],
        found["marks"],
        found["ringed"],
        [each["ends"] for each in found["hairs"]],
        sum(each["pressed"] for each in found["hairs"]),
        sum(each["bare"] for each in found["hairs"]),
        tuple(found["head"]),
        tuple(found["ground"]),
    )


def meet(one: Box, other: Box) -> bool:
    """Say whether two boxes lie over each other by more than a px each way."""
    across = min(one[2], other[2]) - max(one[0], other[0])
    down = min(one[3], other[3]) - max(one[1], other[1])
    return across > 1 and down > 1


def off_the_ground(name: Name, found: Names) -> list[str]:
    """Say each way `name` leaves the ground the map keeps, or runs under the head's words."""
    width, height = found.ground
    edge = PHONE_EDGE if found.phone else EDGE
    right, bottom = found.head
    box, astray = name.box, []
    if box[0] < edge - NAME_EDGE or box[2] > width - edge + NAME_EDGE:
        astray.append(f"{name.words} leaves the ground sideways: {box}")
    if box[3] > height - FOOT_ROOM + NAME_EDGE or box[1] < 0:
        astray.append(f"{name.words} leaves the ground: {box}")
    # The head keeps the corner its ink takes at a desk, and the whole of a phone's top.
    beside = found.phone or box[0] < right + HEAD_BESIDE - NAME_EDGE
    if box[1] < bottom + HEAD_UNDER - NAME_EDGE and beside:
        astray.append(f"{name.words} runs under the head's words: {box}")
    if box[1] < HEAD - NAME_EDGE:
        astray.append(f"{name.words} runs under the mark's line: {box}")
    return astray


def hairs_cross(one: Box, other: Box) -> bool:
    """Say whether two straight lines, each by its two ends, cross or touch."""

    def side(line: Box, at: list[float]) -> float:
        return (line[2] - line[0]) * (at[1] - line[1]) - (line[3] - line[1]) * (at[0] - line[0])

    apart = side(one, other[:2]) * side(one, other[2:]) > 0
    return not apart and side(other, one[:2]) * side(other, one[2:]) <= 0


def hairs_astray(found: Names) -> list[str]:
    """Say each hair of `found` that isn't what a hair is held to.

    A hair runs from a mark to its name stood off it: no longer than the eye follows home,
    through the ink of no name, across no other hair, taking no press meant for what lies
    under it, and over a wider line of the ground's colour, so it is told from the web's
    lines where it crosses them.
    """
    astray = [
        f"a hair runs {math.dist(hair[:2], hair[2:]):.0f} px, from {hair[:2]} to {hair[2:]}"
        for hair in found.hairs
        if math.dist(hair[:2], hair[2:]) > HAIR_MOST
    ]
    astray += [
        f"the hair from {hair[:2]} to {hair[2:]} runs through {name.words}"
        for hair in found.hairs
        for name in found.names
        if crosses(hair[:2], hair[2:], name.box)
    ]
    astray += [
        f"the hairs from {one[:2]} and from {other[:2]} cross"
        for at, one in enumerate(found.hairs)
        for other in found.hairs[at + 1 :]
        if hairs_cross(one, other)
    ]
    if found.pressed:
        astray.append(f"{found.pressed} hairs take the pointer")
    if found.bare:
        astray.append(f"{found.bare} hairs lie bare on the lines they cross")
    return astray


def names_astray(page: Page) -> tuple[Names, list[str]]:
    """Read the fleet's names as drawn, and say each that lies where no name may.

    Judged from outside, on what is drawn: none lies across the straight line between two
    marks whose pair is one of the fleet's strong ones, or over a mark, but the name the
    keys are on, which is said by its mark where it has no clear place; no two meet; none
    leaves the ground the map keeps, runs under the head's words or is cut by the window's
    edge; and each hair is what a hair is held to (hairs_astray). A name that needs him and
    has no clear place is laid over lines and over no mark, so only a quiet one is held off
    them: what is wrong says the picture, which every load of the fleet lays out the same.
    """
    found = names_read(page)
    places = placed(page)
    strong = fleet_strong()
    astray: list[str] = []
    for name in found.names:
        box = name.box
        inner = [box[0] + 1, box[1] + 1, box[2] - 1, box[3] - 1]
        over = [ends for ends in strong if crosses(places[ends[0]], places[ends[1]], inner)]
        under = [cell for cell, mark_box in found.marks.items() if meet(box, mark_box)]
        if (under or (over and name.quiet)) and not name.here:
            astray.append(f"{name.words} lies over {len(over)} heavy lines and the marks {under}")
        astray.extend(off_the_ground(name, found))
    for at, one in enumerate(found.names):
        astray.extend(
            f"{one.words} meets {other.words}"
            for other in found.names[at + 1 :]
            if meet(one.box, other.box)
        )
    astray.extend(hairs_astray(found))
    return found, [f"{each} ({fleet_picture(page)})" for each in astray]


# Joel, 12 December 2026, of the map on his own fleet: "text hides most of the network".
# Seventeen names of 40 to 75 characters lay whole across the web's dense middle.
@pytest.mark.parametrize("size", FLEET_SIZES)
def test_a_fleets_names_are_short_and_lie_over_no_heavy_line_no_mark_and_no_other_name(
    browser: Browser, fleet_served: Served, size: tuple[int, int]
) -> None:
    with visiting_the_fleet(browser, fleet_served, size) as tab:
        cursor = rested_on(tab.page)
        found, astray = names_astray(tab.page)
        assert astray == [], f"at {size} names lie where none may: {astray}"
        own = [each for each in found.names if each.here]
        assert [each.cell for each in own] == [cursor], f"the keys' own name: {own}"
        rest = [each for each in found.names if not each.here]
        long = [each.words for each in rest if len(each.words) > SHORT_NAME]
        assert long == [], f"names at rest say more than {SHORT_NAME} characters: {long}"
        whole = fleet_names()[cursor]
        said = own[0].words
        assert said == whole or (said.endswith("...") and whole.startswith(said[:-3])), (
            f"the name the keys are on, {whole}, reads {said}"
        )
        if size == PHONE_SIZE:
            assert len(found.names) <= MOST_NAMES[size[0]], f"a phone said {found.names}"
            assert said.endswith("..."), f"a phone has no room for the whole of {said}"
            return
        short = [each.words for each in rest if each.words.endswith("...")]
        assert short, f"no name was cut, proving nothing: {[each.words for each in rest]}"
        # Each that needs him is said in words, laid over the web's lines where no place
        # is clear and over no mark, which names_astray would say: by its ring only for want.
        needing = fleet_needs()
        worded = {each.cell for each in found.names if not each.quiet}
        assert worded <= needing, f"{worded - needing} are said as needing him and don't"
        assert len(worded) >= FLEET_WORDED[size[0]], (
            f"only {sorted(worded)} of the nine that need him are said in words"
        )
        assert set(found.ringed) == needing, (
            f"the cells that need him are {needing}, and those ringed {found.ringed}"
        )
        assert len(found.hairs) < len(found.names), "every name stands off its mark"
        pointed_at_says_more_than_a_name_at_rest(tab.page)
        pointed_at_says_its_whole_name(tab.page)


# On a real fleet at 1024 by 700 hairs of 350 to 450 px ran from marks at the web's edge
# across the whole web, through the words of other names and over each other.
# The pointer rests on each cell that needs him in turn, so its own name is placed among
# those that stand, as it is when the keys walk.
def test_a_fleets_hairs_are_short_and_cross_nothing_said_at_the_narrowest_desk(
    browser: Browser, fleet_served: Served
) -> None:
    with visiting_the_fleet(browser, fleet_served, NARROWEST) as tab:
        page = tab.page
        hairs = 0
        for cell in sorted(fleet_needs()):
            page.mouse.move(*placed(page)[cell])
            expect(
                mark(page, cell), f"the pointer didn't take the keys to {cell}"
            ).to_have_attribute("data-here", "")
            found, astray = names_astray(page)
            assert astray == [], f"with the keys on {cell}: {astray}"
            own = [each.cell for each in found.names if each.here]
            assert own == [cell], f"the keys' own name on {cell} reads {own}"
            hairs += len(found.hairs)
        assert hairs > 0, f"no name stood on a hair, so none was held ({fleet_picture(page)})"


# How each name on the map is set: whose it is, its words, what follows them, how heavy and
# how large its letters are drawn and in what ink; and the inks the page sets its words, its
# quiet words and the name the keys are on in, each as the browser resolves it.
NAMES_SET = """() => {
  const probe = document.createElement("span");
  document.body.append(probe);
  const inks = Object.fromEntries(["text", "muted", "tint-words"].map((ink) => {
    probe.style.color = `var(--${ink})`;
    return [ink, getComputedStyle(probe).color];
  }));
  probe.remove();
  const names = [...document.querySelectorAll("#names text[data-name]")].map((each) => {
    const set = getComputedStyle(each);
    return {
      cell: each.dataset.name,
      words: each.firstChild.textContent,
      note: [...each.querySelectorAll("tspan")].map((part) => part.textContent).join(" "),
      here: each.classList.contains("here"),
      weight: Number(set.fontWeight),
      size: Number.parseFloat(set.fontSize),
      ink: set.fill,
    };
  });
  return { names, inks };
}"""
# The weight every name at rest is set in, and a name cut to one word and an ellipsis.
LIGHT = 400
ONE_WORD = re.compile(r"\S+\.\.\.")


def names_set_faults(page: Page) -> tuple[list[Reading], list[str]]:
    """Read how the map's names are set, and say each that isn't marks first, words light.

    A name at rest is set light, says no note and at least two words, in the page's full ink
    where its cell needs him and the softer where it doesn't; the name the keys are on is the
    one set heavier and larger than the rest, in the page's colour.
    """
    read = page.evaluate(NAMES_SET)
    names: list[Reading] = read["names"]
    inks: dict[str, str] = read["inks"]
    needing = fleet_needs()
    faults = []
    for name in names:
        said = f"{name['words']} ({name['cell']})"
        if name["here"]:
            if name["weight"] <= LIGHT or name["ink"] != inks["tint-words"]:
                faults.append(f"the keys' own, {said}, is set {name['weight']} in {name['ink']}")
            continue
        if name["note"]:
            faults.append(f'{said} at rest says "{name["note"]}"')
        if name["weight"] != LIGHT:
            faults.append(f"{said} at rest is set in a weight of {name['weight']}")
        if ONE_WORD.fullmatch(str(name["words"])):
            faults.append(f"{said} at rest is one word and an ellipsis")
        wanted = inks["text" if name["cell"] in needing else "muted"]
        if name["ink"] != wanted:
            faults.append(f"{said} at rest is in {name['ink']}, not {wanted}")
    sizes = {name["size"] for name in names if not name["here"]}
    if len(sizes) > 1:
        faults.append(f"names at rest are set in {len(sizes)} sizes: {sorted(sizes)}")
    return names, faults


# Joel, of the map on his laptop: "still has text overtaking the map, i can barely see the
# nodes". Nine names stood bold, each with "needs you" after it, some cut to one word.
@pytest.mark.parametrize("size", [(1728, 1000), NARROWEST])
def test_a_fleets_names_at_rest_are_light_and_say_no_note_and_only_the_keys_own_is_strong(
    browser: Browser, fleet_served: Served, size: tuple[int, int]
) -> None:
    with visiting_the_fleet(browser, fleet_served, size) as tab:
        page = tab.page
        rested_on(page)
        names, faults = names_set_faults(page)
        assert faults == [], f"at the whole web: {faults} ({fleet_picture(page)})"
        needing = fleet_needs()
        rest = [each for each in names if not each["here"]]
        assert any(each["cell"] in needing for each in rest), (
            f"no cell that needs him is named at rest, proving nothing: {names}"
        )
        own = [each for each in names if each["here"]]
        assert [each["note"] for each in own] == ["needs you"], (
            f"the keys' own name, on a cell that needs him, says {own}"
        )
        # At the closest the busiest others are named too, as light and in the softer ink.
        page.locator("#web").focus()
        for times in (*STEPS, "5.06", CLOSEST):
            page.keyboard.press("+")
            closer(page, times)
        names, faults = names_set_faults(page)
        assert faults == [], f"{CLOSEST} times in: {faults} ({fleet_picture(page)})"
        quiet = [each for each in names if not each["here"] and each["cell"] not in needing]
        assert quiet, f"no quiet name stands {CLOSEST} times in, proving nothing: {names}"


# The fleet's cases judge where names stand, which hangs on where every mark was laid: a
# fleet read by the day's own clock was laid out a little otherwise at each load, so a case
# that failed could not be made again, and one name was let lie over the web to allow for it.
def test_the_fleet_as_told_is_laid_out_the_same_at_every_load(
    browser: Browser, fleet_served: Served
) -> None:
    laid = []
    for _ in range(3):
        with visiting_the_fleet(browser, fleet_served, NARROWEST) as tab:
            laid.append((placed(tab.page), tab.page.evaluate(NAMES_PLACED)))
    assert laid[1] == laid[0], "a second load laid the fleet's marks or names out otherwise"
    assert laid[2] == laid[0], "a third load laid the fleet's marks or names out otherwise"


def pointed_at_says_its_whole_name(page: Page) -> None:
    """Rest the pointer on a cell in open ground with a long name, which is then said whole.

    Where the whole web leaves the whole of it no clear place, it is the longest cut that
    has one, and whole once the view is close enough for the ground to hold it.
    """
    mark(page, LONG_NAMED).hover()
    name = page.locator(f'#names [data-name="{LONG_NAMED}"]')
    expect(name, "the pointer's name didn't take the page's ink").to_have_class(
        re.compile(r"\bhere\b")
    )
    whole = fleet_names()[LONG_NAMED]
    assert SHORT_NAME < len(whole) <= WHOLE_NAME, f"{whole} proves no whole long name"
    words = "(each) => each.firstChild.textContent"
    said = str(name.evaluate(words))
    assert said == whole or whole.startswith(said.removesuffix("...")), (
        f"the name the pointer is on, {whole}, reads {said}"
    )
    _, astray = names_astray(page)
    assert astray == [], f"with the pointer on a cell, names lie where none may: {astray}"
    page.locator("#web").focus()
    for times in STEPS:
        if str(name.evaluate(words)) != whole:
            page.keyboard.press("+")
            closer(page, times)
    assert str(name.evaluate(words)) == whole, (
        f"{STEPS[-1]} times in, {whole} still reads {name.evaluate(words)}"
    )


def pointed_at_says_more_than_a_name_at_rest(page: Page) -> None:
    """Rest the pointer on cells in open ground until one says more than a name at rest does.

    A cell that talks with no one stands in the ground the web leaves open, and is named
    only while the keys or the pointer are on it: somewhere there the ground holds a longer
    cut than a name at rest is given, which shows the pointer's name is tried longer.
    """
    names = fleet_names()
    talking = {end for tie in fleet()["tie"] for end in str(tie["key"])[len("tie:") :].split("~")}
    alone = [cell for cell in names if cell not in talking and len(names[cell]) > SHORT_NAME]
    said: dict[str, str] = {}
    for cell in alone:
        mark(page, cell).hover()
        name = page.locator(f'#names [data-name="{cell}"]')
        expect(name, f"the pointer on {cell} said no name").to_have_class(re.compile(r"\bhere\b"))
        said[cell] = str(name.evaluate("(each) => each.firstChild.textContent"))
        if len(said[cell]) > SHORT_NAME:
            break
    assert any(len(each) > SHORT_NAME for each in said.values()), (
        f"no name the pointer was on said more than one at rest does: {said}"
    )


def test_the_canvas_paints_each_line_it_says_it_drew(browser: Browser, day_served: Served) -> None:
    with visiting(browser, home(day_served)) as tab:
        tab.first(lambda page: drawn_whole(page, DAY_MARKS))
        page = tab.page
        lines = lines_of(grown(DAY_CELLS, DAY_PAIRS))
        expect(page.locator("#lines"), "the canvas miscounted its lines").to_have_attribute(
            "data-strokes", str(lines)
        )
        found = page.evaluate(NAMES_AND_LINES)
        # A line knocked out round a name is said as two, so it says at least one for each.
        assert found["lines"] >= lines, f"the canvas said {found['lines']} lines of {lines}"
        assert found["unpainted"] == 0, f"{found['unpainted']} lines said were never painted"


# A cell that turns to its work, which fills its mark where it was hollow and moves nothing,
# and one that comes to need him.
WORKING: Record = {"key": "cell:TERN03", "standing": "moving", "doing": "Count the cleats"}
ASKING: Record = {"key": "cell:GULL01", "standing": "needs-you", "asks": "Which paint?"}
# Each mark's own element marked as drawn, and each no longer so marked, so a later look
# can say which marks a reading or a resize made again where it could have kept them.
MARKED = """() => {
  for (const each of document.querySelectorAll("#cells [data-key]")) {
    each.kept = true;
  }
}"""
KEPT = """() => [...document.querySelectorAll("#cells [data-key]")]
  .filter((each) => each.kept !== true).map((each) => each.dataset.key)"""


def test_a_reading_that_moves_no_shape_leaves_every_mark_and_name_where_it_was(
    page: Page, node: StandIn
) -> None:
    page.evaluate("() => document.fonts.ready.then(() => true)")
    page.evaluate(MARKED)
    marks, names = placed(page), page.evaluate(NAMES_PLACED)
    node.tell("cell", changed=[WORKING])
    expect(mark(page, "TERN03").locator(".cell"), "the reading was never drawn").to_have_class(
        re.compile(r"\bmoving\b"), timeout=SOON_MS
    )
    assert moved(marks, placed(page)) == {}, "a reading that moved no shape moved marks"
    assert page.evaluate(NAMES_PLACED) == names, "a reading that moved no shape moved names"
    assert page.evaluate(KEPT) == [], "a reading made marks again that it could have kept"


# The page's three inks as the canvas paints them, and `inkOf`, the one nearest a colour:
# talk's green, the page's tint for the ties of the cell the keys are on, and a making's gold.
INKS = """const probe = new OffscreenCanvas(1, 1).getContext("2d", { willReadFrequently: true });
const inks = ["talk", "tint", "gold"].map((name) => {
  probe.clearRect(0, 0, 1, 1);
  probe.fillStyle = getComputedStyle(document.querySelector(`.ink-${name}`)).color;
  probe.fillRect(0, 0, 1, 1);
  return [name, ...probe.getImageData(0, 0, 1, 1).data.slice(0, 3)];
});
const inkOf = (red, green, blue) =>
  inks.reduce((near, each) =>
    Math.hypot(each[1] - red, each[2] - green, each[3] - blue) <
    Math.hypot(near[1] - red, near[2] - green, near[3] - blue) ? each : near)[0];"""
# How strong and in which ink the line between two cells is painted, read off the canvas
# where the straight line between their marks is midway: the ink nearest the strongest
# pixel there, and how solid that pixel is, from 0 to 255.
LINE_INK = f"""([one, other]) => {{
  {PAINTED}
  {INKS}
  const middle = (cell) => {{
    const box = document.querySelector(`#cells [data-key="c:${{cell}}"]`).getBoundingClientRect();
    return [box.left + box.width / 2, box.top + box.height / 2];
  }};
  const [[ax, ay], [bx, by]] = [middle(one), middle(other)];
  const [red, green, blue, solid] = ink((ax + bx) / 2 - 3, (ay + by) / 2 - 3, 6, 6);
  return {{ ink: inkOf(red, green, blue), solid }};
}}"""
# How solid a line must be painted to count as fresh and strong, and the most a faint one is.
STRONG = 200
FAINT = 120


def test_a_tie_heard_again_changes_only_its_line(page: Page, node: StandIn) -> None:
    marks = placed(page)
    pair = [BUSIEST, "GULL01"]
    was = page.evaluate(LINE_INK, pair)
    assert was["ink"] == "talk", f"an old tie was painted in {was}"
    assert 0 < was["solid"] < FAINT, f"a tie heard weeks ago was painted as strong as {was}"
    heard = {"key": "tie:GULL01~SKIFF1", "heard": now_ms(), "hour": [30, 20], "strength": 40}
    node.tell("tie", changed=[heard])
    page.wait_for_function(
        f"(pair) => ({LINE_INK})(pair).solid >= {STRONG}", arg=pair, timeout=SOON_MS
    )
    assert moved(marks, placed(page)) == {}, "a tie heard again moved marks"
    expect(page.locator("#lines"), "a tie heard again drew a line more").to_have_attribute(
        "data-strokes", str(PAIRS + MAKINGS)
    )


# The room the map is drawn in: the page's own width, which keeps a scrollbar's gutter and so
# is narrower than the window, and the window's height.
GROUND = """() => [document.querySelector(".page").clientWidth,
  document.documentElement.clientHeight]"""


# A cell that comes once the map is drawn, which talks with the busiest cell.
COMER = "WREN01"
# The window's edges no mark may pass, as layout.ts's groundOf holds them at a desk: 30 px
# each side, 58 at its top and 56 at its foot.
EDGE, HEAD, FOOT_ROOM = 30, 58, 56


def comes(node: StandIn, cell: str = COMER) -> None:
    """Have `cell` come to the realm, talking with the busiest cell, its tie told first.

    A tie whose end the map doesn't hold draws nothing, so told first it arrives with its
    cell however the readings fall, and the cell is settled by its talk.
    """
    tie = {"key": f"tie:{BUSIEST}~{cell}", "heard": now_ms(), "hour": [3, 2], "strength": 6}
    node.tell("tie", changed=[tie])
    came: Record = {
        "key": f"cell:{cell}",
        "name": cell,
        "type": "session",
        "machine": "kestrel",
        "title": "Trim the Lamps",
        "standing": "moving",
        "since": "2026-11-16T11:00:00Z",
    }
    node.tell("cell", changed=[came])


def test_a_cell_that_comes_is_settled_alone_and_the_rest_keep_their_places(
    page: Page, node: StandIn
) -> None:
    marks = placed(page)
    comes(node)
    at_rest(page, MARKS + 1)
    after = placed(page)
    assert moved(marks, after) == {}, "a cell that came moved the marks already placed"
    x, y = after[COMER]
    width, height = page.evaluate(GROUND)
    assert EDGE <= x <= width - EDGE, f"the cell that came was set off the ground at {x}"
    assert HEAD <= y <= height - FOOT_ROOM, f"the cell that came was set off the ground at {y}"
    expect(foot(page), "the cell that came wasn't counted").to_contain_text(
        "8 cells · 6 pairs talking"
    )
    expect(mark(page, COMER), "the cell that came didn't say its talk").to_have_attribute(
        "aria-label", "Trim the Lamps, at work, talks with 1 cell"
    )


def test_a_cell_that_goes_is_taken_out_and_the_rest_keep_their_places(
    page: Page, node: StandIn
) -> None:
    marks = placed(page)
    node.tell("cell", gone=[f"cell:{STUCK}"])
    at_rest(page, MARKS - 1)
    expect(mark(page, STUCK), "the cell that went kept its mark").to_have_count(0)
    assert moved(marks, placed(page)) == {}, "a cell that went moved the marks that stayed"
    expect(foot(page), "the cell that went was still counted").to_contain_text(
        "6 cells · 4 pairs talking"
    )
    expect(mark(page, BUSIEST), "the busiest still counted the one gone").to_have_attribute(
        "aria-label", "Rig The Skiff, at work, talks with 3 cells"
    )


def test_a_cell_that_goes_while_it_is_open_shuts_and_frees_the_address(
    browser: Browser, served: Served, node: StandIn
) -> None:
    with visiting(browser, home(served, f"#cell={STUCK}")) as tab:
        page = tab.page
        expect(page.locator("#opened"), "the address opened no cell").to_be_visible(timeout=SOON_MS)
        node.tell("cell", gone=[f"cell:{STUCK}"])
        at_rest(page, MARKS - 1)
        expect(page.locator("#opened"), "the gone cell's outline still hung").to_be_hidden()
        expect(page.locator("#web"), "the map was still in on it").not_to_have_attribute(
            "data-within", re.compile(".")
        )
        expect(page, "the address still named the gone cell").to_have_url(re.compile("/mycelium/$"))
        expect(page.locator("#cells [data-here]"), "the keys held a gone cell").to_have_count(0)


# A window a desk's is narrowed to, still wider than a phone's.
NARROWED = (1100, 700)


def share(place: list[float], ground: list[int]) -> tuple[float, float]:
    """Give the share of the ground's width and height `place` lies at in a room of `ground`."""
    x, y = place
    width, height = ground
    return (x - EDGE) / (width - 2 * EDGE), (y - HEAD) / (height - HEAD - FOOT_ROOM)


# The marks the head's words hold down: no mark may lie under them, so one whose share of
# the ground would put it there stands at the edge of their room instead, 26 px under the
# sentence (layout.ts's keepOf), and keeps only its share across.
HELD_DOWN = """() => {
  const edge = document.querySelector(".purpose").getBoundingClientRect().bottom + 26;
  return [...document.querySelectorAll("#cells [data-key]")]
    .filter((each) => Math.abs(each.querySelector(".cell").getBoundingClientRect().top - edge) < 2)
    .map((each) => each.dataset.key.slice(2));
}"""
# How far a mark's share of the ground may differ between two windows: a hundredth of it.
SHARE_KEPT = 0.01


def test_a_window_resized_keeps_the_picture(page: Page) -> None:
    page.evaluate(MARKED)
    before, room = placed(page), page.evaluate(GROUND)
    width, height = NARROWED
    page.set_viewport_size({"width": width, "height": height})
    page.wait_for_function(
        f"""() => [...document.querySelectorAll("#cells [data-key]")].every((each) =>
          each.getBoundingClientRect().right <= {width - EDGE} + 1)""",
        timeout=SOON_MS,
    )
    at_rest(page)
    after, narrowed, held = placed(page), page.evaluate(GROUND), page.evaluate(HELD_DOWN)
    astray: dict[str, object] = {}
    for cell, place in before.items():
        was, now = share(place, room), share(after[cell], narrowed)
        down = 0 if cell in held else abs(was[1] - now[1])
        if max(abs(was[0] - now[0]), down) > SHARE_KEPT:
            astray[cell] = (was, now)
    assert astray == {}, f"a resize moved these off their share of the ground: {astray}"
    assert len(held) < len(before), "every mark was held down by the head, proving no share"
    assert page.evaluate(KEPT) == [], "a resize made the marks again"
    canvas = page.evaluate("() => document.querySelector('#lines').getBoundingClientRect().width")
    assert canvas == narrowed[0], f"the canvas kept {canvas} px of a {narrowed[0]} px page"


# A receptor's square, as wide as it is drawn, with the radius of a cell's mark beside it.
SQUARE = """([receptor, cell]) => {
  const mark = (of) => document.querySelector(`#cells [data-key="c:${of}"]`);
  return [Number(mark(receptor).querySelector("rect").getAttribute("width")),
    Number(mark(cell).querySelector(".cell").getAttribute("r"))];
}"""
# How wide a receptor's square is for each px of its radius, and that radius at a desk and on
# a phone (stage.ts, web.ts's radiusOf).
SQUARE_SIDE = 1.7
RECEPTOR_R = {DESK_SIZE[0]: 4, PHONE_SIZE[0]: 2.6}


def test_a_receptors_square_is_a_phones_size_once_its_window_is_and_a_desks_again(
    page: Page,
) -> None:
    _, radius = page.evaluate(SQUARE, [RECEPTOR, BUSIEST])
    for size in (PHONE_SIZE, DESK_SIZE):
        page.set_viewport_size({"width": size[0], "height": size[1]})
        # The window is taken up a frame later: a cell's mark, drawn at another size, shows it.
        page.wait_for_function(
            f"""(was) => ({SQUARE})({json.dumps([RECEPTOR, BUSIEST])})[1] !== was""",
            arg=radius,
            timeout=SOON_MS,
        )
        at_rest(page)
        side, radius = page.evaluate(SQUARE, [RECEPTOR, BUSIEST])
        due = RECEPTOR_R[size[0]] * SQUARE_SIDE
        assert abs(side - due) < STEP_WITHIN, (
            f"in a window {size[0]} px wide a receptor's square is {side} px wide, not {due}"
        )


def test_a_reload_lays_the_same_record_out_to_the_same_picture(page: Page) -> None:
    before = placed(page)
    page.reload()
    at_rest(page)
    assert moved(before, placed(page)) == {}, "a reload laid the same record out otherwise"


# The way each key that walks goes, across and down, and how the foot says a way with
# nothing along it (walk.ts).
WAYS = {
    "ArrowRight": [1, 0],
    "ArrowLeft": [-1, 0],
    "ArrowUp": [0, -1],
    "ArrowDown": [0, 1],
    "l": [1, 0],
    "h": [-1, 0],
    "k": [0, -1],
    "j": [0, 1],
}
WAY_WORDS = {
    (1, 0): "to the right of",
    (-1, 0): "to the left of",
    (0, -1): "above",
    (0, 1): "below",
}
# The mark a step should land on from the one the keys rest on, by the rule the skill's
# map.js holds a walked picture to: of the marks the keys reach whose middle lies within 45
# degrees of the way, the one least far along it, and none where none lies there. With a
# cell open those are the marks it holds, as the page says them (data-within), which the
# case on what is in sight holds to what a person can see. Read from where the marks are
# drawn, apart from walk.ts, which decides the same for the page.
NEAREST = """([dx, dy]) => {
  const middle = (each) => {
    const box = each.getBoundingClientRect();
    return [box.left + box.width / 2, box.top + box.height / 2];
  };
  const from = middle(document.querySelector("#cells [data-here]"));
  const within = document.querySelector("#web").dataset.within;
  let [pick, along] = [null, Number.POSITIVE_INFINITY];
  for (const each of document.querySelectorAll("#cells [data-key]:not([data-here], .recedes)")) {
    if (within !== undefined && each.dataset.within !== within) {
      continue;
    }
    const [x, y] = middle(each);
    const [across, down] = [x - from[0], y - from[1]];
    const far = across * dx + down * dy;
    if (far / Math.hypot(across, down) >= Math.cos(Math.PI / 4) - 1e-6 && far < along) {
      [pick, along] = [each.dataset.key.slice(2), far];
    }
  }
  return pick;
}"""
# The most steps a walk one way takes on a realm of a day's size before it counts as lost.
MOST_STEPS = 60


def walks(page: Page, key: str) -> list[str]:
    """Walk `key`'s way until nothing lies there, each step to the nearest mark, giving each."""
    trail: list[str] = []
    while (want := page.evaluate(NEAREST, WAYS[key])) is not None:
        page.keyboard.press(key)
        expect(
            mark(page, want), f"{key} from {here(page)} didn't land on {want}, the nearest its way"
        ).to_have_attribute("data-here", "")
        trail.append(want)
        assert len(trail) < MOST_STEPS, f"{key} walked on past {trail}"
    return trail


def stays(page: Page, key: str, name: str) -> None:
    """Press `key` where nothing lies its way from the cell called `name`: the foot says so."""
    resting = here(page)
    words = WAY_WORDS[WAYS[key][0], WAYS[key][1]]
    page.keyboard.press(key)
    expect(foot(page), f"{key} with nothing its way wasn't said").to_contain_text(
        f"Nothing {words} {name}; the keys stay on it."
    )
    # Said anew at a repeat, so a screen reader hears the second press too.
    page.keyboard.press(key)
    expect(foot(page), f"{key} pressed again wasn't said anew").to_contain_text(
        f"Still nothing {words} {name}; the keys stay on it."
    )
    assert here(page) == resting, f"{key} with nothing its way moved the keys off {resting}"


@pytest.mark.parametrize(
    ("key", "back"), [("ArrowRight", "ArrowLeft"), ("ArrowUp", "ArrowDown"), ("l", "h"), ("k", "j")]
)
def test_an_arrow_walks_to_the_nearest_mark_its_way_and_the_opposite_comes_back(
    page: Page, key: str, back: str
) -> None:
    trail = [rested_on(page), *walks(page, key)]
    assert len(trail) > 1, f"{key} had nowhere to go from {trail[0]}, so no walk was proved"
    stays(page, key, NAMED[trail[-1]])
    page.keyboard.press(back)
    expect(
        mark(page, trail[-2]), f"{back} after {key} didn't come straight back"
    ).to_have_attribute("data-here", "")
    walks(page, back)
    stays(page, back, NAMED[here(page)])


def test_the_names_that_stand_never_move_as_the_keys_walk(page: Page) -> None:
    page.evaluate("() => document.fonts.ready.then(() => true)")
    rested_on(page)
    stood: dict[str, list[str]] = page.evaluate(NAMES_PLACED)["names"]
    # Up the web and across it, two ways that are no opposites, so no step is one coming back.
    for key in ("ArrowUp", "ArrowLeft"):
        assert walks(page, key) != [], f"{key} had nowhere to go, so no walk was proved"
        names: dict[str, list[str]] = page.evaluate(NAMES_PLACED)["names"]
        astray = {
            cell: (place, names[cell])
            for cell, place in stood.items()
            if cell in names and cell not in {here(page), NEEDS} and names[cell] != place
        }
        assert astray == {}, f"{key} moved names that stood, as (was, is): {astray}"
        assert here(page) in names, f"the cell the keys are on, {here(page)}, lost its name"


def goes_in(page: Page, cell: str) -> None:
    """Expect the map to have gone in to `cell`: its outline hung, and the address saying it."""
    expect(page.locator("#web"), f"the map never went in to {cell}").to_have_attribute(
        "data-within", f"c:{cell}", timeout=SOON_MS
    )
    expect(page.locator("#opened"), f"{cell}'s outline never hung").to_be_visible(timeout=SOON_MS)
    assert page.url.endswith(f"#cell={cell.replace('@', '%40')}"), f"the address read {page.url}"


def is_shut(page: Page) -> None:
    """Expect nothing to be open on the map, and the address to be the bare page's."""
    expect(page.locator("#web"), "the map was still in on a cell").not_to_have_attribute(
        "data-within", re.compile("."), timeout=SOON_MS
    )
    expect(page.locator("#web"), "the map never came to rest").to_have_attribute(
        "data-state", "settled", timeout=SOON_MS
    )
    expect(page.locator("#opened"), "an outline still hung").to_be_hidden()
    assert page.url.endswith("/mycelium/"), f"the address still read {page.url}"


def test_return_goes_in_to_the_cell_the_keys_are_on(page: Page) -> None:
    page.keyboard.press("Enter")
    goes_in(page, NEEDS)
    expect(page.locator("#opened .name"), "the outline named no cell").to_have_text(NAMED[NEEDS])
    # It and the one cell it talks with, which made it, stand; every other mark falls back.
    expect(page.locator("#cells .mark:not(.recedes)"), "its own didn't stand").to_have_count(2)
    expect(page.locator("#cells .recedes"), "the rest didn't fall back").to_have_count(MARKS - 2)
    expect(mark(page, NEEDS), "the opened cell wasn't held by itself").to_have_attribute(
        "data-within", f"c:{NEEDS}"
    )
    assert here(page) == NEEDS, "going in moved the keys off the cell"


# A place on the map's open ground: the first of a grid of the window's where no mark and
# nothing over the map takes a press.
OPEN_GROUND = """() => {
  for (let y = 120; y < innerHeight - 80; y += 40) {
    for (let x = 60; x < innerWidth - 60; x += 40) {
      const at = document.elementFromPoint(x, y);
      if (at !== null && at.closest("#web") !== null && at.closest("[data-key]") === null) {
        return [x, y];
      }
    }
  }
  return null;
}"""


@pytest.mark.parametrize("way", ["-", "Enter", "a press on open ground"])
def test_an_opened_cell_is_shut_by(page: Page, way: str) -> None:
    page.keyboard.press("Enter")
    goes_in(page, NEEDS)
    if way.startswith("a press"):
        x, y = page.evaluate(OPEN_GROUND)
        page.mouse.click(x, y)
    else:
        page.keyboard.press(way)
    is_shut(page)
    assert here(page) == NEEDS, f"{way} moved the keys off the cell it shut"


def test_escape_shuts_nothing_and_moves_nothing(page: Page) -> None:
    page.keyboard.press("Enter")
    goes_in(page, NEEDS)
    marks = placed(page)
    page.keyboard.press("Escape")
    # Escape is heard in the task that presses it, so what it would do is done by now.
    goes_in(page, NEEDS)
    assert moved(marks, placed(page)) == {}, "Escape moved the map"
    expect(page.locator("#web"), "Escape set the map gliding").to_have_attribute(
        "data-state", "settled"
    )


# The two cells node.json names Mend The Sails, the busier first, as a find goes to them.
SAILS = ["TERN01", "TERN02"]


def finds(page: Page, name: str, found: int) -> None:
    """Press / and type `name`, finding every mark but the `found` named like it fallen back."""
    page.keyboard.press("/")
    expect(page.locator("#find"), "/ didn't take the keys to the find").to_be_focused()
    page.keyboard.type(name)
    expect(page.locator("#cells .recedes"), f"finding {name} left the wrong marks").to_have_count(
        MARKS - found
    )


def test_slash_finds_cells_by_name_and_return_goes_to_the_busiest_found(page: Page) -> None:
    finds(page, "sails", len(SAILS))
    for cell in SAILS:
        expect(mark(page, cell), f"{cell}, named like it, fell back").not_to_have_class(
            re.compile("recedes")
        )
    page.keyboard.press("Enter")
    expect(page.locator("#web"), "Return didn't give the keys back to the map").to_be_focused()
    assert here(page) == SAILS[0], "Return didn't go to the busiest cell found"
    expect(page.locator("#find"), "the find let go of its name").to_have_value("sails")
    page.keyboard.press("Enter")
    goes_in(page, SAILS[0])


@pytest.mark.parametrize("held", ["the find", "the map"])
def test_escape_lets_go_of_a_name_being_found(page: Page, held: str) -> None:
    finds(page, "sails", len(SAILS))
    marks = placed(page)
    if held == "the map":
        page.keyboard.press("Enter")
    page.keyboard.press("Escape")
    expect(page.locator("#cells .recedes"), "Escape kept the name").to_have_count(0)
    expect(page.locator("#finding"), "the find's line outlived its name").to_be_hidden()
    expect(page.locator("#web"), "Escape didn't give the keys to the map").to_be_focused()
    assert moved(marks, placed(page)) == {}, "letting go of a name moved the map"


def test_n_goes_in_to_each_cell_that_needs_him_round_and_round(page: Page, node: StandIn) -> None:
    node.tell("cell", changed=[ASKING])
    expect(foot(page), "the second need wasn't counted").to_contain_text(
        "2 need you", timeout=SOON_MS
    )
    # By name, as the outline lists them: Mend The Sails, then Paint The Hull.
    for cell in (NEEDS, "GULL01", NEEDS):
        page.keyboard.press("n")
        goes_in(page, cell)


def test_n_says_so_when_no_cell_needs_him(page: Page, node: StandIn) -> None:
    node.tell("cell", changed=[{"key": f"cell:{NEEDS}", "standing": "quiet", "asks": None}])
    expect(foot(page).locator(".needs"), "the need outlived its cell's").to_have_count(
        0, timeout=SOON_MS
    )
    # With none in need the page rests on the cell that is stuck, where a key first takes one.
    assert rested_on(page) == STUCK, f"the keys took {here(page)}"
    page.keyboard.press("n")
    expect(foot(page), "n with no cell in need said nothing").to_contain_text(
        "No cell needs you now."
    )
    is_shut(page)


# Every link a press or a key would follow off the page, kept and not followed, so a link
# the browser has no program for opens nothing and the page is never left.
WAYS_HELD = """() => {
  globalThis.followed = [];
  addEventListener("click", (event) => {
    const link = event.target instanceof Element ? event.target.closest("a[href]") : null;
    const where = link?.getAttribute("href") ?? "#";
    if (!where.startsWith("#")) {
      globalThis.followed.push(where);
      event.preventDefault();
    }
  }, { capture: true });
}"""


def followed(page: Page) -> list[str]:
    """Give each link off the page a press or a key has asked to follow, in order."""
    links: list[str] = page.evaluate("() => globalThis.followed")
    return links


# What new work's line says once it has handed words on, and to Return with none (sprout.ts).
HANDED = "Sent to the Launcher"
HANDED_END = "; Return there starts it."
NO_WORDS = "Say what the new work is first; the Launcher needs its words."


def test_s_hands_new_work_to_the_launcher_in_his_own_words(page: Page) -> None:
    page.evaluate(WAYS_HELD)
    page.keyboard.press("s")
    expect(page.locator("#sprout"), "s didn't take the keys to new work's line").to_be_focused()
    expect(page.locator("#sprout-from-line"), "a cell was offered with none open").to_be_hidden()
    expect(page.locator("#sprouting .go"), "the line's way on misread").to_have_text(
        "Start it in the launcher Return"
    )
    page.keyboard.press("Enter")
    expect(foot(page), "Return with no words wasn't said").to_contain_text(NO_WORDS)
    assert followed(page) == [], "Return with no words handed something on"
    page.keyboard.type("tidy the rows & more")
    page.keyboard.press("Enter")
    assert followed(page) == ["mycelium:sprout?words=tidy%20the%20rows%20%26%20more"]
    expect(page.locator("#sprouting"), "the line stayed once it handed on").to_be_hidden()
    expect(foot(page), "the hand-off wasn't said").to_contain_text(HANDED + HANDED_END)
    expect(page.locator("#web"), "the keys didn't go back to the map").to_be_focused()


def test_new_work_goes_from_the_opened_cell_until_its_tick_is_cleared(page: Page) -> None:
    page.evaluate(WAYS_HELD)
    page.keyboard.press("Enter")
    goes_in(page, NEEDS)
    page.keyboard.press("s")
    expect(page.locator("#sprout-from-words"), "the open cell wasn't offered").to_have_text(
        f"From {NAMED[NEEDS]}"
    )
    page.keyboard.type("follow up")
    page.keyboard.press("Enter")
    assert followed(page) == [f"mycelium:sprout?words=follow%20up&from={NEEDS}"]
    expect(foot(page), "the hand-off didn't name its cell").to_contain_text(
        f"{HANDED}, from {NAMED[NEEDS]}{HANDED_END}"
    )
    # The words handed on come back with s, to send again, and a cleared tick sends them alone.
    page.keyboard.press("s")
    expect(page.locator("#sprout"), "the handed words didn't come back").to_have_value("follow up")
    page.locator("#sprout-from").uncheck()
    page.locator("#sprout").press("Enter")
    assert followed(page)[-1] == "mycelium:sprout?words=follow%20up", "a cleared tick sent a cell"
    goes_in(page, NEEDS)


def test_escape_closes_new_works_line_and_hands_nothing_on(page: Page) -> None:
    page.evaluate(WAYS_HELD)
    page.keyboard.press("Enter")
    goes_in(page, NEEDS)
    page.keyboard.press("s")
    page.keyboard.type("never mind")
    page.keyboard.press("Escape")
    expect(page.locator("#sprouting"), "Escape left new work's line open").to_be_hidden()
    expect(page.locator("#web"), "Escape didn't give the keys to the map").to_be_focused()
    assert followed(page) == [], "Escape handed the words on"
    goes_in(page, NEEDS)


# Where each way out of the cell that needs him leads, by the key it wears: the launcher's
# talk on it, its own window, and its repository on Code.
OUT = {
    "o": f"mycelium:cell/{NEEDS}@kestrel",
    "g": f"mycelium:cell/{NEEDS}@kestrel/go",
    "c": "../code/#repo=harbour",
}


def test_each_way_out_of_an_opened_cell_leads_where_it_says_and_its_key_takes_it(
    page: Page,
) -> None:
    page.evaluate(WAYS_HELD)
    # With nothing open the keys have no way to take.
    for key in OUT:
        page.keyboard.press(key)
    assert followed(page) == [], "a way out was taken with no cell open"
    page.keyboard.press("Enter")
    goes_in(page, NEEDS)
    links = page.locator("#opened .ways a[data-way]")
    expect(links, "the cell didn't open with its three ways out").to_have_count(len(OUT))
    drawn = {each.get_attribute("data-way"): each.get_attribute("href") for each in links.all()}
    assert drawn == OUT, f"the ways out lead to {drawn}"
    for each in links.all():
        key = each.get_attribute("data-way") or ""
        expect(each.locator("kbd"), f"the way {key} didn't wear its key").to_have_text(key)
    for key in OUT:
        page.keyboard.press(key)
    assert followed(page) == list(OUT.values()), f"the keys took {followed(page)}"
    goes_in(page, NEEDS)
    # Stepped out, the cell's outline hangs no more, and its ways out go with it: a key
    # takes none of a cell that is no longer open.
    page.keyboard.press("-")
    expect(page.locator("#opened"), "stepping out left the outline hung").to_be_hidden(
        timeout=SOON_MS
    )
    for key in OUT:
        page.keyboard.press(key)
    assert followed(page) == list(OUT.values()), f"a shut cell's way was taken: {followed(page)}"


# What holds focus, named by its id, else its class, else its tag.
FOCUSED = """() => {
  const on = document.activeElement;
  return on.id || on.classList[0] || on.localName;
}"""
# Each stop Tab makes from the page's top at rest, in reading order, the map's two scales
# after it: of the view's steps, and of the day.
STOPS = [
    "skip",
    "way-home",
    "way-keys",
    "web",
    "scale",
    "day",
    "needs",
    "trouble",
    "near-way",
    "sprout-way",
    "outline-way",
]


def tabbed(page: Page, stops: int) -> list[str]:
    """Press Tab `stops` times, giving what took focus at each."""
    reached: list[str] = []
    for _ in range(stops):
        page.keyboard.press("Tab")
        reached.append(page.evaluate(FOCUSED))
    return reached


def test_tab_reaches_each_control_once_in_reading_order_and_leaves_the_map(page: Page) -> None:
    reached = tabbed(page, len(STOPS))
    assert reached == STOPS, f"Tab stopped at {reached}"
    for _ in STOPS[STOPS.index("web") + 1 :]:
        page.keyboard.press("Shift+Tab")
    assert page.evaluate(FOCUSED) == "web", "Shift+Tab didn't come back to the map"
    page.keyboard.press("Shift+Tab")
    assert page.evaluate(FOCUSED) == "way-keys", "Shift+Tab didn't leave the map"


def test_a_key_pressed_with_the_list_of_keys_up_puts_it_away_and_acts(page: Page) -> None:
    page.keyboard.press("?")
    keys = page.locator("#keys")
    expect(keys, "? didn't show the list of keys").to_be_visible()
    page.keyboard.press("Enter")
    expect(keys, "Return left the list of keys up").to_be_hidden()
    goes_in(page, NEEDS)
    page.keyboard.press("?")
    page.keyboard.press(".")
    expect(page.locator("#outline"), ". under the list didn't show the outline").to_be_focused()


def test_minus_steps_out_of_a_cell_then_a_name_and_then_goes_up_to_your_sites(page: Page) -> None:
    """Minus shuts new work's line, comes out of the cell, lets go of a name, then goes up."""
    page.locator("#web").focus()
    page.keyboard.press("/")
    page.keyboard.type("sails")
    page.keyboard.press("Enter")
    mark(page, BUSIEST).click()
    goes_in(page, BUSIEST)
    page.keyboard.press("s")
    page.keyboard.type("mend the sails")
    page.locator("#web").focus()
    goes_up_on_minus(
        page, ["#sprouting:not([hidden])", "#opened:not([hidden])", "#finding:not([hidden])"]
    )


# A cell of the fleet's dense middle, and how many times in each press of plus goes, as the
# map says it (data-closer): a step is one and a half times.
MIDDLE_CELL = "F0005"
STEP = 1.5
STEPS = ["1.5", "2.25", "3.38"]
# How near a mark must stand to where the view's arithmetic puts it, in px for each time
# closer: a mark is written to the tenth of a px, and the view is read off two of them. And
# how near a view read so must be to the step the keys asked for.
VIEW_PX = 0.3
STEP_WITHIN = 0.01
# How far off a pointer's whole px the middle of the mark it rests on may be, each way.
UNDER_PX = 0.75


def fleet_at_rest(browser: Browser, served: Served) -> Iterator[Page]:
    """Open the map on the fleet's realm at a desk, drawn whole, the keys on its resting cell."""
    with visiting_the_fleet(browser, served) as tab:
        tab.page.locator("#web").focus()
        rested_on(tab.page)
        yield tab.page


@pytest.fixture
def fleet_page(browser: Browser, fleet_served: Served) -> Iterator[Page]:
    """Hand over the map on the fleet's realm at rest: the whole web, laid out and drawn."""
    yield from fleet_at_rest(browser, fleet_served)


def about(
    before: dict[str, list[float]], after: dict[str, list[float]], point: list[float]
) -> tuple[float, dict[str, tuple[list[float], list[float]]]]:
    """Give how many times closer `after` is than `before`, and each mark off that view.

    A view only scales the web about a point and moves it, so every mark of `after` stands
    where its place in `before` falls, scaled about `point`: one that doesn't was laid out
    again, or the view is not about `point`.
    """
    # Read off the two marks furthest apart across, which a tenth of a px moves least.
    one = min(before, key=lambda cell: before[cell][0])
    other = max(before, key=lambda cell: before[cell][0])
    times = math.dist(after[one], after[other]) / math.dist(before[one], before[other])
    off = {
        cell: (after[cell], [point[at] + (place[at] - point[at]) * times for at in (0, 1)])
        for cell, place in before.items()
        if max(abs(after[cell][at] - point[at] - (place[at] - point[at]) * times) for at in (0, 1))
        > VIEW_PX * max(1, times)
    }
    return times, off


# One turn of the wheel at a point as the page hears it, timed on the page's own clock: how
# long the frame that draws it took, from the frame's start to the end of the page's own
# drawing in it, and what its painting of the lines cost, each in milliseconds.
WHEELED = """([x, y, turn]) => new Promise((done) => {
  let began = 0;
  requestAnimationFrame(() => { began = performance.now(); });
  document.querySelector("#web").dispatchEvent(new WheelEvent("wheel",
    { deltaY: turn, clientX: x, clientY: y, bubbles: true, cancelable: true }));
  requestAnimationFrame(() => done([performance.now() - began,
    Number(document.querySelector("#lines").dataset.paintMs)]));
})"""
# How far a notch of the wheel turns it, as Chromium counts one, in px, and the least three
# notches, and a pinch's four small turns, go closer.
NOTCH = 100
WHEELED_IN = 1.5
PINCHED_IN = 1.2


def test_a_wheel_turn_over_a_mark_goes_closer_and_leaves_that_mark_under_the_pointer(
    fleet_page: Page, capsys: pytest.CaptureFixture[str]
) -> None:
    page = fleet_page
    page.evaluate(MARKED)
    before = placed(page)
    radius = float(mark(page, MIDDLE_CELL).locator(".cell").get_attribute("r") or 0)
    # A pointer rests on a whole px, so on the mark to within half of one.
    at = [float(round(each)) for each in before[MIDDLE_CELL]]
    page.mouse.move(*at)
    page.mouse.wheel(0, -3 * NOTCH)
    page.wait_for_function("() => document.querySelector('#web').dataset.closer !== undefined")
    page.evaluate("() => new Promise(requestAnimationFrame)")
    after = placed(page)
    times, off = about(before, after, at)
    assert times > WHEELED_IN, f"three notches toward the web went {times} times in"
    assert off == {}, f"the wheel moved marks off the view about its pointer, (is, due): {off}"
    strayed = math.dist(after[MIDDLE_CELL], at)
    assert strayed <= UNDER_PX * times, f"the mark under the pointer is now {strayed} px off it"
    assert page.evaluate(KEPT) == [], "the wheel made the marks again"
    grown = float(mark(page, MIDDLE_CELL).locator(".cell").get_attribute("r") or 0)
    assert abs(grown - radius * math.sqrt(times)) < VIEW_PX, (
        f"a mark of {radius} px, {times} times in, is {grown} px: it grows with the root"
    )
    is_shut(page)
    # Every turn is drawn in the frame it is heard in, so its cost is that frame's drawing.
    cost = [page.evaluate(WHEELED, [*at, turn]) for turn in (-NOTCH, NOTCH) * 5]
    with capsys.disabled():
        print(
            f"\na fleet of {FLEET_MARKS} cells cost each turn of the wheel, to draw and to "
            f"paint, in ms: {[[round(each, 1) for each in turn] for turn in cost]}"
        )
    # Held to the middle of the ten: a shared builder's slowest turns measure the builder,
    # and the quickest alone would pass nine slow ones.
    middle = statistics.median(drawn for drawn, _ in cost)
    assert middle <= KEY_MS, f"half the turns took {middle} ms or more: {cost}"
    # Back out past the whole web: it stops there, where it was laid.
    page.mouse.wheel(0, 8 * NOTCH)
    closer(page, None)
    assert moved(before, placed(page)) == {}, "the whole web came back elsewhere"


def test_a_pinch_on_a_trackpad_goes_closer_about_the_pointer(fleet_page: Page) -> None:
    page = fleet_page
    before = placed(page)
    at = [float(round(each)) for each in before[MIDDLE_CELL]]
    page.mouse.move(*at)
    scale = page.evaluate("() => devicePixelRatio")
    # A trackpad's pinch is told as a wheel with Control held, in small turns.
    page.keyboard.down("Control")
    for _ in range(4):
        page.mouse.wheel(0, -12)
    page.keyboard.up("Control")
    page.wait_for_function("() => document.querySelector('#web').dataset.closer !== undefined")
    page.evaluate("() => new Promise(requestAnimationFrame)")
    times, off = about(before, placed(page), at)
    assert times > PINCHED_IN, f"a pinch went {times} times in"
    assert off == {}, f"a pinch moved marks off the view about its pointer, (is, due): {off}"
    assert page.evaluate("() => devicePixelRatio") == scale, "the browser zoomed the page too"


# Two fingers down a hundred px apart, and how far each then moves out, a step at a time.
FINGERS = ((600, 450), (700, 450))
SPREAD = 80
STEPPED = 8


def test_two_fingers_pinch_the_web_about_their_middle_and_one_finger_drags_it(
    fleet_page: Page,
) -> None:
    """Touch the map as a screen is touched, through the browser's own touch input."""
    page = fleet_page
    before = placed(page)
    told = page.context.new_cdp_session(page)
    told.send("Emulation.setTouchEmulationEnabled", {"enabled": True, "maxTouchPoints": 2})

    def touch(kind: str, *fingers: tuple[float, float]) -> None:
        points = [{"x": x, "y": y, "id": nth} for nth, (x, y) in enumerate(fingers)]
        told.send("Input.dispatchTouchEvent", {"type": kind, "touchPoints": points})

    (left, level), (right, _) = FINGERS
    touch("touchStart", *FINGERS)
    for step in range(1, STEPPED + 1):
        out = step * SPREAD / STEPPED
        touch("touchMove", (left - out, level), (right + out, level))
    touch("touchEnd")
    page.wait_for_function("() => document.querySelector('#web').dataset.closer !== undefined")
    page.evaluate("() => new Promise(requestAnimationFrame)")
    pinched = placed(page)
    times, off = about(before, pinched, [(left + right) / 2, level])
    wanted = (right - left + 2 * SPREAD) / (right - left)
    assert abs(times - wanted) < STEP_WITHIN, f"fingers {wanted} times as far apart went {times}"
    assert off == {}, f"a pinch moved marks off the view about its middle, (is, due): {off}"
    touch("touchStart", FINGERS[0])
    for step in range(1, STEPPED + 1):
        touch("touchMove", (left + step * DRAGGED / STEPPED, level + step * DRAGGED / STEPPED / 2))
    touch("touchEnd")
    page.evaluate("() => new Promise(requestAnimationFrame)")
    dragged = placed(page)
    astray = {
        cell: (dragged[cell], place)
        for cell, place in pinched.items()
        if abs(dragged[cell][0] - place[0] - DRAGGED) > VIEW_PX
        or abs(dragged[cell][1] - place[1] - DRAGGED / 2) > VIEW_PX
    }
    assert astray == {}, f"a finger's drag didn't move these with it, (is, was): {astray}"
    is_shut(page)


def test_plus_goes_closer_about_the_keys_mark_and_as_many_minus_show_the_whole_web(
    fleet_page: Page,
) -> None:
    page = fleet_page
    before = placed(page)
    at = before[here(page)]
    for key, times in zip(("+", "=", "+"), STEPS, strict=True):
        page.keyboard.press(key)
        closer(page, times)
    said, off = about(before, placed(page), at)
    assert abs(said - STEP**3) < STEP_WITHIN, f"three steps went {said} times in"
    assert off == {}, f"the steps moved marks off the view about the keys' mark: {off}"
    assert page.url.endswith("/mycelium/"), f"the view was written into the address: {page.url}"
    for out in (*reversed(STEPS[:-1]), None):
        page.keyboard.press("-")
        closer(page, out)
    assert moved(before, placed(page)) == {}, "the whole web came back elsewhere"
    assert page.url.endswith("/mycelium/"), f"minus left the page for {page.url}"
    # The view is the reader's for now: a reload shows the whole web again.
    page.keyboard.press("+")
    closer(page, STEPS[0])
    page.reload()
    at_rest(page, FLEET_MARKS)
    closer(page, None)


def test_plus_with_no_cell_held_goes_closer_about_the_resting_cell_and_holds_none(
    browser: Browser, fleet_served: Served
) -> None:
    with visiting_the_fleet(browser, fleet_served) as tab:
        before = placed(tab.page)
        tab.page.keyboard.press("+")
        closer(tab.page, STEPS[0])
        near = placed(tab.page)
        expect(tab.page.locator("#cells [data-here]"), "plus took a cell").to_have_count(0)
        _, off = about(before, near, before[rested_on(tab.page)])
        assert off == {}, f"plus moved marks off the view about the resting cell: {off}"


def test_minus_steps_out_of_a_closer_view_and_goes_up_only_by_a_press_of_its_own(
    fleet_page: Page,
) -> None:
    """Minus comes out a step at a press; held, it stops at the whole web; then it goes up."""
    page = fleet_page
    for times in STEPS:
        page.keyboard.press("+")
        closer(page, times)
    goes_up_on_minus(page, [f'#web[data-closer="{times}"]' for times in reversed(STEPS)])


def test_zero_shows_the_whole_web_from_a_closer_view_and_from_a_cell_opened_there(
    fleet_page: Page,
) -> None:
    page = fleet_page
    before = placed(page)
    page.keyboard.press("+")
    page.keyboard.press("+")
    closer(page, STEPS[1])
    page.keyboard.press("0")
    closer(page, None)
    assert moved(before, placed(page)) == {}, "0 showed the whole web elsewhere"
    page.keyboard.press("+")
    closer(page, STEPS[0])
    page.keyboard.press("Enter")
    goes_in(page, here(page))
    page.keyboard.press("0")
    is_shut(page)
    closer(page, None)
    assert moved(before, placed(page)) == {}, "0 from an opened cell left the web elsewhere"


def test_a_cell_opened_from_a_closer_view_steps_out_to_that_view(fleet_page: Page) -> None:
    page = fleet_page
    page.keyboard.press("+")
    page.keyboard.press("+")
    closer(page, STEPS[1])
    near = placed(page)
    cell = here(page)
    page.keyboard.press("Enter")
    goes_in(page, cell)
    assert moved(near, placed(page)) != {}, "going in to a cell moved nothing, proving nothing"
    page.keyboard.press("-")
    is_shut(page)
    closer(page, STEPS[1])
    assert moved(near, placed(page)) == {}, "stepping out didn't come back to the view he had"


# How far a drag is taken across the map, how far a press may wander and still be one where
# a drag would move the web, and how far where it would move nothing: past a press's slop
# (presses.ts) and still on its mark, which takes a press 9 px round its middle or more.
DRAGGED = 120
WANDERED = 2
WANDERED_FAR = (5, 3)


def test_a_drag_moves_the_web_and_opens_nothing_and_a_press_still_opens_a_mark(
    fleet_page: Page,
) -> None:
    page = fleet_page
    whole = placed(page)
    cell = here(page)
    # At the whole web there is nowhere to move it to: a drag moves nothing and opens nothing.
    page.mouse.move(*whole[cell])
    page.mouse.down()
    page.mouse.move(whole[cell][0] + DRAGGED, whole[cell][1], steps=6)
    page.mouse.up()
    is_shut(page)
    assert moved(whole, placed(page)) == {}, "a drag moved the whole web"
    # So a press that wanders across its mark there drags nothing, and is the press it was.
    page.mouse.move(*whole[cell])
    page.mouse.down()
    page.mouse.move(whole[cell][0] + WANDERED_FAR[0], whole[cell][1] + WANDERED_FAR[1], steps=3)
    page.mouse.up()
    goes_in(page, cell)
    page.keyboard.press("-")
    is_shut(page)
    page.keyboard.press("+")
    page.keyboard.press("+")
    closer(page, STEPS[1])
    near = placed(page)
    x, y = near[cell]
    page.mouse.move(x, y)
    page.mouse.down()
    page.mouse.move(x - DRAGGED, y + DRAGGED / 2, steps=6)
    page.mouse.up()
    page.evaluate("() => new Promise(requestAnimationFrame)")
    is_shut(page)
    after = placed(page)
    off = {
        each: (after[each], place)
        for each, place in near.items()
        if abs(after[each][0] - place[0] + DRAGGED) > VIEW_PX
        or abs(after[each][1] - place[1] - DRAGGED / 2) > VIEW_PX
    }
    assert off == {}, f"a drag didn't move these with the pointer, (is, was): {off}"
    closer(page, STEPS[1])
    # A press that wanders a px or two on its mark is still a press: it goes in.
    x, y = after[cell]
    page.mouse.move(x, y)
    page.mouse.down()
    page.mouse.move(x + WANDERED, y + 1)
    page.mouse.up()
    goes_in(page, cell)


def test_a_double_press_on_open_ground_goes_closer_there(fleet_page: Page) -> None:
    page = fleet_page
    before = placed(page)
    at = page.evaluate(OPEN_GROUND)
    page.mouse.dblclick(*at)
    closer(page, STEPS[0])
    times, off = about(before, placed(page), at)
    assert abs(times - STEP) < STEP_WITHIN, f"a double press went {times} times in"
    assert off == {}, f"a double press moved marks off the view about its place: {off}"
    is_shut(page)
    # On a mark, here one in open ground, it is two presses of the page's, which go in and
    # come back out: no step closer.
    page.keyboard.press("0")
    closer(page, None)
    page.mouse.dblclick(*before[LONG_NAMED])
    page.evaluate("() => new Promise(requestAnimationFrame)")
    is_shut(page)
    closer(page, None)
    assert moved(before, placed(page)) == {}, "a double press on a mark moved the web"


# How many marks in view a step closer there are for each name at rest, at the least
# (said.ts's share of the marks in view, one in four at the first step).
MARKS_A_NAME = 4
# A place on the map's open ground toward its lower right, found as OPEN_GROUND finds its
# first, so a drag from it up and to the left ends inside the window.
LOW_GROUND = """() => {
  for (let y = innerHeight - 120; y > 120; y -= 40) {
    for (let x = innerWidth - 80; x > 60; x -= 40) {
      const at = document.elementFromPoint(x, y);
      if (at !== null && at.closest("#web") !== null && at.closest("[data-key]") === null) {
        return [x, y];
      }
    }
  }
  return null;
}"""
# The box the ink of each of the head's words takes, the title and the sentence.
HEAD_INK = """() => ["#title", ".purpose"].map((found) => {
  const words = document.createRange();
  words.selectNodeContents(document.querySelector(found));
  const box = words.getBoundingClientRect();
  return [box.left, box.top, box.right, box.bottom];
})"""


def lines_behind_the_head(page: Page) -> int:
    """Count the lines the canvas says it drew that run through the ink of the head's words."""
    inks: list[Box] = page.evaluate(HEAD_INK)
    lines: list[list[dict[str, float]]] = page.evaluate(
        "() => document.querySelector('#lines').lines()"
    )
    return sum(
        any(
            crosses([one["x"], one["y"]], [other["x"], other["y"]], ink)
            for one, other in pairwise(line)
            for ink in inks
        )
        for line in lines
    )


def at_rest_over_plain_lines(found: Names, places: dict[str, list[float]]) -> list[str]:
    """Say each name at rest of `found` that lies across a line of the fleet's plain to see."""
    plain = fleet_plain()
    over = []
    for name in found.names:
        box = name.box
        inner = [box[0] + 1, box[1] + 1, box[2] - 1, box[3] - 1]
        across = [ends for ends in plain if crosses(places[ends[0]], places[ends[1]], inner)]
        if across and name.quiet:
            over.append(f"{name.words} lies across {len(across)} lines plain to see")
    return over


# A step or two closer his fleet's names lay on plates across the lines of the web's middle,
# forty of them twice in: the words overtook the marks. Closer, a name at rest stands in open
# ground until the view is past twice in, few of them, and more only as the marks part.
def test_going_closer_keeps_names_few_and_off_the_webs_lines_and_clears_under_the_head(
    fleet_page: Page,
) -> None:
    page = fleet_page
    _, astray = names_astray(page)
    assert astray == [], f"names lie where none may: {astray}"
    said = []
    for times in STEPS:
        page.keyboard.press("+")
        closer(page, times)
        found, astray = names_astray(page)
        assert astray == [], f"{times} times in, names lie where none may: {astray}"
        places = placed(page)
        width, height = found.ground
        seen = [at for at in places.values() if 0 <= at[0] <= width and 0 <= at[1] <= height]
        rest = [each for each in found.names if not each.here]
        said.append((len(rest), len(seen)))
        long = [each.words for each in found.names if len(each.words) > WHOLE_NAME]
        assert long == [], f"a name got longer as the view went in: {long}"
        if times != STEPS[-1]:
            assert len(rest) * MARKS_A_NAME <= len(seen) + MARKS_A_NAME, (
                f"{times} in, {len(rest)} names stand at rest among {len(seen)} marks in view"
            )
            # The fleet's plain lines are plain enough to be kept off two steps in too.
            over = at_rest_over_plain_lines(found, places)
            assert over == [], f"{times} times in: {over} ({fleet_picture(page)})"
    # Three steps in the marks stand far enough apart for a larger share to say their names.
    (first, of_first), _, (third, of_third) = said
    assert third * of_first > first * of_third, (
        f"as (names at rest, marks in view), the three steps closer said {said}"
    )
    page.keyboard.press("-")
    closer(page, STEPS[1])
    near_places = placed(page)
    # The web drawn up under the head's words: the ground clears there, as under an outline.
    start = page.evaluate(LOW_GROUND)
    page.mouse.move(*start)
    page.mouse.down()
    page.mouse.move(start[0] - 500, start[1] - 300, steps=8)
    page.mouse.up()
    page.evaluate("() => new Promise(requestAnimationFrame)")
    assert moved(near_places, placed(page)) != {}, "the drag moved nothing, proving nothing"
    behind = lines_behind_the_head(page)
    assert behind > 0, "no line runs behind the head's words, so nothing is cleared there"
    inked = page.evaluate(
        f"""() => {{
          {PAINTED}
          return Math.max(...["#title", ".purpose"].map((found) => {{
            const words = document.createRange();
            words.selectNodeContents(document.querySelector(found));
            const box = words.getBoundingClientRect();
            return ink(box.left, box.top, box.width, box.height)[3];
          }}));
        }}"""
    )
    assert inked <= CLEARED, (
        f"of {behind} lines behind the head's words, one is painted as solid as {inked}"
    )
    _, astray = names_astray(page)
    assert astray == [], f"with the web under the head, names lie where none may: {astray}"


# A key pressed on the map as the page hears one, and what the map says of its view in the
# same turn, before any frame is drawn: how many times in it is, and whether it is at rest.
STEPPED_AT_ONCE = """(key) => {
  const web = document.querySelector("#web");
  web.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true }));
  return [web.dataset.closer ?? null, web.dataset.state];
}"""


def test_with_less_motion_asked_for_a_step_closer_is_there_at_once(fleet_page: Page) -> None:
    page = fleet_page
    # With motion a step is still on its way in the turn its key is heard, so the turn tells.
    said = page.evaluate(STEPPED_AT_ONCE, "+")
    assert said == [STEPS[0], "gliding"], f"a step with motion said {said} as its key was heard"
    closer(page, STEPS[0])
    page.emulate_media(reduced_motion="reduce")
    said = page.evaluate(STEPPED_AT_ONCE, "+")
    assert said == [STEPS[1], "settled"], f"a step with less motion said {said}: it glided"
    said = page.evaluate(STEPPED_AT_ONCE, "0")
    assert said == [None, "settled"], f"the whole web with less motion said {said}: it glided"


def test_the_foots_word_goes_closer_then_shows_the_whole_web_and_stands_on_the_map_only(
    fleet_page: Page,
) -> None:
    page = fleet_page
    word = page.locator("#near-way")
    expect(word, "the foot didn't say the map goes closer").to_have_text("Closer +")
    word.click()
    closer(page, STEPS[0])
    expect(page.locator("#far-way"), "closer, no way back was said").to_have_text("Wider -")
    expect(page.locator("#web"), "a press on the word kept the keys from the map").to_be_focused()
    page.locator("#far-way").click()
    closer(page, None)
    expect(word, "at the whole web the foot didn't say closer again").to_have_text("Closer +")
    page.keyboard.press("Enter")
    goes_in(page, here(page))
    expect(word, "in on a cell, the foot didn't say the way back out").to_have_text("Whole 0")
    page.keyboard.press("-")
    is_shut(page)
    page.keyboard.press(".")
    expect(page.locator("#outline"), ". didn't show the outline").to_be_visible()
    expect(word, "the outline's foot offers a closer view").to_be_hidden()
    page.keyboard.press(".")
    expect(word, "back on the map the word was gone").to_be_visible()
    page.keyboard.press("?")
    keys = page.locator("#keys")
    page.keyboard.press("+")
    expect(keys, "+ left the list of keys up").to_be_hidden()
    closer(page, STEPS[0])
    page.keyboard.press("?")
    page.keyboard.press("0")
    closer(page, None)


def test_the_wheel_scrolls_the_list_view_and_goes_no_closer(fleet_page: Page) -> None:
    page = fleet_page
    page.keyboard.press(".")
    expect(page.locator("#outline"), ". didn't show the outline").to_be_visible()
    # At rest the fleet's list is a line a row and near its window's height: a fold's cells
    # make it one that scrolls.
    fold = row(page, "f:quiet")
    fold.locator(".line .name").click()
    expect(fold, "the fold didn't say it is open").to_have_attribute("aria-expanded", "true")
    tall = page.evaluate("() => document.documentElement.scrollHeight - innerHeight")
    assert tall > NOTCH, f"the fleet's outline is {tall} px taller than its window, proving nothing"
    page.mouse.move(700, 450)
    page.mouse.wheel(0, 3 * NOTCH)
    page.wait_for_function("() => scrollY > 0", timeout=SOON_MS)
    # Plus alone, so nothing undoes it: the map comes back as it was left, the whole web.
    page.keyboard.press("+")
    page.keyboard.press(".")
    closer(page, None)
    # And from a closer view, neither plus nor 0 moves the map from under the list.
    page.keyboard.press("+")
    closer(page, STEPS[0])
    for key in ("0", "+"):
        page.keyboard.press(".")
        expect(page.locator("#outline"), ". didn't show the outline").to_be_visible()
        page.keyboard.press(key)
        page.keyboard.press(".")
        closer(page, STEPS[0])


# Where the view brings a mark it follows the keys to (follow.ts): this far in from the
# ground's sides, room for a name at rest, and this far in from its top and its foot and out
# from under the head's words, room for a name and the line under it. The ground clears under
# the head's mark's line down to HEAD_LINE once closer, and no further past the ink of its
# words than HEAD_CLEARS, beside them or under them (zoom.ts). And how far inside the
# window a mark stands to be in plain sight, whatever the page's own reckoning of an edge.
HELD_BESIDE = 240
HELD_OVER = 48
HEAD_LINE = 84
HEAD_CLEARS = 60
PLAIN_EDGE = 16
# A mark within the cone of a way: 45 degrees either side of it (walk.ts).
CONE = math.cos(math.pi / 4) - 1e-6


def off_the_window(place: list[float], ground: tuple[float, float]) -> bool:
    """Say whether a mark at `place` lies off a window of `ground`, where nobody can see it."""
    width, height = ground
    return not (0 <= place[0] <= width and 0 <= place[1] <= height)


def in_plain_sight(place: list[float], found: Names) -> bool:
    """Say whether a mark at `place` stands well inside the window, clear of head and foot."""
    width, height = found.ground
    right, bottom = found.head
    x, y = place
    across = PLAIN_EDGE < x < width - PLAIN_EDGE
    down = HEAD_LINE + PLAIN_EDGE < y < height - FOOT_ROOM - PLAIN_EDGE
    return across and down and (x > right + HEAD_CLEARS or y > bottom + HEAD_CLEARS)


def in_sight(place: list[float], found: Names) -> bool:
    """Say whether a mark at `place` is in the window, off its foot and the head's words' ink."""
    width, height = found.ground
    right, bottom = found.head
    x, y = place
    return 0 <= x <= width and HEAD < y < height - FOOT_ROOM / 2 and (x > right or y > bottom)


def held_in_sight(page: Page, cell: str, when: str) -> None:
    """Hold the mark of `cell` inside the ground with room for its name, off head and foot."""
    found = names_read(page)
    width, height = found.ground
    right, bottom = found.head
    x, y = placed(page)[cell]
    assert EDGE + HELD_BESIDE - 1 <= x <= width - EDGE - HELD_BESIDE + 1, (
        f"{when}, {cell} stands {x} px across a window of {width}, with no room for its name"
    )
    assert HEAD_LINE + HELD_OVER - 1 <= y <= height - FOOT_ROOM - HELD_OVER + 1, (
        f"{when}, {cell} stands {y} px down a window of {height}, on its head or its foot"
    )
    assert x >= right + HELD_OVER or y >= bottom + HELD_OVER, (
        f"{when}, {cell} stands at {x}, {y}, under the head's words, which end at {found.head}"
    )


def panned(
    before: dict[str, list[float]], after: dict[str, list[float]], cell: str, when: str
) -> None:
    """Hold `after` to `before` moved whole by as far as `cell` moved: a view no nearer."""
    across, down = (after[cell][at] - before[cell][at] for at in (0, 1))
    off = {
        each: (after[each], place)
        for each, place in before.items()
        if abs(after[each][0] - place[0] - across) > VIEW_PX
        or abs(after[each][1] - place[1] - down) > VIEW_PX
    }
    assert off == {}, f"{when}, the view did more than move with {cell}, (is, was): {off}"


def ahead(places: dict[str, list[float]], start: str, way: list[int]) -> dict[str, float]:
    """Give each mark within 45 degrees of `way` from `start`, by how far along the way."""
    x, y = places[start]
    found: dict[str, float] = {}
    for cell, place in places.items():
        across, down = place[0] - x, place[1] - y
        far = across * way[0] + down * way[1]
        if cell != start and far > 0 and far / math.hypot(across, down) >= CONE:
            found[cell] = far
    return found


def walks_on(page: Page, key: str, times: str) -> tuple[list[str], int]:
    """Walk `key`'s way to where the web ends, giving each mark landed on and how many off it.

    Each step lands on a mark within 45 degrees of the way, and leaves it where a person can
    see it. Where one stands in plain sight it is the nearest such, and the view stays put.
    Where the step lands on one off the window none stood in plain sight, and the view has
    moved, `times` times in still, by no more than brings that mark in with room for its
    name. The last press finds no mark that way anywhere in the web, and is left for the
    case to read what the foot says of it.
    """
    trail: list[str] = []
    beyond = 0
    while True:
        before, start, found = placed(page), here(page), names_read(page)
        due = ahead(before, start, WAYS[key])
        page.keyboard.press(key)
        if not due:
            return trail, beyond
        expect(
            mark(page, start), f"{key} from {start} stayed, with {sorted(due)} its way"
        ).not_to_have_attribute("data-here", "")
        closer(page, times)
        landed, after = here(page), placed(page)
        assert landed in due, f"{key} from {start} landed on {landed}, which isn't its way"
        plain = [far for cell, far in due.items() if in_plain_sight(before[cell], found)]
        assert not plain or due[landed] <= min(plain), (
            f"{key} from {start} passed a mark in plain sight for {landed}"
        )
        if in_plain_sight(before[landed], found):
            assert moved(before, after) == {}, f"{key} to a mark in plain sight moved the view"
        if off_the_window(before[landed], found.ground):
            assert not plain, f"{key} from {start} went off the window past marks in plain sight"
            beyond += 1
            panned(before, after, landed, f"after {key} past the window's edge")
            held_in_sight(page, landed, f"after {key} past the window's edge")
        assert in_sight(after[landed], found), (
            f"{key} from {start} left the keys on {landed} at {after[landed]}, out of sight"
        )
        trail.append(landed)
        assert len(trail) < MOST_STEPS, f"{key} walked on past {trail}"


def test_by_keys_alone_the_view_goes_closer_follows_the_arrows_past_its_edge_and_comes_to_a_find(
    fleet_page: Page,
) -> None:
    """No pointer moves here: the foot's word by Tab, plus, the arrows, a find and minus."""
    page = fleet_page
    whole = placed(page)
    word = tabbed(page, STOPS.index("near-way") - STOPS.index("web"))[-1]
    assert word == "near-way", f"Tab from the map came to {word}, not the foot's word"
    page.keyboard.press("Enter")
    closer(page, STEPS[0])
    expect(page.locator("#web"), "Return on the word kept the keys from the map").to_be_focused()
    for times in STEPS[1:]:
        page.keyboard.press("+")
        closer(page, times)
    trail, beyond = walks_on(page, "ArrowRight", STEPS[-1])
    assert beyond > 0, f"walking right never left the window, proving nothing: {trail}"
    names = fleet_names()
    expect(foot(page), "the web's end wasn't said").to_contain_text(
        f"Nothing to the right of {names[here(page)]}; the keys stay on it."
    )
    # The cell furthest left is out of this view: a find goes to it, and the view comes too.
    alone = [cell for cell in whole if sum(names[cell] in each for each in names.values()) == 1]
    away = min(alone, key=lambda cell: whole[cell][0])
    before = placed(page)
    assert off_the_window(before[away], names_read(page).ground), (
        f"{away} is in sight from the web's right edge, proving nothing"
    )
    page.keyboard.press("/")
    page.keyboard.type(names[away])
    page.keyboard.press("Enter")
    expect(mark(page, away), "the find didn't put the keys on its cell").to_have_attribute(
        "data-here", ""
    )
    closer(page, STEPS[-1])
    panned(before, placed(page), away, "after a find")
    held_in_sight(page, away, "after a find")
    expect(
        page.locator(f'#names [data-name="{away}"]'), "the cell found says no name"
    ).to_have_class(re.compile(r"\bhere\b"))
    page.keyboard.press("Escape")
    # From there the web runs on past the window's top or its foot, whichever is the further.
    low = whole[away][1] > (HEAD + names_read(page).ground[1] - FOOT_ROOM) / 2
    key = "ArrowUp" if low else "ArrowDown"
    trail, beyond = walks_on(page, key, STEPS[-1])
    assert beyond > 0, f"{key} never left the window, proving nothing: {trail}"
    words = WAY_WORDS[WAYS[key][0], WAYS[key][1]]
    expect(foot(page), "the web's end wasn't said").to_contain_text(
        f"Nothing {words} {names[here(page)]}; the keys stay on it."
    )
    for out in (*reversed(STEPS[:-1]), None):
        page.keyboard.press("-")
        closer(page, out)
    assert moved(whole, placed(page)) == {}, "the whole web came back elsewhere"


def to_the_edge(page: Page, key: str) -> str:
    """Walk `key`'s way while a mark in the window lies there, and give the mark next due.

    That mark is the nearest the way holds, and lies off the window with every other mark
    that way: the step to it is one the view follows. The keys rest on the mark before it.
    """
    steps = 0
    while True:
        before, found = placed(page), names_read(page)
        due = ahead(before, here(page), WAYS[key])
        assert due, f"{key} came to the web's end with every mark in the window, proving nothing"
        if all(off_the_window(before[cell], found.ground) for cell in due):
            return min(due, key=lambda cell: due[cell])
        page.keyboard.press(key)
        expect(page.locator("#web"), "the map never came to rest").to_have_attribute(
            "data-state", "settled", timeout=SOON_MS
        )
        steps += 1
        assert steps < MOST_STEPS, f"{key} walked {steps} steps with marks in the window still"


def test_with_less_motion_asked_for_the_view_is_with_the_keys_at_once(fleet_page: Page) -> None:
    page = fleet_page
    page.emulate_media(reduced_motion="reduce")
    for times in STEPS:
        page.keyboard.press("+")
        closer(page, times)
    away = to_the_edge(page, "ArrowRight")
    before = placed(page)
    # Read in the turn of its key: a view that glided to the keys would still be on its way.
    said = page.evaluate(STEPPED_AT_ONCE, "ArrowRight")
    assert here(page) == away, f"the keys stepped to {here(page)}, not {away}"
    assert said == [STEPS[-1], "settled"], f"a step past the window's edge said {said}: it glided"
    panned(before, placed(page), away, "at once")
    held_in_sight(page, away, "at once, with less motion")


def test_a_drag_in_hand_keeps_the_view_though_the_keys_step_out_of_it(fleet_page: Page) -> None:
    page = fleet_page
    for times in STEPS:
        page.keyboard.press("+")
        closer(page, times)
    away = to_the_edge(page, "ArrowRight")
    # He takes hold of the web and has it in hand, a little moved, as the keys step on.
    x, y = page.evaluate(LOW_GROUND)
    page.mouse.move(x, y)
    page.mouse.down()
    page.mouse.move(x + DRAGGED / 2, y, steps=4)
    page.evaluate("() => new Promise(requestAnimationFrame)")
    held = placed(page)
    page.keyboard.press("ArrowRight")
    expect(mark(page, away), "the arrow didn't step the keys past the edge").to_have_attribute(
        "data-here", ""
    )
    page.evaluate("() => new Promise(requestAnimationFrame)")
    closer(page, STEPS[-1])
    assert moved(held, placed(page)) == {}, "the view left the hand that held it for the keys"
    # Let go, the view stays where his hand left it, until a key next lands out of sight.
    page.mouse.up()
    page.evaluate("() => new Promise(requestAnimationFrame)")
    assert moved(held, placed(page)) == {}, "letting go moved the view"
    page.keyboard.press("ArrowLeft")
    page.keyboard.press("ArrowRight")
    expect(mark(page, away), "the arrows didn't come back to the mark").to_have_attribute(
        "data-here", ""
    )
    closer(page, STEPS[-1])
    held_in_sight(page, away, "once the keys stepped there again")


# The cell the map is in on, once it has gone in to one other than `was` and come to rest.
WENT_IN = """(was) => {
  const web = document.querySelector("#web");
  const within = web.dataset.within;
  return within !== undefined && within !== was && web.dataset.state === "settled" && within;
}"""


def test_stepping_out_of_a_cell_that_lies_out_of_the_view_he_had_brings_that_view_to_it(
    fleet_page: Page,
) -> None:
    page = fleet_page
    for times in STEPS:
        page.keyboard.press("+")
        closer(page, times)
    near = placed(page)
    ground = names_read(page).ground
    away = {cell for cell in fleet_needs() if off_the_window(near[cell], ground)}
    assert away, "every cell that needs him is in this view, proving nothing"
    # n goes in to each cell that needs him in turn, and so in time to one out of the view.
    within = ""
    for _ in fleet_needs():
        page.keyboard.press("n")
        within = str(page.wait_for_function(WENT_IN, arg=within, timeout=SOON_MS).json_value())
        if within.removeprefix("c:") in away:
            break
    cell = within.removeprefix("c:")
    assert cell in away, f"n never went in to one of {away}"
    page.keyboard.press("-")
    is_shut(page)
    closer(page, STEPS[-1])
    assert here(page) == cell, f"stepping out left the keys on {here(page)}"
    panned(near, placed(page), cell, "stepping out")
    held_in_sight(page, cell, "stepping out")


# A window as wide as a desk's and far shorter, and how far above the top of the view a mark
# must be due for it to count as lifted out of it, whatever a share of the ground rounds to.
SHORTER = (DESK_SIZE[0], 600)
LIFTED_PX = 40
# Whether the mark of a cell has moved from where it `was` and the map has come to rest.
MOVED_AND_AT_REST = """([cell, was]) => {
  const web = document.querySelector("#web");
  const at = web.querySelector(`#cells [data-key="c:${cell}"]`).getAttribute("transform");
  return web.dataset.state === "settled" && at !== was;
}"""


def test_a_window_made_shorter_under_a_closer_view_keeps_the_keys_mark_in_sight(
    fleet_page: Page,
) -> None:
    page = fleet_page
    whole = placed(page)
    for times in STEPS:
        page.keyboard.press("+")
        closer(page, times)
    near, found = placed(page), names_read(page)
    # The highest mark in plain sight: a shorter window, which keeps each mark its share of
    # the ground, lifts it out of the top of a view left where it was.
    plain = [cell for cell in near if in_plain_sight(near[cell], found)]
    top = min(plain, key=lambda cell: near[cell][1])
    # A press takes the mark and minus steps back out of it, to the view he had: it was in sight.
    mark(page, top).click()
    page.keyboard.press("-")
    closer(page, STEPS[-1])
    expect(mark(page, top), "a press didn't put the keys on the mark").to_have_attribute(
        "data-here", ""
    )
    was = mark(page, top).get_attribute("transform")
    nearer, _ = about(whole, near, [0, 0])
    kept = (SHORTER[1] - HEAD - FOOT_ROOM) / (found.ground[1] - HEAD - FOOT_ROOM)
    laid = HEAD + (whole[top][1] - HEAD) * kept
    due = near[top][1] + (laid - whole[top][1]) * nearer
    assert due < HEAD_LINE - LIFTED_PX, (
        f"{top} would stand {due} px down the shorter window anyway, proving nothing"
    )
    page.set_viewport_size({"width": SHORTER[0], "height": SHORTER[1]})
    page.wait_for_function(MOVED_AND_AT_REST, arg=[top, was], timeout=SOON_MS)
    closer(page, STEPS[-1])
    assert here(page) == top, f"the window resized moved the keys to {here(page)}"
    held_in_sight(page, top, "after the window was made shorter")


# How many presses of plus go from the whole web to the closest view, six times in, how the
# map says that view, and the step back out of it, to the view the last step in left.
TO_CLOSEST = 5
CLOSEST = "6"
OUT_OF_CLOSEST = "5.06"


def test_plus_at_the_closest_view_says_so_anew_at_each_press_until_a_step_back_out(
    fleet_page: Page,
) -> None:
    page = fleet_page
    for _ in range(TO_CLOSEST):
        page.keyboard.press("+")
    closer(page, CLOSEST)
    near = placed(page)
    for said in ("The map goes no closer.", "Still no closer.") * 2:
        page.keyboard.press("+")
        expect(foot(page), "plus at the closest view said nothing new").to_contain_text(said)
    closer(page, CLOSEST)
    assert moved(near, placed(page)) == {}, "plus at the closest view moved the web"
    page.keyboard.press("-")
    closer(page, OUT_OF_CLOSEST)
    expect(foot(page), "a step back out kept the foot's words").not_to_contain_text("no closer")


# How many notches of the wheel, turned at the window's lower right, carry a mark of the
# web's middle off the window.
CARRIED_OFF = 5


def test_plus_goes_closer_about_the_grounds_middle_once_the_wheel_took_the_keys_mark_from_sight(
    fleet_page: Page,
) -> None:
    page = fleet_page
    cell = here(page)
    page.mouse.move(*page.evaluate(LOW_GROUND))
    page.mouse.wheel(0, -CARRIED_OFF * NOTCH)
    page.wait_for_function("() => document.querySelector('#web').dataset.closer !== undefined")
    page.evaluate("() => new Promise(requestAnimationFrame)")
    near, found = placed(page), names_read(page)
    assert off_the_window(near[cell], found.ground), (
        f"the keys' mark is in sight still, at {near[cell]}, proving nothing"
    )
    # The wheel is his hand's, so the view stays where he turned it: the keys draw nothing.
    assert here(page) == cell, f"the wheel moved the keys to {here(page)}"
    page.keyboard.press("+")
    closer(page, CLOSEST)
    width, height = found.ground
    _, off = about(near, placed(page), [width / 2, (HEAD + height - FOOT_ROOM) / 2])
    assert off == {}, f"plus moved marks off the view about the ground's middle, (is, due): {off}"
    assert here(page) == cell, f"plus moved the keys to {here(page)}"


# A pinch on a trackpad as the page hears one, a wheel with Control held, at a point of the
# window: whether the page cancelled it, so the browser zooms nothing of its own.
PINCH_CANCELLED = """([x, y]) => {
  const pinch = new WheelEvent("wheel",
    { deltaY: -12, ctrlKey: true, clientX: x, clientY: y, bubbles: true, cancelable: true });
  document.elementFromPoint(x, y).dispatchEvent(pinch);
  return pinch.defaultPrevented;
}"""
# The pointer the map's ground wears.
GROUND_POINTER = "() => getComputedStyle(document.querySelector('#web')).cursor"


def test_with_a_cell_open_nothing_goes_closer_and_a_pinch_is_still_the_maps_to_cancel(
    fleet_page: Page,
) -> None:
    page = fleet_page
    page.keyboard.press("+")
    closer(page, STEPS[0])
    cell = here(page)
    page.keyboard.press("Enter")
    goes_in(page, cell)
    marks = placed(page)
    at = page.evaluate(OPEN_GROUND)
    page.mouse.move(*at)
    page.mouse.wheel(0, -3 * NOTCH)
    page.keyboard.down("Control")
    page.mouse.wheel(0, -12)
    page.keyboard.up("Control")
    page.keyboard.press("+")
    assert page.evaluate(PINCH_CANCELLED, at), "a pinch over an opened cell's map is the browser's"
    page.evaluate("() => new Promise(requestAnimationFrame)")
    goes_in(page, cell)
    assert moved(marks, placed(page)) == {}, "with a cell open the wheel, a pinch or plus moved it"
    page.keyboard.press("-")
    is_shut(page)
    closer(page, STEPS[0])
    assert page.evaluate(PINCH_CANCELLED, at), "a pinch on the map is the browser's"


def test_the_ground_wears_the_hand_of_a_drag_only_where_a_drag_would_move_the_view(
    fleet_page: Page,
) -> None:
    page = fleet_page
    assert page.evaluate(GROUND_POINTER) != "grab", "the whole web offers a drag"
    page.keyboard.press("+")
    closer(page, STEPS[0])
    assert page.evaluate(GROUND_POINTER) == "grab", "a closer view offers no drag"
    page.keyboard.press("Enter")
    goes_in(page, here(page))
    assert page.evaluate(GROUND_POINTER) != "grab", "with a cell open the ground offers a drag"
    page.keyboard.press("-")
    is_shut(page)
    closer(page, STEPS[0])
    assert page.evaluate(GROUND_POINTER) == "grab", "stepped out, the closer view offers no drag"
    page.keyboard.press("0")
    closer(page, None)
    assert page.evaluate(GROUND_POINTER) != "grab", "the whole web offers a drag once more"


def test_a_press_let_go_off_the_map_is_lifted_so_a_pointer_with_nothing_held_drags_nothing(
    fleet_page: Page,
) -> None:
    page = fleet_page
    page.keyboard.press("+")
    page.keyboard.press("+")
    closer(page, STEPS[1])
    cell = here(page)
    page.keyboard.press("Enter")
    goes_in(page, cell)
    # A drag tried with the cell open, let go over its outline, which hangs over the map.
    x, y = page.evaluate(OPEN_GROUND)
    hung = page.locator("#opened").bounding_box()
    assert hung is not None, "the opened cell's outline isn't drawn"
    page.mouse.move(x, y)
    page.mouse.down()
    page.mouse.move(hung["x"] + hung["width"] / 2, hung["y"] + hung["height"] / 2, steps=4)
    page.mouse.up()
    goes_in(page, cell)
    page.keyboard.press("-")
    is_shut(page)
    closer(page, STEPS[1])
    near = placed(page)
    # The pointer comes back over the map with no button down: the web stays where it is.
    page.mouse.move(x, y, steps=3)
    page.mouse.move(x + DRAGGED, y + DRAGGED / 2, steps=6)
    page.evaluate("() => new Promise(requestAnimationFrame)")
    assert moved(near, placed(page)) == {}, "a pointer with nothing held dragged the web"
    held = page.evaluate("() => document.querySelector('#web').style.cursor")
    assert held == "", f"the map still wears the pointer of a drag in hand: {held}"
    # And the next press is a press: on a mark, wandering a px, it goes in.
    at = near[cell]
    page.mouse.move(*at)
    page.mouse.down()
    page.mouse.move(at[0] + 1, at[1])
    page.mouse.up()
    goes_in(page, cell)


def test_a_press_on_a_mark_goes_in_to_it_and_a_press_on_it_again_comes_back_out(
    page: Page,
) -> None:
    mark(page, BUSIEST).click()
    goes_in(page, BUSIEST)
    expect(page.locator("#web"), "a press didn't give the map the keys").to_be_focused()
    assert here(page) == BUSIEST, "a press didn't put the keys on its mark"
    mark(page, BUSIEST).click()
    is_shut(page)


def opens(page: Page, cell: str) -> None:
    """Open `cell` by its address, as a link to it does, and wait until the map is in on it."""
    page.evaluate("(cell) => { location.hash = `#cell=${encodeURIComponent(cell)}`; }", cell)
    goes_in(page, cell)


# What a cell opened at `found` holds, as it reads, hung from its mark on the map (#opened)
# or under its row in the outline: its name; what it asks under it, in which ink, beside
# the inks the theme's own words draw, and since when, or nothing where it asks nothing;
# what it is for; each row as what it names, what it says of it and where it leads; each
# line said aside as what it is of, its words whole and where each thing it names leads;
# the folder under its place; how it stands, where it asks nothing, then its line of facts;
# its ways out; and what each part under its name is, in the order they come.
OUTLINE_READ = """(found) => {
  const words = (each) => (each?.textContent ?? "").replace(/\\s+/g, " ").trim();
  const hung = document.querySelector(found ?? "#opened");
  const inside = hung.querySelector(":scope > [role=group], :scope > .in");
  const ask = inside.querySelector(":scope > .ask");
  const inkOf = (word) => {
    const probe = document.createElement("i");
    probe.style.color = `var(${word})`;
    document.body.append(probe);
    const ink = getComputedStyle(probe).color;
    probe.remove();
    return ink;
  };
  const less = (each, part) => {
    const copy = each.cloneNode(true);
    copy.querySelector(part)?.remove();
    return words(copy);
  };
  return {
    name: words(hung.querySelector(".name")),
    says: words(hung.firstElementChild.querySelector(".says")),
    ask: ask === null ? null : less(ask, ".since"),
    ink: ask === null ? "" : getComputedStyle(ask).color,
    inks: { asks: inkOf("--asks-words"), alert: inkOf("--alert-words") },
    since: words(ask?.querySelector(".since")),
    purpose: words(inside.querySelector(".for")),
    rows: [...inside.querySelectorAll(":scope > .kid")].map((each) =>
      [words(each.querySelector(".what")), words(each.querySelector(".says")),
        each.getAttribute("href")]),
    asides: [...inside.querySelectorAll(":scope > .aside")].map((each) =>
      [each.classList[1], words(each.querySelector(".said")),
        [...each.querySelectorAll("a")].map((name) => name.getAttribute("href"))]),
    folder: words(inside.querySelector(":scope > .aside > .folder")),
    facts: [...inside.querySelectorAll(":scope > .fact")].map((each) => words(each)),
    ways: [...inside.querySelectorAll(".ways a")].map((each) => words(each)),
    order: [...inside.children].map((each) => each.classList[0]),
  };
}"""


def test_an_opened_cell_says_aside_who_made_it_who_it_talks_with_and_its_place_then_its_facts(
    page: Page,
) -> None:
    opens(page, "TERN01")
    read = page.evaluate(OUTLINE_READ)
    assert read["name"] == "Mend The Sails", f"the outline was named {read['name']}"
    # It asks nothing, so it has no line under its name: what its turn does is a quiet line
    # over its facts.
    assert read["ask"] is None, f"a cell at work was given a line to ask in: {read['ask']}"
    assert read["rows"] == [], f"a cell that keeps nothing has rows: {read['rows']}"
    made, talk, place = read["asides"]
    assert made[0] == "made", f"its first line aside is {made}"
    assert re.fullmatch(rf"made by {NAMED[BUSIEST]} \d+d ago", made[1]), f"its making read {made}"
    assert made[2] == [f"#cell={BUSIEST}"], f"its maker's name led to {made[2]}"
    # Who made it is named once: among those it talks with it is said as its maker.
    assert talk == [
        "talk",
        f"talks with {NAMED['TERN03']} and its maker · 10 notes this hour",
        ["#cell=TERN03"],
    ], f"its talk read {talk}"
    assert place == ["place", "harbour", ["../code/#repo=harbour"]], f"its place read {place}"
    assert read["facts"] == [
        "Stitch the jib",
        "context 8% of 1M · 12 turns and $1.25 today at list prices",
    ], f"its facts read {read['facts']}"
    assert read["ways"] == ["the launcher o", "its window g", "Code c"]
    assert read["order"] == ["ways", "aside", "aside", "aside", "fact", "fact"], (
        f"its ways out don't come before what is said aside: {read['order']}"
    )


def test_the_busiest_cell_names_the_two_it_talks_with_most_and_counts_the_rest(
    page: Page,
) -> None:
    opens(page, BUSIEST)
    talk = [each for each in page.evaluate(OUTLINE_READ)["asides"] if each[0] == "talk"]
    assert talk == [
        [
            "talk",
            f"talks with {NAMED['TERN01']} · {NAMED['TERN02']} and 2 more · 14 notes this hour",
            ["#cell=TERN01", "#cell=TERN02"],
        ]
    ], f"its talk read {talk}"


# The folder a cell works in is longer than any line, and stood in the mono beside its
# repository as large as the cell's own name; then it was what resting on the place said
# and nothing else, which a phone and the keys never heard. It is the quiet line under its
# place, and the place's own line is the repository and the tree, a tree sprouted for new
# work said to its stamp, its tail being in the folder under it.
def test_a_cells_folder_is_the_line_under_its_place_and_what_resting_on_the_place_says(
    page: Page, node: StandIn
) -> None:
    tree: Record = {"repo": "github:skiff/harbour", "branch": "sprout-1796500007919-0a1b2c3d"}
    folder = "/home/tester/trees/w-sprout-1796500007919-0a1b2c3d/src/harbour"
    node.tell(
        "cell", changed=[{"key": "cell:GULL01", "repo": "harbour", "trees": [tree], "cwd": folder}]
    )
    opens(page, "GULL01")
    place = page.locator("#opened .aside.place a")
    expect(place, "the tree was never said").to_have_text(
        "harbour · sprout-1796500007919", timeout=SOON_MS
    )
    expect(place, "resting on its place doesn't say its folder").to_have_attribute(
        "title", "~/trees/w-sprout-1796500007919-0a1b2c3d/src/harbour"
    )
    read = page.evaluate(OUTLINE_READ)
    assert read["folder"] == "~/trees/w-sprout-1796500007919-0a1b2c3d/src/harbour", (
        f"under its place it reads {read['folder']!r}"
    )
    said = [each[1] for each in read["asides"]]
    assert said[-1] == "harbour · sprout-1796500007919", f"its place's own line reads {said[-1]}"
    assert not any("0a1b2c3d" in each for each in said), f"a line says its tree's tail: {said}"
    drawn = page.locator("#opened").inner_text()
    assert drawn.count("/src/harbour") == 1, f"its folder is drawn other than once: {drawn}"


def test_a_cell_in_a_tree_names_it_and_leads_to_its_repository_in_the_launcher_and_on_code(
    page: Page, node: StandIn
) -> None:
    # A tree says its repository whole, by the place that keeps it, where the cell says its
    # last part alone.
    tree: Record = {"repo": "github:skiff/harbour", "branch": "joel/sails"}
    node.tell("cell", changed=[{"key": "cell:GULL01", "repo": "harbour", "trees": [tree]}])
    opens(page, "GULL01")
    place = page.locator("#opened .aside.place a")
    expect(place, "the tree was never said").to_have_text("harbour · sails", timeout=SOON_MS)
    expect(place, "its place didn't lead to the launcher's repository").to_have_attribute(
        "href", "mycelium:repository/github:skiff/harbour"
    )
    expect(page.locator('#opened .ways [data-way="c"]'), "Code misread").to_have_attribute(
        "href", "../code/#repo=skiff%2Fharbour"
    )


def test_a_cell_that_needs_him_opens_on_what_it_asks_and_since_when(page: Page) -> None:
    opens(page, NEEDS)
    read = page.evaluate(OUTLINE_READ)
    assert read["ask"] == "Which thread: the waxed or the plain?", f"it asked {read['ask']}"
    assert read["ink"] == read["inks"]["asks"], (
        f"what it asks is drawn in {read['ink']}, not the ink of who must act, {read['inks']}"
    )
    assert read["says"] == "", f"what it asks is said beside its name too: {read['says']}"
    # Its last turn ended on 16 November, said with its year once that is no longer this one.
    assert re.fullmatch(r"since 16 Nov\D.*at \d\d:\d\d", read["since"]), (
        f"since when read {read['since']}"
    )
    # Since when is said once, with what it asks: its facts are its context and its turns.
    assert read["facts"] == ["context 4% of 1M · 6 turns and $0.75 today at list prices"], (
        f"its facts read {read['facts']}"
    )
    assert read["order"][:2] == ["ask", "ways"], f"under its name come {read['order']}"
    # Its maker is all it talks with, and is named once.
    made, talk = read["asides"][:2]
    assert re.fullmatch(rf"made by {NAMED[BUSIEST]} \d+d ago", made[1]), f"its making read {made}"
    assert talk == ["talk", "talks with its maker alone · 3 notes this hour", []], (
        f"its talk read {talk}"
    )


def test_a_cell_that_is_stuck_opens_on_that_in_the_alerts_ink(page: Page) -> None:
    opens(page, STUCK)
    read = page.evaluate(OUTLINE_READ)
    assert read["ask"] == "stuck, waiting to be resumed", f"it opened on {read['ask']}"
    assert read["ink"] == read["inks"]["alert"], (
        f"that it is stuck is drawn in {read['ink']}, not the alert's ink, {read['inks']}"
    )
    assert read["since"].startswith("since 16 Nov"), f"since when read {read['since']}"


# node.json's forages: the cell that needs him says what it is for and keeps one plan; the
# busiest quotes its keeper over three lines in capitals and keeps two plans, research and a
# report, told out of order; one says nothing; and the rest, as cells of another machine, have
# none.
PURPOSE = (
    "Mends the torn seam of the mainsail and its two patches before the boats go out in spring."
)
QUOTED = 'Their keeper said at 09:15: "RIG THE SKIFF FOR THE SEASON BEFORE THE FIRST TIDE.'
SAYS_NOTHING = "TERN03"
FORAGELESS = "TERN01"
# What an opened cell says of its forage, as it is drawn: what it is for, with how many lines
# it takes, whether the page cut it and how far under its ways out it starts; each row of
# a document it keeps, with how many of its bars are ticked and not, the face its count is
# set in beside the mono's own, and whether it is anything a key or a press could land on;
# how far under its ways out what follows them starts; and whether its words run past its
# side.
KEPT_READ = """() => {
  const words = (each) => (each?.textContent ?? "").replace(/\\s+/g, " ").trim();
  const hung = document.querySelector("#opened");
  const line = hung.querySelector(".ways").getBoundingClientRect();
  const said = hung.querySelector(".for");
  const bars = (path) => (path?.getAttribute("d") ?? "").split("M").length - 1;
  const under = (each) => Math.round(each.getBoundingClientRect().top - line.bottom);
  return {
    purpose: said === null ? null : {
      words: words(said),
      by: said.dataset.saidBy,
      lines: Math.round(said.getBoundingClientRect().height /
        Number.parseFloat(getComputedStyle(said).lineHeight)),
      cut: [said, ...said.children].some((each) => each.scrollHeight > each.clientHeight + 1),
      under: under(said),
    },
    kept: [...hung.querySelectorAll(".kid:has(> .steps)")].map((each) => ({
      name: words(each.querySelector(".what")),
      by: each.querySelector(".what").dataset.saidBy,
      says: words(each.querySelector(".says")),
      ticked: bars(each.querySelector(".bars .ticked")),
      open: bars(each.querySelector(".bars path:not(.ticked)")),
      face: getComputedStyle(each.querySelector(".count")).fontFamily,
      lands: each.matches("a, button, [tabindex], [role=treeitem], [role=option]"),
    })),
    mono: getComputedStyle(document.querySelector("#asof")).fontFamily,
    first: hung.querySelector(".ways + *") === null ? null
      : under(hung.querySelector(".ways + *")),
    wide: hung.scrollWidth - hung.clientWidth,
  };
}"""
# How far under its ways out an opened cell's purpose may start: the kit's --mark, half a
# rem, at the most.
ROWS_UNDER_PX = 8
# Words that would say a plan is over, or how far through it is as a share.
OVER_OR_A_SHARE = re.compile(r"done|%|percent|finished|complete", re.IGNORECASE)


def test_an_opened_cell_says_what_it_is_for_after_its_ways_out_and_its_plan_as_a_row_of_bars(
    page: Page,
) -> None:
    opens(page, NEEDS)
    read = page.evaluate(KEPT_READ)
    said = read["purpose"]
    assert said is not None, "the cell said nothing of what it is for"
    assert said["words"] == PURPOSE, f"it said it is for {said['words']}"
    assert said["by"] == "its hypha", f"its purpose was marked as said by {said['by']}"
    assert (said["lines"], said["cut"]) == (1, False), f"a purpose that fits was drawn as {said}"
    assert 0 <= said["under"] <= ROWS_UNDER_PX, f"it starts {said['under']} px under its ways out"
    assert read["kept"] == [
        {
            "name": "Mend the Seam",
            "by": "its hypha",
            "says": "plan · 7 of 12 steps",
            "ticked": 7,
            "open": 5,
            "face": read["mono"],
            "lands": False,
        }
    ], f"its plan was drawn as {read['kept']}"
    whole = page.evaluate(OUTLINE_READ)
    assert whole["rows"] == [["Mend the Seam", "plan · 7 of 12 steps", None]], (
        f"its rows are {whole['rows']}"
    )
    assert whole["order"] == ["ask", "ways", "for", "kid", "aside", "aside", "aside", "fact"], (
        f"its parts come as {whole['order']}"
    )


def test_a_cell_keeping_several_documents_gives_each_a_row_plans_first_and_says_only_steps(
    page: Page,
) -> None:
    opens(page, BUSIEST)
    kept = page.evaluate(KEPT_READ)["kept"]
    drawn = [[each["name"], each["says"], each["ticked"], each["open"]] for each in kept]
    assert drawn == [
        ["Step the Mast", "plan · 19 of 19 steps", 19, 0],
        # More steps than a strip has bars: twenty, ticked in its share.
        ["Bend On the Sails and Reeve Every Sheet", "plan · 3 of 24 steps", 3, 17],
        ["Hemp or Manila", "research", 0, 0],
        ["Where the Rig Stood", "report · 1 of 1 step", 1, 0],
    ], f"what it keeps was drawn as {drawn}"
    said = " ".join(each["says"] for each in kept)
    assert not OVER_OR_A_SHARE.search(said), f"a plan with every step ticked was said as {said}"


@pytest.mark.parametrize("size", SIZES)
def test_a_purpose_of_several_lines_in_capitals_is_cut_by_the_page_at_two(
    browser: Browser, served: Served, size: tuple[int, int]
) -> None:
    with visiting(browser, home(served), size) as tab:
        tab.first(lambda page: drawn_whole(page, MARKS))
        opens(tab.page, BUSIEST)
        read = tab.page.evaluate(KEPT_READ)
        said = read["purpose"]
        assert said is not None, "the cell said nothing of what it is for"
        assert said["words"].startswith(QUOTED), f"its purpose read {said['words']}"
        assert (said["lines"], said["cut"]) == (2, True), f"at {size} it was drawn as {said}"
        assert read["wide"] <= 0, f"at {size} its words run {read['wide']} px past its side"


@pytest.mark.parametrize("cell", [SAYS_NOTHING, FORAGELESS])
def test_a_cell_with_no_purpose_and_no_plan_shows_neither_line_and_no_room_for_one(
    page: Page, cell: str
) -> None:
    opens(page, cell)
    read = page.evaluate(KEPT_READ)
    assert read["purpose"] is None, f"a cell with no purpose written said {read['purpose']}"
    assert read["kept"] == [], f"a cell that keeps nothing drew {read['kept']}"
    assert read["first"] == 0, f"what follows its ways out starts {read['first']} px under them"


def test_a_purpose_written_and_a_step_ticked_follow_the_node_and_go_with_its_forage(
    page: Page, node: StandIn
) -> None:
    opens(page, FORAGELESS)
    plan: Record = {"id": "PLAN-20261102-JIB", "kind": "plan", "title": "Stitch the Jib"}
    written: Record = {
        "key": f"forage:{FORAGELESS}",
        "cell": FORAGELESS,
        "purpose": "Stitches the jib before the wind turns.",
        "documents": [{**plan, "ticked": 1, "open": 1}],
    }
    node.tell("forage", changed=[written])
    expect(page.locator("#opened .for"), "a purpose written never showed").to_have_text(
        "Stitches the jib before the wind turns.", timeout=SOON_MS
    )
    count = page.locator("#opened .steps .count")
    expect(count, "its plan never showed").to_have_text("plan · 1 of 2 steps")
    ticked: Record = {"key": written["key"], "documents": [{**plan, "ticked": 2, "open": 0}]}
    node.tell("forage", changed=[ticked])
    expect(count, "a step ticked never showed").to_have_text("plan · 2 of 2 steps", timeout=SOON_MS)
    node.tell("forage", gone=[str(written["key"])])
    expect(page.locator("#opened .for"), "a forage gone left its purpose").to_have_count(
        0, timeout=SOON_MS
    )
    expect(page.locator("#opened .steps"), "and its plan's row").to_have_count(0)


# The busiest cell's forage with seven plans, each with steps, and how many rows that is: as
# many as a cell's documents are listed in before the rest are counted.
MANY_KEPT: Record = {
    "key": f"forage:{BUSIEST}",
    "documents": [
        {"id": f"PLAN-{nth}", "kind": "plan", "title": f"Reeve Sheet {nth}", "ticked": nth}
        for nth in range(1, 8)
    ],
}
KEPT_ROWS = 7


def test_on_a_phone_an_opened_cell_stays_in_sight_over_an_outline_that_scrolls_to_its_facts(
    browser: Browser, served: Served, node: StandIn
) -> None:
    with visiting(browser, home(served), PHONE_SIZE) as tab:
        tab.first(lambda page: drawn_whole(page, MARKS))
        page = tab.page
        opens(page, BUSIEST)
        hung = page.locator("#opened")
        cell, outline = mark(page, BUSIEST).bounding_box(), hung.bounding_box()
        assert cell is not None, "the opened cell's mark isn't drawn"
        assert outline is not None, "its outline isn't drawn"
        assert cell["y"] + cell["height"] <= outline["y"], (
            f"its outline, from {outline['y']} px, covers its own mark, down to "
            f"{cell['y'] + cell['height']} px"
        )
        room = PHONE_SIZE[1] - FOOT_ROOM
        assert outline["y"] + outline["height"] <= room, (
            f"its outline runs to {outline['y'] + outline['height']} px, under the foot's {room}"
        )
        # Its ways out come before all it holds, so they are in sight with nothing scrolled.
        ways = hung.locator(".ways a").last
        reached = ways.bounding_box()
        assert reached is not None, "its last way out isn't drawn"
        assert reached["y"] + reached["height"] <= room, "its ways out aren't in sight at once"
        assert hung.evaluate("(panel) => panel.scrollTop") == 0, "it opened scrolled"
        # Its facts are the last of it, under seven rows of what it keeps: scrolled to.
        node.tell("forage", changed=[MANY_KEPT])
        expect(hung.locator(".kid"), "its documents never came").to_have_count(
            KEPT_ROWS, timeout=SOON_MS
        )
        facts = hung.locator(".fact").last
        facts.scroll_into_view_if_needed()
        last = facts.bounding_box()
        assert last is not None, "its facts aren't drawn"
        assert last["y"] + last["height"] <= room, "its facts can't be scrolled to"
        # A reading draws the opened cell again, and leaves its reader where they scrolled to.
        scrolled = hung.evaluate("(panel) => panel.scrollTop")
        assert scrolled > 0, "the outline fit its room, so nothing was scrolled"
        node.tell("cell", changed=[WORKING])
        expect(mark(page, "TERN03").locator(".cell"), "the reading was never drawn").to_have_class(
            re.compile(r"\bmoving\b"), timeout=SOON_MS
        )
        again = hung.evaluate("(panel) => panel.scrollTop")
        assert again == scrolled, f"a reading scrolled the outline from {scrolled} px to {again}"


def test_a_name_said_aside_in_an_opened_cell_leads_to_its_cell(page: Page) -> None:
    opens(page, NEEDS)
    maker = page.locator("#opened .aside.made a")
    expect(maker, "who made it isn't a name said aside").to_have_text(NAMED[BUSIEST])
    maker.click()
    goes_in(page, BUSIEST)
    expect(page.locator("#opened .name"), "the row's cell wasn't opened").to_have_text(
        NAMED[BUSIEST]
    )


def test_a_receptor_opens_to_the_cells_it_fed_and_offers_no_way_out(
    page: Page, node: StandIn
) -> None:
    opens(page, RECEPTOR)
    read = page.evaluate(OUTLINE_READ)
    assert read["name"] == "Calls", f"the receptor was named {read['name']}"
    assert read["ask"] is None, f"a receptor, which asks nothing, asked {read['ask']}"
    assert read["facts"] == [
        "nothing heard today",
        "no cell took what it heard in the last ten minutes",
    ], f"its facts read {read['facts']}"
    assert read["rows"] == [], f"a receptor that fed no cell listed {read['rows']}"
    assert read["ways"] == [], f"a receptor, which is never talked to, offered {read['ways']}"
    node.tell("fed", changed=[feeding(BUSIEST)])
    expect(page.locator("#opened .kid"), "the cell it fed got no row").to_have_count(
        1, timeout=SOON_MS
    )
    read = page.evaluate(OUTLINE_READ)
    # The cell is a cell's row: what it does, under its own mark, and what ties it to the
    # receptor said once, in the fact under it.
    assert read["rows"] == [[NAMED[BUSIEST], "Run the harbour's checks", f"#cell={BUSIEST}"]]
    assert read["facts"][-1] == "1 cell took what it heard in the last ten minutes", read["facts"]
    expect(
        page.locator("#opened .kid.cell .mk .cell"), "it wears no mark of its own"
    ).to_have_class(f"cell {DRAWN[BUSIEST]}")


# How the name and the phrase of the thing at `found` are set: its name's size, weight
# and ink, and its phrase's size, slant and ink.
ROW_SET = """(found) => {
  const row = document.querySelector(found);
  const [name, says] = [":scope > :is(.name, .what)", ":scope > .says"]
    .map((part) => getComputedStyle(row.querySelector(part)));
  return {
    name: [name.fontSize, name.fontWeight, name.fontVariationSettings, name.color],
    says: [says.fontSize, says.fontStyle, says.color],
  };
}"""


# A receptor's cells, and a husk's, stood under its name at the size of a row's but in
# none of its weight or its ink: neither a row of the list nor a line said aside. Each is a
# cell's row, and is set as one is at rest in the list.
def test_the_cells_a_receptor_fed_and_a_husk_made_read_as_a_cells_row_at_rest_does(
    page: Page, node: StandIn
) -> None:
    node.tell("fed", changed=[feeding(BUSIEST)])
    node.tell("cell", changed=[MADE_BY_A_HUSK])
    at_rest(page, MARKS + 1)
    outlined(page)
    # A cell at work is a row of its fold, which holds nothing: no row steps back for it.
    row(page, "f:moving").locator(":scope > :first-child").click()
    quiet = row(page, f"c:{FORAGELESS}")
    expect(quiet, "the fold never opened to its cells").to_be_visible(timeout=SOON_MS)
    at_rest_set = page.evaluate(ROW_SET, f'#outline [data-id="c:{FORAGELESS}"] > .line')
    page.keyboard.press(".")
    for thing, held in ((RECEPTOR, "a receptor fed"), (HUSK, "a husk made")):
        opens(page, thing)
        expect(page.locator("#opened .kid.cell"), f"the cell {held} got no row").to_have_count(
            1, timeout=SOON_MS
        )
        inside = page.evaluate(ROW_SET, "#opened .kid.cell")
        assert inside == at_rest_set, (
            f"the cell {held} is set as {inside}, and a cell's row at rest as {at_rest_set}"
        )
        page.keyboard.press("-")
        is_shut(page)


def test_a_husk_opens_to_the_cells_it_made(page: Page, node: StandIn) -> None:
    node.tell("cell", changed=[MADE_BY_A_HUSK])
    at_rest(page, MARKS + 1)
    opens(page, HUSK)
    read = page.evaluate(OUTLINE_READ)
    assert read["name"] == "A cell that has ended", f"the husk was named {read['name']}"
    assert read["facts"] == ["it made 1 cell still here"], f"its facts read {read['facts']}"
    assert read["rows"] == [["Paint The Hull", "waiting for its next word", "#cell=GULL01"]]
    assert read["ways"] == [], f"a cell that has ended offered {read['ways']}"


# What holds focus in an opened cell, by the part of it that holds it: a way out by its key,
# a name said aside by what its line is of, and else as FOCUSED names it.
FOCUSED_IN = f"""() => {{
  const on = document.activeElement;
  const aside = on.closest(".aside");
  return on.dataset.way ?? (aside === null ? ({FOCUSED})() : aside.classList[1]);
}}"""


def test_tab_from_the_map_reaches_an_opened_cells_ways_then_what_is_said_aside_then_the_foot(
    page: Page,
) -> None:
    opens(page, NEEDS)
    page.locator("#web").focus()
    # Its three ways out, then its maker's name and its place, said aside, then the foot: what
    # it asks, what it is for and its plan's row are words and a drawing, which lead nowhere,
    # so no stop; and its maker is all it talks with, so that line names no one.
    reached: list[str] = []
    for _ in range(6):
        page.keyboard.press("Tab")
        reached.append(page.evaluate(FOCUSED_IN))
    assert reached == ["o", "g", "c", "made", "place", "needs"], f"Tab stopped at {reached}"


# The cell a day's realm rests its keys on: the busiest that needs him, which leads a work.
DAY_RESTS = address(GROWN_NEEDS[0])
# How many names a desk's window says round an opened cell, and a phone's.
NEIGHBOURS = {DESK_SIZE[0]: 12, PHONE_SIZE[0]: 3}
# The most ink the ground may keep under an opened cell's outline, from 0 to 255: its edges
# are soft, so a line near one is only mostly cleared, and a lit one is painted at 191 or more.
CLEARED = 48
# What stands round an opened cell's outline: how many marks stand with the cell and how
# many fell back, each name said and each lying under the outline, and the most ink the
# canvas kept under each row of the outline.
ROUND_THE_OUTLINE = f"""() => {{
  {PAINTED}
  const hung = document.querySelector("#opened").getBoundingClientRect();
  const names = [...document.querySelectorAll("#names [data-name]")];
  const under = names.filter((each) => {{
    const box = each.getBoundingClientRect();
    return box.right > hung.left && box.left < hung.right &&
      box.bottom > hung.top && box.top < hung.bottom;
  }});
  const rows = [...document.querySelectorAll(
    "#opened :is(.line, .ask, .kid, .aside, .fact, .ways)")];
  return {{
    own: document.querySelectorAll("#cells .mark:not(.recedes)").length,
    back: document.querySelectorAll("#cells .recedes").length,
    names: names.map((each) => each.dataset.name),
    under: under.map((each) => each.dataset.name),
    inked: Math.max(...rows.map((each) => {{
      const box = each.getBoundingClientRect();
      return ink(box.left, box.top, box.width, box.height)[3];
    }})),
  }};
}}"""


@pytest.mark.parametrize("size", SIZES)
def test_a_days_cell_opened_stands_with_its_own_over_ground_cleared_under_its_outline(
    browser: Browser, day_served: Served, size: tuple[int, int]
) -> None:
    with visiting(browser, home(day_served), size) as tab:
        tab.first(lambda page: drawn_whole(page, DAY_MARKS))
        page = tab.page
        page.keyboard.press("Enter")
        goes_in(page, DAY_RESTS)
        found = page.evaluate(ROUND_THE_OUTLINE)
        own = len(own_of(grown(DAY_CELLS, DAY_PAIRS), DAY_RESTS))
        assert found["own"] == own, f"{found['own']} marks stood with a cell of {own}"
        assert found["back"] == DAY_MARKS - own, f"{found['back']} marks fell back"
        # A neighbour is named only where its name lies clear, so a phone, with the opened
        # cell's ties all round it, may name none.
        named = len(found["names"])
        fewest = 1 if size == DESK_SIZE else 0
        assert fewest <= named <= NEIGHBOURS[size[0]], f"the map named {named} of its neighbours"
        assert found["under"] == [], f"names lie under its outline: {found['under']}"
        assert found["inked"] <= CLEARED, f"a line runs under its outline, as solid as {found}"


# How many of the canvas's pixels are painted solidly in the page's tint: the ties of the
# cell the keys are on at rest, and of the cell opened while one is.
TINTED = f"""() => {{
  {PAINTED}
  {INKS}
  let tinted = 0;
  for (let at = 0; at < pixels.length; at += 4) {{
    if (pixels[at + 3] >= 150 && inkOf(pixels[at], pixels[at + 1], pixels[at + 2]) === "tint") {{
      tinted += 1;
    }}
  }}
  return tinted;
}}"""


def test_the_lit_ties_stay_the_opened_cells_own_while_the_keys_walk_its_neighbours(
    browser: Browser, day_served: Served
) -> None:
    with visiting(browser, home(day_served)) as tab:
        tab.first(lambda page: drawn_whole(page, DAY_MARKS))
        page = tab.page
        # The lit ties are the cursor's, so none is lit once it is on a cell with none, which a
        # find takes it to.
        rested_on(page)
        assert page.evaluate(TINTED) > 0, "the ties of the cell the keys took weren't lit"
        page.keyboard.press("/")
        page.keyboard.type(f"Hand {DAY_CELLS - 1} Of The Crew")
        page.keyboard.press("Enter")
        page.keyboard.press("Escape")
        assert here(page) == address(DAY_CELLS - 1), f"the find went to {here(page)}"
        assert page.evaluate(TINTED) == 0, "ties stayed lit with the keys on a cell that has none"
        opens(page, DAY_RESTS)
        lit = page.evaluate(TINTED)
        assert lit > 0, "the opened cell's ties weren't lit"
        own = page.locator("#cells [data-within]")
        # Two ways that are no opposites, so no step is one coming back (walk.ts).
        for key in ("ArrowLeft", "ArrowUp"):
            for cell in walks(page, key):
                expect(mark(page, cell), f"{key} walked off its own to {cell}").to_have_attribute(
                    "data-within", f"c:{DAY_RESTS}"
                )
        assert here(page) != DAY_RESTS, "the keys never left the opened cell, proving nothing"
        still = page.evaluate(TINTED)
        # A name's plate moves with the keys and knocks a little of a line out, and no more.
        assert abs(still - lit) < lit / 10, f"walking its neighbours lit {still} px, not {lit}"
        assert own.count() > 1, "the opened cell stood alone"


# Each mark that stands with the opened cell, judged from where it is drawn, apart from the
# page's own reckoning (view.ts's seen): hidden where its middle is off the window or under
# the outline's own box; plain where it stands in the window well clear of its edges, the
# outline, the head's words and the foot, by more than the ground clears round each; and
# whether the page says the arrows reach it (data-within). A narrow window clears all the
# ground from the outline down.
IN_SIGHT = """() => {
  const box = (found) => document.querySelector(found).getBoundingClientRect();
  const hung = box("#opened");
  const head = { right: Math.max(box("#title").right, box(".purpose").right),
    bottom: box(".purpose").bottom };
  const narrow = innerWidth < 1024;
  return [...document.querySelectorAll("#cells .mark:not(.recedes)")].map((each) => {
    const shape = each.querySelector(".cell").getBoundingClientRect();
    const [x, y] = [shape.left + shape.width / 2, shape.top + shape.height / 2];
    const off = x < 0 || x > innerWidth || y < 0 || y > innerHeight;
    const under = x > hung.left && x < hung.right && y > hung.top && y < hung.bottom;
    const clearOfHung = narrow
      ? y < hung.top - 64
      : x < hung.left - 64 || x > hung.right + 64 || y < hung.top - 64 || y > hung.bottom + 260;
    const clearOfHead = narrow ? y > head.bottom + 40 : x > head.right + 40 || y > head.bottom + 40;
    const inside = x > 16 && x < innerWidth - 16 && y > 0 && y < innerHeight - 84;
    return {
      cell: each.dataset.key.slice(2),
      name: each.getAttribute("aria-label").split(",")[0],
      hidden: off || under,
      plain: inside && clearOfHung && clearOfHead,
      reached: each.dataset.within !== undefined,
    };
  });
}"""
# Two ways and the opposite of each, in an order where the first step of a walk is never
# the opposite of the step before it, which would be that step retraced (walk.ts).
ARROWS = (("ArrowLeft", "ArrowRight"), ("ArrowUp", "ArrowDown"))


@pytest.mark.parametrize("size", SIZES)
def test_the_keys_walk_only_to_marks_in_sight_and_a_find_still_reaches_the_rest(
    browser: Browser, day_served: Served, size: tuple[int, int]
) -> None:
    with visiting(browser, home(day_served), size) as tab:
        tab.first(lambda page: drawn_whole(page, DAY_MARKS))
        page = tab.page
        page.keyboard.press("Enter")
        goes_in(page, DAY_RESTS)
        own: list[dict[str, object]] = page.evaluate(IN_SIGHT)
        hidden = {str(each["cell"]) for each in own if each["hidden"]}
        assert hidden, "every mark of the opened cell's own is in sight, proving nothing"
        reached = {str(each["cell"]) for each in own if each["reached"]}
        assert reached & hidden == set(), f"the arrows reach marks out of sight: {reached & hidden}"
        plain = {str(each["cell"]) for each in own if each["plain"]}
        assert plain - reached == set(), f"the arrows pass marks in plain sight: {plain - reached}"
        assert len(plain) > 1, "no mark but the cell stands in plain sight, proving nothing"
        # Each way from the cell as far as it goes, then back the other, every step to the
        # nearest mark the arrows reach.
        landed: set[str] = set()
        for key, back in ARROWS:
            trail = [here(page), *walks(page, key)]
            if len(trail) > 1:
                page.keyboard.press(back)
                expect(
                    mark(page, trail[-2]), f"{back} after {key} didn't come straight back"
                ).to_have_attribute("data-here", "")
            landed.update(trail[1:], walks(page, back))
        assert landed - reached == set(), f"the arrows landed out of reach: {landed - reached}"
        assert len(landed) > 1, "the arrows landed on one mark at most, proving nothing"
        # Where no mark in sight lies that way the page says so, as it does of any way.
        page.keyboard.press(ARROWS[-1][1])
        expect(foot(page), "nothing in sight that way wasn't said").to_contain_text(
            "; the keys stay on it."
        )
        # A find still goes to a mark out of sight, by its name, and the arrows walk on from it
        # to marks in sight alone.
        crew = [each for each in own if each["hidden"] and str(each["name"]).startswith("Hand")]
        assert crew, f"no hand of a crew stands out of sight to find by name: {hidden}"
        away = crew[0]
        page.keyboard.press("/")
        page.keyboard.type(str(away["name"]))
        page.keyboard.press("Enter")
        page.keyboard.press("Escape")
        assert here(page) == away["cell"], f"the find went to {here(page)}, not {away['cell']}"
        for key in ("ArrowRight", "ArrowDown", "ArrowLeft", "ArrowUp"):
            page.keyboard.press(key)
            assert here(page) in reached | {away["cell"]}, f"{key} landed on {here(page)}"
        goes_in(page, DAY_RESTS)


# The outline's rows on node.json's realm, top to bottom: the cell that needs him, the one
# stuck, the machine in trouble, a fold for each way the rest stand, and last the realm's
# balance and what was spent today.
OUTLINE = [
    f"c:{NEEDS}",
    f"c:{STUCK}",
    "m:osprey",
    "f:moving",
    "f:quiet",
    "f:dormant",
    "f:receptor",
    "balance",
    "spend",
]
OPEN = re.compile(r"\bopen\b")
ROWS = """() => [...document.querySelectorAll("#outline [role=treeitem]")]
  .map((each) => each.dataset.id)"""


def outlined(page: Page) -> None:
    """Press . on the map and find the outline standing in its place, the keys in it."""
    page.keyboard.press(".")
    expect(page.locator("html"), ". didn't show the outline").to_have_attribute(
        "data-view", "outline"
    )
    expect(page.locator("#outline"), "the outline didn't take the keys").to_be_focused()


def rows(page: Page) -> list[str]:
    """Give the outline's rows as the eye reads them, each by its id."""
    ids: list[str] = page.evaluate(ROWS)
    return ids


def row(page: Page, name: str) -> Locator:
    """Find the outline's row named `name`."""
    return page.locator(f'#outline [role=treeitem][data-id="{name}"]')


def on_row(page: Page) -> str:
    """Give the id of the row the outline's cursor is on."""
    return page.locator("#outline [role=treeitem].here").get_attribute("data-id") or ""


def balance_read(page: Page, words: str = "even") -> None:
    """Wait until the outline's Balance row says `words`.

    The balance is watched apart from the cells, so the map is drawn before it is heard and
    it comes with a later reading.
    """
    says = row(page, "balance").locator(":scope > .line .says")
    expect(says, f"the balance never read {words}").to_have_text(words, timeout=SOON_MS)


def said_of(of: Locator) -> str:
    """Give what a row's own line says, a space between its parts.

    Its words as they are written, which is what a screen reader says and a copy takes: a
    fold's name is drawn in capitals by the sheet, and is no shout.
    """
    parts = of.locator(":scope > :is(.line, .kid) > span:not(.g)").all_text_contents()
    return " ".join(part for part in parts if part)


def test_dot_shows_the_same_cells_as_an_outline_and_dot_again_the_map(page: Page) -> None:
    marks = placed(page)
    outlined(page)
    expect(page.locator("#web"), "the map stood beside the outline").to_be_hidden()
    assert rows(page) == OUTLINE, f"the outline's rows read {rows(page)}"
    expect(page.get_by_role("tree"), "the outline is no tree").to_have_count(1)
    expect(page.get_by_role("treeitem"), "a row is no tree's item").to_have_count(len(OUTLINE))
    assert on_row(page) == OUTLINE[0], "the outline's cursor didn't start on its first row"
    expect(row(page, OUTLINE[0]), "the row didn't say it holds the cursor").to_have_attribute(
        "aria-selected", "true"
    )
    expect(page.locator("#outline-way"), "the way back wasn't named").to_have_text("As a map .")
    page.keyboard.press(".")
    expect(page.locator("html"), ". didn't bring the map back").not_to_have_attribute(
        "data-view", "outline"
    )
    expect(page.locator("#web"), "the map didn't take the keys back").to_be_focused()
    at_rest(page)
    assert moved(marks, placed(page)) == {}, "the outline and back moved the map"


def test_the_outline_says_each_row_in_a_phrase_with_balance_and_spend_last(page: Page) -> None:
    outlined(page)
    balance_read(page)
    said = {name: said_of(row(page, name)) for name in rows(page)}
    needs, stuck, machine = said[f"c:{NEEDS}"], said[f"c:{STUCK}"], said["m:osprey"]
    assert needs.startswith("Mend The Sails Which thread: the waxed or the plain?"), needs
    assert stuck.startswith("Chart The Harbour stuck, waiting to be resumed"), stuck
    # A machine's row says how many cells it holds and why it wants tending, and no more.
    assert machine == "osprey 3 cells; cpu short", machine
    assert said["f:moving"].startswith("At work 2 cells"), said["f:moving"]
    assert said["f:quiet"].startswith("Waiting 2 cells"), said["f:quiet"]
    assert said["f:dormant"] == "Parked 1 cell", said["f:dormant"]
    assert said["f:receptor"] == "Receptors 1 cell", said["f:receptor"]
    assert said["balance"] == "Balance even", said["balance"]
    assert said["spend"] == "Spent today $8.10 at list prices", said["spend"]


@pytest.mark.parametrize(("down", "up"), [("j", "k"), ("ArrowDown", "ArrowUp")])
def test_the_keys_step_through_the_outlines_rows_and_hold_at_its_ends(
    page: Page, down: str, up: str
) -> None:
    outlined(page)
    page.keyboard.press(up)
    assert on_row(page) == OUTLINE[0], f"{up} on the first row left it"
    for name in OUTLINE[1:]:
        page.keyboard.press(down)
        assert on_row(page) == name, f"{down} went to {on_row(page)}, not {name}"
    page.keyboard.press(down)
    assert on_row(page) == OUTLINE[-1], f"{down} on the last row left it"
    page.keyboard.press("Home")
    assert on_row(page) == OUTLINE[0], "Home didn't go to the first row"
    page.keyboard.press("End")
    assert on_row(page) == OUTLINE[-1], "End didn't go to the last row"
    expect(page.locator("#outline"), "the outline didn't say where the keys are").to_have_attribute(
        "aria-activedescendant", row(page, OUTLINE[-1]).get_attribute("id") or ""
    )
    # G goes to the last row as on every outline; g is its window's key here, so Home goes first.
    page.keyboard.press("Home")
    page.keyboard.press("G")
    assert on_row(page) == OUTLINE[-1], "G didn't go to the last row"


# How the outline's cursor is drawn: what the row and its line paint of their own, the ink of
# its name beside the page's tint and another row's name, and the sprig in its margin, with
# the file it is cut from and the animation that brings it in.
CURSOR_DRAWN = """() => {
  const here = document.querySelector("#outline .here");
  const line = here.querySelector(":scope > .line");
  const paints = (each) => {
    const style = getComputedStyle(each);
    return [style.backgroundColor, style.backgroundImage, style.boxShadow,
      style.borderTopWidth, style.borderBottomWidth, style.outlineStyle].join(" ");
  };
  const probe = document.createElement("i");
  probe.style.color = "var(--tint)";
  document.body.append(probe);
  const tint = getComputedStyle(probe).color;
  probe.remove();
  const sprig = getComputedStyle(line, "::before");
  const other = document.querySelector("#outline .node:not(.here) > .line");
  return {
    row: paints(here), line: paints(line), bare: paints(other),
    name: getComputedStyle(line.querySelector(".name")).color,
    other: getComputedStyle(other.querySelector(".name")).color,
    tint,
    sprig: { content: sprig.content, mask: sprig.maskImage, fill: sprig.backgroundColor,
      wide: Number.parseFloat(sprig.width), comes: sprig.animationName },
    across: line.getBoundingClientRect().width,
    still: here.classList.contains("still"),
  };
}"""


def test_the_outlines_cursor_is_ink_and_the_kits_sprig_which_comes_in_only_as_a_hand_moves_it(
    page: Page, node: StandIn
) -> None:
    outlined(page)
    rested = page.evaluate(CURSOR_DRAWN)
    assert rested["still"], "a cursor no hand moved was marked as one that came"
    assert rested["sprig"]["comes"] == "none", f"its sprig came in unasked: {rested['sprig']}"
    page.keyboard.press("j")
    said = page.evaluate(CURSOR_DRAWN)
    assert said["row"] == said["bare"], f"the cursor's row paints {said['row']}"
    assert said["line"] == said["bare"], f"the cursor's line paints {said['line']}"
    assert said["name"] == said["tint"], f"the cursor's name isn't in the tint: {said}"
    assert said["other"] != said["tint"], f"a row without the cursor wears the tint: {said}"
    sprig = said["sprig"]
    assert sprig["content"] != "none", f"the cursor draws no sprig in its margin: {sprig}"
    assert "/local-sites/kit/sprig.svg" in sprig["mask"], f"the sprig isn't the kit's: {sprig}"
    assert sprig["fill"] == said["tint"], f"the sprig isn't in the tint: {said}"
    assert 0 < sprig["wide"] < said["across"] / 2, f"the sprig lies over its row: {said}"
    assert sprig["comes"] == "sprig-in", f"the sprig of a cursor a key moved ran {sprig['comes']}"
    # A reading draws the rows again under the reader: the cursor stays, and its sprig is still.
    node.tell("cell", changed=[WORKING])
    expect(row(page, "f:moving").locator(".says"), "the reading was never drawn").to_have_text(
        "3 cells", timeout=SOON_MS
    )
    again = page.evaluate(CURSOR_DRAWN)
    assert on_row(page) == OUTLINE[1], f"the reading moved the cursor to {on_row(page)}"
    assert again["still"], "the reading didn't mark the cursor as one that stayed"
    assert again["sprig"]["comes"] == "none", f"the reading ran {again['sprig']} again"


@pytest.mark.parametrize(
    ("opening", "shutting"),
    [
        ("Enter", "Enter"),
        ("Enter", "-"),
        ("Enter", "Escape"),
        ("l", "h"),
        ("ArrowRight", "ArrowLeft"),
    ],
)
def test_a_row_opens_in_place_to_what_its_cell_opens_to_on_the_map_and_shuts_again(
    page: Page, opening: str, shutting: str
) -> None:
    opens(page, NEEDS)
    on_the_map = page.evaluate(OUTLINE_READ)
    outlined(page)
    needing = row(page, f"c:{NEEDS}")
    asked = said_of(needing)
    assert asked.startswith(f"{NAMED[NEEDS]} {on_the_map['ask']}"), f"at rest it read {asked}"
    page.keyboard.press(opening)
    expect(needing, f"{opening} didn't open the row").to_have_class(OPEN)
    expect(needing, "the row didn't say it is open").to_have_attribute("aria-expanded", "true")
    expect(needing.locator(":scope > [role=group] > .ways a"), "no ways out").to_have_count(
        len(OUT)
    )
    # The row reads as the cell does on the map, part for part: its name, what it asks under
    # it and said once, its ways out, what it is for, its plan, and what is said aside.
    in_the_row = page.evaluate(OUTLINE_READ, f'#outline [data-id="c:{NEEDS}"]')
    assert in_the_row == on_the_map, f"the row opened to {in_the_row}, the map to {on_the_map}"
    assert rows(page) == OUTLINE, "opening a row moved the rows round it"
    page.keyboard.press(shutting)
    expect(needing, f"{shutting} didn't shut the row").not_to_have_class(OPEN)
    assert on_row(page) == f"c:{NEEDS}", f"{shutting} moved the cursor off the row it shut"


def test_opening_a_row_shuts_the_one_open_beside_it(page: Page) -> None:
    outlined(page)
    page.keyboard.press("Enter")
    page.keyboard.press("j")
    page.keyboard.press("Enter")
    expect(row(page, f"c:{STUCK}"), "the second row didn't open").to_have_class(OPEN)
    expect(row(page, f"c:{NEEDS}"), "the first stayed open beside it").not_to_have_class(OPEN)
    expect(page.locator("#outline .ways"), "ways out stood on two rows").to_have_count(1)


def test_a_fold_opens_to_its_cells_at_its_own_level_the_busiest_first(page: Page) -> None:
    outlined(page)
    fold = row(page, "f:moving")
    fold.locator(".line").click()
    expect(fold, "the fold didn't say it is open").to_have_attribute("aria-expanded", "true")
    at = OUTLINE.index("f:moving") + 1
    assert rows(page)[at : at + 2] == [f"c:{BUSIEST}", "c:TERN01"], f"it opened to {rows(page)}"
    for cell in (BUSIEST, "TERN01"):
        expect(row(page, f"c:{cell}"), "a fold's row was set inside it").to_have_attribute(
            "aria-level", "1"
        )
        expect(row(page, f"c:{cell}"), "a fold's row wasn't a size smaller").to_have_class(
            re.compile(r"\bsmall\b")
        )
    # A row the fold opened to opens in place as any does.
    row(page, f"c:{BUSIEST}").locator(".line").click()
    expect(row(page, f"c:{BUSIEST}"), "a fold's row didn't open").to_have_class(OPEN)
    fold.locator(".line").click()
    assert rows(page) == OUTLINE, f"the fold shut to {rows(page)}"


# How many rows a fold lists before the rest wait behind one more row (outline.ts's LISTED).
LISTED = 12


def test_a_fold_of_many_lists_twelve_and_one_row_for_the_rest(
    browser: Browser, day_served: Served
) -> None:
    kinds = grown(DAY_CELLS, DAY_PAIRS)
    working = sum(cell.get("standing") == "moving" for cell in kinds["cell"])
    with visiting(browser, home(day_served)) as tab:
        tab.first(lambda page: at_rest(page, DAY_MARKS))
        page = tab.page
        outlined(page)
        fold = row(page, "f:moving")
        assert said_of(fold).startswith(f"At work {working} cells"), said_of(fold)
        fold.locator(".line .name").click()
        more = row(page, "more:f:moving")
        assert said_of(more) == f"And {working - LISTED} more cells", said_of(more)
        cells = page.locator("#outline .small.cell")
        expect(cells, "the fold listed other than twelve").to_have_count(LISTED)
        more.locator(".line").click()
        expect(cells, "the rest didn't follow at the fold's level").to_have_count(working)
        # The row stays where it was, open, as every outline's fold does, the cursor on it.
        expect(more, "the row for the rest didn't say it is open").to_have_attribute(
            "aria-expanded", "true"
        )
        at = rows(page).index("f:moving")
        assert rows(page)[at + LISTED + 1] == "more:f:moving", "the row for the rest moved"
        assert on_row(page) == "more:f:moving", f"the press left the cursor on {on_row(page)}"
        more.locator(".line").click()
        expect(cells, "a second press didn't fold the rest away").to_have_count(LISTED)


def test_a_realm_the_balance_service_doesnt_read_says_so(page: Page, node: StandIn) -> None:
    outlined(page)
    balance_read(page)
    node.tell("balance", gone=["balance:kestrel"])
    balance_read(page, "not read")
    row(page, "balance").locator(".line").click()
    expect(row(page, "balance").locator(".loads"), "it draws a figure unread").to_have_count(0)


# What node.json's cells spent today, most first, as Spent today lists them.
SPENT = [
    ("SKIFF1", "$3.50, 40 turns"),
    ("HERON1", "$2.00, 30 turns"),
    ("TERN01", "$1.25, 12 turns"),
    ("TERN02", "$0.75, 6 turns"),
    ("GULL01", "$0.50, 4 turns"),
    ("TERN03", "$0.10, 2 turns"),
]


def test_spent_today_opens_in_place_to_the_cells_that_spent_most_first(page: Page) -> None:
    outlined(page)
    page.keyboard.press("End")
    page.keyboard.press("Enter")
    spend = row(page, "spend")
    expect(spend, "Return didn't open Spent today").to_have_class(OPEN)
    listed = [
        (each.get_attribute("data-id") or "", each.locator(".says").inner_text())
        for each in spend.locator("[role=treeitem]").all()
    ]
    assert listed == [(f"spend/c:{cell}", said) for cell, said in SPENT], f"it listed {listed}"
    expect(spend.locator(".fact"), "it didn't say what its sum is").to_contain_text(
        "Since midnight, at the list price of each call"
    )


def test_a_machine_in_trouble_opens_to_its_cells_the_worst_first(page: Page) -> None:
    outlined(page)
    row(page, "m:osprey").locator(".line").click()
    at = OUTLINE.index("m:osprey") + 1
    held = [f"m:osprey/c:{cell}" for cell in (STUCK, "GULL01", "HERON2")]
    assert rows(page)[at : at + 3] == held, f"osprey opened to {rows(page)}"
    expect(row(page, held[0]), "a machine's cell wasn't set inside it").to_have_attribute(
        "aria-level", "2"
    )
    # How it stands in figures is its facts, under its cells, each fact a part of its own.
    facts = row(page, "m:osprey").locator(":scope > [role=group] > .fact > span:not(.sep)")
    said = [" ".join(each.split()) for each in facts.all_inner_texts()]
    assert said[:2] == ["cpu 81%, memory 0%, io 0%", "· cpu short"], f"its facts read {said}"


def test_the_ways_out_of_a_row_open_in_the_outline_are_taken_by_their_keys(page: Page) -> None:
    page.evaluate(WAYS_HELD)
    outlined(page)
    page.keyboard.press("Enter")
    expect(row(page, f"c:{NEEDS}"), "Return didn't open the row").to_have_class(OPEN)
    for key in OUT:
        page.keyboard.press(key)
    assert followed(page) == list(OUT.values()), f"the keys took {followed(page)}"


def test_n_in_the_outline_opens_the_row_of_the_next_cell_that_needs_him(
    page: Page, node: StandIn
) -> None:
    node.tell("cell", changed=[ASKING])
    expect(foot(page), "the second need wasn't counted").to_contain_text(
        "2 need you", timeout=SOON_MS
    )
    outlined(page)
    for cell in ("GULL01", NEEDS, "GULL01"):
        page.keyboard.press("n")
        expect(row(page, f"c:{cell}"), f"n didn't open {cell}'s row").to_have_class(OPEN)
        assert on_row(page) == f"c:{cell}", f"n left the cursor on {on_row(page)}"


def test_minus_in_the_outline_shuts_new_works_line_a_row_and_a_name_and_then_goes_up(
    page: Page,
) -> None:
    """In the outline too minus keeps his words: the line, the open row, the name, then up."""
    outlined(page)
    page.keyboard.press("/")
    page.keyboard.type("sails")
    page.keyboard.press("Enter")
    page.keyboard.press("Enter")
    expect(row(page, f"c:{NEEDS}"), "Return didn't open the row").to_have_class(OPEN)
    page.keyboard.press("s")
    page.keyboard.type("mend the sails")
    page.locator("#outline").focus()
    goes_up_on_minus(
        page,
        ["#sprouting:not([hidden])", '#outline [aria-expanded="true"]', "#finding:not([hidden])"],
    )


def test_a_find_narrows_the_outline_to_the_cells_named_like_it(page: Page) -> None:
    outlined(page)
    page.keyboard.press("/")
    page.keyboard.type("sails")
    # The one that needs him first, as the outline lists any cells.
    expect(page.get_by_role("treeitem"), "the find didn't narrow the outline").to_have_count(2)
    assert rows(page) == [f"c:{NEEDS}", "c:TERN01"], f"it narrowed to {rows(page)}"
    # Return goes to the first row found, and Escape there lets go of the name, as on Code.
    page.keyboard.press("Enter")
    expect(page.locator("#outline"), "Return didn't give the keys to the outline").to_be_focused()
    assert on_row(page) == f"c:{NEEDS}", f"Return left the cursor on {on_row(page)}"
    page.keyboard.press("Escape")
    expect(page.get_by_role("treeitem"), "Escape kept the name").to_have_count(len(OUTLINE))
    expect(page.locator("#outline"), "Escape took the keys from the outline").to_be_focused()


def test_a_pointer_moves_the_outlines_cursor_and_a_press_opens_its_row(page: Page) -> None:
    outlined(page)
    stuck = row(page, f"c:{STUCK}")
    stuck.locator(".line").hover()
    assert on_row(page) == f"c:{STUCK}", "the pointer didn't take the cursor"
    expect(stuck, "a pointer over a row opened it").not_to_have_class(OPEN)
    stuck.locator(".line").click()
    expect(stuck, "a press didn't open the row").to_have_class(OPEN)
    stuck.locator(".line").click()
    expect(stuck, "a second press didn't shut it").not_to_have_class(OPEN)


def test_a_reading_keeps_what_is_open_in_the_outline_and_where_the_cursor_is(
    page: Page, node: StandIn
) -> None:
    outlined(page)
    page.keyboard.press("End")
    page.keyboard.press("Enter")
    page.keyboard.press("j")
    cursor = on_row(page)
    node.tell("cell", changed=[WORKING])
    expect(row(page, "f:moving").locator(".says"), "the reading was never drawn").to_have_text(
        "3 cells", timeout=SOON_MS
    )
    expect(row(page, "spend"), "a reading shut what was open").to_have_class(OPEN)
    assert on_row(page) == cursor, f"a reading moved the cursor to {on_row(page)}"
    expect(page.locator("#outline"), "a reading took the keys").to_be_focused()


def test_a_cells_whole_link_as_the_address_lands_on_the_cell(
    browser: Browser, served: Served
) -> None:
    with visiting(browser, home(served, "#cell=mycelium%3Acell%2FGULL01%40osprey")) as tab:
        goes_in(tab.page, "GULL01")


def test_what_is_open_is_opened_again_by_a_reload_and_adds_no_step_to_back(page: Page) -> None:
    steps = page.evaluate("() => history.length")
    page.keyboard.press("Enter")
    goes_in(page, NEEDS)
    page.keyboard.press("-")
    is_shut(page)
    mark(page, BUSIEST).click()
    goes_in(page, BUSIEST)
    after = page.evaluate("() => history.length")
    assert after == steps, f"opening and shutting cells added {after - steps} steps to Back"
    page.reload()
    goes_in(page, BUSIEST)


def test_an_address_naming_a_cell_not_told_yet_opens_it_once_it_comes(
    browser: Browser, served: Served, node: StandIn
) -> None:
    with visiting(browser, home(served, f"#cell={COMER}")) as tab:
        page = tab.page
        at_rest(page)
        expect(page.locator("#opened"), "a cell not told of was opened").to_be_hidden()
        comes(node)
        goes_in(page, COMER)


@pytest.mark.parametrize(
    ("address", "name", "says"),
    [
        ("#machine=osprey", "m:osprey", "3 cells; cpu short"),
        ("#machine=kestrel", "m:kestrel", "5 cells; well"),
        ("#builder=tern", "b:tern", "a builder, lent, running, 16 builds at once"),
        ("#balance", "balance", "even"),
        ("#spend", "spend", "$8.10 at list prices"),
    ],
)
def test_an_address_naming_a_row_opens_the_outline_at_it(
    browser: Browser, served: Served, address: str, name: str, says: str
) -> None:
    with visiting(browser, home(served, address)) as tab:
        page = tab.page
        expect(page.locator("html"), f"{address} didn't show the outline").to_have_attribute(
            "data-view", "outline", timeout=SOON_MS
        )
        # A machine that is well, and a builder, have a row only because the address names them.
        expect(row(page, name), f"{address} didn't open its row").to_have_class(
            OPEN, timeout=SOON_MS
        )
        expect(row(page, name).locator(":scope > .line .says"), "its row misread").to_contain_text(
            says, timeout=SOON_MS
        )
        assert on_row(page) == name, f"the cursor was on {on_row(page)}"
        expect(page.locator("#outline"), "the outline didn't take the keys").to_be_focused()


def test_an_address_naming_a_builder_not_told_yet_opens_its_row_once_it_is(
    browser: Browser, served: Served, node: StandIn
) -> None:
    # The builders are watched apart from the cells, so the map is drawn before they answer.
    node.withhold("builder")
    with visiting(browser, home(served, "#builder=tern")) as tab:
        page = tab.page
        at_rest(page)
        expect(page.locator("#outline"), "a builder not told of was landed on").to_be_hidden()
        node.answer("builder")
        expect(row(page, "b:tern"), "the builder's row never opened").to_have_class(
            OPEN, timeout=SOON_MS
        )
        assert on_row(page) == "b:tern", f"the cursor was on {on_row(page)}"


def test_an_address_of_an_unknown_kind_lands_nowhere(browser: Browser, served: Served) -> None:
    with visiting(browser, home(served, "#net=orchestration.skiff1")) as tab:
        page = tab.page
        at_rest(page)
        expect(page.locator("#opened"), "an unknown address opened something").to_be_hidden()
        expect(page.locator("#web"), "the map went in somewhere").not_to_have_attribute(
            "data-within", re.compile(".")
        )
        expect(page.locator("#outline"), "the outline was shown").to_be_hidden()
        expect(page.locator("#cells [data-here]"), "the keys were put on a cell").to_have_count(0)


def test_the_foots_count_of_who_needs_him_goes_in_to_the_next_at_a_press(page: Page) -> None:
    needs = foot(page).locator("button.needs")
    expect(needs, "the count didn't wear its key").to_have_text("1 needs you n")
    needs.click()
    goes_in(page, NEEDS)


# osprey's room once it runs short of nothing, as its node would say it.
EASED = {
    "memory_available": 30_000_000_000,
    "pressure": {"cpu": 20, "memory": 0, "io": 0},
    "over": [],
}


def test_a_machine_in_trouble_is_named_at_the_foot_only_while_it_is_and_leads_to_its_row(
    page: Page, node: StandIn
) -> None:
    trouble = foot(page).locator("a.trouble")
    expect(trouble, "the machine in trouble wasn't counted").to_have_text("1 wants tending")
    trouble.click()
    expect(row(page, "m:osprey"), "the line didn't open the outline at its row").to_have_class(OPEN)
    assert page.url.endswith("#machine=osprey"), f"the address read {page.url}"
    node.tell("machine", changed=[{"key": "machine:osprey", "room": EASED}])
    expect(trouble, "a machine no longer in trouble was still named").to_have_count(
        0, timeout=SOON_MS
    )
    expect(foot(page), "the foot lost its count with the trouble").to_contain_text("7 cells")


def test_a_builder_that_doesnt_answer_is_named_at_the_foot_and_leads_to_its_row(
    page: Page, node: StandIn
) -> None:
    node.tell("builder", changed=[{"key": "builder:gull", "state": "not answering"}])
    node.tell("machine", changed=[{"key": "machine:osprey", "room": EASED}])
    trouble = foot(page).locator('a.trouble[href="#builder=gull"]')
    said = "gull: a builder, not answering"
    expect(trouble, "the builder wasn't named").to_have_attribute("title", said, timeout=SOON_MS)
    trouble.click()
    builder = row(page, "b:gull")
    expect(builder, "the line didn't open the outline at its row").to_have_class(OPEN)
    expect(builder.locator(".fact"), "its row didn't say why").to_have_text(
        "It didn't answer when last reached: it is reached through another, which isn't dialled."
    )


def test_the_foot_says_unbalanced_only_while_the_realm_is_out_of_balance(
    page: Page, node: StandIn
) -> None:
    word = foot(page).locator('a.trouble[href="#balance"]')
    node.tell("balance", changed=[balance({"flag": "imbalanced"})])
    expect(word, "a realm out of balance wasn't said so").to_have_text(
        "unbalanced", timeout=SOON_MS
    )
    word.click()
    expect(row(page, "balance"), "the word didn't open the outline at Balance").to_have_class(OPEN)
    balance_read(page, "loads uneven")
    node.tell("balance", changed=[balance()])
    balance_read(page)
    expect(word, "a realm back in balance was still said out of it").to_have_count(0)


def test_the_foots_words_open_new_works_line_and_the_outline(page: Page) -> None:
    page.locator("#sprout-way").click()
    expect(page.locator("#sprout"), "New work didn't open its line").to_be_focused()
    page.keyboard.press("Escape")
    way = page.locator("#outline-way")
    expect(way, "the way to the outline wasn't named").to_have_text("As an outline .")
    way.click()
    expect(page.locator("#outline"), "As an outline didn't show it").to_be_visible()
    way.click()
    expect(page.locator("#web"), "As a map didn't bring the map back").to_be_visible()


# How tall the foot stands, and what of the map and an opened cell reaches under its top.
FOOT_KEPT = """() => {
  const top = document.querySelector(".foot").getBoundingClientRect().top;
  const under = [...document.querySelectorAll("#cells .cell, #opened")]
    .filter((each) => each.checkVisibility() && each.getBoundingClientRect().bottom > top + 1)
    .map((each) => each.closest("[data-key]")?.dataset.key ?? each.id);
  return { tall: innerHeight - top, under };
}"""


def keeps_its_foot_clear(page: Page, when: str) -> None:
    """Hold the foot to the room the map leaves it, with no mark or opened row under it."""
    kept = page.evaluate(FOOT_KEPT)
    assert kept["tall"] <= FOOT_ROOM, f"{when} the foot stood {kept['tall']} px tall"
    assert kept["under"] == [], f"{when} these ran under the foot: {kept['under']}"


# Where the foot's words lie: each line of them inside the room the status is given, with
# how far past its right edge the furthest runs, how tall the foot stands, and how tall a
# press on its count of who needs him is taken.
FOOT_WORDS = """() => {
  const status = document.querySelector("#asof");
  const room = document.querySelector(".foot .said").getBoundingClientRect();
  const words = document.createRange();
  words.selectNodeContents(status);
  const lines = [...words.getClientRects()].filter((each) => each.width > 0);
  const needs = status.querySelector(".needs").getBoundingClientRect();
  const [x, y] = [needs.left + needs.width / 2, needs.top + needs.height / 2];
  const taken = [-21, 21].every((by) =>
    document.elementFromPoint(x, y + by)?.closest(".needs") !== null);
  const style = getComputedStyle(status);
  return {
    past: Math.max(...lines.map((each) => each.right)) - room.right,
    below: Math.max(...lines.map((each) => each.bottom)) - innerHeight,
    tall: innerHeight - document.querySelector(".foot").getBoundingClientRect().top,
    cut: [style.textOverflow, style.whiteSpace, style.overflowX].join(" "),
    taken,
  };
}"""
# A desk's narrowest window, where the foot's line is shortest (view.ts's STACKED_UNDER).
NARROW_DESK = (1024, 768)


@pytest.mark.parametrize("size", [DESK_SIZE, NARROW_DESK])
def test_a_desks_foot_never_loses_the_end_of_what_it_says_and_stays_in_its_room(
    browser: Browser, served: Served, size: tuple[int, int]
) -> None:
    with visiting(browser, home(served), size) as tab:
        page = tab.page
        tab.first(lambda page: drawn_whole(page, MARKS))
        rested = page.evaluate(FOOT_WORDS)
        assert rested["taken"], "a press on who needs him isn't taken a whole target tall"
        # The longest thing the foot says, after its counts and a machine in trouble: that new
        # work was handed on from the open cell, and how to send it again.
        page.evaluate(WAYS_HELD)
        page.keyboard.press("Enter")
        goes_in(page, NEEDS)
        page.keyboard.press("s")
        page.keyboard.type("follow up")
        page.keyboard.press("Enter")
        expect(foot(page), "the hand-off's end wasn't said").to_contain_text(
            "then s brings the words back."
        )
        said = page.evaluate(FOOT_WORDS)
        assert said["past"] <= 1, f"the foot's words run {said['past']} px past their room: {said}"
        assert said["below"] <= 0, f"the foot's words run under the window: {said}"
        cut = {"ellipsis", "nowrap", "hidden"} & set(said["cut"].split())
        assert cut == set(), f"the foot cuts what one line can't hold: {said['cut']}"
        assert said["tall"] <= FOOT_ROOM, f"the foot stood {said['tall']} px tall: {said}"


def test_a_phones_foot_names_trouble_and_stays_in_its_room_whatever_it_says(
    browser: Browser, served: Served
) -> None:
    with visiting(browser, home(served), PHONE_SIZE) as tab:
        page = tab.page
        at_rest(page)
        expect(foot(page), "a phone's foot misread").to_have_text(PHONE_FOOT, use_inner_text=True)
        expect(page.locator("#outline-way"), "a phone drew As an outline").to_be_hidden()
        keeps_its_foot_clear(page, "at rest")
        page.keyboard.press("Enter")
        goes_in(page, NEEDS)
        keeps_its_foot_clear(page, "with a cell open")
        # The longest thing the foot says: that new work was handed on, and how to send it again.
        page.evaluate(WAYS_HELD)
        page.keyboard.press("s")
        page.keyboard.type("follow up")
        page.keyboard.press("Enter")
        expect(foot(page), "the hand-off wasn't said").to_contain_text(HANDED)
        keeps_its_foot_clear(page, "with new work handed on")


def test_a_node_that_stops_is_said_broken_with_the_web_kept_then_live_once_it_is_back(
    page: Page, node: StandIn
) -> None:
    marks = placed(page)
    node.leave()
    stands(page, "broken")
    expect(foot(page), "the foot didn't say since when").to_contain_text("Not live since")
    expect(foot(page), "the broken map lost count").to_contain_text("7 cells · 5 pairs talking")
    assert moved(marks, placed(page)) == {}, "the web moved as the node went"
    assert len(placed(page)) == MARKS, "the broken map dropped marks"
    node.start()
    stands(page, "live", BACK_MS)
    # A change once it is back shows the watch delivers again, not only the web kept.
    node.tell("cell", changed=[WORKING])
    expect(
        mark(page, "TERN03").locator(".cell"), "the map back live missed a change"
    ).to_have_class(re.compile(r"\bmoving\b"), timeout=SOON_MS)


def test_a_server_that_goes_is_said_stale_with_the_web_kept(opened: Opened, served: Served) -> None:
    page = opened.page
    at_rest(page)
    marks = placed(page)
    _, server = served
    opened.loses(server)
    stands(page, "stale")
    expect(foot(page), "the foot didn't say why").to_contain_text(
        "the sites' server can't be reached"
    )
    expect(foot(page), "the stale map lost count").to_contain_text("7 cells · 5 pairs talking")
    assert placed(page) == marks, "the stale map moved or dropped marks"


# Every line of words the foot has said, from before the page's own script ran, so what it
# said twice, or went on saying, is seen however briefly it stood.
FOOT_SAID = """globalThis.footSaid = [];
new MutationObserver(() => {
  const words = document.querySelector("#asof")?.textContent ?? "";
  if (words !== globalThis.footSaid.at(-1)) {
    globalThis.footSaid.push(words);
  }
}).observe(document, { childList: true, characterData: true, subtree: true });"""
TOO_OLD = "No map can be drawn: this machine's node is too old to say who talks with whom."


def test_a_node_too_old_to_tell_its_ties_is_said_so_once_in_plain_words_and_draws_no_web(
    browser: Browser, tieless_served: Served
) -> None:
    before = readied(MARKS_SAID, FED, FOOT_SAID)
    with visiting(browser, home(tieless_served), before=before) as tab:
        page = tab.page
        # The server says the watch was refused, and its cells and machines are told.
        is_told(page, "no tie here")
        expect(foot(page), "the foot didn't say the node is too old").to_have_text(
            TOO_OLD, timeout=SOON_MS
        )
        # It has stopped, so it stands as broken, and no longer as reaching or live.
        stands(page, "broken")
        expect(page.locator("#cells [data-key]"), "a web was drawn with no ties").to_have_count(0)
        said = page.evaluate("() => globalThis.marksSaid")
        assert said == [], f"the map drew {said} marks from a node that says no ties"
        # Once, and nothing after it: the kinds watched apart answer after the cells, and
        # each draws the foot again, which a live region must not say again.
        is_told(page, "builder:")
        heard: list[str] = page.evaluate("() => globalThis.footSaid")
        assert heard.count(TOO_OLD) == 1, f"the foot said it other than once: {heard}"
        assert heard[-1] == TOO_OLD, f"the foot went on to say {heard[-1]}"


# What a page costs to lay out and draw, kept from before its own script runs: when the web
# first came to rest, the longest task the browser ran, and how many frames it drew before
# the web settled, which a page frozen while it lays the web out draws none of.
TIMED = """globalThis.timed = { longest: 0, frames: 0 };
new PerformanceObserver((list) => {
  for (const each of list.getEntries()) {
    globalThis.timed.longest = Math.max(globalThis.timed.longest, each.duration);
  }
}).observe({ type: "longtask", buffered: true });
const frame = () => {
  if (globalThis.timed.settled === undefined) {
    globalThis.timed.frames += 1;
    requestAnimationFrame(frame);
  }
};
requestAnimationFrame(frame);
new MutationObserver(() => {
  const web = document.querySelector("#web");
  if (web?.dataset.state === "settled" && globalThis.timed.settled === undefined) {
    globalThis.timed.settled = performance.now();
  }
}).observe(document, { attributes: true, subtree: true, attributeFilter: ["data-state"] });"""
# A key pressed on the map as the page hears one, timed on the page's own clock: how long
# its handler took, which is the whole of the drawing it asked for, and how long until the
# frame holding that drawing was made, each in milliseconds.
KEYED = """async (key) => {
  const began = performance.now();
  document.querySelector("#web")
    .dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true }));
  const handled = performance.now() - began;
  await new Promise((done) => requestAnimationFrame(() => setTimeout(done, 0)));
  return [handled, performance.now() - began,
    Number(document.querySelector("#lines").dataset.paintMs)];
}"""
# The keys a cost is taken over, which walk the cursor: each is a drawing at rest, which a
# day's web paints every line again for and a painted web lays its kept layers for.
PACED = ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight"]
# The most a key may take to be drawn, as the web-design skill's checks.md holds an
# interface to, in milliseconds: held to the quickest of the keys pressed, since a shared
# builder's slowest measures the builder.
KEY_MS = 100
# How long a thousand cells may take from the page being asked for to their web at rest. On
# 12 December 2026 it took 1.5 to 1.8 seconds beside other builds, so this leaves a loaded
# builder six times that; and the fewest frames the page must draw meanwhile, of the eighty
# or so it draws when the laying is sliced, where a page frozen until it is laid out draws none.
THOUSAND_MS = 10_000
FRAMES_MEANWHILE = 10


def paced(page: Page) -> dict[str, list[float]]:
    """Walk the cursor by PACED, giving each key's cost to handle, to draw and to paint."""
    page.locator("#web").focus()
    took = [page.evaluate(KEYED, key) for key in PACED]
    return {
        "handled": [round(each[0], 1) for each in took],
        "drawn": [round(each[1], 1) for each in took],
        "painted": [each[2] for each in took],
    }


def test_a_days_keys_are_drawn_inside_what_a_key_may_take(
    browser: Browser, day_served: Served, capsys: pytest.CaptureFixture[str]
) -> None:
    with visiting(browser, home(day_served)) as tab:
        tab.first(lambda page: drawn_whole(page, DAY_MARKS))
        cost = paced(tab.page)
        # Said past pytest's capture, for whoever reads what a day costs: the canvas's own
        # figure is only its painting, and a key's whole cost is its drawing.
        with capsys.disabled():
            print(
                f"\na day of {DAY_CELLS} cells and {DAY_PAIRS} pairs cost each key, in ms: {cost}"
            )
        assert min(cost["drawn"]) <= KEY_MS, f"a day's quickest key took {cost['drawn']} ms"
        assert all(each > 0 for each in cost["painted"]), f"a painting cost nothing: {cost}"


def test_a_thousand_cells_are_laid_out_in_slices_and_drawn_within_their_bound(
    browser: Browser, thousand_served: Served, capsys: pytest.CaptureFixture[str]
) -> None:
    marks = THOUSAND + len(RECEPTORS) + 3
    with visiting(browser, home(thousand_served), before=readied(TIMED)) as tab:
        # The heaviest page here, so a renderer a busy builder kills is opened once more.
        tab.first(lambda page: at_rest(page, marks, THOUSAND_MS))
        page = tab.page
        timed = page.evaluate("() => globalThis.timed")
        expect(foot(page), "the thousand weren't counted").to_contain_text("1,000 cells")
        cost = paced(page)
        with capsys.disabled():
            print(
                f"\na thousand cells and {THOUSAND_PAIRS} pairs came to rest "
                f"{timed['settled']:.0f} ms after the page was asked for, {timed['frames']} "
                f"frames drawn meanwhile, the longest task {timed['longest']:.0f} ms; "
                f"each key then cost, in ms: {cost}"
            )
        assert timed["settled"] <= THOUSAND_MS, f"a thousand cells took {timed['settled']} ms"
        assert timed["frames"] >= FRAMES_MEANWHILE, (
            f"the page drew {timed['frames']} frames while it laid a thousand cells out"
        )


# What a web past the size the page keeps an element a mark for shows of itself: how many
# of its marks are elements, which cell the one held is, whether it is told as a list, and
# how much of the canvas holds ink, the marks being painted there with the lines.
PAINTED_READ = """() => {
  const canvas = document.querySelector("#lines");
  const copy = document.createElement("canvas");
  copy.width = canvas.width;
  copy.height = canvas.height;
  const pen = copy.getContext("2d", { willReadFrequently: true });
  pen.drawImage(canvas, 0, 0);
  const { data } = pen.getImageData(0, 0, copy.width, copy.height);
  let inked = 0;
  for (let at = 3; at < data.length; at += 4) {
    inked += data[at] > 200 ? 1 : 0;
  }
  const held = [...document.querySelectorAll("#cells [data-key]")];
  const box = held[0]?.getBoundingClientRect();
  return {
    elements: held.length,
    here: held[0]?.dataset.key ?? "",
    role: document.querySelector("#web").getAttribute("role"),
    of: Number(held[0]?.getAttribute("aria-setsize") ?? 0),
    at: box ? [box.x + box.width / 2, box.y + box.height / 2] : [],
    inked,
  };
}"""
# The fewest px of the canvas a thousand marks ink solidly: a mark at work alone is a disc
# of thirty or more, and half of them are at work.
PAINTED_PX = 10_000


def test_a_thousand_cells_are_painted_and_the_keys_and_a_press_still_open_one(
    browser: Browser, thousand_served: Served
) -> None:
    marks = THOUSAND + len(RECEPTORS) + 3
    with visiting(browser, home(thousand_served)) as tab:
        tab.first(lambda page: at_rest(page, marks, THOUSAND_MS))
        page = tab.page
        bare = page.evaluate(PAINTED_READ)
        assert bare["elements"] == 0, f"{bare['elements']} marks were elements with none held"
        assert bare["role"] == "group", f"a map holding no mark was told as a {bare['role']}"
        assert bare["inked"] >= PAINTED_PX, f"the canvas held {bare['inked']} px of ink"
        web = page.locator("#web")
        web.focus()
        page.keyboard.press("ArrowRight")
        expect(page.locator("#cells [data-here]"), "the keys took no mark").to_have_count(1)
        expect(web, "the map never came to rest").to_have_attribute(
            "data-state", "settled", timeout=SOON_MS
        )
        first = page.evaluate(PAINTED_READ)
        assert [first["elements"], first["role"], first["of"]] == [1, "listbox", marks], (
            f"the held mark was told as {first}"
        )
        page.keyboard.press("Enter")
        goes_in(page, first["here"].removeprefix("c:"))
        expect(web, "the map never came to rest").to_have_attribute(
            "data-state", "settled", timeout=SOON_MS
        )
        inside = page.evaluate(PAINTED_READ)
        assert inside["elements"] == 1, f"{inside['elements']} marks were elements, in on a cell"
        assert inside["inked"] >= PAINTED_PX, f"in on a cell the canvas held {inside['inked']} px"
        page.keyboard.press("Enter")
        is_shut(page)
        # The keys move on, so the mark they were on is painted and no element: a pointer
        # over it is shown a hand, and a press there opens it.
        page.keyboard.press("ArrowRight")
        here = page.locator("#cells [data-here]")
        expect(here, "the keys moved to no mark").not_to_have_attribute("data-key", first["here"])
        expect(web, "the map never came to rest").to_have_attribute(
            "data-state", "settled", timeout=SOON_MS
        )
        page.mouse.move(*first["at"])
        expect(web, "a painted mark under the pointer showed no hand").to_have_attribute(
            "data-pointed", "", timeout=SOON_MS
        )
        page.mouse.click(*first["at"])
        goes_in(page, first["here"].removeprefix("c:"))


# Words a record may hold that would be markup were they written as it: a title that is a
# tag and a picture, a question with a handler in it, a folder with a tag, and a machine
# named as a tag, which the foot and the outline both say. A forage's are its quest's, so
# the same words are told as a purpose and a plan's title, with a kind that is a tag.
MARKUP_TITLE = "<b>Hull</b><img src=x>"
MARKUP_ASKS = '<u onmouseover="x">Which</u> & "what"?'
MARKUP_MACHINE = "<b>wren</b>"


def test_a_records_words_are_drawn_as_words_and_never_as_markup(page: Page, node: StandIn) -> None:
    named: Record = {
        "key": f"cell:{NEEDS}",
        "title": MARKUP_TITLE,
        "window": None,
        "asks": MARKUP_ASKS,
        "cwd": "/home/tester/<u>src</u>",
        # On the machine told down below: one that holds no cell is no trouble at the foot.
        "machine": MARKUP_MACHINE,
    }
    node.tell("cell", changed=[named])
    kept: Record = {"id": "PLAN-1", "kind": "<u>plan</u>", "title": MARKUP_TITLE, "ticked": 1}
    quest: Record = {"key": f"forage:{NEEDS}", "purpose": MARKUP_ASKS, "documents": [kept]}
    node.tell("forage", changed=[quest])
    down: Record = {"key": "machine:wren", "name": MARKUP_MACHINE, "state": "down"}
    node.tell("machine", changed=[down])
    expect(mark(page, NEEDS), "the title never reached its mark").to_have_attribute(
        "aria-label", f"{MARKUP_TITLE}, needs you, talks with 1 cell", timeout=SOON_MS
    )
    expect(page.locator(f'#names [data-name="{NEEDS}"]'), "its name misread").to_contain_text(
        MARKUP_TITLE
    )
    expect(foot(page).locator("a.trouble"), "the machine never reached the foot").to_have_attribute(
        "title", f"osprey: cpu short; {MARKUP_MACHINE}: down", timeout=SOON_MS
    )
    opens(page, NEEDS)
    read = page.evaluate(OUTLINE_READ)
    assert read["name"] == MARKUP_TITLE, f"the opened cell was named {read['name']}"
    assert read["ask"] == MARKUP_ASKS, f"the opened cell asked {read['ask']}"
    expect(page.locator("#opened .aside.place a"), "its folder misread").to_have_attribute(
        "title", "~/<u>src</u>"
    )
    assert read["folder"] == "~/<u>src</u>", f"under its place its folder reads {read['folder']}"
    assert read["purpose"] == MARKUP_ASKS, f"what it is for read {read['purpose']}"
    assert read["rows"][0][:2] == [MARKUP_TITLE, "<u>plan</u> · 1 of 1 step"], (
        f"its plan read {read['rows'][0]}"
    )
    outlined(page)
    needs, machine = said_of(row(page, f"c:{NEEDS}")), said_of(row(page, f"m:{MARKUP_MACHINE}"))
    assert needs.startswith(f"{MARKUP_TITLE} {MARKUP_ASKS}"), f"the cell's row read {needs}"
    assert machine.startswith(f"{MARKUP_MACHINE} "), f"the machine's row read {machine}"
    drawn = page.locator('b, u, img[src="x"], [onmouseover]')
    expect(drawn, "a record's words were drawn as markup").to_have_count(0)


# Each time the map said how it stands, from before its own script ran, with where the
# opened cell's mark stood then: one for each frame it drew.
GLIDED = """globalThis.glided = [];
new MutationObserver((records) => {
  const web = records.map((each) => each.target).find((each) => each.id === "web");
  if (web !== undefined) {
    const open = web.querySelector(`[data-key="${web.dataset.within}"]`);
    const at = open?.getAttribute("transform").match(/-?[\\d.]+/g).map(Number) ?? null;
    globalThis.glided.push([web.dataset.state, at]);
  }
}).observe(document, { attributes: true, subtree: true, attributeFilter: ["data-state"] });"""


# How near its start a glide's first frame is drawn, in px.
NEAR_PX = 2


def glides(page: Page) -> list[tuple[str, list[float]]]:
    """Press Return on the cell that needs him, giving each frame drawn until it is opened."""
    page.evaluate("() => { globalThis.glided = []; }")
    page.keyboard.press("Enter")
    goes_in(page, NEEDS)
    frames: list[tuple[str, list[float]]] = page.evaluate("() => globalThis.glided")
    return frames


def perch(page: Page) -> list[float]:
    """Give where a desk's window sets an opened cell: three tenths across, six tenths down."""
    width, height = page.evaluate(GROUND)
    return [round(width * 0.3, 1), round(height * 0.6, 1)]


def test_going_in_to_a_cell_glides_and_ends_with_the_cell_on_its_perch(
    browser: Browser, served: Served
) -> None:
    with visiting(browser, home(served), before=readied(GLIDED)) as tab:
        page = tab.page
        at_rest(page)
        start = placed(page)[NEEDS]
        frames = glides(page)
        states = [state for state, _ in frames]
        assert states[0] == "gliding", f"going in drew {states} with no glide"
        rested = states.index("settled")
        # A reading drawn once the map is at rest draws it settled again, where it is.
        assert set(states[rested:]) == {"settled"}, f"the map glided again unasked: {states}"
        first, last = frames[0][1], frames[-1][1]
        # The first frame is drawn as the glide starts, a px or two along on a loaded builder.
        assert max(abs(a - b) for a, b in zip(first, start, strict=True)) <= NEAR_PX, (
            f"the glide started at {first}, not {start}"
        )
        assert last == perch(page), f"the glide ended at {last}, not its perch"
        assert frames[rested][1] == last, f"the map came to rest at {frames[rested][1]}"


def test_with_less_motion_asked_for_a_cell_is_opened_at_once(
    browser: Browser, served: Served
) -> None:
    with visiting(browser, home(served), before=readied(GLIDED)) as tab:
        page = tab.page
        at_rest(page)
        page.emulate_media(reduced_motion="reduce")
        frames = glides(page)
        assert {state for state, _ in frames} == {"settled"}, f"less motion still drew {frames}"
        assert frames[0][1] == perch(page), f"the cell was set at {frames[0][1]}, not its perch"
        page.keyboard.press("-")
        # Read in the same turn as the key: a map that glided back out would still be in.
        assert page.locator("#web").get_attribute("data-within") is None, "shutting took its time"


# Where the page's parts stand with a cell open, in px from the window's top left: the head's
# three things, the foot, and what the opened cell hangs, each by the name the look's table
# gives it, with the left edge of the ink of each thing that starts on the page's one edge.
LOOKED = """() => {
  const box = (found) => document.querySelector(found).getBoundingClientRect();
  // A size no thing is set at stands for a thing that isn't drawn.
  const px = (found) => document.querySelector(found) === null ? -1
    : Number.parseFloat(getComputedStyle(document.querySelector(found)).fontSize);
  const ink = (found) => {
    const range = document.createRange();
    range.selectNodeContents(document.querySelector(found));
    return range.getBoundingClientRect().left;
  };
  const asides = [...document.querySelectorAll("#opened .aside")].map((each) =>
    each.getBoundingClientRect().top);
  const marks = [...document.querySelectorAll("#cells .cell")].map((each) =>
    each.getBoundingClientRect().top);
  return {
    look: {
      line: box(".crest-line").top, line_tall: box(".crest-line").height,
      title: box("#title").top, title_px: px("#title"),
      sentence: box(".purpose").top, sentence_px: px(".purpose"),
      foot_tall: box(".foot").height, foot_px: px("#asof"),
      ask_px: px("#opened .ask"),
      way_px: px("#opened .ways a"), key_tall: box("#opened .ways kbd").height,
      aside_pitch: asides.length > 1 ? asides[1] - asides[0] : -1,
      aside_px: px("#opened .aside"),
      fact_px: px("#opened .fact"), age_px: px("#opened .when"),
    },
    edges: { title: ink("#title"), sentence: ink(".purpose"), foot: box(".foot .dot").left },
    foot: innerHeight - box(".foot").bottom,
    first: Math.min(...marks),
    window: innerHeight,
  };
}"""
# The measures of the look Joel accepted (the web-design skill's interface.md, The Look He
# Accepted) that a page which is a walked map shares with the outline they were taken from,
# in the order LOOKED names them, at a desk's window and a phone's: the mark's line and how
# tall it is, the title and its size, the sentence and its size, the foot's line and its
# size, a way out's size and its key's height, the facts' line's size and an age's size.
# Three are this page's own, set since he read an opened cell on his fleet and found its
# ties, its folder and its turns louder than its name and what it asked: what a cell asks is
# at the look's phrase's size, upright; and a line said aside stands at the facts' size, the
# small step, on a pitch of 1.75 rem, where the look's rows inside stood at 16 px on 36.
MEASURES = (
    "line",
    "line_tall",
    "title",
    "title_px",
    "sentence",
    "sentence_px",
    "foot_tall",
    "foot_px",
    "ask_px",
    "way_px",
    "key_tall",
    "aside_pitch",
    "aside_px",
    "fact_px",
    "age_px",
)
LOOK: dict[int, tuple[float, ...]] = {
    DESK_SIZE[0]: (16, 44, 64, 44, 120, 16, 44, 12.8, 16, 16, 19, 28, 12.8, 12.8, 12.8),
    PHONE_SIZE[0]: (4, 44, 52, 30, 92, 14, 44, 12, 14, 14, 18, 26, 12, 12, 12),
}
# The page's one left edge at each, and how near a measure must stand to the look's, in px.
EDGE_AT = {DESK_SIZE[0]: 24, PHONE_SIZE[0]: 23}
LOOK_WITHIN = 1
# The most of the window the head may take before the first mark: a quarter.
HEAD_SHARE = 0.25


@pytest.mark.parametrize("size", SIZES)
def test_the_page_keeps_the_measures_of_the_look_he_accepted(
    browser: Browser, served: Served, size: tuple[int, int]
) -> None:
    with visiting(browser, home(served), size) as tab:
        page = tab.page
        tab.first(lambda page: drawn_whole(page, MARKS))
        page.keyboard.press("Enter")
        goes_in(page, NEEDS)
        said = page.evaluate(LOOKED)
        astray = {
            name: (round(said["look"][name], 1), measure)
            for name, measure in zip(MEASURES, LOOK[size[0]], strict=True)
            if abs(said["look"][name] - measure) > LOOK_WITHIN
        }
        assert astray == {}, (
            f"at {size} these stand apart from the look, as (drawn, look): {astray}"
        )
        off = {
            name: round(left, 1)
            for name, left in said["edges"].items()
            if abs(left - EDGE_AT[size[0]]) > LOOK_WITHIN
        }
        assert off == {}, f"at {size} these start off the one left edge: {off}"
        assert said["foot"] == 0, f"the foot stood {said['foot']} px off the window's foot"
        assert said["first"] <= said["window"] * HEAD_SHARE, (
            f"at {size} the first mark stands {said['first']} px down, past a quarter"
        )


# The head's sentence as a desk's window breaks it: at its colon, so its second line is the
# key to the lines, whole. Left to wrap it broke "joins two / that talk" at every desk.
SENTENCE = [
    "Every cell at work for you, set where its talk puts it:",
    "green joins two that talk, gold the one that made another. Open a cell to go in.",
]
# The words of it a phone never parts, and the most lines it takes there.
JOINED = ("made another", "go in")
SENTENCE_LINES = 3


@pytest.mark.parametrize("size", [(1728, 1000), (1280, 800), (1024, 700), PHONE_SIZE])
def test_the_heads_sentence_breaks_at_its_colon_and_its_key_to_the_lines_is_one_line(
    browser: Browser, served: Served, size: tuple[int, int]
) -> None:
    with visiting(browser, home(served), size) as tab:
        tab.first(lambda page: drawn_whole(page, MARKS))
        lines: list[str] = tab.page.evaluate(LINES_READ, ".purpose")
        if size != PHONE_SIZE:
            assert lines == SENTENCE, f"at {size} the sentence breaks as {lines}"
            return
        assert len(lines) <= SENTENCE_LINES, f"a phone's sentence takes {len(lines)} lines"
        assert lines[0] == SENTENCE[0], f"a phone's first line reads {lines[0]}"
        for words in JOINED:
            assert any(words in line for line in lines), f"{words} is parted: {lines}"


# What a first visit to the map may cost, drawn from node.json's realm at rest: its measured cost
# when this line was last set, 102 files, 744.9 KB (762,744 bytes) and 275 elements, and over it the
# room local-sites/AGENTS.md (The map holds room) gives the map, four files, 8 KB and 16 elements.
# The files are the page, its six sheets, its icon and its 56 modules, the three faces, the theme's
# two sheets, and the kit's two sheets and ten modules, two of them the rows and the walk every
# outline shares, which cost this page 8.3 KB over what its own walk of its rows weighed. The
# kilobytes are those files' bodies, 332 of them the faces. The elements are the list of keys and
# its switch, the document's head, the page's head, the map's eight marks and their names, the
# view's scale, the foot and what stands round them. The list's own sheet cost a file, 4.4 KB and an
# element (outline.css). Going closer and the names that keep off the web cost 3 files, 23.2 KB and
# 12 elements: the view's arithmetic (zoom.ts, 2.6 KB), the hands that move it (gestures.ts), the
# spots a name is tried at off its mark (spots.ts, 3.8 KB), 11.8 KB more in the names' and the
# lines' own modules and the page itself, and two keys and a word. The view that follows the keys
# cost 2 files and 4.3 KB: where it is moved to (follow.ts, 2.1 KB), what the pointers held down
# come to (presses.ts, 2.1 KB, which gestures.ts is 0.7 KB the lighter for), and 0.8 KB in the
# modules that cut a name, say the keys and set the foot. Keeping a hair short and across nothing
# said cost a file, 3.9 KB and 4 elements: what a hair may cross (hairs.ts), the placing that tries
# near before long, and two parts of the foot's line. Marks first, words few and light, cost 0.6 KB
# and gave an element back, the note a name at rest no longer says. An opened cell that leads with
# its name, what it asks and its ways out, the rest said aside, cost 4.0 KB and no file: 2.0 KB in
# the two sheets that set them and 2.0 KB in the two modules that say them. Its mends cost 1.4 KB
# and no file. Names that rest where a reader looks cost 3.6 KB and no file: 1.3 KB in the modules
# that choose and place them, 0.9 KB in those that move the view, so a step is one glide, and 1.4 KB
# in the module and the sheet that write an opened cell and a row. The list of keys as a sheet cost
# the kit 3.2 KB; the names a closer view keeps, its scale and the foot's count 5 files, 17.4 KB and
# 10 elements (clear.ts, own.ts, alike.ts, scale.ts, scale.css). A cell let go, the names hidden at
# a key, the balance drawn and a receptor's lines and words cost 4 files, 9.8 KB and an element
# (held.ts, bare.ts, loads.ts, loads.css): two lines in the list of keys and a sheet's link, less
# the eight elements of the keys' own name and ring, which a page at rest no longer draws. The
# outline read as the map is cost a file, 13.9 KB and 3 elements: a group's marks fitted to its
# line, named and walked (strip.ts, 5.4 KB), 3.9 KB in the sheets, 4.4 KB in the modules that write
# a row and pick a cell, and three keys in the list of keys; the kit's own files were 0.3 KB heavier
# by then. A change that grows the map says in its commit what it cost and why; one past the line
# sets it again to its measured cost plus the room, writing that cost here. Every run's summary says
# the cost. A cell out of reach cost a file, 1.6 KB and an element: the marks' own sheet (marks.css)
# and its link. The map opened on one network cost 2 files and 6.1 KB: what it reads of one
# (network.ts, 1.5 KB), the keys in a module of their own, the page's having no line to spare
# (keymap.ts, 2.0 KB), the view fitted (follow.ts, 1.0 KB) and 1.6 KB in what lands, says and lists
# it. What he can do to an open cell cost 3 files, 7.6 KB and 10 elements: the acts and their keys
# (acts.ts), what is asked of the node and said back (acting.ts), the kit's one sender (act.ts), the
# acts drawn and keyed in the modules and the sheet that open a cell, and two rows in the list of
# keys. Talk's line and his words shown back took it to 84 files, 670.4 KB and 255 elements. A
# question waiting between two cells, drawn as a ring with its words, on a main grown since, took
# it to 85 files, 679.9 KB and 261 elements: what is read and drawn of a wait (waits.ts), its ink,
# and its words in the modules that open a cell, describe a mark and lay a row's asides. A cap on
# each cell that landed work on the reading's day, on a main grown since, took it to 87 files,
# 686.5 KB and 261 elements: what is counted and capped of its landings (landed.ts), the cap's ink,
# and its words in the modules that describe a mark and open a cell. A bud on each cell made in
# the last ten minutes took it to 88 files, 689.5 KB and 261 elements: what is grown and worn of a
# mark (buds.ts), the bud's ink, and its words in the modules that describe a mark and open a cell.
# A web past 400 marks painted, so that Return is answered within three frames at ten thousand
# cells where it took a second, took it to 95 files, 715.9 KB and 266 elements: the marks painted
# (dots.ts), the layers kept and laid (layer.ts, painted.ts), what is lit (lit.ts), a pointer
# answered by where the marks stand (pointed.ts), the names and an element's making in modules of
# their own, the stage having no line to spare (labels.ts, made.ts), and five elements the inks
# are read from. A page of fewer marks is sent them too, and uses none of it. Two chevrons on each
# tie into a cell overloaded took it to 96 files, 721.1 KB and 266 elements: what is read and drawn
# of a strain (strains.ts), its chevrons in the painters, and its words in the modules that
# describe a mark and open a cell. The day played back took it to 102 files, 744.9 KB and 275
# elements, 6 files, 23.8 KB and 9 elements more: the scale of the day and its sheet (day.ts,
# day.css), what is read of the day's talk and of a moment in it (talked.ts, past.ts), the one ask
# of the node (once.ts), the moment kept and drawn (playing.ts), 4.2 KB in the modules that place,
# key and say it, the scale's three elements and a row in the list of keys. All of it is sent with
# the page though he may never leave now: the scale answers the first press with no file to wait
# for. An earlier moment's marks lent clear ground, so a busy day's reads as calmly as now, took it
# from 102 files and 745.8 KB to 103 files, 751.6 KB and 275 elements: the ground lent and what
# stood on it when (lent.ts, 5.5 KB), and when each cell ended since stood, passed to the placing.
# A phone's scale of the day, lying across its window over the foot, took it to 103 files,
# 753.5 KB and 275 elements, 1.9 KB more and past the line by half of one: 1.0 KB in the scale's
# sheet, 0.6 KB in its module, and 0.3 KB in the map's sheet and the ground a phone gives it. A
# desk is sent it too, and uses none of it. The line is set again with the room it had when the
# day was first played back: 4 files, 8 KB and 16 elements.
BUDGET = Budget(files=107, kilobytes=762, elements=291)


def test_the_map_keeps_to_its_budget(opened: Opened) -> None:
    drawn_whole(opened.page, MARKS)
    opened.keeps_to(BUDGET)
    at_rest(opened.page)


# The address the machine's own check opens (live-reach-test.py), read out of that file: it
# runs only against a live machine, so this opens the very address it does.
LIVE_ASKS = re.compile(r'page\.goto\(f"\{ROOT\}mycelium/([^"]+)"\)')


def test_the_map_opened_as_the_machines_check_opens_it_says_it_reaches_every_cell(
    browser: Browser, served: Served
) -> None:
    asks = LIVE_ASKS.search((HERE / "live-reach-test.py").read_text())
    assert asks, "the machine's check opens no address this can read"
    with visiting(browser, home(served, asks[1])) as tab:
        html = tab.page.locator("html")
        expect(html, "the map never said its reach").to_have_attribute(
            "data-reach", re.compile("."), timeout=SOON_MS
        )
        said = json.loads(html.get_attribute("data-reach") or "{}")
        assert said["by"] == "talk", f"the map answered for its layout by {said['by']}"
        assert said["failures"] == [], f"the map misses {said['failures']}"
        assert (said["cells"], said["talk"]) == (MARKS, PAIRS), f"it judged {said}"


def passes_the_skills_checks(tab: Opened, *, walked: bool) -> None:
    """Hold the page as `tab` stands to the skill's page checks, and a map to its walk.

    The pixels, words and names probes first, since the checks after them open every fold,
    then what an interface may show before anything is pressed, the head and the list of
    keys, and last the walk, which presses keys on the map.
    """
    tab.holds_every_pixel()
    tab.passes_the_skills_checks()
    if walked:
        found = tab.probed("map.js")
        assert found == [], f"map.js at {tab.size} in the {tab.look} look found {found}"


@pytest.mark.parametrize("look", LOOKS)
@pytest.mark.parametrize("size", SIZES)
def test_the_map_at_rest_passes_the_skills_page_checks_and_its_walk(
    browser: Browser, served: Served, size: tuple[int, int], look: str
) -> None:
    with visiting(browser, home(served), size, look) as tab:
        tab.first(lambda page: drawn_whole(page, MARKS))
        passes_the_skills_checks(tab, walked=True)


# Opened, the cell that needs him says what it is for and draws a plan's bars; the busiest
# cuts a purpose in capitals and keeps four documents, one with more steps than a strip has
# bars, so the checks read every way a forage is drawn.
@pytest.mark.parametrize("look", LOOKS)
@pytest.mark.parametrize("size", SIZES)
@pytest.mark.parametrize("cell", [NEEDS, BUSIEST])
def test_the_map_with_a_cell_open_passes_the_skills_page_checks_and_its_walk(
    browser: Browser, served: Served, cell: str, size: tuple[int, int], look: str
) -> None:
    with visiting(browser, home(served), size, look) as tab:
        tab.first(lambda page: drawn_whole(page, MARKS))
        if cell == NEEDS:
            tab.page.keyboard.press("Enter")
            goes_in(tab.page, NEEDS)
        else:
            opens(tab.page, cell)
        passes_the_skills_checks(tab, walked=True)


@pytest.mark.parametrize("look", LOOKS)
@pytest.mark.parametrize("size", SIZES)
def test_the_outline_passes_the_skills_page_checks(
    browser: Browser, served: Served, size: tuple[int, int], look: str
) -> None:
    with visiting(browser, home(served), size, look) as tab:
        tab.first(lambda page: drawn_whole(page, MARKS))
        outlined(tab.page)
        balance_read(tab.page)
        passes_the_skills_checks(tab, walked=False)


@pytest.mark.parametrize("look", LOOKS)
@pytest.mark.parametrize("size", SIZES)
def test_the_balances_figure_passes_the_skills_page_checks(
    browser: Browser, served: Served, node: StandIn, size: tuple[int, int], look: str
) -> None:
    hot: Record = {"flag": "hot_while_cool", "hot": "osprey", "cool": "kestrel"}
    node.tell("balance", changed=[balance(hot, {"flag": "imbalanced"})])
    with visiting(browser, home(served, "#balance"), size, look) as tab:
        tab.first(lambda page: balance_read(page, "1 machine over its share, loads uneven"))
        figure = row(tab.page, "balance").locator(".loads")
        expect(figure.locator(".load"), "the balance drew no line a machine").to_have_count(2)
        expect(figure.locator(".why, .note"), "what it holds isn't said").to_have_count(2)
        passes_the_skills_checks(tab, walked=False)
