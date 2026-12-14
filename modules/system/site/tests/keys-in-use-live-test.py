"""The machines' page's list of keys in use: pressed, held and walked by Tab, in a browser.

The same page keys-live-test.py reads at rest, served the same way, with its list of keys
acted on as a reader acts on it. What both read the list by is
modules/local-sites/tests/keys_sheet.py.

The list is looked at while a hand is on the page, so the page's keys carry on under it:
a key of the page's pressed with the list up must put the list away and act, the key he
looked up; one the page doesn't answer must leave it up; "?" held down must show it once,
however long it is held, and "?" again and F1 put it away; Escape must put it away and do
nothing else, with a row open behind it still open; a press beside it must put it away and
a press on it must not; the head's Keys pressed again must put it away. The look is two keys
from anywhere: Tab with the list up must go to the look worn, which is ringed, where an
arrow wears another with the list still up and the cursor where it was; Tab from there, or
Shift and Tab, must put the list away with focus back where it was. And a browser from
before popovers, which can show no such list, must still answer the page's own keys.
"""

from pathlib import Path
from typing import TYPE_CHECKING

import pytest
from keys_sheet import (
    BEFORE_POPOVERS,
    MEASURED,
    beside_its_daemon,
    is_open,
    opened_at,
    stands_live,
)
from live_page import SIZES
from playwright.sync_api import Browser, Page, expect

if TYPE_CHECKING:
    from collections.abc import Iterator

HERE = Path(__file__).parent
# The page's outline, which holds focus while its rows are walked, the row its cursor is on,
# and the head's way to the list of keys.
OUTLINE, CURSOR, KEYS = "#outline", "#outline [role=treeitem].here", ".page-head .way-keys"
# The ways out of the look, once Tab has reached it.
WAYS_BACK = ["Tab", "Shift+Tab"]
# How many times a key held down is heard before it is let go.
HELD = 6
# Every showing and putting away of the list the page hears from here on, counted.
COUNTED = """() => {
  globalThis.toggled = 0;
  document.getElementById("keys").addEventListener("toggle", () => { globalThis.toggled += 1; });
}"""
# Two frames on, by when what a key did has been told.
SETTLED = "() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)))"


@pytest.fixture
def served(tmp_path: Path) -> Iterator[str]:
    """Serve the page beside a stand-in system daemon holding system.json, giving its address."""
    yield from beside_its_daemon(tmp_path, "system", HERE / "system.json")


@pytest.fixture
def walked(browser: Browser, served: str) -> Iterator[Page]:
    """Give a desk-sized tab on the page read live, its outline holding focus and no list up."""
    with opened_at(browser, served, SIZES[-1], first=stands_live) as page:
        page.locator(OUTLINE).focus()
        yield page


def where(page: Page) -> str:
    """Say which row the cursor is on, by its words."""
    return page.locator(CURSOR).inner_text()


def has_stepped(page: Page, start: str, why: str) -> None:
    """Expect the cursor off the row `where` said as `start`, saying `why` otherwise.

    The row's words are read as they are shown, as `where` reads them: read as the markup
    holds them they are never those `where` gave, and a cursor that stayed would pass.
    """
    expect(page.locator(CURSOR), why).not_to_have_text(start, use_inner_text=True)


def shown(page: Page) -> None:
    """Show the list of keys with "?"."""
    page.keyboard.press("?")
    is_open(page, "? didn't show the list of keys")


def test_a_key_of_the_pages_pressed_with_the_list_up_puts_it_away_and_acts(walked: Page) -> None:
    start = where(walked)
    shown(walked)
    walked.keyboard.press("j")
    is_open(walked, "j left the list of keys up", still=False)
    has_stepped(walked, start, "j under the list didn't step")
    expect(walked.locator(OUTLINE), "the outline lost focus to the list").to_be_focused()


def test_a_key_the_page_doesnt_answer_leaves_the_list_up(walked: Page) -> None:
    start = where(walked)
    shown(walked)
    for key in ["x", "Shift", "ArrowLeft"]:
        walked.keyboard.press(key)
        walked.evaluate(SETTLED)
        is_open(walked, f"{key}, which the page doesn't answer, put the list away")
    assert where(walked) == start, "a key the page doesn't answer moved the cursor"


def test_a_question_mark_held_down_shows_the_list_once(walked: Page) -> None:
    walked.evaluate(COUNTED)
    for _ in range(HELD):
        # A key pressed down while it is down is the key repeating, as one held does.
        walked.keyboard.down("?")
    walked.keyboard.up("?")
    walked.evaluate(SETTLED)
    is_open(walked, "? held down left the list of keys away")
    told = walked.evaluate("() => globalThis.toggled")
    assert told == 1, f"? held down showed and put away the list {told} times"


@pytest.mark.parametrize("key", ["?", "F1"])
def test_the_key_that_shows_the_list_puts_it_away(walked: Page, key: str) -> None:
    walked.keyboard.press(key)
    is_open(walked, f"{key} didn't show the list of keys")
    walked.keyboard.press(key)
    is_open(walked, f"{key} again left the list of keys up", still=False)
    expect(walked.locator(OUTLINE), "the outline lost focus to the list").to_be_focused()


def test_escape_with_the_list_up_puts_it_away_and_does_nothing_else(walked: Page) -> None:
    walked.keyboard.press("Enter")
    opened = walked.locator(CURSOR)
    expect(opened, "Return didn't open the row").to_have_attribute("aria-expanded", "true")
    start = where(walked)
    shown(walked)
    walked.keyboard.press("Escape")
    is_open(walked, "Escape left the list of keys up", still=False)
    walked.evaluate(SETTLED)
    expect(opened, "Escape under the list shut the row too").to_have_attribute(
        "aria-expanded", "true"
    )
    assert where(walked) == start, "Escape under the list moved the cursor"
    expect(walked.locator(OUTLINE), "the outline lost focus to the list").to_be_focused()


def test_a_press_beside_the_list_puts_it_away_and_one_on_it_doesnt(walked: Page) -> None:
    shown(walked)
    card = walked.evaluate(MEASURED)["card"]
    # On its edge, on a row and on the room round its words: each is the card.
    for across, down in [(1, 1), (card["width"] / 2, card["height"] / 3), (4, card["height"] / 2)]:
        walked.mouse.click(card["left"] + across, card["top"] + down)
        walked.evaluate(SETTLED)
        is_open(walked, f"a press on the card, {across} px in and {down} down, put it away")
    walked.mouse.click(card["left"] + card["width"] / 2, card["top"] / 4)
    is_open(walked, "a press beside the card left it up", still=False)


def test_the_heads_keys_pressed_again_puts_the_list_away(walked: Page) -> None:
    walked.locator(KEYS).click()
    is_open(walked, "a press on Keys didn't show the list")
    walked.locator(KEYS).click()
    is_open(walked, "a press on Keys with the list up left it up", still=False)
    # On the control the page's keys still answer: he pressed it to read them.
    walked.locator(KEYS).click()
    start = where(walked)
    walked.keyboard.press("j")
    is_open(walked, "j on Keys left the list of keys up", still=False)
    has_stepped(walked, start, "j pressed on Keys didn't step")


@pytest.mark.parametrize("back", WAYS_BACK)
def test_tab_reaches_the_look_worn_and_from_there_puts_the_list_away(
    walked: Page, back: str
) -> None:
    start = where(walked)
    shown(walked)
    walked.keyboard.press("Tab")
    worn = walked.locator('#keys .switch input[value="system"]')
    expect(worn, "Tab with the list up didn't reach the look worn").to_be_focused()
    said = walked.evaluate(MEASURED)
    ring = next(look["boxed"][2] for look in said["looks"] if look["worn"])
    assert ring > 0, "the look Tab reached isn't ringed"
    # Down is the cursor's key too, so only the look's taking it keeps the cursor.
    walked.keyboard.press("ArrowDown")
    expect(walked.locator("html"), "the arrow didn't wear the dark look").to_have_attribute(
        "data-theme", "dark"
    )
    is_open(walked, "an arrow on the look put the list away")
    assert where(walked) == start, "an arrow on the look moved the cursor"
    walked.keyboard.press(back)
    is_open(walked, f"{back} from the look left the list up", still=False)
    expect(walked.locator(OUTLINE), f"{back} from the look didn't put focus back").to_be_focused()


def test_a_browser_from_before_popovers_keeps_the_pages_own_keys(walked: Page) -> None:
    walked.add_init_script(BEFORE_POPOVERS)
    walked.reload()
    stands_live(walked)
    walked.locator(OUTLINE).focus()
    start = where(walked)
    # The key that would show the list is pressed first: it must do nothing, and throw nothing.
    walked.keyboard.press("?")
    walked.keyboard.press("j")
    has_stepped(walked, start, "j didn't step where no popover is known")
    is_open(walked, "a list its browser can't put away was shown", still=False)
