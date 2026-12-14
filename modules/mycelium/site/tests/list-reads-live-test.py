"""The mycelium map's outline held to reading as the map does, live in a real browser.

He read his fleet as an outline and said it was not very nice: a title cut at 45 letters
beside half an empty row, three voices of type, nothing of the map in it, a machine's whole
name the heaviest thing on the page and each age far off its row. These read the outline
beside a stand-in node holding the made-up fleet fleet.ts tells, as fleet-reads-live-test.py
reads an opened cell, and measure it as it is laid out, at the windows a desk has, his own
1260 px among them, and a phone's.

What is held: one grid, every mark, first letter and age on one line, to a pixel, on the
redrawn pages' measure from the title's edge; a cell that needs him one entry read down,
its name, then what it asks, smaller and lighter and in no colour, its ring wearing that;
no name cut while it could wrap and none inside a word; one voice, the mono for figures and
a machine's name; a group's name in sentence case and a mark for each of its cells on its
line, the rest counted; a mark named only while the pointer or the keys are on it, and
opening its cell at a press or Return; a machine's name quiet, short and cut at its start;
one rhythm between entries and a wider one between the three things the list holds; and
no chevron, box or band. What a reading must hold is list_live.py's, which says every
fault it finds. The page's clock is held at the moment the fleet is told at, so each case
reads the same picture at every run.
"""

from itertools import pairwise
from typing import TYPE_CHECKING

import pytest
from fleet_live import ASK_LINES, BOX_READ, STILLED, Reading, box_faults
from list_live import (
    LIST_READ,
    asks_faults,
    entry_faults,
    grid_faults,
    measure_faults,
    strip_faults,
    voice_faults,
)
from map_live import (
    PHONE_SIZE,
    SOON_MS,
    fingered,
    fleet,
    fleet_names,
    visiting_the_fleet,
)
from playwright.sync_api import Browser, Locator, Page, expect

if TYPE_CHECKING:
    from collections.abc import Iterator

    from live_page import Served
    from stand_in_daemon import StandIn

# The windows a desk has: the widest he works in, a laptop's, his own, and the narrowest
# that still hangs an opened cell's outline beside its cell.
DESKS = [(1728, 1000), (1280, 800), (1260, 790), (1024, 700)]
EVERY = [*DESKS, PHONE_SIZE]
# A window too narrow for a name to stand after a mark at its strip's end.
NARROW = (700, 800)
# The list's measure, in rem: the column every redrawn page reads in.
MEASURE_REM = 46
# The groups the fleet's cells that ask nothing are folded into, and how each names itself.
GROUPS = {"f:moving": "At work", "f:quiet": "Waiting", "f:dormant": "Parked"}
# How many rows a group lists before one more row counts the rest (outline.ts's LISTED).
LISTED = 12
# The fleet's machine in trouble, the one that isn't ready.
TROUBLED = next(str(each["name"]) for each in fleet()["machine"] if each["state"] != "ready")
# The fleet's cells that need him, each an entry that asks; one of them, and the machine it
# is on, whose row opens to it among cells that ask nothing.
ASKING = [str(each["name"]) for each in fleet()["cell"] if each["standing"] == "needs-you"]
ASKS_AND_PLANS = "F0001"
ASKED_ON = next(str(each["machine"]) for each in fleet()["cell"] if each["name"] == ASKS_AND_PLANS)
# How wide a machine's name is drawn at the most, in the small mono's characters, and how
# wide one of those is beside its size.
MACHINE_CH, CH = 8, 0.62
# What holds the keys: a mark by its cell, else a thing by its id.
FOCUSED = "() => document.activeElement.dataset.cell ?? document.activeElement.id"
# The name said beside a mark, where one is: its words and its box.
BESIDE = """() => {
  const name = document.querySelector(".beside");
  if (name === null || !name.checkVisibility()) {
    return null;
  }
  const box = name.getBoundingClientRect();
  return { words: name.textContent, box: [box.left, box.top, box.right, box.bottom] };
}"""
# Whether the mark at `found` wears a ring round it, and the box it is pressed in.
RINGED = """(found) => {
  const mark = document.querySelector(found);
  const box = mark.getBoundingClientRect();
  return {
    ring: getComputedStyle(mark, "::after").content !== "none",
    box: [box.left, box.top, box.right, box.bottom],
  };
}"""


def dark(*sizes: tuple[int, int]) -> list[tuple[tuple[int, int], str]]:
    """Give each of `sizes` as a window in the dark look, for a case that reads one look."""
    return [(size, "dark") for size in sizes]


@pytest.fixture
def outlined(
    browser: Browser, fleet_served: Served, request: pytest.FixtureRequest
) -> Iterator[Page]:
    """Hand over the fleet's outline at rest, the keys in it, at the size and in the look asked."""
    asked: tuple[tuple[int, int], str] = getattr(request, "param", (DESKS[2], "dark"))
    size, look = asked
    with visiting_the_fleet(browser, fleet_served, size, look) as tab:
        tab.page.keyboard.press(".")
        expect(tab.page.locator("#outline"), "the outline never took the keys").to_be_focused()
        yield tab.page


def read(page: Page) -> Reading:
    """Give the outline as it is laid out now, once nothing in it still moves."""
    page.evaluate(STILLED)
    reading: Reading = page.evaluate(LIST_READ)
    return reading


def row(page: Page, name: str) -> Locator:
    """Find the outline's row named `name`."""
    return page.locator(f'#outline [role=treeitem][data-id="{name}"]')


def opens(page: Page, name: str) -> None:
    """Press the row named `name` where its name stands, and wait until it says it is open.

    A group's marks lie over the rest of its line, and a press on one opens a cell.
    """
    row(page, name).locator(":scope > :first-child > .name").click()
    expect(row(page, name), f"{name} never opened").to_have_attribute(
        "aria-expanded", "true", timeout=SOON_MS
    )


def by_id(reading: Reading) -> dict[str, Reading]:
    """Give the rows of `reading` by the id each is named by."""
    return {str(each["id"]): each for each in reading["rows"]}


def marks_of(reading: Reading, group: str) -> Reading:
    """Give the marks the line of `group` draws of its cells, which it must."""
    marks: Reading | None = by_id(reading)[group]["marks"]
    assert marks is not None, f"{group}'s line draws no mark for its cells"
    return marks


def on_row(page: Page) -> str:
    """Give the id of the row the outline's cursor is on."""
    return page.locator("#outline .here").get_attribute("data-id") or ""


@pytest.mark.parametrize("outlined", dark(*EVERY), indirect=True)
def test_a_fleets_outline_stands_on_one_grid_at_rest_and_with_each_group_open(
    outlined: Page,
) -> None:
    rested = read(outlined)
    faults = grid_faults(rested) + measure_faults(rested, MEASURE_REM)
    assert faults == [], f"at rest: {faults}"
    aged = [each for each in rested["rows"] if each["when"]]
    assert len(aged) >= len(ASKING) + len(GROUPS), f"{len(aged)} rows say an age, proving little"
    for group in GROUPS:
        opens(outlined, group)
        unfolded = read(outlined)
        assert grid_faults(unfolded) == [], f"with {group} open: {grid_faults(unfolded)}"
    named = [each for each in unfolded["rows"] if each["on"]]
    assert len(named) >= len(GROUPS) * LISTED, f"{len(named)} rows name a machine, of the groups"


# A cell's title was cut at about 45 letters while half its row stood empty, and the ask
# beside it wrapped and was cut mid-sentence: two columns fought for one row.
@pytest.mark.parametrize(
    "outlined",
    [(size, look) for size in (DESKS[2], DESKS[-1], PHONE_SIZE) for look in ("dark", "light")],
    indirect=True,
)
def test_a_cell_that_needs_him_is_one_entry_its_name_whole_and_what_it_asks_under_it(
    outlined: Page,
) -> None:
    reading = read(outlined)
    asking = [each for each in reading["rows"] if each["tone"] == "asks"]
    assert sorted(each["id"] for each in asking) == sorted(f"c:{cell}" for cell in ASKING), (
        f"the rows that ask are {[each['id'] for each in asking]}, not the cells that need him"
    )
    assert entry_faults(reading) == [], f"{entry_faults(reading)}"
    names = fleet_names()
    for each in asking:
        name = each["name"]
        assert name["words"] == names[str(each["id"]).removeprefix("c:")], f"named {name['words']}"
        assert all(name["parts"]), f"{each['id']}: its name is cut, on {name['lines']} lines"
    lines = sorted(each["name"]["lines"] for each in asking)
    if reading["across"][1] > PHONE_SIZE[0]:
        assert lines[-1] == 1, f"a desk's name takes {lines[-1]} lines where it has room for one"
    else:
        assert lines[-1] > 1, "no name wrapped on a phone, so none was held to wrap before a cut"
    asked = [each["says"]["lines"] for each in asking]
    assert ASK_LINES in asked, f"none asked in two lines, so none was held to them: {asked}"


@pytest.mark.parametrize("outlined", dark(DESKS[0], DESKS[-1], PHONE_SIZE), indirect=True)
def test_no_name_is_cut_while_it_could_wrap_and_none_inside_a_word_and_is_whole_once_open(
    outlined: Page,
) -> None:
    opens(outlined, "f:quiet")
    reading = read(outlined)
    assert entry_faults(reading) == [], f"{entry_faults(reading)}"
    listed = [each for each in reading["rows"] if each["on"]]
    assert len(listed) == LISTED, f"the group lists {len(listed)} cells"
    cut = [each for each in listed if not all(each["name"]["parts"])]
    if reading["across"][1] > PHONE_SIZE[0]:
        assert cut == [], f"a desk cuts {[each['name']['words'] for each in cut]}"
        return
    assert cut != [], "a phone cuts no name of the fleet's, so no cut was held to a word's end"
    # The page holds every word of a name it cuts, and one step in sets it a size larger,
    # on two lines still, the row's own line its name and its age.
    first = str(cut[0]["id"])
    outlined.locator(f'#outline [data-id="{first}"] > :first-child').click()
    expect(row(outlined, first), f"{first} never opened").to_have_attribute("aria-expanded", "true")
    opened = by_id(read(outlined))[first]
    whole = fleet_names()[first.removeprefix("c:")]
    assert opened["name"]["words"] == whole, f"opened, it reads {opened['name']['words']}"
    assert opened["name"]["px"] > cut[0]["name"]["px"], "opened, its name is no larger"
    assert opened["on"] is None, "opened, its line still names its machine"


# Three voices in one list: a bold serif title, a machine's name in the mono, and tracked
# mono capitals for a group, so it read as three pages glued together.
def test_the_outline_is_set_in_one_voice_a_groups_name_in_sentence_case(outlined: Page) -> None:
    opens(outlined, "f:moving")
    reading = read(outlined)
    assert voice_faults(reading) == [], f"{voice_faults(reading)}"
    rows = by_id(reading)
    for group, name in GROUPS.items():
        said = rows[group]["name"]
        assert said["words"] == name, f"{group} is named {said['words']}"
        assert not said["upright"], f"{name} isn't set as the head sets its turn, in italic"
    outlined.keyboard.press("End")
    outlined.keyboard.press("Enter")
    expect(row(outlined, "spend"), "Spent today never opened").to_have_attribute(
        "aria-expanded", "true", timeout=SOON_MS
    )
    spent = read(outlined)
    figures = [each for each in spent["rows"] if str(each["id"]).startswith("spend/")]
    assert figures != [], "no cell says what it spent, so no figure was held to the mono"
    assert voice_faults(spent) == [], f"with what was spent open: {voice_faults(spent)}"


# Nothing of the map was in it: 118 of 122 cells were a number behind a chevron.
@pytest.mark.parametrize("outlined", dark(DESKS[0], DESKS[2], PHONE_SIZE), indirect=True)
def test_a_group_draws_a_mark_for_each_of_its_cells_in_the_order_it_lists_them(
    outlined: Page,
) -> None:
    reading = read(outlined)
    assert strip_faults(reading) == [], f"{strip_faults(reading)}"
    drawn = {group: marks_of(reading, group) for group in GROUPS}
    counted = [group for group, marks in drawn.items() if marks["rest"]]
    if reading["across"][1] <= PHONE_SIZE[0]:
        assert counted != [], "a phone's line holds every mark, so none was counted instead"
    assert {each["drawn"] for each in drawn["f:moving"]["shown"]} <= {"moving", "silent"}, (
        f"a cell at work is drawn as {drawn['f:moving']['shown']}"
    )
    assert {each["drawn"] for each in drawn["f:quiet"]["shown"]} <= {"idle", "silent"}
    opens(outlined, "f:moving")
    opens(outlined, "more:f:moving")
    whole = read(outlined)
    ids = [str(each["id"]) for each in whole["rows"]]
    held = ids[ids.index("f:moving") + 1 : ids.index("f:quiet")]
    listed = [each.removeprefix("c:") for each in held if each.startswith("c:")]
    assert drawn["f:moving"]["all"] == listed, "its marks aren't in the order its rows are"
    assert strip_faults(whole) == [], f"opened: {strip_faults(whole)}"


@pytest.mark.parametrize("outlined", dark(DESKS[2], NARROW), indirect=True)
def test_a_mark_is_named_beside_it_only_while_the_pointer_is_on_it(outlined: Page) -> None:
    page = outlined
    assert page.evaluate(BESIDE) is None, "a name is said beside a mark at rest"
    marks = marks_of(read(page), "f:quiet")["shown"]
    names = fleet_names()
    edge = page.locator("#title").bounding_box()
    assert edge is not None, "the page has no title"
    for at in (0, len(marks) - 1):
        cell = str(marks[at]["cell"])
        found = f'#outline .cells a[data-cell="{cell}"]'
        page.locator(found).hover()
        said: Reading = page.evaluate(BESIDE)
        assert said is not None, f"pointing at {cell}'s mark names nothing"
        assert said["words"] == names[cell], f"its mark is named {said['words']}"
        mark: Reading = page.evaluate(RINGED, found)
        assert mark["ring"], "the mark pointed at wears no ring"
        left, top, right, foot = said["box"]
        beside = left >= mark["box"][2] or right <= mark["box"][0]
        assert beside, f"its name, {said['box']}, lies over its mark, {mark['box']}"
        assert top < (mark["box"][1] + mark["box"][3]) / 2 < foot, "its name is off its line"
        across = page.viewport_size
        assert across is not None, "the window has no size"
        assert left >= edge["x"] - 1, f"its name starts at {left} px, past the page's edge"
        assert right <= across["width"], f"its name runs to {right} px, past the window"
        assert on_row(page) == "f:quiet", f"pointing at a mark left the cursor on {on_row(page)}"
    page.mouse.move(edge["x"], edge["y"])
    assert page.evaluate(BESIDE) is None, "the name stayed once the pointer left its mark"
    assert not page.evaluate(RINGED, found)["ring"], "and so did the mark's ring"


def test_a_press_on_a_mark_opens_its_cell_under_its_groups_line_and_escape_lets_it_go(
    outlined: Page,
) -> None:
    page = outlined
    before = [str(each["id"]) for each in read(page)["rows"]]
    marks = marks_of(read(page), "f:quiet")["shown"]
    # A cell past those the group lists before it counts the rest.
    far = f"c:{marks[LISTED + 2]['cell']}"
    page.locator(f'#outline .cells a[data-cell="{far.removeprefix("c:")}"]').click()
    expect(row(page, far), "the press opened no row").to_have_attribute(
        "aria-expanded", "true", timeout=SOON_MS
    )
    expect(page.locator("#outline"), "the keys left the outline").to_be_focused()
    expect(page.locator("html"), "the press went to the map").to_have_attribute(
        "data-view", "outline"
    )
    rows = [str(each["id"]) for each in read(page)["rows"]]
    at = before.index("f:quiet")
    assert rows == [*before[: at + 1], far, *before[at + 1 :]], (
        f"its row doesn't stand alone under its group's line: {rows}"
    )
    expect(row(page, "f:quiet"), "the group opened for one cell").to_have_attribute(
        "aria-expanded", "false"
    )
    assert on_row(page) == far, f"the cursor is on {on_row(page)}"
    page.keyboard.press("Escape")
    expect(row(page, far), "Escape didn't shut the row").to_have_attribute(
        "aria-expanded", "false", timeout=SOON_MS
    )
    assert on_row(page) == far, "shutting it moved the cursor off it"
    page.keyboard.press("Escape")
    expect(row(page, far), "a second Escape didn't let the cell go").to_have_count(0)
    assert on_row(page) == "f:quiet", f"letting go left the cursor on {on_row(page)}"
    after = [str(each["id"]) for each in read(page)["rows"]]
    assert after == before, f"letting go left the rows as {after}"
    # In a group that is open the cell opens where it is listed, the rest unfolded for it.
    opens(page, "f:quiet")
    page.locator(f'#outline .cells a[data-cell="{far.removeprefix("c:")}"]').click()
    expect(row(page, far), "the press opened no row of the open group").to_have_attribute(
        "aria-expanded", "true", timeout=SOON_MS
    )
    expect(row(page, "more:f:quiet"), "the rest stayed folded").to_have_attribute(
        "aria-expanded", "true"
    )
    expect(page.locator(f'#outline [data-id="{far}"]'), "it is listed twice").to_have_count(1)


def test_tab_on_a_groups_line_goes_to_its_marks_the_arrows_step_them_and_return_opens_one(
    outlined: Page,
) -> None:
    page = outlined
    ids = [str(each["id"]) for each in read(page)["rows"]]
    for _ in range(ids.index("f:moving")):
        page.keyboard.press("j")
    assert on_row(page) == "f:moving", f"the cursor is on {on_row(page)}"
    marks = [str(each["cell"]) for each in marks_of(read(page), "f:moving")["shown"]]
    page.keyboard.press("Tab")
    assert page.evaluate(FOCUSED) == marks[0], f"Tab went to {page.evaluate(FOCUSED)}"
    said: Reading = page.evaluate(BESIDE)
    assert said is not None, "the mark the keys are on is named nowhere"
    assert said["words"] == fleet_names()[marks[0]], f"it is named {said['words']}"
    steps = [("ArrowRight", 1), ("l", 2), ("ArrowLeft", 1), ("h", 0), ("h", 0)]
    for key, at in [*steps, ("End", len(marks) - 1), ("ArrowRight", len(marks) - 1), ("Home", 0)]:
        page.keyboard.press(key)
        assert page.evaluate(FOCUSED) == marks[at], f"{key} went to {page.evaluate(FOCUSED)}"
    page.keyboard.press("l")
    page.keyboard.press("Enter")
    expect(row(page, f"c:{marks[1]}"), "Return opened no row").to_have_attribute(
        "aria-expanded", "true", timeout=SOON_MS
    )
    expect(page.locator("#outline"), "Return left the keys on the mark").to_be_focused()
    assert page.evaluate(BESIDE) is None, "a name is still said beside a mark"
    # Escape, and Shift and Tab, give the keys back; any key of the page's answers on a
    # mark as on its line, the keys going back to the outline with it.
    for back in ("Escape", "Shift+Tab", "k"):
        page.keyboard.press("Escape")
        page.keyboard.press("Escape")
        assert on_row(page) == "f:moving", f"letting go left the cursor on {on_row(page)}"
        page.keyboard.press("Tab")
        assert page.evaluate(FOCUSED) == marks[0], f"Tab went to {page.evaluate(FOCUSED)}"
        page.keyboard.press(back)
        expect(page.locator("#outline"), f"{back} left the keys on a mark").to_be_focused()
        if back == "k":
            assert on_row(page) == ids[ids.index("f:moving") - 1], "k stepped no row from a mark"
            page.keyboard.press("j")
        page.keyboard.press("Tab")
        page.keyboard.press("Enter")
        expect(row(page, f"c:{marks[0]}"), "Return opened no row").to_have_attribute(
            "aria-expanded", "true", timeout=SOON_MS
        )


# Under a finger a group's line was tiled with marks 12 px wide that say no name before a
# press, so a tap on the line opened whichever cell lay under it where it had opened the
# group, and nothing on the page let that cell go.
def test_under_a_finger_a_press_on_a_groups_marks_opens_the_group(outlined: Page) -> None:
    page = outlined
    fingered(page)
    mark = page.locator('#outline [data-id="f:quiet"] .cells a').nth(LISTED + 2)
    mark.scroll_into_view_if_needed()
    box = mark.bounding_box()
    assert box is not None, "the group draws no mark to press"
    page.mouse.click(box["x"] + box["width"] / 2, box["y"] + box["height"] / 2)
    expect(row(page, "f:quiet"), "the press opened no group").to_have_attribute(
        "aria-expanded", "true", timeout=SOON_MS
    )
    opened = page.locator('#outline [role=treeitem][data-id^="c:"][aria-expanded="true"]')
    expect(opened, "the press opened a cell").to_have_count(0)
    expect(row(page, "more:f:quiet"), "a cell's rest was unfolded").to_have_attribute(
        "aria-expanded", "false"
    )


# A reading writes the outline again, and what is written again is made again: the keys
# were on a mark that was gone.
def test_a_reading_that_writes_the_outline_again_leaves_the_keys_on_their_mark(
    page: Page, node: StandIn
) -> None:
    page.keyboard.press(".")
    expect(page.locator("#outline"), "the outline never took the keys").to_be_focused()
    ids = [str(each["id"]) for each in read(page)["rows"]]
    for _ in range(ids.index("f:moving")):
        page.keyboard.press("j")
    held = str(marks_of(read(page), "f:moving")["shown"][0]["cell"])
    waits = str(marks_of(read(page), "f:quiet")["shown"][0]["cell"])
    page.keyboard.press("Tab")
    assert page.evaluate(FOCUSED) == held, f"Tab went to {page.evaluate(FOCUSED)}"
    drawn = page.locator('#outline [data-id="f:moving"] .cells a')
    before = drawn.count()
    node.tell("cell", changed=[{"key": f"cell:{waits}", "standing": "moving"}])
    expect(drawn, "the reading was never drawn").to_have_count(before + 1, timeout=SOON_MS)
    assert page.evaluate(FOCUSED) == held, f"the reading left the keys on {page.evaluate(FOCUSED)}"
    said: Reading = page.evaluate(BESIDE)
    assert said is not None, "the mark the keys are on is named no more"
    page.keyboard.press("ArrowRight")
    assert page.evaluate(FOCUSED) != held, "the arrows step no mark after a reading"


# A reading moved the cell a mark was pressed for to another group: its row stood alone under
# that group's line and nothing let it go, so Escape did nothing and minus left the page.
@pytest.mark.parametrize(
    ("leaves", "standing", "group"),
    [
        ("Escape", "moving", "f:moving"),
        ("-", "dormant", "f:dormant"),
    ],
)
def test_a_cell_picked_by_its_mark_is_let_go_once_a_reading_moves_it_to_another_group(
    page: Page, node: StandIn, leaves: str, standing: str, group: str
) -> None:
    page.keyboard.press(".")
    expect(page.locator("#outline"), "the outline never took the keys").to_be_focused()
    before = [str(each["id"]) for each in read(page)["rows"]]
    cell = str(marks_of(read(page), "f:quiet")["shown"][0]["cell"])
    page.locator(f'#outline .cells a[data-cell="{cell}"]').click()
    expect(row(page, f"c:{cell}"), "the press opened no row").to_have_attribute(
        "aria-expanded", "true", timeout=SOON_MS
    )
    drawn = page.locator(f'#outline [data-id="{group}"] .cells a')
    marks = drawn.count()
    node.tell("cell", changed=[{"key": f"cell:{cell}", "standing": standing}])
    expect(drawn, "the reading was never drawn").to_have_count(marks + 1, timeout=SOON_MS)
    rows = [str(each["id"]) for each in read(page)["rows"]]
    at = before.index(group)
    assert rows == [*before[: at + 1], f"c:{cell}", *before[at + 1 :]], (
        f"its row doesn't stand alone under the line of the group it moved to: {rows}"
    )
    expect(row(page, f"c:{cell}"), "the reading shut its row").to_have_attribute(
        "aria-expanded", "true"
    )
    page.keyboard.press(leaves)
    expect(row(page, f"c:{cell}"), f"{leaves} didn't shut the row").to_have_attribute(
        "aria-expanded", "false", timeout=SOON_MS
    )
    page.keyboard.press(leaves)
    expect(page.locator("html"), f"a second {leaves} left the outline").to_have_attribute(
        "data-view", "outline"
    )
    expect(row(page, f"c:{cell}"), f"a second {leaves} didn't let the cell go").to_have_count(0)
    assert on_row(page) == group, f"letting go left the cursor on {on_row(page)}"
    after = [str(each["id"]) for each in read(page)["rows"]]
    assert after == before, f"letting go left the rows as {after}"


# A picked cell that asked was in no group, so it was picked no more: answered and back at
# work, its open row shut and left the page under the reader.
def test_a_cell_picked_by_its_mark_keeps_its_open_row_through_an_ask(
    page: Page, node: StandIn
) -> None:
    page.keyboard.press(".")
    expect(page.locator("#outline"), "the outline never took the keys").to_be_focused()
    before = [str(each["id"]) for each in read(page)["rows"]]
    cell = str(marks_of(read(page), "f:quiet")["shown"][0]["cell"])
    page.locator(f'#outline .cells a[data-cell="{cell}"]').click()
    own = row(page, f"c:{cell}")
    expect(own, "the press opened no row").to_have_attribute(
        "aria-expanded", "true", timeout=SOON_MS
    )
    waiting = page.locator('#outline [data-id="f:quiet"] .cells a')
    working = page.locator('#outline [data-id="f:moving"] .cells a')
    marks = [waiting.count(), working.count()]
    asks = {"standing": "needs-you", "asks": "Which thread: the waxed or the plain?"}
    node.tell("cell", changed=[{"key": f"cell:{cell}", **asks}])
    expect(waiting, "the ask was never drawn").to_have_count(marks[0] - 1, timeout=SOON_MS)
    expect(own, "the ask shut its row").to_have_attribute("aria-expanded", "true")
    node.tell("cell", changed=[{"key": f"cell:{cell}", "standing": "moving", "asks": None}])
    expect(working, "its work was never drawn").to_have_count(marks[1] + 1, timeout=SOON_MS)
    expect(own, "back at work its row shut").to_have_attribute("aria-expanded", "true")
    rows = [str(each["id"]) for each in read(page)["rows"]]
    at = before.index("f:moving")
    assert rows == [*before[: at + 1], f"c:{cell}", *before[at + 1 :]], (
        f"its row doesn't stand alone under the line of the group it works in: {rows}"
    )
    page.keyboard.press("Escape")
    page.keyboard.press("Escape")
    expect(own, "Escape twice didn't let the cell go").to_have_count(0)
    assert on_row(page) == "f:moving", f"letting go left the cursor on {on_row(page)}"


ASKS = {"standing": "needs-you", "asks": "Which thread: the waxed or the plain?"}
AT_WORK = {"standing": "moving", "asks": None}


def picked_and_asking(page: Page, node: StandIn) -> tuple[str, Locator]:
    """Pick a waiting cell by its mark and have it ask: give its address and its open row."""
    page.keyboard.press(".")
    expect(page.locator("#outline"), "the outline never took the keys").to_be_focused()
    cell = str(marks_of(read(page), "f:quiet")["shown"][0]["cell"])
    page.locator(f'#outline .cells a[data-cell="{cell}"]').click()
    own = row(page, f"c:{cell}")
    expect(own, "the press opened no row").to_have_attribute(
        "aria-expanded", "true", timeout=SOON_MS
    )
    waiting = page.locator('#outline [data-id="f:quiet"] .cells a')
    marks = waiting.count()
    node.tell("cell", changed=[{"key": f"cell:{cell}", **ASKS}])
    expect(waiting, "the ask was never drawn").to_have_count(marks - 1, timeout=SOON_MS)
    expect(own, "the ask shut its row").to_have_attribute("aria-expanded", "true")
    return cell, own


# The pick kept through an ask still named the group its cell had left, so opening or
# shutting that group while the cell asked dropped it, and its row shut once it was back.
def test_a_pick_kept_through_an_ask_outlasts_the_group_it_left_opened_and_shut(
    page: Page, node: StandIn
) -> None:
    cell, own = picked_and_asking(page, node)
    opens(page, "f:quiet")
    row(page, "f:quiet").locator(":scope > :first-child > .name").click()
    expect(row(page, "f:quiet"), "the group never shut").to_have_attribute(
        "aria-expanded", "false", timeout=SOON_MS
    )
    expect(own, "the group opened and shut took its row").to_have_attribute("aria-expanded", "true")
    working = page.locator('#outline [data-id="f:moving"] .cells a')
    marks = working.count()
    node.tell("cell", changed=[{"key": f"cell:{cell}", **AT_WORK}])
    expect(working, "its work was never drawn").to_have_count(marks + 1, timeout=SOON_MS)
    expect(own, "back at work its row shut").to_have_attribute("aria-expanded", "true")
    ids = [str(each["id"]) for each in read(page)["rows"]]
    assert ids[ids.index("f:moving") + 1] == f"c:{cell}", (
        f"its row doesn't stand under the line of the group it works in: {ids}"
    )


# A pick whose row was shut while its cell asked was let go only by the reading after: when
# that reading was the cell back at work, its row stood under its group's line again.
@pytest.mark.parametrize("shuts", ["Escape", "-", "press"])
def test_a_pick_whose_row_is_shut_while_its_cell_asks_is_let_go_there(
    page: Page, node: StandIn, shuts: str
) -> None:
    cell, own = picked_and_asking(page, node)
    if shuts == "press":
        own.locator(":scope > :first-child > .name").click()
    else:
        page.keyboard.press(shuts)
    expect(own, f"{shuts} didn't shut the row").to_have_attribute(
        "aria-expanded", "false", timeout=SOON_MS
    )
    assert on_row(page) == f"c:{cell}", f"shutting its row left the cursor on {on_row(page)}"
    expect(page.locator("html"), f"{shuts} left the outline").to_have_attribute(
        "data-view", "outline"
    )
    working = page.locator('#outline [data-id="f:moving"] .cells a')
    marks = working.count()
    node.tell("cell", changed=[{"key": f"cell:{cell}", **AT_WORK}])
    expect(working, "its work was never drawn").to_have_count(marks + 1, timeout=SOON_MS)
    expect(own, "back at work, the row he shut stands under a group's line").to_have_count(0)


# A machine's row was its whole long name in the mono, the heaviest thing on the page.
@pytest.mark.parametrize("outlined", dark(DESKS[2], PHONE_SIZE), indirect=True)
def test_a_machines_name_is_quiet_and_short_and_where_it_is_cut_keeps_its_end(
    outlined: Page,
) -> None:
    page = outlined
    opens(page, "f:quiet")
    reading = read(page)
    set_in = reading["set"]
    machines = {str(each["name"]) for each in fleet()["machine"]}
    own = by_id(reading)[f"m:{TROUBLED}"]
    assert own["says"]["words"] == "1 cell; unreachable", f"it says {own['says']['words']}"
    named = [own["name"], *(each["on"] for each in reading["rows"] if each["on"])]
    assert len(named) > LISTED, f"{len(named)} machines are named, of a group's cells"
    for each in named:
        whole = each["words"]
        assert whole in machines, f"a machine is written as {whole}, not whole"
        assert each["rested"] == whole, f"resting on {whole} says {each['rested']!r}"
        wide = each["box"][2] - each["box"][0]
        assert wide <= MACHINE_CH * CH * each["px"] + 1, f"{whole} is drawn {wide} px wide"
        quiet = (each["px"], each["face"], each["ink"])
        assert quiet == (set_in["small"], set_in["mono"], set_in["soft"]), f"{whole}: {quiet}"
        # Its end is drawn, which tells one machine from the next, and a long one's start cut.
        assert each["ends"] == [len(whole) <= MACHINE_CH, True], f"{whole}: {each['ends']}"
    # One step in, what the layout cut is whole.
    page.locator(f'#outline [data-id="m:{TROUBLED}"] > :first-child').click()
    expect(row(page, f"m:{TROUBLED}"), "its row never opened").to_have_attribute(
        "aria-expanded", "true", timeout=SOON_MS
    )
    opened = by_id(read(page))[f"m:{TROUBLED}"]["name"]
    assert opened["ends"] == [True, True], f"opened, its name is cut: {opened}"
    found = f'#outline [data-id="m:{TROUBLED}"] > [role=group]'
    page.evaluate(STILLED)
    inside: Reading = page.evaluate(BOX_READ, found)
    facts = [each["words"] for each in inside["facts"]]
    assert facts[:2] == ["unreachable", "· cpu 0%, memory 0%, io 0%"], f"its facts read {facts}"
    assert box_faults(inside) == [], f"its facts and its cell: {box_faults(inside)}"


def test_nothing_jumps_as_the_keys_walk_the_outline_the_cursors_row_as_tall_as_any(
    outlined: Page,
) -> None:
    def laid(reading: Reading) -> list[tuple[str, list[float]]]:
        """Give each row's box from the outline's own top, which a scroll moves with it."""
        top = reading["tree"][1]
        return [
            (
                str(each["id"]),
                [round(side - top * (at % 2), 1) for at, side in enumerate(each["box"])],
            )
            for each in reading["rows"]
        ]

    boxes = laid(read(outlined))
    for step in range(1, len(boxes)):
        outlined.keyboard.press("j")
        assert laid(read(outlined)) == boxes, f"a row moved or grew at step {step}"


@pytest.mark.parametrize("outlined", dark(DESKS[2], PHONE_SIZE), indirect=True)
def test_one_rhythm_parts_the_entries_and_a_wider_one_the_three_things_the_outline_holds(
    outlined: Page,
) -> None:
    opens(outlined, "f:moving")
    reading = read(outlined)
    rows = [each for each in reading["rows"] if each["level"] == 1]
    ids = [str(each["id"]) for each in rows]
    gaps = {
        ids[at + 1]: below["box"][1] - above["box"][3]
        for at, (above, below) in enumerate(pairwise(rows))
    }
    wide = {name: gap for name, gap in gaps.items() if name in ("f:moving", "f:quiet", "balance")}
    assert max(wide.values()) - min(wide.values()) <= 1, f"the wider gaps differ: {wide}"
    assert min(wide.values()) >= reading["rem"], f"what the list holds stands {wide} px apart"
    tight = {name: gap for name, gap in gaps.items() if name not in wide}
    assert max(abs(gap) for gap in tight.values()) <= 1, f"two entries stand apart: {tight}"


# A cell's row inside an opened machine is a cell's row: one that asks is an entry too.
@pytest.mark.parametrize("outlined", dark(DESKS[2], PHONE_SIZE), indirect=True)
def test_a_cells_row_inside_an_opened_machine_asks_under_its_name_as_in_the_outline(
    outlined: Page,
) -> None:
    page = outlined
    page.evaluate("(machine) => { location.hash = `#machine=${machine}`; }", ASKED_ON)
    expect(row(page, f"m:{ASKED_ON}"), f"{ASKED_ON}'s row never opened").to_have_attribute(
        "aria-expanded", "true", timeout=SOON_MS
    )
    reading = read(page)
    inside = [each for each in reading["rows"] if str(each["id"]).startswith(f"m:{ASKED_ON}/")]
    asking = [each for each in inside if each["tone"] == "asks"]
    assert [each["id"] for each in asking] == [f"m:{ASKED_ON}/c:{ASKS_AND_PLANS}"], (
        f"of its cells these ask: {[each['id'] for each in asking]}, of {len(inside)}"
    )
    faults = [fault for each in asking for fault in asks_faults(each, reading["set"])]
    assert faults == [], f"{faults}"
    quiet = [each for each in inside if each["tone"] == ""]
    assert quiet != [], "none of its cells asks nothing, so none was told from one that asks"
    drawn = [each["says"]["words"] for each in quiet if each["says"]["drawn"]]
    assert drawn == [], f"a cell that asks nothing draws a phrase inside it: {drawn}"
    assert all(each["on"] is None for each in inside), "a machine's own cell names it again"
    # The rows of the list's own step back for the open one, into the quiet ink.
    back = [each for each in reading["rows"] if each["level"] == 1 and each["tone"] == "asks"]
    loud = [each["id"] for each in back if each["says"]["ink"] != reading["set"]["soft"]]
    assert loud == [], f"rows that ask didn't step back for the open one: {loud}"


def test_no_chevron_no_box_and_no_band_is_drawn_and_each_row_is_heard_as_it_was(
    browser: Browser, fleet_served: Served
) -> None:
    with visiting_the_fleet(browser, fleet_served, DESKS[2]) as tab:
        page = tab.page
        page.keyboard.press(".")
        expect(page.locator("#outline"), "the outline never took the keys").to_be_focused()
        drawn = page.locator("#outline .fold svg, #outline .fold .g > *")
        expect(drawn, "a group's line draws a chevron").to_have_count(0)
        other = page.locator("#outline button:not(.line, .kid)")
        expect(other, "a button was added to the outline").to_have_count(0)
        chrome = [
            fault
            for fault in tab.probed("rest.js")
            if fault.startswith(("boxed control", "cursor is a band", "two left edges"))
        ]
        assert chrome == [], f"rest.js found {chrome}"
        reading = read(page)
        rows = len(reading["rows"])
        expect(page.get_by_role("treeitem"), "a row is no tree's item").to_have_count(rows)
        for group, name in GROUPS.items():
            cells = len(marks_of(reading, group)["all"])
            heard = row(page, group).locator(":scope > .line > span:not(.g)").all_text_contents()
            assert heard[:2] == [name, f"{cells} cells"], f"{group} is heard as {heard}"
            marks = marks_of(reading, group)["shown"]
            links = row(page, group).get_by_role("link")
            expect(links, f"{group}'s marks aren't links").to_have_count(len(marks))
            said = links.first.get_attribute("aria-label") or ""
            assert said.startswith(f"{fleet_names()[marks[0]['cell']]}, "), f"a mark says {said}"
