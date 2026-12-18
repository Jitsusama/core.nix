"""A cell that landed work today wears a cap above its mark.

The page built by Nix, live in headless Chromium beside a stand-in node, as
map-reads-live-test.py reads it, on node.json's small realm.

Held here: that the feed home.nix declares asks the node for the newest
landings alone, cut to when and by whom, and carries them to the page, whose
mark then wears one cap for a cell that landed work today and none for one
whose last landing was yesterday; that a screen reader hears how many
changes the cell landed today, and the opened cell says when the last did;
that the canvas counts the caps, as it must where a map past 400 marks
paints them and no element is left to count;
that what landed and where never reach the page; and that the cap goes once
the node lets the landing go.
"""

import re
import time
from typing import TYPE_CHECKING

from map_live import SOON_MS, mark, said_now
from playwright.sync_api import Page, expect

if TYPE_CHECKING:
    from stand_in_daemon import StandIn

# One of node.json's cells, which TERN01 isn't the only one to be.
CELL = "TERN01"
KEY = f"{CELL}:repo#1"
# What landed and where, which the node keeps and the feed must not pass.
WHAT = "Splice the jib sheet"
WHERE = "https://example.com/kestrel/pull/1"
# How many of the newest landings the feed asks the node for.
NEWEST = 500


def land(node: StandIn, ago: float) -> None:
    """Tell the node that CELL landed a change `ago` seconds ago."""
    node.tell(
        "landing",
        changed=[
            {
                "key": KEY,
                "at": said_now(time.time() - ago),
                "address": CELL,
                "what": WHAT,
                "url": WHERE,
            }
        ],
    )


def test_a_cell_that_landed_today_wears_one_cap_said_in_words(page: Page, node: StandIn) -> None:
    capped = page.locator("#cells .mark .cap")
    expect(capped, "a cap was drawn where nothing landed").to_have_count(0, timeout=SOON_MS)
    assert node.asked["landing"].get("fields") == ["at", "address"], node.asked["landing"]
    assert node.asked["landing"].get("limit") == NEWEST, node.asked["landing"]
    land(node, ago=2 * 86_400)
    expect(mark(page, CELL), "yesterday's landing was said as today's").not_to_have_attribute(
        "aria-label", re.compile("landed"), timeout=SOON_MS
    )
    expect(capped, "yesterday's landing was capped").to_have_count(0)
    land(node, ago=1)
    expect(mark(page, CELL).locator(".cap"), "a landing today isn't one cap").to_have_count(
        1, timeout=SOON_MS
    )
    expect(capped, "a cap stood on a cell that landed nothing").to_have_count(1)
    canvas = page.locator("canvas")
    expect(canvas, "the canvas doesn't count the cap").to_have_attribute("data-caps", "1")
    expect(mark(page, CELL), "a screen reader isn't told what it landed").to_have_attribute(
        "aria-label", re.compile(", landed 1 change today$")
    )
    content = page.content()
    assert WHAT not in content, "what landed reached the page"
    assert WHERE not in content, "where it landed reached the page"
    node.tell("landing", gone=[KEY])
    expect(capped, "the cap stayed once the landing was let go").to_have_count(0, timeout=SOON_MS)
    expect(canvas, "the canvas still counts a cap let go").to_have_attribute("data-caps", "0")


def test_an_opened_cell_says_when_it_last_landed(page: Page, node: StandIn) -> None:
    land(node, ago=1)
    capped = mark(page, CELL)
    expect(capped.locator(".cap"), "the landing never reached the map").to_have_count(
        1, timeout=SOON_MS
    )
    capped.click()
    hung = page.locator("#opened")
    expect(hung, "no outline hung").to_be_visible(timeout=SOON_MS)
    expect(hung, "an opened cell doesn't say what it landed today, or when").to_contain_text(
        re.compile(r"landed 1 change today, at \d\d:\d\d")
    )
