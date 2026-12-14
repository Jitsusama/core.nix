"""A receptor's words say who listens.

The page built by Nix, live in headless Chromium beside a stand-in node, as
map-reads-live-test.py reads it, on node.json's small realm.

Held here: that under a receptor's name the map says how many cells listen to it, and
those it fed in the last ten minutes as talk is said, never that it talks with cells that
only listen; that a screen reader hears the same of its mark; and that an opened receptor
says who listens aside, in one quiet line under the cells it fed, two by name, each
leading to its cell, and the rest counted.
"""

import re
from typing import TYPE_CHECKING

from map_live import RECEPTOR, SOON_MS, feeding, mark
from playwright.sync_api import Page, expect

if TYPE_CHECKING:
    from stand_in_daemon import StandIn

# node.json's realm: three of its cells, in the order the node tells them.
LISTENERS = ["SKIFF1", "TERN01", "TERN02"]

# The ink a line said aside leads with, beside the ink of the line of facts under it and
# of the opened receptor's own name.
INKS = """() => {
  const ink = (found) => getComputedStyle(document.querySelector(`#opened ${found}`)).color;
  return { lead: ink(".aside.heard i"), facts: ink(".fact"), name: ink(".name") };
}"""


def listen(node: StandIn, *cells: str) -> None:
    """Tell the node that each of `cells` joined the network node.json's receptor speaks on."""
    for cell in cells:
        node.tell("cell", changed=[{"key": f"cell:{cell}", "networks": ["outside.calls"]}])


def test_under_a_receptors_name_the_map_says_who_listens_and_whom_it_fed_as_talk(
    page: Page, node: StandIn
) -> None:
    receptor = mark(page, RECEPTOR)
    under = page.locator("#names text.sub")
    receptor.hover()
    expect(under, "a receptor no cell listens to says it talks").to_have_text(
        re.compile("^no cell listens \u00b7 "), timeout=SOON_MS
    )
    listen(node, *LISTENERS[:2])
    expect(under, "cells that only listen are said to talk").to_have_text(
        re.compile("^2 cells listen \u00b7 "), timeout=SOON_MS
    )
    expect(receptor, "a screen reader hears no one listening").to_have_attribute(
        "aria-label", "Calls, a receptor, 2 cells listen"
    )
    node.tell("fed", changed=[feeding(LISTENERS[0])])
    expect(under, "a feeding is not said as talk after who listens").to_have_text(
        "2 cells listen \u00b7 talks with 1 cell", timeout=SOON_MS
    )
    expect(receptor, "a screen reader hears no feeding").to_have_attribute(
        "aria-label", "Calls, a receptor, 2 cells listen, talks with 1 cell"
    )


def test_an_opened_receptor_says_aside_who_listens_quietly_under_the_cells_it_fed(
    page: Page, node: StandIn
) -> None:
    listen(node, *LISTENERS)
    node.tell("fed", changed=[feeding(LISTENERS[2])])
    receptor = mark(page, RECEPTOR)
    expect(receptor, "the receptor never heard who listens").to_have_attribute(
        "aria-label", "Calls, a receptor, 3 cells listen, talks with 1 cell", timeout=SOON_MS
    )
    receptor.click()
    hung = page.locator("#opened")
    expect(hung, "no outline hung").to_be_visible(timeout=SOON_MS)
    heard = hung.locator(".aside.heard")
    expect(heard, "an opened receptor doesn't say who listens").to_have_count(1)
    expect(heard, "who listens is not two by name and the rest counted").to_have_text(
        re.compile(r"^\s*heard by .+ \u00b7 .+ and 1 more\s*$")
    )
    leads = [each.get_attribute("href") for each in heard.locator("a").all()]
    assert leads == [f"#cell={cell}" for cell in LISTENERS[:2]], f"its names lead to {leads}"
    expect(hung.locator(".kid.cell"), "the cells it fed are no longer its rows").to_have_count(1)
    expect(hung.locator(".fact").last, "what it fed is no longer said").to_have_text(
        "1 cell took what it heard in the last ten minutes"
    )
    inks: dict[str, str] = page.evaluate(INKS)
    assert inks["lead"] == inks["facts"] != inks["name"], f"who listens is not quiet: {inks}"
    boxes = [each.bounding_box() for each in (hung.locator(".kid.cell"), heard)]
    fed, aside = boxes
    assert fed is not None, "the row of the cell it fed has no box"
    assert aside is not None, "the line of who listens has no box"
    assert fed["y"] + fed["height"] <= aside["y"] + 1, "who listens stands over the cells it fed"
    assert aside["height"] < 2 * fed["height"], f"who listens takes {aside['height']} px"
