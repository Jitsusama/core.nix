"""The map acts on a session: a key on an opened cell asks the node, and the foot says back.

The page built by Nix, live in headless Chromium beside a stand-in node, as
map-reads-live-test.py reads it, on node.json's small realm, through a server that answers
the acting name and whose node feed takes the acts home.nix names for a machine (NODE_ACTS).

Held here: that the map opened under a plain name goes to the acting name once, to the same
cell, and draws there what he can do to it; that p asks the node to pause the session the
open cell is, as a steer from him for its address and nothing more, and the foot says it was
done and where; that x asks nothing at its first press but a second, and stops it at the
second; that a press with the pointer acts as its key does; that what the node refuses is
said in the node's own words; and that on a server that lets no page act the map stays
where it is, draws no act and asks none at a key.
"""

import re
from typing import TYPE_CHECKING

import pytest
from map_live import ACTING, at_rest, foot, home, visiting
from playwright.sync_api import Browser, Page, expect

if TYPE_CHECKING:
    from collections.abc import Iterator

    from live_page import Served
    from stand_in_daemon import StandIn

# A session of node.json's realm, on kestrel, which asks something of him.
CELL = "TERN02"

# The acts drawn on a cell that runs, each with its key, as the page reads to him.
OFFERED = ["Pause p", "Park z", "Stop x", "Close w"]


def steer(act: str) -> dict[str, object]:
    """Give the steer the node is asked for `act` on the open cell: his, and nothing more."""
    return {"ask": "steer", "address": CELL, "steer": {"act": act, "from": "joel"}}


@pytest.fixture
def acting(browser: Browser, acting_served: Served) -> Iterator[Page]:
    """Open the map on its cell under a plain name, and hand it over once it is where it acts."""
    with visiting(browser, home(acting_served, f"#cell={CELL}")) as tab:
        expect(tab.page.locator("html"), "the map never drew its acts").to_have_class(
            re.compile(r"\bacting\b")
        )
        at_rest(tab.page)
        yield tab.page


def test_a_map_on_a_plain_name_goes_where_it_acts_and_keeps_its_cell(
    acting: Page, acting_served: Served
) -> None:
    root, _ = acting_served
    there = root.replace("sites.localhost", ACTING)
    assert acting.url == f"{there}mycelium/?moved=#cell={CELL}"
    acts = acting.locator("#opened .ways .acts button")
    expect(acts, "the open cell's acts aren't drawn in their order").to_have_text(OFFERED)
    expect(acts.first, "an act is drawn where it can't be seen").to_be_visible()


def test_a_key_pauses_the_open_cell_and_the_foot_says_where(acting: Page, node: StandIn) -> None:
    acting.keyboard.press("p")
    expect(foot(acting), "the foot never said the pause was done").to_contain_text(
        "Paused on kestrel."
    )
    assert node.steers == [steer("pause")]


def test_a_stop_asks_nothing_at_its_first_press_and_stops_at_its_second(
    acting: Page, node: StandIn
) -> None:
    acting.keyboard.press("x")
    expect(foot(acting), "a first press didn't ask for a second").to_contain_text(
        "Press x again to stop it."
    )
    assert node.steers == [], "a stop was asked at its first press"
    acting.keyboard.press("x")
    expect(foot(acting), "the foot never said the stop was done").to_contain_text(
        "Stopped on kestrel."
    )
    assert node.steers == [steer("stop")]


def test_a_press_with_the_pointer_acts_as_its_key_does(acting: Page, node: StandIn) -> None:
    acting.locator('#opened button[data-act="park"]').click()
    expect(foot(acting), "the foot never said the park was done").to_contain_text(
        "Parked on kestrel."
    )
    assert [asked["steer"]["act"] for asked in node.steers] == ["park"]  # type: ignore[index]


def test_what_the_node_refuses_is_said_in_its_own_words(acting: Page, node: StandIn) -> None:
    node.refuses = "TERN02 answers no steer while it carries its work to osprey"
    acting.keyboard.press("p")
    expect(foot(acting), "the node's refusal isn't said whole").to_contain_text(node.refuses)


def test_a_map_that_may_not_act_stays_draws_no_act_and_asks_none(
    browser: Browser, served: Served, node: StandIn
) -> None:
    address = home(served, f"#cell={CELL}")
    with visiting(browser, address) as tab:
        at_rest(tab.page)
        expect(tab.page.locator("#opened .name"), "the cell never opened").to_be_visible()
        assert tab.page.url == address, "a map told nowhere to act went somewhere"
        expect(tab.page.locator("#opened .acts"), "an act is drawn it can't ask").to_be_hidden()
        tab.page.keyboard.press("p")
        tab.page.keyboard.press("x")
        tab.page.keyboard.press("x")
        expect(foot(tab.page)).not_to_contain_text("again")
    assert node.steers == []
