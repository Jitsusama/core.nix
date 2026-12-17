"""A cell overloaded wears ember chevrons on the ties that put it there.

The page built by Nix, live in headless Chromium beside a stand-in node, as
map-reads-live-test.py reads it, on node.json's small realm.

Held here: that none of node.json's cells, each sent a few messages this
hour, is read as overloaded; that once the node's ties say five cells sent
one cell fifteen messages each this hour, the canvas paints two chevrons on
each of those ties, a screen reader hears that the cell is overloaded and by
how much, and the opened cell says the same; and that the chevrons go once
the ties say the hour has quietened.
"""

import re
import time
from typing import TYPE_CHECKING

from map_live import SOON_MS, mark
from playwright.sync_api import Page, expect

if TYPE_CHECKING:
    from stand_in_daemon import StandIn

# One of node.json's cells, and five it is tied to, each key in the node's order of its ends.
CELL = "SKIFF1"
SENDERS = ("TERN01", "TERN02", "GULL01", "HERON1", "HERON2")
# What each of SENDERS sends CELL this hour, and what CELL sends each back.
SENT, BACK = 15, 1
OVERLOADED = ", overloaded by 75 messages from 5 cells this hour"


def hour(node: StandIn, sent: int, back: int) -> None:
    """Tell the node what each of SENDERS sent CELL this hour, and CELL each of them."""
    heard = int(time.time() * 1_000)

    def tie(other: str) -> dict[str, object]:
        first = min(CELL, other)
        counts = [back, sent] if first == CELL else [sent, back]
        key = f"tie:{first}~{max(CELL, other)}"
        return {"key": key, "heard": heard, "hour": counts, "today": counts, "strength": 2}

    node.tell("tie", changed=[tie(other) for other in SENDERS])


def test_a_cell_overloaded_wears_chevrons_said_in_words_till_it_quietens(
    page: Page, node: StandIn
) -> None:
    canvas = page.locator("canvas")
    expect(canvas, "a cell sent a few messages was read as overloaded").to_have_attribute(
        "data-barbs", "0", timeout=SOON_MS
    )
    hour(node, SENT, BACK)
    on = mark(page, CELL)
    expect(on, "a screen reader isn't told the cell is overloaded").to_have_attribute(
        "aria-label", re.compile(OVERLOADED), timeout=SOON_MS
    )
    expect(canvas, "a tie into the cell has no chevrons").not_to_have_attribute("data-barbs", "0")
    on.click()
    hung = page.locator("#opened")
    expect(hung, "no outline hung").to_be_visible(timeout=SOON_MS)
    expect(hung, "an opened cell doesn't say it is overloaded").to_contain_text(OVERLOADED[2:])
    hour(node, 0, 0)
    expect(canvas, "the chevrons stayed once the hour quietened").to_have_attribute(
        "data-barbs", "0", timeout=SOON_MS
    )
    expect(on, "the cell is still said overloaded").not_to_have_attribute(
        "aria-label", re.compile("overloaded")
    )
