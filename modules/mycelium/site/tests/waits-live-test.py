"""A question waiting between two cells is a ring on their line.

The page built by Nix, live in headless Chromium beside a stand-in node, as
map-reads-live-test.py reads it, on node.json's small realm.

Held here: that the feed home.nix declares carries the node's `unanswered`
kind to the page, whose canvas then paints one ring for a question one cell
put to another, and none for a hold; that a screen reader hears whom the
cell owes an answer and that the cell which asked waits on one; that the
opened cell says aside whom it owes, leading to that cell, and how long the
oldest has waited; that what the question says never reaches the page; and
that the ring goes once the node lets the question go.
"""

import re
import time
from typing import TYPE_CHECKING

from map_live import SOON_MS, mark, said_now
from playwright.sync_api import Page, expect

if TYPE_CHECKING:
    from stand_in_daemon import StandIn

# Two of node.json's cells: SKIFF1 leads, and TERN01 it started.
ASKS, OWES = "TERN01", "SKIFF1"
KEY = f"unanswered:1-{ASKS}-1"
# What the question says, which the node keeps and the feed must not pass.
WORDS = "Which knot holds the jib sheet?"


def ask(node: StandIn, intent: str = "question", ago: int = 300) -> None:
    """Tell the node that ASKS put a question, or a hold, to OWES `ago` seconds ago."""
    node.tell(
        "unanswered",
        changed=[
            {
                "key": KEY,
                "from": ASKS,
                "waiting_on": [OWES],
                "since": said_now(time.time() - ago),
                "intent": intent,
                "text": WORDS,
            }
        ],
    )


def test_a_question_waiting_is_one_ring_said_of_both_cells(page: Page, node: StandIn) -> None:
    canvas = page.locator("canvas")
    expect(canvas, "a ring was painted where no question waits").to_have_attribute(
        "data-rings", "0", timeout=SOON_MS
    )
    ask(node, intent="hold")
    expect(mark(page, OWES), "a hold was said as a question").not_to_have_attribute(
        "aria-label", re.compile("answer"), timeout=SOON_MS
    )
    expect(canvas, "a hold was ringed").to_have_attribute("data-rings", "0")
    ask(node)
    expect(canvas, "a question waiting isn't one ring").to_have_attribute(
        "data-rings", "1", timeout=SOON_MS
    )
    expect(mark(page, OWES), "a screen reader isn't told whom it owes").to_have_attribute(
        "aria-label", re.compile(", owes 1 cell an answer$")
    )
    expect(mark(page, ASKS), "a screen reader isn't told it waits").to_have_attribute(
        "aria-label", re.compile(", waits on 1 cell for one$")
    )
    assert WORDS not in page.content(), "what the question says reached the page"
    node.tell("unanswered", gone=[KEY])
    expect(canvas, "the ring stayed once the question was let go").to_have_attribute(
        "data-rings", "0", timeout=SOON_MS
    )


def test_an_opened_cell_says_aside_whom_it_owes_an_answer(page: Page, node: StandIn) -> None:
    ask(node)
    owes = mark(page, OWES)
    expect(owes, "the question never reached the map").to_have_attribute(
        "aria-label", re.compile("owes 1 cell an answer"), timeout=SOON_MS
    )
    owes.click()
    hung = page.locator("#opened")
    expect(hung, "no outline hung").to_be_visible(timeout=SOON_MS)
    owed = hung.locator(".aside.wait")
    expect(owed, "an opened cell doesn't say whom it owes").to_have_count(1)
    expect(owed, "whom it owes and since when aren't said").to_have_text(
        re.compile(r"^\s*owes an answer to .+ \u00b7 asked 5m ago\s*$")
    )
    expect(owed.locator("a"), "whom it owes doesn't lead to that cell").to_have_attribute(
        "href", f"#cell={ASKS}"
    )
