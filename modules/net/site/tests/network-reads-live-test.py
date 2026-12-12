"""The network page reads live from net and the node, through the sites' server, in a browser.

The page is the one Nix builds, served by the real local-sites server beside a
stand-in net daemon and a stand-in node (modules/local-sites/tests/
stand_in_daemon.py), holding a made-up house as net tells it (net.json: three
storeys, a wired join and a Wi-Fi one with no rate, a faint device, a busy
radio, a channel losing data and one with no reading, a device with no way out
and three at rest) and the one machine mycelium runs on there with two cells
(node.json), each feed trimmed to the kinds home.nix declares (NET_KINDS,
NODE_KINDS). The house's times are moved to the test's own now, so its ages
read as the drawing's do. It must say it's live with the house drawn as one
outline, a storey a row, then the line in, then those at rest folded, each
window by how its device is heard; open a storey in place to what is worth a
look there and its devices, and a device inside it to its trace, across at a
desk and down the page on a phone, the same way lit through the house's joins;
say nothing under a hop with no rate; open a device with no way out to no
trace, saying so first; open the line in to its channels, the one losing data
gold and one with no reading hollow; open those at rest at the storeys' level,
the last heard first; turn the head's Find into what is typed and the outline
into the devices that match, Return going to the first where it is in the
house, and a step out letting go of a find held over what is open; set every
mark on the first line of its words and end every figure at the page's one far
edge; answer its keys, and a key tapped in the list of keys, which is one stop
for Tab; give the cursor to a pointer that moved and never to a still one;
open a device named in the address, its storey with it, and say what is open
in the address; scroll a short window only as far as shows what was opened;
draw a name anyone on the Wi-Fi chose as words; drop a device that goes and
follow the node's cells; write nothing again for a record that changes no row,
and through a redraw keep the cursor, its sprig still, and focus on a way out;
move nothing where less motion is asked for, and fold a shutting row away
where it isn't; say broken when net stops and live again when it's back, stale when the
server goes, and in the outline's place why it draws nothing when net never
answers or names no device; show a first visit held unseen at a reader's first
Tab or key, and at its cap when nothing draws; stand to the measures of the
look at a desk's window and a phone's; keep to its budget; and pass the
web-design skill's page checks and its pixels probes at a phone's width and a
desk's in both looks, at rest and with each row open. Anything the page logs
fails it, but for the browser's own lines once the test takes the server away.
The server, the browser and the tab are modules/local-sites/tests/live_page.py's.

Long because each case is one thing the page does, on the same server, stand-ins
and browser, and the fixtures that start them live here alone.
"""

import json
import os
import re
import time
from datetime import UTC, datetime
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
DISPLAY = "mac:00:00:5e:00:53:11"
TERN = "mac:00:00:5e:00:53:21"
WREN = "mac:00:00:5e:00:53:22"
GULL = "mac:00:00:5e:00:53:23"
# A device anyone on the Wi-Fi may name, with markup in the name it chose.
TV = "mac:00:00:5e:00:53:30"
TV_NAME = "<b>Den</b> TV"
# The printer's one link, which goes when it does, as net keys it.
PRINTER_LINK = f"link:{UPSTAIRS}|{PRINTER}"
# Each top row of the house at rest, in order, by what names it.
AT_REST = ("fold", "rest")
HOUSE = [("storey", UPSTAIRS), ("storey", MAIN), ("storey", BASEMENT), ("line",), AT_REST]
# What a first visit to the network page may cost, drawn from the stand-in's house at rest: three
# storeys, the line in and the fold of those at rest, as measured on 12 December 2026: 36 files,
# 473.3 KB (484,702 bytes) and 193 elements. Before the page was redrawn as a house it was held to
# 36 files, 505 KB and 335 elements. Its files sit at what the page asks for now, on purpose, since
# each module is one more a first visit waits on: the page, three faces, the theme's two sheets,
# the kit's two and the page's three, the sprig the page's sheet masks its cursor with, eight of
# the kit's modules, the outline's rows and its walk among them, and the page's sixteen. The
# kilobytes are those files' bodies, 332 of them the three faces, with under two of room. The
# elements are 68 in the list of keys and its switch, 24 in the document's head, 24 in the page's
# head, 66 in the outline's five rows and their drawings and 11 round them, with two of room.
BUDGET = Budget(files=36, kilobytes=475, elements=195)
# What stands in the outline's place while it draws no row.
UNANSWERED = "Net isn't answering, so no device is drawn."
NAMELESS = "Net is answering, and has named no device yet."
# The foot once the house is read: live, since when, and where it was read from.
READ_FROM = re.compile(r"^Live since \d\d:\d\d\. Read from eero and the modem\.")


def at_now(house: dict[str, object]) -> dict[str, list[dict[str, object]]]:
    """Give `house`'s records by kind, each time in them moved from its made-up now to this one.

    The house says its ages against a fixed moment, so the node tests read them
    whole; the page reads the clock, so here each is carried to the present.
    """
    made_up = house["now"]
    assert isinstance(made_up, int), "the house says the moment its times are told against"
    delta = int(time.time()) - made_up

    def moved(written: str) -> str:
        at = datetime.strptime(written, "%Y-%m-%dT%H:%M:%SZ").replace(tzinfo=UTC).timestamp()
        return datetime.fromtimestamp(at + delta, UTC).strftime("%Y-%m-%dT%H:%M:%SZ")

    kinds = house["kinds"]
    assert isinstance(kinds, dict), "the house holds its records by kind"
    for records in kinds.values():
        for record in records:
            for field in ("read_at", "measured_at"):
                if field in record:
                    record[field] += delta
            said = record.get("detail", {}).get("eero", {})
            for field in ("first_seen", "last_active"):
                if field in said:
                    said[field] = moved(said[field])
    return kinds


@pytest.fixture
def net_daemon(tmp_path: Path) -> Iterator[StandIn]:
    house = at_now(json.loads((HERE / "net.json").read_text()))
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
        "resting": [AT_REST],
        "norate": [("storey", UPSTAIRS), ("device", DISPLAY)],
        "nopath": [("storey", BASEMENT), ("device", WREN)],
        "gull": [AT_REST, ("device", GULL)],
    }
    for parts in steps[state]:
        # A row already open is left so: a second press would shut it.
        if OPEN.search(row(page, *parts).get_attribute("class") or "") is None:
            line(row(page, *parts)).click()
        expect(row(page, *parts), f"a press didn't open {parts}").to_have_class(OPEN)
    settled(page)


def test_the_house_is_drawn_live_as_one_outline(house_page: Page) -> None:
    """At rest the outline is the house: a storey a row, the line in, then those at rest."""
    assert drawn_rows(house_page) == [named(*parts) for parts in HOUSE]
    said = [
        " ".join(text.split()) for text in house_page.locator("#outline .line").all_inner_texts()
    ]
    assert said == [
        "Upstairs 3 devices · its 2.4 GHz radio is busy 42.7 Mb/s now",
        "Main floor 2 devices 6.70 Mb/s now",
        "Basement 2 devices · the router 800 kb/s now",
        "The line in Example ISP · one channel is losing data 50.2 Mb/s now",
        "At rest 3 devices, the last heard 3 hours ago",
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
WINDOWS = """() => [...document.querySelectorAll("#outline > .floor:not(.line-in, .fold)")].map(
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
    assert house_page.evaluate(JOINS) == ["dashed", "solid", "solid", "none", "none"]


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
        "Office display 5 GHz 2.20 Mb/s",
    ], said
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
    joins: [...document.querySelectorAll("#outline > .floor:not(.line-in, .fold)")].map((floor) => {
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
    rate = device(house_page, DISPLAY).locator(".trace .hop").nth(1).locator(".num")
    assert rate.inner_html() == "", (
        f"the hop with no rate drew {rate.inner_html()!r} under its link"
    )


def test_a_device_with_no_known_way_out_opens_to_no_trace_and_says_so_first(
    house_page: Page,
) -> None:
    """Wren is heard on the basement's point and net gave it no way out: no trace, no path lit."""
    opened_to(house_page, "nopath")
    wren = device(house_page, WREN)
    expect(wren.locator(".trace"), "a device with no way out was traced").to_have_count(0)
    facts = wren.locator(":scope > [role=group] > .facts > *").all_inner_texts()
    assert facts[:2] == ["way out", "not known"], f"its facts open on {facts[:2]}"
    expect(house_page.locator("#outline > .floor.lit"), "a path was lit").to_have_count(0)


# The bars of each strip of the line in, by how each is drawn, and each bar's height.
STRIPS = """() => [...document.querySelectorAll("#outline .chan")].map((strip) => ({
  said: strip.getAttribute("aria-label"),
  bars: [...strip.querySelectorAll("rect")].map((bar) => bar.getAttribute("class")),
  tall: [...strip.querySelectorAll("rect")].map((bar) => bar.getBoundingClientRect().height),
  gold: [...strip.querySelectorAll("rect")].map((bar) => getComputedStyle(bar).fill),
}))"""


def test_the_line_in_opens_to_its_channels_and_its_last_test(house_page: Page) -> None:
    """Down and up are strips of channels: the one losing data gold, one with no reading hollow."""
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
    assert down["said"] == "8 channels down, channel 16 losing data, 1 with no reading", down
    assert down["bars"] == ["ok", "ok", "ok", "bad", "ok", "none", "ok", "ok"], down
    assert up["bars"] == ["ok", "ok", "ok", "none"], up
    # Gold as the open row's own words say what is worth a look, not a row's that stepped back.
    look = house_page.evaluate(
        "() => getComputedStyle(document.querySelector('#outline .open > .line .asks')).color"
    )
    assert down["gold"][3] == look, f"the channel losing data isn't gold: {down['gold']}"
    assert look not in down["gold"][:3] + down["gold"][4:], "another channel was drawn gold"
    # The one losing data stands out, and the one with no reading is the least and hollow.
    assert down["tall"][3] == max(down["tall"]), down["tall"]
    assert down["tall"][5] == min(down["tall"]), down["tall"]
    assert down["gold"][5] == "none", f"a channel with no reading was filled: {down['gold'][5]}"
    facts = [
        " ".join(text.split()) for text in inside.locator(":scope > .facts > *").all_inner_texts()
    ]
    assert facts == [
        *("the modem", "192.168.100.1, on for 12 days"),
        *("the router", "by wire from its port wan, 1 Gb/s"),
        *("read", "a moment ago, from the modem's own pages"),
    ], facts
    # The stand-in's modem says its place on its provider's network, which no browser opens.
    expect(inside.locator(".ways"), "a masked address was offered as a page").to_have_count(0)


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


def test_the_modems_page_is_a_way_out_once_its_address_is_one_a_browser_opens(
    network_page: Page, net_daemon: StandIn
) -> None:
    """A modem that gives a plain address is offered as its page, on o."""
    opened_to(network_page, "line")
    modem = dict(net_daemon.records["device"]["device:modem"])
    channels = modem["modem"]
    assert isinstance(channels, dict), "the stand-in's modem holds its channels"
    modem["modem"] = {**channels, "address": "192.168.100.1"}
    net_daemon.tell("device", [modem])
    way = row(network_page, "line").locator(":scope > [role=group] > .ways a")
    expect(way, "the modem's page wasn't offered").to_have_count(1, timeout=PACE_MS)
    expect(way).to_have_attribute("href", "http://192.168.100.1/")
    expect(way).to_have_text("the modem's page o")
    taken = ways_taken(network_page, "o")
    assert taken == [["o", "http://192.168.100.1/"]], f"o took {taken}"


def test_those_at_rest_open_at_the_storeys_level_the_last_heard_first(house_page: Page) -> None:
    """At rest is one row; opened, its devices are rows of the outline itself, newest first."""
    opened_to(house_page, "resting")
    assert drawn_rows(house_page)[len(HOUSE) :] == [
        named("device", GULL),
        named("device", "mac:00:00:5e:00:53:31"),
        named("device", "mac:00:00:5e:00:53:32"),
    ]
    rested = house_page.locator("#outline > .floor.resting > .line")
    said = [" ".join(text.split()) for text in rested.all_inner_texts()]
    assert said == ["gull last on Main floor 3h", "Porch light last on Basement 5h", "Spare tablet"]
    levels = house_page.locator("#outline > .floor.resting").evaluate_all(
        "(rows) => rows.map((row) => row.getAttribute('aria-level'))"
    )
    assert levels == ["1", "1", "1"], "a device at rest was drawn a level in"
    # Opening the fold sends nothing back: a fold holds nothing, so nothing is on the way to it.
    expect(house_page.locator("#outline"), "an opened fold made the house recede").to_have_class(
        "ol"
    )
    opened_to(house_page, "gull")
    gull = device(house_page, GULL)
    facts = gull.locator(":scope > [role=group] > .facts > *").all_inner_texts()
    assert facts[:4] == ["last on", "Main floor", "last heard", "3 hours ago"], facts
    expect(gull.locator(".trace"), "a device at rest was traced").to_have_count(0)
    # Shutting the fold takes the device open inside it along, so nothing is open unseen.
    line(row(house_page, *AT_REST)).click()
    expect(house_page.locator("#outline > .floor.resting"), "the fold kept its rows").to_have_count(
        0
    )
    expect(house_page.locator("#outline"), "a row unseen stayed open").to_have_class("ol")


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
    expect(house_page.locator("#outline > .fact.more")).to_have_text("1 of 10 devices")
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
    expect(network_page.locator("#outline > .floor.found"), "t found nothing").to_have_count(7)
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
    expect(network_page.locator("#outline > .floor.found"), "t found nothing").to_have_count(7)
    said = network_page.evaluate(STRENGTHS)
    stepped_back = [name for name, drawn in said.items() if drawn != WHOLE]
    assert stepped_back == [], f"these found stepped back for a row no one sees: {stepped_back}"
    # The walk can't shut a row the find has put away, so stepping out lets go of the find
    # and the house is as it stood, the device still open; the next step out is the walk's.
    network_page.locator("#outline").focus()
    network_page.keyboard.press("-")
    expect(network_page.locator("#finding"), "stepping out kept the find").to_be_hidden()
    expect(device(network_page, KESTREL), "letting go shut what was open").to_have_class(OPEN)
    network_page.keyboard.press("Escape")
    expect(device(network_page, KESTREL), "Escape didn't step out a level").not_to_have_class(
        OPEN, timeout=PACE_MS
    )
    expect(storey(network_page, UPSTAIRS), "Escape stepped out two levels").to_have_class(OPEN)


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


def test_a_find_matches_those_at_rest_and_by_address_and_says_when_none_does(
    network_page: Page,
) -> None:
    """A device at rest is found as one, an address finds its device, and nothing found says so."""
    network_page.keyboard.press("/")
    network_page.keyboard.type("gull")
    found = line(device(network_page, GULL))
    assert " ".join(found.inner_text().split()) == "gull at rest · last on Main floor 3h"
    network_page.keyboard.press("Enter")
    expect(device(network_page, GULL), "Return didn't open the device at rest").to_have_class(OPEN)
    expect(row(network_page, *AT_REST), "its fold didn't open with it").to_have_class(OPEN)
    network_page.keyboard.press("/")
    network_page.keyboard.type("4.61")
    assert drawn_rows(network_page) == [named("device", KESTREL)]
    network_page.locator("#find").fill("zzz")
    expect(network_page.locator("#outline .empty")).to_have_text("No device is named like zzz.")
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


@pytest.mark.parametrize("state", ["open", "deep", "line", "resting", "nopath"])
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
        rows = "#outline :is(.kid, .resting > .line)" + (
            "" if size[0] == DESK else ", #outline .hop"
        )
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
        named("device", DISPLAY),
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
    taken = ways_taken(network_page, "m", "o")
    assert taken == [["m", "../mycelium/#machine=kestrel"]], f"the keys took {taken}"
    # A device that is no machine of the mycelium has no way out to show.
    line(device(network_page, DISPLAY)).click()
    expect(device(network_page, DISPLAY)).to_have_class(OPEN)
    expect(network_page.locator("#outline .ways"), "a way out led nowhere").to_have_count(0)


def test_a_key_tapped_in_the_list_of_keys_does_what_pressing_it_does(network_page: Page) -> None:
    """The list the head's Keys opens names each key, and a tap on one closes it and acts."""
    keys = network_page.locator("#keys")
    network_page.locator(".way-keys").click()
    expect(keys, "Keys didn't open the list").to_be_visible()
    keys.get_by_role("button", name="j", exact=True).click()
    expect(keys, "a tapped key left the list open").to_be_hidden()
    expect(cursor(network_page), "a tapped j didn't step").to_have_attribute(
        "data-id", named("storey", MAIN)
    )
    network_page.keyboard.press("?")
    expect(keys, "? didn't open the list").to_be_visible()
    keys.get_by_role("button", name="Return", exact=True).click()
    expect(storey(network_page, MAIN), "a tapped Return didn't open the row").to_have_class(OPEN)
    expect(
        network_page.locator("#outline"), "the keys didn't go back to the outline"
    ).to_be_focused()
    network_page.keyboard.press("?")
    network_page.keyboard.press("Escape")
    expect(keys, "Escape didn't close the list").to_be_hidden()
    expect(storey(network_page, MAIN), "Escape on the list stepped the page out").to_have_class(
        OPEN
    )


def test_the_keys_in_the_list_of_keys_are_one_stop_for_tab(network_page: Page) -> None:
    """Tab passes the keys the list offers in one press; the arrows, Home and End step them."""
    # Before the list is ever opened, so no focus of its opening has chosen the stop.
    stops = network_page.locator('#keys dt [role=button][tabindex="0"]')
    expect(stops, "Tab stops on more than one of the list's keys").to_have_count(1)
    network_page.locator(".way-keys").click()
    taps = network_page.locator("#keys dt [role=button]")
    expect(taps, "the list's keys weren't made pressable").to_have_text(
        ["j", "k", "g", "G", "Return", "-", "/", "m", "o"]
    )
    taps.first.focus()
    network_page.keyboard.press("ArrowDown")
    expect(taps.nth(1), "an arrow didn't move to the next key").to_be_focused()
    network_page.keyboard.press("End")
    expect(taps.last, "End didn't move to the last key").to_be_focused()
    network_page.keyboard.press("ArrowRight")
    expect(taps.first, "an arrow past the last key didn't come round to the first").to_be_focused()
    network_page.keyboard.press("ArrowUp")
    network_page.keyboard.press("Home")
    expect(taps.first, "Home didn't move to the first key").to_be_focused()
    # The outline's keys stay its own under the list: none of those arrows stepped its cursor.
    expect(cursor(network_page), "an arrow on a key stepped the outline").to_have_attribute(
        "data-id", named("storey", UPSTAIRS)
    )
    # A chord is the browser's own, and no step among the keys.
    network_page.keyboard.press("Alt+ArrowDown")
    network_page.keyboard.press("Shift+ArrowDown")
    expect(taps.first, "a chord stepped among the keys").to_be_focused()
    network_page.keyboard.press("ArrowDown")
    network_page.keyboard.press("Tab")
    left = network_page.evaluate("() => document.activeElement.closest('#keys dt') === null")
    assert left, "Tab stopped on a second key in the list of keys"
    network_page.keyboard.press("Shift+Tab")
    expect(taps.nth(1), "Tab back didn't come to the key last left").to_be_focused()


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
    box = line(storey(network_page, BASEMENT)).bounding_box()
    assert box is not None, "the basement's row isn't drawn"
    network_page.mouse.move(box["x"] + box["width"] / 2, box["y"] + box["height"] / 2)
    expect(cursor(network_page), "the pointer didn't take the cursor").to_have_attribute(
        "data-id", named("storey", BASEMENT)
    )
    expect(storey(network_page, BASEMENT), "its sprig didn't come in").not_to_have_class(STAYED)
    assert network_page.evaluate(ROWS_AT) == before, "moving the cursor moved a row"
    paints = network_page.evaluate(CURSOR_PAINTS)
    unpainted = {**UNPAINTED, "fill": network_page.evaluate(CLEAR)}
    assert paints == unpainted, f"the row under the cursor paints {paints}"


def test_a_pointer_that_has_not_moved_takes_no_cursor_from_a_key(network_page: Page) -> None:
    """A page moving under a still pointer tells of a move too, which gives its row no cursor."""
    box = line(storey(network_page, BASEMENT)).bounding_box()
    assert box is not None, "the basement's row isn't drawn"
    at = (box["x"] + box["width"] / 2, box["y"] + box["height"] / 2)
    network_page.mouse.move(*at)
    expect(cursor(network_page), "the pointer didn't take the cursor").to_have_attribute(
        "data-id", named("storey", BASEMENT)
    )
    network_page.keyboard.press("k")
    expect(cursor(network_page), "k didn't step to the main floor").to_have_attribute(
        "data-id", named("storey", MAIN)
    )
    # The same place told again, as the browser tells it when the page scrolls under it.
    network_page.mouse.move(*at)
    network_page.evaluate("() => new Promise((frame) => requestAnimationFrame(frame))")
    expect(cursor(network_page), "a pointer that never moved took the cursor").to_have_attribute(
        "data-id", named("storey", MAIN)
    )


def test_an_address_naming_a_device_opens_its_floor_and_the_device_inside_it(
    browser: Browser, network_served: Served
) -> None:
    """#device=NAME opens that device where it is, by its name or by net's id, as others link it."""
    root, _ = network_served
    for address, key, holder in [
        ("#device=kestrel", KESTREL, ("storey", UPSTAIRS)),
        ("#device=mac%3A00%3A00%3A5e%3A00%3A53%3A21", TERN, ("storey", MAIN)),
        ("#host=kestrel", KESTREL, ("storey", UPSTAIRS)),
        ("#device=gull", GULL, AT_REST),
    ]:
        opened = Opened(browser, f"{root}network/{address}", SIZES[-1], "dark")
        try:
            page = opened.page
            says_it_stands(page, "live")
            expect(device(page, key), f"{address} didn't open its device").to_have_class(
                OPEN, timeout=PACE_MS
            )
            expect(row(page, *holder), f"{address} didn't open what holds it").to_have_class(OPEN)
            expect(cursor(page), f"{address} left the cursor elsewhere").to_have_attribute(
                "data-id", named("device", key)
            )
        finally:
            opened.close()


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


def test_a_record_that_changes_nothing_drawn_writes_nothing_again(
    network_page: Page, mycelium_node: StandIn
) -> None:
    """The outline is written only where it differs, so what stands is never drawn over."""
    # A machine's cells are said only once it's open, so at rest one leaving changes no row.
    kept = "() => document.querySelector('#outline [role=treeitem]').dataset.kept"
    network_page.evaluate(
        "() => { document.querySelector('#outline [role=treeitem]').dataset.kept = 'yes'; }"
    )
    network_page.evaluate(FRAMES_COUNTED)
    mycelium_node.tell("cell", gone=["cell:TERN01"])
    network_page.wait_for_function("() => globalThis.framesDrawn > 0", timeout=PACE_MS)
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
    net_daemon.leave()
    says_it_stands(network_page, "broken")
    expect(network_page.locator("#asof")).to_contain_text("This is how it stood then.")
    expect(
        network_page.locator("#asof"), "a stopped feed still named its sources"
    ).not_to_contain_text("Read from")
    expect(device(network_page, PRINTER), "the house was dropped with net").to_have_count(1)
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
    expect(network_page.locator("#asof")).to_have_text(READ_FROM)


def test_a_sites_server_that_goes_is_said_stale(
    network_opened: Opened, network_served: Served
) -> None:
    """Stale, the page keeps what it drew and says it can't reach the sites' server."""
    page = network_opened.page
    reads_whole(page)
    _, server = network_served
    network_opened.loses(server)
    says_it_stands(page, "stale")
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
            # A page joining the watch the server holds as broken is told every kind empty,
            # which mustn't read as a calm, empty house.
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
    """A visit held unseen shows at the reader's first Tab or key, and at its cap when silent."""
    root, _ = network_served
    # Each visit's feeds stay silent, so nothing draws: only the reader's act, or the cap, can
    # show it. The last notes how seen the page was as its markup was read, for the cap's case.
    # What readies and reads such a visit is live_page.py's, named by it here.
    loaded = "document.addEventListener('DOMContentLoaded', () => { globalThis.loaded = %s; });"
    visits: list[tuple[tuple[str, ...], Callable[[Page], None]]] = [
        (
            (live_page.CAP_HELD, live_page.TABBED),
            lambda page: live_page.shows_at_a_tab(page, "Skip to the house"),
        ),
        ((live_page.CAP_HELD,), live_page.shows_at_a_key),
        (
            (live_page.FIRST_SEEN, loaded % "{ opacity: getComputedStyle(document.body).opacity }"),
            lambda page: live_page.shown_by_its_cap(
                page, "#outline [role=treeitem]", "whose net is silent"
            ),
        ),
    ]
    for scripts, shows in visits:
        ready = live_page.readied(*scripts, silent=True)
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
      rested_name_size: px(getComputedStyle(one(".resting > .line .name")).fontSize),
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
        "rested_name_size": 20,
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
        "rested_name_size": 17,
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
        line(row(page, *AT_REST)).click()
        expect(device(page, GULL), "the fold didn't open to gull").to_be_visible()
        settled(page)
        said = page.evaluate(LOOK_MEASURED)
        wanted = LOOK[size[0]]
        astray = {
            name: (round(said["look"][name], 1), measure)
            for name, measure in wanted.items()
            if abs(said["look"][name] - measure) > LOOK_WITHIN
        }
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
    for parts in [("storey", MAIN), ("storey", BASEMENT), ("line",), AT_REST, ("device", PRINTER)]:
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
    browser: Browser, network_served: Served, size: tuple[int, int], look: str
) -> None:
    """Each of the drawing's six states and its three edge cases holds the look's rules, opened."""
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
        # the line in with its channel of no reading, those at rest, one of them, and finding.
        for state in ("open", "deep", "norate", "nopath", "line", "resting", "gull"):
            opened_to(page, state)
            holds(state)
        page.keyboard.press("/")
        page.keyboard.type("t")
        expect(page.locator("#outline > .floor.found"), "t found nothing").to_have_count(7)
        holds("find")
        wide = page.evaluate("() => document.documentElement.scrollWidth - innerWidth")
        assert wide <= 0, f"the page is {wide} px wider than its window at {size}"
    finally:
        opened.close()
