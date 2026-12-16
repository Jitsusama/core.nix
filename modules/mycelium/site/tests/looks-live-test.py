"""The map shows his looks: each that waits, under the cell that pointed him at it.

The page built by Nix, live in headless Chromium beside a stand-in node, as
map-reads-live-test.py reads it, on node.json's small realm, and beside a stand-in to-do
daemon that holds his look list, through a server whose to-do feed is the one home.nix
declares for a machine in a realm (TO_DO_KINDS): the look kind, each look's file whole.

Held here: that the foot counts the looks that wait and leads to the first cell that holds
one; that the cell opens to its look as a row of words, its title and what it says happened,
before what it keeps; that nothing on the page leads where the look does, since only his
launcher opens one; and that a look he has opened leaves the cell and the foot with nothing
told but the daemon's own word.
"""

from typing import TYPE_CHECKING

import pytest
from map_live import SOON_MS, TO_DO, at_rest, foot, home, serve, visiting
from playwright.sync_api import Browser, Page, expect
from stand_in_daemon import StandIn

if TYPE_CHECKING:
    from collections.abc import Iterator
    from pathlib import Path

# A session of node.json's realm, and where the look it pointed him at leads.
CELL = "TERN02"
TARGET = "https://example.test/pulls/7"


def look(state: str) -> dict[str, object]:
    """Give the one look the cell pointed him at, as the to-do daemon says it while `state`."""
    file = {
        "v": 1,
        "id": "a1",
        "kind": "pr",
        "title": "The Mainsail's Seam Is Mended",
        "target": TARGET,
        "state": state,
        "quest": f"QEST-20261102-{CELL}",
        "happened": "The seam holds under a full reef.",
        "why": "It tore twice last week.",
    }
    return {"key": "look:a1", "kind": "look", "look": file}


@pytest.fixture
def lists(tmp_path: Path) -> Iterator[StandIn]:
    """Stand in for the to-do daemon, holding one look that waits, where the feed reads it."""
    stand_in = StandIn(tmp_path / TO_DO, "to-do", {"look": [look("waiting")]}).start()
    yield stand_in
    stand_in.leave()


@pytest.fixture
def looking(browser: Browser, node: StandIn, lists: StandIn) -> Iterator[Page]:
    """Open the map beside the node and his look list, drawn and at rest."""
    for served in serve(lists.path.parent, node):
        with visiting(browser, home(served)) as tab:
            at_rest(tab.page)
            yield tab.page


def test_the_foot_counts_a_look_that_waits_and_leads_to_the_cell_that_opens_to_it(
    looking: Page,
) -> None:
    leads = foot(looking).locator("a.looks")
    expect(leads, "the foot never counted his look").to_have_text("1 look waits", timeout=SOON_MS)
    leads.click()
    hung = looking.locator("#opened")
    expect(hung, "the foot's link opened no cell").to_be_visible(timeout=SOON_MS)
    assert looking.url.endswith(f"#cell={CELL}"), f"the link led to {looking.url}"
    row = hung.locator(".kid.look")
    expect(row, "the cell doesn't open to its one look").to_have_count(1)
    expect(row.locator(".what"), "the look isn't named by its title").to_have_text(
        "The Mainsail's Seam Is Mended"
    )
    expect(row.locator(".says"), "the look doesn't say what happened").to_have_text(
        "The seam holds under a full reef."
    )
    first = hung.locator(".kid").first.get_attribute("class")
    assert first == "kid look", f"the look stands under a row that is `{first}`"
    assert row.evaluate("row => row.tagName") == "P", "a look's row is something to press"
    away = looking.locator(f'[href*="{TARGET}"], [src*="{TARGET}"]').count()
    assert away == 0, f"{away} things on the page lead where the look does"


def test_a_look_he_opened_leaves_its_cell_and_the_foot(looking: Page, lists: StandIn) -> None:
    leads = foot(looking).locator("a.looks")
    expect(leads, "the foot never counted his look").to_have_count(1, timeout=SOON_MS)
    leads.click()
    row = looking.locator("#opened .kid.look")
    expect(row, "the cell doesn't open to its one look").to_have_count(1, timeout=SOON_MS)
    lists.tell("look", changed=[look("opened")])
    expect(row, "a look he opened still stands in its cell").to_have_count(0, timeout=SOON_MS)
    expect(leads, "the foot still counts a look he opened").to_have_count(0)
