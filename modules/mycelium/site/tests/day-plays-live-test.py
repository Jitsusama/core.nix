"""The map's day played back: the scale at its edge, and the map as it stood then.

The page built by Nix, live in headless Chromium beside a stand-in node, as
map-reads-live-test.py reads it, on node.json's small realm, the page's clock
held just past noon of the day that realm is told on and its zone held at UTC,
so every moment of the day falls where a case says it.

Held here: that the feed home.nix declares carries the node's `talked` read to
the page, asked once, as the day is first played, and never before; that a
bracket goes ten minutes earlier and a brace an hour, and the map then draws
the cells that were there, one that ended since among them and one made later
left out, with the pairs that had talked, a ring for the question that waited,
a bud on the cell just made and a cap for work landed by then; that the title
and the foot say the moment; that no mark the web holds now moves as the day
is played or once it is now again; that the scale is one slider to a screen
reader, which a drag and a slider's keys move, hidden while a cell is open and
in the outline; that a cell opens at an earlier moment as it stood then, and
stays open as the day is played until a moment it wasn't there; that Escape
comes back to now; that who needs him is said as of now whatever moment is
drawn; that a node which tells no day's talk is said so, the map left at now;
and that the outline lists the moment shown, the cells that were there and
nothing the node keeps of now alone, the brackets playing the day in it and
Escape, minus and the key to who needs him coming back to now; and that a
phone's scale lies across its window over the foot, a finger's target tall, in
a band no mark stands in, a press along it going to the moment under it.
"""

import re
from typing import TYPE_CHECKING

import pytest
from map_live import (
    MARKS,
    PHONE_SIZE,
    SOON_MS,
    at_rest,
    foot,
    home,
    mark,
    moved,
    placed,
    visiting,
)
from playwright.sync_api import Browser, Page, expect

if TYPE_CHECKING:
    from collections.abc import Iterator

    from live_page import Served
    from stand_in_daemon import StandIn

# Seven and a half minutes past noon on the day node.json's cells began, in ms: its ties
# were heard minutes before, and its cells began between nine and twenty to ten.
NOON = 1_794_830_850_000
DAY = "2026-11-16"
# What the feed asks the node for, once: the kind whole, cut to what node-kinds.nix names.
ASKED = {"ask": "list", "kind": "talked", "fields": ["at", "pairs", "waits"]}
# A cell that talked from twenty past nine to half past and has ended since, and what one
# cell said to another then, which the node never tells and the feed must not pass.
ENDED = "ENDED9"
WORDS = "Which knot holds the jib sheet?"
# How far apart two hours stand on the scale, in px (day.ts's PITCH).
PITCH = 8


def said(clock: str) -> str:
    """Give the time `clock`, as 09:20, on the realm's day, as the node writes one."""
    return f"{DAY}T{clock}:00Z"


def span(clock: str, pairs: list[list[object]], waits: list[list[str]]) -> dict[str, object]:
    """Give the node's record of the ten minutes that began at `clock`."""
    key = f"talked:{said(clock)}"
    return {"key": key, "at": said(clock), "pairs": pairs, "waits": waits, "text": WORDS}


def tell_the_day(node: StandIn) -> None:
    """Have the node hold a day's talk, and work SKIFF1 landed at twenty-five past nine."""
    node.tell(
        "talked",
        changed=[
            span(
                "09:20",
                [["SKIFF1", "TERN01", 3, 2, 4.0], [ENDED, "SKIFF1", 1, 1, 2.0]],
                [["TERN01", "SKIFF1", said("09:25")]],
            ),
            span("11:50", [["SKIFF1", "TERN01", 6, 4, 9.5]], []),
        ],
    )
    node.tell(
        "landing", changed=[{"key": "SKIFF1:repo#1", "at": said("09:25"), "address": "SKIFF1"}]
    )


def held_at_noon(page: Page) -> None:
    """Hold what `page` reads as this moment at NOON, by UTC's clock, before it loads."""
    page.context.new_cdp_session(page).send("Emulation.setTimezoneOverride", {"timezoneId": "UTC"})
    page.add_init_script(f"Date.now = () => {NOON};")


@pytest.fixture
def noon(browser: Browser, served: Served, node: StandIn) -> Iterator[Page]:
    """Hand over the map at rest just past noon, its node holding a day's talk."""
    tell_the_day(node)
    with visiting(browser, home(served), before=held_at_noon) as tab:
        tab.first(at_rest)
        expect(
            mark(tab.page, "SKIFF1").locator(".cap"), "the landing never reached the map"
        ).to_have_count(1, timeout=SOON_MS)
        yield tab.page


def shows(page: Page, clock: str | None, marks: int) -> None:
    """Expect the map to say it is drawn as it stood at `clock`, or now for none, at rest."""
    scale = page.locator("#day")
    root = page.locator("html")
    if clock is None:
        expect(root, "the map never came back to now").not_to_have_attribute(
            "data-past", re.compile("."), timeout=SOON_MS
        )
        expect(scale, "the scale doesn't say now").to_have_attribute("aria-valuetext", "now")
        expect(page.locator("#title em"), "the title doesn't say now").to_have_text("Now")
    else:
        expect(root, f"the map never went to {clock}").to_have_attribute(
            "data-past", f"{DAY}T{clock}:00.000Z", timeout=SOON_MS
        )
        expect(scale, "the scale doesn't say the moment").to_have_attribute("aria-valuetext", clock)
        expect(page.locator("#title em"), "the title doesn't say the moment").to_have_text(
            f"at {clock}"
        )
        expect(foot(page), "the foot doesn't say of when it is").to_contain_text(
            f"as it stood at {clock}", timeout=SOON_MS
        )
    at_rest(page, marks)


def play(page: Page, keys: str) -> None:
    """Press each of `keys` on the map, a step of the day each."""
    for key in keys:
        page.keyboard.press(key)


def test_the_brackets_play_the_day_back_from_one_read_of_the_node(
    noon: Page, node: StandIn
) -> None:
    assert node.reads == [], f"the day was read before it was played: {node.reads}"
    before = placed(noon)
    play(noon, "[")
    shows(noon, "12:00", MARKS)
    # Two hours and half an hour earlier: half past nine, as TERN03 began and before GULL01.
    play(noon, "{{[[[")
    shows(noon, "09:30", MARKS)
    expect(mark(noon, "GULL01"), "a cell made later was drawn").to_have_count(0)
    expect(mark(noon, ENDED), "a cell that talked then and ended since isn't drawn").to_have_count(
        1
    )
    expect(
        mark(noon, "TERN03").locator(".bud"), "the cell just made then has no bud"
    ).to_have_count(1)
    expect(noon.locator("#cells .mark .bud"), "a bud grew on a cell not just made").to_have_count(1)
    expect(mark(noon, "SKIFF1").locator(".cap"), "work landed by then isn't capped").to_have_count(
        1
    )
    canvas = noon.locator("canvas")
    expect(canvas, "the question that waited then isn't one ring").to_have_attribute(
        "data-rings", "1", timeout=SOON_MS
    )
    expect(foot(noon), "the pairs that had talked aren't counted").to_contain_text(
        "2 pairs talking"
    )
    assert moved(before, placed(noon)) == {}, "a mark the web holds now moved as the day played"
    # Ten minutes earlier nothing had been said, landed or asked, and two cells weren't made.
    play(noon, "[")
    shows(noon, "09:20", MARKS - 2)
    expect(
        noon.locator("#cells .mark .cap"), "a cap was drawn before the work landed"
    ).to_have_count(0)
    expect(canvas, "a ring was painted before the question was put").to_have_attribute(
        "data-rings", "0"
    )
    expect(foot(noon), "pairs were counted before any talked").to_contain_text("0 pairs talking")
    play(noon, "]}}}}")
    shows(noon, None, MARKS)
    assert placed(noon) == before, "the web stands elsewhere once it is now again"
    assert node.reads == [ASKED], f"the day wasn't read once, as the feed declares: {node.reads}"
    assert WORDS not in noon.content(), "what a cell said reached the page"


def test_the_scale_is_one_slider_a_drag_and_its_keys_move(noon: Page) -> None:
    scale = noon.locator("#day")
    expect(scale, "the scale isn't one slider named for the day").to_have_role("slider")
    expect(scale, "the scale isn't named").to_have_accessible_name("The day")
    expect(scale.locator(".when"), "the moment is said beside the scale at now").to_be_hidden()
    box = scale.bounding_box()
    assert box is not None, "the scale isn't drawn"
    across, foot_of = box["x"] + box["width"] / 2, box["y"] + box["height"]
    assert abs(box["height"] - (12 * 60 + 7.5) / 60 * PITCH) < 1, f"the day isn't its height: {box}"
    noon.mouse.move(across, foot_of - 9.5 * PITCH)
    noon.mouse.down()
    shows(noon, "09:30", MARKS)
    expect(scale.locator(".when"), "the moment isn't said beside the scale").to_have_text("09:30")
    noon.mouse.move(across, foot_of - 10 * PITCH)
    shows(noon, "10:00", MARKS)
    noon.mouse.up()
    assert noon.evaluate("() => document.activeElement?.id") == "web", "a drag kept the keys"
    scale.focus()
    noon.keyboard.press("ArrowDown")
    shows(noon, "09:50", MARKS)
    noon.keyboard.press("PageUp")
    shows(noon, "10:50", MARKS)
    # At the day's midnight only the one cell that began the day before stood.
    noon.keyboard.press("Home")
    shows(noon, "00:00", 1)
    noon.keyboard.press("End")
    shows(noon, None, MARKS)


def test_a_cell_opens_as_it_stood_then_until_a_moment_it_was_not_there(noon: Page) -> None:
    opened = noon.locator("#opened")
    # HERON1 is stuck now, and began at eight: how it stood before then the node doesn't keep.
    mark(noon, "HERON1").click()
    expect(opened, "a press on a mark opened nothing").to_be_visible(timeout=SOON_MS)
    expect(opened, "a cell stuck now doesn't say so").to_contain_text("stuck")
    play(noon, "[")
    expect(noon.locator("html"), "the map never went to noon").to_have_attribute(
        "data-past", f"{DAY}T12:00:00.000Z", timeout=SOON_MS
    )
    expect(opened, "playing the day shut the cell open").to_be_visible(timeout=SOON_MS)
    expect(opened, "a cell opened then says how it stands now").not_to_contain_text(
        "stuck", timeout=SOON_MS
    )
    expect(opened, "a cell opened then doesn't say how it stood").to_contain_text("waiting")
    # Who needs him is of now: one of node.json's cells does, and the moment drawn says none.
    expect(foot(noon), "who needs him now isn't said at an earlier moment").to_contain_text(
        "1 needs you"
    )
    play(noon, "{{{{[")
    expect(noon.locator("html"), "the map never went to ten to eight").to_have_attribute(
        "data-past", f"{DAY}T07:50:00.000Z", timeout=SOON_MS
    )
    expect(opened, "a cell stayed open at a moment before it began").to_be_hidden(timeout=SOON_MS)
    noon.keyboard.press("Escape")
    shows(noon, None, MARKS)
    expect(foot(noon), "the foot doesn't say it is now again").to_contain_text("Now again.")
    noon.keyboard.press("Enter")
    expect(noon.locator("#opened"), "no cell opens at now").to_be_visible(timeout=SOON_MS)
    expect(noon.locator("#day"), "the scale stands while a cell is open").to_be_hidden()
    noon.keyboard.press("-")
    expect(noon.locator("#day"), "the scale didn't come back").to_be_visible(timeout=SOON_MS)


def test_a_node_that_tells_no_days_talk_is_said_so_and_the_map_stays_at_now(
    noon: Page, node: StandIn
) -> None:
    with node.lock:
        del node.records["talked"]
    play(noon, "[")
    expect(foot(noon), "the foot doesn't say why the day can't be played").to_contain_text(
        "The day can't be played back: no talked here.", timeout=SOON_MS
    )
    shows(noon, None, MARKS)


ROWS = """() => [...document.querySelectorAll("#outline [role=treeitem]")]
  .map((each) => each.dataset.id)"""
# The outline's rows that are of now alone: a cell that needs him, a machine in trouble,
# the balance and what was spent today.
OF_NOW = re.compile(r"^(c:TERN02|m:.*|b:.*|balance|spend)$")


def listed(page: Page, clock: str | None) -> list[str]:
    """Give the outline's rows once it says it lists `clock`, or now for none."""
    root = page.locator("html")
    if clock is None:
        expect(root, "the outline never came back to now").not_to_have_attribute(
            "data-past", re.compile("."), timeout=SOON_MS
        )
        expect(page.locator("#title em"), "the title doesn't say now").to_have_text("Now")
        expect(
            page.locator('#outline [data-id="balance"]'), "the outline of now has no balance"
        ).to_have_count(1, timeout=SOON_MS)
    else:
        expect(root, f"the outline never went to {clock}").to_have_attribute(
            "data-past", f"{DAY}T{clock}:00.000Z", timeout=SOON_MS
        )
        expect(page.locator("#title em"), "the title doesn't say the moment").to_have_text(
            f"at {clock}"
        )
        expect(foot(page), "the foot doesn't say of when it is").to_contain_text(
            f"as it stood at {clock}", timeout=SOON_MS
        )
        expect(
            page.locator('#outline [data-id="balance"]'),
            "the balance, which is of now alone, is listed at an earlier moment",
        ).to_have_count(0, timeout=SOON_MS)
    expect(page.locator("#outline"), "the outline gave way as the day was played").to_be_visible()
    expect(page.locator("#day"), "the scale stands over the outline").to_be_hidden()
    rows: list[str] = page.evaluate(ROWS)
    return rows


def test_the_outline_lists_the_moment_shown_and_the_brackets_play_the_day_in_it(
    noon: Page,
) -> None:
    play(noon, "[")
    shows(noon, "12:00", MARKS)
    noon.keyboard.press(".")
    expect(noon.locator("#outline"), "dot showed no outline").to_be_focused(timeout=SOON_MS)
    then = listed(noon, "12:00")
    assert [each for each in then if OF_NOW.match(each)] == [], (
        f"the outline of an earlier moment lists what is of now alone: {then}"
    )
    # Half past nine, played to in the outline: ENDED9 had just talked, and has ended since.
    play(noon, "{{[[[")
    assert "f:moving" in listed(noon, "09:30"), "no cell is listed at work at half past nine"
    noon.locator('#outline [data-id="f:moving"] .line').click()
    ended = noon.locator(f'#outline [data-id="c:{ENDED}"]')
    expect(ended, "a cell that talked then and ended since isn't listed").to_contain_text(
        ENDED, timeout=SOON_MS
    )
    expect(
        noon.locator('#outline [data-id="c:GULL01"]'), "a cell made later is listed"
    ).to_have_count(0)
    # With no row open minus steps out of the moment, its last layer before it goes up.
    noon.keyboard.press("-")
    now = listed(noon, None)
    assert [each for each in now if OF_NOW.match(each)] != [], f"now lists nothing of now: {now}"
    expect(foot(noon), "the foot doesn't say it is now again").to_contain_text("Now again.")
    play(noon, "[")
    listed(noon, "12:00")
    noon.keyboard.press("Escape")
    listed(noon, None)
    # Who needs him is of now: its key comes back to now, and opens the cell that does.
    play(noon, "[")
    listed(noon, "12:00")
    noon.keyboard.press("n")
    listed(noon, None)
    expect(
        noon.locator('#outline [data-id="c:TERN02"]'), "n opened no cell that needs him"
    ).to_have_attribute("aria-expanded", "true", timeout=SOON_MS)


# How far in from each side a phone's ground starts, and how tall a finger's target is, in px.
EDGE, TARGET = 12, 44


def test_a_phone_plays_the_day_on_a_scale_across_its_foot(
    browser: Browser, served: Served, node: StandIn
) -> None:
    tell_the_day(node)
    with visiting(browser, home(served), PHONE_SIZE, before=held_at_noon) as phone:
        phone.first(at_rest)
        page = phone.page
        scale = page.locator("#day")
        expect(scale, "a phone has no scale of the day").to_be_visible()
        expect(scale, "a phone's scale isn't one slider").to_have_role("slider")
        expect(scale, "a phone's scale isn't said to lie across").to_have_attribute(
            "aria-orientation", "horizontal"
        )
        expect(scale.locator(".when"), "the moment is said over the scale at now").to_be_hidden()
        box, under = scale.bounding_box(), foot(page).bounding_box()
        assert box is not None, "the scale isn't drawn"
        assert under is not None, "the foot isn't drawn"
        # A whole day between the edges the ground keeps, each hour a whole number of px.
        wide: int = page.evaluate("() => document.querySelector('.page').clientWidth")
        pitch = (wide - 2 * EDGE) // 24
        left, right, low = box["x"], box["x"] + box["width"], box["y"] + box["height"]
        assert box["width"] == 24 * pitch, f"a day isn't the scale's width: {box}"
        assert left >= EDGE, f"the scale leaves the ground at its left: {box}"
        assert right <= wide - EDGE, f"the scale leaves the ground at its right: {box}"
        assert abs(left - (wide - right)) <= 1, f"the scale isn't in the window's middle: {box}"
        assert box["height"] >= TARGET, f"the scale is no finger's target tall: {box}"
        assert low <= under["y"], f"the scale lies over the foot's line: {box} over {under}"
        lowest = max(place[1] for place in placed(page).values())
        assert lowest < box["y"], f"a mark stands in the scale's band, {lowest} under {box['y']}"
        # A press along it goes to the moment under it, said over it, and its head is now.
        level = box["y"] + box["height"] / 2
        page.mouse.move(left + 9.5 * pitch, level)
        page.mouse.down()
        shows(page, "09:30", MARKS)
        when = scale.locator(".when")
        expect(when, "the moment isn't said over the scale").to_have_text("09:30")
        said_at = when.bounding_box()
        assert said_at is not None, "the moment's time isn't drawn"
        assert said_at["y"] >= box["y"], f"the moment's time stands over the map: {said_at}"
        page.mouse.move(left + 10 * pitch, level)
        shows(page, "10:00", MARKS)
        page.mouse.move(right - 1, level)
        shows(page, None, MARKS)
        page.mouse.up()
        assert page.evaluate("() => document.activeElement?.id") == "web", "a drag kept the keys"
