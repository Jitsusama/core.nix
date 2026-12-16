"""The map opened on one network: fitted to its cells, the rest dimmed, the keys on its lead.

The page built by Nix, live in headless Chromium beside a stand-in node, as
map-reads-live-test.py reads it, opened at `#network=NAME` as the launcher opens it: on
the made-up fleet, whose network of ties is its dense middle and whose one tree is named
with a colon and slashes, and on node.json's small realm. The networks come through the
real server and the node's feed as home.nix declares it, which passes four fields of one.

Held here, measured as the browser laid the page out and drew it: that every cell of the
network stands inside the window, clear of the head's words and of the foot, at a desk
and on a phone; that every other mark is drawn at less than half the strength of the
network's own, and a tie between two of them at less than half what it is once the
network is let go; that the keys stand on the network's lead, or on no cell where the map
draws none for it; that the foot says which network in its own line, with no control
added; that Escape, a press on open ground and minus each let the cell go first and then
the network, the foot saying so and the address following; that a name no network bears
is said so over the whole map; that a node which hasn't told its networks yet is waited
on, its watch broken or refused, by a page that joins the watch once it is broken too,
the address kept and nothing said of the name, and the
network taken once it tells them; that a network the node stops telling is said to be
none, the address kept, and held again once told; that his first act, a key or the wheel,
ends the wait on a name the node doesn't tell, which is then taken no more; that the
address changing is followed and a reading
keeps the network; that the outline keeps it, its cells leading each list and the rest
standing back; and that stepping out of the outline with no network held says nothing
of one.
"""

import json
import re
import statistics
from typing import TYPE_CHECKING, TypedDict
from urllib.parse import quote

import pytest
from live_page import readied
from map_live import (
    DESK_SIZE,
    FED,
    FLEET_MARKS,
    HERE,
    MARKS,
    PHONE_SIZE,
    SOON_MS,
    Kinds,
    Record,
    at_rest,
    at_the_fleets_moment,
    closer,
    drawn_whole,
    fleet,
    foot,
    here,
    home,
    is_told,
    mark,
    visiting,
    visiting_the_fleet,
)
from playwright.sync_api import Browser, Page, expect

if TYPE_CHECKING:
    from collections.abc import Iterator
    from contextlib import AbstractContextManager

    from live_page import Opened, Served
    from stand_in_daemon import StandIn

# The fleet's networks as it tells them, by name: its dense middle, a network of ties,
# and the one tree two of its cells hold, far apart in the open ground.
NETWORKS = {str(each["name"]): each for each in fleet()["network"]}
MIDDLE, TREE = "ties.f0000", "tree.github:skiff/harbour:joel/a-heron-reads-the-tide-tables"
# His own window, and a phone's.
OWN_SIZE = (1260, 790)
# How strong a mark that stands back is drawn beside one that doesn't, at the most, and a
# tie beside what it is with no network held: less than half, so the eye parts them at once.
BACK = 0.5
# How far up from the window's foot the map's ground has thinned out to nothing (site.css).
THINNED = 34

# Where each mark's middle falls in the window and how strong it is drawn, by its cell; the
# box the head's words take; and the window. A mark's strength is its own opacity as the
# browser resolved it, which is all that dims one.
LAID = """() => {
  const box = (found) => {
    const at = document.querySelector(found).getBoundingClientRect();
    return [at.left, at.top, at.right, at.bottom];
  };
  const all = [...document.querySelectorAll("#cells [data-key]")];
  const marks = Object.fromEntries(all.map((each) => {
    const at = each.querySelector(".cell").getBoundingClientRect();
    const strength = Number(getComputedStyle(each).opacity);
    return [each.dataset.key.slice(2), [at.left + at.width / 2, at.top + at.height / 2, strength]];
  }));
  return { marks, head: [box("#title"), box(".purpose")], window: [innerWidth, innerHeight] };
}"""

# How strong the canvas painted the line between two marks, over the half of it nearer the
# second: what it painted at nine points along that half, of 255, of which a case takes the
# middle one, so a line crossing it somewhere counts for little.
PAINTED = """([from, to]) => {
  const canvas = document.querySelector("#lines");
  const ground = canvas.getBoundingClientRect();
  const scale = canvas.width / ground.width;
  const copy = new OffscreenCanvas(canvas.width, canvas.height);
  const pen = copy.getContext("2d", { willReadFrequently: true });
  pen.drawImage(canvas, 0, 0);
  return Array.from({ length: 9 }, (_, step) => {
    const share = 0.5 + (step + 1) / 20;
    const x = (from[0] + (to[0] - from[0]) * share - ground.left) * scale;
    const y = (from[1] + (to[1] - from[1]) * share - ground.top) * scale;
    return Math.max(...pen.getImageData(Math.round(x) - 1, Math.round(y) - 1, 3, 3).data
      .filter((_, at) => at % 4 === 3));
  });
}"""

# A point of the map's ground no mark is near, read off where the marks stand: the middle
# of the widest gap along a line a third of the way down the window, well under the head.
OPEN = """() => {
  const web = document.querySelector("#web").getBoundingClientRect();
  const y = Math.round(web.top + web.height * 0.62);
  const near = [...document.querySelectorAll("#cells [data-key]")]
    .map((each) => each.getBoundingClientRect())
    .filter((at) => at.bottom > y - 30 && at.top < y + 30)
    .map((at) => at.left + at.width / 2)
    .sort((one, other) => one - other);
  const stops = [web.left + 60, ...near, web.right - 60];
  const gaps = stops.slice(1).map((stop, at) => [stop - stops[at], (stop + stops[at]) / 2]);
  const [wide, x] = gaps.sort((one, other) => other[0] - one[0])[0];
  return [wide, x, y];
}"""


class Laid(TypedDict):
    """What LAID reads of the page as it is laid out."""

    marks: dict[str, list[float]]
    head: list[list[float]]
    window: list[float]


def named(network: str) -> str:
    """Give the address that opens the map on `network`, its name escaped whole."""
    return f"#network={quote(network, safe='')}"


def cells_of(network: str) -> set[str]:
    """Give the fleet's cells on `network`, by their addresses."""
    cells = NETWORKS[network]["cells"]
    assert isinstance(cells, list), f"{network} tells its cells as {cells!r}"
    return {str(cell) for cell in cells}


def opened_on(
    browser: Browser, served: Served, network: str, size: tuple[int, int] = OWN_SIZE
) -> AbstractContextManager[Opened]:
    """Open the map beside the fleet's node at the address naming `network`, at its moment."""
    return visiting(browser, home(served, named(network)), size, "dark", at_the_fleets_moment)


def held(page: Page, words: str) -> None:
    """Wait until the foot says `words` of the network held and the map has come to rest."""
    expect(foot(page), "the foot doesn't say which network the map is on").to_contain_text(
        words, timeout=SOON_MS
    )
    expect(page.locator("#web"), "the map never came to rest").to_have_attribute(
        "data-state", "settled", timeout=SOON_MS
    )
    page.evaluate("() => new Promise(requestAnimationFrame)")


def laid(page: Page) -> Laid:
    """Give where each mark falls and how strong it is drawn, the head's words and the window."""
    read: Laid = page.evaluate(LAID)
    return read


def out_of_sight(read: Laid, cells: set[str]) -> dict[str, list[float]]:
    """Give each of `cells` whose mark is not in the window, or is under the head or the foot."""
    wide, tall = read["window"]
    unseen = {}
    for cell in cells:
        x, y, _ = read["marks"][cell]
        under = any(
            left <= x <= right and top <= y <= bottom for left, top, right, bottom in read["head"]
        )
        if not (0 <= x <= wide and 0 <= y <= tall - THINNED) or under:
            unseen[cell] = [x, y]
    return unseen


def strengths(read: Laid, cells: set[str]) -> tuple[float, float]:
    """Give how strong the faintest of `cells` is drawn, and the strongest of every other."""
    own = min(strength for cell, (_, _, strength) in read["marks"].items() if cell in cells)
    rest = max(strength for cell, (_, _, strength) in read["marks"].items() if cell not in cells)
    return own, rest


def lets_go(page: Page, how: str) -> None:
    """Let go once, as `how` says: by Escape, or by a press on the map's open ground."""
    if how == "Escape":
        page.keyboard.press("Escape")
        return
    wide, x, y = page.evaluate(OPEN)
    assert wide > 2 * THINNED, f"the map has no open ground to press: its widest gap is {wide} px"
    page.mouse.click(x, y)


@pytest.fixture
def on_the_middle(browser: Browser, fleet_served: Served) -> Iterator[Page]:
    """Hand over the fleet's map opened on its middle's network, at his own window."""
    with opened_on(browser, fleet_served, MIDDLE) as tab:
        tab.first(lambda page: drawn_whole(page, FLEET_MARKS))
        held(tab.page, "20 on Rig The Harbour Before...")
        yield tab.page


@pytest.mark.parametrize(
    ("network", "size", "words"),
    [
        (MIDDLE, OWN_SIZE, "20 on Rig The Harbour Before..."),
        (MIDDLE, DESK_SIZE, "20 on Rig The Harbour Before..."),
        (TREE, OWN_SIZE, "2 on harbour"),
        (MIDDLE, PHONE_SIZE, "20 on Rig The Harbour Before..."),
        (TREE, PHONE_SIZE, "2 on harbour"),
    ],
    ids=["middle-own", "middle-desk", "tree-own", "middle-phone", "tree-phone"],
)
def test_it_is_fitted_to_the_networks_cells_with_every_other_mark_dimmed(
    browser: Browser, fleet_served: Served, network: str, size: tuple[int, int], words: str
) -> None:
    with opened_on(browser, fleet_served, network, size) as tab:
        tab.first(lambda page: drawn_whole(page, FLEET_MARKS))
        page = tab.page
        held(page, words)
        read = laid(page)
        cells = cells_of(network)
        unseen = out_of_sight(read, cells)
        assert unseen == {}, f"cells of the network out of sight at {size}: {unseen}"
        own, rest = strengths(read, cells)
        assert rest <= BACK * own, f"a mark off the network is drawn at {rest} beside its own {own}"
        assert len(page.locator("#cells [data-key]").all()) == FLEET_MARKS, "a mark went"
        assert page.url.endswith(named(network)), f"the address reads {page.url}"


def test_at_a_desk_the_view_goes_closer_to_a_network_in_the_webs_middle_and_names_its_cells(
    on_the_middle: Page,
) -> None:
    page = on_the_middle
    near = float(page.locator("#web").get_attribute("data-closer") or "1")
    assert near > 1, "the view stayed at the whole web for a network in its middle"
    names = page.locator("#names text[data-name]").evaluate_all(
        "(all) => all.map((each) => each.dataset.name)"
    )
    assert names, "no cell of the network says its name"
    strangers = [name for name in names if name not in cells_of(MIDDLE)]
    assert strangers == [], f"cells off the network are named: {strangers}"


def test_the_keys_stand_on_its_lead_and_the_foot_says_which_network_with_no_control_added(
    on_the_middle: Page,
) -> None:
    page = on_the_middle
    assert here(page) == NETWORKS[MIDDLE]["lead"], f"the keys stand on {here(page)}"
    said = foot(page).inner_text()
    assert "pairs talking" not in said, f"the network is said beside the pairs: {said}"
    # Every control the page shows with a network held it shows with none: no chrome came.
    controls = page.locator(":is(button, input, select, a):visible")
    shown = controls.count()
    page.keyboard.press("Escape")
    page.keyboard.press("Escape")
    expect(foot(page), "the network was not let go").to_contain_text(
        "Every network shown.", timeout=SOON_MS
    )
    assert controls.count() == shown, (
        f"{shown} controls with a network held, {controls.count()} with none"
    )


@pytest.mark.parametrize("how", ["Escape", "a press on open ground"])
def test_letting_go_lets_the_cell_go_first_and_then_the_network(
    on_the_middle: Page, how: str
) -> None:
    page = on_the_middle
    cells = cells_of(MIDDLE)
    near = page.locator("#web").get_attribute("data-closer")
    lets_go(page, how)
    expect(foot(page), "the keys kept their cell").to_contain_text("No cell held.", timeout=SOON_MS)
    expect(page.locator("#cells [data-here]"), "a cell is still held").to_have_count(0)
    own, rest = strengths(laid(page), cells)
    assert rest <= BACK * own, "the network went with the cell the keys held"
    lets_go(page, how)
    expect(foot(page), "the network was not let go").to_contain_text(
        "Every network shown.", timeout=SOON_MS
    )
    own, rest = strengths(laid(page), cells)
    assert (own, rest) == (1, 1), f"marks are still dimmed with no network held: {own}, {rest}"
    assert "#" not in page.url, f"the address still names the network: {page.url}"
    assert page.locator("#web").get_attribute("data-closer") == near, "the view moved as it went"
    expect(foot(page), "the pairs didn't come back").not_to_contain_text(" on Rig The Harbour")


def test_two_quick_presses_that_let_a_network_go_step_no_closer(on_the_middle: Page) -> None:
    page = on_the_middle
    web = page.locator("#web")
    near = web.get_attribute("data-closer")
    wide, x, y = page.evaluate(OPEN)
    assert wide > 2 * THINNED, f"the map has no open ground to press twice: {wide} px"
    # The first lets go of the keys' cell and the second of the network. That one clears,
    # and the view stays as it is: a step closer as well is more than its press asks.
    page.mouse.dblclick(x, y)
    expect(foot(page), "the second press let no network go").to_contain_text(
        "Every network shown.", timeout=SOON_MS
    )
    page.evaluate("() => new Promise(requestAnimationFrame)")
    expect(web, "the map never came to rest").to_have_attribute(
        "data-state", "settled", timeout=SOON_MS
    )
    assert web.get_attribute("data-closer") == near, "two presses that let a network go went closer"
    # With nothing left to let go, two presses there are a double press again.
    page.mouse.dblclick(x, y)
    expect(web, "a double press with nothing held moved no view").not_to_have_attribute(
        "data-closer", near or "", timeout=SOON_MS
    )
    after = float(web.get_attribute("data-closer") or "1")
    assert after > float(near or "1"), f"a double press with nothing held went to {after}"


def test_a_tie_off_the_network_is_painted_at_less_than_half_its_strength(
    on_the_middle: Page,
) -> None:
    page = on_the_middle
    cells = cells_of(MIDDLE)
    read = laid(page)["marks"]
    # The pairs with an end off the network, that end second: every tie of the fleet has
    # one in its middle. The longest is read, over the half of it by the cell off the
    # network, where a long line is mostly its own and crossed for little of its length. The
    # keys' own ties are lit in the page's colour, so none of the lead's is read.
    lead = str(NETWORKS[MIDDLE]["lead"])
    pairs = [str(tie["key"]).removeprefix("tie:").split("~") for tie in fleet()["tie"]]
    off = [pair for pair in pairs if set(pair) - cells and lead not in pair]
    apart = [sorted(pair, key=lambda end: end not in cells) for pair in off]
    assert apart, "every pair of the fleet has both its ends on its middle's network"

    def length(pair: list[str]) -> float:
        (ax, ay, _), (bx, by, _) = read[pair[0]], read[pair[1]]
        return float(((ax - bx) ** 2 + (ay - by) ** 2) ** 0.5)

    one, other = max(apart, key=length)
    ends = [read[one][:2], read[other][:2]]
    dimmed = statistics.median(page.evaluate(PAINTED, ends))
    page.keyboard.press("Escape")
    page.keyboard.press("Escape")
    expect(foot(page), "the network was not let go").to_contain_text(
        "Every network shown.", timeout=SOON_MS
    )
    page.evaluate("() => new Promise(requestAnimationFrame)")
    whole = statistics.median(page.evaluate(PAINTED, ends))
    assert whole > 0, f"the line between {one} and {other} is not painted at all"
    assert dimmed <= BACK * whole, f"the tie {one}~{other} is painted at {dimmed} of {whole}"


def test_minus_steps_out_of_the_view_and_then_lets_the_network_go(on_the_middle: Page) -> None:
    page = on_the_middle
    for _ in range(4):
        if page.locator("#web").get_attribute("data-closer") is None:
            break
        page.keyboard.press("-")
        expect(page.locator("#web"), "the view never came to rest").to_have_attribute(
            "data-state", "settled", timeout=SOON_MS
        )
    closer(page, None)
    expect(foot(page), "the network went with the view").to_contain_text(" on Rig The Harbour")
    page.keyboard.press("-")
    expect(foot(page), "minus didn't let the network go").to_contain_text(
        "Every network shown.", timeout=SOON_MS
    )
    assert page.url.endswith("/mycelium/"), f"minus left the page, or the address: {page.url}"


def test_the_outline_keeps_the_network_its_cells_leading_and_the_rest_standing_back(
    on_the_middle: Page,
) -> None:
    page = on_the_middle
    cells = cells_of(MIDDLE)
    page.keyboard.press(".")
    expect(page.locator("html"), ". didn't show the outline").to_have_attribute(
        "data-view", "outline", timeout=SOON_MS
    )
    expect(foot(page), "the outline lost the network").to_contain_text(" on Rig The Harbour")
    # Each group's marks: its cell, and how strong the browser draws it.
    groups: dict[str, list[tuple[str, float]]] = page.evaluate(
        """() => Object.fromEntries([...document.querySelectorAll("#outline .fold")]
          .filter((fold) => fold.querySelector(".cells a") !== null)
          .map((fold) => [fold.dataset.id, [...fold.querySelectorAll(".cells a")]
            .map((each) => [each.dataset.cell, Number(getComputedStyle(each).opacity)])]))"""
    )
    leading = 0
    for group, marks in groups.items():
        on = [cell in cells for cell, _ in marks]
        first_off = on.index(False) if False in on else len(on)
        assert not any(on[first_off:]), f"{group} lists a cell of the network after one off it"
        leading += first_off
        wrong = [(cell, at) for cell, at in marks if (at <= BACK) == (cell in cells)]
        assert wrong == [], f"{group}: marks drawn at the wrong strength: {wrong}"
    rows: list[tuple[str, str, float, bool]] = page.evaluate(
        """() => [...document.querySelectorAll("#outline > .node.cell")].map((row) => [
          row.dataset.id.slice(2),
          getComputedStyle(row.querySelector(".name")).color,
          Number(getComputedStyle(row.querySelector(".g")).opacity),
          row.classList.contains("here"),
        ])"""
    )
    needing = [cell in cells for cell, _, _, _ in rows]
    assert needing == sorted(needing, reverse=True), f"those that need him stand as {needing}"
    assert leading + sum(needing) == len(cells), f"{leading} of its cells lead a group"
    muted = page.evaluate(
        """() => { const probe = document.createElement("i"); probe.style.color = "var(--muted)";
          document.body.append(probe); const ink = getComputedStyle(probe).color; probe.remove();
          return ink; }"""
    )
    for cell, ink, strength, on_it in rows:
        if cell not in cells and not on_it:
            assert (ink, strength <= BACK) == (muted, True), f"{cell} stands at {ink}, {strength}"
    # Escape, with nothing open there, lets the network go as on the map.
    page.keyboard.press("Escape")
    expect(foot(page), "Escape kept the network in the outline").to_contain_text(
        "Every network shown.", timeout=SOON_MS
    )
    expect(page.locator("#outline .cells a").first, "a mark still stands back").to_have_css(
        "opacity", "1"
    )


def test_stepping_out_of_the_outline_with_no_network_held_says_nothing_of_one(
    browser: Browser, fleet_served: Served
) -> None:
    """With nothing open and no network held, Escape, the left arrow and h let nothing go."""
    with visiting_the_fleet(browser, fleet_served, OWN_SIZE) as tab:
        page = tab.page
        page.keyboard.press(".")
        expect(page.locator("html"), ". didn't show the outline").to_have_attribute(
            "data-view", "outline", timeout=SOON_MS
        )
        before = (foot(page).inner_text(), page.url)
        for key in ["Escape", "ArrowLeft", "h"]:
            page.keyboard.press(key)
            page.evaluate("() => new Promise(requestAnimationFrame)")
            after = (foot(page).inner_text(), page.url)
            assert after == before, f"{key} with no network held left {after}, from {before}"


def test_a_name_no_network_bears_is_said_so_over_the_whole_map(
    browser: Browser, served: Served
) -> None:
    with visiting(browser, home(served, "#network=repo.wren")) as tab:
        page = tab.page
        at_rest(page)
        expect(foot(page), "a network that isn't is not said").to_contain_text(
            "No network is named repo.wren.", timeout=SOON_MS
        )
        closer(page, None)
        strong = {cell: at[2] for cell, at in laid(page)["marks"].items() if at[2] != 1}
        assert strong == {}, f"marks are dimmed for a network that isn't: {strong}"
        expect(page.locator("#cells [data-here]"), "the keys were put on a cell").to_have_count(0)
        # The name is waited on, the address keeping it, until his first act.
        assert page.url.endswith("#network=repo.wren"), f"the address let it go: {page.url}"
        page.keyboard.press("ArrowRight")
        expect(page, "a key left the address naming it").not_to_have_url(re.compile("#network="))
        expect(foot(page), "a key left it said").not_to_contain_text(NAMES_NONE)


SKIFFS = "#network=orchestration.skiff1"
NAMES_NONE = "No network is named"


def waited_on(page: Page) -> None:
    """Hold that the map stands whole, says nothing of the name and keeps its address."""
    words = foot(page).inner_text()
    assert NAMES_NONE not in words, f"a network not told yet is said to be none: {words!r}"
    assert page.url.endswith(SKIFFS), f"the address let the network go: {page.url}"
    strong = {cell: at[2] for cell, at in laid(page)["marks"].items() if at[2] != 1}
    assert strong == {}, f"marks are dimmed for a network not told yet: {strong}"


def a_cell_comes(node: StandIn) -> None:
    """Have `node` tell of one cell more, so every page beside it takes a reading."""
    came = {"key": "cell:WREN01", "name": "WREN01", "type": "session", "machine": "kestrel"}
    node.tell("cell", changed=[{**came, "title": "Trim the Lamps", "standing": "quiet"}])


def test_a_network_watch_that_breaks_before_it_answers_is_waited_on_and_taken_once_it_does(
    browser: Browser, served: Served, node: StandIn
) -> None:
    node.withhold("network")
    with visiting(browser, home(served, SKIFFS), before=readied(FED)) as tab:
        page = tab.page
        at_rest(page)
        # The node drops the watch it hadn't answered: the server says it broke.
        node.cut("network")
        is_told(page, '"broken"')
        waited_on(page)
        # A reading comes meanwhile, and the page still waits.
        a_cell_comes(node)
        at_rest(page, MARKS + 1)
        waited_on(page)
        node.answer("network")
        held(page, "4 on Rig the Skiff for the Season")
        assert here(page) == "SKIFF1", f"the keys stand on {here(page)}, not the network's lead"
        assert page.url.endswith(SKIFFS), f"the address let the network go: {page.url}"


def test_a_node_that_refuses_its_networks_is_not_said_to_name_none(
    browser: Browser, networkless_served: Served, networkless: StandIn
) -> None:
    address = home(networkless_served, SKIFFS)
    with visiting(browser, address, before=readied(FED)) as tab:
        page = tab.page
        at_rest(page)
        is_told(page, "no network here")
        # A page that joins the watch once it stands broken is sent no record, and waits too.
        with visiting(browser, address, before=readied(FED)) as late:
            at_rest(late.page)
            is_told(late.page, "no network here")
            # Each is held after a reading that came once it read the refusal.
            a_cell_comes(networkless)
            for each in (page, late.page):
                at_rest(each, MARKS + 1)
                waited_on(each)


def untold(page: Page, node: StandIn) -> None:
    """Have `node` stop telling the skiffs' network `page` holds, and hold what it then says."""
    held(page, "4 on Rig the Skiff for the Season")
    node.tell("network", gone=["network:orchestration.skiff1"])
    expect(foot(page), "a network that ended is not said to be none").to_contain_text(
        f"{NAMES_NONE} orchestration.skiff1.", timeout=SOON_MS
    )
    strong = {cell: at[2] for cell, at in laid(page)["marks"].items() if at[2] != 1}
    assert strong == {}, f"marks are dimmed for a network that ended: {strong}"
    assert page.url.endswith(SKIFFS), f"the address let go a network it waits on: {page.url}"


def told_again(node: StandIn) -> None:
    """Have `node` tell the skiffs' network again, as node.json holds it."""
    kinds: Kinds = json.loads((HERE / "node.json").read_text())["kinds"]
    node.tell("network", changed=[kinds["network"][0]])


def test_a_network_the_node_stops_telling_is_said_to_be_none_and_held_again_once_told(
    browser: Browser, served: Served, node: StandIn
) -> None:
    with visiting(browser, home(served, SKIFFS)) as tab:
        page = tab.page
        untold(page, node)
        told_again(node)
        held(page, "4 on Rig the Skiff for the Season")
        expect(foot(page), "a network told again is still said to be none").not_to_contain_text(
            NAMES_NONE
        )
        assert here(page) == "SKIFF1", f"the keys stand on {here(page)}"
        assert strengths(laid(page), {"SKIFF1", "TERN01", "TERN02", "GULL01"})[1] <= BACK, (
            "the rest are not dimmed again"
        )


def test_his_first_act_lets_go_of_a_network_the_node_stops_telling(
    browser: Browser, served: Served, node: StandIn
) -> None:
    with visiting(browser, home(served, SKIFFS)) as tab:
        page = tab.page
        untold(page, node)
        # The keys keep the cell they stood on, so the first Escape is the cell's.
        assert here(page) == "SKIFF1", f"the keys stand on {here(page)}"
        lets_go(page, "Escape")
        expect(page.locator("#cells [data-here]"), "Escape let no cell go").to_have_count(0)
        expect(page, "an act left the address naming it").not_to_have_url(re.compile("#network="))
        # The second is spent on no network: none is held, and none is said let go.
        lets_go(page, "Escape")
        expect(foot(page), "Escape was spent on a network not held").not_to_contain_text(
            "Every network shown."
        )
        # Told again once he has acted, it is not taken under his hands.
        told_again(node)
        a_cell_comes(node)
        at_rest(page, MARKS + 1)
        strong = {cell: at[2] for cell, at in laid(page)["marks"].items() if at[2] != 1}
        assert strong == {}, f"a network let go was taken again: {strong}"


@pytest.mark.parametrize("act", ["a key", "the wheel"])
def test_his_first_act_ends_the_wait_on_a_network_not_told_yet(
    browser: Browser, served: Served, node: StandIn, act: str
) -> None:
    node.withhold("network")
    with visiting(browser, home(served, SKIFFS), before=readied(FED)) as tab:
        page = tab.page
        at_rest(page)
        waited_on(page)
        # A key held with one the browser takes is the browser's, as loading the page again is.
        page.keyboard.press("Control+m")
        expect(page, "a key the browser takes ended the wait").to_have_url(re.compile("#network="))
        if act == "a key":
            # The key that turns the names: an act that takes no cell and moves no view.
            page.keyboard.press("m")
        else:
            wide, x, y = page.evaluate(OPEN)
            assert wide > 2 * THINNED, f"the map has no open ground to turn the wheel over: {wide}"
            page.mouse.move(x, y)
            page.mouse.wheel(0, -240)
        expect(page, f"{act} left the address naming it").not_to_have_url(re.compile("#network="))
        # Told once he has acted, it aims no view again and takes no keys.
        node.answer("network")
        a_cell_comes(node)
        at_rest(page, MARKS + 1)
        strong = {cell: at[2] for cell, at in laid(page)["marks"].items() if at[2] != 1}
        assert strong == {}, f"a network told after {act} was taken: {strong}"
        expect(page.locator("#cells [data-here]"), "the keys were put on a cell").to_have_count(0)
        expect(foot(page), "it is said held").not_to_contain_text("4 on Rig the Skiff")
        if act == "a key":
            closer(page, None)


def test_the_key_that_loads_the_page_again_keeps_the_wait_on_a_network(
    browser: Browser, served: Served, node: StandIn
) -> None:
    node.withhold("network")
    with visiting(browser, home(served, SKIFFS), before=readied(FED)) as tab:
        page = tab.page
        at_rest(page)
        waited_on(page)
        # The key is the browser's though nothing is held with it: the address it loads
        # again must still name the network.
        page.keyboard.press("F5")
        page.evaluate("() => new Promise(requestAnimationFrame)")
        expect(page, "the key that loads the page again ended the wait").to_have_url(
            re.compile("#network=")
        )
        at_rest(page)
        waited_on(page)


def test_the_address_changing_is_followed_and_a_reading_keeps_the_network(
    page: Page, node: StandIn
) -> None:
    page.evaluate("() => { location.hash = '#network=orchestration.skiff1'; }")
    held(page, "4 on Rig the Skiff for the Season")
    assert here(page) == "SKIFF1", f"the keys stand on {here(page)}, not the lead its team names"
    own = {"SKIFF1", "TERN01", "TERN02", "GULL01"}
    assert strengths(laid(page), own)[1] <= BACK, "the rest are not dimmed"
    # A reading that writes the map again: a cell comes, and joins no network.
    came = {"key": "cell:WREN01", "name": "WREN01", "type": "session", "machine": "kestrel"}
    node.tell("cell", changed=[{**came, "title": "Trim the Lamps", "standing": "quiet"}])
    at_rest(page, MARKS + 1)
    expect(mark(page, "WREN01"), "the cell that came is not dimmed").to_have_css("opacity", "0.3")
    expect(foot(page), "a reading lost the network").to_contain_text("4 on Rig the Skiff")
    # The node says the cell joined it: it is one of the network's own at the next reading.
    grown: Record = {"key": "network:orchestration.skiff1", "cells": [*sorted(own), "WREN01"]}
    node.tell("network", changed=[grown])
    expect(mark(page, "WREN01"), "a cell that joined is still dimmed").to_have_css(
        "opacity", "1", timeout=SOON_MS
    )
    expect(foot(page), "the foot miscounts the network").to_contain_text("5 on Rig the Skiff")
    page.evaluate("() => { location.hash = '#network=repo.harbour'; }")
    held(page, "3 on harbour")
    assert here(page) == "HERON1", f"the keys stand on {here(page)}, not the next network's lead"
    assert strengths(laid(page), {"SKIFF1", "TERN02", "HERON1"})[1] <= BACK, (
        "the rest are not dimmed"
    )


@pytest.mark.parametrize(
    ("network", "words", "own"),
    [
        ("outside.calls", "1 on calls", {"calls@kestrel"}),
        ("machines", "0 on the realm's machines", set()),
    ],
)
def test_the_keys_stand_on_no_cell_where_the_map_draws_no_lead(
    browser: Browser, served: Served, network: str, words: str, own: set[str]
) -> None:
    with visiting(browser, home(served, named(network))) as tab:
        page = tab.page
        at_rest(page)
        held(page, words)
        expect(page.locator("#cells [data-here]"), "the keys were put on a cell").to_have_count(0)
        read = laid(page)["marks"]
        dimmed = {cell for cell, at in read.items() if at[2] <= BACK}
        # A network none of whose cells the map draws dims nothing: all stepped back shows none.
        assert dimmed == (set(read) - own if own else set()), f"dimmed: {sorted(dimmed)}"
        assert re.search(r"pairs talking", foot(page).inner_text()) is None, "the pairs are said"
