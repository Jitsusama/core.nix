"""A cell just made grows a bud from its mark.

The page built by Nix, live in headless Chromium beside a stand-in node, as
map-reads-live-test.py reads it, on node.json's small realm.

Held here: that none of node.json's cells, all begun long ago, wears a bud;
that a cell the node says began a minute ago grows one, its hypha and its
round tip, and a screen reader hears that it was just made; that the opened
cell says how long ago; that the canvas counts the buds, as it must where a
map past 400 marks paints them; and that the bud goes once the node says the cell
began long ago.
"""

import re
import time
from typing import TYPE_CHECKING

from map_live import SOON_MS, mark, said_now
from playwright.sync_api import Page, expect

if TYPE_CHECKING:
    from stand_in_daemon import StandIn

# One of node.json's cells, whose maker the node doesn't name, so the opened cell says when
# it began itself, where another says it beside its maker.
CELL = "SKIFF1"


def begin(node: StandIn, ago: float) -> None:
    """Tell the node that CELL began `ago` seconds ago."""
    node.tell("cell", changed=[{"key": f"cell:{CELL}", "since": said_now(time.time() - ago)}])


def test_a_cell_just_made_grows_one_bud_said_in_words_till_it_is_old(
    page: Page, node: StandIn
) -> None:
    budded = page.locator("#cells .mark .bud")
    expect(budded, "a cell begun long ago wears a bud").to_have_count(0, timeout=SOON_MS)
    begin(node, ago=60)
    on = mark(page, CELL)
    expect(on.locator(".bud"), "a cell just made isn't one bud").to_have_count(1, timeout=SOON_MS)
    expect(on.locator(".bud-tip"), "its bud has no round tip").to_have_count(1)
    expect(budded, "a bud grew on a cell not just made").to_have_count(1)
    canvas = page.locator("canvas")
    expect(canvas, "the canvas doesn't count the bud").to_have_attribute("data-buds", "1")
    expect(on, "a screen reader isn't told it was just made").to_have_attribute(
        "aria-label", re.compile(", just made")
    )
    begin(node, ago=2 * 3_600)
    expect(budded, "the bud stayed on a cell two hours old").to_have_count(0, timeout=SOON_MS)
    expect(canvas, "the canvas still counts a bud gone").to_have_attribute("data-buds", "0")


def test_an_opened_cell_says_it_was_just_made(page: Page, node: StandIn) -> None:
    begin(node, ago=60)
    budding = mark(page, CELL)
    expect(budding.locator(".bud"), "the cell's start never reached the map").to_have_count(
        1, timeout=SOON_MS
    )
    budding.click()
    hung = page.locator("#opened")
    expect(hung, "no outline hung").to_be_visible(timeout=SOON_MS)
    expect(hung, "an opened cell doesn't say it was just made, or when").to_contain_text(
        re.compile(r"just made, \dm ago")
    )
