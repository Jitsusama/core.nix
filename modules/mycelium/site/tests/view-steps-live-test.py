"""The map's view, step by step: what he keeps as he goes closer, and how he sees to go.

The page built by Nix, live in headless Chromium beside a stand-in node, as
map-reads-live-test.py reads it, on the made-up fleet at its moment and on node.json's
small realm.

Held here: that no name he was shown goes as he comes closer while its mark is in view, and
each step by key ends with the keys' mark in sight; that stepping out of a cell shows the
names he left; that every cell that needs him is said in words at a desk; that no two
names in a view read alike; the scale of the view's
steps at the map's edge, one slider to a screen reader, which goes where it is pressed and
by a slider's keys, stands over no mark and no name, and goes while a cell is open; the
foot's words for the view, "Closer" at the whole web and "Wider" beside it once closer; the
foot's line quiet whole, what wants tending a count in its own ink, and what it said of an
opened cell gone as the cell is stepped out of; a window resized in a glide leaving the
keys' mark in sight, and a reading that lands in a step he made by hand, the keys' mark out
of sight, leaving the view where his step put it; a press on the scale leaving the keys
with the map; the foot's words for the view staying hidden under the outline while a glide
still draws; the foot's line one line at a desk with a realm out of balance and the names'
hiding or the keys' letting go said; an opened cell's name on two lines of a phone at
the most; and the list of keys standing clear of the foot, and in two columns in half a
window.
"""

import re
from contextlib import contextmanager
from typing import TYPE_CHECKING

import pytest
from keys_sheet import MEASURED, is_open, near
from map_live import (
    FLEET_MARKS,
    PACED,
    PHONE_SIZE,
    SLOWED,
    SOON_MS,
    at_rest,
    at_the_fleets_moment,
    balance,
    closer,
    drawn_whole,
    fleet,
    fleet_moment,
    fleet_needs,
    fleet_picture,
    foot,
    here,
    home,
    mark,
    rested_on,
    said_now,
    serve_realm,
    visiting,
)
from playwright.sync_api import Browser, Page, expect

if TYPE_CHECKING:
    from collections.abc import Iterator
    from pathlib import Path

    from fleet_live import Reading
    from live_page import Served
    from map_live import Record
    from stand_in_daemon import StandIn

# The desks a view is judged at: a laptop's window and the narrowest the page calls a desk.
DESKS = [(1280, 800), (1024, 700)]
# How many times in each step by key is, as the map says it, to the closest.
STEPS = ["1.5", "2.25", "3.38", "5.06", "6"]
# How many stops the scale of the view's steps holds: the whole web, and one a step.
STOPS = len(STEPS) + 1
# How far up from the window's foot the ground has thinned out to nothing (site.css), and
# the ground a desk's names stand in: the window less its edges, its top and its foot
# (layout.ts's groundOf), in px.
THINNED = 34
EDGE, TOP, FOOT = 30, 58, 56
# The cells of the fleet a walk goes closer about, the keys on each in turn: one of the
# dense middle, one at its rim and two of the open ground.
ABOUT = ["F0001", "F0027", "F0054", "F0090"]
# How far a measure read off the page may be out, in px.
NEAR = 1
# Which of the fleet's machines is unreachable, with one cell on it.
TROUBLED = next(str(each["name"]) for each in fleet()["machine"] if each["state"] != "ready")

# What a view holds, read off the page: each name and where it stands, each mark, whether a
# person can see it as the page itself holds (in the window, over where the ground thins
# out, and under none of the ground the page clears, which its mask says), and the scale.
VIEW_READ = """() => {
  const boxOf = (each) => {
    const box = each.getBoundingClientRect();
    return [box.left, box.top, box.right, box.bottom];
  };
  const cleared = [...document.querySelectorAll('#clear rect[fill="black"]')].map((box) => {
    const [x, y] = [box.x.baseVal.value, box.y.baseVal.value];
    return [x, y, x + box.width.baseVal.value, y + box.height.baseVal.value];
  });
  const under = (x, y) =>
    cleared.some((box) => x > box[0] && x < box[2] && y > box[1] && y < box[3]);
  const scale = document.querySelector("#scale");
  return {
    names: [...document.querySelectorAll("#names text[data-name]")].map((text) => ({
      cell: text.dataset.name, words: text.textContent, here: text.classList.contains("here"),
      x: Number(text.getAttribute("x")), y: Number(text.getAttribute("y")), box: boxOf(text),
    })),
    marks: [...document.querySelectorAll("#cells [data-key]")].map((each) => {
      const [left, top, right, bottom] = boxOf(each.querySelector(".cell"));
      const [x, y] = [(left + right) / 2, (top + bottom) / 2];
      return {
        cell: each.dataset.key.slice(2), x, y, box: [left, top, right, bottom],
        needs: each.querySelector(".asks-ring, .stuck-ring") !== null,
        seen: x >= 0 && x <= innerWidth && y >= 0 && y <= innerHeight - THINNED && !under(x, y),
      };
    }),
    cleared,
    scale: scale === null || scale.hidden ? null : boxOf(scale),
    ticks: scale === null ? [] : [...scale.querySelectorAll("[data-step]")].map(boxOf),
    ground: [innerWidth, innerHeight],
  };
}""".replace("THINNED", str(THINNED))


@contextmanager
def walking(browser: Browser, served: Served, size: tuple[int, int] = DESKS[0]) -> Iterator[Page]:
    """Open the map of the fleet at its moment, drawn whole, the keys on it, its clock paced."""

    def before(page: Page) -> None:
        at_the_fleets_moment(page)
        page.add_init_script(PACED)

    with visiting(browser, home(served), size, "dark", before) as tab:
        tab.first(lambda page: drawn_whole(page, FLEET_MARKS))
        tab.page.locator("#web").focus()
        yield tab.page


def keys_on(page: Page, cell: str) -> None:
    """Have the keys take `cell`: the pointer moved onto its mark, then Return in and out.

    The pointer holds no cell: a mark it is on is drawn as the keys' own only while it is
    there, so the keys take the one pointed at as `rested_on` takes the resting one.
    """
    box = mark(page, cell).locator(".cell").bounding_box()
    assert box is not None, f"{cell} has no mark"
    page.mouse.move(box["x"] + box["width"] / 2 + 3, box["y"] + box["height"] / 2 + 3)
    page.mouse.move(box["x"] + box["width"] / 2, box["y"] + box["height"] / 2)
    expect(mark(page, cell), f"the pointer never pointed at {cell}").to_have_attribute(
        "data-here", "", timeout=SOON_MS
    )
    took = rested_on(page)
    assert took == cell, f"Return with the pointer on {cell} had the keys take {took}"


def in_view(read: Reading) -> set[str]:
    """Give the cells of `read` whose marks a person can see, on the ground names stand in.

    A mark at the window's very edge, past the ground the web is laid out in, is in sight
    with no room for a word beside it: its name goes as it leaves that ground.
    """
    width, height = read["ground"]
    marks: list[Reading] = read["marks"]
    return {
        str(each["cell"])
        for each in marks
        if each["seen"]
        and EDGE <= float(str(each["x"])) <= width - EDGE
        and TOP <= float(str(each["y"])) <= height - FOOT
    }


def steps_in(page: Page, steps: list[str]) -> list[Reading]:
    """Go closer by key a step at a time through `steps`, giving what each view holds."""
    views: list[Reading] = [page.evaluate(VIEW_READ)]
    for times in steps:
        page.keyboard.press("+")
        closer(page, times)
        views.append(page.evaluate(VIEW_READ))
    return views


# On his fleet twenty names went in six walks of five steps, then nine: a name asked for
# again as he came closer still stood only where a place was clear, and a cell that needs
# him only where its name was. And no case held that a step by key ends with the keys'
# mark in sight, where a view held in its bounds had moved it out.
@pytest.mark.parametrize("size", DESKS)
def test_no_name_goes_as_he_comes_closer_and_each_step_ends_with_the_keys_mark_in_sight(
    browser: Browser, fleet_served: Served, size: tuple[int, int]
) -> None:
    with walking(browser, fleet_served, size) as page:
        went: list[str] = []
        stood = 0
        for cell in ABOUT:
            page.keyboard.press("0")
            closer(page, None)
            keys_on(page, cell)
            views = steps_in(page, STEPS)
            for times, before, now in zip(STEPS, views, views[1:], strict=False):
                seen = in_view(now)
                names = {str(each["cell"]) for each in now["names"]}
                stood += len(names)
                marks: list[Reading] = now["marks"]
                at = {str(each["cell"]): (round(each["x"]), round(each["y"])) for each in marks}
                went += [
                    f'"{each["words"]}" about {cell} at {times}, its mark at {at[each["cell"]]}'
                    for each in before["names"]
                    if each["cell"] in seen and each["cell"] not in names
                ]
                assert here(page) == cell, f"a step closer moved the keys off {cell}"
                assert cell in {str(each["cell"]) for each in now["marks"] if each["seen"]}, (
                    f"{times} times in about {cell}, the keys' mark is out of sight"
                )
        assert stood > len(ABOUT) * len(STEPS) * 3, f"only {stood} names stood, proving little"
        assert went == [], f"{len(went)} names went: {went} ({fleet_picture(page)})"


# The names a view holds, each with where it stands, for telling one view from another.
def standing(read: Reading) -> list[tuple[str, int, int]]:
    """Give each name of `read` at rest: whose it is and where its words start, to the px."""
    names: list[Reading] = read["names"]
    return sorted(
        (str(each["cell"]), round(float(str(each["x"]))), round(float(str(each["y"]))))
        for each in names
        if not each["here"]
    )


# Opening a cell, or a find, threw away the names that came closer and the place each had:
# stepping out to the same view showed other names than he left.
@pytest.mark.parametrize("about", ABOUT[1:3])
def test_stepping_out_of_a_cell_shows_the_names_he_left_each_where_it_stood(
    browser: Browser, fleet_served: Served, about: str
) -> None:
    with walking(browser, fleet_served, DESKS[1]) as page:
        keys_on(page, about)
        left = steps_in(page, STEPS[:3])[-1]
        assert len(standing(left)) > 1, f"only {standing(left)} stand, proving little"
        page.keyboard.press("Enter")
        web = page.locator("#web")
        expect(web, "Return went in to no cell").to_have_attribute(
            "data-within", f"c:{about}", timeout=SOON_MS
        )
        expect(page.locator("#opened"), "no outline hung").to_be_visible(timeout=SOON_MS)
        page.keyboard.press("-")
        expect(web, "minus left the cell open").not_to_have_attribute(
            "data-within", re.compile("."), timeout=SOON_MS
        )
        closer(page, STEPS[2])
        back: Reading = page.evaluate(VIEW_READ)
        assert standing(back) == standing(left), (
            f"he left {standing(left)} and came back to {standing(back)} ({fleet_picture(page)})"
        )


# Seven of the fleet's nine were said in words at a desk, then six: one in the web's dense
# middle, or beside the keys' own name, was left to its ring. And four names of his fleet
# read "Mycelium Module Cell..." once cut.
@pytest.mark.parametrize("size", DESKS)
def test_every_cell_that_needs_him_is_said_in_words_and_no_two_names_read_alike(
    browser: Browser, fleet_served: Served, size: tuple[int, int]
) -> None:
    with walking(browser, fleet_served, size) as page:
        faults: list[str] = []
        for cell in [None, *sorted(fleet_needs())[:3]]:
            if cell is not None:
                keys_on(page, cell)
            read: Reading = page.evaluate(VIEW_READ)
            names: list[Reading] = read["names"]
            worded = {str(each["cell"]) for each in names}
            unsaid = sorted(fleet_needs() - worded)
            words = [str(each["words"]) for each in names if not each["here"]]
            said = f"the keys on {cell or 'the cell they rest on'}"
            # At the narrowest desk two of the nine may find no place that is over no mark
            # and by no mark but their own, in ground that close: their rings say them.
            spared = 2 if size == DESKS[-1] else 0
            faults += [
                f"{said}: {each} needs him and is said by its ring alone"
                for each in unsaid[spared:]
            ]
            faults += [
                f'{said}: two names read "{each}"' for each in set(words) if words.count(each) > 1
            ]
        assert faults == [], f"{faults} ({fleet_picture(page)})"


def scale_of(page: Page) -> tuple[str, str, str]:
    """Give the scale as a screen reader has it: its role, its name and the step it says."""
    scale = page.locator("#scale")
    return (
        scale.get_attribute("role") or "",
        scale.get_attribute("aria-label") or "",
        scale.get_attribute("aria-valuetext") or "",
    )


# "i have no intuitive way to know how to zoom in or out": the foot said "Closer +" and the
# list of keys the rest. A scale of the view's steps stands at the map's edge.
def test_the_scale_says_the_views_step_and_goes_where_it_is_pressed_and_by_a_sliders_keys(
    browser: Browser, fleet_served: Served
) -> None:
    with walking(browser, fleet_served) as page:
        scale = page.get_by_role("slider", name="The view")
        expect(scale, "the map shows no scale of its view's steps").to_be_visible()
        assert scale_of(page) == ("slider", "The view", f"step 1 of {STOPS}"), scale_of(page)
        ends = [each.strip() for each in scale.locator("[data-by]").all_text_contents()]
        assert ends == ["+", "-"], f"its ends say {ends}, not what the keys do"
        assert scale.locator("[data-step]").count() == STOPS, "it holds no tick for each step"
        began = rested_on(page)
        # A press on a tick goes to its view, and on an end a step that way.
        scale.locator('[data-step="3"]').click()
        closer(page, STEPS[1])
        assert scale_of(page)[2] == f"step 3 of {STOPS}", scale_of(page)
        expect(scale.locator(".at"), "the step he is at is not marked").to_have_attribute(
            "data-step", "3"
        )
        scale.locator('[data-by]:text-is("+")').click()
        closer(page, STEPS[2])
        scale.locator('[data-by]:text-is("-")').click()
        closer(page, STEPS[1])
        # By keys: Tab from the map, then the arrows, End and Home, the keys left on it.
        page.locator("#web").focus()
        page.keyboard.press("Tab")
        expect(scale, "Tab from the map didn't come to the scale").to_be_focused()
        for key, times in (("ArrowUp", STEPS[2]), ("ArrowDown", STEPS[1]), ("End", STEPS[-1])):
            page.keyboard.press(key)
            closer(page, times)
            expect(scale, f"{key} took the keys off the scale").to_be_focused()
        assert scale_of(page)[2] == f"step {STOPS} of {STOPS}", scale_of(page)
        assert here(page) == began, f"an arrow on the scale walked the map's keys to {here(page)}"
        page.keyboard.press("ArrowUp")
        expect(foot(page), "a step past the closest said nothing").to_contain_text(
            "The map goes no closer."
        )
        page.keyboard.press("Home")
        closer(page, None)
        assert scale_of(page)[2] == f"step 1 of {STOPS}", scale_of(page)
        # With a cell open the view is in on that cell, and in the outline there is no view.
        page.locator("#web").focus()
        page.keyboard.press("Enter")
        expect(page.locator("#opened"), "no outline hung").to_be_visible(timeout=SOON_MS)
        expect(scale, "the scale stands while a cell is open").to_be_hidden()
        page.keyboard.press("-")
        expect(scale, "the scale didn't come back with the web").to_be_visible(timeout=SOON_MS)
        page.keyboard.press(".")
        expect(scale, "the outline shows a scale of the map's view").to_be_hidden()


# A press on the scale left the keys on it, so the arrows then changed the view where he
# meant them to walk the marks.
def test_a_press_on_the_scale_leaves_the_keys_with_the_map_where_the_arrows_walk_its_marks(
    browser: Browser, fleet_served: Served
) -> None:
    with walking(browser, fleet_served) as page:
        scale, web = page.locator("#scale"), page.locator("#web")
        began = rested_on(page)
        presses = ('[data-step="3"]', '[data-step="3"]', '[data-by]:text-is("+")')
        for press, times in zip(presses, (STEPS[1], STEPS[1], STEPS[2]), strict=True):
            scale.locator(press).click()
            closer(page, times)
            expect(web, f"a press on {press} of the scale left the keys on it").to_be_focused()
        page.keyboard.press("ArrowRight")
        closer(page, STEPS[2])
        assert here(page) != began, "an arrow after a press on the scale walked no mark"


def meets(one: list[float], other: list[float]) -> bool:
    """Say whether two boxes, each from its left and top to its right and foot, overlap."""
    return one[0] < other[2] and other[0] < one[2] and one[1] < other[3] and other[1] < one[3]


# The scale stands in the edge the ground keeps at the whole web, and closer the web is
# moved under it: there the ground clears, so no tick ever lies over a mark or a name.
@pytest.mark.parametrize("size", DESKS)
def test_the_scale_stands_over_no_mark_and_no_name_whole_and_closer(
    browser: Browser, fleet_served: Served, size: tuple[int, int]
) -> None:
    with walking(browser, fleet_served, size) as page:
        faults: list[str] = []
        for cell in ABOUT[:2]:
            page.keyboard.press("0")
            closer(page, None)
            keys_on(page, cell)
            for times, read in zip([None, *STEPS], steps_in(page, STEPS), strict=True):
                box = read["scale"]
                said = f"{times or 'the whole web'} about {cell}"
                assert box is not None, f"{said}: the map shows no scale of its view's steps"
                assert all(tick[3] - tick[1] >= 24 - NEAR for tick in read["ticks"]), (
                    f"{said}: a tick's press is under a pointer's target tall: {read['ticks']}"
                )
                names: list[Reading] = read["names"]
                marks: list[Reading] = read["marks"]
                faults += [
                    f'{said}: the scale lies over the name "{each["words"]}"'
                    for each in names
                    if meets(box, each["box"])
                ]
                faults += [
                    f"{said}: the scale lies over the mark of {each['cell']}, which is in sight"
                    for each in marks
                    if each["seen"] and meets(box, each["box"])
                ]
        assert faults == [], f"{faults} ({fleet_picture(page)})"
    with walking(browser, fleet_served, PHONE_SIZE) as page:
        expect(page.locator("#scale"), "a phone's edge has no room for a press").to_be_hidden()


# The foot's one word said "Closer +", and once closer "Whole 0" in its place: nothing said
# how to step back out.
def test_the_foot_says_closer_at_the_whole_web_and_wider_beside_it_once_he_is_closer(
    browser: Browser, fleet_served: Served
) -> None:
    with walking(browser, fleet_served) as page:
        near, far = page.locator("#near-way"), page.locator("#far-way")
        expect(near, "the foot didn't say the map goes closer").to_have_text("Closer +")
        expect(far, "the whole web has no wider view to say").to_be_hidden()
        near.click()
        closer(page, STEPS[0])
        expect(far, "closer, the foot didn't say the way back out").to_have_text("Wider -")
        expect(near, "closer, the foot no longer said the map goes closer").to_have_text("Closer +")
        lines = {round((each.bounding_box() or {"y": -1})["y"]) for each in (near, far)}
        assert len(lines) == 1, f"the two words stand on two lines, at {lines}"
        for times in STEPS[1:]:
            near.click()
            closer(page, times)
        expect(near, "at the closest the foot still said closer").to_be_hidden()
        far.click()
        closer(page, STEPS[-2])
        expect(page.locator("#web"), "a press on the word kept the keys").to_be_focused()
        expect(near, "a step back out, the foot didn't say closer again").to_be_visible()
        page.keyboard.press("Enter")
        expect(page.locator("#opened"), "no outline hung").to_be_visible(timeout=SOON_MS)
        expect(near, "in on a cell, the foot didn't say the way out").to_have_text("Whole 0")
        expect(far, "in on a cell, the foot offers a wider view of it").to_be_hidden()


# The colour each part of the foot's line is drawn in, and what it says of trouble.
FOOT_READ = """() => {
  const ink = (each) => each === null ? null : getComputedStyle(each).color;
  const line = document.querySelector("#asof");
  const trouble = line.querySelector(".trouble");
  return {
    said: line.textContent.replace(/\\s+/g, " ").trim(),
    plain: ink(line.querySelector(".part")), needs: ink(line.querySelector(".needs")),
    trouble: ink(trouble), words: trouble?.textContent ?? "", each: trouble?.title ?? "",
    lines: Math.round(line.getBoundingClientRect().height
      / Number.parseFloat(getComputedStyle(line).lineHeight)),
  };
}"""


# "there is a ton of red text on the bottom": a lent machine's name of 37 characters and
# why, in the ink of trouble, and how many need him in the ink of asking.
def test_the_foots_line_is_quiet_whole_what_wants_tending_a_count_in_its_own_ink(
    browser: Browser, fleet_served: Served
) -> None:
    with walking(browser, fleet_served) as page:
        read: Reading = page.evaluate(FOOT_READ)
        assert read["words"] == "1 wants tending", f"the foot says {read['said']}"
        assert str(read["each"]).endswith(": unreachable"), f"resting on it says {read['each']!r}"
        assert "unreachable" not in str(read["said"]), f"the foot says why: {read['said']}"
        inks = {read["plain"], read["needs"], read["trouble"]}
        assert len(inks) == 1, f"the foot's words are drawn in {inks}, not one quiet ink"
        assert read["lines"] == 1, f"the foot takes {read['lines']} lines at a desk"
        page.locator("#asof .trouble").click()
        expect(page.locator("#outline"), "the count didn't lead to the list").to_be_visible()
        opened = page.locator('#outline [role=treeitem][aria-expanded="true"]')
        expect(opened.first, "nor open the row of what wants tending").to_have_attribute(
            "data-id", re.compile("^m:")
        )


@pytest.fixture
def fleet_unbalanced(tmp_path: Path) -> Iterator[Served]:
    """Serve the map beside the fleet's node and a balance that holds a flag, read at its moment."""
    flag: Record = {"flag": "hot_while_cool", "hot": "kestrel", "cool": "osprey"}
    told = {**balance(flag), "at": said_now(fleet_moment() / 1000)}
    yield from serve_realm(tmp_path, {**fleet(), "balance": [told]})


# How many lines the foot's line takes, and what it says.
FOOT_LINES = """() => {
  const line = document.querySelector("#asof");
  const tall = Number.parseFloat(getComputedStyle(line).lineHeight);
  const lines = Math.round(line.getBoundingClientRect().height / tall);
  return [lines, line.textContent.replace(/\\s+/g, " ").trim()];
}"""


# With what wants tending counted and the realm out of balance said, "Names hidden." after
# them ran the foot to a second line at his desk, and so did the keys letting go.
@pytest.mark.parametrize("size", [DESKS[0], (1260, 790)])
def test_the_foot_is_one_line_at_a_desk_with_the_names_hidden_and_the_keys_let_go(
    browser: Browser, fleet_unbalanced: Served, size: tuple[int, int]
) -> None:
    with walking(browser, fleet_unbalanced, size) as page:
        expect(foot(page), "the realm never read as out of balance").to_contain_text(
            "unbalanced", timeout=SOON_MS
        )
        rested_on(page)
        said = {"m": "Names hidden.", "Escape": "No cell held."}
        for times in (None, STEPS[0]):
            if times is not None:
                page.keyboard.press("m")
                page.keyboard.press("+")
                closer(page, times)
            for key, words in said.items():
                page.keyboard.press(key)
                expect(foot(page), f"{key} said nothing at the foot").to_contain_text(words)
                lines, line = page.evaluate(FOOT_LINES)
                assert lines == 1, f"{times or 'whole'}: the foot takes {lines} lines: {line}"


# How far the list of keys' lower edge stands above the foot's upper one: under nought
# where the card lies over the foot's words.
CLEAR_OF_FOOT = """() => {
  const [card, foot] = ["#keys", ".foot"].map((found) =>
    document.querySelector(found).getBoundingClientRect());
  return Math.round((foot.top - card.bottom) * 10) / 10;
}"""


# The card's lower edge struck through the foot's words, which this page alone pins to the
# window's bottom: half of each showed under it, at a desk, in half a window and on a phone.
@pytest.mark.parametrize("size", [(1260, 790), (700, 820), PHONE_SIZE])
def test_the_list_of_keys_stands_clear_of_the_foot(
    browser: Browser, served: Served, size: tuple[int, int]
) -> None:
    with visiting(browser, home(served), size) as tab:
        at_rest(tab.page)
        tab.page.keyboard.press("?")
        is_open(tab.page, "? didn't show the list of keys")
        clear: float = tab.page.evaluate(CLEAR_OF_FOOT)
        assert clear >= 0, f"the list of keys lies {-clear} px over the foot"


# The most of half a window's height the map's card may take, its groups in two columns:
# under one another they take three fifths of it, and in two columns, with the acts on an
# open cell and its answers among them, a little over two.
SHARE_IN_COLUMNS = 0.45


# In half a window the map's three groups stood under one another, the card 57 per cent of
# the window's height, though the longest fits beside the other two. The longest is the
# last, what he does on what is open, since a cell that asks is answered there too.
def test_half_a_windows_list_of_keys_stands_in_two_columns(
    browser: Browser, served: Served
) -> None:
    with visiting(browser, home(served), (700, 820)) as tab:
        at_rest(tab.page)
        tab.page.keyboard.press("?")
        is_open(tab.page, "? didn't show the list of keys")
        said = tab.page.evaluate(MEASURED)
        share = said["card"]["height"] / said["window"][1]
        assert share <= SHARE_IN_COLUMNS, f"the card takes {share:.0%} of the window's height"
        around, view, opened = said["groups"]
        assert near(view["left"], around["left"]), "the second group isn't under the first"
        assert view["top"] > around["bottom"], "the second group isn't under the first"
        assert near(opened["top"], around["top"]), "the third group doesn't start a column"
        assert near(opened["left"] - around["right"], said["frames"]), (
            f"the columns stand {opened['left'] - around['right']} px apart, not {said['frames']}"
        )
        assert said["card"]["right"] <= said["window"][0], "the card runs out of the window"


# Where a phone's foot says what wants tending: its link's box and the room the foot's
# words have, whether anything of it is cut, what it says and what resting on it says.
TROUBLE_READ = """() => {
  const link = document.querySelector("#asof .trouble");
  const [box, room] = [link, document.querySelector("#asof")]
    .map((each) => each.getBoundingClientRect());
  return {
    past: Math.round((box.right - room.right) * 10) / 10,
    cut: link.scrollWidth > link.clientWidth,
    said: link.textContent, each: link.title,
    lines: Math.round(box.height / Number.parseFloat(getComputedStyle(link).lineHeight)),
  };
}"""


# A phone's foot cut a lent machine's name of 37 characters at its side, mid-word, with
# nothing to say so, and why it was named with it: the foot counts, and its row names it.
def test_a_phones_foot_counts_what_wants_tending_whole_on_one_line_and_names_it_at_rest(
    browser: Browser, fleet_served: Served
) -> None:
    with walking(browser, fleet_served, PHONE_SIZE) as page:
        said: Reading = page.evaluate(TROUBLE_READ)
        assert said["past"] <= 1, f"what wants tending runs {said['past']} px past the foot's room"
        assert not said["cut"], f"the count is cut on a phone: {said}"
        assert said["each"] == f"{TROUBLED}: unreachable", f"resting on it says {said['each']!r}"
        assert (said["said"], said["lines"]) == ("1 wants tending", 1), f"it says {said}"


# "The map goes no closer while a cell is open." stayed at the foot after the cell was
# stepped out of, until a reading or an arrow next drew.
def test_what_the_foot_said_of_an_opened_cell_goes_as_the_cell_is_stepped_out_of(
    browser: Browser, fleet_served: Served
) -> None:
    with walking(browser, fleet_served) as page:
        page.keyboard.press("Enter")
        expect(page.locator("#opened"), "no outline hung").to_be_visible(timeout=SOON_MS)
        page.keyboard.press("+")
        expect(foot(page), "plus with a cell open said nothing").to_contain_text(
            "The map goes no closer while a cell is open."
        )
        page.keyboard.press("-")
        expect(page.locator("#web"), "minus left the cell open").not_to_have_attribute(
            "data-within", re.compile("."), timeout=SOON_MS
        )
        expect(foot(page), "the foot still says why of a cell no longer open").not_to_contain_text(
            "closer"
        )


# A follow skipped because the view was gliding was never taken up, so a window resized in
# a glide left the keys' mark out of sight until a key next landed.
def test_a_window_resized_in_a_glide_leaves_the_keys_mark_in_sight_once_it_rests(
    browser: Browser, fleet_served: Served
) -> None:
    with walking(browser, fleet_served) as page:
        keys_on(page, ABOUT[1])
        steps_in(page, STEPS[:3])
        began: int = page.evaluate("() => globalThis.glides")
        # A glide slowed to last the case out: the step back, and the window resized in it.
        page.evaluate("(slowed) => globalThis.paced(1 / slowed)", SLOWED)
        page.keyboard.press("-")
        expect(page.locator("#web"), "minus began no glide").to_have_attribute(
            "data-state", "gliding", timeout=SOON_MS
        )
        page.set_viewport_size({"width": DESKS[1][0], "height": DESKS[1][1]})
        # The map has drawn in the window as it now is once the ground it clears under the
        # scale of its view's steps stands at that window's edge.
        page.wait_for_function(
            "(wide) => [...document.querySelectorAll('#clear rect')].some((box) =>"
            " box.x.baseVal.value + box.width.baseVal.value > wide"
            " && box.x.baseVal.value > wide / 2 && box.x.baseVal.value < wide)",
            arg=DESKS[1][0],
        )
        state = page.locator("#web").get_attribute("data-state")
        assert state == "gliding", f"the window was resized after the glide, as the map {state}"
        page.evaluate("() => globalThis.paced(1)")
        closer(page, STEPS[1])
        glides = page.evaluate("() => globalThis.glides") - began
        read: Reading = page.evaluate(VIEW_READ)
        seen = {str(each["cell"]) for each in read["marks"] if each["seen"]}
        assert ABOUT[1] in seen, (
            f"the keys' mark is out of sight after a window resized in a glide ({glides} glides)"
        )
        assert glides > 1, "the resize left the keys' mark in sight by itself, proving nothing"


# A cell a reading renames, which moves no mark, and the name it is given.
RENAMED, NEW_NAME = "TERN01", "Mend The Nets"
# How far a turn of the wheel goes closer, about the pointer, and how many are tried.
TURN, TURNS = -150, 4


def paced(page: Page) -> None:
    """Ready `page` to have its clock slowed for a glide."""
    page.add_init_script(PACED)


def gliding(page: Page, key: str) -> None:
    """Press `key` with the page's clock slowed, and expect the glide it begins."""
    page.evaluate("(slowed) => globalThis.paced(1 / slowed)", SLOWED)
    page.keyboard.press(key)
    expect(page.locator("#web"), f"{key} began no glide").to_have_attribute(
        "data-state", "gliding", timeout=SOON_MS
    )


def rested(page: Page) -> None:
    """Give the page its own clock back, and expect the map at rest two frames on."""
    page.evaluate("() => globalThis.paced(1)")
    for _ in range(2):
        expect(page.locator("#web"), "the map never came to rest").to_have_attribute(
            "data-state", "settled", timeout=SOON_MS
        )
        page.evaluate(TWO_FRAMES)


TWO_FRAMES = "() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)))"


def where(page: Page, cell: str) -> Reading:
    """Give the mark of `cell` as the view holds it: where it stands, and whether it is seen."""
    marks: list[Reading] = page.evaluate(VIEW_READ)["marks"]
    return next(each for each in marks if each["cell"] == cell)


# The follow a glide owed was taken whether or not the keys' mark was in sight before, so a
# reading that landed in a step he made by hand, with that mark out of sight, pulled the
# view to the keys.
def test_a_reading_in_a_step_made_by_hand_leaves_the_view_off_the_keys_mark_out_of_sight(
    browser: Browser, served: Served, node: StandIn
) -> None:
    with visiting(browser, home(served), DESKS[0], "dark", paced) as tab:
        page, web = tab.page, tab.page.locator("#web")
        at_rest(page)
        web.focus()
        keys = rested_on(page)
        # By hand, closer about the window's corner furthest from the keys' mark, till it
        # is out of the window.
        width, height = DESKS[0]
        at = where(page, keys)
        left, high = float(str(at["x"])) < width / 2, float(str(at["y"])) < height / 2
        page.mouse.move(width - 200 if left else 200, height - 200 if high else 200)
        for _ in range(TURNS):
            if not where(page, keys)["seen"]:
                break
            page.mouse.wheel(0, TURN)
            page.evaluate(TWO_FRAMES)
        assert not where(page, keys)["seen"], "the wheel never took the keys' mark out of sight"
        gliding(page, "+")
        window = f"\u03c0 - {NEW_NAME} - harbour"
        node.tell("cell", changed=[{"key": f"cell:{RENAMED}", "window": window}])
        expect(mark(page, RENAMED), "the reading was never handed over").to_have_attribute(
            "aria-label", re.compile(f"^{NEW_NAME},"), timeout=SOON_MS
        )
        state = web.get_attribute("data-state")
        assert state == "gliding", f"the reading landed after the glide, as the map {state}"
        rested(page)
        assert here(page) == keys, f"the keys went to {here(page)}"
        assert not where(page, keys)["seen"], (
            f"a reading in a step by hand pulled the view to the keys' mark: {where(page, keys)}"
        )


# A frame of a glide drawn after the outline was shown brought "Closer" and "Wider" back
# into the outline's foot: two places showed and hid the words.
def test_the_foots_words_for_the_view_stay_hidden_under_the_outline_while_a_glide_draws(
    browser: Browser, fleet_served: Served
) -> None:
    with walking(browser, fleet_served) as page:
        web, near, far = (page.locator(found) for found in ("#web", "#near-way", "#far-way"))
        for times in STEPS[:2]:
            page.keyboard.press("+")
            closer(page, times)
        expect(far, "closer, the foot didn't say the way back out").to_be_visible()
        gliding(page, "-")
        page.keyboard.press(".")
        expect(page.locator("#outline"), "the outline never came").to_be_visible(timeout=SOON_MS)
        page.evaluate(TWO_FRAMES)
        state = web.get_attribute("data-state")
        assert state == "gliding", f"the outline came after the glide, as the map {state}"
        for word in (near, far):
            expect(word, "a glide's frame brought a word for the view back").to_be_hidden()
        expect(page.locator("#scale"), "and the scale of its steps").to_be_hidden()
        rested(page)
        for word in (near, far):
            expect(word, "the glide's last frame brought a word back").to_be_hidden()
        page.keyboard.press(".")
        expect(near, "back on the map, the foot doesn't say closer").to_have_text("Closer +")
        expect(far, "nor the way back out of the step it is in").to_have_text("Wider -")


# How many lines a phone gives an opened cell's name at the most, and how many one takes,
# on the map and as its row in the list.
TITLE_MOST = 2
TITLE_LINES = """(found) => {
  const name = document.querySelector(found);
  const style = getComputedStyle(name);
  return Math.round(name.getBoundingClientRect().height / Number.parseFloat(style.lineHeight));
}"""


# On a phone an opened cell's name of 59 characters took three lines of its window.
@pytest.mark.parametrize("on_the_map", [False, True], ids=["in the list", "on the map"])
def test_on_a_phone_an_opened_cells_name_takes_two_lines_at_the_most(
    browser: Browser, fleet_served: Served, *, on_the_map: bool
) -> None:
    with walking(browser, fleet_served, PHONE_SIZE) as page:
        cell = ABOUT[0]
        if on_the_map:
            page.evaluate("(cell) => { location.hash = `#cell=${cell}`; }", cell)
            expect(page.locator("#opened"), "no outline hung").to_be_visible(timeout=SOON_MS)
            found = "#opened .name"
        else:
            page.keyboard.press(".")
            row = page.locator(f'#outline [role=treeitem][data-id="c:{cell}"]')
            row.locator(":scope > :first-child").click()
            expect(row, f"{cell}'s row never opened").to_have_attribute("aria-expanded", "true")
            found = f'#outline [data-id="c:{cell}"] > .line > .name'
        name = page.locator(found)
        words = name.inner_text()
        assert len(words) > 2 * 24, f'its name, "{words}", is short, proving nothing'
        lines: int = page.evaluate(TITLE_LINES, found)
        assert lines == TITLE_MOST, f'its name, "{words}", takes {lines} lines'
        cut: bool = page.evaluate(
            "(found) => { const name = document.querySelector(found);"
            " return name.scrollHeight > name.clientHeight + 1; }",
            found,
        )
        assert not cut, f'its name, "{words}", is cut though two lines hold it'
