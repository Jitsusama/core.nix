"""The home page reads live from net, through the sites' server, in a browser.

The page is the one Nix builds, served by the real local-sites server beside a
stand-in net daemon (modules/local-sites/tests/stand_in_daemon.py) holding the
made-up house the node cases read (house.json: a thermostat heating, a TV on
with an app on screen, an eero and a phone only on the network, a game console
on and one away, a printer, a box and two door locks), its feed trimmed to the
kinds home.nix declares (NET_KINDS), and its times moved to the test's own now.
It must say it's live with a row for the thermostat, the TV, each console, the
printer, the box and each lock, the locks last, and none for the others; open
a console away to when it was last on, with no address and no way to the
network; open a device in place to its controls, and a control to its values,
each value showing the line that sets it; copy a value's line on a press, or
say why the browser kept it from the page, and say a value it stands at
already sets nothing; on a server that lets it act on the house (NET_ACTS),
go to the acting name, have its browser proven, then ask net to set a value
on a press, as net's own home ask, and say it done, ask an unlock only at a
second press, and say what net refuses in net's words; offer each device's
entry on the network page by the network page's own name for it, taken on n
with a control open in it too; say in the outline's place that net hasn't told
the house while it has been away from the first; open a device an address
names and write the open one into the address; and pass the web-design skill's
page checks and its pixels probes at a phone's width and a desk's in both
looks, at rest and opened. Anything the page logs fails it. The server, the
browser, the tab and the proving are modules/local-sites/tests/live_page.py's.
"""

import json
import os
import re
import time
from pathlib import Path
from typing import TYPE_CHECKING

import pytest
from live_page import (
    ACTING,
    LOOKS,
    PROVE,
    SIZES,
    Opened,
    Served,
    follows_the_proving_link,
    proves,
    proving_in,
    serving,
)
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
PRINTER = "mac:02:00:00:00:00:70"
BOX = "mac:02:00:00:00:00:80"
FRONT = "mac:02:00:00:00:00:0a"
BACK = "mac:02:00:00:00:00:0b"
# Every row the house draws at rest, in its order: the network's devices as net tells them,
# the console away, then the locks, as `home devices` lists them.
ROWS = [HALL, LIVING, SWITCH, PRINTER, BOX, DECK, FRONT, BACK]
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
    devices, consoles, others = house["devices"], house["consoles"], house["others"]
    away, locks = house["away"], house["locks"]
    assert isinstance(devices, list), "the house holds its devices as a list"
    assert isinstance(consoles, list), "the house holds its consoles as a list"
    assert isinstance(others, list), "the house holds its printer and box as a list"
    assert isinstance(away, list), "the house holds its consoles away as a list"
    assert isinstance(locks, list), "the house holds its locks as a list"
    for device in [*devices, *consoles, *others, *away, *locks]:
        for told in (device, device.get("thermostat") or {}, device.get("television") or {}):
            for field in ("read_at", "since"):
                at = told.get(field)
                if isinstance(at, int):
                    told[field] = at + delta
    return {"device": [*devices, *consoles, *others], "away": away, "lock": locks}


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
def acting_served(tmp_path: Path, net_daemon: StandIn) -> Iterator[Served]:
    """Serve the page as a machine does: net's feed takes its acts from a proven browser."""
    feed = {
        "socket": str(net_daemon.path),
        "kinds": json.loads(os.environ["NET_KINDS"]),
        "acts": json.loads(os.environ["NET_ACTS"]),
    }
    mounts = {"home": os.environ["HOME_SITE"]}
    proving = proving_in(tmp_path)
    with serving(tmp_path, mounts, {"net": feed}, acting=ACTING, proving=proving) as served:
        yield served


@pytest.fixture
def acting(browser: Browser, acting_served: Served, tmp_path: Path) -> Iterator[Page]:
    """Open the page under its plain name and hand it over once its browser is proven."""
    root, _ = acting_served
    opened = Opened(browser, f"{root}home/", SIZES[-1], "dark", follows_the_proving_link)
    try:
        proves(tmp_path, opened.page)
        expect(foot(opened.page), "the page never said its browser is proven").to_contain_text(
            "This browser is proven as yours.", timeout=PACE_MS
        )
        reads_whole(opened.page)
        yield opened.page
    finally:
        opened.close()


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


def foot(page: Page) -> Locator:
    """Find the page's foot, where it says how it stands and what became of a press."""
    return page.locator(".foot")


def home(device: str, **asked: str) -> dict[str, object]:
    """Give net's own ask the server passes on for `device`, as the launcher's rows ask it."""
    return {"ask": "home", **asked, "device": device}


def line(of: Locator) -> Locator:
    """Find the row `of`'s own line, which is pressed, apart from what the row holds once open."""
    return of.locator(":scope > :is(.line, .kid)")


def reads_whole(page: Page) -> None:
    """Read the page live and shown, the house drawn at rest."""
    expect(page.locator("#asof"), "the home page never said it was live").to_have_attribute(
        "data-state", "live", timeout=PACE_MS
    )
    expect(page.locator("#outline > [role=treeitem]"), "the house wasn't drawn").to_have_count(
        len(ROWS), timeout=PACE_MS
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
    """At rest the outline is each device net asks itself, the locks last, and nothing else."""
    ids = home_page.evaluate(
        "() => [...document.querySelectorAll('#outline > [role=treeitem]')]"
        ".map((r) => r.dataset.id)"
    )
    assert ids == ROWS, f"the house drew {ids}"
    expect(line(row(home_page, PRINTER)), "the printer's low ink went unsaid").to_contain_text(
        "black ink low"
    )
    expect(line(row(home_page, BACK)), "the silent lock wasn't said silent").to_contain_text(
        "not answering"
    )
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


def test_a_proven_page_on_the_acting_name_asks_net_to_set_a_value_and_says_it_done(
    acting: Page, acting_served: Served, net_daemon: StandIn
) -> None:
    """Opened under a plain name it goes where it acts; a press then asks net, as net asks."""
    root, _ = acting_served
    there = root.replace("sites.localhost", ACTING)
    assert acting.url.startswith(f"{there}home/"), f"the page stayed at {acting.url}"
    assert acting.evaluate("globalThis.followed") == [PROVE], "the link wasn't followed once"
    expect(foot(acting), "the foot didn't say a press acts").to_contain_text(
        "A press on a value asks net to set it"
    )
    opened(acting, HALL, f"{HALL} mode")
    line(row(acting, f"{HALL} mode cool")).click()
    expect(foot(acting), "the foot never said the mode was set").to_contain_text(
        "Set Hall's mode to Cool: done.", timeout=PACE_MS
    )
    assert net_daemon.steers == [home(HALL, do="set", control="mode", to="cool")]


def test_an_unlock_is_asked_only_at_a_second_press(
    acting: Page, net_daemon: StandIn, tmp_path: Path
) -> None:
    """A first press on Unlocked says what a second does and asks nothing; the second asks.

    Each unlock spends the browser's proving, so a second asks it proven anew, and goes once
    it is.
    """
    opened(acting, FRONT, f"{FRONT} bolt")
    unlocked = line(row(acting, f"{FRONT} bolt unlocked"))
    unlocked.click()
    expect(foot(acting), "a first press didn't ask for a second").to_contain_text(
        "Press it again to unlock Front Door; that opens the door.", timeout=PACE_MS
    )
    assert net_daemon.steers == [], "an unlock was asked at its first press"
    unlocked.click()
    expect(foot(acting), "the foot never said the door was unlocked").to_contain_text(
        "Unlock Front Door: done.", timeout=PACE_MS
    )
    unlock = home(FRONT, do="set", control="bolt", to="unlocked")
    assert net_daemon.steers == [unlock]
    unlocked.click()
    unlocked.click()
    expect(foot(acting), "a second unlock didn't ask the browser proven anew").to_contain_text(
        "To unlock Front Door, this browser is proven again first", timeout=PACE_MS
    )
    assert net_daemon.steers == [unlock], "an unlock was asked on a proving already spent"
    proves(tmp_path, acting, followed=2)
    unlocked.click()
    unlocked.click()
    expect(foot(acting), "an unlock on a fresh proving wasn't done").to_contain_text(
        "Unlock Front Door: done.", timeout=PACE_MS
    )
    assert net_daemon.steers == [unlock, unlock]


def test_what_net_refuses_is_said_in_its_own_words(acting: Page, net_daemon: StandIn) -> None:
    """A press net refuses says net's words at the foot, and nothing of it done."""
    net_daemon.refuses = "the TV didn't answer its remote"
    opened(acting, LIVING, f"{LIVING} remote")
    line(row(acting, f"{LIVING} remote volume-up")).click()
    expect(foot(acting), "net's refusal went unsaid").to_contain_text(
        "the TV didn't answer its remote", timeout=PACE_MS
    )
    expect(foot(acting), "a refused press was said done").not_to_contain_text("done.")
    assert net_daemon.steers == [home(LIVING, do="press", key="volume-up")]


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
        states = (
            (HALL, f"{HALL} mode"),
            (LIVING, f"{LIVING} apps"),
            (DECK,),
            (PRINTER,),
            (FRONT, f"{FRONT} bolt"),
        )
        for state in states:
            opened(tab.page, *state)
            for probe in OPENED_PROBES:
                found = tab.probed(probe)
                assert found == [], f"{probe} on {state} at {size} in the {look} look found {found}"
        wide = tab.page.evaluate("() => document.documentElement.scrollWidth - innerWidth")
        assert wide <= 0, f"the page is {wide} px wider than its window at {size}"
    finally:
        tab.close()
