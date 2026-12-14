"""The machines' page's list of keys is the kit's quiet sheet, read in a browser.

The kit draws the list of keys once for every redrawn page (quiet-head.css, panel.css) and
closes it at a press outside (keys.ts), so one page's list measured is every page's. This is
the machines' page as Nix builds it, served by the real local-sites server beside a stand-in
system daemon holding system.json, as reads-live-test.py serves it, with "?" pressed. What
this and keys-in-use-live-test.py, which presses, scrolls and walks the list, both read it by
is modules/local-sites/tests/keys_sheet.py.

The list must be a sheet on the page's own ground with one hairline round it, over the page
dimmed by its ground's colour; say each key and its meaning on one line, at a desk and at a
phone's width, the keys in one column as wide as the widest and each meaning wrapping under
itself; stand on the page's own column at a phone's width, the window less the page's margins,
and scroll nowhere sideways; name
itself small and soft, each group's heading a quiet label a clear step under the group
before it, none touching another; draw its way out as the Esc key in its top end corner, a
button still, named Close and a whole target, under a finger a target's size itself, and
close at a press on it; keep that key and its name in sight while its rows scroll inside it
in a window too short for them, the page behind staying where it was; and close at a press
outside the sheet but not at one on its edge, on a row, or dragged off one.

Opened, by "?" or by the head's Keys, the list itself must hold focus and ring nothing, the
sheet's own edge being its ring, until Tab reaches its first control, which is ringed as any
is; however it closes, focus must go back to what held it; and in a window too short it must
open at its top, by "?" and by a press on the head's Keys, a phone's way in. A row going
under the band its name stands on must fade into the ground over half a rem, by a soft edge
that lies on bare ground while nothing has scrolled, reaches no higher than under the list's
name, is drawn under the Esc key, takes no press, and is gone under forced colours as the
band is.
"""

from pathlib import Path
from typing import TYPE_CHECKING

import pytest
from keys_sheet import (
    HAIR,
    MEASURED,
    SHORT,
    WITHIN,
    beside_its_daemon,
    fingered,
    is_open,
    near,
    opened_at,
    same_ink,
    stands_live,
)
from live_page import LOOKS, SIZES
from playwright.sync_api import Browser, Page, expect

if TYPE_CHECKING:
    from collections.abc import Iterator

HERE = Path(__file__).parent
# The widest a sheet may be, in rem: a column of meanings about 66 characters long.
MEASURE_REM = 36
# How long a scroll the sheet handed on would take to move the page: it is watched this long
# for nothing to happen.
HANDED_ON_MS = 500
# The page's outline, which holds focus while its rows are walked, and the head's way to the
# list of keys.
OUTLINE, KEYS = "#outline", ".page-head .way-keys"
# The ways the list opens: the key, which the kit's script answers, and the head's Keys at a
# press and at Return, which the browser answers itself where it has the commands.
WAYS_IN = ["?", "a press on Keys", "Return on Keys"]
# The ways it closes, the last a press on the page dimmed beside the sheet.
WAYS_OUT = ["Escape", "?", "a press outside"]


@pytest.fixture
def served(tmp_path: Path) -> Iterator[str]:
    """Serve the page beside a stand-in system daemon holding system.json, giving its address."""
    yield from beside_its_daemon(tmp_path, "system", HERE / "system.json")


def opens_by(page: Page, way: str) -> str:
    """Open the list of keys by `way`, one of WAYS_IN, and say what held focus as it opened."""
    if way == "?":
        page.locator(OUTLINE).focus()
        page.keyboard.press("?")
        return OUTLINE
    if way == "a press on Keys":
        page.locator(KEYS).click()
    else:
        page.locator(KEYS).focus()
        page.keyboard.press("Enter")
    return KEYS


@pytest.mark.parametrize("look", LOOKS)
def test_the_list_of_keys_is_a_quiet_sheet_on_the_pages_ground_over_the_page_dimmed(
    browser: Browser, served: str, look: str
) -> None:
    with opened_at(browser, served, SIZES[-1], look) as page:
        said = page.evaluate(MEASURED)
        assert max(said["edge"]) <= 1, (
            f"the sheet's border is wider than a hairline: {said['edge']}"
        )
        assert min(said["edge"]) > 0, f"the sheet has a side with no hairline: {said['edge']}"
        assert same_ink(said["edgeInk"], said["rule"]), (
            f"the sheet's hairline is {said['edgeInk']}, not the rule's {said['rule']}"
        )
        assert near(said["corner"], said["radius"], 0), (
            f"the sheet's corners turn by {said['corner']} px, not the theme's {said['radius']}"
        )
        assert same_ink(said["ground"], said["pageGround"]), (
            f"the sheet stands on {said['ground']}, not the page's ground {said['pageGround']}"
        )
        *behind, strength = said["backdrop"]
        assert same_ink(behind, said["pageGround"][:3]), (
            f"the page is dimmed by {behind}, not by its ground's colour {said['pageGround']}"
        )
        # Between a fifth and all but a tenth of it: less dims nothing, more hides the page.
        assert 255 / 5 < strength < 255 * 9 / 10, f"the backdrop's strength is {strength} of 255"
        assert said["blur"] == "none", f"the backdrop blurs the page: {said['blur']}"
        assert said["sheet"]["width"] <= MEASURE_REM * said["rem"] + WITHIN, (
            f"the sheet is {said['sheet']['width']} px wide, past {MEASURE_REM} rem"
        )
        assert said["words"][0] == said["words"][1], f"the sheet scrolls sideways: {said['words']}"


@pytest.mark.parametrize("size", SIZES, ids=["phone", "desk"])
def test_each_key_and_its_meaning_are_one_line_in_two_columns(
    browser: Browser, served: str, size: tuple[int, int]
) -> None:
    with opened_at(browser, served, size) as page:
        said = page.evaluate(MEASURED)
        rows = said["rows"]
        assert len(rows) > 1, f"the list has {len(rows)} rows, too few to say how they stand"
        for row in rows:
            key, first = row["key"], row["lines"][0]
            assert max(key["top"], first["top"]) < min(key["bottom"], first["bottom"]), (
                f"at {size} {row['says']} and its meaning are on two lines: {key}, {first}"
            )
            under = [line for line in row["lines"] if line["left"] < key["right"]]
            assert under == [], f"at {size} the meaning of {row['says']} wraps under its key"
        column = {round(row["meaning"]["left"], 1) for row in rows}
        assert len(column) == 1, f"at {size} the meanings start on {len(column)} edges: {column}"
        widest = max(row["key"]["width"] for row in rows)
        room = rows[0]["meaning"]["left"] - rows[0]["key"]["left"]
        assert near(room, widest + said["items"]), (
            f"at {size} the keys' column and its gap take {room} px, the widest key {widest}"
        )
        faces = said["faces"]
        assert said["key"]["face"] == faces["mono"], (
            f"a key is set in {said['key']['face']}, not the theme's mono"
        )
        assert said["meaning"]["face"] == faces["serif"], (
            f"a meaning is set in {said['meaning']['face']}, not the page's serif"
        )
        assert said["key"]["px"] == said["elsewhere"]["px"], (
            f"a key in the list is {said['key']['px']} px, in the head {said['elsewhere']['px']}"
        )
        assert said["key"]["ink"] == said["elsewhere"]["ink"], (
            f"a key in the list is {said['key']['ink']}, in the head {said['elsewhere']['ink']}"
        )


def test_at_a_phones_width_the_sheet_takes_the_window_less_the_pages_margins(
    browser: Browser, served: str
) -> None:
    with opened_at(browser, served, SIZES[0]) as page:
        said = page.evaluate(MEASURED)
        wide, _ = said["window"]
        assert said["words"][1] <= said["words"][0], f"the sheet scrolls sideways: {said['words']}"
        assert said["pageWide"] <= wide, f"the page is {said['pageWide']} px wide in {wide}"
        # The page's column is the window less its margins, and less the room a browser
        # keeps for a scrollbar where it draws one, which a phone's doesn't.
        sheet, column = said["sheet"], said["column"]
        off = max(abs(sheet[side] - column[side]) for side in ("left", "right"))
        assert off <= WITHIN, (
            f"the sheet stands from {sheet['left']} to {sheet['right']} px, and the page's "
            f"column, the window less its margins, from {column['left']} to {column['right']}"
        )
        assert near(column["left"], said["inset"]), (
            f"the page's margin is {column['left']} px, not the theme's {said['inset']}"
        )


def test_the_list_names_itself_softly_and_no_heading_touches_another(
    browser: Browser, served: str
) -> None:
    with opened_at(browser, served, SIZES[-1]) as page:
        said = page.evaluate(MEASURED)
        name, headings, words = said["name"], said["headings"], said["meaning"]["px"]
        assert len(headings) > 1, f"the list has {len(headings)} groups, too few to tell apart"
        first = headings[0]
        gap = first["box"]["top"] - name["box"]["bottom"]
        assert gap >= said["rem"] / 2, (
            f"the list's name stands {gap} px over {first['says']}, touching it or nearly"
        )
        assert name["type"]["px"] < words, (
            f"the list's name is {name['type']['px']} px, a headline over words of {words}"
        )
        assert same_ink(name["type"]["ink"], said["soft"]), (
            f"the list's name is {name['type']['ink']}, not the soft ink {said['soft']}"
        )
        between = said["rows"][1]["meaning"]["top"] - said["rows"][0]["meaning"]["bottom"]
        for heading in headings:
            assert heading["type"]["px"] <= words, (
                f"{heading['says']} is {heading['type']['px']} px, over words of {words}"
            )
            assert same_ink(heading["type"]["ink"], said["soft"]), (
                f"{heading['says']} is {heading['type']['ink']}, not the soft ink {said['soft']}"
            )
            over = heading["below"] - heading["box"]["bottom"]
            assert over > 0, f"{heading['says']} touches its first row"
        for heading in headings[1:]:
            apart = heading["box"]["top"] - heading["above"]
            over = heading["below"] - heading["box"]["bottom"]
            assert apart >= max(over + WITHIN, 2 * between), (
                f"{heading['says']} stands {apart} px under the group before it, with {over} "
                f"to its own rows and {between} between two rows: no clear step"
            )


@pytest.mark.parametrize("finger", [False, True], ids=["under a pointer", "under a finger"])
def test_the_way_out_is_the_esc_key_in_the_sheets_top_end_corner_and_a_press_closes_the_list(
    browser: Browser, served: str, *, finger: bool
) -> None:
    with opened_at(browser, served, SIZES[0] if finger else SIZES[-1]) as page:
        if finger:
            fingered(page)
        said = page.evaluate(MEASURED)
        out, sheet, target = said["out"], said["sheet"], said["target"]
        close = page.locator("#keys").get_by_role("button", name="Close", exact=True)
        expect(close, "the list's way out is no button named Close").to_have_count(1)
        cap = out["cap"]
        assert cap["says"].startswith('"Esc"'), f"the way out is drawn as {cap['says']}, not Esc"
        assert out["word"] == 0, f"the way out's own word takes {out['word']} px beside its key"
        assert (out["fill"], out["edge"]) == (0, 0), (
            f"the way out is a filled or edged button: fill {out['fill']}, edge {out['edge']}"
        )
        assert 0 < cap["edge"] <= 1, f"the Esc key's edge is {cap['edge']} px, not a hairline"
        assert (cap["px"], cap["ink"]) == (said["key"]["px"], said["key"]["ink"]), (
            f"the Esc key is {cap['px']} px in {cap['ink']}, a key of the list "
            f"{said['key']['px']} px in {said['key']['ink']}"
        )
        box = out["box"]
        assert near(box["right"], sheet["right"] - said["inside"]), (
            f"the way out ends at {box['right']}, the sheet's words at "
            f"{sheet['right'] - said['inside']}"
        )
        assert 0 <= box["top"] - sheet["top"] <= said["inset"], (
            f"the way out stands {box['top'] - sheet['top']} px under the sheet's top"
        )
        assert min(box["width"], box["height"]) >= target, (
            f"the way out is {box['width']} by {box['height']} px, no whole target"
        )
        if finger:
            assert min(cap["box"]) >= target, (
                f"under a finger the Esc key is drawn {cap['box']}, smaller than a target"
            )
        close.click()
        is_open(page, "a press on the way out left the list open", still=False)


def test_the_lists_rows_scroll_inside_it_under_its_name_and_way_out_and_the_page_stays(
    browser: Browser, served: str
) -> None:
    with opened_at(browser, served, SHORT) as page:
        said = page.evaluate(MEASURED)
        _, tall = said["window"]
        sheet = said["sheet"]
        assert sheet["height"] <= tall - 2 * said["inset"] + WITHIN, (
            f"the sheet is {sheet['height']} px tall in a window of {tall} with margins of "
            f"{said['inset']}"
        )
        assert said["words"][3] > said["words"][2], "the list's rows have nowhere to scroll"
        assert said["pageTall"] > tall, "the page behind has nowhere to scroll, so nothing shows"
        # The wheel over the sheet, far past its end: what is left over must not reach the page.
        page.mouse.move(sheet["left"] + sheet["width"] / 2, sheet["top"] + sheet["height"] / 2)
        page.mouse.wheel(0, 10 * said["words"][3])
        page.wait_for_function(
            "() => { const l = document.getElementById('keys');"
            " return l.scrollTop + l.clientHeight >= l.scrollHeight - 1; }"
        )
        page.mouse.wheel(0, 10 * said["words"][3])
        page.wait_for_timeout(HANDED_ON_MS)
        end = page.evaluate(MEASURED)
        for part, was, now in (
            ("name", said["name"]["box"], end["name"]["box"]),
            ("way out", said["out"]["box"], end["out"]["box"]),
        ):
            assert abs(now["top"] - was["top"]) <= WITHIN, (
                f"the list's {part} went from {was['top']} to {now['top']} as its rows scrolled"
            )
        last = end["rows"][-1]["meaning"]
        assert last["bottom"] <= sheet["bottom"], "the list's last row can't be scrolled to"
        first = end["rows"][0]["meaning"]
        assert first["bottom"] <= end["name"]["box"]["top"], (
            "the list's first row shows through its name's line once scrolled under it"
        )
        assert end["scrolled"] == said["scrolled"], (
            f"the page behind went from {said['scrolled']} to {end['scrolled']} under the list"
        )


def test_a_press_outside_the_sheet_closes_the_list_and_a_press_on_it_does_not(
    browser: Browser, served: str
) -> None:
    with opened_at(browser, served, SIZES[-1]) as page:
        said = page.evaluate(MEASURED)
        sheet, words = said["sheet"], said["rows"][0]["meaning"]
        beside = (sheet["left"] / 2, sheet["top"] + sheet["height"] / 2)
        page.mouse.click(sheet["left"] + 3, sheet["top"] + 3)
        is_open(page, "a press on the sheet's own edge closed the list")
        page.mouse.click(words["left"] + 3, words["top"] + 3)
        is_open(page, "a press on a row's words closed the list")
        page.mouse.move(words["left"] + 3, words["top"] + 3)
        page.mouse.down()
        page.mouse.move(*beside)
        page.mouse.up()
        is_open(page, "a drag from a row's words to off the sheet closed the list")
        page.mouse.click(*beside)
        is_open(page, "a press outside the sheet left the list open", still=False)
        page.keyboard.press("?")
        is_open(page, "? didn't open the list again after a press outside closed it")
        page.keyboard.press("Escape")
        is_open(page, "Escape left the list open", still=False)


@pytest.mark.parametrize("way", WAYS_IN)
def test_opened_the_list_holds_focus_and_rings_nothing_until_tab_reaches_its_first_control(
    browser: Browser, served: str, way: str
) -> None:
    with opened_at(browser, served, SIZES[-1], first=stands_live) as page:
        holder = opens_by(page, way)
        is_open(page, f"{way} didn't open the list of keys")
        expect(
            page.locator("#keys"), f"opened by {way}, the list of keys doesn't hold focus itself"
        ).to_be_focused()
        focus = page.evaluate(MEASURED)["focus"]
        assert focus["ringed"] == [], f"opened by {way}, the list rings {focus['ringed']}"
        assert focus["sheetRing"] == 0, (
            f"opened by {way}, the sheet draws a ring of {focus['sheetRing']} px round itself"
        )
        page.keyboard.press("Tab")
        focus = page.evaluate(MEASURED)["focus"]
        assert focus["onFirst"], (
            f"Tab from the list went to {focus['holder']}, not its first control, {focus['first']}"
        )
        assert focus["ringed"] == [focus["first"]], (
            f"Tab put focus on {focus['first']} and the list rings {focus['ringed']}"
        )
        assert focus["heldRing"] > 0, f"{focus['first']} holds focus and draws no ring"
        page.keyboard.press("Escape")
        is_open(page, "Escape left the list open", still=False)
        expect(
            page.locator(holder), f"opened by {way} and closed, focus isn't back on {holder}"
        ).to_be_focused()


def test_however_the_list_closes_focus_goes_back_to_what_held_it(
    browser: Browser, served: str
) -> None:
    with opened_at(browser, served, SIZES[-1], first=stands_live) as page:
        for way in WAYS_OUT:
            holder = opens_by(page, "?")
            is_open(page, "? didn't open the list of keys")
            said = page.evaluate(MEASURED)
            assert said["focus"]["ringed"] == [], (
                f"opened to be closed by {way}, the list rings {said['focus']['ringed']}"
            )
            if way == "a press outside":
                sheet = said["sheet"]
                page.mouse.click(sheet["left"] / 2, sheet["top"] + sheet["height"] / 2)
            else:
                page.keyboard.press(way)
            is_open(page, f"{way} left the list open", still=False)
            expect(
                page.locator(holder), f"closed by {way}, focus isn't back on {holder}"
            ).to_be_focused()


@pytest.mark.parametrize("way", WAYS_IN[:2])
def test_in_a_window_too_short_the_list_opens_at_its_top(
    browser: Browser, served: str, way: str
) -> None:
    with opened_at(browser, served, SHORT, first=stands_live) as page:
        opens_by(page, way)
        is_open(page, f"{way} didn't open the list of keys")
        said = page.evaluate(MEASURED)
        assert said["words"][3] > said["words"][2], "the list's rows have nowhere to scroll"
        assert said["rowsScrolled"] == 0, (
            f"opened by {way}, the list stands {said['rowsScrolled']} px down its rows, where "
            "the browser put focus first, and not at its first key"
        )


def test_a_row_going_under_the_band_fades_into_the_ground_over_half_a_rem(
    browser: Browser, served: str
) -> None:
    with opened_at(browser, served, SHORT) as page:
        said = page.evaluate(MEASURED)
        edge, half = said["softEdge"], said["rem"] / 2
        assert edge["shadow"] is not None, (
            "the band ends at a hard line: no shadow is drawn under the way out's line"
        )
        assert same_ink(edge["ink"], said["pageGround"]), (
            f"the band's edge fades into {edge['ink']}, not the ground {said['pageGround']}"
        )
        across, down, blur, spread = edge["shadow"]
        ends = edge["bandEnds"]
        assert near(edge["cut"], half, HAIR), (
            f"the band's own ground is cut {edge['cut']} px short of its line, not half a rem, "
            f"{half}, so its edge has no room that is bare while nothing has scrolled"
        )
        assert (across, down) == (0, 0), (
            f"the edge's shadow is moved {across} px across and {down} down from its box"
        )
        assert near(edge["at"], ends - half, HAIR), (
            f"the edge's shadow stands at {edge['at']} px, not on the band's cut edge at "
            f"{ends - half}"
        )
        assert blur > 0, f"the edge's shadow is hard: its blur is {blur} px"
        assert near(blur + spread, half, HAIR), (
            f"the edge fades over {blur + spread} px, {blur} of them soft, not over half a "
            f"rem, {half}, to end where the band's line does"
        )
        assert spread >= blur, (
            f"the edge's shadow spreads {spread} px under a blur of {blur}, so the band's cut "
            "edge shows a row through it"
        )
        first = said["headings"][0]["box"]["top"]
        assert first >= ends, (
            f"the first heading stands at {first} px, inside the edge that ends at {ends}, "
            "so the edge dims it while nothing has scrolled"
        )
        reach = ends - half - (blur + spread)
        assert said["name"]["box"]["bottom"] <= reach, (
            f"the list's name ends at {said['name']['box']['bottom']} px, inside the edge's "
            f"shadow, which reaches up to {reach} px and is drawn over it"
        )
        assert edge["under"], (
            "the edge is drawn over the Esc key, whose foot stands in it under a finger"
        )
        assert edge["tall"] == 0, f"the edge is a box {edge['tall']} px tall that takes presses"
        assert said["words"][0] == said["words"][1], (
            f"the edge makes the sheet scroll sideways: {said['words']}"
        )
        page.emulate_media(forced_colors="active")
        forced = page.evaluate(MEASURED)["softEdge"]
        assert forced["shadow"] is None, (
            f"under forced colours, where no band is drawn, its edge still is: {forced['shadow']}"
        )
