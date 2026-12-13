"""The mycelium map held to a fleet's size and shape, live in a real browser.

Every case of map-reads-live-test.py reads a realm of a few cells with short
names, and the page passed them all while, on a real fleet, its list set each
name on four lines in a narrow column and an opened cell's name ran out of its
outline over rows that wrapped beside a sliver. These read the page beside a
stand-in node holding the made-up fleet fleet.ts tells: 131 cells, nearly all
named in a line of 44 to 70 characters, nine that ask in a sentence or two,
fifty machines named in 37 characters, one of them in trouble, and plans with
titles longer than a row. What stands the page up is map_live.py's, and what
each reading must hold is fleet_live.py's, which says every fault it finds.

Each case measures the page as it is laid out, at the windows a desk has, 1728,
1280 and 1024 px wide, and a phone's: a row of the list is one line a target
tall, cut by the layout and whole once it is open; an opened cell's outline
holds its name, stands clear of the foot and lets nothing run through
anything else; and no line of the foot or of an opened cell's facts starts
or ends on the dot between two of its parts. The page's clock is held at the
moment the fleet is told at, so each case reads the same picture at every run.
"""

from typing import TYPE_CHECKING

import pytest
from fleet_live import (
    BOX_READ,
    DOTS_READ,
    FOOT_LINES,
    LINES_READ,
    LIST_READ,
    NAME_LINES,
    PRESSED_READ,
    STILLED,
    Reading,
    box_faults,
    dot_faults,
    hung_faults,
    measure_faults,
    phone_faults,
    pressed_faults,
    rows_faults,
)
from map_live import (
    PHONE_SIZE,
    SOON_MS,
    fleet,
    fleet_names,
    fleet_picture,
    here,
    placed,
    visiting_the_fleet,
)
from playwright.sync_api import Browser, Page, expect

if TYPE_CHECKING:
    from collections.abc import Iterator

    from live_page import Served

# The windows a desk has: the widest he works in, a laptop's, and the narrowest that still
# hangs an opened cell's outline beside its cell, where the foot takes two lines.
DESKS = [(1728, 1000), (1280, 800), (1024, 700)]
# The most the list's measure runs to, in rem, and what its names' column may have at each
# width: five parts in eleven of what the marks and the ages leave, about 30 rem at its
# widest, and what a window of 1024 px has of that.
MEASURE_REM = 72
NAME_REM = {1728: (29, 31.5), 1280: (29, 31.5), 1024: (24, 27)}
# The fleet's cells these open: one that needs him, keeps a plan titled in 93 characters,
# talks with 32 and works deep in a tree; one keeping three plans; one that needs him and
# talks with no one; and one at work that a cell of the dense middle made, deep in a tree.
# And one that waits, whose facts are three: since when, its context and its turns.
ASKS_AND_PLANS, THREE_PLANS, ASKS_ALONE, MADE = "F0001", "F0009", "F0070", "F0021"
OPENED = [ASKS_AND_PLANS, THREE_PLANS, ASKS_ALONE, MADE]
WAITS = "F0041"
# How many rows the first of those opens to at the least: its plan, its strongest tie, how
# many more it talks with, and its place.
ROWS = 4


# The fleet's machine in trouble, the one that isn't ready.
TROUBLED = next(str(each["name"]) for each in fleet()["machine"] if each["state"] != "ready")


@pytest.fixture
def fleet_page(
    browser: Browser, fleet_served: Served, request: pytest.FixtureRequest
) -> Iterator[Page]:
    """Hand over the map of the fleet at rest, at the size a case asks, or the widest desk's."""
    size: tuple[int, int] = getattr(request, "param", DESKS[0])
    with visiting_the_fleet(browser, fleet_served, size) as tab:
        yield tab.page


def listed(page: Page) -> Reading:
    """Show the list in the map's place and give it as it is laid out."""
    page.keyboard.press(".")
    expect(page.locator("#outline"), "the list never took the map's place").to_be_focused()
    return read_list(page)


def read_list(page: Page) -> Reading:
    """Give the list as it is laid out now, once nothing in it still moves."""
    page.evaluate(STILLED)
    read: Reading = page.evaluate(LIST_READ)
    return read


def read_block(page: Page, found: str) -> Reading:
    """Give the thing open at `found` as it is laid out, once nothing in it still moves."""
    page.evaluate(STILLED)
    read: Reading = page.evaluate(BOX_READ, found)
    return read


def presses(page: Page, row: str) -> None:
    """Press the line of the list's row named `row`, and wait until the row says it is open."""
    item = page.locator(f'#outline [role=treeitem][data-id="{row}"]')
    item.locator(":scope > :first-child").click()
    expect(item, f"{row} never opened").to_have_attribute("aria-expanded", "true", timeout=SOON_MS)


@pytest.mark.parametrize("fleet_page", DESKS, indirect=True)
def test_a_fleets_list_reads_in_lines_each_row_one_line_a_target_tall(fleet_page: Page) -> None:
    read = listed(fleet_page)
    assert rows_faults(read) == [], f"at rest: {rows_faults(read)}"
    # A fold's cells are rows at its own level, and the row counting the rest another.
    presses(fleet_page, "f:quiet")
    unfolded = read_list(fleet_page)
    assert len(unfolded["rows"]) == len(read["rows"]) + 13, "the fold opened to no rows"
    assert rows_faults(unfolded) == [], f"with a fold open: {rows_faults(unfolded)}"


@pytest.mark.parametrize("fleet_page", DESKS, indirect=True)
def test_a_fleets_list_takes_the_windows_width_from_the_pages_edge(fleet_page: Page) -> None:
    read = listed(fleet_page)
    across = fleet_page.viewport_size
    assert across is not None, "the window has no size"
    faults = measure_faults(read, MEASURE_REM, NAME_REM[across["width"]])
    assert faults == [], f"at {across['width']} px: {faults}"


@pytest.mark.parametrize("fleet_page", [DESKS[-1]], indirect=True)
def test_a_name_too_long_for_its_row_is_cut_by_the_page_and_whole_once_the_row_is_open(
    fleet_page: Page,
) -> None:
    whole = {f"c:{each['name']}": each for each in fleet()["cell"]}
    names = fleet_names()
    read = listed(fleet_page)
    cut = [row for row in read["rows"] if row["name"]["cut"] and row["says"]["cut"]]
    assert cut != [], "no row of a fleet's names was too long for a window of 1024 px"
    row = cut[0]
    cell = whole[row["id"]]
    # The page holds every word and the layout hides what doesn't fit: nothing counted them.
    name = names[str(cell["name"])]
    assert row["name"]["words"] == name, f"its name was written as {row['name']['words']}"
    assert row["says"]["words"] == cell["asks"], f"it was written asking {row['says']['words']}"
    assert (row["name"]["cuts"], row["says"]["cuts"]) == ("ellipsis", "ellipsis"), (
        f"a cut is shown by {row['name']['cuts']} and {row['says']['cuts']}"
    )
    presses(fleet_page, row["id"])
    again = next(each for each in read_list(fleet_page)["rows"] if each["id"] == row["id"])
    assert not again["name"]["cut"], "opened, its name is cut still"
    assert not again["says"]["cut"], "opened, what it asks is cut still"
    assert again["says"]["lines"] > 1, "what it asks was too long for a line, and takes one"


def test_nothing_jumps_as_the_keys_walk_the_list_the_cursors_row_as_tall_as_any(
    fleet_page: Page,
) -> None:
    before = listed(fleet_page)
    boxes = [(row["id"], row["box"]) for row in before["rows"]]
    for step in range(1, 5):
        fleet_page.keyboard.press("j")
        after = [(row["id"], row["box"]) for row in read_list(fleet_page)["rows"]]
        assert after == boxes, f"a row moved or grew at step {step}"


def test_a_fold_is_one_line_set_apart_from_the_rows_above_it(fleet_page: Page) -> None:
    read = listed(fleet_page)
    rows = read["rows"]
    at = next(nth for nth, row in enumerate(rows) if row["id"] == "f:moving")
    gap = rows[at]["box"][1] - rows[at - 1]["box"][3]
    assert gap >= read["rem"] / 2, f"the first fold stands {gap} px under the rows above it"
    between = rows[at + 1]["box"][1] - rows[at]["box"][3]
    assert between < 1, f"two folds stand {between} px apart, as no heading and its like do"
    presses(fleet_page, "f:moving")
    rows = read_list(fleet_page)["rows"]
    rest = next(nth for nth, row in enumerate(rows) if row["id"] == "more:f:moving")
    under = rows[rest]["box"][1] - rows[rest - 1]["box"][3]
    assert under < 1, f"the row counting the rest stands {under} px off the list it ends"


@pytest.mark.parametrize("fleet_page", DESKS, indirect=True)
def test_a_machines_row_says_its_name_whole_then_only_its_trouble_and_opens_to_its_facts(
    fleet_page: Page,
) -> None:
    read = listed(fleet_page)
    row = next(each for each in read["rows"] if each["id"] == f"m:{TROUBLED}")
    assert row["name"]["words"] == TROUBLED, f"it was named {row['name']['words']}"
    assert (row["name"]["lines"], row["name"]["cut"]) == (1, False), (
        f"a name of {len(TROUBLED)} characters takes {row['name']['lines']} lines, "
        f"cut: {row['name']['cut']}"
    )
    assert row["says"]["words"] == "1 cell; unreachable", f"it says {row['says']['words']}"
    presses(fleet_page, row["id"])
    inside = read_block(fleet_page, f'#outline [data-id="m:{TROUBLED}"] > [role=group]')
    facts = [each["words"] for each in inside["facts"]]
    assert facts[:2] == ["unreachable", "· cpu 0%, memory 0%, io 0%"], f"its facts read {facts}"
    assert any("GiB disk free" in each for each in facts), f"its disk isn't among {facts}"
    assert box_faults(inside) == [], f"its facts and its cell: {box_faults(inside)}"


@pytest.mark.parametrize("fleet_page", [PHONE_SIZE], indirect=True)
def test_on_a_phone_a_row_is_its_name_then_what_it_says_each_cut_to_one_line(
    fleet_page: Page,
) -> None:
    read = listed(fleet_page)
    assert phone_faults(read) == [], f"{phone_faults(read)}"
    assert any(row["name"]["cut"] for row in read["rows"]), "no name was too long for a phone"


@pytest.mark.parametrize("fleet_page", DESKS, indirect=True)
def test_a_cell_opened_in_the_list_holds_one_line_rows_inside_the_lists_measure(
    fleet_page: Page,
) -> None:
    read = listed(fleet_page)
    presses(fleet_page, f"c:{ASKS_AND_PLANS}")
    inside = read_block(fleet_page, f'#outline [data-id="c:{ASKS_AND_PLANS}"] > [role=group]')
    assert len(inside["kids"]) >= ROWS, f"it opened to {len(inside['kids'])} rows"
    assert box_faults(inside) == [], f"{box_faults(inside)}"
    left, _, right, _ = read["tree"]
    assert left <= inside["panel"][0], f"its block starts at {inside['panel'][0]}, off the list"
    assert inside["panel"][2] <= right + 1, f"its block runs past the list, {read['tree']}"


def hangs(page: Page, cell: str) -> Reading:
    """Open `cell` on the map by its address and give its outline as it hangs at rest."""
    page.evaluate("(cell) => { location.hash = `#cell=${cell}`; }", cell)
    web = page.locator("#web")
    expect(web, f"the map never went in to {cell}").to_have_attribute(
        "data-within", f"c:{cell}", timeout=SOON_MS
    )
    expect(web, "the map never came to rest").to_have_attribute(
        "data-state", "settled", timeout=SOON_MS
    )
    expect(page.locator("#opened"), f"{cell}'s outline never hung").to_be_visible()
    return read_block(page, "#opened")


@pytest.mark.parametrize("fleet_page", DESKS, indirect=True)
def test_a_fleets_opened_cell_holds_together_clear_of_the_foot_with_nothing_under_it(
    fleet_page: Page,
) -> None:
    for cell in OPENED:
        read = hangs(fleet_page, cell)
        assert hung_faults(read) == [], f"{cell}: {hung_faults(read)}, {fleet_picture(fleet_page)}"
    across = fleet_page.viewport_size
    lines: list[str] = fleet_page.evaluate(LINES_READ, "#asof")
    # The narrowest desk wraps the foot, so there the outline is held over a foot of two lines.
    assert across is None or across["width"] > DESKS[-1][0] or len(lines) > 1, (
        f"the foot is one line at {DESKS[-1][0]} px, so no taller foot was cleared: {lines}"
    )


def dotted(page: Page, found: str, what: str) -> tuple[list[str], list[str]]:
    """Read the run of parts at `found` as it is drawn: its lines, and each dot out of place."""
    lines: list[str] = page.evaluate(LINES_READ, found)
    read: Reading = page.evaluate(DOTS_READ, found)
    return lines, dot_faults(lines, read, what)


# The marks of an opened cell's own that the arrows reach, the ones in sight.
OWN_IN_SIGHT = """() => [...document.querySelectorAll("#cells [data-within]")]
  .map((each) => each.dataset.key.slice(2))"""


# With a cell open its neighbours are named quietly and no quiet name stands on a hair, so
# the outline was held clear of hairs in a state that draws none. The keys' own name does
# stand on one: with the pointer on each of the opened cell's own in turn.
@pytest.mark.parametrize("fleet_page", DESKS, indirect=True)
def test_the_hair_to_the_keys_own_name_runs_through_no_opened_outline(fleet_page: Page) -> None:
    page = fleet_page
    hangs(page, ASKS_AND_PLANS)
    hairs, faults = 0, []
    for cell in page.evaluate(OWN_IN_SIGHT):
        page.mouse.move(*placed(page)[cell])
        if here(page) != cell:
            # A mark under another, or under the outline, takes no pointer: the next is tried.
            continue
        read = read_block(page, "#opened")
        hairs += len(read["hairs"])
        faults += [f"the keys on {cell}, {each}" for each in hung_faults(read)]
    assert faults == [], f"{faults}, {fleet_picture(page)}"
    assert hairs > 0, f"no name stood on a hair, so none was held: {fleet_picture(page)}"


# The foot's line wraps where a window is too narrow for all it says of a fleet, and each
# line it takes starts and ends on a whole part: the dot between two parts is gone where a
# line breaks between them, and a part a narrow window leaves out leaves no dot behind. It
# takes two lines at the most beside the three words at its right, and a part that is
# pressed is whole and lies over none of them. Held at every width a desk's window is
# dragged through, from 1728 px down to 640, under which a page is a phone's, since which
# part a line breaks before changes with each few px.
NARROWED = range(DESKS[0][0], 640, -16)
# The widths a phone's window is dragged through, down to the narrowest phone's, and the
# most lines its foot takes: what it must say of trouble takes a second and a third.
PHONES = range(624, PHONE_SIZE[0] - 1, -18)
PHONE_FOOT_LINES = 3
# How many things are pressed at a desk's foot on the fleet: who needs him, its machine in
# trouble, and the three words at its right.
PRESSED = 5


@pytest.mark.parametrize("fleet_page", [DESKS[1]], indirect=True)
def test_a_fleets_foot_takes_two_lines_at_most_breaks_between_parts_and_covers_nothing_pressed(
    fleet_page: Page,
) -> None:
    wrapped = 0
    for width in NARROWED:
        fleet_page.set_viewport_size({"width": width, "height": DESKS[1][1]})
        lines, faults = dotted(fleet_page, "#asof", "the foot")
        assert faults == [], f"at {width} px: {faults}"
        assert len(lines) <= FOOT_LINES, f"at {width} px the foot takes {len(lines)} lines: {lines}"
        pressed: Reading = fleet_page.evaluate(PRESSED_READ)
        assert len(pressed["pressed"]) == PRESSED, f"at {width} px these are pressed: {pressed}"
        assert pressed_faults(pressed) == [], f"at {width} px: {pressed_faults(pressed)}"
        wrapped += len(lines) > 1
        if width == DESKS[-1][0]:
            assert len(lines) > 1, f"the foot fits one line at {width} px: {lines}"
            assert lines[1].startswith(TROUBLED), f"its second line starts inside a part: {lines}"
    assert wrapped > len(NARROWED) // 3, f"the foot wrapped at {wrapped} widths, so few were held"
    # A phone's foot leaves out the two words at its right too, and takes a third line.
    for width in PHONES:
        fleet_page.set_viewport_size({"width": width, "height": DESKS[1][1]})
        lines, faults = dotted(fleet_page, "#asof", "the foot")
        assert faults == [], f"at {width} px: {faults}"
        assert 1 < len(lines) <= PHONE_FOOT_LINES, f"at {width} px the foot takes {lines}"


# On a real fleet the foot's second line started on a dot, "· skiff-…: unreachable", and an
# opened cell's facts ended a line on one, "… context 12% of 1M ·". Held at the widest
# desk, the narrowest and a phone.
@pytest.mark.parametrize("fleet_page", [DESKS[0], DESKS[-1], PHONE_SIZE], indirect=True)
def test_the_foots_lines_and_an_opened_cells_facts_start_and_end_on_no_dot(
    fleet_page: Page,
) -> None:
    foot, faults = dotted(fleet_page, "#asof", "the foot")
    assert faults == [], f"{faults}, of {foot}"
    dots: list[Reading] = fleet_page.evaluate(DOTS_READ, "#asof")["dots"]
    hangs(fleet_page, WAITS)
    facts, faults = dotted(fleet_page, "#opened .fact", "the facts")
    assert faults == [], f"{faults}, of {facts}"
    across = fleet_page.viewport_size
    assert across is None or across["width"] > DESKS[-1][0] or len(facts) > 1, (
        f"the facts fit one line at {across}, so no line's break was held: {facts}"
    )
    assert any(dot["wide"] > 1 for dot in dots), f"the foot draws no dot between two parts: {foot}"


# Where a phone's foot says a machine in trouble: its link's box and the room the foot's
# words have, how its name is cut, and the words it says after the name.
TROUBLE_READ = """() => {
  const link = document.querySelector("#asof .trouble");
  const who = link.querySelector(".who") ?? link;
  const [box, room] = [link, document.querySelector("#asof")]
    .map((each) => each.getBoundingClientRect());
  return {
    past: Math.round((box.right - room.right) * 10) / 10,
    cut: who.scrollWidth > who.clientWidth,
    marked: getComputedStyle(who).textOverflow,
    why: link.textContent.split(": ").at(-1),
    lines: Math.round(box.height / Number.parseFloat(getComputedStyle(link).lineHeight)),
  };
}"""


# A phone's foot cut a lent machine's name of 37 characters at its side, mid-word, with
# nothing to say so, and why it was named with it.
@pytest.mark.parametrize("fleet_page", [PHONE_SIZE], indirect=True)
def test_a_phones_foot_cuts_a_long_machines_name_with_an_ellipsis_and_still_says_why(
    fleet_page: Page,
) -> None:
    said: Reading = fleet_page.evaluate(TROUBLE_READ)
    assert said["past"] <= 1, f"the machine in trouble runs {said['past']} px past the foot's room"
    assert said["cut"], f"a name of {len(TROUBLED)} characters fit a phone, so nothing was held"
    assert said["marked"] == "ellipsis", f"its name is cut with nothing to say so: {said}"
    assert (said["why"], said["lines"]) == ("unreachable", 1), f"why isn't said on its line: {said}"


def test_an_opened_cell_says_what_it_asks_whole_and_its_name_on_two_lines_at_the_most(
    fleet_page: Page,
) -> None:
    whole = {str(each["name"]): each for each in fleet()["cell"]}
    read = hangs(fleet_page, ASKS_ALONE)
    asks = whole[ASKS_ALONE]["asks"]
    assert read["says"]["words"] == asks, f"it asks {read['says']['words']}"
    assert not read["says"]["cut"], "what it asks is cut at its side"
    assert not read["says"]["clamped"], "what it asks is cut at its foot"
    # Whole and in sight: beside a name that took the line, it was set past the outline's side.
    assert read["says"]["box"][2] <= read["panel"][2] + 1, (
        f"what it asks, {read['says']['box']}, runs out of its outline, {read['panel']}"
    )
    assert read["name"]["box"][2] <= read["panel"][2] + 1, (
        f"its name, {read['name']['box']}, runs out of its outline, {read['panel']}"
    )
    assert read["name"]["words"] == fleet_names()[ASKS_ALONE], "its name isn't written whole"
    assert read["name"]["lines"] in (1, NAME_LINES), f"its name takes {read['name']['lines']} lines"


def test_a_plans_row_keeps_its_bars_and_its_count_and_a_folder_is_cut_at_its_start(
    fleet_page: Page,
) -> None:
    read = hangs(fleet_page, ASKS_AND_PLANS)
    plan, place = read["kids"][0], read["kids"][-1]
    assert plan["count"]["words"] == "plan · 19 of 19 steps", f"it counts {plan['count']}"
    assert plan["what"]["cut"], "a title of 93 characters fit a row, so nothing was held"
    assert plan["what"]["ends"] == [True, False], f"its title is cut at {plan['what']['ends']}"
    assert not plan["count"]["cut"], "its count was cut to give its title room"
    assert plan["bars"] is not None, "its bars aren't drawn"
    assert plan["bars"][2] <= plan["count"]["box"][0], "its bars lie under its count"
    assert place["folder"], f"its last row isn't its place: {place['what']['words']}"
    assert place["says"]["cut"], "a folder of 137 characters fit a row, so nothing was held"
    assert place["says"]["ends"] == [False, True], (
        f"its folder shows its ends as {place['says']['ends']}, not its last parts"
    )
    assert place["says"]["words"].endswith("as-a-gull-does"), "its folder isn't written whole"


@pytest.mark.parametrize("fleet_page", [DESKS[1]], indirect=True)
def test_an_opened_cells_facts_break_between_two_and_its_ways_out_stand_under_them(
    fleet_page: Page,
) -> None:
    read = hangs(fleet_page, WAITS)
    lines = [each["lines"] for each in read["facts"]]
    assert lines == [1, 1, 1], f"its three facts take {lines} lines, so one breaks in itself"
    assert read["fact"]["lines"] > 1, "its facts fit one line, so no break was held"
    ways = [each["words"] for each in read["ways"]]
    assert ways == ["the launcher o", "its window g", "Code c"], f"its ways out read {ways}"
    tops = {each["box"][1] for each in read["ways"]}
    assert len(tops) == 1, f"its ways out stand on {len(tops)} lines"
    assert read["waysLine"][1] >= read["fact"]["box"][3], "its ways out stand on its facts"


@pytest.mark.parametrize("fleet_page", [PHONE_SIZE], indirect=True)
def test_on_a_phone_an_opened_cell_of_a_fleet_holds_together_under_its_cell(
    fleet_page: Page,
) -> None:
    for cell in OPENED:
        read = hangs(fleet_page, cell)
        assert hung_faults(read, stacked=True) == [], f"{cell}: {hung_faults(read, stacked=True)}"
