"""The map's names where a reader looks, its view moved once a step, its words cut at a word's end.

The page built by Nix, live in headless Chromium beside a stand-in node, as
map-reads-live-test.py reads it, on three realms. The made-up fleet gone quiet, each pair
last heard five hours before the fleet is told, as his own stands most hours: few of its
lines are plain, so a name finds room all through the web's middle, which is where the
names once stood as a wall of words, two under one mark and one beside a mark that was not
its own. The fleet as told, opened in the list and on the map. And node.json's small
realm, whose stand-in node a case tells of a change as a glide is under way.

Held here: how few names stand two steps closer; that a name starts by no mark but its
own and keeps a line's room from every other; that a name with no word's end to be cut at
is said; that one step by key is one glide, whatever lands in it, and plus with a cell
open says why it moved nothing; that two names said aside read as a list, each as wide as
the words it shows; that a plan's title, what a cell is for, a row's name and what it asks
are words a line hides whole; and that a phone breaks a place only between its repository
and its tree.
"""

import math
import re
from contextlib import contextmanager
from typing import TYPE_CHECKING

import pytest
from map_live import (
    FLEET_MARKS,
    PACED,
    PHONE_SIZE,
    RECEPTOR,
    SLOWED,
    SOON_MS,
    at_rest,
    at_the_fleets_moment,
    closer,
    drawn_whole,
    feeding,
    fleet,
    fleet_names,
    fleet_needs,
    fleet_picture,
    foot,
    here,
    home,
    mark,
    placed,
    rested_on,
    serve_realm,
    visiting,
)
from playwright.sync_api import Browser, Page, expect

if TYPE_CHECKING:
    from collections.abc import Iterator
    from pathlib import Path

    from fleet_live import Box, Reading
    from live_page import Served
    from stand_in_daemon import StandIn

# How long before the fleet is told each of its pairs was last heard, once it has gone quiet.
QUIET_MS = 5 * 60 * 60_000
# The desks a name is judged at: a laptop's window and the narrowest the page calls a desk.
DESKS = [(1280, 800), (1024, 700)]
# How many times in two steps by key are, and the closest the map goes, as the map says them.
TWO_STEPS = ["1.5", "2.25"]
THREE_STEPS = [*TWO_STEPS, "3.38"]
# A line's room, as tall as a name stands, which two names keep between them; how far a
# name's start keeps from a mark that is not its own; and how wide the sprig before the
# keys' own name stands, which is where that name starts. Each as said.ts has it, in px.
LINE = 19
START = 16
SPRIG = 26
# How tall a name stands over its baseline and under it, and its line of facts under that.
OVER, UNDER, FACTS = 15, 4, 17
# How far a measure read off the page may be out, in px.
NEAR = 1
# How many marks in view a name at rest stands for two steps in, and how many of the
# busiest a view names whatever it holds.
MARKS_A_NAME = 4
BUSIEST = 8
# The fleet's cell that needs him, keeps a plan titled in 93 characters, talks with 32 and
# works deep in a tree.
ASKS_AND_PLANS = "F0001"
# How many characters a cell is said aside in at the most, how many of those it talks with
# a cell names, and how many parts a place in a tree has: its repository and its tree.
ASIDE_NAME = 20
TALK_NAMED = 2
PLACE_PARTS = 2

# Counts each frame taken back before it ran and asked for again in the same turn: a glide
# cut short and begun again. A glide set where it was going by its own late timer takes its
# frame back and asks for none, so it is none. And notes when the marks were last drawn, by
# the page's own clock: a drawing says each mark's cell again whether or not it renames one,
# and a reading handed over is always drawn, so no reading the page's floor counts from is
# later than that, one that renames nothing among them. And counts each reading that
# renames a mark while the map glides.
WATCHED = """(() => {
  const pending = new Set();
  let taken = false;
  globalThis.glidesCut = 0;
  globalThis.readInGlide = 0;
  globalThis.lastRead = 0;
  const ask = globalThis.requestAnimationFrame.bind(globalThis);
  const drop = globalThis.cancelAnimationFrame.bind(globalThis);
  globalThis.requestAnimationFrame = (run) => {
    globalThis.glidesCut += taken ? 1 : 0;
    taken = false;
    const id = ask((at) => { pending.delete(id); run(at); });
    pending.add(id);
    return id;
  };
  globalThis.cancelAnimationFrame = (id) => {
    if (pending.delete(id)) {
      taken = true;
      queueMicrotask(() => { taken = false; });
    }
    drop(id);
  };
  document.addEventListener("DOMContentLoaded", () => {
    new MutationObserver((moves) => {
      globalThis.lastRead = performance.now();
      if (moves.some((move) => move.target.getAttribute("aria-label") !== move.oldValue)) {
        const gliding = document.querySelector("#web").dataset.state === "gliding";
        globalThis.readInGlide += gliding ? 1 : 0;
      }
    }).observe(document.querySelector("#cells"), {
      subtree: true, attributes: true, attributeFilter: ["aria-label"], attributeOldValue: true,
    });
  });
})()"""

# Each name as the map draws it, where its words start on their baseline and how wide they
# draw, each mark's middle and radius, and each hair's two ends, all in the map's own px.
NAMES_READ = """() => {
  const facts = document.querySelector("#names text.sub");
  return {
    names: [...document.querySelectorAll("#names text[data-name]")].map((text) => ({
      cell: text.dataset.name, words: text.textContent,
      here: text.classList.contains("here"),
      x: Number(text.getAttribute("x")), y: Number(text.getAttribute("y")),
      wide: text.getBBox().width,
    })),
    facts: facts === null ? 0 : facts.getBBox().width,
    marks: [...document.querySelectorAll("#cells [data-key]")].map((each) => {
      const [x, y] = each.getAttribute("transform").match(/-?[\\d.]+/g).map(Number);
      const shape = each.querySelector(".cell");
      const r = shape.tagName === "circle" ? Number(shape.getAttribute("r"))
        : Number(shape.getAttribute("width")) / 2;
      const faint = shape.classList.contains("silent");
      return { cell: each.dataset.key.slice(2), x, y, r, faint };
    }),
    hairs: [...document.querySelectorAll("#names line.hair")].map((each) =>
      ["x1", "y1", "x2", "y2"].map((end) => each[end].baseVal.value)),
    ground: [innerWidth, innerHeight],
  };
}"""


@pytest.fixture
def quiet_served(tmp_path: Path) -> Iterator[Served]:
    """Serve the map beside a node holding the fleet gone quiet, each pair heard hours back."""
    kinds = fleet()
    quiet = [{**tie, "heard": int(float(str(tie["heard"]))) - QUIET_MS} for tie in kinds["tie"]]
    yield from serve_realm(tmp_path, {**kinds, "tie": quiet})


def watched(page: Page) -> None:
    """Have `page` count its glides cut short and note each reading, its clock paced."""
    page.add_init_script(PACED)
    page.add_init_script(WATCHED)


@contextmanager
def watching(browser: Browser, served: Served, size: tuple[int, int] = DESKS[0]) -> Iterator[Page]:
    """Open the map of a fleet at its moment, drawn whole, the keys on it, its glides counted."""

    def before(page: Page) -> None:
        at_the_fleets_moment(page)
        page.add_init_script(WATCHED)

    with visiting(browser, home(served), size, "dark", before) as tab:
        tab.first(lambda page: drawn_whole(page, FLEET_MARKS))
        tab.page.locator("#web").focus()
        yield tab.page


def box_of(name: Reading, facts: float) -> Box:
    """Give the box a name takes as the map places it: its sprig and its facts with it."""
    x, y, wide = float(str(name["x"])), float(str(name["y"])), float(str(name["wide"]))
    if name["here"]:
        under = FACTS if facts > 0 else 0
        return [x - SPRIG, y - OVER, x + max(wide, facts), y + UNDER + under]
    return [x, y - OVER, x + wide, y + UNDER]


def crowding(read: Reading) -> list[str]:
    """Say each two names that stand nearer than a line's room, across and down."""
    names: list[Reading] = read["names"]
    boxes = [box_of(each, float(str(read["facts"]))) for each in names]
    faults = []
    for at, (one, box) in enumerate(zip(names, boxes, strict=True)):
        for other, against in zip(names[at + 1 :], boxes[at + 1 :], strict=True):
            across = max(against[0] - box[2], box[0] - against[2])
            down = max(against[1] - box[3], box[1] - against[3])
            if across < LINE - NEAR and down < LINE - NEAR:
                faults.append(
                    f'"{one["words"]}" and "{other["words"]}" stand {across:.0f} px apart '
                    f"across and {down:.0f} down"
                )
    return faults


def on_a_hair(box: Box, read: Reading) -> bool:
    """Say whether a hair of the map's ends at `box`, so the name there stands off its mark."""
    hairs: list[list[float]] = read["hairs"]
    reach = 2 * UNDER
    return any(
        box[0] - reach <= hair[2] <= box[2] + reach and box[1] - reach <= hair[3] <= box[3] + reach
        for hair in hairs
    )


def misleading(read: Reading) -> list[str]:
    """Say each name that starts by a mark that is not its own.

    A name at rest, and the keys' own where it stands off its mark on a hair: by its mark
    with no place clear the keys' own is said over the least of the web, wherever that is.
    And the keys' own may start by a mark that talks with no one, as it may lie over one.
    """
    names: list[Reading] = read["names"]
    marks: list[Reading] = read["marks"]
    faults = []
    for name in names:
        box = box_of(name, float(str(read["facts"])))
        if name["here"] and not on_a_hair(box, read):
            continue
        span = START + (SPRIG if name["here"] else 0)
        for each in marks:
            x, y, r = (float(str(each[side])) for side in ("x", "y", "r"))
            by = (
                x + r > box[0] - START + NEAR
                and x - r < box[0] + span - NEAR
                and y + r > box[1] - START + NEAR
                and y - r < box[3] + START - NEAR
            )
            if by and each["cell"] != name["cell"] and not (name["here"] and each["faint"]):
                far = math.hypot(
                    max(box[0] - x, 0, x - box[0] - span), max(box[1] - y, 0, y - box[3])
                )
                faults.append(
                    f'"{name["words"]}" starts {far - r:.0f} px from the mark of {each["cell"]}'
                )
    return faults


# On his fleet, quiet for hours, a name stood 12 px right of a mark that was not its own;
# two stood one under the other, 3 px apart, and read as one name's two lines; two in a row
# stood 6 px apart; and a name at rest stood 18 px over the keys' own.
@pytest.mark.parametrize("size", DESKS)
def test_a_name_starts_by_no_mark_but_its_own_and_keeps_a_lines_room_from_every_other(
    browser: Browser, quiet_served: Served, size: tuple[int, int]
) -> None:
    with watching(browser, quiet_served, size) as page:
        rested_on(page)
        faults: list[str] = []
        named = 0
        for times in (None, *TWO_STEPS):
            if times is not None:
                page.keyboard.press("+")
            closer(page, times)
            # The keys where they rest, then on each of four marks more, an arrow at a time.
            for key in ("", "ArrowRight", "ArrowDown", "ArrowLeft", "ArrowLeft"):
                if key:
                    page.keyboard.press(key)
                    closer(page, times)
                read: Reading = page.evaluate(NAMES_READ)
                named += len(read["names"])
                said = f"{times or 'the whole web'}, after {key or 'no key'}"
                faults += [f"{said}: {each}" for each in crowding(read) + misleading(read)]
        assert named > 3 * len(DESKS) * BUSIEST, f"only {named} names stood, proving little"
        assert faults == [], f"{faults} ({fleet_picture(page)})"


# Two steps in, his fleet's window held 18 to 22 names through its middle: the wall of
# words. The share named grows evenly to the closest, so two steps in it is one in four.
def test_two_steps_closer_a_quiet_fleet_names_one_mark_in_four_at_the_most(
    browser: Browser, quiet_served: Served
) -> None:
    with watching(browser, quiet_served) as page:
        for times in TWO_STEPS:
            page.keyboard.press("+")
            closer(page, times)
        read: Reading = page.evaluate(NAMES_READ)
        width, height = read["ground"]
        seen = [
            at for at in placed(page).items() if 0 <= at[1][0] <= width and 0 <= at[1][1] <= height
        ]
        needing = sum(1 for cell, _ in seen if cell in fleet_needs())
        names: list[Reading] = read["names"]
        rest = [each for each in names if not each["here"]]
        assert len(seen) > 3 * BUSIEST, f"only {len(seen)} marks are in view, proving nothing"
        assert len(rest) > 0, "no name stands at rest two steps in, proving nothing"
        most = max(math.ceil(len(seen) / MARKS_A_NAME), BUSIEST + needing)
        assert len(rest) <= most, (
            f"two steps in, {len(rest)} names stand at rest among {len(seen)} marks in view, "
            f"{needing} of which need him ({fleet_picture(page)})"
        )


# A name whose first word no cut holds was never said at rest: two words or nothing, and it
# has no second word a cut can end before.
def test_a_name_with_no_words_end_to_be_cut_at_is_said_cut_inside_its_word(
    page: Page, node: StandIn
) -> None:
    unbroken = "\u03c0 - Supercalifragilisticexpialidocious Hull - tester"
    node.tell("cell", changed=[{"key": "cell:GULL01", "window": unbroken}])
    expect(
        page.locator('#names text[data-name="GULL01"]'),
        "a cell named by one long word is not said at rest, cut inside that word",
    ).to_have_text("Supercalifragilisticexpia...", timeout=SOON_MS)


def goes_in(page: Page) -> str:
    """Press Return and give the cell the map went in to, once its outline hangs at rest."""
    page.keyboard.press("Enter")
    web = page.locator("#web")
    expect(web, "Return went in to no cell").to_have_attribute(
        "data-within", re.compile("^c:"), timeout=SOON_MS
    )
    expect(web, "the map never came to rest").to_have_attribute(
        "data-state", "settled", timeout=SOON_MS
    )
    expect(page.locator("#opened"), "no outline hung").to_be_visible(timeout=SOON_MS)
    return str(web.get_attribute("data-within"))


def glides_cut(page: Page) -> int:
    """Give how many glides were cut short and begun again since the page loaded."""
    cut: int = page.evaluate("() => globalThis.glidesCut")
    return cut


def is_shut(page: Page) -> None:
    """Expect nothing to be open on the map, and the map at rest."""
    web = page.locator("#web")
    expect(web, "the map was still in on a cell").not_to_have_attribute(
        "data-within", re.compile("."), timeout=SOON_MS
    )
    expect(web, "the map never came to rest").to_have_attribute(
        "data-state", "settled", timeout=SOON_MS
    )


# 0 with a cell open in a closer view began a glide out to the view he had, then began
# another to the whole web; stepping out of a cell that lay out of that view began one to
# the view and one more to the view moved to hold the cell. Each is one step: one glide.
def test_zero_from_a_cell_opened_in_a_closer_view_is_one_glide(
    browser: Browser, fleet_served: Served
) -> None:
    with watching(browser, fleet_served) as page:
        for times in TWO_STEPS:
            page.keyboard.press("+")
            closer(page, times)
        goes_in(page)
        before = glides_cut(page)
        page.keyboard.press("0")
        is_shut(page)
        closer(page, None)
        cut = glides_cut(page) - before
        assert cut == 0, f"0 from an opened cell began its glide {cut + 1} times"


WENT_IN = """(was) => {
  const web = document.querySelector("#web");
  const within = web.dataset.within;
  return within !== undefined && within !== was && web.dataset.state === "settled" && within;
}"""


def test_stepping_out_of_a_cell_out_of_the_view_he_had_is_one_glide(
    browser: Browser, fleet_served: Served
) -> None:
    with watching(browser, fleet_served) as page:
        for times in THREE_STEPS:
            page.keyboard.press("+")
            closer(page, times)
        width, height = page.evaluate("() => [innerWidth, innerHeight]")
        near = placed(page)
        away = {
            cell
            for cell in fleet_needs()
            if not (0 <= near[cell][0] <= width and 0 <= near[cell][1] <= height)
        }
        assert away, "every cell that needs him is in this view, proving nothing"
        # n goes in to each cell that needs him in turn, and so in time to one out of the view.
        within = ""
        for _ in fleet_needs():
            page.keyboard.press("n")
            within = str(page.wait_for_function(WENT_IN, arg=within, timeout=SOON_MS).json_value())
            if within.removeprefix("c:") in away:
                break
        assert within.removeprefix("c:") in away, f"n never went in to one of {away}"
        before = glides_cut(page)
        page.keyboard.press("-")
        is_shut(page)
        closer(page, THREE_STEPS[-1])
        assert placed(page) != near, "stepping out left the view where it was, proving nothing"
        cut = glides_cut(page) - before
        assert cut == 0, f"stepping out of a cell out of the view began its glide {cut + 1} times"


# The page takes a reading no sooner than this after the last, in ms (feeds.ts), so one told
# sooner waits, and lands after the glide it was told in.
FLOOR_MS = 2000
# The cell a reading renames, which moves no mark and no line, and each name it is given: a
# reading handed over is seen as its mark says the new one.
RENAMED = "TERN01"
NAMES = ["Mend The Nets", "Whip The Rope", "Splice The Line"]


# A reading lands whenever the node says, so in a glide as often as not: it draws the foot
# and the marks it changed, and moves no view that a step is moving. The glide is slowed,
# so the reading is handed over inside it for certain, and each step ends with the keys'
# mark in sight.
def test_a_step_out_is_one_glide_though_a_reading_lands_in_it(
    browser: Browser, served: Served, node: StandIn
) -> None:
    with visiting(browser, home(served), DESKS[0], "dark", watched) as tab:
        page = tab.page
        at_rest(page)
        page.locator("#web").focus()
        rested_on(page)
        for times in TWO_STEPS:
            page.keyboard.press("+")
            closer(page, times)
        for name, key, times in zip(NAMES, "-+-", ("1.5", "2.25", "1.5"), strict=True):
            # A reading told sooner than the page's floor after the last it took would wait
            # out the glide: the page's own clock says when the floor has passed.
            page.wait_for_function(
                "(floor) => performance.now() - globalThis.lastRead > floor", arg=FLOOR_MS + 100
            )
            before = glides_cut(page)
            reads: int = page.evaluate("() => globalThis.readInGlide")
            page.evaluate("(slowed) => globalThis.paced(1 / slowed)", SLOWED)
            page.keyboard.press(key)
            expect(page.locator("#web"), f"{key} began no glide").to_have_attribute(
                "data-state", "gliding", timeout=SOON_MS
            )
            window = f"\u03c0 - {name} - harbour"
            node.tell("cell", changed=[{"key": f"cell:{RENAMED}", "window": window}])
            expect(mark(page, RENAMED), "the reading was never handed over").to_have_attribute(
                "aria-label", re.compile(f"^{name},"), timeout=SOON_MS
            )
            landed = page.evaluate("() => globalThis.readInGlide") - reads
            page.evaluate("() => globalThis.paced(1)")
            closer(page, times)
            assert landed == 1, f"{landed} readings were handed over while the view glided"
            cut = glides_cut(page) - before
            assert cut == 0, f"{key} began its glide {cut + 1} times as a reading landed"
            width, height = page.evaluate("() => [innerWidth, innerHeight]")
            x, y = placed(page)[here(page)]
            inside = 0 <= x <= width and 0 <= y <= height
            assert inside, f"after {key} the keys' mark stands at {x}, {y}, out of the window"


# Plus with a cell open moved nothing, said nothing and took what the foot last said away.
def test_plus_with_a_cell_open_says_why_the_map_goes_no_closer(page: Page) -> None:
    page.locator("#web").focus()
    within = goes_in(page)
    page.keyboard.press("+")
    expect(
        foot(page), "plus with a cell open said nothing of why it moved nothing"
    ).to_contain_text("The map goes no closer while a cell is open.")
    page.keyboard.press("=")
    expect(foot(page), "a second press said the same, so nothing new to hear").to_contain_text(
        "Still no closer while a cell is open."
    )
    expect(page.locator("#web"), "plus shut the cell that was open").to_have_attribute(
        "data-within", within
    )


def opens(page: Page, cell: str, *, on_the_map: bool) -> str:
    """Open `cell` on the map by its address, or its row in the list, and say where it is found."""
    if on_the_map:
        page.evaluate("(cell) => { location.hash = `#cell=${cell}`; }", cell)
        web = page.locator("#web")
        expect(web, f"the map never went in to {cell}").to_have_attribute(
            "data-within", f"c:{cell}", timeout=SOON_MS
        )
        expect(web, "the map never came to rest").to_have_attribute(
            "data-state", "settled", timeout=SOON_MS
        )
        expect(page.locator("#opened"), f"{cell}'s outline never hung").to_be_visible()
        return "#opened"
    page.keyboard.press(".")
    expect(page.locator("#outline"), "the list never took the map's place").to_be_focused()
    row = page.locator(f'#outline [role=treeitem][data-id="c:{cell}"]')
    row.locator(":scope > :first-child").click()
    expect(row, f"{cell}'s row never opened").to_have_attribute("aria-expanded", "true")
    return f'#outline [data-id="c:{cell}"]'


# The line of who a cell talks with: each name's link, the words it shows and where they
# end, what resting on it says, each dot between two names, and where what follows starts.
TALK_READ = """(found) => {
  const line = document.querySelector(`${found} .aside.talk`);
  const inked = (each) => {
    const range = document.createRange();
    range.selectNodeContents(each);
    return range.getBoundingClientRect();
  };
  return {
    said: line.textContent.replace(/\\s+/g, " ").trim(),
    names: [...line.querySelectorAll("a")].map((name) => {
      const box = name.getBoundingClientRect();
      const shown = [...name.querySelectorAll(".w")]
        .filter((word) => word.getBoundingClientRect().right <= box.right + 1);
      return {
        words: name.textContent, title: name.getAttribute("title"),
        cell: name.getAttribute("href").replace("#cell=", ""),
        left: box.left, right: box.right,
        ends: shown.length === 0 ? box.left : inked(shown.at(-1)).right,
      };
    }),
    dots: [...line.querySelectorAll(".named > .sep-said")].map((dot) => {
      const box = inked(dot.firstChild);
      return { said: dot.textContent.trim(), left: box.left, right: box.left + box.width };
    }),
    rest: line.querySelector(".rest")?.getBoundingClientRect().left ?? null,
  };
}"""


def list_faults(read: Reading) -> list[str]:
    """Say where two names said aside don't read as a list, each as wide as its words."""
    names: list[Reading] = read["names"]
    dots: list[Reading] = read["dots"]
    whole = fleet_names()
    faults = []
    if len(dots) != len(names) - 1 or any(each["said"] != "\u00b7" for each in dots):
        faults.append(f"{len(names)} names are parted by {dots}, not the page's dot between two")
    if "," in str(read["said"]):
        faults.append(f'a comma parts its names: "{read["said"]}"')
    for name in names:
        words, named = str(name["words"]), whole[str(name["cell"])]
        room = float(str(name["right"])) - float(str(name["ends"]))
        if room > NEAR:
            faults.append(f'"{words}" is a box {room:.1f} px wider than the words it shows')
        if len(words) > ASIDE_NAME:
            faults.append(f'"{words}" runs to {len(words)} characters')
        if words != named and (not words.endswith("...") or name["title"] != named):
            faults.append(
                f'"{words}" is cut from "{named}", which resting on it says as {name["title"]!r}'
            )
    if len(names) == len(dots) + 1 and len(dots) == 1:
        before = float(str(dots[0]["left"])) - float(str(names[0]["ends"]))
        after = float(str(names[1]["left"])) - float(str(dots[0]["right"]))
        if abs(before - after) > NEAR:
            faults.append(
                f"the dot stands {before:.1f} px after one name and {after:.1f} before the next"
            )
    return faults


# "Rig The Finch's…      Chart The Tern's…        and 30 more": a name's box was as wide as
# its words uncut, so the room after one the line cut was a word's or five.
@pytest.mark.parametrize("size", DESKS)
@pytest.mark.parametrize("on_the_map", [False, True], ids=["in the list", "on the map"])
def test_two_names_said_aside_read_as_a_list_each_as_wide_as_the_words_it_shows(
    browser: Browser, fleet_served: Served, size: tuple[int, int], *, on_the_map: bool
) -> None:
    with watching(browser, fleet_served, size) as page:
        found = opens(page, ASKS_AND_PLANS, on_the_map=on_the_map)
        read: Reading = page.evaluate(TALK_READ, found)
        assert len(read["names"]) == TALK_NAMED, f"it names {read['names']}"
        assert list_faults(read) == [], f"{list_faults(read)}: {read['said']}"


# Each thing at `found` that the page may cut: what it says, whether it is cut, where its
# box stands, any words it holds outside a box of their own, and each of its words' boxes,
# which a line hides whole: what it holds, how it is laid out, and whether the lines the
# thing shows hold it whole.
CUTS_READ = """(found) => [...document.querySelectorAll(found)].map((each) => {
  const lines = each.querySelector(":scope > .wrap") ?? each;
  const [box, room] = [each, lines].map((one) => one.getBoundingClientRect());
  return {
    said: each.textContent.trim().replace(/\\s+/g, " "),
    cut: lines.scrollWidth > lines.clientWidth + 1 || lines.scrollHeight > lines.clientHeight + 1,
    left: box.left, right: box.right, wide: room.width, lined: lines !== each,
    bare: [...lines.childNodes].filter((node) => node.nodeType === 3 && node.data.trim())
      .map((node) => node.data.trim()),
    words: [...lines.querySelectorAll(":scope > .w")].map((word) => {
      const at = word.getBoundingClientRect();
      return {
        said: word.textContent, laid: getComputedStyle(word).display, wide: at.width,
        shown: at.right <= room.right + 1 && at.bottom <= room.bottom + 1,
      };
    }),
  };
})"""
# A stop a word may end in, which leads into what was cut off: no cut ends on one.
STOP = (",", ";", ":")

# Of those, what is kept to one line, and so is cut at every size.
ONE_LINE = ("a row's name", "a plan's title")
# What an opened cell and the list cut where it is too long, each by what finds it.
CUT_AT_REST = {
    "a row's name": "#outline .node:not(.open) > .line > .name",
    "what a row asks": "#outline .node:not(.open) > .line > .says.asks",
    "a plan's title": "#outline .node.open .kid.document > .what",
    "what a cell is for": "#outline .node.open .for",
}


def cut_faults(page: Page, what: str, found: str) -> tuple[int, list[str]]:
    """Count the things at `found` that are cut, and say each not cut at a word's end.

    Measured as laid out: every word of a cut thing is a box of its own that its line shows
    whole or hides whole, only one wider than the line by itself is cut inside, the last
    word shown is followed by one hidden, and on one line it ends in no stop.
    """
    read: list[Reading] = page.evaluate(CUTS_READ, found)
    cut = [each for each in read if each["cut"]]
    faults = []
    for each in cut:
        words: list[Reading] = each["words"]
        said = f'{what}, "{str(each["said"])[:40]}"'
        shown = [word for word in words if word["shown"]]
        if each["bare"] or any(word["laid"] != "inline-block" for word in words):
            faults.append(f"{said}, holds words in no box a line hides whole: {each['bare']}")
        elif len(shown) == len(words):
            faults.append(f"{said}, is cut though each of its {len(words)} words is shown")
        elif not shown and float(str(words[0]["wide"])) <= float(str(each["wide"])):
            faults.append(f"{said}, shows no word whole though its first fits its line")
        elif shown and not each["lined"] and str(shown[-1]["said"]).rstrip().endswith(STOP):
            faults.append(f'{said}, is cut after "{shown[-1]["said"]}", on a stop')
    return len(cut), faults


# "Ni…", "togethe…", "de…", "Dur…": a plan's title, what a cell is for, a row's name and
# what it asks were each cut where the line ran out, inside a word as soon as not.
@pytest.mark.parametrize("size", [*DESKS, PHONE_SIZE])
def test_what_a_row_and_an_opened_cell_cut_is_cut_at_a_words_end(
    browser: Browser, fleet_served: Served, size: tuple[int, int]
) -> None:
    with watching(browser, fleet_served, size) as page:
        opens(page, ASKS_AND_PLANS, on_the_map=False)
        faults: list[str] = []
        for what, found in CUT_AT_REST.items():
            cut, split = cut_faults(page, what, found)
            # What a row asks and what a cell is for have two lines, which a desk's hold
            # whole: a phone's are held to cut them.
            held = cut > 0 or (size != PHONE_SIZE and what not in ONE_LINE)
            assert held, f"{what} is cut nowhere at {size}, proving nothing"
            faults += split
        assert faults == [], f"{faults}"


# A name cut at its column's end stood a letter's room from what its row asks: two runs of
# words read as one. Between them stands a mark's column, as before the name.
@pytest.mark.parametrize("size", DESKS)
def test_a_rows_name_ends_a_marks_column_short_of_what_the_row_says(
    browser: Browser, fleet_served: Served, size: tuple[int, int]
) -> None:
    with watching(browser, fleet_served, size) as page:
        page.keyboard.press(".")
        expect(page.locator("#outline"), "the list never took the map's place").to_be_focused()
        names: list[Reading] = page.evaluate(CUTS_READ, CUT_AT_REST["a row's name"])
        says: list[Reading] = page.evaluate(CUTS_READ, CUT_AT_REST["what a row asks"])
        rem: float = page.evaluate(
            "() => Number.parseFloat(getComputedStyle(document.documentElement).fontSize)"
        )
        assert says, "no row asks, proving nothing"
        gaps = [
            float(str(asked["left"])) - float(str(name["right"]))
            for name, asked in zip(names, says, strict=False)
        ]
        assert min(gaps) >= 2 * rem - NEAR, (
            f"a name's column ends {min(gaps)} px short of what its row says, not {2 * rem}"
        )


# Where a cell works, as a phone sets it: each run of its words, the lines it takes and
# whether its box cuts it; and the line's own box.
PLACE_READ = """(found) => {
  const line = document.querySelector(`${found} .aside.place .cut`);
  const walk = document.createTreeWalker(line, NodeFilter.SHOW_TEXT);
  const runs = [];
  for (let text = walk.nextNode(); text !== null; text = walk.nextNode()) {
    const range = document.createRange();
    range.selectNodeContents(text);
    const boxes = [...range.getClientRects()].filter((box) => box.width > 1 && box.height > 1);
    if (text.data.trim().length > 1 && boxes.length > 0) {
      const held = text.parentElement.closest(".part, .w") ?? text.parentElement;
      runs.push({
        words: text.data.trim(),
        tops: [...new Set(boxes.map((box) => Math.round(box.top)))],
        cut: held.scrollWidth > held.clientWidth + 1,
        start: boxes[0].left >= held.getBoundingClientRect().left - 1,
      });
    }
  }
  return { runs, wide: line.getBoundingClientRect().width };
}"""


# On a phone a place wrapped as written, and broke at a hyphen inside its tree's name.
@pytest.mark.parametrize("on_the_map", [False, True], ids=["in the list", "on the map"])
def test_a_phone_breaks_a_place_between_its_repository_and_its_tree_and_nowhere_else(
    browser: Browser, fleet_served: Served, *, on_the_map: bool
) -> None:
    with watching(browser, fleet_served, PHONE_SIZE) as page:
        found = opens(page, ASKS_AND_PLANS, on_the_map=on_the_map)
        read: Reading = page.evaluate(PLACE_READ, found)
        runs: list[Reading] = read["runs"]
        assert len(runs) == PLACE_PARTS, f"its place is said as {runs}, not a repository and a tree"
        broken = [each for each in runs if len(each["tops"]) != 1]
        assert broken == [], f"a part of its place breaks inside itself: {broken}"
        # One too long for the line even so is cut at its start, where its end still tells.
        cut_at_end = [each for each in runs if each["cut"] and each["start"]]
        assert cut_at_end == [], f"a part too long for its line is cut at its end: {cut_at_end}"


# What a cell fed by node.json's receptor asks, longer than two lines of the list hold.
ASKS = " ".join(["Which thread should the sails be mended with, the waxed or the plain?"] * 6)
# The rows inside the opened row at `found`: what each says, its tone, how many lines it
# takes, whether it is cut, and the ink it is said in beside the ink of asking and of alarm.
KIDS_READ = """(found) => [...document.querySelectorAll(`${found} .kid.cell`)].map((kid) => {
  const says = kid.querySelector(".says");
  const lines = says.querySelector(":scope > .wrap");
  const probe = (ink) => {
    const probe = document.body.appendChild(document.createElement("i"));
    probe.style.color = `var(${ink})`;
    const { color } = getComputedStyle(probe);
    probe.remove();
    return color;
  };
  return {
    cell: kid.getAttribute("href"), tone: says.classList[1] ?? "", lined: lines !== null,
    lines: Math.round(says.getBoundingClientRect().height
      / Number.parseFloat(getComputedStyle(says).lineHeight)),
    cut: lines !== null && lines.scrollHeight > lines.clientHeight + 1,
    ink: getComputedStyle(says).color, asks: probe("--asks-words"), alert: probe("--alert-words"),
  };
})"""


# No case held a receptor's row with a cell that asks or one stuck: in the list such a row
# said what it asked on as many lines as it took, where every other row that asks has two.
def test_a_receptors_cell_that_asks_and_one_stuck_say_so_on_two_lines_in_the_list(
    page: Page, node: StandIn
) -> None:
    node.tell(
        "cell",
        changed=[
            {"key": "cell:GULL01", "standing": "needs-you", "asks": ASKS},
            {"key": "cell:HERON1", "standing": "stuck"},
        ],
    )
    node.tell("fed", changed=[feeding("GULL01"), feeding("HERON1")])
    page.locator("#web").focus()
    page.keyboard.press(".")
    expect(page.locator("#outline"), "the list never took the map's place").to_be_focused()
    page.locator('#outline [role=treeitem][data-id="f:receptor"] > :first-child').click()
    row = page.locator(f'#outline [role=treeitem][data-id="c:{RECEPTOR}"]')
    expect(row, "the receptor has no row in the list").to_be_visible(timeout=SOON_MS)
    row.locator(":scope > :first-child").click()
    expect(row, "the receptor's row never opened").to_have_attribute("aria-expanded", "true")
    expect(row.locator(".kid.cell"), "it lists the cells it fed").to_have_count(2, timeout=SOON_MS)
    kids: list[Reading] = page.evaluate(KIDS_READ, f'#outline [data-id="c:{RECEPTOR}"]')
    by_tone = {str(each["tone"]): each for each in kids}
    assert set(by_tone) == {"asks", "alert"}, f"its rows say {kids}"
    asks, stuck = by_tone["asks"], by_tone["alert"]
    assert (asks["lines"], asks["cut"]) == (2, True), f"what it asks takes {asks}"
    assert [asks["lined"], stuck["lined"]] == [True, True], f"not held to two lines: {kids}"
    assert asks["ink"] == asks["asks"], f"what it asks is said in {asks['ink']}"
    assert (stuck["lines"], stuck["ink"]) == (1, stuck["alert"]), f"that it is stuck: {stuck}"
