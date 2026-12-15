"""The home page reads live from net, through the sites' server, in a browser.

The page is the one Nix builds, served by the real local-sites server beside a
stand-in net daemon (modules/local-sites/tests/stand_in_daemon.py) holding the
made-up house the node cases read (house.json: a thermostat heating, a TV on
with an app on screen, an eero and a phone only on the network, a game console
on and one away), its feed trimmed to the kinds home.nix declares (NET_KINDS),
and its times moved to the test's own now. It must say it's live with a row for
the thermostat, the TV and each console and none for the others; open a console
away to when it was last on, with no address and no way to the network; open a
device in place to its controls, and a control to its values, each value
showing the line that sets it; copy a value's line on a press, or say why the
browser kept it from the page, and say a value it stands at already sets
nothing; offer each device's entry on the network page by the network page's
own name for it, taken on n with a control open in it too; say in the
outline's place that net hasn't told the house while it has been away from the
first; open a device an address names and write the open one into the address;
and pass the web-design skill's page checks and its pixels probes at a phone's
width and a desk's in both looks, at rest and opened. Anything the page logs
fails it. The server, the browser and the tab are
modules/local-sites/tests/live_page.py's.
"""

import json
import os
import re
import time
from pathlib import Path
from typing import TYPE_CHECKING

import pytest
from live_page import LOOKS, SIZES, Opened, Served, serving
from playwright.sync_api import Browser, Locator, Page, expect
from stand_in_daemon import StandIn

if TYPE_CHECKING:
    from collections.abc import Iterator

HERE = Path(__file__).parent
# The page draws on the frame after a record moves, so a change must show well inside this.
PACE_MS = 6000
# The server watches a gone daemon again every 2 seconds, so how it stands shows inside this.
BACK_MS = 15000
# The classes the kit's walk marks an open row with.
OPEN = re.compile(r"\bopen\b")
# The house's own, by the ids net gives them in house.json.
HALL = "mac:02:00:00:00:00:0d"
LIVING = "mac:02:00:00:00:00:90"
SWITCH = "mac:02:00:00:00:00:0f"
DECK = "mac:02:00:00:00:00:18"
# What the foot says once a value's line is pressed: copied, or kept from the page.
COPIED = re.compile(
    r"Copied home devices Hall mode cool\.|The browser kept the clipboard from the page"
)
# Holds every way out pressed on the outline, followed nowhere, for a test to read.
WAYS_HELD = """(outline) => {
  globalThis.taken = [];
  outline.addEventListener("click", (event) => {
    const way = event.target.closest("a[data-way]");
    if (way !== null) {
      event.preventDefault();
      globalThis.taken.push([way.dataset.way, way.getAttribute("href")]);
    }
  });
}"""
# The probes a page opened further than its rest is held to: what it shows that it shouldn't,
# its type's floor, its words' contrast and its controls' names.
OPENED_PROBES = ["rest.js", "floor.js", "words.js", "names.js"]


def at_now(house: dict[str, object]) -> dict[str, list[dict[str, object]]]:
    """Give `house`'s records by kind, each time in them moved from its made-up now to this one."""
    made_up = house["now"]
    assert isinstance(made_up, int), "the house says the moment its times are told against"
    delta = int(time.time()) - made_up
    devices, consoles, away = house["devices"], house["consoles"], house["away"]
    assert isinstance(devices, list), "the house holds its devices as a list"
    assert isinstance(consoles, list), "the house holds its consoles as a list"
    assert isinstance(away, list), "the house holds its consoles away as a list"
    for device in [*devices, *consoles, *away]:
        for told in (device, device.get("thermostat") or {}, device.get("television") or {}):
            for field in ("read_at", "since"):
                at = told.get(field)
                if isinstance(at, int):
                    told[field] = at + delta
    return {"device": [*devices, *consoles], "away": away}


@pytest.fixture
def net_daemon(tmp_path: Path) -> Iterator[StandIn]:
    records = at_now(json.loads((HERE / "house.json").read_text()))
    stand_in = StandIn(tmp_path / "net.sock", "net", records).start()
    yield stand_in
    stand_in.leave()


@pytest.fixture
def home_served(tmp_path: Path, net_daemon: StandIn) -> Iterator[Served]:
    feeds = {"net": {"socket": str(net_daemon.path), "kinds": json.loads(os.environ["NET_KINDS"])}}
    with serving(tmp_path, {"home": os.environ["HOME_SITE"]}, feeds) as served:
        yield served


@pytest.fixture
def home_page(browser: Browser, home_served: Served) -> Iterator[Page]:
    root, _ = home_served
    opened = Opened(browser, f"{root}home/", SIZES[-1], "dark")
    try:
        opened.first(reads_whole)
        yield opened.page
    finally:
        opened.close()


def row(page: Page, named: str) -> Locator:
    """Find the row the outline names `named`, wherever in it the row is drawn."""
    return page.locator(f"#outline [role=treeitem][data-id={json.dumps(named)}]")


def line(of: Locator) -> Locator:
    """Find the row `of`'s own line, which is pressed, apart from what the row holds once open."""
    return of.locator(":scope > :is(.line, .kid)")


def reads_whole(page: Page) -> None:
    """Read the page live and shown, the house drawn at rest."""
    expect(page.locator("#asof"), "the home page never said it was live").to_have_attribute(
        "data-state", "live", timeout=PACE_MS
    )
    expect(page.locator("#outline > [role=treeitem]"), "the house wasn't drawn").to_have_count(
        4, timeout=PACE_MS
    )
    page.evaluate("document.fonts.ready.then(() => true)")


def opened(page: Page, *path: str) -> None:
    """Press each row of `path` open in turn, leaving one already open as it is, then rest."""
    for named in path:
        if OPEN.search(row(page, named).get_attribute("class") or "") is None:
            line(row(page, named)).click()
        expect(row(page, named), f"a press didn't open {named}").to_have_class(OPEN)
    page.wait_for_function("() => document.getAnimations().length === 0")


def test_the_house_is_drawn_live_a_row_for_each_device_in_it(home_page: Page) -> None:
    """At rest the outline is the thermostat, the TV and each console, and nothing else."""
    ids = home_page.evaluate(
        "() => [...document.querySelectorAll('#outline > [role=treeitem]')]"
        ".map((r) => r.dataset.id)"
    )
    assert ids == [HALL, LIVING, SWITCH, DECK], f"the house drew {ids}"
    expect(line(row(home_page, DECK)), "the console away wasn't said away").to_contain_text("away")


def test_a_console_away_opens_to_when_it_was_last_on_and_nothing_more(home_page: Page) -> None:
    """Opened, a console away says when it was last on, and offers no address and no way out."""
    opened(home_page, DECK)
    deck = row(home_page, DECK)
    expect(deck.locator("dl.facts"), "it didn't say when it was last on").to_have_text(
        re.compile(r"Last on\s*3 hours ago")
    )
    expect(deck.locator("code"), "a console away gave an address").to_have_count(0)
    expect(deck.locator("a[data-way]"), "a console away led to the network").to_have_count(0)


def test_a_device_opens_to_its_controls_and_a_control_to_the_lines_that_set_it(
    home_page: Page,
) -> None:
    """A press opens the thermostat in place to its controls, and Mode to its values' lines."""
    opened(home_page, HALL)
    for control in ("mode", "heat", "cool"):
        expect(row(home_page, f"{HALL} {control}"), f"no {control} opened").to_be_visible()
    opened(home_page, f"{HALL} mode")
    cool = row(home_page, f"{HALL} mode cool")
    expect(cool, "cool didn't carry its line").to_have_attribute(
        "data-line", "home devices Hall mode cool"
    )
    expect(cool.locator("code"), "cool didn't show its line").to_have_text(
        "home devices Hall mode cool"
    )
    heat = row(home_page, f"{HALL} mode heat")
    expect(heat, "the mode it's in carried a line").not_to_have_attribute(
        "data-line", re.compile(".")
    )


def test_a_press_on_a_value_copies_its_line_and_the_one_it_stands_at_says_so(
    home_page: Page,
) -> None:
    """A value's line is copied on a press, or the foot says why not; its standing one sets none."""
    opened(home_page, HALL, f"{HALL} mode")
    line(row(home_page, f"{HALL} mode cool")).click()
    expect(home_page.locator(".foot"), "a press said nothing of the line").to_contain_text(
        COPIED, timeout=PACE_MS
    )
    line(row(home_page, f"{HALL} mode heat")).click()
    expect(home_page.locator(".foot"), "the mode it's in didn't say so").to_contain_text(
        "It stands there already.", timeout=PACE_MS
    )


def test_each_device_leads_to_its_entry_on_the_network_page(home_page: Page) -> None:
    """An open device offers its network entry, by the name the network page gives it, on n."""
    opened(home_page, LIVING)
    way = row(home_page, LIVING).locator("a[data-way=n]")
    expect(way, "the TV offered no way to the network").to_have_attribute(
        "href", "../network/#device=living-room"
    )
    expect(way.locator("kbd"), "the way didn't wear its key").to_have_text("n")


def test_n_takes_the_open_devices_way_out_with_a_control_open_under_it(home_page: Page) -> None:
    """The way is the device's, so n takes it whether the device or a control in it is deepest."""
    opened(home_page, LIVING, f"{LIVING} power")
    outline = home_page.locator("#outline")
    outline.evaluate(WAYS_HELD)
    outline.focus()
    home_page.keyboard.press("n")
    taken = home_page.evaluate("() => globalThis.taken")
    assert taken == [["n", "../network/#device=living-room"]], f"n took {taken}"


def test_a_net_that_is_away_from_the_first_is_said_in_the_outlines_place(
    browser: Browser, tmp_path: Path, net_daemon: StandIn
) -> None:
    """Before net tells the house, a feed gone broken says so where the rows would be."""
    net_daemon.leave()
    feeds = {"net": {"socket": str(net_daemon.path), "kinds": json.loads(os.environ["NET_KINDS"])}}
    with serving(tmp_path, {"home": os.environ["HOME_SITE"]}, feeds) as (root, _):
        tab = Opened(browser, f"{root}home/", SIZES[-1], "dark")
        try:
            expect(tab.page.locator("#outline .empty"), "the blank wasn't said").to_contain_text(
                "net hasn't told this page the house yet", timeout=BACK_MS
            )
        finally:
            tab.close()


def test_an_address_naming_a_device_opens_it_and_the_open_one_is_written_back(
    browser: Browser, home_served: Served
) -> None:
    """A device named in the address opens as the page loads; the one opened is the address."""
    root, _ = home_served
    tab = Opened(browser, f"{root}home/#device=living-room", SIZES[-1], "dark")
    try:
        tab.first(reads_whole)
        expect(row(tab.page, LIVING), "the address didn't open the TV").to_have_class(
            OPEN, timeout=PACE_MS
        )
        line(row(tab.page, LIVING)).click()
        line(row(tab.page, HALL)).click()
        expect(row(tab.page, HALL), "a press didn't open the thermostat").to_have_class(OPEN)
        tab.page.wait_for_function("() => location.hash === '#device=hall'", timeout=PACE_MS)
    finally:
        tab.close()


@pytest.mark.parametrize("look", LOOKS)
@pytest.mark.parametrize("size", SIZES)
def test_the_home_page_passes_the_skills_checks_at_rest_and_opened(
    browser: Browser, home_served: Served, size: tuple[int, int], look: str
) -> None:
    """At rest the page holds every pixel and the skill's rules; opened, its probes still pass."""
    root, _ = home_served
    tab = Opened(browser, f"{root}home/", size, look)
    try:
        tab.first(reads_whole)
        tab.holds_every_pixel()
        tab.passes_the_skills_checks()
        tab.page.reload()
        reads_whole(tab.page)
        for state in ((HALL, f"{HALL} mode"), (LIVING, f"{LIVING} apps"), (DECK,)):
            opened(tab.page, *state)
            for probe in OPENED_PROBES:
                found = tab.probed(probe)
                assert found == [], f"{probe} on {state} at {size} in the {look} look found {found}"
        wide = tab.page.evaluate("() => document.documentElement.scrollWidth - innerWidth")
        assert wide <= 0, f"the page is {wide} px wider than its window at {size}"
    finally:
        tab.close()
