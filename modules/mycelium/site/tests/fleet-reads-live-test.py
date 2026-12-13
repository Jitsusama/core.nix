"""The mycelium map held to a fleet's size and shape, live in a real browser.

Every case of map-reads-live-test.py reads a realm of a few cells with short
names, and the page passed them all while, on a real fleet, its list set each
name on four lines in a narrow column and an opened cell's name ran out of its
outline over rows that wrapped beside a sliver. These read the page beside a
stand-in node holding the made-up fleet fleet.ts tells: 131 cells, nearly all
named in a line of 44 to 70 characters, nine that ask in a sentence or two,
fifty machines named in 37 characters, one of them in trouble, and plans with
titles longer than a row. What stands the page up is map_live.py's, and what
each reading must hold is fleet_live.py's, and led_live.py's for an opened
cell, which say every fault they find.

Each case measures the page as it is laid out, at the windows a desk has, 1728,
1280 and 1024 px wide, and a phone's: a row of the list is one line a target
tall, cut by the layout and whole once it is open, but for what a row asks of
him, which is said to be read, on two lines at the most; an opened cell leads
with its name, what it asks and its ways out, and says the rest aside, small
and last, a name cut at a word's end, its folder under its place and each
name a press where a press lands; its outline holds its name, stands clear of
the foot and lets nothing run through anything else; a row opened low in the
window is scrolled into it whole; and no line of the foot or of an opened
cell's facts starts or ends on the dot between two of its parts, which a
screen reader is given as the eye is. The page's clock is held at the moment
the fleet is told at, so each case reads the same picture at every run.

Long because each case is one thing the page does on the one fleet, opened in
the list or on the map by the few helpers here: split by what they measure,
each file would hold a copy of those and of the cells the fleet is known by.
"""

from typing import TYPE_CHECKING

import pytest
from fleet_live import (
    ASK_LINES,
    BOX_READ,
    DOTS_READ,
    FOOT_LINES,
    LINES_READ,
    LIST_READ,
    PRESSED_READ,
    STILLED,
    Reading,
    asks_faults,
    box_faults,
    dot_faults,
    measure_faults,
    phone_faults,
    pressed_faults,
    rows_faults,
)
from led_live import PRESS_READ, cut_faults, hung_faults, led_faults, press_faults
from live_page import LOOKS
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
# The lines the first of those says aside: who it talks with, and its place.
ASIDES = ["talk", "place"]
# The windows he reads an opened cell in, and the two looks: a laptop's, the narrowest desk,
# and a phone's.
LED = [(size, look) for size in [(1280, 800), (1024, 700), PHONE_SIZE] for look in LOOKS]


# The fleet's machine in trouble, the one that isn't ready.
TROUBLED = next(str(each["name"]) for each in fleet()["machine"] if each["state"] != "ready")
# The fleet's cells that need him, each a row that asks; and the machine the first of the
# opened cells is on, whose row opens to it among cells that ask nothing.
ASKING = [str(each["name"]) for each in fleet()["cell"] if each["standing"] == "needs-you"]
ASKED_ON = next(str(each["machine"]) for each in fleet()["cell"] if each["name"] == ASKS_AND_PLANS)


@pytest.fixture
def fleet_page(
    browser: Browser, fleet_served: Served, request: pytest.FixtureRequest
) -> Iterator[Page]:
    """Hand over the map of the fleet at rest, at the size a case asks, or the widest desk's."""
    size: tuple[int, int] = getattr(request, "param", DESKS[0])
    with visiting_the_fleet(browser, fleet_served, size) as tab:
        yield tab.page


@pytest.fixture
def looked(
    browser: Browser, fleet_served: Served, request: pytest.FixtureRequest
) -> Iterator[Page]:
    """Hand over the map of the fleet at rest, at the size and in the look a case asks."""
    size, look = request.param
    with visiting_the_fleet(browser, fleet_served, size, look) as tab:
        yield tab.page


def desk(page: Page) -> bool:
    """Say whether `page`'s window is a desk's, 1024 px wide or wider."""
    across = page.viewport_size
    return across is not None and across["width"] >= DESKS[-1][0]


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
def test_a_fleets_list_reads_in_lines_each_row_a_target_tall_and_taller_only_by_what_it_asks(
    fleet_page: Page,
) -> None:
    read = listed(fleet_page)
    assert rows_faults(read) == [], f"at rest: {rows_faults(read)}"
    asked = [row["says"]["lines"] for row in read["rows"] if row["tone"] == "asks"]
    assert ASK_LINES in asked, f"no row asked in two lines, so no taller row was held: {asked}"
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
    # A name is cut at its line's end, and what a row asks at the end of its second line.
    cut = [row for row in read["rows"] if row["name"]["cut"] and row["says"]["clamped"]]
    assert cut != [], "no row of a fleet's names was too long for a window of 1024 px"
    row = cut[0]
    cell = whole[row["id"]]
    # The page holds every word and the layout hides what doesn't fit: nothing counted them.
    name = names[str(cell["name"])]
    assert row["name"]["words"] == name, f"its name was written as {row['name']['words']}"
    assert row["says"]["words"] == cell["asks"], f"it was written asking {row['says']['words']}"
    # Each cut is shown by what draws one: an ellipsis at the end of a name's one line,
    # and at the end of the last of the lines what a row asks is kept to.
    assert (row["name"]["cuts"], row["says"]["cuts"]) == ("ellipsis", f"clamp {ASK_LINES}"), (
        f"a cut is shown by {row['name']['cuts']!r} and {row['says']['cuts']!r}"
    )
    assert row["says"]["lines"] == ASK_LINES, f"it asks in {row['says']['lines']} lines at rest"
    presses(fleet_page, row["id"])
    again = read_block(fleet_page, f'#outline [data-id="{row["id"]}"]')
    assert again["name"]["words"] == name, f"opened, its name reads {again['name']['words']}"
    assert not again["name"]["cut"], "opened, its name is cut at its side still"
    assert not again["name"]["clamped"], "opened, its name is cut at its foot"
    assert again["says"] is None, "opened, what it asks stands beside its name still"
    asked = again["ask"]
    assert asked is not None, "opened, it asks nothing under its name"
    assert asked["words"] == cell["asks"], f"opened, it asks {asked['words']}"
    assert not asked["cut"], "opened, what it asks is cut at its side"
    assert not asked["clamped"], "opened, what it asks is cut at its foot still"
    assert asked["lines"] >= ASK_LINES, f"it asks in {asked['lines']} line, so none was cut"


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
    inside = read_block(fleet_page, f'#outline [data-id="c:{ASKS_AND_PLANS}"]')
    assert len(inside["kids"]) == 1, f"it opened to {len(inside['kids'])} rows, not its plan's"
    assert [each["kind"] for each in inside["asides"]] == ASIDES, (
        f"it says aside {[each['kind'] for each in inside['asides']]}"
    )
    faults = box_faults(inside) + led_faults(inside)
    assert faults == [], f"{faults}"
    left, _, right, _ = read["tree"]
    assert left <= inside["panel"][0], f"its block starts at {inside['panel'][0]}, off the list"
    assert inside["panel"][2] <= right + 1, f"its block runs past the list, {read['tree']}"


def opened_in(page: Page, cell: str, *, on_the_map: bool) -> Reading:
    """Open `cell` on the map, or its row in the list, and give it as it is laid out."""
    if on_the_map:
        return hangs(page, cell)
    listed(page)
    presses(page, f"c:{cell}")
    return read_block(page, f'#outline [data-id="c:{cell}"]')


# What he read on his fleet, a cell open in the list at 1260 px: its title wrapped in a third
# of its row beside empty ground; what it asked of him the smallest words there, in italic;
# and under them, as large as the title, a cell it talks with, how many more, its repository
# with its whole folder in the mono, and two wrapped mono lines of facts, its ways out last.
# Held in both places a cell opens, the list and the map, at a laptop's window, the
# narrowest desk's and a phone's, in both looks.
@pytest.mark.parametrize("looked", LED, indirect=True)
@pytest.mark.parametrize("on_the_map", [False, True], ids=["in the list", "on the map"])
def test_an_opened_cell_leads_with_its_name_what_it_asks_and_its_ways_out_the_rest_aside(
    looked: Page, *, on_the_map: bool
) -> None:
    whole = {str(each["name"]): each for each in fleet()["cell"]}
    read = opened_in(looked, ASKS_AND_PLANS, on_the_map=on_the_map)
    faults = led_faults(read, desk=desk(looked))
    assert faults == [], f"{faults}"
    name, asked = read["name"], read["ask"]
    assert name["words"] == fleet_names()[ASKS_AND_PLANS], f"its name reads {name['words']}"
    across = read["panel"][2] - read["panel"][0]
    assert name["box"][2] - name["box"][0] > across / 2, (
        f"a name of {len(name['words'])} characters has {name['box']} of a cell {read['panel']}"
    )
    assert asked is not None, "it asks nothing under its name"
    assert asked["words"] == whole[ASKS_AND_PLANS]["asks"], f"it asks {asked['words']}"
    assert asked["ink"] == read["set"]["asks"], (
        f"what it asks is drawn in {asked['ink']}, not the ink of who must act, "
        f"{read['set']['asks']}"
    )
    assert asked["since"] is not None, "it doesn't say since when"
    assert asked["since"]["words"].startswith("since "), f"since when reads {asked['since']}"
    assert [each["kind"] for each in read["asides"]] == ASIDES, f"aside: {read['asides']}"
    talk, place = read["asides"]
    assert len(talk["names"]) > 1, f"it names {len(talk['names'])} of those it talks with"
    assert " more" in talk["said"]["words"], f"it counts no more: {talk['said']['words']}"
    # Its folder is the line under its place, which resting on the place says too. It is
    # longer than any line here, so it is cut, and at its start: its end is what tells.
    assert place["said"]["words"] == "harbour · a-heron-reads-the-tide-tables-as-a-gull-does-1"
    folder = place["folder"]
    assert folder is not None, "its folder is said only to a pointer at rest on its place"
    cwd = str(whole[ASKS_AND_PLANS]["cwd"])
    assert folder["words"] == cwd.replace("/home/tester", "~"), f"its folder reads {folder}"
    assert place["names"][0]["title"] == folder["words"], f"{place['names'][0]}"
    assert (folder["cut"], folder["ends"]) == (True, [False, True]), (
        f"a folder of {len(folder['words'])} characters is cut: {folder['cut']}, its ends "
        f"drawn as {folder['ends']}"
    )
    # Since when is said once, with what it asks, and by no line under it.
    clock = asked["since"]["words"].removeprefix("since ")
    assert read["said"].count(clock) == 1, f"{clock} is said twice: {read['said']}"


# Tab meets an opened cell's parts as the eye does: its ways out, each by its key, then the
# names said aside, by what each line is of.
TABBED = """() => {
  const on = document.activeElement;
  return on.dataset.way ?? on.closest(".aside")?.classList[1] ?? on.id;
}"""


@pytest.mark.parametrize("fleet_page", [(1280, 800), (1024, 700), PHONE_SIZE], indirect=True)
def test_tab_reaches_an_opened_cells_ways_out_before_what_is_said_aside(fleet_page: Page) -> None:
    listed(fleet_page)
    presses(fleet_page, f"c:{ASKS_AND_PLANS}")
    fleet_page.locator("#outline").focus()
    reached: list[str] = []
    for _ in range(6):
        fleet_page.keyboard.press("Tab")
        reached.append(fleet_page.evaluate(TABBED))
    assert reached == ["o", "g", "c", "talk", "talk", "place"], f"Tab stopped at {reached}"


@pytest.mark.parametrize("looked", LED, indirect=True)
def test_an_opened_cell_that_asks_nothing_has_no_line_for_it_and_no_room_for_one(
    looked: Page,
) -> None:
    read = hangs(looked, WAITS)
    assert read["ask"] is None, f"a cell that waits was given a line to ask in: {read['ask']}"
    head, first = read["parts"][:2]
    assert first["kind"] == "ways", f"under its name comes {first['kind']}"
    gap = first["box"][1] - head["box"][3]
    assert gap <= read["rem"] / 4 + 1, f"its ways out stand {gap} px under its name"
    # How it stands is a quiet line over its facts, since it has no line under its name.
    assert read["stands"]["words"].startswith("waiting since "), f"{read['stands']}"
    assert led_faults(read, desk=desk(looked)) == [], f"{led_faults(read, desk=desk(looked))}"


@pytest.mark.parametrize("looked", LED, indirect=True)
def test_a_row_at_rest_that_asks_says_it_at_the_reading_size_upright_on_two_lines_at_the_most(
    looked: Page,
) -> None:
    read = listed(looked)
    rows = read["rows"]
    asking = [row for row in rows if row["tone"] == "asks"]
    quiet = next(row for row in rows if row["tone"] == "" and row["says"]["words"])
    assert sorted(row["id"] for row in asking) == sorted(f"c:{cell}" for cell in ASKING), (
        f"the rows that ask are {[row['id'] for row in asking]}, not the cells that need him"
    )
    faults = [fault for row in rows for fault in asks_faults(row, read["set"])]
    assert faults == [], f"{faults}"
    for row in asking:
        says, name = row["says"], row["name"]
        assert says["ink"] == read["set"]["asks"], (
            f"{row['id']} asks in {says['ink']}, not the ink of who must act"
        )
        assert name["lines"] == 1, f"{row['id']}: its name takes {name['lines']} lines"
        # At a desk the name keeps its column, and what it asks takes the room to its right.
        beside = says["box"][0] >= name["box"][2] - 1 and says["box"][1] < name["box"][3]
        under = says["box"][1] >= name["box"][3] - 1
        assert beside if desk(looked) else under, f"{row['id']}: {name['box']}, {says['box']}"
    assert any(row["says"]["lines"] == ASK_LINES for row in asking), "none asked in two lines"
    # A quiet row's note stays small and said aside.
    assert quiet["says"]["px"] < asking[0]["says"]["px"], (
        f"a quiet note is {quiet['says']['px']} px"
    )
    assert not quiet["says"]["upright"], "a quiet note is set upright"


def fingered(page: Page) -> None:
    """Have `page` answer as it does under a finger: its pointer coarse, as a phone's is."""
    touch = {"enabled": True, "maxTouchPoints": 1}
    page.context.new_cdp_session(page).send("Emulation.setTouchEmulationEnabled", touch)
    coarse = page.evaluate("() => matchMedia('(pointer: coarse)').matches")
    assert coarse, "the browser's pointer stayed fine, so no finger was held"


# A name said aside took its press on a box a target tall laid behind its own line and the
# lines beside it, where no press reached it: a finger landed only on its 19 px of words.
# Held by pressing: at a phone's size and a laptop's, under a finger, where each name takes
# a whole target and the lines stand apart for it, and under a pointer, where a name's
# press is its line's own box and nothing is spaced out; in the list and on the map, where
# a cell a cell made says three lines aside.
@pytest.mark.parametrize("fleet_page", [PHONE_SIZE, DESKS[1]], indirect=True)
@pytest.mark.parametrize("coarse", [True, False], ids=["under a finger", "under a pointer"])
@pytest.mark.parametrize("on_the_map", [False, True], ids=["in the list", "on the map"])
def test_a_name_said_aside_takes_a_press_where_a_press_lands_and_shares_it_with_no_other(
    fleet_page: Page, *, coarse: bool, on_the_map: bool
) -> None:
    page = fleet_page
    if coarse:
        fingered(page)
    if not on_the_map:
        listed(page)
    pressed = 0
    for cell in [ASKS_AND_PLANS, MADE] if on_the_map else [ASKS_AND_PLANS]:
        if on_the_map:
            hangs(page, cell)
        else:
            presses(page, f"c:{cell}")
            page.evaluate(STILLED)
        found = "#opened" if on_the_map else f'#outline [data-id="c:{cell}"]'
        read: Reading = page.evaluate(PRESS_READ, found)
        assert read["coarse"] == coarse, f"the page reads its pointer as coarse: {read['coarse']}"
        assert press_faults(read) == [], f"{cell}: {press_faults(read)}"
        pressed += len(read["names"])
    assert pressed > 1, f"{pressed} name was pressed, so no two were held apart"
    # Under a pointer nothing is spaced out: two lines said aside stand a row apart.
    block = read_block(page, "#opened" if on_the_map else f'#outline [data-id="c:{cell}"]')
    tops = [line["box"][1] for line in block["asides"]]
    pitch = block["set"]["target" if coarse else "row"]
    assert len(tops) > 1, f"it says {len(tops)} line aside, so no pitch was held"
    assert tops[1] - tops[0] >= pitch - 1, f"two lines stand {tops[1] - tops[0]} px apart"
    if not coarse and desk(page):
        assert tops[1] - tops[0] <= pitch + 1, (
            f"under a pointer two lines stand {tops[1] - tops[0]} px apart, not a row's {pitch}"
        )


# A cell's row inside an opened machine said what it asks in the soft ink every row inside
# says its phrase in, so the one row there that needs him read as the quietest.
@pytest.mark.parametrize("fleet_page", [DESKS[1], PHONE_SIZE], indirect=True)
def test_a_cells_row_inside_an_opened_machine_asks_in_the_ink_of_who_must_act(
    fleet_page: Page,
) -> None:
    page = fleet_page
    page.evaluate("(machine) => { location.hash = `#machine=${machine}`; }", ASKED_ON)
    row = page.locator(f'#outline [role=treeitem][data-id="m:{ASKED_ON}"]')
    expect(row, f"{ASKED_ON}'s row never opened").to_have_attribute(
        "aria-expanded", "true", timeout=SOON_MS
    )
    read = read_list(page)
    inside = [each for each in read["rows"] if each["id"].startswith(f"m:{ASKED_ON}/")]
    asking = [each for each in inside if each["tone"] == "asks"]
    assert [each["id"] for each in asking] == [f"m:{ASKED_ON}/c:{ASKS_AND_PLANS}"], (
        f"of its cells these ask: {[each['id'] for each in asking]}, of {len(inside)}"
    )
    faults = [fault for each in asking for fault in asks_faults(each, read["set"])]
    assert faults == [], f"{faults}"
    quiet = [each["says"] for each in inside if each["tone"] == "" and each["says"]["words"]]
    assert quiet != [], "none of its cells says a quiet note, so none was told from one that asks"
    loud = [each["words"] for each in quiet if each["ink"] != read["set"]["soft"]]
    assert loud == [], f"a quiet note inside it left the soft ink: {loud}"
    # The rows of the list's own that ask step back for the open one, and still read.
    back = [
        fault
        for each in read["rows"]
        for fault in asks_faults(each, read["set"], back=True)
        if each["level"] == 1 and not each["open"]
    ]
    assert back == [], f"{back}"


# Where an opened row's line stands and where the last line of what it holds ends, once the
# window has come to rest: no scroll for four frames on end, the page's own scroll being
# eased over more than one.
ARRIVED = """(found) => new Promise((done) => {
  const row = document.querySelector(found);
  const rest = (was, frames) => requestAnimationFrame(() => {
    if (scrollY !== was || frames < 4) {
      rest(scrollY, scrollY === was ? frames + 1 : 0);
      return;
    }
    const block = row.querySelector(":scope > [role=group]");
    done({
      line: row.firstElementChild.getBoundingClientRect().top,
      last: block.lastElementChild.getBoundingClientRect().bottom,
      words: block.lastElementChild.textContent,
      window: innerHeight,
      scrolled: scrollY,
    });
  });
  rest(scrollY, 0);
})"""


# An opened cell's ways out come before all it holds, and the window was scrolled to them
# and no further, so a row opened low in the window showed two lines of itself.
@pytest.mark.parametrize("fleet_page", [DESKS[1], DESKS[-1]], indirect=True)
def test_a_row_opened_low_in_the_window_is_scrolled_into_it_whole(fleet_page: Page) -> None:
    page = fleet_page
    read = listed(page)
    across = page.viewport_size
    assert across is not None, "the window has no size"
    # The last cell's row whose line stands whole in the window: what it opens to runs on
    # under the window's foot.
    low = [
        row["id"]
        for row in read["rows"]
        if row["id"].startswith("c:") and row["box"][3] <= across["height"]
    ][-1]
    presses(page, low)
    page.evaluate(STILLED)
    arrived: Reading = page.evaluate(ARRIVED, f'#outline [data-id="{low}"]')
    assert arrived["last"] <= arrived["window"] + 1, (
        f'{low}: its last line, "{arrived["words"]}", ends {arrived["last"]} px down a window '
        f"{arrived['window']} px tall, having scrolled {arrived['scrolled']} px"
    )
    assert arrived["line"] >= -1, f"{low}: its own line was scrolled out, to {arrived['line']} px"
    assert arrived["scrolled"] > 0, f"{low} opened whole with nothing scrolled, so none was held"


# The dot between two facts, and between two parts of the foot's line, was hidden from a
# screen reader, space and all, so two facts were read out as one word: "context 13% of
# 1M709 turns". Read as the browser's own accessibility tree names them.
def test_a_screen_reader_is_given_the_dot_between_two_facts_and_between_two_parts_of_the_foot(
    fleet_page: Page,
) -> None:
    page = fleet_page
    read = hangs(page, WAITS)
    facts = [each["words"] for each in read["facts"]]
    assert len(facts) > 1, f"it has {facts} for facts, so no dot stands between two"
    heard = page.locator("#opened .fact:not(.stands)").aria_snapshot()
    # Each fact after the first says its dot, so the facts a space apart are the line.
    assert " ".join(facts) in heard, f"its facts are read out as: {heard}"
    assert " · " in heard, f"no dot is read between two facts: {heard}"
    parts: list[str] = page.locator("#asof .part").all_text_contents()
    foot = page.locator("#asof").aria_snapshot()
    assert f"{parts[0]} {parts[1]}" in foot, f"the foot's line is read out as: {foot}"
    assert parts[1].startswith("· "), f"the foot's second part says no dot: {parts}"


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
    facts, faults = dotted(fleet_page, "#opened .fact:not(.stands)", "the facts")
    assert faults == [], f"{faults}, of {facts}"
    across = fleet_page.viewport_size
    # A desk's facts are one line, small and said aside, so a phone's alone hold a break.
    assert across is None or across["width"] >= DESKS[-1][0] or len(facts) > 1, (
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


def test_an_opened_cell_says_what_it_asks_whole_and_its_name_whole(fleet_page: Page) -> None:
    whole = {str(each["name"]): each for each in fleet()["cell"]}
    read = hangs(fleet_page, ASKS_ALONE)
    asks = whole[ASKS_ALONE]["asks"]
    asked = read["ask"]
    assert asked is not None, "it asks nothing under its name"
    assert asked["words"] == asks, f"it asks {asked['words']}"
    assert not asked["cut"], "what it asks is cut at its side"
    assert not asked["clamped"], "what it asks is cut at its foot"
    # Whole and in sight: beside a name that took the line, it was set past the outline's side.
    assert asked["box"][2] <= read["panel"][2] + 1, (
        f"what it asks, {asked['box']}, runs out of its outline, {read['panel']}"
    )
    assert read["name"]["box"][2] <= read["panel"][2] + 1, (
        f"its name, {read['name']['box']}, runs out of its outline, {read['panel']}"
    )
    assert read["name"]["words"] == fleet_names()[ASKS_ALONE], "its name isn't written whole"
    assert not read["name"]["cut"], "its name is cut at its side"
    assert not read["name"]["clamped"], "its name is cut at its foot"


def test_a_plans_row_keeps_its_bars_and_its_count_and_its_title_is_cut_at_its_end(
    fleet_page: Page,
) -> None:
    read = hangs(fleet_page, ASKS_AND_PLANS)
    plan = read["kids"][0]
    assert plan["count"]["words"] == "plan · 19 of 19 steps", f"it counts {plan['count']}"
    assert plan["what"]["cut"], "a title of 93 characters fit a row, so nothing was held"
    assert plan["what"]["ends"] == [True, False], f"its title is cut at {plan['what']['ends']}"
    assert not plan["count"]["cut"], "its count was cut to give its title room"
    assert plan["bars"] is not None, "its bars aren't drawn"
    assert plan["bars"][2] <= plan["count"]["box"][0], "its bars lie under its count"
    # Each of the two it talks with most is said in its first words, cut at a word's end and
    # whole where it is rested on, so both stand on the line with how many more they are.
    assert [each["kind"] for each in read["asides"]] == ASIDES, f"aside: {read['asides']}"
    talk = read["asides"][0]
    said = [(each["words"].removesuffix("..."), each["title"] or "") for each in talk["names"]]
    cut = [whole.startswith(f"{words} ") for words, whole in said]
    assert all(cut), f"two names of 44 characters or more are said as {talk['names']}"
    # And the line cuts neither again, at a desk: each shows every word it says, whole.
    faults = [fault for each in talk["names"] for fault in cut_faults(each)]
    assert faults == [], f"{faults}"
    shown = [(each["shown"], len(each["boxed"])) for each in talk["names"]]
    assert all(0 < some == every for some, every in shown), (
        f"of the words they say these are drawn whole: {shown}"
    )
    assert talk["said"]["words"].endswith(" notes this hour"), f"{talk['said']['words']}"
    assert talk["said"]["lines"] == 1, f"its talk takes {talk['said']['lines']} lines"


@pytest.mark.parametrize("fleet_page", [DESKS[1]], indirect=True)
def test_an_opened_cells_ways_out_stand_on_one_line_over_its_facts_on_one(
    fleet_page: Page,
) -> None:
    read = hangs(fleet_page, WAITS)
    facts = [each["words"] for each in read["facts"]]
    assert len(facts) == len(["context", "turns"]), f"its facts read {facts}"
    assert read["fact"]["lines"] == 1, f"a desk's facts take {read['fact']['lines']} lines"
    ways = [each["words"] for each in read["ways"]]
    assert ways == ["the launcher o", "its window g", "Code c"], f"its ways out read {ways}"
    tops = {each["box"][1] for each in read["ways"]}
    assert len(tops) == 1, f"its ways out stand on {len(tops)} lines"
    assert read["waysLine"][3] <= read["fact"]["box"][1] + 1, "its facts stand on its ways out"


# An opened cell's facts ended a line on a dot, "context 12% of 1M ·", with the last fact
# under it. Held at every width from a phone's to the narrowest desk's, since which fact a
# line breaks before changes with each few px: the line breaks between two facts and inside
# none, and none starts or ends on the dot between two.
FACTS_NARROWED = range(PHONE_SIZE[0], DESKS[-1][0] + 1, 23)


@pytest.mark.parametrize("fleet_page", [PHONE_SIZE], indirect=True)
def test_an_opened_cells_facts_break_between_two_and_no_line_starts_or_ends_on_a_dot(
    fleet_page: Page,
) -> None:
    listed(fleet_page)
    presses(fleet_page, f"c:{ASKS_ALONE}")
    found = f'#outline [data-id="c:{ASKS_ALONE}"]'
    broke = 0
    for width in FACTS_NARROWED:
        fleet_page.set_viewport_size({"width": width, "height": PHONE_SIZE[1]})
        read = read_block(fleet_page, found)
        facts = [each["words"] for each in read["facts"]]
        assert len(facts) > 1, f"it has {facts} for facts, so no dot stands between two"
        lines: list[str] = fleet_page.evaluate(LINES_READ, f"{found} .fact:not(.stands)")
        drawn: Reading = fleet_page.evaluate(DOTS_READ, f"{found} .fact:not(.stands)")
        dots: list[Reading] = drawn["dots"]
        faults = dot_faults(lines, drawn, "the facts")
        assert faults == [], f"at {width} px: {faults}, of {lines}"
        within = [each["words"] for each in read["facts"] if each["lines"] != 1]
        assert within == [], f"at {width} px a line breaks inside {within}"
        assert len(dots) == len(facts) - 1, f"at {width} px it has {len(dots)} dots for {facts}"
        broke += len(lines) > 1
    assert broke > 0, "its facts fit one line at every width, so no break was held"
    assert broke < len(FACTS_NARROWED), "and broke at every width, so no dot was held drawn"


@pytest.mark.parametrize("fleet_page", [PHONE_SIZE], indirect=True)
def test_on_a_phone_an_opened_cell_of_a_fleet_holds_together_under_its_cell(
    fleet_page: Page,
) -> None:
    for cell in OPENED:
        read = hangs(fleet_page, cell)
        assert hung_faults(read, stacked=True) == [], f"{cell}: {hung_faults(read, stacked=True)}"
