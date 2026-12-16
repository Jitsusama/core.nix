"""The network page reads live from net and the node, through the sites' server, in a browser.

The page is the one Nix builds, served by the real local-sites server beside a
stand-in net daemon and a stand-in node (modules/local-sites/tests/
stand_in_daemon.py), holding a made-up house record for record as net would
serve it, which net's own tests hold it to (net.json: three storeys, a wired
join and a Wi-Fi one with no rate, a faint device, a busy radio, a channel
losing data, a wide channel with no number, two channels switched off and a
device heard on no link) and the one machine mycelium runs on there with two
cells (node.json), each feed trimmed to the kinds home.nix declares (NET_KINDS,
NODE_KINDS). The house's times are moved to the test's own now, so its ages
read as the drawing's do. It must say it's live with the house drawn as one
outline, a storey a row, then the line in, each window by how its device is
heard; open a storey in place to what is worth a look there and its devices,
and a device inside it to its trace, across at a desk and down the page on a
phone, the same way lit through the house's joins; say nothing under a hop
with no rate; open a device with no way out to no trace, saying so first; open
the line in to its channels, the one losing data gold, a wide one wider, one
switched off undrawn and one with no reading hollow, and offer the modem's
page where its pages answer; say no figure, and never idle, on a read where
eero counted none; say once, where the reader looks, that the house is as eero
last read it and why, at the foot while a name is being found, eero's reason
once where a name is found over no device at all, and that the modem isn't
answering, its router's storey still reaching it; turn the head's
Find into what is typed and the outline into the devices that match, Return
going to the first where it is in the house, a step out letting go of a find
held over what is open, a find emptied by hand putting the cursor back and a
find of spaces alone holding nothing; set every mark on the first line of its
words and end every figure at the page's one far edge; answer its keys, and a
key tapped in the list of keys, which is one stop for Tab; give the cursor to
a pointer that moved and never to a still one; open a device named in the
address, its storey with it, as it loads and as the address changes, say of
one that isn't there that no device has that name, while that is so and never
by the name asked for, and never open it later; in the round before eero has
written say in the house's place why no device is drawn, an address then
waiting for the house, said nothing of at the foot and spent by the reader's
own key or press; say what is open in the address; scroll a short window
only as far as shows what was opened; draw a name anyone on the Wi-Fi chose as
words; drop a device that goes, follow one carried to another floor, and
follow the node's cells; write nothing again for a record that changes no row,
for a round of net that moves only when a thing was read, or for a minute
passing, telling its ages in place, each given its own moment whatever the one
before it holds, and through a redraw keep the cursor, its sprig still, and
focus on a way out or a row's own line; keep what is open and the cursor
through a net that starts again and a round without eero, the cursor left
where the reader's own key, pointer or address put it meanwhile; move
nothing where less motion is asked for, and fold a shutting row away where it
isn't; say broken when net stops and live again when it's back, stale when the
server goes, and no figure as now through either, and in the outline's place,
at its whole measure, why it draws nothing when net never answers or names no
device; show a first visit held unseen at a reader's first Tab, key or press,
the press only showing it, and at its cap when nothing draws or its script
never runs; stand to the measures of the look at a desk's window and a
phone's; keep to its budget; and pass the web-design skill's page checks and
its pixels probes at a phone's width and a desk's in both looks, at rest and
with each row open. Anything the page logs fails it, but for the browser's own
lines once the test takes the server away.
The server, the browser and the tab are modules/local-sites/tests/live_page.py's.

Long because each case is one thing the page does, on the same server, stand-ins
and browser, and the fixtures that start them live here alone.
"""

import json
import os
import re
import time
from datetime import datetime, timedelta
from pathlib import Path
from typing import TYPE_CHECKING

import live_page
import pytest
from live_page import (
    DESK,
    LOOKS,
    PHONE,
    SIZES,
    Budget,
    Opened,
    Served,
    close_every,
    serving,
)
from playwright.sync_api import Browser, Locator, Page, expect
from stand_in_daemon import StandIn

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator

HERE = Path(__file__).parent
# The page draws on the frame after a record moves, so a change must show well inside this.
PACE_MS = 6000
# The server watches a gone daemon again every 2 seconds, so its return shows inside this.
BACK_MS = 15000
# A page that dropped what it drew on a change shows it within a redraw, and one that lost its
# server tries again a second on (feed.ts); waiting this long lets both happen first.
REDRAWN_MS = 2500
# How far two measures may stand apart and still be one edge or one line: a pixel's rounding.
WITHIN = 1.5
# The minus sign the page sets before a signal, rather than a hyphen.
MINUS = "\u2212"
# The classes draw.ts and the kit's walk mark a row with.
OPEN = re.compile(r"\bopen\b")
LIT = re.compile(r"\blit\b")
STAYED = re.compile(r"\bstill\b")
# The house's own, by the ids net gives them in net.json.
UPSTAIRS, MAIN, BASEMENT = "eero:3", "eero:2", "eero:1"
KESTREL = "mac:00:00:5e:00:53:20"
PRINTER = "mac:00:00:5e:00:53:10"
# The thermostat upstairs, which net asks itself, so its row says its temperature and a mark.
OFFICE = "mac:00:00:5e:00:53:11"
TERN = "mac:00:00:5e:00:53:21"
WREN = "mac:00:00:5e:00:53:22"
# The game console off the network, which the house says under its storeys.
DECK = "mac:00:00:5e:00:53:50"
# A device anyone on the Wi-Fi may name, with markup in the name it chose.
TV = "mac:00:00:5e:00:53:30"
TV_NAME = "<b>Den</b> TV"
# The printer's one link, which goes when it does, as net keys it.
PRINTER_LINK = f"link:{UPSTAIRS}|{PRINTER}"
# Each top row of the house at rest, in order, by what names it.
HOUSE = [("storey", UPSTAIRS), ("storey", MAIN), ("storey", BASEMENT), ("line",)]
# The devices of the house a find looks through, and those of them whose names hold a t.
DEVICES = 7
WITH_A_T = 5
# What a first visit to the network page may cost, drawn from the stand-in's house at rest: three
# storeys and the line in, as measured with the kit's list of keys, a sheet, a script and an
# attribute that cost 4,090 bytes, and a thermostat's and a TV's own marks, words and facts that
# cost 6,383, its groups in columns: 38 files, 493.8 KB (505,690 bytes), 164 elements. Before the
# page was redrawn as a house it was held to 36 files, 505 KB and 335 elements. Its files sit at
# what the page asks for now, on purpose, since each module is one more a first visit waits on: the
# page, three faces, the theme's two sheets, the kit's two and the page's three, the sprig the
# page's sheet masks its cursor with, eight of the kit's modules, the outline's rows and its walk
# among them, and the page's eighteen. The kilobytes are those files' bodies, 332 of them the three
# faces, with 1,190 bytes of room, so a line more in a kit module this page loads, or a compiler
# writing the same module a few bytes longer, passes, and a module or a face more doesn't. The
# elements are 68 in the list of keys and its switch, 24 in the document's head, 24 in the page's
# head, 58 in the outline's four rows and their drawings and 11 round them, with two of room.
# The quiet line of game consoles off the network, its watch, drawing and sheet, brought the
# kilobytes to 495.5 (507,398 bytes) on 14 December 2026, before the few hundred more that draw
# it only while its feed is live, so they're held at 497, about a kilobyte of room again.
# On 15 December 2026 a press and the pointer on a row moved out of the page's own module into
# the kit's pressed.ts, shared with the home page and loaded by no page that hears neither, so
# the same bytes come as one file more: 39. The list of keys' row for c, to a thermostat's or a
# TV's place on the home page, is four elements more the same day; with its way in facts.ts and
# its key, a first visit measured 497.2 KB (509,168 bytes), so they're held at 498.
BUDGET = Budget(files=39, kilobytes=498, elements=191)
# What stands in the outline's place while it draws no row.
UNANSWERED = "Net isn't answering, so no device is drawn."
NAMELESS = "Net is answering, and has named no device yet."
# The foot once the house is read: live, since when, and where it was read from.
READ_FROM = re.compile(r"^Live since \d\d:\d\d\. Read from eero, the modem and the switch\.$")


def at_now(
    house: dict[str, object],
) -> tuple[dict[str, list[dict[str, object]]], list[str], list[dict[str, object]]]:
    """Give `house`'s records by kind, each time in them moved from its made-up now to this one.

    The house says its ages against a fixed moment, so the node tests read them
    whole; the page reads the clock, so here each is carried to the present. What
    it says the round before eero has written tells otherwise is carried too, and
    given after them: the keys gone then, and the records told otherwise.
    """
    made_up = house["now"]
    assert isinstance(made_up, int), "the house says the moment its times are told against"
    delta = int(time.time()) - made_up

    def moved(written: str) -> str:
        # As eero writes a moment: to the thousandth of a second or the millionth, in UTC.
        at = datetime.fromisoformat(written) + timedelta(seconds=delta)
        return at.isoformat().replace("+00:00", "Z")

    def carried(told: dict[str, object], fields: tuple[str, ...]) -> None:
        # net tells a time it doesn't have as null, which stays so.
        for field in fields:
            at = told.get(field)
            if isinstance(at, int):
                told[field] = at + delta

    kinds = house["kinds"]
    assert isinstance(kinds, dict), "the house holds its records by kind"
    before = house["before_eero"]
    assert isinstance(before, dict), "the house says what the round before eero tells otherwise"
    for records in [*kinds.values(), before["told"]]:
        for record in records:
            carried(record, ("read_at", "since", "measured_at"))
            carried(record.get("speed") or {}, ("busiest_down_at", "busiest_up_at"))
            said = record.get("detail", {}).get("eero", {})
            for field in ("first_seen", "last_active"):
                if field in said:
                    said[field] = moved(said[field])
    return kinds, before["gone"], before["told"]


@pytest.fixture
def net_daemon(tmp_path: Path) -> Iterator[StandIn]:
    house, _, _ = at_now(json.loads((HERE / "net.json").read_text()))
    stand_in = StandIn(tmp_path / "net.sock", "net", house).start()
    yield stand_in
    stand_in.leave()


@pytest.fixture
def mycelium_node(tmp_path: Path) -> Iterator[StandIn]:
    node = json.loads((HERE / "node.json").read_text())["kinds"]
    stand_in = StandIn(tmp_path / "node.sock", "node", node).start()
    yield stand_in
    stand_in.leave()


def feeds_of(net: StandIn, node: StandIn) -> dict[str, object]:
    """Give the server's feeds from `net` and `node`, trimmed to the kinds home.nix declares."""
    return {
        "net": {"socket": str(net.path), "kinds": json.loads(os.environ["NET_KINDS"])},
        "node": {"socket": str(node.path), "kinds": json.loads(os.environ["NODE_KINDS"])},
    }


@pytest.fixture
def network_served(tmp_path: Path, net_daemon: StandIn, mycelium_node: StandIn) -> Iterator[Served]:
    feeds = feeds_of(net_daemon, mycelium_node)
    with serving(tmp_path, {"network": os.environ["NETWORK_SITE"]}, feeds) as served:
        yield served


@pytest.fixture
def network_opened(browser: Browser, network_served: Served) -> Iterator[Opened]:
    root, _ = network_served
    opened = Opened(browser, f"{root}network/", SIZES[-1], "dark")
    yield opened
    opened.close()


@pytest.fixture
def network_page(network_opened: Opened) -> Page:
    reads_whole(network_opened.page)
    return network_opened.page


@pytest.fixture(params=SIZES, ids=["phone", "desk"])
def house_page(
    request: pytest.FixtureRequest, browser: Browser, network_served: Served
) -> Iterator[Page]:
    """Read the page whole at a phone's window and at a desk's, for what the drawing shows."""
    root, _ = network_served
    opened = Opened(browser, f"{root}network/", request.param, "dark")
    try:
        opened.first(reads_whole)
        yield opened.page
    finally:
        opened.close()


def says_it_stands(page: Page, state: str, timeout: int = PACE_MS) -> None:
    """Expect the foot to say the page stands as `state`."""
    expect(page.locator("#asof"), f"the network page never said it was {state}").to_have_attribute(
        "data-state", state, timeout=timeout
    )


def named(*parts: str) -> str:
    """Give the name the page's outline.ts gives a row: its kind, then what tells it apart."""
    return json.dumps(parts, separators=(",", ":"), ensure_ascii=False)


def row(page: Page, *parts: str) -> Locator:
    """Find the row named by `parts`, wherever in the outline it is drawn."""
    # A name is quoted as a string of a style sheet is, which escapes as JSON does here.
    quoted = json.dumps(named(*parts), ensure_ascii=False)
    return page.locator(f"#outline [role=treeitem][data-id={quoted}]")


def storey(page: Page, point: str) -> Locator:
    """Find the row of the storey whose Wi-Fi point net names `point`."""
    return row(page, "storey", point)


def device(page: Page, key: str) -> Locator:
    """Find the row of the device net names `key`."""
    return row(page, "device", key)


def line(of: Locator) -> Locator:
    """Find the row `of`'s own line, which is pressed, apart from what the row holds once open."""
    return of.locator(":scope > :is(.line, .kid)")


def cursor(page: Page) -> Locator:
    """Find the row the cursor is on."""
    return page.locator("#outline [role=treeitem].here")


def drawn_rows(page: Page) -> list[str]:
    """Give the id of every row the outline draws, in the order the eye reads them."""
    ids: list[str] = page.evaluate(
        "() => [...document.querySelectorAll('#outline [role=treeitem]')].map((r) => r.dataset.id)"
    )
    return ids


def reads_whole(page: Page) -> None:
    """Read the page live and shown, the house drawn at rest with every feed's answer in it."""
    says_it_stands(page, "live")
    expect(page.locator("#outline > [role=treeitem]"), "the house wasn't drawn").to_have_count(
        len(HOUSE), timeout=PACE_MS
    )
    expect(page.locator("#asof"), "the foot didn't say where it was read from").to_have_text(
        READ_FROM, timeout=PACE_MS
    )
    page.evaluate("document.fonts.ready.then(() => true)")


def settled(page: Page) -> None:
    """Wait until nothing on the page is still travelling, so a measure reads it at rest."""
    page.wait_for_function("() => document.getAnimations().length === 0")


def opened_to(page: Page, state: str) -> None:
    """Open the outline, at rest, to one of the drawing's states by pressing its rows."""
    steps: dict[str, list[tuple[str, ...]]] = {
        "rest": [],
        "open": [("storey", UPSTAIRS)],
        "deep": [("storey", UPSTAIRS), ("device", KESTREL)],
        "line": [("line",)],
        "norate": [("storey", UPSTAIRS), ("device", OFFICE)],
        "nopath": [("storey", BASEMENT), ("device", WREN)],
    }
    for parts in steps[state]:
        # A row already open is left so: a second press would shut it.
        if OPEN.search(row(page, *parts).get_attribute("class") or "") is None:
            line(row(page, *parts)).click()
        expect(row(page, *parts), f"a press didn't open {parts}").to_have_class(OPEN)
    settled(page)


def test_the_house_is_drawn_live_as_one_outline(house_page: Page) -> None:
    """At rest the outline is the house: a storey a row, then the line in."""
    assert drawn_rows(house_page) == [named(*parts) for parts in HOUSE]
    said = [
        " ".join(text.split()) for text in house_page.locator("#outline .line").all_inner_texts()
    ]
    assert said == [
        "Upstairs 3 devices · its 2.4 GHz radio is busy 42.7 Mb/s now",
        "Main floor 2 devices 6.70 Mb/s now",
        "Basement 2 devices · the router 800 kb/s now",
        "The line in Example ISP · one channel is losing data 50.2 Mb/s now",
    ], said
    expect(cursor(house_page), "the cursor didn't open on the first row").to_have_attribute(
        "data-id", named("storey", UPSTAIRS)
    )
    expect(house_page.locator("#outline [role=group]"), "a row opened unasked").to_have_count(0)
    expect(
        house_page.locator("#outline"), "an outline at rest said something was open"
    ).to_have_class("ol")


# Each storey's windows, by how each is drawn: lit, lit whole where busy, hollow where faint;
# and whether the storey wears the roof, lies under the ground and shows its diamond.
WINDOWS = """() => [...document.querySelectorAll("#outline > .floor:not(.line-in)")].map(
  (floor) => ({
    windows: [...floor.querySelectorAll(":scope > .line .storey rect:not(.wall)")].map(
      (each) => each.getAttribute("class"),
    ),
    roof: floor.querySelector(":scope > .line .storey path.wall") !== null,
    ground: floor.querySelector(":scope > .line .storey .earth") !== null,
    worth: floor.querySelector(":scope > .line .storey .worth") !== null,
  }),
)"""


def test_a_window_is_lit_for_each_device_heard_on_its_floor(house_page: Page) -> None:
    """A storey's windows are its devices: lit, brighter when busy, hollow when faintly heard."""
    assert house_page.evaluate(WINDOWS) == [
        {"windows": ["faint", "lit busy", "lit"], "roof": True, "ground": False, "worth": True},
        {"windows": ["lit", "lit busy"], "roof": False, "ground": False, "worth": False},
        {"windows": ["lit", "lit"], "roof": False, "ground": True, "worth": False},
    ]
    gold = house_page.evaluate(
        """() => {
          const look = (selector) => getComputedStyle(document.querySelector(selector));
          return [look(".storey .faint").stroke, look(".storey .worth").fill, look(".asks").color];
        }"""
    )
    assert len(set(gold)) == 1, f"what is worth a look is drawn in more than one colour: {gold}"


# Twelve more devices heard on the top storey, as net tells one and its link.
CROWD = [f"mac:00:00:5e:00:53:{at + 0xA0:02x}" for at in range(12)]
# Each window of the top storey against its walls: how many stand outside them, and in how
# many rows they stand.
WINDOWS_WITHIN = """() => {
  const storey = document.querySelector("#outline > .floor:first-child > .line .storey");
  const walls = storey.querySelector("rect.wall").getBoundingClientRect();
  const windows = [...storey.querySelectorAll("rect:not(.wall)")].map((each) =>
    each.getBoundingClientRect(),
  );
  return {
    count: windows.length,
    rows: new Set(windows.map((each) => Math.round(each.top))).size,
    outside: windows.filter(
      (each) =>
        each.left < walls.left ||
        each.right > walls.right ||
        each.top < walls.top ||
        each.bottom > walls.bottom,
    ).length,
  };
}"""


def test_a_floor_of_fifteen_devices_wraps_its_windows_inside_its_walls(
    house_page: Page, net_daemon: StandIn
) -> None:
    """Past fourteen devices a storey's windows wrap to a third row of seven, and none spills."""
    net_daemon.tell(
        "device",
        [
            {
                "key": f"device:{each}",
                "kind": "device",
                "id": each,
                "name": f"Lamp {at}",
                "roles": ["client"],
                "source": "eero",
                "path": {"through": [UPSTAIRS, MAIN, BASEMENT, "modem"]},
            }
            for at, each in enumerate(CROWD)
        ],
    )
    net_daemon.tell(
        "link",
        [
            {
                "key": f"link:{UPSTAIRS}|{each}",
                "kind": "link",
                "a": {"device": each, "radio": "2.4 GHz"},
                "b": {"device": UPSTAIRS, "radio": "2.4 GHz"},
                "medium": "wifi",
            }
            for each in CROWD
        ],
    )
    upstairs = storey(house_page, UPSTAIRS)
    expect(upstairs.locator(":scope > .line .says")).to_contain_text("15 devices", timeout=PACE_MS)
    assert house_page.evaluate(WINDOWS_WITHIN) == {"count": 15, "rows": 3, "outside": 0}
    opened_to(house_page, "open")
    expect(upstairs.locator(":scope > [role=group] > .device")).to_have_count(15)
    wide = house_page.evaluate("() => document.documentElement.scrollWidth - innerWidth")
    assert wide <= 0, f"fifteen devices widened the page by {wide} px"


# How the join under each storey is drawn: its line's style, or none where none is drawn.
JOINS = """() => [...document.querySelectorAll("#outline > .floor")].map((floor) => {
  const join = getComputedStyle(floor.querySelector(":scope > .line"), "::after");
  return join.content === "none" ? "none" : join.borderInlineStartStyle;
})"""


def test_the_join_between_storeys_is_whole_for_a_wire_and_dashed_for_wifi(
    house_page: Page,
) -> None:
    """Upstairs reaches the main floor by Wi-Fi and the rest go by wire; nothing joins past them."""
    assert house_page.evaluate(JOINS) == ["dashed", "solid", "solid", "none"]


def test_a_storey_opens_in_place_to_what_is_worth_a_look_and_its_devices(
    house_page: Page,
) -> None:
    """Opened, a storey shows what is worth a look as a row with a meter, then each device."""
    opened_to(house_page, "open")
    upstairs = storey(house_page, UPSTAIRS)
    inside = upstairs.locator(":scope > [role=group]")
    worth = inside.locator(":scope > .kid.worth")
    expect(worth, "the busy radio wasn't a row of its own").to_have_count(1)
    expect(worth.locator(".what")).to_have_text("2.4 GHz radio")
    expect(worth.locator(".num")).to_have_text("55%")
    expect(worth.locator("svg.meter"), "the busy radio drew no meter").to_have_count(1)
    expect(worth.locator(".g svg.dia"), "its diamond wasn't where a mark would be").to_have_count(1)
    said = [" ".join(text.split()) for text in inside.locator(".kid:not(.worth)").all_inner_texts()]
    assert said == [
        f"Hall printer 2.4 GHz · faint, {MINUS}78 dBm idle",
        "kestrel 5 GHz 40.5 Mb/s",
        "Office 5 GHz 21.9\u00b0",
    ], said
    heating = device(house_page, OFFICE).locator(".says svg.doing")
    expect(heating, "the thermostat didn't say it was heating by its mark").to_have_attribute(
        "aria-label", "heating"
    )
    facts = [
        " ".join(text.split()) for text in inside.locator(":scope > .facts > *").all_inner_texts()
    ]
    assert facts == ["reaches", "Main floor, by Wi-Fi on channel 36", "address", "192.168.4.3"]
    expect(
        house_page.locator("#outline"), "the outline didn't say something was open"
    ).to_have_class(re.compile(r"\bhas-open\b"))
    line(upstairs).click()
    expect(upstairs, "a second press didn't shut the storey").not_to_have_class(
        OPEN, timeout=PACE_MS
    )


# The stops of the trace drawn, each by its words and where its mark stands.
TRACE = """() => [...document.querySelectorAll("#outline .trace .hop")].map((hop) => {
  const mark = hop.querySelector(".stop").getBoundingClientRect();
  const link = getComputedStyle(hop, "::after");
  return {
    name: hop.querySelector(".what").textContent,
    by: hop.querySelector(".says").textContent,
    rate: hop.querySelector(".num").textContent,
    link: link.content === "none" ? "none" : hop.classList.contains("wifi") ? "dashed" : "whole",
    drawn: link.content === "none" ? "none" : `${link.borderTopStyle} ${link.borderLeftStyle}`,
    left: mark.left,
    top: mark.top,
  };
})"""


@pytest.mark.parametrize("size", SIZES)
def test_a_device_opens_inside_its_floor_to_its_trace(
    browser: Browser, network_served: Served, size: tuple[int, int]
) -> None:
    """A device's way out is a line of stops, across at a desk and down the page on a phone."""
    root, _ = network_served
    opened = Opened(browser, f"{root}network/", size, "dark")
    try:
        page = opened.page
        opened.first(reads_whole)
        opened_to(page, "deep")
        stops = page.evaluate(TRACE)
        assert [(stop["name"], stop["by"], stop["rate"], stop["link"]) for stop in stops] == [
            ("kestrel", "Wi-Fi, 5 GHz", "866 Mb/s", "dashed"),
            ("Upstairs", "Wi-Fi", "", "dashed"),
            ("Main floor", "wire", "1 Gb/s", "whole"),
            ("Basement", "wire", "1 Gb/s", "whole"),
            ("Modem", "cable", "940 Mb/s", "whole"),
            ("Example ISP", "", "", "none"),
        ], stops
        tops = {round(stop["top"]) for stop in stops}
        lefts = {round(stop["left"]) for stop in stops}
        if size[0] == DESK:
            assert len(tops) == 1, f"at a desk the trace's stops aren't on one line: {stops}"
            assert len(lefts) == len(stops), f"at a desk two stops stand on one another: {stops}"
            assert [stop["drawn"].split()[0] for stop in stops[:3]] == ["dashed", "dashed", "solid"]
        else:
            assert len(lefts) == 1, f"on a phone the trace's stops aren't in one column: {stops}"
            assert len(tops) == len(stops), f"on a phone two stops stand on one another: {stops}"
            assert [stop["drawn"].split()[1] for stop in stops[:3]] == ["dashed", "dashed", "solid"]
        kestrel = device(page, KESTREL)
        facts = kestrel.locator(":scope > [role=group] > .facts > *").all_inner_texts()
        assert [" ".join(text.split()) for text in facts] == [
            *("signal", f"{MINUS}52 dBm, strong"),
            *("address", "192.168.4.61"),
            *("channel", "36"),
            *("heard", "a moment ago, by eero"),
            *("joined", "12 days ago"),
            *("in the mycelium", "2 cells, 1 waiting"),
        ], facts
        way = kestrel.locator(":scope > [role=group] > .ways a")
        expect(way, "a machine of the mycelium had no way to its map").to_have_count(1)
        expect(way).to_have_attribute("href", "../mycelium/#machine=kestrel")
        expect(way).to_have_text("the mycelium map m")
    finally:
        opened.close()


# The colour and width of the join under each storey, and the page's tint as its title's turn
# wears it.
LIT_JOINS = """() => {
  return {
    tint: getComputedStyle(document.querySelector("#title em")).color,
    joins: [...document.querySelectorAll("#outline > .floor:not(.line-in)")].map((floor) => {
      const join = getComputedStyle(floor.querySelector(":scope > .line"), "::after");
      return { colour: join.borderInlineStartColor, wide: join.borderInlineStartWidth };
    }),
  };
}"""


def test_the_traced_devices_way_lights_through_the_houses_joins(house_page: Page) -> None:
    """The path a device's trace says lights each join it runs along, in the page's tint."""
    opened_to(house_page, "deep")
    for point in (UPSTAIRS, MAIN, BASEMENT):
        expect(storey(house_page, point), f"{point}'s join wasn't lit").to_have_class(LIT)
    said = house_page.evaluate(LIT_JOINS)
    assert all(join == {"colour": said["tint"], "wide": "2px"} for join in said["joins"]), said
    # A device a storey down lights only from its own storey on.
    line(storey(house_page, MAIN)).click()
    line(device(house_page, TERN)).click()
    expect(device(house_page, TERN), "tern didn't open").to_have_class(OPEN)
    expect(storey(house_page, UPSTAIRS), "a join above the device was lit").not_to_have_class(LIT)
    expect(storey(house_page, MAIN), "the device's own storey wasn't lit").to_have_class(LIT)


def test_a_hop_with_no_measured_rate_says_nothing_under_its_link(house_page: Page) -> None:
    """Upstairs reaches the main floor by a link eero gives no rate for: its kind, and no figure."""
    opened_to(house_page, "norate")
    stops = house_page.evaluate(TRACE)
    upstairs = next(stop for stop in stops if stop["name"] == "Upstairs")
    assert (upstairs["by"], upstairs["rate"], upstairs["link"]) == ("Wi-Fi", "", "dashed"), upstairs
    rate = device(house_page, OFFICE).locator(".trace .hop").nth(1).locator(".num")
    assert rate.inner_html() == "", (
        f"the hop with no rate drew {rate.inner_html()!r} under its link"
    )


def test_a_device_with_no_known_way_out_opens_to_no_trace_and_says_so_first(
    house_page: Page,
) -> None:
    """Wren is heard now on no link net can name, so it has no way out: no trace, no path lit."""
    opened_to(house_page, "nopath")
    wren = device(house_page, WREN)
    said = " ".join(line(wren).inner_text().split())
    assert said == "wren 5 GHz 800 kb/s", f"a device on no link says {said}"
    arcs = line(wren).locator(".g svg path.sig.lit")
    expect(arcs, "a device on Wi-Fi with no signal told lit an arc or a plug").to_have_count(0)
    expect(wren.locator(".trace"), "a device with no way out was traced").to_have_count(0)
    facts = wren.locator(":scope > [role=group] > .facts > *").all_inner_texts()
    assert facts[:2] == ["way out", "not known"], f"its facts open on {facts[:2]}"
    expect(house_page.locator("#outline > .floor.lit"), "a path was lit").to_have_count(0)


# The bars of each strip of the line in, by how each is drawn, how tall and how wide.
STRIPS = """() => [...document.querySelectorAll("#outline .chan")].map((strip) => ({
  said: strip.getAttribute("aria-label"),
  bars: [...strip.querySelectorAll("rect")].map((bar) => bar.getAttribute("class")),
  tall: [...strip.querySelectorAll("rect")].map((bar) => bar.getBoundingClientRect().height),
  wide: [...strip.querySelectorAll("rect")].map((bar) => bar.getBoundingClientRect().width),
  gold: [...strip.querySelectorAll("rect")].map((bar) => getComputedStyle(bar).fill),
}))"""


def test_the_line_in_opens_to_its_channels_and_its_last_test(house_page: Page) -> None:
    """Down and up are strips of the channels in use: the one losing data gold, a wide one wider."""
    opened_to(house_page, "line")
    inside = row(house_page, "line").locator(":scope > [role=group]")
    said = [" ".join(text.split()) for text in inside.locator(":scope > .kid").all_inner_texts()]
    assert said == [
        "Channel 16, down data lost past mending, in 12 days 878",
        "Down 47.2 Mb/s",
        "Up 3.00 Mb/s",
        "Last tested 2 hours ago 940 ↓ 38 ↑",
    ], said
    down, up = house_page.evaluate(STRIPS)
    assert down["said"] == "8 channels down, channel 16 losing data", down
    assert down["bars"] == ["ok", "ok", "ok", "bad", "ok", "ok", "ok", "ok"], down
    # The modem tells six channels up and has two of them switched off, which are no bars.
    assert up["said"] == "4 channels up", up
    assert up["bars"] == ["ok", "ok", "ok", "ok"], up
    # Gold as the open row's own words say what is worth a look, not a row's that stepped back.
    look = house_page.evaluate(
        "() => getComputedStyle(document.querySelector('#outline .open > .line .asks')).color"
    )
    assert down["gold"][3] == look, f"the channel losing data isn't gold: {down['gold']}"
    assert look not in down["gold"][:3] + down["gold"][4:], "another channel was drawn gold"
    assert down["tall"][3] == max(down["tall"]), down["tall"]
    # The wide channel down, which net tells with no number, stands last and wider than the rest.
    assert down["wide"][7] > 2 * max(down["wide"][:7]), f"the wide channel isn't: {down['wide']}"
    facts = [
        " ".join(text.split()) for text in inside.locator(":scope > .facts > *").all_inner_texts()
    ]
    assert facts == [
        *("the modem", "192.168.100.1, on for 12 days"),
        *("the router", "by wire from its port 1, 1 Gb/s"),
        *("read", "a moment ago, from the modem's own pages"),
    ], facts


def modem_told(net: StandIn, change: Callable[[dict[str, object]], None]) -> None:
    """Tell the house's modem again with `change` made to what it says of its line."""
    modem = dict(net.records["device"]["device:modem"])
    said = modem["modem"]
    assert isinstance(said, dict), "the stand-in's modem holds what it says of its line"
    line_said = json.loads(json.dumps(said))
    change(line_said)
    modem["modem"] = line_said
    net.tell("device", [modem])


def test_a_channel_in_use_with_no_reading_is_drawn_hollow_at_the_least_height(
    house_page: Page, net_daemon: StandIn
) -> None:
    """A channel the modem uses and gave no reading for keeps its place, hollow, and is said."""
    opened_to(house_page, "line")

    def unread(line_said: dict[str, object]) -> None:
        down = line_said["downstream"]
        assert isinstance(down, list), "the modem tells its channels down"
        down[5]["snr_db"] = None

    modem_told(net_daemon, unread)
    strip = row(house_page, "line").locator(".chan").first
    expect(strip, "the strip didn't say the channel gave no reading").to_have_attribute(
        "aria-label", "8 channels down, channel 16 losing data, 1 with no reading", timeout=PACE_MS
    )
    down, _ = house_page.evaluate(STRIPS)
    assert down["bars"][5] == "none", down
    assert down["tall"][5] == min(down["tall"]), down["tall"]
    assert down["gold"][5] == "none", f"a channel with no reading was filled: {down['gold'][5]}"


# Notes each way out a key takes from the outline, by its key and where it leads, and follows
# none: one followed would leave the page, for a map this server doesn't hold or a modem that
# isn't there.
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


def ways_taken(page: Page, *keys: str) -> list[list[str]]:
    """Press each of `keys` on the outline and give the ways out they took, none followed."""
    outline = page.locator("#outline")
    outline.evaluate(WAYS_HELD)
    outline.focus()
    for key in keys:
        page.keyboard.press(key)
    taken: list[list[str]] = page.evaluate("() => globalThis.taken")
    return taken


# Where the modem's own pages answer, from the house: the address net reads them at.
MODEMS_PAGE = "http://192.168.100.1/"


def test_the_modems_page_is_a_way_out_at_the_address_its_pages_answer_on(
    network_page: Page, net_daemon: StandIn
) -> None:
    """The way out is to where net read the modem, whatever it says its provider calls it."""
    opened_to(network_page, "line")
    way = row(network_page, "line").locator(":scope > [role=group] > .ways a")
    # The stand-in's modem says its place on its provider's network, 100.64.0.98/20.
    expect(way, "the modem's page wasn't offered").to_have_count(1)
    expect(way).to_have_attribute("href", MODEMS_PAGE)
    expect(way).to_have_text("the modem's page o")

    def bare(line_said: dict[str, object]) -> None:
        # A modem that gives no mask says a bare address there, which no browser at home opens.
        line_said["address"] = "100.64.0.98"
        # And a channel up moves, so the record is seen to be drawn: its row is written anew.
        up = line_said["upstream"]
        assert isinstance(up, list), "the modem tells its channels up"
        up[0]["power_dbmv"] = 30.0

    row(network_page, "line").evaluate("(row) => { row.dataset.kept = 'yes'; }")
    modem_told(net_daemon, bare)
    expect(
        row(network_page, "line"), "the modem's record wasn't drawn again"
    ).not_to_have_attribute("data-kept", "yes", timeout=PACE_MS)
    expect(way, "the modem's page went to what it says of itself").to_have_attribute(
        "href", MODEMS_PAGE
    )
    taken = ways_taken(network_page, "o")
    assert taken == [["o", MODEMS_PAGE]], f"o took {taken}"


def source_stopped(net: StandIn, name: str, reason: str, minutes: int = 15) -> None:
    """Tell the source `name` as not answering since `minutes` ago, for net's `reason`."""
    since = int(time.time()) - minutes * 60
    stopped = {"state": "unreachable", "read_at": since, "since": since, "reason": reason}
    net.tell("source", [{"key": f"source:{name}", **stopped}])


# Both ways net says a switch that stopped answering (net.json's `silent`, which net's own
# tests hold to what it says), each by words only it holds and the span the page takes from it.
SILENT_SWITCH = [
    pytest.param("its pages can stop", "5 d 8 h", id="where its reader looks"),
    pytest.param("eero lists its hardware address", "2 h", id="at another address"),
]
# The switch as its own reader tells it, which net tells no device for while it's silent.
SWITCH = "mac:00:00:5e:00:53:40"


def said_silent(holding: str) -> dict[str, object]:
    """Give net's concern for a silent switch whose sentence holds `holding`."""
    silent: list[dict[str, object]] = json.loads((HERE / "net.json").read_text())["silent"]
    (said,) = [record for record in silent if holding in str(record["says"])]
    return said


@pytest.mark.parametrize(("holding", "span"), SILENT_SWITCH)
def test_a_switch_that_stopped_answering_is_worth_a_look_on_the_line_in(
    network_page: Page, net_daemon: StandIn, holding: str, span: str
) -> None:
    """Net tells no device for it then: the line in says so in gold, and opened, as a row."""
    why = "its System Info page didn't answer: the connection failed"
    source_stopped(net_daemon, "switch", why, minutes=128 * 60)
    net_daemon.tell("device", gone=[f"device:{SWITCH}"])
    net_daemon.tell("concern", gone=["concern:lost:modem:downstream channel 16"])
    net_daemon.tell("concern", [said_silent(holding)])
    asks = f"The switch hasn't answered for {span}"
    shut = line(row(network_page, "line"))
    expect(shut, "the line in didn't say the switch hasn't answered").to_have_text(
        re.compile(rf"Example ISP · {asks}"), timeout=PACE_MS
    )
    expect(shut.locator(".asks"), "its silence wasn't what the row asks a look for").to_have_text(
        asks
    )
    # The foot keeps net's own reason for it: the row says how long, the foot says why.
    expect(network_page.locator("#asof")).to_have_text(
        re.compile(rf"No answer from the switch: {re.escape(why)}\.$")
    )
    shut.click()
    inside = row(network_page, "line").locator(":scope > [role=group]")
    worth = inside.locator(":scope > .kid.worth")
    expect(worth, "the silent switch wasn't a row of its own").to_have_count(1)
    expect(worth.locator(".what")).to_have_text("The switch")
    expect(worth.locator(".num")).to_have_text(span)
    said = " ".join(worth.inner_text().split())
    assert said == f"The switch hasn't answered {span}", said


def test_while_the_modems_pages_dont_answer_the_line_in_says_so_and_why(
    network_page: Page, net_daemon: StandIn
) -> None:
    """Net tells no modem then: the line in says it isn't answering, for how long and why."""
    opened_to(network_page, "deep")
    source_stopped(net_daemon, "modem", "its system page didn't answer")
    net_daemon.tell("concern", gone=["concern:lost:modem:downstream channel 16"])
    net_daemon.tell("device", gone=["device:modem"])
    shut = line(row(network_page, "line"))
    expect(shut, "the line in didn't say its modem isn't answering").to_have_text(
        re.compile(r"Example ISP · the modem isn't answering"), timeout=PACE_MS
    )
    # A way out still ends on the modem and the provider, by the router's cable to it; what
    # leaves a modem net didn't read isn't called a cable, once its record has gone too.
    leaves = network_page.locator("#outline .trace .hop").nth(4).locator(".says")
    expect(leaves, "an unread modem's way out was still a cable").to_have_text("", timeout=PACE_MS)
    stops = network_page.evaluate(TRACE)
    assert [(stop["name"], stop["by"], stop["rate"]) for stop in stops[-2:]] == [
        ("Modem", "", "940 Mb/s"),
        ("Example ISP", "", ""),
    ], stops
    for point in (UPSTAIRS, MAIN, BASEMENT):
        expect(storey(network_page, point), f"{point}'s join wasn't lit").to_have_class(LIT)
    assert network_page.evaluate(JOINS)[2] == "solid", "the router's join to the line in went"
    # The foot names it, and leaves its reason to the line in, so it is said once.
    expect(network_page.locator("#asof")).to_have_text(
        re.compile(r"Read from eero and the switch\. No answer from the modem\.$")
    )
    line(row(network_page, "line")).click()
    inside = row(network_page, "line").locator(":scope > [role=group]")
    facts = [
        " ".join(text.split()) for text in inside.locator(":scope > .facts > *").all_inner_texts()
    ]
    assert facts == ["the modem", "no answer for 15 minutes: its system page didn't answer"], facts
    expect(
        inside.locator(".chan"), "channels were drawn for a modem net didn't read"
    ).to_have_count(0)
    expect(inside.locator(".ways"), "a modem that isn't answering was offered").to_have_count(0)
    assert ways_taken(network_page, "o") == [], "o followed a way that isn't drawn"
    # Down and up say no words with no channel to draw, and their figures still end at the edge.
    figures = network_page.evaluate(MARKS_AND_FIGURES, "#outline .kid")["figures"]
    said = [each["figure"] for each in figures]
    assert {"47.2 Mb/s", "3.00 Mb/s"} <= set(said), f"down and up said no figure: {said}"
    ragged = [each for each in figures if abs(each["short"]) > WITHIN]
    assert ragged == [], f"these figures end short of the far edge: {ragged}"
    # The router's storey still says what it reaches, by the cable net still tells.
    line(storey(network_page, BASEMENT)).click()
    reaches = storey(network_page, BASEMENT).locator(":scope > [role=group] > .facts > *")
    expect(reaches, "the router's storey said nothing of what it reaches").to_have_text(
        ["reaches", "the modem, by wire", "address", "192.168.4.1"]
    )


def test_while_eero_isnt_answering_the_house_says_once_it_is_as_last_read_and_why(
    house_page: Page, net_daemon: StandIn
) -> None:
    """Net keeps the devices eero last told: one quiet line says from when, and why."""
    why = "eero's record stopped being written at its last read; see systemctl --user status net"
    source_stopped(net_daemon, "eero", why)
    said = house_page.locator("#outline > .fact.more")
    expect(said, "the house didn't say it is as eero last read it").to_have_text(
        f"The house is as eero last read it, 15 minutes ago: {why}.", timeout=PACE_MS
    )
    expect(said, "it was said more than once").to_have_count(1)
    # Under the house it speaks of, the last thing in the outline, in the quiet role, on no
    # ground, so the joins between the storeys and the line in run whole; the consoles off the
    # network are their own quiet line between the storeys and the line in.
    order = house_page.evaluate(
        "() => [...document.querySelectorAll('#outline > *')].map((each) => each.className)"
    )
    placed = [each.split()[0] for each in order]
    assert placed == ["node", "node", "node", "away", "node", "fact"], order
    quiet = house_page.evaluate(
        """() => {
          const look = (selector) => getComputedStyle(document.querySelector(selector));
          return [look("#outline > .fact.more").color === look(".foot").color,
            look("#outline > .fact.more").backgroundColor];
        }"""
    )
    assert quiet == [True, house_page.evaluate(CLEAR)], f"the line isn't quiet: {quiet}"
    figures = house_page.locator("#outline .line .when").all_inner_texts()
    assert figures == ["42.7 Mb/s", "6.70 Mb/s", "800 kb/s", "50.2 Mb/s"], (
        f"what eero last counted is still said as now: {figures}"
    )
    expect(house_page.locator("#asof")).to_have_text(
        re.compile(r"Read from the modem and the switch\. No answer from eero\.$")
    )
    wide = house_page.evaluate("() => document.documentElement.scrollWidth - innerWidth")
    assert wide <= 0, f"the line widened the page by {wide} px"
    # While a name is being found the house isn't drawn to say why, so the foot says it.
    house_page.keyboard.press("/")
    house_page.keyboard.type("print")
    expect(house_page.locator("#outline > .floor.found"), "print found nothing").to_have_count(1)
    expect(house_page.locator("#outline"), "the found rows said why").not_to_contain_text(why)
    expect(house_page.locator("#asof"), "eero's reason was said nowhere").to_have_text(
        re.compile(
            rf"Read from the modem and the switch\. No answer from eero: {re.escape(why)}\.$"
        )
    )
    house_page.keyboard.press("Escape")
    expect(said, "the house didn't say it again once the find was let go").to_have_count(1)
    expect(house_page.locator("#asof"), "the reason was said twice").to_have_text(
        re.compile(r"Read from the modem and the switch\. No answer from eero\.$")
    )
    # Answering again, the line goes and the figures are now's.
    net_daemon.tell("source", [{"key": "source:eero", "state": "answering", "reason": None}])
    expect(said, "the line stayed once eero answered").to_have_count(0, timeout=PACE_MS)
    expect(house_page.locator("#outline .line .when").first).to_have_text("42.7 Mb/s now")


def test_a_read_where_eero_counted_no_speed_says_no_figure_and_never_idle(
    house_page: Page, net_daemon: StandIn
) -> None:
    """On most reads eero gives neither way: rows say no figure, and the line in says so once."""
    uncounted: list[dict[str, object]] = []
    for key, record in net_daemon.records["device"].items():
        speed = record.get("speed")
        if isinstance(speed, dict):
            uncounted.append({"key": key, "speed": {**speed, "down_mbps": None, "up_mbps": None}})
    net_daemon.tell("device", uncounted)
    figures = house_page.locator("#outline .line .when")
    expect(figures, "the house didn't say eero counted nothing").to_have_text(
        ["", "", "", "not counted"], timeout=PACE_MS
    )
    opened_to(house_page, "open")
    said = [
        " ".join(text.split())
        for text in storey(house_page, UPSTAIRS).locator(".kid:not(.worth)").all_inner_texts()
    ]
    assert said == [
        f"Hall printer 2.4 GHz · faint, {MINUS}78 dBm",
        "kestrel 5 GHz",
        # The thermostat's figure is what net asked it, not what eero counted, so it stays.
        "Office 5 GHz 21.9\u00b0",
    ], f"a device eero counted nothing of said a figure: {said}"
    expect(house_page.locator("#outline"), "a row said idle").not_to_contain_text("idle")


# How each row off the way to what is open is drawn: how strong its drawing is, and whether
# its words stand in the quiet role, which still reads, rather than fade.
STRENGTHS = """() => {
  const quiet = getComputedStyle(document.querySelector(".foot")).color;
  const said = {};
  for (const row of document.querySelectorAll("#outline [role=treeitem]")) {
    const line = row.querySelector(":scope > :is(.line, .kid)");
    const drawing = line.querySelector(".sap, .g");
    const words = line.querySelector(".says, .rest");
    said[row.dataset.id] = {
      drawing: drawing === null ? "" : getComputedStyle(drawing).opacity,
      words: words === null || getComputedStyle(words).color !== quiet ? "said" : "quiet",
      faded: getComputedStyle(line).opacity,
    };
  }
  return said;
}"""
# A row at its whole strength: its drawing unfaded, its words in their own ink.
WHOLE = {"drawing": "1", "words": "said", "faded": "1"}


def test_find_turns_into_what_is_typed_and_the_outline_into_what_matches(
    house_page: Page,
) -> None:
    """Find in the head becomes the words typed; the outline becomes the devices like them."""
    way, finding, find = (
        house_page.locator("#find-way"),
        house_page.locator("#finding"),
        house_page.locator("#find"),
    )
    expect(finding, "the find stood before it was asked for").to_be_hidden()
    house_page.keyboard.press("/")
    expect(find, "/ didn't put the keys in the find").to_be_focused()
    expect(way, "the word Find stood beside what it turned into").to_be_hidden()
    house_page.keyboard.type("print")
    assert drawn_rows(house_page) == [named("device", PRINTER)]
    found = line(device(house_page, PRINTER))
    assert (
        " ".join(found.inner_text().split())
        == f"Hall printer Upstairs · 2.4 GHz · faint, {MINUS}78 dBm now"
    )
    expect(found.locator("mark"), "what matched wasn't marked in the name").to_have_text("print")
    expect(house_page.locator("#outline > .fact.more")).to_have_text(f"1 of {DEVICES} devices")
    expect(cursor(house_page), "the cursor wasn't on the first found").to_have_attribute(
        "data-id", named("device", PRINTER)
    )
    # Return goes to it where it is in the house: its storey opened and it inside.
    house_page.keyboard.press("Enter")
    expect(device(house_page, PRINTER), "Return didn't open the device found").to_have_class(OPEN)
    expect(storey(house_page, UPSTAIRS), "its storey didn't open with it").to_have_class(OPEN)
    expect(finding, "the find stayed once it was used").to_be_hidden()
    expect(way, "the word Find didn't come back").to_be_visible()
    expect(house_page.locator("#outline"), "the keys didn't go back to the outline").to_be_focused()
    assert house_page.url.endswith("#device=hall-printer"), house_page.url


@pytest.mark.parametrize("held", ["field", "outline", "stop"])
def test_escape_lets_go_of_what_was_found(network_page: Page, held: str) -> None:
    """Escape in the find, Escape on the outline and a press on esc each bring the house back."""
    network_page.keyboard.press("/")
    network_page.keyboard.type("t")
    found = network_page.locator("#outline > .floor.found")
    expect(found, "t found nothing").to_have_count(WITH_A_T)
    # An arrow in the field steps through what was found, the keys staying in the field.
    network_page.keyboard.press("ArrowDown")
    expect(cursor(network_page)).to_have_attribute("data-id", named("device", KESTREL))
    expect(network_page.locator("#find")).to_be_focused()
    if held == "outline":
        network_page.locator("#outline").focus()
        network_page.keyboard.press("Escape")
    elif held == "stop":
        network_page.locator("#find-stop").click()
    else:
        network_page.keyboard.press("Escape")
    assert drawn_rows(network_page) == [named(*parts) for parts in HOUSE]
    expect(network_page.locator("#finding"), "the find stayed").to_be_hidden()
    expect(network_page.locator("#find-way"), "the word Find didn't come back").to_be_visible()
    expect(network_page.locator("#outline"), "letting go dropped the keys").to_be_focused()


def test_a_find_over_an_open_row_keeps_its_ink_and_lets_go_to_the_house_as_it_stood(
    network_page: Page,
) -> None:
    """What is open waits under a find: the found step back for nothing, a step out ends it."""
    opened_to(network_page, "deep")
    network_page.keyboard.press("/")
    network_page.keyboard.type("t")
    found = network_page.locator("#outline > .floor.found")
    expect(found, "t found nothing").to_have_count(WITH_A_T)
    said = network_page.evaluate(STRENGTHS)
    stepped_back = [name for name, drawn in said.items() if drawn != WHOLE]
    assert stepped_back == [], f"these found stepped back for a row no one sees: {stepped_back}"
    # The walk can't shut a row the find has put away, so stepping out lets go of the find
    # and the house is as it stood, the device still open; the next step out is the walk's.
    network_page.locator("#outline").focus()
    network_page.keyboard.press("-")
    expect(network_page.locator("#finding"), "stepping out kept the find").to_be_hidden()
    expect(device(network_page, KESTREL), "letting go shut what was open").to_have_class(OPEN)
    expect(cursor(network_page), "letting go left the cursor off its row").to_have_attribute(
        "data-id", named("device", KESTREL)
    )
    network_page.keyboard.press("Escape")
    expect(device(network_page, KESTREL), "Escape didn't step out a level").not_to_have_class(
        OPEN, timeout=PACE_MS
    )
    expect(storey(network_page, UPSTAIRS), "Escape stepped out two levels").to_have_class(OPEN)


@pytest.mark.parametrize("emptied_by", ["Backspace", "Space"])
def test_a_find_emptied_by_hand_puts_the_cursor_back_on_the_row_it_stood_on(
    network_page: Page, emptied_by: str
) -> None:
    """Letters typed and taken back, or typed over with a space, leave the reader on their row."""
    opened_to(network_page, "deep")
    network_page.keyboard.press("/")
    network_page.keyboard.type("t")
    expect(cursor(network_page), "typing didn't move to the first found").to_have_attribute(
        "data-id", named("device", PRINTER)
    )
    if emptied_by == "Space":
        network_page.keyboard.press("ControlOrMeta+a")
    network_page.keyboard.press(emptied_by)
    assert drawn_rows(network_page)[0] == named("storey", UPSTAIRS), "the house wasn't drawn again"
    expect(network_page.locator("#find"), "emptying the find left it").to_be_focused()
    expect(
        cursor(network_page), "an emptied find left the cursor on what it found"
    ).to_have_attribute("data-id", named("device", KESTREL))
    network_page.keyboard.press("Escape")
    expect(network_page.locator("#finding"), "Escape left the find shown").to_be_hidden()
    expect(cursor(network_page), "Escape moved the cursor off its row").to_have_attribute(
        "data-id", named("device", KESTREL)
    )
    expect(device(network_page, KESTREL), "the find shut what was open").to_have_class(OPEN)


def test_return_in_the_find_goes_to_the_first_found_whatever_row_the_cursor_was_on(
    network_page: Page,
) -> None:
    """Typing puts the cursor on the first device found, so Return goes there unlooked."""
    # The cursor is on kestrel, by the reader's own hand, and kestrel is the second found.
    opened_to(network_page, "deep")
    network_page.keyboard.press("/")
    network_page.keyboard.type("t")
    assert drawn_rows(network_page)[:2] == [named("device", PRINTER), named("device", KESTREL)]
    expect(cursor(network_page), "the cursor stayed on the row it was on").to_have_attribute(
        "data-id", named("device", PRINTER)
    )
    network_page.keyboard.press("Enter")
    expect(device(network_page, PRINTER), "Return didn't go to the first found").to_have_class(OPEN)
    assert network_page.url.endswith("#device=hall-printer"), network_page.url
    # An arrow moves it, and Return then goes where the arrow went.
    network_page.keyboard.press("/")
    network_page.keyboard.type("t")
    network_page.keyboard.press("ArrowDown")
    network_page.keyboard.press("Enter")
    expect(device(network_page, KESTREL), "Return didn't go where the arrow went").to_have_class(
        OPEN
    )


@pytest.mark.parametrize("key", ["-", "ArrowLeft", "Escape"])
def test_a_find_holding_only_spaces_holds_nothing_so_a_step_out_steps_out(
    network_page: Page, key: str
) -> None:
    """Spaces find nothing, so the house is drawn, and one press shuts what is open."""
    opened_to(network_page, "open")
    network_page.keyboard.press("/")
    network_page.keyboard.type("  ")
    assert drawn_rows(network_page)[0] == named("storey", UPSTAIRS), "spaces made a find"
    expect(storey(network_page, UPSTAIRS), "typing spaces shut the storey").to_have_class(OPEN)
    network_page.keyboard.press("Enter")
    expect(network_page.locator("#find"), "Return on spaces left the find").to_be_focused()
    network_page.locator("#outline").focus()
    # Out of the field, a find that holds no name is the word that asks for one again.
    expect(network_page.locator("#finding"), "a find of spaces stayed shown").to_be_hidden()
    expect(network_page.locator("#find-way"), "the word Find didn't come back").to_be_visible()
    network_page.keyboard.press(key)
    expect(storey(network_page, UPSTAIRS), f"the first {key} shut nothing").not_to_have_class(
        OPEN, timeout=PACE_MS
    )
    assert network_page.locator("#find").input_value() == "", "the spaces stayed in the find"


def test_return_on_the_outline_goes_to_the_device_found_under_the_cursor(
    network_page: Page,
) -> None:
    """With the keys back on the outline, Return on a row found goes to it where it is."""
    network_page.keyboard.press("/")
    network_page.keyboard.type("tern")
    expect(network_page.locator("#outline > .floor.found"), "tern wasn't found").to_have_count(1)
    network_page.locator("#outline").focus()
    network_page.keyboard.press("Enter")
    expect(device(network_page, TERN), "Return didn't open the device found").to_have_class(OPEN)
    expect(storey(network_page, MAIN), "its storey didn't open with it").to_have_class(OPEN)
    expect(network_page.locator("#finding"), "the find stayed once it was used").to_be_hidden()
    assert network_page.url.endswith("#device=tern"), network_page.url


def test_a_find_matches_by_address_and_says_when_none_does(network_page: Page) -> None:
    """An address finds its device, nothing found says so, and a press goes where Return does."""
    network_page.keyboard.press("/")
    network_page.keyboard.type("4.61")
    assert drawn_rows(network_page) == [named("device", KESTREL)]
    found = line(device(network_page, KESTREL))
    assert " ".join(found.inner_text().split()) == "kestrel Upstairs · 5 GHz · 192.168.4.61 now"
    network_page.locator("#find").fill("zzz")
    expect(network_page.locator("#outline .empty")).to_have_text("No device is named like zzz.")
    sentence_runs_the_outlines_width(network_page)
    network_page.keyboard.press("Enter")
    expect(network_page.locator("#find"), "Return on nothing found left the find").to_be_focused()
    # A press on a row found goes to it where it is, as Return does.
    network_page.locator("#find").fill("tern")
    line(device(network_page, TERN)).click()
    expect(device(network_page, TERN), "a press didn't open the device found").to_have_class(OPEN)
    expect(storey(network_page, MAIN), "its storey didn't open with it").to_have_class(OPEN)
    expect(network_page.locator("#finding"), "the find stayed once it was used").to_be_hidden()


# What boxes the find once it's shown: a fill, a shadow or an edge on any side.
FIND_BOXED = """() => {
  const style = getComputedStyle(document.querySelector("#find"));
  return {
    fill: style.backgroundColor,
    image: style.backgroundImage,
    shadow: style.boxShadow,
    edged: ["Top", "Right", "Bottom", "Left"].filter(
      (side) => Number.parseFloat(style[`border${side}Width`]) > 0,
    ),
  };
}"""
# What a fill that paints nothing computes to, read off a thing given one, since how a
# browser writes it is the browser's to say.
CLEAR = """() => {
  const unfilled = document.body.appendChild(document.createElement("span"));
  unfilled.style.backgroundColor = "transparent";
  const computed = getComputedStyle(unfilled).backgroundColor;
  unfilled.remove();
  return computed;
}"""
# Where the mark, the way home, the find and the keys stand across the head's line, each from
# its left to its right.
HEAD_SPANS = """() => [".crest-mark", ".way-home", "#finding", ".way-keys"].map((each) => {
  const box = document.querySelector(each).getBoundingClientRect();
  return [box.left, box.right];
})"""


@pytest.mark.parametrize("size", SIZES)
def test_the_find_is_the_words_typed_with_no_box_and_stays_on_the_marks_line(
    browser: Browser, network_served: Served, size: tuple[int, int]
) -> None:
    """Shown, the find is words alone on the head's line, which keeps its height and its ways."""
    root, _ = network_served
    opened = Opened(browser, f"{root}network/", size, "dark")
    try:
        page = opened.page
        opened.first(reads_whole)
        before = page.locator(".crest-line").bounding_box()
        page.keyboard.press("/")
        page.keyboard.type("hall printer")
        assert page.evaluate(FIND_BOXED) == {
            "fill": page.evaluate(CLEAR),
            "image": "none",
            "shadow": "none",
            "edged": [],
        }
        after = page.locator(".crest-line").bounding_box()
        assert before == after, f"the find moved the head's line from {before} to {after}"
        mark, home, find, keys = page.evaluate(HEAD_SPANS)
        assert mark[1] <= home[0], f"the ways out ran into the mark: {mark}, {home}"
        assert home[1] <= find[0], f"the find stands on the way home: {home}, {find}"
        assert find[1] <= keys[0], f"the find stands on the keys: {find}, {keys}"
        wide = page.evaluate("() => document.documentElement.scrollWidth - innerWidth")
        assert wide <= 0, f"the find widened the page by {wide} px at {size}"
        # A device found is a row at the storeys' level a size smaller, as the drawing set it.
        named_at = page.evaluate(
            """() => Number.parseFloat(
              getComputedStyle(document.querySelector("#outline .found > .line .name")).fontSize,
            )"""
        )
        wanted = LOOK[size[0]]["found_name_size"]
        assert abs(named_at - wanted) <= LOOK_WITHIN, (
            f"at {size} a found device's name is set at {named_at} px, not {wanted}"
        )
    finally:
        opened.close()


# Where each mark of the rows given stands against the first line of its words, and where each
# figure ends against the page's far edge: a row's mark, the middle of its name's first line,
# and its figure's right edge, with the outline's own.
MARKS_AND_FIGURES = """(rows) => {
  const firstLine = (words) => {
    const letters = document.createRange();
    letters.selectNodeContents(words);
    return letters.getClientRects()[0];
  };
  const marks = [];
  for (const each of document.querySelectorAll(rows)) {
    const mark = each.querySelector(":scope > :is(.g, .sap) svg");
    const words = each.querySelector(":scope > :is(.what, .name)");
    if (mark === null || words === null || words.textContent === "") {
      continue;
    }
    const [drawn, line] = [mark.getBoundingClientRect(), firstLine(words)];
    marks.push({
      row: words.textContent,
      mark: [drawn.top, drawn.bottom],
      line: [line.top, line.bottom],
    });
  }
  const edge = document.querySelector("#outline").getBoundingClientRect().right;
  const figures = [];
  for (const each of document.querySelectorAll("#outline :is(.line > .when, .kid > .num)")) {
    if (each.textContent !== "") {
      figures.push({ figure: each.textContent, short: edge - each.getBoundingClientRect().right });
    }
  }
  return { marks, figures };
}"""


@pytest.mark.parametrize("state", ["open", "deep", "line", "nopath"])
@pytest.mark.parametrize("size", SIZES)
def test_a_mark_sits_on_its_words_first_line_and_every_figure_ends_at_one_edge(
    browser: Browser, network_served: Served, size: tuple[int, int], state: str
) -> None:
    """One line for marks and one edge for figures, at a desk and on a phone."""
    root, _ = network_served
    opened = Opened(browser, f"{root}network/", size, "dark")
    try:
        page = opened.page
        opened.first(reads_whole)
        opened_to(page, state)
        # A trace's stops are rows only on a phone: at a desk each stands over its name.
        rows = "#outline .kid" + ("" if size[0] == DESK else ", #outline .hop")
        said = page.evaluate(MARKS_AND_FIGURES, rows)
        assert said["marks"], "no opened row drew a mark, so none was measured"
        assert said["figures"], "no row drew a figure, so none was measured"
        astray = [
            each
            for each in said["marks"]
            if not (
                each["line"][0] - WITHIN
                <= (each["mark"][0] + each["mark"][1]) / 2
                <= each["line"][1] + WITHIN
            )
        ]
        assert astray == [], f"at {size} these marks stand off their words' first line: {astray}"
        ragged = [each for each in said["figures"] if abs(each["short"]) > WITHIN]
        assert ragged == [], f"at {size} these figures end short of the far edge: {ragged}"
    finally:
        opened.close()


def test_the_keys_step_the_cursor_through_every_row_in_reading_order(network_page: Page) -> None:
    """J and k, the arrows, g and G walk every row drawn, the opened ones among them."""
    opened_to(network_page, "open")
    network_page.locator("#outline").focus()
    ids = drawn_rows(network_page)
    assert ids[:4] == [
        named("storey", UPSTAIRS),
        named("device", PRINTER),
        named("device", KESTREL),
        named("device", OFFICE),
    ], ids
    network_page.keyboard.press("g")
    walked = []
    for key in ["j", "ArrowDown", "j", "j", "k", "ArrowUp", "G", "j", "g", "k", "End", "Home"]:
        network_page.keyboard.press(key)
        walked.append(cursor(network_page).get_attribute("data-id"))
    assert walked == [
        ids[1],
        ids[2],
        ids[3],
        ids[4],
        ids[3],
        ids[2],
        ids[-1],
        ids[-1],
        ids[0],
        ids[0],
        ids[-1],
        ids[0],
    ], walked
    selected = network_page.locator("#outline [aria-selected=true]")
    expect(selected, "more than the cursor's row was said selected").to_have_count(1)
    active = network_page.locator("#outline").get_attribute("aria-activedescendant")
    assert active == cursor(network_page).get_attribute("id"), "the tree named another row active"


def test_minus_steps_out_and_with_nothing_open_goes_up_to_your_sites(network_page: Page) -> None:
    """Minus shuts the open storey and stays; pressed again it follows the way home."""
    network_page.locator("#outline").focus()
    network_page.keyboard.press("Enter")
    expect(storey(network_page, UPSTAIRS), "Return didn't open the storey").to_have_class(OPEN)
    live_page.goes_up_on_minus(network_page, ['[role="treeitem"][aria-expanded="true"]'])


def test_return_opens_and_shuts_and_stepping_out_shuts_one_level_a_press(
    network_page: Page,
) -> None:
    """Return and the right arrow open the cursor's row; -, the left arrow and Escape step out."""
    network_page.locator("#outline").focus()
    upstairs, kestrel = storey(network_page, UPSTAIRS), device(network_page, KESTREL)
    network_page.keyboard.press("Enter")
    expect(upstairs, "Return didn't open the storey").to_have_class(OPEN)
    expect(upstairs).to_have_attribute("aria-expanded", "true")
    network_page.keyboard.press("j")
    network_page.keyboard.press("j")
    network_page.keyboard.press("ArrowRight")
    expect(kestrel, "the right arrow didn't open the device").to_have_class(OPEN)
    network_page.keyboard.press("ArrowRight")
    expect(kestrel, "the right arrow shut what it opened").to_have_class(OPEN)
    for key, shut in (("-", kestrel), ("ArrowLeft", upstairs)):
        network_page.keyboard.press(key)
        expect(shut, f"{key} didn't step out").not_to_have_class(OPEN, timeout=PACE_MS)
    assert network_page.url.endswith("/network/"), f"stepping out left {network_page.url}"
    network_page.keyboard.press("Enter")
    network_page.keyboard.press("Escape")
    expect(upstairs, "Escape didn't step out").not_to_have_class(OPEN, timeout=PACE_MS)
    expect(
        cursor(network_page), "stepping out moved the cursor off the row it shut"
    ).to_have_attribute("data-id", named("storey", UPSTAIRS))


def test_opening_a_row_shuts_the_one_open_beside_it(network_page: Page) -> None:
    """One thing is open at each level: another storey, or another device on the same one."""
    opened_to(network_page, "deep")
    line(device(network_page, PRINTER)).click()
    expect(device(network_page, PRINTER), "the printer didn't open").to_have_class(OPEN)
    expect(device(network_page, KESTREL), "kestrel stayed open beside it").not_to_have_class(OPEN)
    line(row(network_page, "line")).click()
    expect(row(network_page, "line"), "the line in didn't open").to_have_class(OPEN)
    expect(storey(network_page, UPSTAIRS), "the storey stayed open beside it").not_to_have_class(
        OPEN
    )


def test_a_machines_way_out_is_the_mycelium_map_and_m_takes_it(network_page: Page) -> None:
    """Only the row open deepest shows its ways out, each worn by its key, which follows it."""
    opened_to(network_page, "deep")
    expect(network_page.locator("#outline .ways"), "ways out stood on two rows").to_have_count(1)
    taken = ways_taken(network_page, "c", "m", "o")
    assert taken == [["m", "../mycelium/#machine=kestrel"]], f"the keys took {taken}"
    # The thermostat is no machine of the mycelium, so its one way out is its place at home.
    line(device(network_page, OFFICE)).click()
    expect(device(network_page, OFFICE)).to_have_class(OPEN)
    # The ways already held are told afresh, rather than held twice by a second listener.
    network_page.evaluate("() => { globalThis.taken = []; }")
    network_page.locator("#outline").focus()
    for key in ("c", "m"):
        network_page.keyboard.press(key)
    taken = network_page.evaluate("() => globalThis.taken")
    assert taken == [["c", "../home/#device=office"]], f"the keys took {taken}"


def test_a_key_pressed_with_the_list_of_keys_up_puts_it_away_and_acts(network_page: Page) -> None:
    """The list the head's Keys shows goes at the key looked up, which acts as it does alone."""
    keys = network_page.locator("#keys")
    network_page.locator(".way-keys").click()
    expect(keys, "Keys didn't show the list").to_be_visible()
    network_page.keyboard.press("j")
    expect(keys, "j left the list up").to_be_hidden()
    expect(cursor(network_page), "j under the list didn't step").to_have_attribute(
        "data-id", named("storey", MAIN)
    )
    network_page.locator("#outline").focus()
    network_page.keyboard.press("?")
    expect(keys, "? didn't show the list").to_be_visible()
    network_page.keyboard.press("Enter")
    expect(keys, "Return left the list up").to_be_hidden()
    expect(storey(network_page, MAIN), "Return under the list didn't open the row").to_have_class(
        OPEN
    )
    network_page.keyboard.press("?")
    network_page.keyboard.press("Escape")
    expect(keys, "Escape left the list up").to_be_hidden()
    expect(storey(network_page, MAIN), "Escape on the list stepped the page out").to_have_class(
        OPEN
    )


# Where each row's own line stands.
ROWS_AT = """() => [...document.querySelectorAll("#outline [role=treeitem] > :is(.line, .kid)")]
  .map((each) => {
    const box = each.getBoundingClientRect();
    return [box.left, box.top, box.width, box.height];
  })"""
# What the cursor's own line paints round itself: a fill, a ground, a shadow, an edge or a ring.
CURSOR_PAINTS = """() => {
  const line = document.querySelector("#outline .here > :is(.line, .kid)");
  const style = getComputedStyle(line);
  return {
    fill: style.backgroundColor,
    ground: style.backgroundImage,
    shadow: style.boxShadow,
    edges: ["Top", "Right", "Bottom", "Left"].filter(
      (side) => Number.parseFloat(style[`border${side}Width`]) > 0,
    ),
    ring: style.outlineStyle,
  };
}"""
# A line that paints none of them, but for its fill, which is CLEAR's to say.
UNPAINTED = {"ground": "none", "shadow": "none", "edges": [], "ring": "none"}


def test_a_pointer_moved_onto_a_row_gives_it_the_cursor_and_nothing_else(
    network_page: Page,
) -> None:
    """A pointer moving onto a row moves the cursor there as a key does; no row is moved by it."""
    before = network_page.evaluate(ROWS_AT)
    # The pointer comes from somewhere: over the head, then down onto the row.
    network_page.mouse.move(*middle_of(network_page.locator("#title")))
    network_page.mouse.move(*middle_of(line(storey(network_page, BASEMENT))))
    expect(cursor(network_page), "the pointer didn't take the cursor").to_have_attribute(
        "data-id", named("storey", BASEMENT)
    )
    expect(storey(network_page, BASEMENT), "its sprig didn't come in").not_to_have_class(STAYED)
    assert network_page.evaluate(ROWS_AT) == before, "moving the cursor moved a row"
    paints = network_page.evaluate(CURSOR_PAINTS)
    unpainted = {**UNPAINTED, "fill": network_page.evaluate(CLEAR)}
    assert paints == unpainted, f"the row under the cursor paints {paints}"


# Tells the outline of a pointer's move at a point, as a browser does for a pointer that sits
# still while the page under it is drawn again or scrolls: a move that goes nowhere.
MOVE_TOLD = """([x, y]) => {
  const under = document.elementFromPoint(x, y);
  under.dispatchEvent(
    new PointerEvent("pointermove", { clientX: x, clientY: y, bubbles: true, composed: true }),
  );
  return under.closest("[role=treeitem]")?.dataset.id ?? null;
}"""


def middle_of(of: Locator) -> tuple[float, float]:
    """Give the point at the middle of `of`, in the window."""
    box = of.bounding_box()
    assert box is not None, "what the pointer goes to isn't drawn"
    return (box["x"] + box["width"] / 2, box["y"] + box["height"] / 2)


def test_a_pointer_sitting_still_while_the_page_redraws_takes_no_cursor(
    network_page: Page, net_daemon: StandIn
) -> None:
    """A move told of a pointer that hasn't moved leaves the cursor where a key put it."""
    middle = middle_of(line(storey(network_page, BASEMENT)))
    at = (round(middle[0]), round(middle[1]))
    # A pointer parked over a row since before the page loaded has moved nowhere: whatever
    # move is first told of it, by the browser as the rows are drawn under it or as they
    # shift, only says where it is.
    network_page.mouse.move(*at)
    network_page.reload()
    reads_whole(network_page)
    under = network_page.evaluate(MOVE_TOLD, list(at))
    assert under == named("storey", BASEMENT), f"the pointer sat over {under}, proving nothing"
    expect(
        cursor(network_page), "a pointer parked since the load took the cursor"
    ).to_have_attribute("data-id", named("storey", UPSTAIRS))
    network_page.mouse.move(at[0] + 2, at[1])
    network_page.mouse.move(*at)
    expect(cursor(network_page), "the pointer didn't take the cursor").to_have_attribute(
        "data-id", named("storey", BASEMENT)
    )
    network_page.keyboard.press("k")
    expect(cursor(network_page), "k didn't step to the main floor").to_have_attribute(
        "data-id", named("storey", MAIN)
    )
    # The house is drawn again under the pointer: a device above goes, and the rows stay put.
    net_daemon.tell("link", gone=[PRINTER_LINK])
    net_daemon.tell("device", gone=[f"device:{PRINTER}"])
    expect(storey(network_page, UPSTAIRS).locator(":scope > .line .says")).to_contain_text(
        "2 devices", timeout=PACE_MS
    )
    under = network_page.evaluate(MOVE_TOLD, list(at))
    assert under == named("storey", BASEMENT), (
        f"the pointer sat over {under}, not the basement, proving nothing"
    )
    expect(cursor(network_page), "a pointer that sat still took the cursor").to_have_attribute(
        "data-id", named("storey", MAIN)
    )
    # The same pointer, moved a little along the same row, is the reader's again.
    network_page.mouse.move(at[0] + 2, at[1])
    expect(cursor(network_page), "the pointer, moved, didn't bring the cursor").to_have_attribute(
        "data-id", named("storey", BASEMENT)
    )


def test_an_address_naming_a_device_opens_its_floor_and_the_device_inside_it(
    browser: Browser, network_served: Served
) -> None:
    """#device=NAME opens that device where it is, by its name or by net's id, as others link it."""
    root, _ = network_served
    for address, key, holder in [
        ("#device=kestrel", KESTREL, UPSTAIRS),
        ("#device=mac%3A00%3A00%3A5e%3A00%3A53%3A21", TERN, MAIN),
        ("#host=kestrel", KESTREL, UPSTAIRS),
        ("#device=wren", WREN, BASEMENT),
    ]:
        opened = Opened(browser, f"{root}network/{address}", SIZES[-1], "dark")
        try:
            page = opened.page
            says_it_stands(page, "live")
            expect(device(page, key), f"{address} didn't open its device").to_have_class(
                OPEN, timeout=PACE_MS
            )
            expect(storey(page, holder), f"{address} didn't open what holds it").to_have_class(OPEN)
            expect(cursor(page), f"{address} left the cursor elsewhere").to_have_attribute(
                "data-id", named("device", key)
            )
            expect(page.locator("#asof"), "a landing that landed said something").to_have_text(
                READ_FROM
            )
        finally:
            opened.close()


# A laptop that is off, as net tells one once it's heard again: a client on the main floor.
OSPREY = "mac:00:00:5e:00:53:24"
NOT_THERE = "No device here now has the name this address gives."


def osprey_heard(net: StandIn) -> None:
    """Tell the stand-in a device named osprey, heard on the main floor, and its link."""
    net.tell(
        "link",
        [
            {
                "key": f"link:{MAIN}|{OSPREY}",
                "kind": "link",
                "a": {"device": OSPREY, "radio": "5 GHz"},
                "b": {"device": MAIN, "radio": "5 GHz low"},
                "medium": "wifi",
            }
        ],
    )
    net.tell(
        "device",
        [
            {
                "key": f"device:{OSPREY}",
                "kind": "device",
                "id": OSPREY,
                "name": "osprey",
                "roles": ["client"],
                "source": "eero",
                "addresses": ["192.168.4.64"],
                "path": {"through": [MAIN, BASEMENT, "modem"]},
            }
        ],
    )


def test_an_address_naming_a_device_not_there_says_so_while_it_isnt_and_never_opens_it_later(
    browser: Browser, network_served: Served, net_daemon: StandIn
) -> None:
    """A link to a device that is off lands on the house, and says so only while it is off."""
    root, _ = network_served
    opened = Opened(browser, f"{root}network/#device=osprey", SIZES[-1], "dark")
    try:
        page = opened.page
        says_it_stands(page, "live")
        foot = page.locator("#asof")
        expect(foot, "the page didn't say the device isn't there").to_contain_text(
            NOT_THERE, timeout=PACE_MS
        )
        assert drawn_rows(page) == [named(*parts) for parts in HOUSE], "something opened"
        # The device is heard again, the reader having touched nothing: it stands on its floor,
        # nothing opens under them, and the foot stops saying what is no longer so.
        osprey_heard(net_daemon)
        expect(storey(page, MAIN).locator(":scope > .line .says")).to_contain_text(
            "3 devices", timeout=PACE_MS
        )
        expect(foot, "the foot still said a device now drawn isn't here").to_have_text(READ_FROM)
        page.wait_for_timeout(REDRAWN_MS)
        expect(page.locator("#outline [role=group]"), "it opened unasked").to_have_count(0)
        expect(cursor(page), "the device turning up moved the cursor").to_have_attribute(
            "data-id", named("storey", UPSTAIRS)
        )
        assert page.url.endswith("#device=osprey"), (
            f"its turning up rewrote the address: {page.url}"
        )
        # Another that isn't there is said so, and the reader walking on puts that away, the
        # address kept; its record moving after says nothing again.
        page.evaluate("() => { location.hash = '#device=heron'; }")
        expect(foot, "the page didn't say the device isn't there").to_contain_text(NOT_THERE)
        page.locator("#outline").focus()
        page.keyboard.press("j")
        expect(foot, "the landing's words stayed past the reader's own move").to_have_text(
            READ_FROM
        )
        assert page.url.endswith("#device=heron"), f"a step rewrote the address: {page.url}"
        net_daemon.tell("link", gone=[PRINTER_LINK])
        net_daemon.tell("device", gone=[f"device:{PRINTER}"])
        expect(storey(page, UPSTAIRS).locator(":scope > .line .says")).to_contain_text(
            "2 devices", timeout=PACE_MS
        )
        expect(foot, "the landing was said again").to_have_text(READ_FROM)
        # The skip link's own address is a place on the page, and asks for no device.
        page.evaluate("() => { location.hash = '#outline'; }")
        page.wait_for_function("() => location.hash === '#outline'")
        expect(foot, "a place on the page was read as a device").to_have_text(READ_FROM)
        # Asked for again, by the address changing, it opens now that it is there.
        page.evaluate("() => { location.hash = '#device=osprey'; }")
        expect(device(page, OSPREY), "asked for again, it didn't open").to_have_class(
            OPEN, timeout=PACE_MS
        )
    finally:
        opened.close()


@pytest.mark.parametrize(
    "asked",
    ["osprey", "Sign%20in%20again%20at%20example.test", "Sign-in-again-at-example.test"],
    ids=["a-plain-name", "words-with-spaces", "words-with-none"],
)
def test_what_a_link_wrote_is_never_said_back_in_the_pages_voice(
    browser: Browser, network_served: Served, asked: str
) -> None:
    """Whatever a link wrote after the #, the page says only that no device has that name."""
    root, _ = network_served
    opened = Opened(browser, f"{root}network/#device={asked}", SIZES[-1], "dark")
    try:
        foot = opened.page.locator("#asof")
        expect(foot, "the page didn't say the device isn't there").to_contain_text(
            NOT_THERE, timeout=PACE_MS
        )
        for words in ("osprey", "example.test", "Sign"):
            expect(foot, "a link's own words were said in the page's voice").not_to_contain_text(
                words
            )
    finally:
        opened.close()


def test_an_address_that_changes_on_the_open_page_opens_its_device(network_page: Page) -> None:
    """A link followed while the page is open, as the launcher's are, lands as a first visit."""
    network_page.evaluate("() => { location.hash = '#device=tern'; }")
    expect(device(network_page, TERN), "the address didn't open its device").to_have_class(
        OPEN, timeout=PACE_MS
    )
    expect(storey(network_page, MAIN), "its storey didn't open with it").to_have_class(OPEN)
    # Shut by the reader, which bares the address, the same link opens it again.
    network_page.locator("#outline").focus()
    network_page.keyboard.press("Escape")
    expect(device(network_page, TERN), "Escape didn't shut it").not_to_have_class(
        OPEN, timeout=PACE_MS
    )
    assert network_page.url.endswith("/network/"), network_page.url
    network_page.evaluate("() => { location.hash = '#device=tern'; }")
    expect(device(network_page, TERN), "the same link didn't open it again").to_have_class(
        OPEN, timeout=PACE_MS
    )
    # A link arriving while a name is being found lets go of the name, so what it opens is seen.
    network_page.keyboard.press("/")
    network_page.keyboard.type("print")
    expect(network_page.locator("#outline > .floor.found")).to_have_count(1)
    network_page.evaluate("() => { location.hash = '#host=kestrel'; }")
    expect(device(network_page, KESTREL), "a link under a find opened nothing").to_have_class(
        OPEN, timeout=PACE_MS
    )
    expect(network_page.locator("#outline > .floor.found"), "the find stayed").to_have_count(0)
    assert network_page.locator("#find").input_value() == "", "the find kept its words"


def test_the_address_follows_the_device_open_and_a_reload_opens_it_again(
    network_page: Page,
) -> None:
    """Opening a device says it in the address without a step for Back, and a reload lands on it."""
    steps = network_page.evaluate("() => history.length")
    opened_to(network_page, "open")
    assert network_page.url.endswith("/network/"), f"a storey has no address: {network_page.url}"
    opened_to(network_page, "deep")
    assert network_page.url.endswith("#device=kestrel"), network_page.url
    assert network_page.evaluate("() => history.length") == steps, "opening added a step to Back"
    network_page.reload()
    reads_whole_opened = device(network_page, KESTREL)
    expect(reads_whole_opened, "a reload didn't open the device again").to_have_class(
        OPEN, timeout=PACE_MS
    )
    expect(network_page.locator("#outline .trace .hop"), "its trace wasn't drawn").to_have_count(6)
    network_page.keyboard.press("Escape")
    expect(reads_whole_opened, "Escape didn't shut the device").not_to_have_class(
        OPEN, timeout=PACE_MS
    )
    assert network_page.url.endswith("/network/"), f"shutting it left {network_page.url}"


def test_a_name_from_the_wifi_is_drawn_as_words(network_page: Page) -> None:
    """A device may name itself in markup; the page draws the name's letters, wherever it is."""
    line(storey(network_page, MAIN)).click()
    expect(device(network_page, TV).locator(".what"), "the TV's name wasn't words").to_have_text(
        TV_NAME, timeout=PACE_MS
    )
    line(device(network_page, TV)).click()
    expect(device(network_page, TV).locator(".trace .hop .what").first).to_have_text(TV_NAME)
    network_page.keyboard.press("/")
    network_page.keyboard.type("<b>")
    expect(device(network_page, TV).locator(".name"), "the found name wasn't words").to_have_text(
        TV_NAME
    )
    expect(network_page.locator("main b"), "the TV's name was read as markup").to_have_count(0)


def test_a_device_that_goes_leaves_its_floor_and_its_window(
    network_page: Page, net_daemon: StandIn
) -> None:
    """Net drops a device with its link; its row and its window go, and its floor stays open."""
    opened_to(network_page, "open")
    line(device(network_page, PRINTER)).click()
    expect(device(network_page, PRINTER)).to_have_class(OPEN)
    net_daemon.tell("link", gone=[PRINTER_LINK])
    net_daemon.tell("device", gone=[f"device:{PRINTER}"])
    expect(device(network_page, PRINTER), "the gone printer was still drawn").to_have_count(
        0, timeout=PACE_MS
    )
    upstairs = storey(network_page, UPSTAIRS)
    expect(upstairs, "the printer's storey shut with it").to_have_class(OPEN)
    expect(upstairs.locator(":scope > .line .says")).to_contain_text("2 devices")
    windows = upstairs.locator(":scope > .line .storey rect:not(.wall)")
    expect(windows, "the printer's window stayed lit").to_have_count(2)
    assert network_page.url.endswith("/network/"), f"the address kept {network_page.url}"
    expect(cursor(network_page), "the cursor wasn't handed back to the storey").to_have_attribute(
        "data-id", named("storey", UPSTAIRS)
    )


def test_a_device_carried_to_another_floor_stays_open_there(
    network_page: Page, net_daemon: StandIn
) -> None:
    """What the reader opened stays open: a device heard on another point is followed to it."""
    opened_to(network_page, "deep")
    kestrel = device(network_page, KESTREL)
    # As eero joins a laptop carried downstairs to the main floor's point between two reads.
    net_daemon.tell("link", gone=[f"link:{UPSTAIRS}|{KESTREL}"])
    net_daemon.tell(
        "link",
        [
            {
                "key": f"link:{MAIN}|{KESTREL}",
                "kind": "link",
                "a": {"device": KESTREL, "radio": "5 GHz"},
                "b": {"device": MAIN, "radio": "5 GHz low"},
                "medium": "wifi",
                "speed_mbps": 866,
                "channel": 36,
                "signal_dbm": -48,
                "source": "eero",
            }
        ],
    )
    path = {"through": [MAIN, BASEMENT, "modem"]}
    net_daemon.tell("device", [{"key": f"device:{KESTREL}", "path": path}])
    main = storey(network_page, MAIN)
    expect(
        main.locator(":scope > [role=group] > .device.open"), "it wasn't followed"
    ).to_have_count(1, timeout=PACE_MS)
    expect(kestrel, "the device shut as it moved").to_have_class(OPEN)
    expect(main, "the storey it moved to didn't open for it").to_have_class(OPEN)
    expect(storey(network_page, UPSTAIRS), "the storey it left stayed open").not_to_have_class(OPEN)
    expect(cursor(network_page), "the cursor didn't go with it").to_have_attribute(
        "data-id", named("device", KESTREL)
    )
    assert network_page.url.endswith("#device=kestrel"), f"the address let go: {network_page.url}"
    stops = network_page.evaluate(TRACE)
    assert [stop["name"] for stop in stops[:2]] == ["kestrel", "Main floor"], stops


# Whether the sprig of the row the cursor is on is coming in, by the animation it runs.
SPRIG_COMES = """() => {
  const line = document.querySelector("#outline .here > :is(.line, .kid)");
  return getComputedStyle(line, "::before").animationName !== "none";
}"""


def test_a_redraw_under_the_cursor_keeps_it_and_brings_its_sprig_in_no_more(
    network_page: Page, net_daemon: StandIn
) -> None:
    """A row the cursor stepped to is marked as stayed once drawn again, its sprig left still."""
    outline = network_page.locator("#outline")
    outline.focus()
    network_page.keyboard.press("j")
    here = cursor(network_page)
    expect(here, "j didn't step to the main floor").to_have_attribute(
        "data-id", named("storey", MAIN)
    )
    expect(here, "a cursor a key moved was marked as one that stayed").not_to_have_class(STAYED)
    assert network_page.evaluate(SPRIG_COMES), "the sprig of a cursor a key moved didn't come in"
    net_daemon.tell("link", gone=[PRINTER_LINK])
    net_daemon.tell("device", gone=[f"device:{PRINTER}"])
    expect(storey(network_page, UPSTAIRS).locator(":scope > .line .says")).to_contain_text(
        "2 devices", timeout=PACE_MS
    )
    expect(here, "the redraw moved the cursor").to_have_attribute("data-id", named("storey", MAIN))
    expect(here, "the redraw didn't mark the cursor as one that stayed").to_have_class(STAYED)
    assert not network_page.evaluate(SPRIG_COMES), "the redraw brought the sprig in again"
    expect(outline, "the redraw took the keys from the outline").to_be_focused()
    expect(outline, "the redraw left the outline naming no row").to_have_attribute(
        "aria-activedescendant", here.get_attribute("id") or ""
    )


# Counts the frames the page has drawn on from here, each once its drawing is done: the page
# draws on the frame after a record moves, so a record that changes nothing seen is known to
# have been drawn from once one has run.
FRAMES_COUNTED = """() => {
  const frame = globalThis.requestAnimationFrame.bind(globalThis);
  globalThis.framesDrawn = 0;
  globalThis.requestAnimationFrame = (draw) =>
    frame((at) => {
      draw(at);
      globalThis.framesDrawn += 1;
    });
}"""


# How long the page is watched drawing nothing before a record is told, and a tenth of it how
# often a wait looks again: a few frames' worth, on a timer.
QUIET_MS = 300


def node_shown(page: Page) -> None:
    """Wait for the node's whole answer where it shows: the cells of the machine open.

    Nothing says its answer is in before net's last: one landing late would draw
    a frame of its own, and write the open machine's row again.
    """
    facts = device(page, KESTREL).locator(":scope > [role=group] > .facts")
    expect(facts, "the node's answer never came").to_contain_text("2 cells", timeout=PACE_MS)


def quiet_before_a_record(page: Page) -> None:
    """Count the page's frames from here, and see it draw on none while nothing is told.

    So a frame counted after is the next record's own, and the wait is on a timer, never on
    a frame of the wait's own.
    """
    page.evaluate(FRAMES_COUNTED)
    page.wait_for_timeout(QUIET_MS)
    drawn = page.evaluate("() => globalThis.framesDrawn")
    assert drawn == 0, f"the page drew on {drawn} frames with nothing told, proving nothing"


def node_read(page: Page) -> None:
    """Wait for the node's answer, which the house at rest shows nothing of, then shut the house."""
    opened_to(page, "deep")
    node_shown(page)
    page.locator("#outline").focus()
    for shut in (device(page, KESTREL), storey(page, UPSTAIRS)):
        page.keyboard.press("Escape")
        expect(shut, "Escape didn't step out").not_to_have_class(OPEN, timeout=PACE_MS)
    settled(page)


def test_a_record_that_changes_nothing_drawn_writes_nothing_again(
    network_page: Page, mycelium_node: StandIn
) -> None:
    """The outline is written only where it differs, so what stands is never drawn over."""
    node_read(network_page)
    # A machine's cells are said only once it's open, so at rest one leaving changes no row.
    kept = "() => document.querySelector('#outline [role=treeitem]').dataset.kept"
    network_page.evaluate(
        "() => { document.querySelector('#outline [role=treeitem]').dataset.kept = 'yes'; }"
    )
    quiet_before_a_record(network_page)
    mycelium_node.tell("cell", gone=["cell:TERN01"])
    network_page.wait_for_function(
        "() => globalThis.framesDrawn > 0", timeout=PACE_MS, polling=QUIET_MS / 10
    )
    assert network_page.evaluate(kept) == "yes", "a record that changed no row drew them all again"
    # Proving the first: once the machine is open, the same kind of record is drawn at once.
    opened_to(network_page, "deep")
    network_page.evaluate(
        "() => { document.querySelector('#outline [role=treeitem]').dataset.kept = 'yes'; }"
    )
    mycelium_node.tell("cell", gone=["cell:SKIFF1"])
    facts = device(network_page, KESTREL).locator(":scope > [role=group] > .facts")
    expect(facts, "kestrel's facts didn't follow the node").to_contain_text(
        "0 cells", timeout=PACE_MS
    )
    assert network_page.evaluate(kept) is None, "a record that changed a row left it as it stood"


def test_a_redraw_keeps_focus_on_a_way_out_and_hands_it_to_the_outline_when_the_way_goes(
    network_page: Page, mycelium_node: StandIn
) -> None:
    """Focus on a way out comes back to it once drawn again; where it is gone, to the outline."""
    opened_to(network_page, "deep")
    kestrel = device(network_page, KESTREL)
    way = kestrel.locator(":scope > [role=group] > .ways a")
    way.focus()
    mycelium_node.tell("cell", gone=["cell:TERN01"])
    expect(kestrel.locator(":scope > [role=group] > .facts")).not_to_contain_text(
        "waiting", timeout=PACE_MS
    )
    expect(way, "the redraw dropped focus from the way out").to_be_focused()
    # The machine leaves the mycelium, so the device has no way out to show any more.
    mycelium_node.tell("machine", gone=["machine:kestrel"])
    expect(way, "a device off the mycelium kept its way to the map").to_have_count(
        0, timeout=PACE_MS
    )
    expect(
        network_page.locator("#outline"), "focus fell off the page with the way out"
    ).to_be_focused()


def test_a_redraw_keeps_focus_on_a_rows_own_line(
    network_page: Page, mycelium_node: StandIn
) -> None:
    """Focus on a device's own link, as a press with a key held leaves it, outlasts a redraw."""
    opened_to(network_page, "deep")
    own = line(device(network_page, KESTREL))
    own.focus()
    mycelium_node.tell("cell", gone=["cell:TERN01"])
    facts = device(network_page, KESTREL).locator(":scope > [role=group] > .facts")
    expect(facts).not_to_contain_text("waiting", timeout=PACE_MS)
    expect(own, "the redraw dropped focus from the row's own line").to_be_focused()


# The page's clock moved on by this long, which fires each minute's telling once.
LATER = "00:05:00"


# Marks each row's own element, and says whether every row drawn is still one marked: a drawing
# written again makes new ones.
ROWS_MARKED = """() => {
  for (const each of document.querySelectorAll("#outline [role=treeitem]")) {
    each.kept = true;
  }
}"""
ROWS_KEPT = """() => [...document.querySelectorAll("#outline [role=treeitem]")].every(
  (each) => each.kept === true,
)"""


def frame_drawn(page: Page) -> None:
    """Wait for the page to draw on a frame, counted from FRAMES_COUNTED, on a timer."""
    page.wait_for_function(
        "() => globalThis.framesDrawn > 0", timeout=PACE_MS, polling=QUIET_MS / 10
    )


def test_a_minute_passing_tells_the_ages_again_in_place_and_writes_nothing(
    browser: Browser, network_served: Served, net_daemon: StandIn
) -> None:
    """Each minute tells every age again where it stands, the outline never written for it."""
    root, _ = network_served
    # The page's timers run on a clock the test moves, set before the page loads.
    opened = Opened(
        browser, f"{root}network/", SIZES[-1], "dark", before=lambda page: page.clock.install()
    )
    try:
        page = opened.page
        opened.first(reads_whole)
        opened_to(page, "deep")
        kestrel = device(page, KESTREL)
        heard = kestrel.locator(":scope > [role=group] > .facts dd").nth(3)
        expect(heard, "a device read now wasn't said so").to_have_text("a moment ago, by eero")
        # Marking the elements themselves shows the minute told the age in place: a drawing
        # would draw new ones, as the node's answer does, so that is waited for first.
        node_shown(page)
        page.evaluate(ROWS_MARKED)
        page.clock.fast_forward(LATER)
        expect(heard, "an age stood still while nothing was written").to_have_text(
            "5 minutes ago, by eero", timeout=PACE_MS
        )
        assert page.evaluate(ROWS_KEPT), "the minute drew the outline again, not its ages"
        expect(cursor(page), "telling the ages again moved the cursor").to_have_attribute(
            "data-id", named("device", KESTREL)
        )
        # A record that moves nothing drawn, read these minutes on, writes nothing either,
        # though every age's words have moved since the outline was written: net tells a
        # device's firmware, which no row says, so only the frame after it shows it was read.
        quiet_before_a_record(page)
        net_daemon.tell("device", [{"key": f"device:{TERN}", "firmware": "7.1.0"}])
        frame_drawn(page)
        assert page.evaluate(ROWS_KEPT), "a record that changed no row drew them all again"
        expect(heard, "the record's drawing put the age back").to_have_text(
            "5 minutes ago, by eero"
        )
    finally:
        opened.close()


# What each state open says it read, by the record net tells it in and the words after its age.
READ_SAID = {
    "line": ("device:modem", ", from the modem's own pages"),
    "deep": (f"device:{KESTREL}", ", by eero"),
}


@pytest.mark.parametrize("state", ["line", "deep"], ids=["the-line-in-open", "a-device-open"])
def test_a_round_of_net_that_moves_only_when_a_thing_was_read_writes_nothing(
    browser: Browser, network_served: Served, net_daemon: StandIn, state: str
) -> None:
    """Each round reads the modem anew and tells eero's last read: a moment moves, in place."""
    read, by = READ_SAID[state]
    root, _ = network_served
    opened = Opened(
        browser, f"{root}network/", SIZES[-1], "dark", before=lambda page: page.clock.install()
    )
    try:
        page = opened.page
        opened.first(reads_whole)
        opened_to(page, state)
        fact = page.locator("#outline .deepest > [role=group] > .facts dd").filter(has_text=by)
        age = fact.locator(".age")
        expect(fact, "what was read now wasn't said so").to_have_text(f"a moment ago{by}")
        was = net_daemon.records["device"][read]["read_at"]
        assert isinstance(was, int), "the house says when each device was read"
        assert age.get_attribute("data-at") == str(was), "the age isn't told from that read"
        if state == "deep":
            # The machine open shows the node's cells, whose answer would write its row again.
            node_shown(page)
        page.evaluate(ROWS_MARKED)
        # Five minutes on, with no round told, the age has grown where it stands.
        page.clock.fast_forward(LATER)
        expect(fact, "the age stood still").to_have_text(f"5 minutes ago{by}", timeout=PACE_MS)
        # Then net's round tells the same record read now, by the page's clock: no word but
        # the age's own differs, so the row is the one that stood, its moment the new one.
        later = was + 5 * 60
        net_daemon.tell("device", [{"key": read, "read_at": later}])
        expect(age, "the moment a thing was read at didn't move").to_have_attribute(
            "data-at", str(later), timeout=PACE_MS
        )
        expect(fact, "the age wasn't told again from it").to_have_text(f"a moment ago{by}")
        assert page.evaluate(ROWS_KEPT), "a round that moved only a moment drew every row again"
        expect(cursor(page), "the round moved the cursor").to_have_attribute(
            "data-id", named(*("line",) if state == "line" else ("device", KESTREL))
        )
    finally:
        opened.close()


# A moment before 1970, a day short of it, as eero writes one, and in seconds since the epoch.
BEFORE_1970 = "1969-12-31T00:00:00.000Z"
BEFORE_1970_S = -86_400
# The moment each age the outline draws is told from, in the order they stand.
AGES_MOMENTS = """() => [...document.querySelectorAll("#outline .age")].map(
  (each) => each.dataset.at,
)"""


def test_an_age_told_from_before_1970_keeps_its_own_moment_through_each_round(
    network_page: Page, net_daemon: StandIn
) -> None:
    """Each age drawn is given its moment by its place, whatever moment the one before holds."""
    # eero silent, the house says since when under itself: an age after the open device's.
    source_stopped(net_daemon, "eero", "eero's cloud didn't answer in time")
    since = net_daemon.records["source"]["source:eero"]["read_at"]
    # net keeps the device as eero last read it, and whole what eero says of it: its own
    # stamp for when it first saw the device, here one before 1970.
    kestrel = net_daemon.records["device"][f"device:{KESTREL}"]
    detail = json.loads(json.dumps(kestrel["detail"]))
    detail["eero"]["first_seen"] = BEFORE_1970
    net_daemon.tell("device", [{"key": f"device:{KESTREL}", "detail": detail, "read_at": since}])
    opened_to(network_page, "deep")
    node_shown(network_page)
    facts = device(network_page, KESTREL).locator(":scope > [role=group] > .facts")
    joined = facts.locator("dd").filter(has=network_page.locator(f'[data-at="{BEFORE_1970_S}"]'))
    expect(joined, "the device didn't say it joined before 1970").to_have_text(
        re.compile(r"^\d+ years ago$"), timeout=PACE_MS
    )
    # The console off the network says when it was last on, between the storeys and the line in.
    last_on = net_daemon.records["away"][f"away:{DECK}"]["since"]
    ages = [str(since), str(BEFORE_1970_S), str(last_on), str(since)]
    assert network_page.evaluate(AGES_MOMENTS) == ages, (
        "the ages drawn aren't the device's read, when it joined, when the console off was last "
        "on and eero's last read"
    )
    network_page.evaluate(ROWS_MARKED)
    # Each round reads the modem anew, which the house with the line in shut says nothing of:
    # no word moves, so each age is given its moment where it stands, and each keeps its own.
    read = net_daemon.records["device"]["device:modem"]["read_at"]
    assert isinstance(read, int), "the house says when the modem was read"
    for later in (read + 60, read + 120):
        quiet_before_a_record(network_page)
        net_daemon.tell("device", [{"key": "device:modem", "read_at": later}])
        frame_drawn(network_page)
        moments = network_page.evaluate(AGES_MOMENTS)
        assert moments == ages, f"an age was given a moment that isn't its own: {moments}"
        assert network_page.evaluate(ROWS_KEPT), "a round that moved no word drew every row"


# How much narrower than the outline the sentence standing in it is.
SENTENCE_SHORT = """() => {
  const wide = (selector) => document.querySelector(selector).getBoundingClientRect().width;
  return wide("#outline") - wide("#outline > .empty");
}"""


def sentence_runs_the_outlines_width(page: Page) -> None:
    """Expect the sentence in the outline to take its whole measure, not one column of a row's."""
    short = page.evaluate(SENTENCE_SHORT)
    assert short <= WITHIN, f"the sentence is set {short} px narrower than the outline it stands in"


def emptied(net: StandIn) -> dict[str, list[dict[str, object]]]:
    """Tell every kind of `net` empty, as net does from starting until its first reading."""
    held = {kind: list(records.values()) for kind, records in net.records.items()}
    for kind, records in held.items():
        net.tell(kind, gone=[str(record["key"]) for record in records])
    return held


# What stands in the house's place in the round before eero's daemon has written its record.
UNWRITTEN = (
    "eero isn't answering, so no device is drawn: "
    "eero hasn't written what it read; see systemctl --user status eero-daemon."
)
# The foot in that round: what else answered, and eero only named, its reason said above.
READ_BEFORE_EERO = re.compile(
    r"^Live since \d\d:\d\d\. Read from the modem and the switch\. No answer from eero\.$"
)


def before_eero(net: StandIn) -> dict[str, list[dict[str, object]]]:
    """Tell of `net` what the round before eero has written does, giving the house to tell back.

    The first round after a login can beat eero's daemon to its record: net then
    tells the modem and the switch alone, and why eero's record wasn't read, as
    the house says that round does (net.json's `before_eero`, which net's own
    tests hold to the daemon).
    """
    held = {
        kind: [dict(record) for record in records.values()] for kind, records in net.records.items()
    }
    _, gone, told = at_now(json.loads((HERE / "net.json").read_text()))
    for kind, records in net.records.items():
        otherwise = [record for record in told if record["kind"] == kind]
        net.tell(kind, otherwise, [key for key in gone if key in records])
    return held


def told_back(net: StandIn, held: dict[str, list[dict[str, object]]]) -> None:
    """Tell `net`'s house as `held` again, as net's next whole round does."""
    for kind, records in held.items():
        net.tell(kind, records)


# Why each of the others didn't answer in that round away from home, in net's own words.
UNREAD_AWAY = {
    "modem": "its system page didn't answer",
    "switch": "its reader's report isn't there",
}


def away_from_home(net: StandIn) -> None:
    """Tell of `net` the round before eero has written as it is away from home.

    The modem's pages and the switch's reader don't answer there either: net
    tells no device at all, and each source as unread since that round, never
    having answered, with its own reason (net's sources/modem.rs and daemon.rs).
    """
    before_eero(net)
    unread = {"state": "unreachable", "read_at": None, "since": int(time.time())}
    for name, why in UNREAD_AWAY.items():
        net.tell("source", [{"key": f"source:{name}", **unread, "reason": why}])
    net.tell("concern", gone=list(net.records["concern"]))
    net.tell("device", gone=list(net.records["device"]))


def test_a_name_found_over_a_net_away_from_home_leaves_eeros_reason_said_once(
    network_page: Page, net_daemon: StandIn
) -> None:
    """The sentence in the outline's place stands whatever the find holds, and says why itself."""
    away_from_home(net_daemon)
    place = network_page.locator("#outline > .empty")
    expect(place, "the outline's place didn't say why no device is drawn").to_have_text(
        UNWRITTEN, timeout=PACE_MS
    )
    expect(network_page.locator("#outline [role=treeitem]"), "a row stayed").to_have_count(0)
    others = " ".join(f"No answer from the {name}: {why}." for name, why in UNREAD_AWAY.items())
    foot = re.compile(rf"^Live since \d\d:\d\d\. No answer from eero\. {re.escape(others)}$")
    expect(network_page.locator("#asof"), "the foot said eero's reason again").to_have_text(
        foot, timeout=PACE_MS
    )
    # Letters in the find change neither: there is no device to find among, so the sentence
    # stands and the foot still only names eero.
    network_page.keyboard.press("/")
    network_page.keyboard.type("t")
    expect(network_page.locator("#find"), "the find didn't take the letter").to_have_value("t")
    expect(place, "a name being found took the sentence away").to_have_text(UNWRITTEN)
    expect(
        network_page.locator("#asof"), "with a name being found, eero's reason was said twice"
    ).to_have_text(foot)


def test_an_address_tried_before_eero_has_written_waits_and_opens_once_the_house_is_told(
    browser: Browser, network_served: Served, net_daemon: StandIn
) -> None:
    """A link followed in a login's first minute isn't used up on a house of the modem alone."""
    held = before_eero(net_daemon)
    root, _ = network_served
    opened = Opened(browser, f"{root}network/#device=kestrel", SIZES[-1], "dark")
    try:
        page = opened.page
        says_it_stands(page, "live")
        # The house's place says why no device is drawn, once, over the line in net does tell.
        expect(page.locator("#outline > .empty"), "the house's place said nothing").to_have_text(
            UNWRITTEN, timeout=PACE_MS
        )
        assert drawn_rows(page) == [named("line")], "more than the line in was drawn"
        sentence_runs_the_outlines_width(page)
        shut = " ".join(line(row(page, "line")).inner_text().split())
        assert shut == "The line in the modem · one channel is losing data", shut
        foot = page.locator("#asof")
        expect(foot, "the foot said eero's reason again, or a device not there").to_have_text(
            READ_BEFORE_EERO
        )
        assert page.url.endswith("#device=kestrel"), f"the address went: {page.url}"
        # eero's daemon writes, and net's next round tells the house: the device asked for opens.
        told_back(net_daemon, held)
        expect(
            device(page, KESTREL), "the address was used up before the house came"
        ).to_have_class(OPEN, timeout=PACE_MS)
        expect(storey(page, UPSTAIRS), "its storey didn't open with it").to_have_class(OPEN)
        expect(cursor(page), "the cursor wasn't put on it").to_have_attribute(
            "data-id", named("device", KESTREL)
        )
        expect(page.locator("#outline > .empty"), "the sentence stayed").to_have_count(0)
        expect(foot, "a landing that landed said something").to_have_text(READ_FROM)
    finally:
        opened.close()


@pytest.mark.parametrize(
    ("goes", "said"),
    [(emptied, NAMELESS), (before_eero, UNWRITTEN)],
    ids=["every-kind-empty", "before-eero-has-written"],
)
@pytest.mark.parametrize("stood", ["beside-what-is-open", "with-nothing-open"])
def test_a_net_that_starts_again_keeps_what_the_reader_has_open_and_the_cursor(
    network_page: Page,
    net_daemon: StandIn,
    goes: Callable[[StandIn], dict[str, list[dict[str, object]]]],
    said: str,
    stood: str,
) -> None:
    """Net tells no house until its first reading of eero: what was open and the cursor wait."""
    network_page.locator("#outline").focus()
    if stood == "beside-what-is-open":
        # The cursor steps off the device open deepest, where a lost cursor would be put.
        opened_to(network_page, "deep")
        network_page.locator("#outline").focus()
        network_page.keyboard.press("j")
        on, address = named("device", OFFICE), "#device=kestrel"
    else:
        network_page.keyboard.press("j")
        network_page.keyboard.press("j")
        on, address = named("storey", BASEMENT), "/network/"
    expect(cursor(network_page), "the keys didn't put the cursor").to_have_attribute("data-id", on)
    assert network_page.url.endswith(address), network_page.url
    held = goes(net_daemon)
    expect(network_page.locator("#outline .empty"), "a house untold read otherwise").to_have_text(
        said, timeout=PACE_MS
    )
    expect(
        network_page.locator("#outline .floor:not(.line-in)"), "a storey stayed drawn"
    ).to_have_count(0)
    # What is open waits undrawn, so a row still drawn steps back for nothing.
    stepped_back = {
        name: drawn for name, drawn in network_page.evaluate(STRENGTHS).items() if drawn != WHOLE
    }
    assert stepped_back == {}, f"these stepped back for rows no one sees: {stepped_back}"
    assert network_page.url.endswith(address), (
        f"a house untold changed the address: {network_page.url}"
    )
    told_back(net_daemon, held)
    expect(storey(network_page, BASEMENT), "the house didn't come back").to_have_count(
        1, timeout=PACE_MS
    )
    expect(cursor(network_page), "the cursor left its row").to_have_attribute("data-id", on)
    if stood == "beside-what-is-open":
        expect(device(network_page, KESTREL), "what was open shut").to_have_class(OPEN)
        expect(storey(network_page, UPSTAIRS), "its storey shut").to_have_class(OPEN)
    else:
        expect(network_page.locator("#outline [role=group]"), "a row opened").to_have_count(0)
    assert network_page.url.endswith(address), f"the address changed: {network_page.url}"


def cursor_put_on_the_basement(page: Page) -> None:
    """Step the cursor down to the basement's storey, with nothing open."""
    page.locator("#outline").focus()
    page.keyboard.press("j")
    page.keyboard.press("j")
    expect(cursor(page), "the keys didn't put the cursor").to_have_attribute(
        "data-id", named("storey", BASEMENT)
    )


def house_told_whole(page: Page) -> None:
    """Wait for the house told back, every kind of it: its storeys, their devices, its sources."""
    expect(storey(page, UPSTAIRS).locator(":scope > .line .says"), "no house came").to_contain_text(
        "3 devices", timeout=PACE_MS
    )
    expect(page.locator("#asof"), "its sources didn't come back").to_contain_text(
        "Read from eero, the modem and the switch.", timeout=PACE_MS
    )


@pytest.mark.parametrize("by", ["a-key", "the-pointer"])
def test_a_cursor_the_reader_moves_while_no_house_is_told_stays_where_they_put_it(
    network_page: Page, net_daemon: StandIn, by: str
) -> None:
    """The row a cursor waits to go back to is given up at the reader's own act, whatever it does.

    Any key or press of theirs gives it up, one that moves nothing too, and so does a pointer
    moved onto a row: the cursor is then where they have it, and stays there.
    """
    cursor_put_on_the_basement(network_page)
    held = before_eero(net_daemon)
    expect(network_page.locator("#outline > .empty"), "the house stayed").to_have_text(
        UNWRITTEN, timeout=PACE_MS
    )
    # The basement isn't drawn, so the cursor stands on the one row that is.
    expect(cursor(network_page), "the cursor stood on no row drawn").to_have_attribute(
        "data-id", named("line")
    )
    if by == "a-key":
        network_page.keyboard.press("j")
    else:
        network_page.mouse.move(*middle_of(network_page.locator("#title")))
        network_page.mouse.move(*middle_of(line(row(network_page, "line"))))
    told_back(net_daemon, held)
    house_told_whole(network_page)
    expect(
        cursor(network_page), "the house took the cursor back to a row the reader had left"
    ).to_have_attribute("data-id", named("line"))


@pytest.mark.parametrize("keys", ["Shift", "Meta+1"])
def test_a_key_held_for_the_desktop_gives_up_nothing_that_waits_for_the_house(
    network_page: Page, net_daemon: StandIn, keys: str
) -> None:
    """A key held alone, or one pressed with a key the desktop takes, is no act of the reader's.

    The key that switches windows is heard by the page too, and says nothing of where the
    reader's cursor should be on it: the row it waits to go back to is kept.
    """
    cursor_put_on_the_basement(network_page)
    held = before_eero(net_daemon)
    expect(network_page.locator("#outline > .empty"), "the house stayed").to_have_text(
        UNWRITTEN, timeout=PACE_MS
    )
    expect(cursor(network_page), "the cursor stood on no row drawn").to_have_attribute(
        "data-id", named("line")
    )
    network_page.keyboard.press(keys)
    told_back(net_daemon, held)
    house_told_whole(network_page)
    expect(
        cursor(network_page), f"{keys} gave up the row the cursor waited to go back to"
    ).to_have_attribute("data-id", named("storey", BASEMENT))


def test_an_address_that_opens_a_row_while_no_house_is_told_keeps_the_cursor_on_it(
    network_page: Page, net_daemon: StandIn
) -> None:
    """A link followed to what is there to open, the line in, is the reader asking for it."""
    cursor_put_on_the_basement(network_page)
    held = before_eero(net_daemon)
    expect(network_page.locator("#outline > .empty"), "the house stayed").to_have_text(
        UNWRITTEN, timeout=PACE_MS
    )
    # By the address alone, as the address bar or a link from elsewhere changes it: no key or
    # press of the reader's is heard on the page.
    network_page.evaluate("() => { location.hash = '#device=modem'; }")
    expect(row(network_page, "line"), "the address didn't open the line in").to_have_class(
        OPEN, timeout=PACE_MS
    )
    told_back(net_daemon, held)
    house_told_whole(network_page)
    expect(
        cursor(network_page), "the house took the cursor off what the address opened"
    ).to_have_attribute("data-id", named("line"))
    expect(row(network_page, "line"), "what the address opened shut").to_have_class(OPEN)


@pytest.mark.parametrize("by", ["a-name-typed-in-the-find", "a-step", "a-press"])
def test_an_address_waiting_for_the_house_is_spent_by_the_readers_own_key_or_press(
    browser: Browser, network_served: Served, net_daemon: StandIn, by: str
) -> None:
    """A reader who has moved on is left be: the house, told, opens nothing under them."""
    held = before_eero(net_daemon)
    root, _ = network_served
    opened = Opened(browser, f"{root}network/#device=kestrel", SIZES[-1], "dark")
    try:
        page = opened.page
        says_it_stands(page, "live")
        expect(page.locator("#outline > .empty"), "the house's place said nothing").to_have_text(
            UNWRITTEN, timeout=PACE_MS
        )
        find = page.locator("#find")
        if by == "a-name-typed-in-the-find":
            page.keyboard.press("/")
            page.keyboard.type("pri")
            expect(find, "/ didn't put the keys in the find").to_be_focused()
        elif by == "a-step":
            page.locator("#outline").focus()
            page.keyboard.press("j")
        else:
            page.locator(".purpose").click()
        told_back(net_daemon, held)
        if by == "a-name-typed-in-the-find":
            # The find is theirs still, letters and keys, and now finds in the house told.
            expect(page.locator("#asof"), "its sources didn't come back").to_contain_text(
                "Read from eero, the modem and the switch.", timeout=PACE_MS
            )
            assert find.input_value() == "pri", "the address waiting emptied the find"
            expect(find, "the address waiting took the keys from the find").to_be_focused()
            expect(
                page.locator("#outline > .floor.found"), "the house told wasn't found in"
            ).to_have_count(1, timeout=PACE_MS)
            page.keyboard.press("Escape")
        else:
            house_told_whole(page)
        assert drawn_rows(page) == [named(*parts) for parts in HOUSE], (
            "the address opened its device under a reader who had moved on"
        )
        assert page.evaluate("() => scrollY") == 0, "the house, told, scrolled the page"
        assert page.url.endswith("#device=kestrel"), f"the address went: {page.url}"
        # Asked for again, as a link followed is, it opens.
        page.evaluate("() => { location.hash = ''; location.hash = '#device=kestrel'; }")
        expect(device(page, KESTREL), "asked for again, it didn't open").to_have_class(
            OPEN, timeout=PACE_MS
        )
    finally:
        opened.close()


@pytest.mark.parametrize(
    ("goes", "foot_said"),
    [(emptied, re.compile(r"^Live since \d\d:\d\d\.$")), (before_eero, READ_BEFORE_EERO)],
    ids=["every-kind-empty", "before-eero-has-written"],
)
def test_what_a_landing_said_is_taken_down_while_no_house_is_told(
    browser: Browser,
    network_served: Served,
    net_daemon: StandIn,
    goes: Callable[[StandIn], dict[str, list[dict[str, object]]]],
    foot_said: re.Pattern[str],
) -> None:
    """No device is known to be there or not then, so the foot doesn't say one isn't."""
    root, _ = network_served
    opened = Opened(browser, f"{root}network/#device=osprey", SIZES[-1], "dark")
    try:
        page = opened.page
        says_it_stands(page, "live")
        foot = page.locator("#asof")
        expect(foot, "the page didn't say the device isn't there").to_contain_text(
            NOT_THERE, timeout=PACE_MS
        )
        held = goes(net_daemon)
        expect(foot, "the foot said a device isn't here of a house it wasn't told").to_have_text(
            foot_said, timeout=PACE_MS
        )
        # The house told again, the reader having touched nothing, it is so still and said so.
        told_back(net_daemon, held)
        house_told_whole(page)
        expect(foot, "the house came back and the landing's words didn't").to_contain_text(
            NOT_THERE, timeout=PACE_MS
        )
    finally:
        opened.close()


# Where the row open deepest stands in the window once the page has come to rest, and how far
# it scrolled to: its own line's top, and the foot of its ways out, or of all it holds where it
# has none. At rest is that foot on the window's, to the pixel a scroll rounds to, with nothing
# travelling and the page where it was for a few frames running, since an opening's block grows
# while the page scrolls under it; a page that isn't there in the milliseconds given is read
# as it stands.
OPENED_IN_WINDOW = """async (within) => {
  const read = () => {
    const row = document.querySelector("#outline .deepest");
    const held = row.querySelector(":scope > [role=group]");
    const foot = (held.querySelector(":scope > .ways") ?? held).getBoundingClientRect().bottom;
    return { top: row.firstElementChild.getBoundingClientRect().top, foot, window: innerHeight,
      scrolled: scrollY, travelling: document.getAnimations().length };
  };
  const until = performance.now() + within;
  let at = read();
  for (let quiet = 0; quiet < 3 && performance.now() < until; ) {
    await new Promise((frame) => requestAnimationFrame(frame));
    const now = read();
    const there = now.travelling === 0 && Math.abs(now.foot - now.window) <= 1;
    quiet = there && now.scrolled === at.scrolled ? quiet + 1 : 0;
    at = now;
  }
  return at;
}"""
# A desk's window too short to hold an open storey, or a device open inside it.
SHORT_DESK = (DESK, 420)


def test_a_short_window_scrolls_as_far_as_shows_what_was_opened_and_no_further(
    browser: Browser, network_served: Served
) -> None:
    """An opening that falls under the window brings its foot, its ways out's, to the window's."""
    root, _ = network_served
    opened = Opened(browser, f"{root}network/", SHORT_DESK, "dark")
    try:
        opened.first(reads_whole)
        scrolled = 0
        # A storey has no ways out, so all it holds is shown; a device's are the last it holds.
        for parts in [("storey", UPSTAIRS), ("device", KESTREL)]:
            line(row(opened.page, *parts)).click()
            expect(row(opened.page, *parts), f"a press didn't open {parts}").to_have_class(OPEN)
            at = opened.page.evaluate(OPENED_IN_WINDOW, PACE_MS)
            assert at["travelling"] == 0, f"the page never came to rest with {parts} open: {at}"
            assert abs(at["foot"] - at["window"]) <= 1, (
                f"{parts} opened with its foot off the window's: {at}"
            )
            assert at["scrolled"] > scrolled, f"{parts} fit the window unscrolled: {at}"
            assert at["top"] >= 0, f"the own line of {parts} was scrolled out of the window: {at}"
            scrolled = at["scrolled"]
    finally:
        opened.close()


def test_a_machines_cells_follow_the_node(network_page: Page, mycelium_node: StandIn) -> None:
    """What mycelium runs on a machine is said among its facts, and moves as the node does."""
    opened_to(network_page, "deep")
    facts = device(network_page, KESTREL).locator(":scope > [role=group] > .facts")
    expect(facts, "kestrel's facts didn't say its cells").to_contain_text("2 cells, 1 waiting")
    mycelium_node.tell("cell", gone=["cell:TERN01"])
    expect(facts, "kestrel's facts didn't follow the node").to_contain_text(
        "1 cell", timeout=PACE_MS
    )
    expect(facts).not_to_contain_text("waiting")
    expect(device(network_page, KESTREL), "the redraw shut the device").to_have_class(OPEN)


# Each thing on the page whose styles give it time to arrive: an animation or a transition
# that lasts, on it or on what it draws before or after itself.
TAKES_TIME = """() => [...document.querySelectorAll("*")].flatMap((each) =>
  [undefined, "::before", "::after"]
    .filter((part) => {
      const { animationDuration, transitionDuration } = getComputedStyle(each, part);
      const lasts = (times) => times.split(",").some((time) => Number.parseFloat(time) > 0);
      return lasts(animationDuration) || lasts(transitionDuration);
    })
    .map((part) => `${each.localName}.${each.className}${part ?? ""}`),
)"""
# Counts the animations the page's script starts from here on, as an opening's growing and a
# shutting's folding are, each as it starts: one over already would be missed by looking after.
TRAVELS_COUNTED = """() => {
  const start = Element.prototype.animate;
  globalThis.travelled = 0;
  Element.prototype.animate = function travels(...how) {
    globalThis.travelled += 1;
    return start.apply(this, how);
  };
}"""
TRAVELLED = "() => globalThis.travelled"


def test_with_less_motion_asked_for_nothing_travels_or_fades(network_page: Page) -> None:
    """With reduced motion every duration is 0 s, and an opening and a shutting come at once."""
    upstairs = storey(network_page, UPSTAIRS)
    network_page.locator("#outline").focus()
    network_page.evaluate(TRAVELS_COUNTED)
    # With motion allowed the sprig comes in and an opening travels, so each is seen to stop.
    network_page.keyboard.press("j")
    network_page.keyboard.press("k")
    assert network_page.evaluate(TAKES_TIME) != [], "nothing takes time with motion allowed"
    network_page.keyboard.press("Enter")
    expect(upstairs, "Return didn't open the storey").to_have_class(OPEN)
    travelled = network_page.evaluate(TRAVELLED)
    assert travelled > 0, "an opening travelled nowhere with motion allowed, proving nothing"
    network_page.keyboard.press("-")
    expect(upstairs, "stepping out didn't shut it").not_to_have_class(OPEN, timeout=PACE_MS)
    folded = network_page.evaluate(TRAVELLED) - travelled
    assert folded > 0, "a shutting row folded nothing away with motion allowed"
    network_page.emulate_media(reduced_motion="reduce")
    network_page.evaluate("() => { globalThis.travelled = 0; }")
    network_page.keyboard.press("j")
    network_page.keyboard.press("k")
    network_page.keyboard.press("Enter")
    expect(upstairs, "Return didn't open the storey with less motion").to_have_class(OPEN)
    moving = network_page.evaluate(TAKES_TIME)
    assert moving == [], f"with less motion these still take time: {moving}"
    network_page.keyboard.press("-")
    # Read in the same turn as the key: a shutting that folded away would still be open.
    shut = network_page.evaluate("() => document.querySelector('#outline .floor.open') === null")
    assert shut, "with less motion a shutting row took its time"
    travelled = network_page.evaluate(TRAVELLED)
    assert travelled == 0, f"with less motion an opening and a shutting ran {travelled} animations"


def test_a_net_that_stops_is_said_broken_then_live(network_page: Page, net_daemon: StandIn) -> None:
    """Broken, the house stays as it stood, said so at the foot; back, it reads net again."""
    opened_to(network_page, "open")
    # An address naming no device says so while the page is live, which it is about to not be.
    network_page.evaluate("() => { location.hash = '#device=heron'; }")
    expect(network_page.locator("#asof"), "the landing said nothing").to_contain_text(NOT_THERE)
    net_daemon.leave()
    says_it_stands(network_page, "broken")
    expect(network_page.locator("#asof")).to_contain_text("This is how it stood then.")
    expect(
        network_page.locator("#asof"), "a house not read now was said to hold no such device now"
    ).not_to_contain_text(NOT_THERE)
    expect(
        network_page.locator("#asof"), "a stopped feed still named its sources"
    ).not_to_contain_text("Read from")
    expect(device(network_page, PRINTER), "the house was dropped with net").to_have_count(1)
    # What was counted before net stopped is drawn still, and isn't said as now.
    figures = network_page.locator("#outline > .floor > .line .when")
    expect(figures, "a figure read before net stopped is still said as now").to_have_text(
        ["42.7 Mb/s", "6.70 Mb/s", "800 kb/s", "50.2 Mb/s"]
    )
    # What net holds moves while it's away, so only reading it again shows it.
    net_daemon.tell("link", gone=[PRINTER_LINK])
    net_daemon.tell("device", gone=[f"device:{PRINTER}"])
    net_daemon.start()
    says_it_stands(network_page, "live", BACK_MS)
    expect(device(network_page, PRINTER), "the page didn't read net again").to_have_count(
        0, timeout=PACE_MS
    )
    expect(storey(network_page, UPSTAIRS), "the open storey shut as net came back").to_have_class(
        OPEN
    )
    back = re.compile(rf"Read from eero, the modem and the switch\. {re.escape(NOT_THERE)}$")
    expect(
        network_page.locator("#asof"), "read again, the landing's words didn't come back"
    ).to_have_text(back)
    expect(figures.first, "read again, the figure wasn't said as now").to_have_text("42.7 Mb/s now")


def test_a_sites_server_that_goes_is_said_stale(
    network_opened: Opened, network_served: Served
) -> None:
    """Stale, the page keeps what it drew and says it can't reach the sites' server."""
    page = network_opened.page
    reads_whole(page)
    _, server = network_served
    network_opened.loses(server)
    says_it_stands(page, "stale")
    expect(
        page.locator("#outline > .floor > .line .when"),
        "a figure read before the server went is still said as now",
    ).to_have_text(["42.7 Mb/s", "6.70 Mb/s", "800 kb/s", "50.2 Mb/s"], timeout=PACE_MS)
    page.wait_for_timeout(REDRAWN_MS)
    assert drawn_rows(page) == [named(*parts) for parts in HOUSE], "the house went with the server"
    says_it_stands(page, "stale")


def test_a_net_that_never_answers_says_so_where_the_house_would_be(
    browser: Browser, tmp_path: Path, net_daemon: StandIn, mycelium_node: StandIn
) -> None:
    """Unfed, the page says why it draws nothing, to a page opened later too, then draws."""
    net_daemon.leave()
    feeds = feeds_of(net_daemon, mycelium_node)
    with serving(tmp_path, {"network": os.environ["NETWORK_SITE"]}, feeds) as (root, _):
        first = Opened(browser, f"{root}network/", SIZES[-1], "dark")
        later = None
        try:
            empty = first.page.locator("#outline .empty")
            expect(empty, "the page didn't say net isn't answering").to_have_text(
                UNANSWERED, timeout=BACK_MS
            )
            says_it_stands(first.page, "broken")
            # With nothing feeding it the page still breaks none of the look's rules.
            first.passes_the_skills_checks(fed=False)
            # A page joining the watch the server holds as broken is told that alone, no
            # record of a net that never answered: it mustn't read as a calm, empty house.
            later = Opened(browser, f"{root}network/", SIZES[0], "dark")
            expect(
                later.page.locator("#outline .empty"), "a later page didn't say so"
            ).to_have_text(UNANSWERED, timeout=BACK_MS)
            later.passes_the_skills_checks(fed=False)
            net_daemon.start()
            for page in (first.page, later.page):
                reads_whole_back = page.locator("#outline > [role=treeitem]")
                expect(reads_whole_back, "the house wasn't drawn once net was back").to_have_count(
                    len(HOUSE), timeout=BACK_MS
                )
                expect(page.locator("#outline .empty"), "the sentence stayed").to_have_count(0)
        finally:
            close_every(first, later)


def test_a_net_that_names_no_device_is_said_nameless(
    browser: Browser, tmp_path: Path, mycelium_node: StandIn
) -> None:
    """A net answering with every kind empty reads as naming none, never as an all-clear."""
    kinds = json.loads(os.environ["NET_KINDS"])
    empty = StandIn(tmp_path / "empty-net.sock", "net", {kind: [] for kind in kinds}).start()
    try:
        feeds = feeds_of(empty, mycelium_node)
        with serving(tmp_path, {"network": os.environ["NETWORK_SITE"]}, feeds) as (root, _):
            opened = Opened(browser, f"{root}network/", SIZES[-1], "dark")
            try:
                page = opened.page
                says_it_stands(page, "live")
                expect(page.locator("#outline .empty"), "an empty net read otherwise").to_have_text(
                    NAMELESS, timeout=PACE_MS
                )
                expect(page.locator("#outline [role=treeitem]")).to_have_count(0)
                sentence_runs_the_outlines_width(page)
                empty.leave()
                says_it_stands(page, "broken")
                expect(page.locator("#outline .empty")).to_have_text(UNANSWERED)
            finally:
                opened.close()
    finally:
        empty.leave()


def test_a_first_visit_waits_unseen_until_the_house_draws_or_the_reader_acts(
    browser: Browser, network_served: Served
) -> None:
    """A visit held unseen shows at the reader's first Tab, key or press, and at its cap."""
    root, _ = network_served
    # Each visit's feeds stay silent, or its script never runs, so nothing draws: only the
    # reader's act, or the cap, can show it. The cap's visits note how seen the page was as its
    # markup was read. What readies and reads such a visit is live_page.py's, named by it here.
    loaded = "document.addEventListener('DOMContentLoaded', () => { globalThis.loaded = %s; });"
    capped = (live_page.FIRST_SEEN, loaded % "{ opacity: getComputedStyle(document.body).opacity }")
    drawn = "#outline [role=treeitem]"
    # Whether the list of keys is open, which a press on Keys does, and whether the skip link
    # was followed, which Return on it does.
    listed = "() => document.getElementById('keys').matches(':popover-open')"
    skipped = "() => location.hash === '#outline'"
    held = live_page.readied(live_page.CAP_HELD, silent=True)
    visits: list[tuple[Callable[[Page], None], Callable[[Page], None]]] = [
        (
            live_page.readied(live_page.CAP_HELD, live_page.TABBED, silent=True),
            lambda page: live_page.shows_at_a_tab(page, "Skip to the house"),
        ),
        (held, live_page.shows_at_a_key),
        # A press on what takes no focus shows the page, as a finger's first tap does.
        (held, lambda page: live_page.shows_at_a_press(page, ".purpose")),
        # The press that shows it only shows it: what it landed on was never seen.
        (held, lambda page: live_page.first_press_only_shows(page, ".way-keys", listed)),
        # A press that makes no click leaves the reader's next key its own.
        (
            held,
            lambda page: live_page.a_press_with_no_click_lets_a_key_act(
                page, ".purpose", ".skip", skipped
            ),
        ),
        (
            live_page.readied(*capped, silent=True),
            lambda page: live_page.shown_by_its_cap(page, drawn, "whose net is silent"),
        ),
        (
            live_page.readied(*capped, emptied="**/network/site.js"),
            lambda page: live_page.shown_by_its_cap(page, drawn, "whose script never ran"),
        ),
    ]
    for ready, shows in visits:
        opened = Opened(browser, f"{root}network/", SIZES[-1], "dark", ready)
        try:
            shows(opened.page)
        finally:
            opened.close()


# The page's measures against the look's, with the page at its top: where the ink of each
# thing on the one left edge starts (the mark, the title's first letter, the sentence, the top
# storey's roof and the foot's dot), where the head's parts stand, and the sizes the drawing
# set for a row, its drawing and what it holds once open.
LOOK_MEASURED = """() => {
  scrollTo({ top: 0, left: 0, behavior: "instant" });
  const one = (selector) => document.querySelector(selector);
  const box = (selector) => one(selector).getBoundingClientRect();
  // Where a thing's ink starts: the leftmost of its letters and of its shapes, since a
  // drawing's own box holds room its lines don't reach.
  const ink = (element) => {
    const lefts = [...element.querySelectorAll("svg *")]
      .map((shape) => shape.getBoundingClientRect())
      .filter((drawn) => drawn.width + drawn.height > 0)
      .map((drawn) => drawn.left);
    const words = document.createTreeWalker(element, NodeFilter.SHOW_TEXT);
    const letters = document.createRange();
    while (words.nextNode() !== null) {
      if (words.currentNode.textContent.trim() !== "") {
        letters.selectNodeContents(words.currentNode);
        lefts.push(...[...letters.getClientRects()].filter((r) => r.width > 0).map((r) => r.left));
      }
    }
    return Math.min(...lefts);
  };
  const px = (length) => Number.parseFloat(length);
  const sprig = getComputedStyle(one("#outline .here > :is(.line, .kid)"), "::before");
  const first = "#outline > .floor:first-child";
  return {
    window: innerHeight,
    edges: {
      "the mark": ink(one(".crest-mark")),
      "the title": ink(one("#title")),
      "the sentence": ink(one(".purpose")),
      "the top storey's roof": ink(one(`${first} > .line .sap`)),
      "the foot": box(".foot .dot").left,
    },
    look: {
      edge: ink(one("#title")),
      line_top: box(".crest-line").top,
      line_tall: box(".crest-line").height,
      title_size: px(getComputedStyle(one("#title")).fontSize),
      first_row: box(`${first} > .line`).top,
      drawing_wide: box(`${first} > .line .storey`).width,
      drawing_tall: box(`${first} > .line .storey`).height,
      name: box(`${first} > .line .name`).left,
      name_size: px(getComputedStyle(one(`${first} > .line .name`)).fontSize),
      words_size: px(getComputedStyle(one(`${first} > .line .says`)).fontSize),
      figure_size: px(getComputedStyle(one(`${first} > .line .when`)).fontSize),
      inside_mark: box(".in > .device > .kid .g svg").left,
      inside_words: box(".in > .device > .kid .what").left,
      inside_pitch: box(".in > .device:not(.open) > .kid").height,
      trace_stop: box(".trace .stop").left,
      facts_size: px(getComputedStyle(one(".deep .facts dd")).fontSize),
      sprig_wide: px(sprig.width),
      sprig_tall: px(sprig.height),
      sprig_left: -px(sprig.left),
    },
  };
}"""
# The measures the drawing set, on the look he accepted for Code (the web-design skill's
# interface.md, The Look He Accepted), in the dark look, in px from the window's top left.
# A phone's rows hold their words under their names, so its pitch is taller.
LOOK: dict[int, dict[str, float]] = {
    DESK: {
        "edge": 369,
        "line_top": 16,
        "line_tall": 44,
        "title_size": 44,
        "drawing_wide": 92,
        "drawing_tall": 50.6,
        "name": 481,
        "name_size": 25,
        "words_size": 16,
        "figure_size": 12.8,
        "inside_mark": 481,
        "inside_words": 509,
        "inside_pitch": 35.6,
        "trace_stop": 509,
        "facts_size": 12.8,
        "found_name_size": 20,
        "sprig_wide": 17.6,
        "sprig_tall": 11.2,
        "sprig_left": 24,
    },
    PHONE: {
        "edge": 23,
        "line_top": 4,
        "line_tall": 44,
        "title_size": 30,
        "drawing_wide": 66,
        "drawing_tall": 36.3,
        "name": 98,
        "name_size": 20.5,
        "words_size": 14,
        "figure_size": 12,
        "inside_mark": 98,
        "inside_words": 122,
        "inside_pitch": 55,
        "trace_stop": 122,
        "facts_size": 12,
        "found_name_size": 17,
        "sprig_wide": 15,
        "sprig_tall": 10.5,
        "sprig_left": 18.8,
    },
}
# How far a measure may stand from the look's and still be it: a pixel or two.
LOOK_WITHIN = 2
# The most of the first window the head may take before the first row starts.
HEAD_SHARE = 1 / 4


@pytest.mark.parametrize("size", SIZES)
def test_the_page_keeps_the_measures_of_the_drawing(
    browser: Browser, network_served: Served, size: tuple[int, int]
) -> None:
    """The head, the one left edge and each kind of row stand where the drawing puts them."""
    root, _ = network_served
    opened = Opened(browser, f"{root}network/", size, "dark")
    try:
        page = opened.page
        opened.first(reads_whole)
        opened_to(page, "deep")
        said = page.evaluate(LOOK_MEASURED)
        wanted = LOOK[size[0]]
        # A found device's name is measured where one is drawn, with the find's own case.
        astray = {
            name: (round(said["look"][name], 1), measure)
            for name, measure in wanted.items()
            if name in said["look"] and abs(said["look"][name] - measure) > LOOK_WITHIN
        }
        unmeasured = set(wanted) - set(said["look"]) - {"edge", "found_name_size"}
        assert unmeasured == set(), f"the page gave no measure of {unmeasured}"
        assert astray == {}, (
            f"at {size} these stand apart from the drawing, as (drawn, look): {astray}"
        )
        off = {
            name: round(left, 1)
            for name, left in said["edges"].items()
            if abs(left - wanted["edge"]) > LOOK_WITHIN + 2
        }
        assert off == {}, f"at {size} these start off the one left edge, {wanted['edge']} px: {off}"
        quarter = said["window"] * HEAD_SHARE
        first = said["look"]["first_row"]
        assert first <= quarter, f"at {size} the first row starts {first} px down, past a quarter"
    finally:
        opened.close()


def test_everything_off_the_way_to_what_is_open_steps_back_by_its_words_going_quiet(
    network_page: Page,
) -> None:
    """Rows off the open path keep whole strength: words go to the quiet role, drawings to 45%."""
    opened_to(network_page, "deep")
    said = network_page.evaluate(STRENGTHS)
    back = {"drawing": "0.45", "words": "quiet", "faded": "1"}
    assert said[named("storey", UPSTAIRS)] == WHOLE, "the open storey stepped back"
    assert said[named("device", KESTREL)] == WHOLE, "the open device stepped back"
    for parts in [("storey", MAIN), ("storey", BASEMENT), ("line",), ("device", PRINTER)]:
        assert said[named(*parts)] == back, f"{parts} is drawn {said[named(*parts)]}, not {back}"
    worth = network_page.locator("#outline .in > .kid.worth")
    quiet = network_page.evaluate("() => getComputedStyle(document.querySelector('.foot')).color")
    for part in (".what", ".says", ".num"):
        colour = worth.locator(part).evaluate("(part) => getComputedStyle(part).color")
        assert colour == quiet, f"what is worth a look kept its ink beside an open device: {part}"


def test_the_network_page_keeps_to_its_budget(network_opened: Opened) -> None:
    """A first visit costs no more files, bytes and elements than the budget, and no body twice."""
    reads_whole(network_opened.page)
    network_opened.keeps_to(BUDGET)
    says_it_stands(network_opened.page, "live")


@pytest.mark.parametrize("look", LOOKS)
@pytest.mark.parametrize("size", SIZES)
def test_the_network_page_passes_the_skills_page_checks(
    browser: Browser, network_served: Served, size: tuple[int, int], look: str
) -> None:
    """At rest the page holds every pixel and breaks none of the skill's rules."""
    root, _ = network_served
    opened = Opened(browser, f"{root}network/", size, look)
    try:
        opened.first(reads_whole)
        opened.holds_every_pixel()
        opened.passes_the_skills_checks()
    finally:
        # Closed whatever failed, so what the page logged is said too.
        opened.close()


# The probes a page opened further than its rest is held to: what it shows that it shouldn't,
# its type's floor, its words' contrast and its controls' names.
OPENED_PROBES = ["rest.js", "floor.js", "words.js", "names.js"]


@pytest.mark.parametrize("look", LOOKS)
@pytest.mark.parametrize("size", SIZES)
def test_each_state_of_the_drawing_holds_the_skills_probes(
    browser: Browser,
    network_served: Served,
    net_daemon: StandIn,
    size: tuple[int, int],
    look: str,
) -> None:
    """Each state of the drawing, its edge cases among them, holds the look's rules, opened."""
    root, _ = network_served
    opened = Opened(browser, f"{root}network/", size, look)
    try:
        page = opened.page
        opened.first(reads_whole)

        def holds(state: str) -> None:
            settled(page)
            for probe in OPENED_PROBES:
                found = opened.probed(probe)
                assert found == [], f"{probe} on {state} at {size} in the {look} look found {found}"

        # The storey opened, the device in it, the hop with no rate, the device with no way out,
        # the line in with its channels, and finding.
        for state in ("open", "deep", "norate", "nopath", "line"):
            opened_to(page, state)
            holds(state)
        page.keyboard.press("/")
        page.keyboard.type("t")
        expect(page.locator("#outline > .floor.found"), "t found nothing").to_have_count(WITH_A_T)
        holds("find")
        page.keyboard.press("Escape")
        # The house as eero last read it, said under its storeys, and the line in of a modem
        # whose pages don't answer, open on what it says of that.
        source_stopped(net_daemon, "eero", "eero's cloud didn't answer in time")
        expect(page.locator("#outline > .fact.more"), "the house wasn't said stale").to_have_count(
            1, timeout=PACE_MS
        )
        holds("stale")
        source_stopped(net_daemon, "modem", "its system page didn't answer")
        net_daemon.tell("concern", gone=["concern:lost:modem:downstream channel 16"])
        net_daemon.tell("device", gone=["device:modem"])
        expect(row(page, "line").locator(".facts"), "the line in didn't say").to_have_text(
            re.compile(r"no answer"), timeout=PACE_MS
        )
        holds("unanswered")
        wide = page.evaluate("() => document.documentElement.scrollWidth - innerWidth")
        assert wide <= 0, f"the page is {wide} px wider than its window at {size}"
    finally:
        opened.close()
