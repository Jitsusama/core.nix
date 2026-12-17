"""The map acts on a session: a key on an opened cell asks the node, and the foot says back.

The page built by Nix, live in headless Chromium beside a stand-in node, as
map-reads-live-test.py reads it, on node.json's small realm, through a server that answers
the acting name and whose node feed takes the acts home.nix names for a machine (NODE_ACTS),
from a browser proven as his alone.

Held here: that the map opened under a plain name goes to the acting name once, to the same
cell; that in a browser not proven it draws no act and asks none at a key, says it is
proving the browser and follows the server's link for that once; that once the server's
prover has proven the browser the map draws what he can do to the cell by itself, and says so
even where it was proven before the node told enough to lay the web out; that p asks
the node to pause the session the open cell is, as a steer from him for its address and
nothing more, and the foot says it was done and where; that x and w each ask nothing at a
first press but a second, and stop it and close it at the second; that a press with the
pointer acts as its key does; that a cell at work is offered a talk first, whose line names
it, says what he types to its session at Return as a talk from him, asked of the launcher's
daemon and never the node, and is shown back on the cell as that daemon tells how it stands;
that Escape on the line says nothing and its letters press no key; that what the node
refuses is said in the node's own words; that a cell whose record names a want and its
choices is offered each by its place's digit before its acts, that a digit asks nothing at
a first press, which says the choice whole and that the launcher has the question whole,
and at the second asks the launcher's daemon, never the node, for that choice of that want
at the raising the page was shown; that what the daemon refuses is said in its own words;
and that on a server that lets no page act the map stays where it is, draws no act and
asks none at a key.
"""

from typing import TYPE_CHECKING

import pytest
from map_live import (
    ACTING,
    PROVE,
    at_rest,
    follows_the_proving_link,
    foot,
    home,
    proves,
    visiting,
)
from playwright.sync_api import Browser, Page, expect

if TYPE_CHECKING:
    from collections.abc import Iterator
    from pathlib import Path

    from live_page import Served
    from stand_in_daemon import StandIn

# A session of node.json's realm, on kestrel, which asks something of him.
CELL = "TERN02"

# The acts drawn on a cell that runs, each with its key, as the page reads to him. It asks
# him something, so it is offered no talk.
OFFERED = ["Pause p", "Park z", "Stop x", "Close w"]

# A session of the same realm at work on kestrel, which asks nothing, and what he says to it.
WORKING = "TERN01"
WORDS = "Is the jib stitched?"


# What the node says the cell asks is answered by: its want, which raising, and its choices.
WANT = "question@2026-11-16T09:31:00.000Z"
ANSWERED_BY = {
    "key": f"cell:{CELL}",
    "want": WANT,
    "raised": 2,
    "choices": [{"value": "waxed", "label": "The waxed"}, {"value": "plain", "label": "The plain"}],
}

# The first press of the first choice, said whole: the cell's question says more than its line.
FIRST = "Press 1 again to answer: The waxed. The launcher has its question whole."


def steer(act: str) -> dict[str, object]:
    """Give the steer the node is asked for `act` on the open cell: his, and nothing more."""
    return {"ask": "steer", "address": CELL, "steer": {"act": act, "from": "joel"}}


@pytest.fixture
def unproven(browser: Browser, acting_served: Served) -> Iterator[Page]:
    """Open the map on its cell under a plain name, in a browser nothing has proven as his."""
    address = home(acting_served, f"#cell={CELL}")
    with visiting(browser, address, before=follows_the_proving_link) as tab:
        yield tab.page


@pytest.fixture
def acting(unproven: Page, tmp_path: Path) -> Page:
    """Hand over the map once its browser is proven and it has drawn its acts where it acts."""
    proves(tmp_path, unproven)
    expect(
        unproven.locator("#opened .acts button").first, "the map never drew its acts"
    ).to_be_visible()
    at_rest(unproven)
    return unproven


def test_a_map_in_a_browser_not_proven_draws_no_act_and_has_it_proven(
    unproven: Page, node: StandIn, tmp_path: Path
) -> None:
    expect(foot(unproven), "the foot never said the browser is being proven").to_contain_text(
        "Proving this browser is yours"
    )
    assert unproven.evaluate("globalThis.followed") == [PROVE], "the link wasn't followed once"
    expect(unproven.locator("#opened .acts"), "an act is drawn it can't ask").to_have_count(0)
    unproven.keyboard.press("p")
    proves(tmp_path, unproven)
    expect(foot(unproven), "the foot never said the browser is proven").to_contain_text(
        "This browser is proven as yours."
    )
    expect(
        unproven.locator("#opened .ways .acts button"), "a proven browser's map drew no act"
    ).to_have_text(OFFERED)
    assert unproven.evaluate("globalThis.followed") == [PROVE], "the link was followed again"
    assert node.steers == [], "a key asked an act of a browser not proven"


def test_a_map_proven_before_it_lays_out_its_web_still_says_so(
    browser: Browser, acting_served: Served, node: StandIn, tmp_path: Path
) -> None:
    node.withhold("tie")
    address = home(acting_served, f"#cell={CELL}")
    with visiting(browser, address, before=follows_the_proving_link) as tab:
        proves(tmp_path, tab.page)
        expect(foot(tab.page), "the foot never said the browser is proven").to_contain_text(
            "This browser is proven as yours."
        )
        node.answer("tie")
        expect(
            tab.page.locator("#opened .ways .acts button"), "the cell named never opened"
        ).to_have_text(OFFERED)
        expect(foot(tab.page), "opening the cell named took what the page said").to_contain_text(
            "This browser is proven as yours."
        )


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


@pytest.mark.parametrize(
    ("key", "act", "done"), [("x", "stop", "Stopped"), ("w", "close", "Closed")]
)
def test_an_act_that_ends_asks_nothing_at_its_first_press_and_acts_at_its_second(
    acting: Page, node: StandIn, key: str, act: str, done: str
) -> None:
    acting.keyboard.press(key)
    expect(foot(acting), "a first press didn't ask for a second").to_contain_text(
        f"Press {key} again to {act} it."
    )
    assert node.steers == [], f"a {act} was asked at its first press"
    acting.keyboard.press(key)
    expect(foot(acting), f"the foot never said the {act} was done").to_contain_text(
        f"{done} on kestrel."
    )
    assert node.steers == [steer(act)], f"a second press asked something other than a {act}"


def test_a_press_with_the_pointer_acts_as_its_key_does(acting: Page, node: StandIn) -> None:
    acting.locator('#opened button[data-act="park"]').click()
    expect(foot(acting), "the foot never said the park was done").to_contain_text(
        "Parked on kestrel."
    )
    # A park says when it was asked too, which is the page's own clock: any time is taken.
    said = [dict(each["steer"], at="") for each in node.steers if isinstance(each["steer"], dict)]
    assert said == [{"act": "park", "from": "joel", "at": ""}], f"a press asked {node.steers}"


@pytest.fixture
def working(agents: StandIn, acting: Page) -> Page:
    """Hand over the proven map opened on the cell at work, beside the launcher's daemon."""
    assert agents.path.exists(), "the launcher's daemon never stood"
    acting.evaluate(f"location.hash = '#cell={WORKING}'")
    expect(
        acting.locator('#opened button[data-act="talk"]'), "a cell at work is offered no talk"
    ).to_be_visible()
    return acting


def talked(stage: str, reply: str = "") -> dict[str, object]:
    """Give what the agents daemon says of his one talk with the cell at work, at `stage`."""
    talk = {"id": "talk-1", "at": "2026-11-16T12:00:00Z", "words": WORDS, "stage": stage}
    talks = [{**talk, "after": "", "reply": reply, "why": "", "came": ""}]
    return {"key": f"talks:agents:{WORKING}", "kind": "talks", "address": WORKING, "talks": talks}


def test_a_line_he_types_is_said_to_the_open_cell_and_shown_back_as_it_stands(
    working: Page, node: StandIn, agents: StandIn
) -> None:
    acts = working.locator("#opened .ways .acts button")
    expect(acts, "a cell at work isn't offered a talk first").to_have_text(["Talk t", *OFFERED])
    working.keyboard.press("t")
    line = working.locator("#talking")
    expect(line, "t opened no line to type on").to_be_visible()
    name = working.locator("#opened .name").inner_text()
    expect(line.locator("button"), "the line doesn't say whom it is for").to_contain_text(
        f"Say it to {name}"
    )
    working.keyboard.type(WORDS)
    working.keyboard.press("Enter")
    expect(foot(working), "the foot never said the words were said").to_contain_text(
        "Said on kestrel."
    )
    expect(line, "the line stayed open once its words were said").to_be_hidden()
    talk = {"ask": "talk", "address": WORKING, "text": WORDS, "page": True}
    assert agents.steers == [talk], "his words went otherwise than as a page's talk"
    assert node.steers == [], "a talk was asked of the node, which marks no steer a page's"
    row = working.locator("#opened .kid.talk")
    agents.tell("talks", changed=[talked("delivered")])
    expect(row.locator(".what"), "his words aren't shown on the cell").to_have_text(WORDS)
    expect(row.locator(".says"), "his words aren't said to have arrived").to_have_text("Delivered")
    agents.tell("talks", changed=[talked("replied", "It is, twice over.")])
    expect(row.locator(".says"), "what the session said back isn't shown").to_have_text(
        "It is, twice over."
    )


def test_escape_on_the_line_says_nothing_and_its_letters_press_no_key(
    working: Page, node: StandIn, agents: StandIn
) -> None:
    working.keyboard.press("t")
    line = working.locator("#talking")
    expect(line, "t opened no line to type on").to_be_visible()
    working.keyboard.type("x x w w p")
    working.keyboard.press("Escape")
    expect(line, "Escape left the line open").to_be_hidden()
    working.keyboard.press("t")
    working.keyboard.press("Enter")
    expect(foot(working), "words left on the line weren't said at the next Return").to_contain_text(
        "Said on kestrel."
    )
    assert [each.get("text") for each in agents.steers] == ["x x w w p"], "Escape said words"
    assert node.steers == [], "a letter typed on the line pressed a key"


def test_what_the_node_refuses_is_said_in_its_own_words(acting: Page, node: StandIn) -> None:
    node.refuses = "TERN02 answers no steer while it carries its work to osprey"
    acting.keyboard.press("p")
    expect(foot(acting), "the node's refusal isn't said whole").to_contain_text(node.refuses)


@pytest.fixture
def asked(acting: Page, node: StandIn) -> Page:
    """Hand over the map once the node has said what the open cell is answered by."""
    node.tell("cell", [ANSWERED_BY])
    expect(
        acting.locator("#opened .ways .acts button"), "the cell's choices aren't drawn first"
    ).to_have_text(["The waxed 1", "The plain 2", *OFFERED])
    return acting


def test_a_digit_picks_a_choice_at_its_second_press_asked_of_the_launchers_daemon(
    asked: Page, node: StandIn, agents: StandIn
) -> None:
    asked.keyboard.press("1")
    expect(foot(asked), "a first press didn't say the choice whole").to_contain_text(FIRST)
    assert agents.steers == [], "an answer was asked at its first press"
    asked.keyboard.press("1")
    expect(foot(asked), "the foot never said the answer went").to_contain_text(
        "Answered on kestrel."
    )
    answer = {"ask": "answer", "address": CELL, "want": WANT, "value": "waxed", "raised": 2}
    assert agents.steers == [answer], "a second press asked something other than that pick"
    assert node.steers == [], "an answer was asked of the node"


def test_what_the_launchers_daemon_refuses_is_said_in_its_own_words(
    asked: Page, agents: StandIn
) -> None:
    agents.refuses = "that answer bids on a change, which only a key of Joel's own bids"
    asked.keyboard.press("2")
    asked.keyboard.press("2")
    expect(foot(asked), "the daemon's refusal isn't said whole").to_contain_text(agents.refuses)


def test_a_map_that_may_not_act_stays_draws_no_act_and_asks_none(
    browser: Browser, served: Served, node: StandIn
) -> None:
    address = home(served, f"#cell={CELL}")
    with visiting(browser, address) as tab:
        at_rest(tab.page)
        expect(tab.page.locator("#opened .name"), "the cell never opened").to_be_visible()
        assert tab.page.url == address, "a map told nowhere to act went somewhere"
        expect(tab.page.locator("#opened .acts"), "an act is drawn it can't ask").to_have_count(0)
        tab.page.keyboard.press("p")
        tab.page.keyboard.press("x")
        tab.page.keyboard.press("x")
        expect(foot(tab.page)).not_to_contain_text("again")
    assert node.steers == []
