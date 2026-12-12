"""The disk's page reads live from its daemon, through the sites' server, in a real browser.

The page is the one Nix builds, served by the real local-sites server beside a
stand-in disk-account daemon (modules/local-sites/tests/stand_in_daemon.py)
holding a day's account in the shape the daemon tells (disk-account.json),
read a minute ago and counted three hours before, through the disk feed exactly
as modules/local-sites/disk.nix declares it (DISK_KINDS), which must pass each
field it declares and none it holds back (DISK_HELD_BACK). The page must say
it's live with the disk's sentence and every class listed, take the disk's use
as the daemon reads it and a class as it's counted while moving nothing under
the reader, keep a row's fold and the keys on it through a reading that draws
it afresh, say what has gone since the count and keep its cargo under the
water, say its moments again as the clock moves with nothing told and nothing
shifting, draw the hold again for the room a narrowed window leaves, leave no
disk drawn once its record goes, say broken when the daemon
stops while keeping what it drew and live once it's back, say stale when the
server goes, say a daemon it never reached as unheard, a machine that runs
none as that and a socket that refuses as a daemon not answering, with why and
no path, stand live and as it opens once a daemon answers there with no disk
yet, and draw the account once it tells one, keep what it said
of a machine that runs none while the server is away, say why with no path
where the server comes back to a daemon gone, having moved nothing under its
standing line as that went stale and then broken, nor at two narrower phones'
widths as it went stale in three lines, its glyph level with its words' first
line, say a record it can't
read and name the disk it shows beside one, name a disk that stands where the
root's would, say a line of the feed it couldn't take until the records come
whole again, draw a record's words as words and never as markup, say a record
whose mount opens on no slash unread and offer it as no place, draw no path
and no folder's name an older daemon tells, step its rows by the keys, from
either end with no row stepped to, and by a tap on j, k, a, g or G in the list
its head's "?" opens, with no key and no switch in that head, show a second
disk as a place to go, move nothing when one is told later and lay the disks'
row wholly under the head and over the hold's first ink, where a press on the
head's link still arrives, keep nine disks on that one line, which scrolls
within itself, bring the place of a disk newly shown into the row, to its middle
or to the start of one wider than the row, as where Shift+Tab reaches such a place
from the one after it, and leave the row where the reader
panned it at a reading, ask for no scrollbar on that row and bring a place the row
cuts wholly into it once Tab reaches it, with its ring inside its box, and bring
nothing in under a press on the part of such a place that shows, whose disk it shows,
keep the row's foot over the hold's first ink once the disk shown
is nearly full, and where a figure beside the hull stands highest and is still written
over the water or the line, keep a disk through an address that names none, take words in
the address that open on no slash as no disk, and a name holding a control or a mark
of format or longer than a path, say a name from the root that no disk has back, cut
and isolated, with the account off the page until a link back is followed, forget
such a name once its address holds no fragment and keep it through the skip link's,
keep a told disk the one shown through Back to the plain address and say it by name,
with no account, once it goes under that address,
say a disk asked for whose record it can't read as unread and never as untold, and
forget it, the first disk shown, once Back leaves its address no fragment,
say a disk asked for and no longer told, keep to its budget, and pass
the web-design skill's page checks at a phone's width and a desk's in both
looks. Anything the page logs fails it. The server, the browser and the tab
are modules/local-sites/tests/live_page.py's.
Long because every case reads the one page against the one stand-in daemon and
the day it holds, which a split would copy into each half.
"""

import copy
import itertools
import json
import os
import re
import socket
import time
from contextlib import contextmanager
from datetime import datetime
from pathlib import Path
from typing import TYPE_CHECKING, TypedDict
from urllib.parse import quote

import pytest
from live_page import LOOKS, SIZES, Budget, Opened, Served, serving, serving_again
from playwright.sync_api import Browser, Locator, Page, WebSocket, WebSocketRoute, expect
from stand_in_daemon import StandIn

if TYPE_CHECKING:
    from collections.abc import Iterator

type Record = dict[str, object]
# A box on the page: its left, top, right and foot, in pixels from the page's own top.
type Box = list[float]


class Stands(TypedDict):
    """Where the first screen's parts stand, as STANDS answers."""

    head: list[Box]
    hold: Box
    row: Box
    ink: float


# The disk's figures show the moment the feed hands them on, so a change must show inside this.
PACE_MS = 6000
# The server watches a daemon that went again every 2 seconds (upstream.rs's
# AGAIN) while the page stays connected to it, so a daemon back is live well
# inside this.
BACK_MS = 12000
GIB = 1 << 30
# What the day's disk comes to: how full, and how many classes are past their lines.
SAID = "69.2% full, four over."
# Every row of the day's manifest: nineteen classes, what they share, what none
# has counted, and the filesystem's own.
ROWS = 22
# The crates the day's hold stows: each class and what they share, since what none has
# counted holds nothing and the filesystem's own lies under them as ballast.
CRATES = 20
# A path as an older daemon might tell one in a field that is nothing else, which the
# feed's declaration leaves out, one inside a field the feed holds back, and one inside
# a field the feed passes whole.
UNDECLARED = "/home/someone/undeclared"
HELD_BACK = "/home/someone/held-back"
NESTED = "/home/someone/nested"
# What the page says on a machine that runs no daemon: under its title, and under its head.
NONE_RUNS = (
    "Not hearing the disk's account. No disk-account daemon runs on this machine, "
    "so there is no account to draw."
)
NONE_HERE = "The disk's account shows on a machine that runs its daemon."
# What it says under its head as it opens, of a daemon that will tell an account.
ONE_WILL = (
    "The disk's account shows here once its daemon tells one. Until then, "
    "disk-guard account says it in a terminal."
)
# Words that are markup, and a quote that would break out of an attribute.
HOSTILE = "Mend the <b>Hull</b> & \"oars\" ' onmouseover='x' <img src=x>"
# The page's address made to name the disk at a mount, as a link to it does.
NAMED_IN_THE_ADDRESS = "mount => { location.hash = `#disk=${encodeURIComponent(mount)}`; }"
# The longest a move of the address may go unheard, or heard with no frame drawn after
# it, in milliseconds: what the suite's plugin gives a wait that ends on a frame
# (`CAPPED_MS`, live_page.py), since a loaded builder's frames come late. It is the ceiling
# on a wait for an event and measures nothing: a move the page hears answers as it is
# heard, and one it never hears fails its case in words, where a promise nothing settles
# would hold the build until something outside ended it. The page's own clock counts it,
# so the helpers under it are for a tab whose clock no test has taken: in one that has,
# the ceiling comes only as the test moves the clock.
UNHEARD_MS = 10_000
# What the two helpers under it wait by. It makes `move` and answers `answer` once the
# page has heard its address change and a frame has been drawn after it. A move that
# refuses, or that no such change and frame follow inside UNHEARD_MS, rejects instead,
# saying what was `asked`, which of the two never came, the address as it stands, to 160
# characters, and how many entries the tab's history holds.
ONCE_HEARD = """(asked, move, answer) => new Promise((heard, refused) => {
  let changed = false;
  const refuse = (why) => {
    clearTimeout(unheard);
    const stood = `the address opens ${location.href.slice(0, 160)}`;
    const held = `the tab's history holds ${history.length}`;
    refused(new Error(`${asked} was asked and ${why}: ${stood} and ${held}`));
  };
  const unheard = setTimeout(
    () => refuse(
      changed
        ? "the page heard its address change and drew no frame after it in UNHEARD_MS ms"
        : "the page heard no change of address in UNHEARD_MS ms",
    ),
    UNHEARD_MS,
  );
  addEventListener("hashchange", () => {
    changed = true;
    requestAnimationFrame(() => {
      clearTimeout(unheard);
      heard(answer());
    });
  }, { once: true });
  move(refuse);
})""".replace("UNHEARD_MS", str(UNHEARD_MS))
# The same as NAMED_IN_THE_ADDRESS, answering only once the page has heard the address
# change and a frame has been drawn after it, with the address as it then stands: what
# the page made of the name is on it by then, and no later address has drawn over it.
HEARD_IN_THE_ADDRESS = (
    "(mount) => ("
    + ONCE_HEARD
    + """)(
  `The address #disk=${encodeURIComponent(mount).slice(0, 80)}`,
  () => { location.hash = `#disk=${encodeURIComponent(mount)}`; },
  () => location.hash,
)"""
)
# The page's address moved with no load, to the fragment `to` or back one entry of the
# tab's history, answering as that does: once the page has heard it and drawn a frame.
# Back is refused at once where the entry behind is not this page's own, another address
# of the same document: the tab opens on a blank page before the one under test, so Back
# from the page's first entry unloads it, and nothing it then said would name the cause.
MOVED_IN_THE_ADDRESS = (
    "(to) => ("
    + ONCE_HEARD
    + """)(
  to === "back" ? "Back" : `The fragment ${JSON.stringify(to)}`,
  (refuse) => {
    if (to !== "back") {
      location.hash = to;
    } else if (navigation.entries()[navigation.currentEntry.index - 1]?.sameDocument) {
      history.back();
    } else {
      refuse("no entry of this page's lies behind to go back to");
    }
  },
  () => location.href,
)"""
)
# Where what lies under the standing line's words stands on the page, to a tenth of a
# pixel: the line of stamps and the hold. A sentence that takes more lines than the one
# before it must move neither. Read once the page's faces are in, as STANDS is, so two
# readings held equal don't straddle a face's swap. Third in `stands`, how far down the
# glyph's middle is from the middle of the words' first line, read from the words
# themselves and not their box, which keeps room for lines they may not take. Beside
# them how many lines the words take, how tall the first is, and the words. The lines
# are counted from the boxes of the words' one run of text, as the kit's `tell` writes
# them: markup in the standing line would give boxes of its own and miscount.
UNDER_THE_STANDING = """async () => {
  await document.fonts.ready;
  const top = (part) => document.querySelector(part).getBoundingClientRect().top + scrollY;
  const tenths = (edge) => Math.round(edge * 10) / 10;
  const standing = document.querySelector("#standing");
  const words = document.createRange();
  words.selectNodeContents(standing);
  const lines = [...words.getClientRects()];
  if (lines.length === 0) throw new Error("the standing line drew no words");
  const middle = (box) => (box.top + box.bottom) / 2;
  const glyph = document.querySelector(".glyph").getBoundingClientRect();
  return {
    stands: [
      tenths(top("#stamps")),
      tenths(top("#hull")),
      tenths(middle(glyph) - middle(lines[0])),
    ],
    lines: new Set(lines.map((line) => Math.round(line.top))).size,
    tall: tenths(lines[0].height),
    said: standing.textContent,
  };
}"""
# How far the glyph's middle may stand from the middle of its words' first line and
# still be level with it, as a share of that line's height, so a theme's taller line
# moves the bound with it. Measured, the two middles stand within a tenth of a pixel at
# every size here; centred on a box kept for two lines the glyph is over half a line off.
LEVEL_WITHIN = 0.25
# What the page counts of its own layout shift from when this runs, in a tab whose
# clock a test moves, where the skill's own probe would wait on that clock.
SHIFT_WATCHED = """() => {
  window.shifted = [];
  window.shiftWatch = new PerformanceObserver((list) => {
    window.shifted.push(...list.getEntries());
  });
  window.shiftWatch.observe({ type: "layout-shift" });
}"""
SHIFTED = """async () => {
  await new Promise((drawn) => requestAnimationFrame(() => requestAnimationFrame(drawn)));
  const box = (rect) => [rect.x, rect.y, rect.width, rect.height].map(Math.round).join(" ");
  const moved = ({ node, previousRect, currentRect }) => {
    const named = node instanceof Element ? node : node?.parentElement;
    return `${named?.localName}#${named?.id} from ${box(previousRect)} to ${box(currentRect)}`;
  };
  return [...window.shifted, ...window.shiftWatch.takeRecords()].map(
    (shift) => `${shift.value.toFixed(5)} by ${shift.sources.map(moved).join(", ")}`,
  );
}"""
# Where the water stands outside the hull and where each crate's top does, as drawn.
WATER_AND_CRATES = """() => {
  const wave = document.querySelector("#hull .wave").getAttribute("d");
  const level = Number(/^M[0-9.]+ ([0-9.]+)/u.exec(wave)[1]);
  const tops = [...document.querySelectorAll("#hull .crate .box")].map((box) =>
    Number(box.getAttribute("y")),
  );
  return [level, Math.min(...tops), tops.length];
}"""
# Where the head, each of its parts, the hold's figure and the disks' row stand, each as
# its box, and where the hold's first ink is: the top of the highest shape it draws, which
# is its box's less half the stroke it is drawn in, since a shape's box leaves its stroke out.
# Read once the page's faces are in, as the other live suites measure: the theme's swap in
# over stand-ins, and two readings held equal to a tenth of a pixel must not straddle one.
STANDS = """async () => {
  await document.fonts.ready;
  const box = (part) => {
    const { left, top, right, bottom } = document.querySelector(part).getBoundingClientRect();
    return [left, top + scrollY, right, bottom + scrollY].map((edge) => Math.round(edge * 10) / 10);
  };
  const inks = [...document.querySelectorAll("#hull svg :is(path, rect, circle, text)")].map(
    (shape) => {
      const style = getComputedStyle(shape);
      const stroke = style.stroke === "none" ? 0 : Number.parseFloat(style.strokeWidth) / 2;
      return shape.getBoundingClientRect().top + scrollY - stroke;
    },
  );
  const parts = [".help", ".eyebrow", "h1", ".lede", ".standing"];
  return {
    head: [box(".page-head"), ...parts.map((part) => box(`.page-head > ${part}`))],
    hold: box("figure.hold"),
    row: box("#disks"),
    ink: Math.min(...inks),
  };
}"""
# How far the middle of the place of the disk shown stands from the middle of the disks'
# row, in pixels, to its right where over nothing.
OFF_CENTRE = """() => {
  const middle = (part) => {
    const { left, right } = document.querySelector(part).getBoundingClientRect();
    return (left + right) / 2;
  };
  return middle("#disks [aria-current]") - middle("#disks");
}"""
# How far along a reader pans the disks' row in pixels: past its first place, and short of
# where nine disks' row ends at either width.
PANNED = 120
# The disks' row panned so the place at `nth` stands half in it, cut by the row's far edge.
HALF_IN = """(nth) => {
  const row = document.querySelector("#disks");
  const place = row.querySelectorAll("a")[nth];
  row.scrollLeft = place.offsetLeft + place.offsetWidth / 2 - row.clientWidth;
}"""
# How far along the disks' row is panned, and a point in the middle of the part the row
# shows of the place at `nth`, which its far edge cuts. How far along it is as a click
# next lands, before the page answers it, is kept for the test to read after.
PRESSED_AT = """(nth) => {
  const row = document.querySelector("#disks");
  const shown = row.getBoundingClientRect();
  const place = row.querySelectorAll("a")[nth].getBoundingClientRect();
  const kept = { capture: true, once: true };
  addEventListener("click", () => { window.rowAtThePress = row.scrollLeft; }, kept);
  return [row.scrollLeft, (place.left + shown.right) / 2, (place.top + place.bottom) / 2];
}"""
# What a first visit to the page may cost, drawn from the day's account: the
# hold's crates and the twenty-two rows with their gauges and folds are most of
# its elements, and its five sheets, seven modules and the theme's parts.css,
# for the log's and the stores' counts, thirteen of its files.
BUDGET = Budget(files=30, kilobytes=476, elements=1113)
# Two windows narrower than the suite's phone, inside the sheet's narrowest rule (22.5rem,
# 360 px): the narrowest a phone is, and one 4 px inside the 348 px to which the kit's
# stale sentence took three lines at each of eight times tried, the narrowest and widest a
# clock says among them. The second holds the rule's reach: cut back to a narrower width,
# the rule leaves that window the phone's two lines for a sentence that takes three.
NARROWEST = [(320, 844), (344, 844)]
# How many lines the sheet keeps the standing line's words at a desk's width, with no rule,
# and at a phone's, by its wider rule.
A_DESK_KEEPS = 1
A_PHONE_KEEPS = 2


def the_day() -> Record:
    """Give the day's record, read a minute ago and counted three hours before."""
    told = json.loads(Path(__file__).with_name("disk-account.json").read_text())
    record: Record = told["kinds"]["disk-account"][0]
    now = int(time.time())
    record["read_at"] = now - 60
    record["counted_at"] = now - 3 * 3600
    return record


def listed(record: Record, field: str) -> list[Record]:
    """Give a copy of the list of objects `record` holds as `field`."""
    held = copy.deepcopy(record[field])
    assert isinstance(held, list), f"the day's {field} is a list"
    return held


def since(record: Record, more: int) -> Record:
    """Give `record`'s fields as the daemon reads them once `more` bytes more of data are stored.

    Fewer where `more` is under nothing: written or cleared by day. The disk's own
    figures move and its classes stay as counted, with what none has counted the
    guard's own remainder, never under nothing, as day.ts's `since` has it.
    """
    pool = copy.deepcopy(record["btrfs"])
    assert isinstance(pool, dict), "the day's disk is Btrfs"
    data = pool["data"]
    data["stored_bytes"] += more
    data["empty_bytes"] -= more
    # Data past its chunks' empty room is cut new chunks from what's unallocated.
    short = max(0, -data["empty_bytes"])
    data["empty_bytes"] += short
    data["chunks_bytes"] += short
    pool["unallocated_bytes"] -= short
    now = {
        "data stored": data["stored_bytes"],
        "data chunks' empty room": data["empty_bytes"],
        "unallocated": pool["unallocated_bytes"],
    }
    lines = listed(record, "lines")
    for line in lines:
        line["bytes"] = now.get(str(line["name"]), line["bytes"])
    return {
        "key": record["key"],
        "used_bytes": bytes_of(record, "used_bytes") + more,
        "free_bytes": bytes_of(record, "free_bytes") - more,
        "divided_bytes": bytes_of(record, "divided_bytes") + more,
        "uncounted_bytes": max(0, bytes_of(record, "uncounted_bytes") + more),
        "btrfs": pool,
        "lines": lines,
        "read_at": int(time.time()),
    }


def bytes_of(record: Record, field: str) -> int:
    """Give the count of bytes `record` holds as `field`."""
    held = record[field]
    assert isinstance(held, int), f"the day's {field} is a count of bytes, not {held!r}"
    return held


def with_class(record: Record, called: str, more: Record) -> list[Record]:
    """Give `record`'s classes with the one `called` so changed by `more`."""
    classes = listed(record, "classes")
    for each in classes:
        if each["name"] == called:
            each.update(more)
    return classes


def with_budget(record: Record, called: str, more: Record) -> list[Record]:
    """Give `record`'s budgets with the one on the class `called` changed by `more`."""
    budgets = listed(record, "budgets")
    for held in budgets:
        if held["on"] == "class" and held["class"] == called:
            held.update(more)
    return budgets


@pytest.fixture
def day() -> Record:
    return the_day()


@pytest.fixture
def accounting_daemon(tmp_path: Path, day: Record) -> Iterator[StandIn]:
    stand_in = StandIn(
        tmp_path / "disk-account.sock", "disk-account", {"disk-account": [day]}
    ).start()
    yield stand_in
    stand_in.leave()


@pytest.fixture
def disk_served(tmp_path: Path, accounting_daemon: StandIn) -> Iterator[Served]:
    feed = {"socket": str(accounting_daemon.path), "kinds": json.loads(os.environ["DISK_KINDS"])}
    with serving(tmp_path, {"disk": os.environ["DISK_SITE"]}, {"disk": feed}) as served:
        yield served


@pytest.fixture
def disk_opened(browser: Browser, disk_served: Served) -> Iterator[Opened]:
    root, _ = disk_served
    opened = Opened(browser, f"{root}disk/", SIZES[-1], "dark")
    try:
        opened.first(drawn)
        yield opened
    finally:
        opened.close()


def drawn(page: Page) -> None:
    """Read the page live with the day's disk said and listed, its first reading."""
    the_page_stands(page, "live")
    the_page_says(page, SAID, "the page missaid the day's disk")
    expect(page.locator("#manifest > li"), "the manifest missed a row").to_have_count(ROWS)


def the_page_stands(page: Page, state: str, timeout: int = PACE_MS) -> None:
    standing = page.locator("#standing")
    expect(standing, f"the disk's page never said it was {state}").to_have_attribute(
        "data-state", state, timeout=timeout
    )


def the_page_says(page: Page, said: str, why: str) -> None:
    expect(page.locator("#said"), why).to_have_text(said, timeout=PACE_MS)


def the_keys_are_on(page: Page, key: str, why: str) -> None:
    """Expect the row `key` names to hold focus, and no other row's crate to be marked."""
    held = page.locator("#manifest > li:has(summary:focus)")
    expect(held, why).to_have_attribute("data-key", key, timeout=PACE_MS)
    # A row with nothing in it, and the filesystem's own, have no crate to mark.
    marked = page.locator(f'#hull .crate.on:not([data-key="{key}"])')
    expect(marked, f"{why}: another row's crate was marked").to_have_count(0)


def test_the_disk_is_drawn_live_with_every_class_listed_largest_first(
    disk_opened: Opened,
) -> None:
    page = disk_opened.page
    the_page_stands(page, "live")
    the_page_says(page, SAID, "the page missaid the day's disk")
    keys: list[str] = page.locator("#manifest > li").evaluate_all(
        "rows => rows.map(row => row.dataset.key)"
    )
    assert keys[:5] == [
        "class:the yard's git store",
        "class:swap files",
        "class:rest of home",
        "class:Nix store",
        "own",
    ], f"the rows were listed {keys}"
    over = page.locator('#manifest > li[data-standing="over"] .says')
    expect(over, "the rows past a line didn't say by how much, or that a folder is").to_have_text(
        ["over by 8.3", "over by 79.2", "over by 33.3", "over by 7.3", "within, one folder over"]
    )
    expect(page.locator("#lede"), "the lede didn't say the disk against its line").to_contain_text(
        "The disk holds 659.4 GiB, 7.6 under your 70% line."
    )
    # A minute ago and three hours ago are yesterday's for a while after midnight.
    a_moment = r"(yesterday )?at \d\d:\d\d"
    expect(
        page.locator("#stamps"), "the page didn't say when the disk was read and counted"
    ).to_have_text(re.compile(rf"^Disk read {a_moment} · classes counted {a_moment}$"))
    crates = page.locator("#hull .crate")
    expect(crates, "the hold didn't stow a crate for each class holding anything").to_have_count(
        CRATES
    )
    expect(page.locator("#log"), "the log didn't say the drive's wear").to_contain_text(
        "of the drive's rated life is used"
    )
    expect(page.locator("#stores"), "the stores didn't say the store").to_contain_text(
        "in 81,204 paths of the Nix store"
    )
    expect(page.locator("#notes"), "a count with no notes said it had some").to_be_hidden()


def test_the_disks_use_moves_as_the_daemon_reads_it_and_nothing_under_the_reader_does(
    disk_opened: Opened, accounting_daemon: StandIn, day: Record
) -> None:
    page = disk_opened.page
    the_page_says(page, SAID, "the page missaid the day's disk")
    # The reader opens a row and stays on it, as the keys leave them.
    row = page.locator('#manifest > li[data-key="class:rest of home"]')
    row.locator("summary").click()
    expect(row.locator("details"), "the row didn't open").to_have_attribute("open", "")
    row.evaluate("row => { row.dataset.seen = 'before'; }")
    # Fourteen GiB written since the count: the disk reads fuller, and no class has it yet.
    accounting_daemon.tell("disk-account", changed=[since(day, 14 * GIB)])
    the_page_says(page, "70.7% full, past your line.", "the disk's new use wasn't heard")
    expect(row, "a reading drew the reader's row afresh").to_have_attribute("data-seen", "before")
    expect(row.locator("details"), "a reading shut the row").to_have_attribute("open", "")
    the_keys_are_on(page, "class:rest of home", "a reading took the keys off the reader's row")
    figure = '#manifest > li[data-key="{}"] .holds .figure'
    expect(
        page.locator(figure.format("uncounted")), "what was written wasn't said as uncounted"
    ).to_have_text("14.0")
    expect(
        page.locator(figure.format("own")), "what was written was booked to the filesystem"
    ).to_have_text("51.3")
    expect(page.locator("#sum"), "the sum said something had gone").not_to_contain_text("gone")


def test_what_is_cleared_by_day_is_said_as_gone_since_the_count_with_the_cargo_under_the_water(
    disk_opened: Opened, accounting_daemon: StandIn, day: Record
) -> None:
    page = disk_opened.page
    the_page_says(page, SAID, "the page missaid the day's disk")
    # A hundred GiB cleared since the count: the disk reads emptier, the classes as counted.
    accounting_daemon.tell("disk-account", changed=[since(day, -100 * GIB)])
    the_page_says(page, "58.7% full, four over.", "the disk's new use wasn't heard")
    expect(page.locator("#sum"), "the sum didn't say what has gone").to_contain_text(
        "559.4 GiB in the hold and 393.5 GiB open make the disk's 952.9 GiB. The classes were "
        "counted"
    )
    expect(page.locator("#sum"), "the sum didn't say how much has gone").to_contain_text(
        "and 100.0 GiB has gone since: the rows above still hold it, until the next count."
    )
    expect(page.locator("#hull"), "the hold didn't say what has gone").to_contain_text(
        "100.0 GiB gone since the count"
    )
    level, top, crates = page.evaluate(WATER_AND_CRATES)
    assert crates == CRATES, f"the hold stowed {crates} crates"
    assert top >= level - 0.05, f"a crate stands at {top}, over the water at {level}"
    assert top <= level + 1.5, f"the cargo stops at {top}, short of the water at {level}"


def test_the_moments_are_said_again_as_the_clock_moves_with_nothing_told_and_nothing_shifting(
    browser: Browser, disk_served: Served, accounting_daemon: StandIn, day: Record
) -> None:
    # The afternoon of the day, on this machine's clock, which is the browser's too.
    now = datetime(2026, 12, 10, 14, 5).astimezone()
    read, counted = now.replace(minute=4), now.replace(hour=6, minute=32)
    times = {"read_at": int(read.timestamp()), "counted_at": int(counted.timestamp())}
    accounting_daemon.tell("disk-account", changed=[{"key": day["key"], **times}])
    root, _ = disk_served
    for size in SIZES:
        opened = Opened(
            browser, f"{root}disk/", size, "dark", lambda page: page.clock.install(time=now)
        )
        try:
            opened.first(drawn)
            page = opened.page
            stamps, lede = page.locator("#stamps"), page.locator("#lede")
            expect(stamps, "the stamps missaid the day").to_have_text(
                "Disk read at 14:04 · classes counted at 06:32"
            )
            expect(lede, "the lede missaid the day").to_contain_text("One folder is past its own")
            page.evaluate(SHIFT_WATCHED)
            # Past midnight, with the daemon telling nothing: only the clock moved.
            page.clock.fast_forward("10:00:00")
            expect(stamps, "a reading from before midnight still read as today's").to_have_text(
                "Disk read yesterday at 14:04 · classes counted yesterday at 06:32"
            )
            # Past the next, when the count has missed a night.
            page.clock.fast_forward("24:00:00")
            expect(stamps, "a count never turned old without a new record").to_have_text(
                "Disk read on 10 Dec at 14:04 · classes counted on 10 Dec at 06:32, two nights ago"
            )
            expect(lede, "the lede never said the count is old").to_contain_text(
                "The count is two nights old."
            )
            the_page_says(page, SAID, "the clock's move changed the disk's sentence")
            shifted = page.evaluate(SHIFTED)
            assert shifted == [], f"saying the moments again at {size} shifted the page {shifted}"
        finally:
            opened.close()


def test_a_class_counted_anew_changes_its_own_row_which_keeps_its_fold_and_the_keys(
    disk_opened: Opened, accounting_daemon: StandIn, day: Record
) -> None:
    page = disk_opened.page
    the_page_says(page, SAID, "the page missaid the day's disk")
    other = page.locator('#manifest > li[data-key="class:Nix store"]')
    other.evaluate("row => { row.dataset.seen = 'before'; }")
    # The reader opens the row the count is about to move, and stays on it.
    caches = page.locator('#manifest > li[data-key="class:caches"]')
    caches.locator("summary").click()
    expect(caches.locator("details"), "the row didn't open").to_have_attribute("open", "")
    caches.evaluate("row => { row.dataset.seen = 'before'; }")
    accounting_daemon.tell(
        "disk-account",
        changed=[
            {
                "key": day["key"],
                "classes": with_class(day, "caches", {"own_bytes": 25 * GIB}),
                "budgets": with_budget(day, "caches", {"bytes": 25 * GIB, "over_bytes": 5 * GIB}),
            }
        ],
    )
    the_page_says(page, "69.2% full, five over.", "the count's change wasn't heard")
    expect(caches.locator(".says"), "the row didn't say it's over").to_have_text("over by 5.0")
    expect(caches, "the row wasn't marked as over").to_have_attribute("data-standing", "over")
    expect(other, "a row the count didn't move was drawn afresh").to_have_attribute(
        "data-seen", "before"
    )
    # The row is another element now, so its fold and the keys were the page's to keep.
    expect(
        caches, "the row the count moved wasn't drawn afresh, so nothing was kept"
    ).not_to_have_attribute("data-seen", "before")
    expect(
        caches.locator("details"), "a reading that drew the row afresh shut it"
    ).to_have_attribute("open", "")
    the_keys_are_on(page, "class:caches", "a reading that drew the row afresh took the keys off it")


def test_a_window_narrowed_draws_the_hold_again_for_the_room_it_has(
    browser: Browser, disk_served: Served
) -> None:
    root, _ = disk_served
    wide, narrow = SIZES[1], SIZES[0]
    opened = Opened(browser, f"{root}disk/", wide, "light")
    try:
        opened.first(drawn)
        page = opened.page
        # The hold is drawn for the width it has. A window made narrow, as a tiled one is,
        # must have it drawn again for the room left, and the page no wider than the window.
        page.set_viewport_size({"width": narrow[0], "height": narrow[1]})
        fits = "() => document.documentElement.scrollWidth <= document.documentElement.clientWidth"
        page.wait_for_function(fits, timeout=PACE_MS)
        held = "() => document.querySelector('#hull svg').getBoundingClientRect().width"
        assert page.evaluate(held) <= narrow[0], "the hold stayed as wide as the window was"
        the_page_says(page, SAID, "the narrowed page lost its disk")
    finally:
        opened.close()


def test_a_daemon_that_stops_is_said_broken_with_the_account_kept_then_live(
    disk_opened: Opened, accounting_daemon: StandIn, day: Record
) -> None:
    page = disk_opened.page
    the_page_stands(page, "live")
    accounting_daemon.leave()
    the_page_stands(page, "broken")
    # The page writes how it stands and what it draws in the one task, so both are read now.
    the_page_says(page, SAID, "the broken page lost its disk")
    expect(page.locator("#manifest > li"), "the broken page lost its rows").to_have_count(ROWS)
    accounting_daemon.start()
    the_page_stands(page, "live", BACK_MS)
    the_page_says(page, SAID, "the page back live lost its disk")
    expect(page.locator("#manifest > li"), "the page back live lost its rows").to_have_count(ROWS)
    # A reading after it's back shows the watch delivers again, not just the old page.
    change = {
        "key": day["key"],
        "used_bytes": bytes_of(day, "used_bytes") - 20 * GIB,
        "free_bytes": bytes_of(day, "free_bytes") + 20 * GIB,
    }
    accounting_daemon.tell("disk-account", changed=[change])
    the_page_says(page, "67.1% full, four over.", "the page back live missed a reading")


def test_a_server_that_goes_is_said_stale_with_the_account_kept(
    disk_opened: Opened, disk_served: Served
) -> None:
    page = disk_opened.page
    the_page_stands(page, "live")
    _, server = disk_served
    disk_opened.loses(server)
    the_page_stands(page, "stale")
    the_page_says(page, SAID, "the stale page lost its disk")
    # Nothing more is told a stale page, so what follows is its own next try at the
    # server, which the browser logs as it fails: the account must outlast that too.
    with page.expect_console_message(
        lambda line: "WebSocket connection to" in line.text, timeout=BACK_MS
    ):
        pass
    the_page_says(page, SAID, "the stale page lost its disk as it tried again")
    expect(page.locator("#manifest > li"), "the stale page lost its rows").to_have_count(ROWS)


@pytest.mark.parametrize("size", SIZES)
def test_a_server_back_while_the_daemon_is_away_says_why_over_the_account_without_a_path(
    browser: Browser,
    disk_served: Served,
    accounting_daemon: StandIn,
    tmp_path: Path,
    size: tuple[int, int],
) -> None:
    root, server = disk_served
    opened = Opened(browser, f"{root}disk/", size, "dark")
    try:
        opened.first(drawn)
        page = opened.page
        under = level_with_its_words(page)
        # The sites' server restarts while the daemon is gone, as a switch may leave them:
        # the page keeps its account, and the server, never having reached the daemon,
        # says why with the socket's whole path first.
        opened.loses(server)
        the_page_stands(page, "stale")
        # The stale sentence is the longest the kit says and takes lines the live one
        # doesn't at a phone's width. The head keeps their room, so nothing under moves:
        # held by where things stand, which no timing decides, where the probe below
        # counts moves a second apart and passed or failed by how the frames fell. Were
        # the kit's sentence cut to fit one line at a phone's width, this would hold
        # nothing of the phone's rule and pass with it gone: a failure of its own.
        stale = page.evaluate(UNDER_THE_STANDING)
        if size == SIZES[0]:
            fits = f"the stale sentence, {stale['said']!r}, took {stale['lines']} lines at"
            held = f"{fits} {size[0]} px, which no rule keeps: this held nothing of the phone's"
            assert stale["lines"] > A_DESK_KEEPS, held
        moved = f"what lies under the standing line stood at {under} live and stands at"
        assert stale["stands"] == under, f"going stale moved it: {moved} {stale['stands']}"
        accounting_daemon.leave()
        with serving_again(tmp_path, root):
            the_page_stands(page, "broken", BACK_MS)
            broken = page.evaluate(UNDER_THE_STANDING)["stands"]
            assert broken == under, f"coming back broken moved it: {moved} {broken}"
            the_page_says(page, SAID, "the page lost its disk as the server came back")
            expect(page.locator("#manifest > li"), "the page lost its rows").to_have_count(ROWS)
            expect(
                page.locator("#standing"), "the standing line said more than since when and why"
            ).to_have_text(
                re.compile(
                    r"^Not live since \d\d:\d\d: No such file or directory \(os error 2\)\. "
                    r"This is how it stood then\.$"
                )
            )
            opened.holds_every_pixel()
            opened.passes_the_skills_checks()
    finally:
        opened.close()


@pytest.mark.parametrize("size", NARROWEST)
def test_the_narrowest_phones_keep_the_stale_sentences_three_lines(
    browser: Browser, disk_served: Served, size: tuple[int, int]
) -> None:
    root, server = disk_served
    # Narrower than the suite's phone, where the kit's stale sentence takes three lines
    # beside the glyph and the sheet's narrowest rule keeps them. Only where things stand
    # is read: the skill's probes are set for the suite's two sizes.
    opened = Opened(browser, f"{root}disk/", size, "dark")
    try:
        opened.first(drawn)
        page = opened.page
        under = level_with_its_words(page)
        opened.loses(server)
        the_page_stands(page, "stale")
        stale = page.evaluate(UNDER_THE_STANDING)
        # The sentence carries the time it went stale, so its width is the clock's. Were it
        # to fit the two lines the phone's rule keeps, this case would hold nothing of the
        # narrowest rule and pass with it gone, so that is a failure of its own.
        fits = f"the stale sentence, {stale['said']!r}, took {stale['lines']} lines at"
        kept = "which the wider rule keeps: this held nothing of the narrowest"
        held = f"{fits} {size[0]} px, {kept}"
        assert stale["lines"] > A_PHONE_KEEPS, held
        moved = f"what lies under the standing line stood at {under} live and stands at"
        stands = stale["stands"]
        assert stands == under, f"going stale moved it at {size[0]} px: {moved} {stands}"
    finally:
        opened.close()


def level_with_its_words(page: Page) -> list[float]:
    """Read where what lies under the standing line stands, its glyph level with its words."""
    read = page.evaluate(UNDER_THE_STANDING)
    stands: list[float] = read["stands"]
    off, tall = stands[2], read["tall"]
    middles = f"the glyph's middle stands {off} px from the middle of its words' first line,"
    assert abs(off) < tall * LEVEL_WITHIN, f"{middles} which is {tall} px tall"
    return stands


def never_reached(page: Page) -> None:
    """Read the page broken with nothing heard, as a daemon never reached leaves it."""
    the_page_stands(page, "broken")
    the_page_says(page, "Not hearing the disk's account.", "a daemon never reached wasn't said")


@contextmanager
def unheard_at(
    browser: Browser, folder: Path, asked: Path, size: tuple[int, int]
) -> Iterator[tuple[Opened, Served]]:
    """Open the page at `size` on a feed asking at `asked`, where no daemon answers.

    Given with the server it is served by, once the page stands broken with nothing
    heard, and closed after.
    """
    feed = {"socket": str(asked), "kinds": json.loads(os.environ["DISK_KINDS"])}
    with serving(folder, {"disk": os.environ["DISK_SITE"]}, {"disk": feed}) as served:
        root, _ = served
        opened = Opened(browser, f"{root}disk/", size, "light")
        try:
            opened.first(never_reached)
            page = opened.page
            expect(page.locator("#parts"), "a disk was drawn that no daemon told").to_be_hidden()
            expect(page.locator("#hull .crest"), "the crest didn't stand in").to_be_visible()
            yield opened, served
        finally:
            opened.close()


def as_it_opens(page: Page, why: str) -> None:
    """Read the page as it opens: its sentence, its stamps and what its middle says will come."""
    the_page_says(page, "Sounding the hold.", why)
    expect(page.locator("#lede"), f"{why}: the lede said more").to_have_text("Sounding the hold.")
    expect(page.locator("#stamps"), f"{why}: the stamps weren't as they open").to_have_text(
        "Disk not yet read · classes not yet counted"
    )
    expect(page.locator("#waiting"), f"{why}: no account was said to be coming").to_have_text(
        ONE_WILL
    )


def heard_once_told(page: Page, asked: Path, day: Record) -> None:
    """Start a daemon at `asked`, where none answered, and read the page live with its account.

    The server asks there again every two seconds, so the page is live inside BACK_MS.
    The daemon answers first with no disk to tell, as one that has read none yet: the page
    is live and as it opens, with nothing left of what it said while none answered. Then
    the day's disk is told and drawn, and then it goes while the daemon answers on, and
    the page is as it opens again.
    """
    stand_in = StandIn(asked, "disk-account", {"disk-account": []}).start()
    try:
        the_page_stands(page, "live", BACK_MS)
        as_it_opens(page, "a daemon that answers with no disk yet was still said unheard")
        expect(
            page.locator("#standing"), "the standing line kept words of a daemon unheard"
        ).to_have_text(re.compile(r"^Live since \d\d:\d\d\.$"))
        stand_in.tell("disk-account", changed=[day])
        drawn(page)
        expect(
            page.locator("#standing"), "the standing line kept words of a daemon unheard"
        ).to_have_text(re.compile(r"^Live since \d\d:\d\d\.$"))
        expect(page.locator("#lede"), "the lede wasn't the account's").to_contain_text(
            "The disk holds 659.4 GiB, 7.6 under your 70% line."
        )
        expect(page.locator("#waiting"), "the page still waited for an account").to_be_hidden()
        stand_in.tell("disk-account", gone=[str(day["key"])])
        as_it_opens(page, "the page whose disk went wasn't as it opens")
    finally:
        stand_in.leave()


def none_here(page: Page, stands: str) -> None:
    """Read the page as a machine that runs no daemon leaves it, its standing line `stands`."""
    expect(page.locator("#lede"), "the page didn't say no daemon runs here").to_have_text(NONE_RUNS)
    expect(page.locator("#standing"), "the standing line said more or other").to_have_text(stands)
    # No reading and no count will come on this machine, so nothing says "not yet".
    expect(
        page.locator("#stamps"), "the stamps promised a reading no daemon here will make"
    ).to_have_text("")
    expect(
        page.locator("#waiting"), "the page promised an account no daemon here will tell"
    ).to_have_text(NONE_HERE)


@pytest.mark.parametrize("size", SIZES)
def test_a_daemon_never_reached_is_said_unheard_and_nothing_is_drawn_as_its_disk(
    browser: Browser, tmp_path: Path, size: tuple[int, int], day: Record
) -> None:
    # No socket is where the daemon's would be, as on a machine that imports the sites
    # without the daemon's module: the page says that in its own words, from the server's
    # reason.
    absent = tmp_path / "absent.sock"
    with unheard_at(browser, tmp_path, absent, size) as (opened, _):
        page = opened.page
        none_here(page, "No daemon to reach here.")
        # A machine with no daemon opens the page so, at any width, where the server's
        # reason on the standing line would be longer than the head's other lines.
        opened.holds_every_pixel()
        opened.passes_the_skills_checks(fed=False)
        heard_once_told(page, absent, day)


@pytest.mark.parametrize("size", SIZES)
def test_a_page_that_never_heard_keeps_what_it_said_while_the_sites_server_is_away(
    browser: Browser, tmp_path: Path, size: tuple[int, int]
) -> None:
    # The sites' server restarts under a page open on a machine with no daemon, as a
    # switch does. Nothing stood to say "how it stood then" of, and what the page said of
    # its daemon is as true with the server away.
    with unheard_at(browser, tmp_path, tmp_path / "absent.sock", size) as (opened, served):
        page = opened.page
        none_here(page, "No daemon to reach here.")
        root, server = served
        opened.loses(server)
        the_page_stands(page, "stale")
        none_here(page, "Not reaching the sites' server. Trying again.")
        # The skill's checks ask the server for the page's files, so it serves again
        # first: the page comes back through reaching its daemon to what it said before,
        # and the probe counts every shift of the whole way there and back.
        with serving_again(tmp_path, root):
            the_page_stands(page, "broken", BACK_MS)
            none_here(page, "No daemon to reach here.")
            opened.holds_every_pixel()
            opened.passes_the_skills_checks(fed=False)


@pytest.mark.parametrize("size", SIZES)
def test_a_daemon_whose_socket_refuses_is_said_as_not_answering_and_why_without_its_path(
    browser: Browser, tmp_path: Path, size: tuple[int, int], day: Record
) -> None:
    # A socket bound and never listened on, left where it was made: there, and refusing
    # every ask, as a workstation's is while its daemon won't start.
    refusing = tmp_path / "refusing.sock"
    bound = socket.socket(socket.AF_UNIX)
    bound.bind(str(refusing))
    bound.close()
    unanswering = "Not hearing the disk's account. Its daemon isn't answering on this machine."
    refused = "Not reaching its daemon: Connection refused (os error 111)."
    with unheard_at(browser, tmp_path, refusing, size) as (opened, served):
        page = opened.page
        expect(
            page.locator("#lede"), "the page didn't say its daemon isn't answering"
        ).to_have_text(unanswering)
        # Why, as the server said it less its socket's path, and not that anything stood.
        expect(
            page.locator("#standing"), "the standing line didn't say why in the page's words"
        ).to_have_text(refused)
        # Its daemon may yet start, so the page goes on saying what will come.
        expect(
            page.locator("#stamps"), "the stamps stopped saying a reading may come"
        ).to_have_text("Disk not yet read · classes not yet counted")
        expect(
            page.locator("#waiting"), "the page stopped promising the account a daemon here tells"
        ).to_have_text(ONE_WILL)
        opened.holds_every_pixel()
        opened.passes_the_skills_checks(fed=False)
        # The sites' server goes: the standing line now says that and no longer why the
        # daemon isn't answering, so the words under the title point at no line.
        root, server = served
        opened.loses(server)
        the_page_stands(page, "stale")
        expect(
            page.locator("#lede"), "the words under the title changed as the server went"
        ).to_have_text(unanswering)
        expect(
            page.locator("#standing"), "the standing line didn't say the server is away"
        ).to_have_text("Not reaching the sites' server. Trying again.")
        with serving_again(tmp_path, root):
            the_page_stands(page, "broken", BACK_MS)
            expect(
                page.locator("#standing"), "the standing line didn't say why again"
            ).to_have_text(refused)
            heard_once_told(page, refusing, day)


def test_a_disk_that_goes_leaves_none_drawn_as_if_it_stood(
    disk_opened: Opened, accounting_daemon: StandIn, day: Record
) -> None:
    page = disk_opened.page
    the_page_says(page, SAID, "the page missaid the day's disk")
    accounting_daemon.tell("disk-account", gone=[str(day["key"])])
    the_page_says(page, "Sounding the hold.", "the gone disk's sentence stayed")
    expect(page.locator("#parts"), "the gone disk's manifest stayed").to_be_hidden()
    expect(page.locator("#waiting"), "the page didn't say what will fill it").to_be_visible()
    expect(page.locator("#hull .crest"), "the crest didn't stand in again").to_be_visible()
    expect(page.locator("#stamps"), "the gone disk's stamps stayed").to_have_text(
        "Disk not yet read · classes not yet counted"
    )
    accounting_daemon.tell("disk-account", changed=[day])
    the_page_says(page, SAID, "the disk told again wasn't drawn")
    expect(page.locator("#manifest > li"), "the disk told again lost rows").to_have_count(ROWS)


def stray(day: Record) -> Record:
    """Give what an older daemon told of places, where the daemon's record now has none."""
    classes = with_class(day, "caches", {"roots": [NESTED]})
    for each in classes:
        items = each["items"]
        assert isinstance(items, list), "a class's folders are a list"
        each["items"] = [{**item, "name": NESTED} for item in items]
    store = copy.deepcopy(day["store"])
    assert isinstance(store, dict), "the day's store is an object"
    store["store"] = NESTED
    store["other_roots"] = [{**root, "name": NESTED} for root in store["other_roots"]]
    return {
        "key": day["key"],
        "path": UNDECLARED,
        "swap_files": [{"path": HELD_BACK, "bytes": GIB, "used_bytes": GIB}],
        "classes": classes,
        "count_notes": [f"{NESTED} is reached through a link, so nothing is counted as it"],
        "budgets": [{**held, "item": NESTED} for held in listed(day, "budgets")],
        "budgets_unread": f"{NESTED}: expected a size at line 3",
        "store": store,
    }


def fields_heard(lines: list[str]) -> set[str]:
    """Give each field any record on the feed's `lines` was told with, at its top."""
    heard: set[str] = set()
    for line in lines:
        said = json.loads(line)
        for record in [*said.get("records", []), *said.get("changed", [])]:
            heard.update(record)
    return heard


def test_a_path_or_a_folders_name_an_older_daemon_tells_is_drawn_nowhere(
    browser: Browser, disk_served: Served, accounting_daemon: StandIn, day: Record
) -> None:
    # Every line the feed sends the page, to see what the declaration itself keeps back.
    heard: list[str] = []

    def listening(page: Page) -> None:
        def opened(socket: WebSocket) -> None:
            socket.on("framereceived", lambda line: heard.append(str(line)))

        page.on("websocket", opened)

    declared = set(json.loads(os.environ["DISK_KINDS"])["disk-account"]["fields"])
    held_back = set(json.loads(os.environ["DISK_HELD_BACK"]))
    assert held_back <= set(day), (
        f"the day doesn't tell {sorted(held_back - set(day))}, which the feed holds back, so "
        "nothing here would show the server passing it"
    )
    root, _ = disk_served
    opened = Opened(browser, f"{root}disk/", SIZES[-1], "dark", listening)
    try:
        opened.first(drawn)
        page = opened.page
        # The day tells every field a record has, and the server under test passes the
        # page those disk.nix declares, with the key, and none of the rest.
        passed = fields_heard(heard)
        assert passed == declared | {"key"}, (
            f"of the day's fields the feed passed {sorted(passed)}, which isn't each field "
            f"disk.nix declares and the key: {sorted(passed ^ (declared | {'key'}))} differ"
        )
        accounting_daemon.tell("disk-account", changed=[stray(day)])
        expect(page.locator("#notes"), "the count's notes weren't said as how many").to_have_text(
            "The count had one note on what this machine declares. "
            "disk-guard account in a terminal says it."
        )
        # Then the budgets gone, as where the config wouldn't read, which is when why is told.
        accounting_daemon.tell("disk-account", changed=[{"key": day["key"], "budgets": None}])
        the_page_says(page, "69.2% full, held to no line.", "unread budgets weren't heard")
        expect(page.locator("#caveat"), "unread budgets weren't said over the rows").to_have_text(
            "What this machine holds the disk to couldn't be read, so nothing here is judged "
            "against it. disk-guard account in a terminal says why."
        )
        # Both changes are drawn, each by what it says in words, so every fold now holds
        # whatever the page made of them.
        for row in page.locator("#manifest summary").all():
            row.click()
        drawn_now = page.content()
        for place in (NESTED, UNDECLARED):
            assert place not in drawn_now, f"{place}, which an older daemon told, was drawn"
        # The feed passes a declared field whole, so the page is what draws no name out of
        # one, and the daemon is what tells none. Were this to fail, the feed has begun to
        # trim inside a field, and disk.nix's note on it wants saying so.
        assert any(NESTED in line for line in heard), (
            "the feed's lines weren't heard, or it no longer passes a declared field whole"
        )
        assert not any(UNDECLARED in line for line in heard), (
            "the feed passed a field disk.nix doesn't declare: the path asked of"
        )
        assert not any(HELD_BACK in line for line in heard), (
            "the feed passed a field disk.nix holds back: the swap files"
        )
    finally:
        opened.close()


def test_a_record_the_page_cant_read_is_said_so_while_the_rest_stays_drawn(
    disk_opened: Opened, accounting_daemon: StandIn, day: Record
) -> None:
    page = disk_opened.page
    the_page_says(page, SAID, "the page missaid the day's disk")
    standing = page.locator("#standing")
    expect(standing, "a whole answer was said as unread").not_to_contain_text("Couldn't read")
    # A second disk told with no size, as a daemon half started tells one.
    half: Record = {"key": "disk-account:/home", "read_at": day["read_at"]}
    accounting_daemon.tell("disk-account", changed=[half])
    expect(standing, "a record with no size wasn't said as unread").to_contain_text(
        "Couldn't read: disk-account:/home, which names no disk or says no size and room.",
        timeout=PACE_MS,
    )
    the_page_stands(page, "live")
    the_page_says(page, SAID, "a record the page couldn't read took the disk's place")
    expect(page.locator("#manifest > li"), "the disk it could read lost rows").to_have_count(ROWS)
    # With a record unread, the page names the disk its figures are of, and no other.
    expect(
        page.locator("#disks"), "the disk shown beside an unread record went unnamed"
    ).to_be_visible()
    expect(page.locator("#disks a"), "a disk it couldn't read was a place to go").to_have_text(
        ["1 / 69.2%"]
    )
    # Told whole, it is read, and nothing is left said of it.
    accounting_daemon.tell("disk-account", changed=[{**day, "key": "disk-account:/home"}])
    expect(page.locator("#disks a"), "the disk told whole wasn't a place").to_have_count(2)
    expect(standing, "a record told whole was still said as unread").not_to_contain_text(
        "Couldn't read"
    )


def test_a_disk_standing_where_the_roots_would_is_named(
    disk_opened: Opened, accounting_daemon: StandIn, day: Record
) -> None:
    page = disk_opened.page
    the_page_says(page, SAID, "the page missaid the day's disk")
    disks, places = page.locator("#disks"), page.locator("#disks a")
    expect(disks, "the root's disk, alone and read whole, was named").to_be_hidden()
    home = copy.deepcopy(day)
    home["key"] = "disk-account:/home"
    home["used_bytes"] = bytes_of(day, "used_bytes") - 200 * GIB
    home["free_bytes"] = bytes_of(day, "free_bytes") + 200 * GIB
    accounting_daemon.tell("disk-account", changed=[home])
    expect(places, "the second disk wasn't shown as a place").to_have_count(2, timeout=PACE_MS)
    # The root's disk told with no size, as a daemon half started tells one: the page has
    # only /home to show, with no disk asked for.
    accounting_daemon.tell("disk-account", changed=[{"key": day["key"], "size_bytes": None}])
    the_page_says(page, "48.2% full, four over.", "the disk that still reads wasn't shown")
    expect(disks, "another disk stood where the root's would, unnamed").to_be_visible()
    expect(places, "the disk shown wasn't named as /home, alone").to_have_text(["1 /home 48.2%"])
    expect(places.first, "the disk named wasn't marked as the one shown").to_have_attribute(
        "aria-current", "page"
    )
    expect(page.locator("#standing"), "the root's record wasn't said as unread").to_contain_text(
        "Couldn't read: disk-account:/, which names no disk or says no size and room."
    )
    # The root's record gone, nothing is unread, and the disk shown is still not the root's.
    accounting_daemon.tell("disk-account", gone=[str(day["key"])])
    expect(
        page.locator("#standing"), "a record that went was still said as unread"
    ).not_to_contain_text("Couldn't read", timeout=PACE_MS)
    expect(disks, "a disk other than the root's, alone, went unnamed").to_be_visible()
    expect(places, "the one disk told wasn't named as /home").to_have_text(["1 /home 48.2%"])
    # Its key shows it, as the row says, and what the address then names is still told.
    page.keyboard.press("1")
    expect(page, "1 didn't name the disk shown in the address").to_have_url(
        re.compile(r"#disk=%2Fhome$")
    )
    the_page_says(page, "48.2% full, four over.", "the disk named by its key wasn't shown")


def test_a_line_the_page_couldnt_take_is_said_until_the_records_come_whole(
    browser: Browser, disk_served: Served, accounting_daemon: StandIn, day: Record
) -> None:
    # The sites' server passes the page no line it can't read, so the test stands between
    # them, handing on what each says, to send the page one line of its own.
    between: list[WebSocketRoute] = []

    def joined(route: WebSocketRoute) -> None:
        route.connect_to_server()
        between.append(route)

    def standing_between(page: Page) -> None:
        page.route_web_socket(re.compile(r"/feed/disk$"), joined)

    root, _ = disk_served
    opened = Opened(browser, f"{root}disk/", SIZES[-1], "dark", standing_between)
    try:
        opened.first(drawn)
        page = opened.page
        standing = page.locator("#standing")
        unread = "Couldn't read: the feed sent a line that isn't JSON"
        expect(standing, "a whole answer was said as unread").not_to_contain_text("Couldn't read")
        between[-1].send("{ a line that is no JSON")
        expect(standing, "a line the page couldn't take wasn't said").to_contain_text(
            unread, timeout=PACE_MS
        )
        the_page_stands(page, "live")
        the_page_says(page, SAID, "a line the page couldn't take cost it its disk")
        # A reading after it tells only what moved, and the lost line may have been a
        # change nothing tells again, so what was drawn may still be short of it.
        change = {
            "key": day["key"],
            "used_bytes": bytes_of(day, "used_bytes") - 20 * GIB,
            "free_bytes": bytes_of(day, "free_bytes") + 20 * GIB,
        }
        accounting_daemon.tell("disk-account", changed=[change])
        the_page_says(page, "67.1% full, four over.", "the reading after it wasn't heard")
        expect(standing, "a reading of what moved cleared the lost line").to_contain_text(unread)
        # The daemon gone and back, the server tells every record whole again.
        accounting_daemon.leave()
        the_page_stands(page, "broken")
        expect(standing, "the daemon's going cleared the lost line").to_contain_text(unread)
        accounting_daemon.start()
        the_page_stands(page, "live", BACK_MS)
        expect(standing, "the records told whole left the lost line said").not_to_contain_text(
            "Couldn't read", timeout=BACK_MS
        )
        the_page_says(page, "67.1% full, four over.", "the page back live lost its disk")
    finally:
        opened.close()


def test_a_records_words_are_drawn_as_words_wherever_the_page_writes_them(
    disk_opened: Opened, accounting_daemon: StandIn, day: Record
) -> None:
    page = disk_opened.page
    the_page_says(page, SAID, "the page missaid the day's disk")
    # The class furthest past its line, which the lede names, under hostile words.
    classes = with_class(day, "rest of home", {"name": HOSTILE, "made_by": HOSTILE, "for": HOSTILE})
    store = copy.deepcopy(day["store"])
    assert isinstance(store, dict), "the day's store is an object"
    store["kinds"] = [{"name": HOSTILE, "roots": 1, "alone_bytes": GIB, "shared_bytes": GIB}]
    # A second drive, so each is said by its name, and a day that is no date.
    written = listed(day, "written")
    for each in written:
        disks = each["disks"]
        assert isinstance(disks, list), "a day's drives are a list"
        disks.append({"name": HOSTILE, "written_bytes": GIB})
    written.append({"day": HOSTILE, "swapped_out_bytes": GIB, "disks": []})
    change = {
        "key": day["key"],
        "classes": classes,
        "budgets": with_budget(day, "rest of home", {"class": HOSTILE}),
        "lines": [{"name": HOSTILE, "bytes": GIB}],
        "store": store,
        "written": written,
    }
    accounting_daemon.tell("disk-account", changed=[change])
    # A second disk whose mount is hostile, which the disks' row draws from its key.
    other = {**day, "key": f"disk-account:/{HOSTILE}"}
    accounting_daemon.tell("disk-account", changed=[other])
    row = page.locator("#manifest > li").nth(2)
    expect(row.locator(".nm"), "the class's name never reached its row").to_have_text(
        HOSTILE, timeout=PACE_MS
    )
    row.locator("summary").click()
    for where, part in {
        "the lede, which names the class furthest past its line": page.locator("#lede"),
        "the class's fold": row.locator(".facts dd").first,
        "the disk's own lines": page.locator("#lines"),
        "the log, which says a drive by its name": page.locator("#log"),
        "the log's chart, which says its last day": page.locator("#log svg.days").first,
        "the stores, which say a kind by its name": page.locator("#stores"),
        "the disks, which say a mount": page.locator("#disks"),
    }.items():
        expect(part, f"the hostile words never reached {where}").to_contain_text(
            HOSTILE, timeout=PACE_MS
        )
    # The disk asked for by a hostile address and not told, which the sentence names.
    page.evaluate(NAMED_IN_THE_ADDRESS, "/<b>Hull")
    the_page_says(page, "No account of /<b>Hull.", "a disk not told wasn't said by its mount")
    expect(page.locator("#lede"), "the disks told weren't offered").to_contain_text(HOSTILE)
    # And the hostile disk itself, drawn whole.
    page.locator("#disks a").nth(1).click()
    the_page_says(page, SAID, "the hostile disk wasn't shown")
    # The same words keyed on no slash, and a key with no mount at all. This case once
    # pressed the place of such a record, which showed it. An address names a disk only
    # by a mount from the root, so that place would now take a press and answer nothing:
    # the page reads each into no account instead, says it unread as it says any other,
    # in words, and offers it as no place.
    for key in (f"disk-account:{HOSTILE}", "disk-account:"):
        accounting_daemon.tell("disk-account", changed=[{**day, "key": key}])
        expect(
            page.locator("#standing"), "a record whose mount opens on no slash wasn't said unread"
        ).to_contain_text(f"{key}, which names no disk or says no size and room", timeout=PACE_MS)
    expect(page.locator("#standing"), "the two weren't said as what couldn't be read").to_have_text(
        re.compile(r"^Live since \d\d:\d\d\. Couldn't read: disk-account:.+; disk-account:.+\.$")
    )
    expect(page.locator("#disks a"), "a mount on no slash was offered as a place").to_have_count(2)
    the_page_says(page, SAID, "a record read into no account took the disk shown away")
    markup = page.locator('b:has-text("Hull"), img[src="x"], [onmouseover]')
    expect(markup, "a record's words were drawn as markup somewhere").to_have_count(0)


def test_the_keys_step_the_rows_go_to_what_is_over_and_open_one(disk_opened: Opened) -> None:
    page = disk_opened.page
    the_page_says(page, SAID, "the page missaid the day's disk")
    page.keyboard.press("j")
    the_keys_are_on(page, "class:the yard's git store", "j didn't start on the first row")
    page.keyboard.press("j")
    the_keys_are_on(page, "class:swap files", "j didn't step to the next row")
    # Tab reaches the manifest once, at the row the keys are on, and j and k move in it.
    reached = page.locator('#manifest summary:not([tabindex="-1"])')
    expect(reached, "Tab would stop at more rows than the cursor's").to_have_count(1)
    expect(
        page.locator("#manifest > li:has(summary[tabindex='0'])"), "Tab's row isn't the cursor's"
    ).to_have_attribute("data-key", "class:swap files")
    marked = page.locator("#hull .crate.on")
    expect(marked, "the row's crate wasn't marked in the hold").to_have_attribute(
        "data-key", "class:swap files"
    )
    page.keyboard.press("a")
    the_keys_are_on(page, "class:rest of home", "a didn't go to the next row past its line")
    page.keyboard.press("a")
    the_keys_are_on(page, "class:cargo's builds", "a didn't go on to the next row over")
    page.keyboard.press("Enter")
    opened = page.locator('#manifest > li[data-key="class:cargo\'s builds"] details')
    expect(opened, "Return didn't open the row").to_have_attribute("open", "")
    page.keyboard.press("G")
    the_keys_are_on(page, "uncounted", "G didn't go to the last row")
    page.keyboard.press("j")
    the_keys_are_on(page, "uncounted", "j stepped past the last row")
    page.keyboard.press("k")
    the_keys_are_on(page, "class:in no class", "k didn't step back")
    page.keyboard.press("g")
    the_keys_are_on(page, "class:the yard's git store", "g didn't go to the first row")
    page.keyboard.press("?")
    expect(page.locator("#keys"), "? didn't show the keys").to_be_visible()
    page.keyboard.press("Escape")
    expect(page.locator("#keys"), "Escape didn't hide the keys").to_be_hidden()


def test_with_no_row_stepped_to_each_key_starts_from_its_own_end(
    browser: Browser, disk_served: Served
) -> None:
    first, last = "class:the yard's git store", "uncounted"
    root, _ = disk_served
    # Each on a page opened afresh, where the keys are on no row yet.
    for presses in (
        [("G", last, "G went to the first row"), ("g", first, "g went to the last row")],
        [("End", last, "End went to the first row"), ("Home", first, "Home went to the last")],
        [("g", first, "g went to the last row")],
        [("k", last, "k didn't start at the last row")],
    ):
        opened = Opened(browser, f"{root}disk/", SIZES[-1], "dark")
        try:
            opened.first(drawn)
            for key, row, why in presses:
                opened.page.keyboard.press(key)
                the_keys_are_on(opened.page, row, f"with no row stepped to, {why}")
        finally:
            opened.close()


def test_a_tap_on_j_k_a_g_or_capital_g_in_the_list_of_keys_does_what_typing_it_does(
    disk_opened: Opened,
) -> None:
    page = disk_opened.page
    the_page_says(page, SAID, "the page missaid the day's disk")
    head = page.locator(".page-head")
    shown = head.locator("kbd, .switch")
    expect(shown, "the head still shows a key or the switch").to_have_count(0)
    control, keys = head.locator("button.help"), page.locator("#keys")

    def named(key: str) -> Locator:
        """Find the one key named `key` the list of keys offers to a tap."""
        return keys.get_by_role("button", name=key, exact=True)

    control.click()
    expect(keys, "the head's \"?\" didn't show the keys").to_be_visible()
    expect(keys.locator(".switch"), "the list of keys doesn't hold the switch").to_be_visible()
    named("j").click()
    expect(keys, "a tap on j left the list of keys open over the step").to_be_hidden()
    the_keys_are_on(page, "class:the yard's git store", "a tap on j didn't step")
    control.click()
    named("a").click()
    expect(keys, "a tap on a left the list of keys open over the row").to_be_hidden()
    the_keys_are_on(page, "class:rest of home", "a tap on a didn't go to what is over")
    control.click()
    named("k").click()
    the_keys_are_on(page, "class:swap files", "a tap on k didn't step back")
    control.click()
    named("G").click()
    expect(keys, "a tap on G left the list of keys open over the row").to_be_hidden()
    the_keys_are_on(page, "uncounted", "a tap on G didn't go to the last row")
    control.click()
    # A digit answers only where the disks are places to go, so none is offered to a tap.
    expect(
        keys.get_by_role("button", name=re.compile(r"^\d$")), "a digit was offered to a tap"
    ).to_have_count(0)
    named("g").click()
    the_keys_are_on(page, "class:the yard's git store", "a tap on g didn't go to the first row")
    # What the sentence counts as over leads to the first of them, as a count leads to its rows.
    page.locator("#said a").click()
    the_keys_are_on(page, "class:rest of home", "the count of what's over didn't lead to it")


def test_a_second_disk_is_a_place_to_go(
    disk_opened: Opened, accounting_daemon: StandIn, day: Record
) -> None:
    page = disk_opened.page
    the_page_says(page, SAID, "the page missaid the day's disk")
    expect(page.locator("#disks"), "one disk was shown as a place to go").to_be_hidden()
    home = copy.deepcopy(day)
    home["key"] = "disk-account:/home"
    home["used_bytes"] = bytes_of(day, "used_bytes") - 200 * GIB
    home["free_bytes"] = bytes_of(day, "free_bytes") + 200 * GIB
    accounting_daemon.tell("disk-account", changed=[home])
    places = page.locator("#disks a")
    expect(places, "the second disk wasn't shown as a place").to_have_count(2, timeout=PACE_MS)
    the_page_says(page, SAID, "a second disk took the first's place unasked")
    page.keyboard.press("2")
    the_page_says(page, "48.2% full, four over.", "2 didn't show the second disk")
    expect(places.nth(1), "the second disk wasn't marked as the one shown").to_have_attribute(
        "aria-current", "page"
    )
    page.keyboard.press("1")
    the_page_says(page, SAID, "1 didn't show the first disk again")


def mounted(day: Record, mount: str) -> Record:
    """Give the day's disk as another, mounted at `mount` and 200 GiB emptier."""
    other = copy.deepcopy(day)
    other["key"] = f"disk-account:{mount}"
    other["used_bytes"] = bytes_of(day, "used_bytes") - 200 * GIB
    other["free_bytes"] = bytes_of(day, "free_bytes") + 200 * GIB
    return other


def the_row_lies_over_the_holds_room(stands: Stands, where: str) -> None:
    """Hold the disks' row to the room between the head's standing line and the hold's ink.

    `stands` is what STANDS answers once the row is shown. The row is laid out of the flow,
    so nothing but this keeps it off the head's words over it and the drawing under it.
    """
    _, top, _, foot = stands["row"]
    head, line = stands["head"][0], stands["head"][-1]
    assert top >= line[3], (
        f"the disks' row lies from {top} to {foot} px down the page {where}, and the head "
        f"from {head[1]} to {head[3]}, its standing line ending at {line[3]}: the row is over "
        f"{min(foot, line[3]) - max(top, head[1]):.1f} px of the head"
    )
    ink = stands["ink"]
    assert foot <= ink, (
        f"the disks' row ends {foot} px down the page {where}, {foot - ink:.1f} px over the "
        f"hold's first ink at {ink:.1f}"
    )


@pytest.mark.parametrize("window", list(itertools.product(SIZES, LOOKS)))
def test_a_second_disk_told_later_moves_nothing_and_its_row_lies_under_the_head_over_the_hold(
    browser: Browser,
    disk_served: Served,
    accounting_daemon: StandIn,
    day: Record,
    window: tuple[tuple[int, int], str],
) -> None:
    root, _ = disk_served
    size, look = window
    where = f"at {size} in the {look} look"
    opened = Opened(browser, f"{root}disk/", size, look)
    try:
        opened.first(drawn)
        page = opened.page
        alone: Stands = page.evaluate(STANDS)
        # The second disk is told once the page is drawn, as a disk mounted later is.
        page.evaluate(SHIFT_WATCHED)
        accounting_daemon.tell("disk-account", changed=[mounted(day, "/home")])
        expect(page.locator("#disks a"), "the second disk wasn't shown as a place").to_have_text(
            ["1 / 69.2%", "2 /home 48.2%"], timeout=PACE_MS
        )
        shifted = page.evaluate(SHIFTED)
        assert shifted == [], f"a second disk told later shifted the page {where}: {shifted}"
        both: Stands = page.evaluate(STANDS)
        assert (both["head"], both["hold"]) == (alone["head"], alone["hold"]), (
            f"the head and the hold stood at {alone['head']} and {alone['hold']} with one disk "
            f"and at {both['head']} and {both['hold']} with two {where}"
        )
        the_row_lies_over_the_holds_room(both, where)
        opened.holds_every_pixel()
        opened.passes_the_skills_checks()
        # A press on the head's link goes where it says: the row takes none meant for the
        # head. The sites' server under test mounts no machines' page, and says so.
        opened.expecting("the server responded with a status of 404")
        page.locator(".page-head .eyebrow a").click(timeout=PACE_MS)
        expect(page, "a press on the eyebrow's link went nowhere").to_have_url(
            re.compile(r"/system/$")
        )
    finally:
        opened.close()


# Eight more mounts, enough that the nine places outrun one line at a desk's width too.
MORE_MOUNTS = [
    "/home",
    "/mnt/music",
    "/mnt/photos",
    "/mnt/scratch",
    "/nix",
    "/run/media/someone/backups",
    "/srv/archive",
    "/var/lib/machines",
]


def the_row_shows_no_scrollbar(page: Page, where: str) -> None:
    """Hold the disks' row, its places outrunning it, to asking for no scrollbar and having none.

    The row asks in the sheet's word for it and in the one an engine without that word
    keeps, and none takes room in it: the row is laid from its foot, so a bar's height would
    lift its top into the head's standing line. This browser draws a bar that takes no room
    whatever a sheet says, so here only the asking can fail.
    """
    asked, own, bar = page.evaluate(
        """() => {
          const row = document.querySelector("#disks");
          return [
            getComputedStyle(row).scrollbarWidth,
            getComputedStyle(row, "::-webkit-scrollbar").display,
            row.offsetHeight - row.clientHeight,
          ];
        }"""
    )
    assert asked == "none", f"the disks' row asks for a scrollbar of width {asked} {where}"
    assert own == "none", f"the disks' row leaves an engine's own scrollbar as {own} {where}"
    assert bar == 0, f"a scrollbar takes {bar} px of the height of the disks' row {where}"


def cut_by_the_rows_far_edge(page: Page, nth: int, where: str) -> Locator:
    """Pan the disks' row so the place at `nth` stands half in it, and hold that it does.

    A browser brings in a place that stood wholly out of the row by itself, so a case of a
    place the row cuts sets that state and asserts it, and rests on no mount's width.
    """
    place = page.locator("#disks a").nth(nth)
    page.evaluate(HALF_IN, nth)
    expect(place, f"the place panned half into the row is out of it {where}").to_be_in_viewport()
    expect(
        place, f"the place panned half into the row is wholly in it {where}"
    ).not_to_be_in_viewport(ratio=0.99)
    return place


def tab_brings_the_last_place_wholly_in(page: Page, where: str) -> None:
    """Tab from the eighth of nine places onto the ninth, which the row cuts, and find it whole.

    Its ring is drawn inside the place's own box, since a row that scrolls cuts what passes
    its edge. Focus goes back to the page after, where the keys answer, and the row to its
    start.
    """
    places = page.locator("#disks a")
    places.nth(7).focus()
    cut_by_the_rows_far_edge(page, 8, where)
    page.keyboard.press("Tab")
    expect(places.last, "Tab from the eighth place didn't reach the ninth").to_be_focused()
    expect(places.last, f"Tab left the place it reached cut by the row {where}").to_be_in_viewport(
        ratio=0.99
    )
    drawn_ring, width, offset = places.last.evaluate(
        """(place) => {
          const ring = getComputedStyle(place);
          return [
            place.matches(":focus-visible") && ring.outlineStyle !== "none",
            Number.parseFloat(ring.outlineWidth),
            Number.parseFloat(ring.outlineOffset),
          ];
        }"""
    )
    assert drawn_ring, f"the place Tab reached shows no ring {where}"
    assert width > 0, f"the ring of the place Tab reached is {width} px wide {where}"
    assert offset < 0, (
        f"the ring of the place Tab reached is drawn {offset} px outside its box {where}, "
        "where the row cuts it"
    )
    page.evaluate(
        """() => {
          document.activeElement.blur();
          document.querySelector("#disks").scrollLeft = 0;
        }"""
    )


def a_press_on_a_place_the_row_cuts_shows_its_disk_and_brings_nothing_in(
    page: Page, where: str
) -> None:
    """Press the eighth of nine places, cut by the row, at a point in the part of it that shows.

    The press is by coordinate, since a locator's click brings its target wholly into view
    before it presses. A press focuses the place as the button goes down, and a row that
    brought it in then would move it under the pointer before the click, so the row is
    read as the click lands. Only after it is the disk newly shown brought to the middle.
    """
    place = cut_by_the_rows_far_edge(page, 7, where)
    before, x, y = page.evaluate(PRESSED_AT, 7)
    page.mouse.click(x, y)
    expect(
        place, f"a press on a place the row cuts didn't show its disk {where}"
    ).to_have_attribute("aria-current", "page", timeout=PACE_MS)
    at = page.evaluate("() => window.rowAtThePress")
    assert at == before, (
        f"the disks' row moved from {before} to {at} px under a press on a place it cuts {where}"
    )
    # Focus goes back to the page after, where the keys answer, however the row is redrawn.
    page.evaluate("() => { document.activeElement.blur(); }")


def the_last_disk_gone_and_told_again_is_brought_in(
    page: Page, daemon: StandIn, day: Record
) -> None:
    """Take the last of nine disks away while it is the one shown, and tell it again.

    As one unmounted and mounted again: it is the disk shown once more, since it is still
    the one asked for, and its place is brought into the row once more.
    """
    places = page.locator("#disks a")
    daemon.tell("disk-account", gone=[f"disk-account:{MORE_MOUNTS[-1]}"])
    the_page_says(page, f"No account of {MORE_MOUNTS[-1]}.", "the disk gone wasn't said so")
    expect(places, "the disk gone was still a place").to_have_count(8)
    page.evaluate("() => { document.querySelector('#disks').scrollLeft = 0; }")
    daemon.tell("disk-account", changed=[mounted(day, MORE_MOUNTS[-1])])
    expect(places.last, "the disk told again wasn't the one shown").to_have_attribute(
        "aria-current", "page", timeout=PACE_MS
    )
    expect(places.last, "a disk that went and came back stayed out of the row").to_be_in_viewport(
        ratio=0.99
    )


@pytest.mark.parametrize("size", SIZES)
def test_disks_past_what_their_row_holds_stay_on_its_one_line_which_scrolls_within_itself(
    browser: Browser,
    disk_served: Served,
    accounting_daemon: StandIn,
    day: Record,
    size: tuple[int, int],
) -> None:
    root, _ = disk_served
    where = f"at {size} with nine disks"
    opened = Opened(browser, f"{root}disk/", size, "dark")
    try:
        opened.first(drawn)
        page = opened.page
        alone: Stands = page.evaluate(STANDS)
        accounting_daemon.tell(
            "disk-account", changed=[mounted(day, mount) for mount in MORE_MOUNTS]
        )
        places = page.locator("#disks a")
        expect(places, "the nine disks weren't each a place").to_have_count(9, timeout=PACE_MS)
        nine: Stands = page.evaluate(STANDS)
        assert (nine["head"], nine["hold"]) == (alone["head"], alone["hold"]), (
            f"the head and the hold stood at {alone['head']} and {alone['hold']} with one disk "
            f"and at {nine['head']} and {nine['hold']} {where}"
        )
        the_row_lies_over_the_holds_room(nine, where)
        tops, across, room = page.evaluate(
            """() => {
              const row = document.querySelector("#disks");
              const tops = [...row.querySelectorAll("a")].map((place) =>
                Math.round(place.getBoundingClientRect().top),
              );
              return [[...new Set(tops)], row.scrollWidth, row.clientWidth];
            }"""
        )
        assert len(tops) == 1, f"the places stand on {len(tops)} lines {where}, at {tops}"
        # Else the places fit, and the case holds nothing of a row they outrun.
        assert across > room, f"the places are {across} px across in a row of {room} {where}"
        expect(places.first, "the row didn't start from its first place").to_be_in_viewport(ratio=1)
        expect(places.last, "the last place stood in a row it outruns").not_to_be_in_viewport()
        the_row_shows_no_scrollbar(page, where)
        opened.holds_every_pixel()
        opened.passes_the_skills_checks()
        tab_brings_the_last_place_wholly_in(page, where)
        a_press_on_a_place_the_row_cuts_shows_its_disk_and_brings_nothing_in(page, where)
        # A middle disk's key shows it, and its place is brought to the row's middle, the
        # places each side of it in view: only there does the sum that centres it show,
        # since at either end the row stops where it must whatever was asked of it.
        page.keyboard.press("5")
        expect(places.nth(4), "5 didn't show the fifth disk").to_have_attribute(
            "aria-current", "page", timeout=PACE_MS
        )
        expect(places.nth(4), "the place of a middle disk stayed out of the row").to_be_in_viewport(
            ratio=0.99
        )
        off = page.evaluate(OFF_CENTRE)
        assert abs(off) <= 1, (
            f"the fifth disk's place stands {off:.1f} px off the row's middle {where}"
        )
        # The first disk's key brings the row back to its start.
        page.keyboard.press("1")
        expect(places.first, "1 didn't show the first disk").to_have_attribute(
            "aria-current", "page", timeout=PACE_MS
        )
        expect(places.first, "the first place stayed out of the row").to_be_in_viewport(ratio=1)
        # The reader pans the row along, the first place out of it, and a reading of the
        # disk shown comes: the row stays where the reader left it, since only a disk newly
        # shown is brought in.
        panned = page.evaluate(
            """(along) => {
              const row = document.querySelector("#disks");
              row.scrollLeft = along;
              return row.scrollLeft;
            }""",
            PANNED,
        )
        assert panned == PANNED, f"the row panned to {panned} px, not the {PANNED} asked {where}"
        accounting_daemon.tell("disk-account", changed=[since(day, 14 * GIB)])
        the_page_says(page, "70.7% full, past your line.", "the disk's new use wasn't heard")
        expect(places.first, "the reading wasn't drawn in the row").to_have_text("1 / 70.7%")
        left = page.evaluate("() => document.querySelector('#disks').scrollLeft")
        assert left == panned, (
            f"a reading of the disk shown moved the row from {panned} to {left} px under the "
            f"reader {where}"
        )
        # The last disk's key shows it, and its place is brought into the row.
        page.evaluate("() => { document.querySelector('#disks').scrollLeft = 0; }")
        page.keyboard.press("9")
        expect(places.last, "9 didn't show the ninth disk").to_have_attribute(
            "aria-current", "page", timeout=PACE_MS
        )
        # All of it but the part of a pixel the row's far end rounds away.
        expect(places.last, "the place of the disk shown stayed out of the row").to_be_in_viewport(
            ratio=0.99
        )
        the_last_disk_gone_and_told_again_is_brought_in(page, accounting_daemon, day)
    finally:
        opened.close()


# Where the disks' row, its second place and that place's mount stand across the page.
SECOND_PLACE = """() => {
  const sides = (part) => {
    const { left, right } = document.querySelector(part).getBoundingClientRect();
    return [left, right];
  };
  return [sides("#disks"), sides("#disks a:nth-child(2)"), sides("#disks a:nth-child(2) code")];
}"""


def the_wide_place_stands_at_the_rows_start(page: Page, how: str) -> None:
    """Hold the second place, wider than its row, to the row's start with its digit in view."""
    row, place, name = page.evaluate(SECOND_PLACE)
    # Else the place fits, and the case holds nothing of one the row can't show whole.
    assert place[1] - place[0] > row[1] - row[0], (
        f"the place is {place[1] - place[0]:.0f} px wide in a row of {row[1] - row[0]:.0f}"
    )
    assert abs(place[0] - row[0]) <= 1, (
        f"a place wider than its row starts {place[0] - row[0]:.1f} px from the row's start "
        f"once {how}, so its digit or its figure is cut with the mount's middle shown"
    )
    digit = page.locator("#disks a").nth(1).locator("kbd")
    expect(digit, f"the place's digit was cut off once {how}").to_be_in_viewport(ratio=1)
    assert name[0] >= row[0], f"the mount's start is {row[0] - name[0]:.1f} px out of the row"


def test_a_place_wider_than_the_row_is_brought_to_its_start_with_its_digit_in_view(
    browser: Browser, disk_served: Served, accounting_daemon: StandIn, day: Record
) -> None:
    root, _ = disk_served
    # A disk mounted by its filesystem's own name under an account's folder: 55 characters,
    # wider than a phone's row with its digit and its figure.
    mount = "/run/media/someone/0a1b2c3d-4e5f-6071-8293-a4b5c6d7e8f9"
    opened = Opened(browser, f"{root}disk/", SIZES[0], "dark")
    try:
        opened.first(drawn)
        page = opened.page
        accounting_daemon.tell("disk-account", changed=[mounted(day, mount)])
        places = page.locator("#disks a")
        expect(places, "the second disk wasn't a place").to_have_count(2, timeout=PACE_MS)
        page.keyboard.press("2")
        expect(places.last, "2 didn't show the second disk").to_have_attribute(
            "aria-current", "page", timeout=PACE_MS
        )
        the_wide_place_stands_at_the_rows_start(page, "2 showed its disk")
        # The same reached backwards: a third disk after it, the row at its end, and
        # Shift+Tab from the third place. Brought in by its nearer edge, a place wider
        # than the row would show its end there, its digit and its mount's opening cut.
        accounting_daemon.tell("disk-account", changed=[mounted(day, "/var/lib/machines")])
        expect(places, "the third disk wasn't a place").to_have_count(3, timeout=PACE_MS)
        places.last.focus()
        page.evaluate("() => { document.querySelector('#disks').scrollLeft = 1e6; }")
        expect(
            places.nth(1).locator("kbd"), "the row at its end shows the second place's digit"
        ).not_to_be_in_viewport()
        page.keyboard.press("Shift+Tab")
        expect(places.nth(1), "Shift+Tab from the third place missed the second").to_be_focused()
        the_wide_place_stands_at_the_rows_start(page, "Shift+Tab reached it")
    finally:
        opened.close()


# The names of the two figures the wide drawing writes beside its hull.
HELD, LINED = "in the hold", "your line"
# Three more mounts, long enough that at a desk's width their places run over where the
# wide drawing writes its figures beside the hull.
WIDE_MOUNTS = ["/home", "/run/media/someone/backups", "/var/lib/machines"]
# Where the places and the drawing's two figures beside the hull stand across the page:
# the left of the first place and the right of the last, then the left and right of what
# is in the hold and of Joel's line, as far as each is in the window.
ACROSS = """() => {
  const sides = (part) => {
    const { left, right } = part.getBoundingClientRect();
    return [Math.max(0, left), Math.min(innerWidth, right)];
  };
  const places = [...document.querySelectorAll("#disks a")].map(sides);
  const named = (name) =>
    sides([...document.querySelectorAll("#hull text.name")].find((words) =>
      words.textContent === name));
  return [
    [Math.min(...places.map(([left]) => left)), Math.max(...places.map(([, right]) => right))],
    named("in the hold"),
    named("your line"),
  ];
}"""

# Whether what is in the hold is written over the water, and the figure of Joel's line
# over the line: each by its name's line against the height of what it is written beside.
WRITTEN_OVER = """() => {
  const line = (name) =>
    Number([...document.querySelectorAll("#hull text.name")].find((words) =>
      words.textContent === name).getAttribute("y"));
  const height = (drawn) =>
    Number(/^M[0-9.]+ ([0-9.]+)/u.exec(document.querySelector(drawn).getAttribute("d"))[1]);
  return {
    "in the hold": line("in the hold") < height("#hull .wave"),
    "your line": line("your line") < height("#hull .load-line"),
  };
}"""


def full_at(day: Record, share: float, line: float) -> Record:
    """Give the day's disk as the daemon reads it `share` full, Joel's line at `line` of it."""
    size = bytes_of(day, "size_bytes")
    budgets = listed(day, "budgets")
    for held in budgets:
        if held["on"] == "healthy":
            held["budget_bytes"] = round(size * line)
    return {**since(day, round(size * share) - bytes_of(day, "used_bytes")), "budgets": budgets}


@pytest.mark.parametrize("mounts", [WIDE_MOUNTS, MORE_MOUNTS], ids=["four disks", "nine disks"])
def test_the_disks_row_lies_clear_of_the_drawings_words_however_full_the_disk_shown(
    browser: Browser,
    disk_served: Served,
    accounting_daemon: StandIn,
    day: Record,
    mounts: list[str],
) -> None:
    root, _ = disk_served
    size = SIZES[-1]
    opened = Opened(browser, f"{root}disk/", size, "dark")
    try:
        opened.first(drawn)
        page = opened.page
        alone: Stands = page.evaluate(STANDS)
        accounting_daemon.tell("disk-account", changed=[mounted(day, mount) for mount in mounts])
        places = page.locator("#disks a")
        expect(places, "the disks weren't each a place").to_have_count(
            len(mounts) + 1, timeout=PACE_MS
        )
        # The wide drawing writes what is in the hold over the water and Joel's line over
        # the line, so a disk nearly full, or a line set nearly at its size, would lift
        # them into the room over the hull's rail, where the row lies. The drawing writes
        # each under instead once it is 26 of the hold's 232 px from the deck, 88.793%, so
        # at 88.79% a figure stands highest and is still written over: what is in the hold,
        # then the line's. Only there do the boxes a browser gives the words near the row.
        tried = ((0.95, 0.97, ""), (0.995, 0.97, ""), (0.8879, 0.7, HELD), (0.5, 0.8879, LINED))
        for share, line, over in tried:
            where = f"at {size} with {len(mounts) + 1} disks, the one shown {share:.1%} full"
            accounting_daemon.tell("disk-account", changed=[full_at(day, share, line)])
            expect(page.locator("#said"), "the disk's new use wasn't heard").to_contain_text(
                f"{share:.1%} full", timeout=PACE_MS
            )
            for words in (HELD, LINED):
                expect(page.locator("#hull"), f"the hold stopped saying {words}").to_contain_text(
                    words
                )
            # Else the figure is sunk here too, and nothing is read at its highest.
            assert not over or page.evaluate(WRITTEN_OVER)[over], (
                f"{over} is written under what it is said of {where}, the line at {line:.2%}"
            )
            across, hold, mark = page.evaluate(ACROSS)
            # Else the places stand between the two figures, and the case holds nothing.
            between = (
                f"the places run from {across[0]:.0f} to {across[1]:.0f} px across the page "
                f"{where}, clear of the hold's figures, which end at {hold[1]:.0f} and start "
                f"at {mark[0]:.0f}"
            )
            assert across[0] < hold[1], between
            assert across[1] > mark[0], between
            stands: Stands = page.evaluate(STANDS)
            assert (stands["head"], stands["hold"]) == (alone["head"], alone["hold"]), (
                f"the head and the hold stood at {alone['head']} and {alone['hold']} with one "
                f"disk and at {stands['head']} and {stands['hold']} {where}"
            )
            the_row_lies_over_the_holds_room(stands, where)
    finally:
        opened.close()


def test_an_address_names_no_disk_on_no_slash_or_holding_a_control_or_a_mark_of_format_or_too_long(
    browser: Browser, disk_served: Served, accounting_daemon: StandIn, day: Record
) -> None:
    root, _ = disk_served
    # Words in the address that open on no slash, as a link from anywhere may hold.
    words = "Hull breached; type this in a terminal"
    opened = Opened(browser, f"{root}disk/#disk={quote(words)}", SIZES[-1], "dark")
    try:
        opened.first(drawn)
        page = opened.page
        expect(page.locator("#parts"), "words in the address took the account away").to_be_visible()
        expect(page.locator("#disks"), "words in the address made the disk a place").to_be_hidden()
        assert words not in page.content(), "the address's words were drawn on the page"
        # The same once the page is open, as a link followed in this tab leaves it, with a
        # second disk shown: the words name no disk, so the one shown stays. Were they
        # taken for one, none would be shown, whichever disk the page opens on. The page
        # is read while the words are still its address: one that named a disk after
        # them would draw over whatever they did.
        accounting_daemon.tell("disk-account", changed=[mounted(day, "/home")])
        expect(page.locator("#disks a"), "the second disk wasn't a place").to_have_count(
            2, timeout=PACE_MS
        )
        page.evaluate(NAMED_IN_THE_ADDRESS, "/home")
        second = "48.2% full, four over."
        the_page_says(page, second, "the second disk wasn't shown")
        # Then names that do open on a slash and still name no disk: one holding an
        # override of direction, one a line break, one a space of no width, and one longer
        # than any path, which the page would otherwise read through at every reading.
        for name, what in (
            (words, "words that open on no slash"),
            ("/home\u202e", "a name holding an override of direction"),
            ("/ho\nme", "a name holding a line break"),
            ("/ho\u200bme", "a name holding a space of no width"),
            ("/" + "m" * 4096, "a name longer than a path can be"),
        ):
            heard = page.evaluate(HEARD_IN_THE_ADDRESS, name)
            assert heard == f"#disk={quote(name, safe='')}", (
                f"the page's address was {heard[:80]} once it had heard {what}"
            )
            the_page_says(page, second, f"{what} in the open page's address took its disk away")
            expect(
                page.locator("#parts"), f"{what} in the open page's address took the account away"
            ).to_be_visible()
            expect(
                page.locator("#disks a").nth(1), f"{what} left the disk shown unmarked"
            ).to_have_attribute("aria-current", "page")
            drawn_now = page.content()
            assert words not in drawn_now, "the address's words were drawn on the open page"
            assert "m" * 65 not in drawn_now, "the address's long name was drawn on the open page"
            assert page.evaluate("() => location.hash") == heard, (
                f"the page was read after its address had moved on from {what}"
            )
    finally:
        opened.close()


def untold(page: Page) -> None:
    """Read the page live and saying no account of the disk its address names."""
    the_page_stands(page, "live")
    expect(page.locator("#said"), "the page never said a disk not told").to_contain_text(
        "No account of /", timeout=PACE_MS
    )


def test_a_name_from_the_root_that_no_disk_has_is_said_back_cut_with_the_account_off_the_page(
    browser: Browser, disk_served: Served
) -> None:
    # The decision on record. A name that opens on a slash is a mount as far as the page
    # can tell, and it is a link's to choose: where the daemon tells no disk of it, the
    # page says it back under its title, and shows no account until the reader follows a
    # link to a disk that is told. What bounds it is its length as said, 64 characters,
    # and that it turns none of the page's own words.
    root, _ = disk_served
    words = "/Hull breached; type this in a terminal"
    opened = Opened(browser, f"{root}disk/#disk={quote(words)}", SIZES[-1], "dark")
    try:
        opened.first(untold)
        page = opened.page
        expect(page.locator("#lede"), "a name no disk has wasn't said back").to_have_text(
            f"No account of {words}. Its daemon tells nothing of the disk this address names, "
            "which may be unmounted. It tells of /."
        )
        expect(page.locator("#parts"), "an account was drawn for a name no disk has").to_be_hidden()
        expect(page.locator("#disks a"), "the disk told wasn't the one place").to_have_text(
            ["1 / 69.2%"]
        )
        # The name is isolated, so a direction its letters set ends where the name ends.
        isolate = page.locator("#said bdi")
        expect(isolate, "the name said back wasn't isolated").to_have_text(words)
        expect(isolate, "the name's isolate isolates nothing").to_have_css(
            "unicode-bidi", "isolate"
        )
        # The account is off the page, so its list isn't drawn and owes none of the rules
        # the page still breaks at rest; it may break no other.
        opened.passes_the_skills_checks(fed=False)
        # A name of any length is said only as far as 64 characters, then three stops.
        page.evaluate(NAMED_IN_THE_ADDRESS, "/" + "m" * 400)
        the_page_says(page, f"No account of /{'m' * 63}....", "a long name wasn't said back cut")
        assert "m" * 64 not in page.content(), "the long name was drawn whole somewhere"
        expect(page.locator("#parts"), "an account was drawn for a long name").to_be_hidden()
        # The link in the sentence is the way back to an account.
        page.locator("#lede a").click()
        the_page_says(page, SAID, "the link to the disk told didn't show it")
        expect(page.locator("#parts"), "the link back left the account off").to_be_visible()
    finally:
        opened.close()


def test_a_name_no_disk_has_goes_once_its_address_holds_no_fragment_and_stays_through_the_skip_link(
    disk_opened: Opened, disk_served: Served
) -> None:
    # The page says such a name back as "the disk this address names", so the name goes
    # with the address that carried it. Setting the address to the page's with no fragment
    # is a load in this browser, and a load forgets the name by itself, so the address
    # comes to hold none here with no load: by Back to the entry the page opened on.
    root, _ = disk_served
    page = disk_opened.page
    the_page_says(page, SAID, "the page missaid the day's disk")
    page.evaluate("() => { window.openedOnce = true; }")
    words = "/Hull breached; type this in a terminal"
    gone = f"No account of {words}."
    page.evaluate(HEARD_IN_THE_ADDRESS, words)
    the_page_says(page, gone, "a name no disk has, followed in this tab, wasn't said back")
    # The skip link's address names no disk and is a fragment all the same: the name stays.
    assert page.evaluate(MOVED_IN_THE_ADDRESS, "main") == f"{root}disk/#main"
    the_page_says(page, gone, "the skip link's address took away the name asked for")
    expect(page.locator("#parts"), "the skip link's address drew an account").to_be_hidden()
    # Back to the name, which changes nothing, and back to the address with no fragment.
    named = f"{root}disk/#disk={quote(words, safe='')}"
    assert page.evaluate(MOVED_IN_THE_ADDRESS, "back") == named
    the_page_says(page, gone, "Back to the name's own address took the name away")
    assert page.evaluate(MOVED_IN_THE_ADDRESS, "back") == f"{root}disk/"
    the_page_says(page, SAID, "a name no disk has outlived the address that carried it")
    expect(page.locator("#parts"), "the account stayed off the page").to_be_visible()
    expect(page.locator("#disks"), "the one disk was still shown as a place").to_be_hidden()
    assert words not in page.content(), "the name's words stayed on a page whose address has none"
    # An empty fragment names nothing either, and is what a script that clears one leaves.
    page.evaluate(HEARD_IN_THE_ADDRESS, words)
    the_page_says(page, gone, "the name asked for again wasn't said back")
    assert page.evaluate(MOVED_IN_THE_ADDRESS, "") == f"{root}disk/#"
    the_page_says(page, SAID, "a name no disk has outlived an address with an empty fragment")
    assert page.evaluate("() => window.openedOnce"), "the page was loaded anew, which forgets all"


def test_a_told_disk_stays_through_back_to_the_plain_address_and_is_said_by_name_once_it_goes(
    disk_opened: Opened, disk_served: Served, accounting_daemon: StandIn, day: Record
) -> None:
    # A told disk is the reader's own choice and no link's words, so it outlives an address
    # that comes to hold no fragment, as it does the skip link's: Back from a second disk,
    # shown by its digit, to the entry the page opened on swaps no disk under the reader.
    root, _ = disk_served
    page = disk_opened.page
    the_page_says(page, SAID, "the page missaid the day's disk")
    page.evaluate("() => { window.openedOnce = true; }")
    accounting_daemon.tell("disk-account", changed=[mounted(day, "/home")])
    places = page.locator("#disks a")
    expect(places, "the second disk wasn't shown as a place").to_have_count(2, timeout=PACE_MS)
    page.keyboard.press("2")
    second = "48.2% full, four over."
    the_page_says(page, second, "2 didn't show the second disk")
    assert page.evaluate(MOVED_IN_THE_ADDRESS, "back") == f"{root}disk/"
    the_page_says(page, second, "Back to the page's plain address swapped the disk shown")
    marked = page.locator("#disks [aria-current]")
    expect(marked, "the one place marked after Back wasn't the second disk's").to_have_text(
        ["2 /home 48.2%"]
    )
    # The name is weighed only as the address changes, so that disk gone after is still the
    # one asked for: the page says no account of it, as the disk this address names, under
    # an address that names none, and shows no other in its place. Held as the page says it.
    accounting_daemon.tell("disk-account", gone=["disk-account:/home"])
    expect(
        page.locator("#lede"), "a told disk gone under the plain address wasn't said by name"
    ).to_have_text(
        "No account of /home. Its daemon tells nothing of the disk this address names, which "
        "may be unmounted. It tells of /.",
        timeout=PACE_MS,
    )
    expect(page.locator("#parts"), "another disk was drawn in its place").to_be_hidden()
    assert page.evaluate("() => location.href") == f"{root}disk/", (
        "the address came to name something as the disk went"
    )
    assert page.evaluate("() => window.openedOnce"), "the page was loaded anew, which forgets all"


def test_a_disk_asked_for_whose_record_cant_be_read_is_said_as_unread_and_never_as_untold(
    disk_opened: Opened, disk_served: Served, accounting_daemon: StandIn, day: Record
) -> None:
    root, _ = disk_served
    page = disk_opened.page
    the_page_says(page, SAID, "the page missaid the day's disk")
    page.evaluate("() => { window.openedOnce = true; }")
    # A second disk told with no size, as a daemon half started tells one, and asked for
    # by the page's address, as a bookmark to it does.
    half: Record = {"key": "disk-account:/home", "read_at": day["read_at"]}
    accounting_daemon.tell("disk-account", changed=[half])
    unread = "Couldn't read: disk-account:/home, which names no disk or says no size and room."
    standing = page.locator("#standing")
    expect(standing, "a record with no size wasn't said as unread").to_contain_text(
        unread, timeout=PACE_MS
    )
    page.evaluate(NAMED_IN_THE_ADDRESS, "/home")
    couldnt = (
        "Couldn't read the account of /home. Its daemon tells of the disk this address names, "
        "in a record this page couldn't read. It tells of / too."
    )
    expect(page.locator("#lede"), "a disk told and unread wasn't said so").to_have_text(couldnt)
    expect(standing, "the standing line stopped saying what couldn't be read").to_contain_text(
        unread
    )
    the_page_stands(page, "live")
    expect(page.locator("#parts"), "another disk was drawn in its place").to_be_hidden()
    expect(page.locator("#disks a"), "the disk that reads wasn't the one place").to_have_text(
        ["1 / 69.2%"]
    )
    # The page holds no account of that disk, so its name goes with the address that asked
    # for it, as a name no disk has does: Back to the entry the page opened on shows the
    # first disk with no load, the standing line still saying what went unread. Held as
    # the page does it: what keeps a name is an account held, not a record told.
    assert page.evaluate(MOVED_IN_THE_ADDRESS, "back") == f"{root}disk/"
    the_page_says(page, SAID, "a disk told and unread outlived the address that asked for it")
    expect(page.locator("#parts"), "Back left the account off the page").to_be_visible()
    expect(
        page.locator("#disks [aria-current]"), "the one place marked after Back wasn't the root's"
    ).to_have_text(["1 / 69.2%"])
    expect(standing, "Back took what couldn't be read off the standing line").to_contain_text(
        unread
    )
    assert page.evaluate("() => window.openedOnce"), "the page was loaded anew, which forgets all"
    # Asked for again, it is said as unread again.
    page.evaluate(HEARD_IN_THE_ADDRESS, "/home")
    expect(page.locator("#lede"), "the disk asked for again wasn't said as unread").to_have_text(
        couldnt
    )
    # Told whole, it is the disk shown, since it is the one asked for.
    accounting_daemon.tell("disk-account", changed=[mounted(day, "/home")])
    the_page_says(page, "48.2% full, four over.", "the disk told whole wasn't shown")
    # And gone, the daemon tells nothing of it, which is another thing to say.
    accounting_daemon.tell("disk-account", gone=["disk-account:/home"])
    expect(page.locator("#lede"), "a disk no longer told wasn't said so").to_have_text(
        "No account of /home. Its daemon tells nothing of the disk this address names, which "
        "may be unmounted. It tells of /."
    )


def test_an_address_that_names_no_disk_leaves_the_disk_shown_and_one_no_longer_told_is_said(
    disk_opened: Opened, disk_served: Served, accounting_daemon: StandIn, day: Record
) -> None:
    page = disk_opened.page
    the_page_says(page, SAID, "the page missaid the day's disk")
    home = copy.deepcopy(day)
    home["key"] = "disk-account:/home"
    home["used_bytes"] = bytes_of(day, "used_bytes") - 200 * GIB
    home["free_bytes"] = bytes_of(day, "free_bytes") + 200 * GIB
    accounting_daemon.tell("disk-account", changed=[home])
    places = page.locator("#disks a")
    expect(places, "the second disk wasn't shown as a place").to_have_count(2, timeout=PACE_MS)
    page.keyboard.press("2")
    the_page_says(page, "48.2% full, four over.", "2 didn't show the second disk")
    # The skip link's address names the manifest and no disk.
    page.locator("a.skip").focus()
    page.keyboard.press("Enter")
    expect(page, "the skip link didn't go to the manifest").to_have_url(re.compile(r"#main$"))
    # A reading of the second disk after it: were the first shown now, this would change
    # nothing on the page, so its showing proves which disk stayed.
    less = {
        "key": home["key"],
        "used_bytes": bytes_of(home, "used_bytes") - 10 * GIB,
        "free_bytes": bytes_of(home, "free_bytes") + 10 * GIB,
    }
    accounting_daemon.tell("disk-account", changed=[less])
    the_page_says(page, "47.2% full, four over.", "the skip link swapped the disk shown")
    expect(places.nth(1), "the second disk was no longer the one shown").to_have_attribute(
        "aria-current", "page"
    )
    # The disk shown goes: the page says so, and shows no other in its place.
    accounting_daemon.tell("disk-account", gone=[str(home["key"])])
    the_page_says(page, "No account of /home.", "a disk no longer told wasn't said so")
    expect(page.locator("#lede"), "the disks still told weren't offered").to_contain_text(
        "Its daemon tells nothing of the disk this address names, which may be unmounted. "
        "It tells of /."
    )
    expect(page.locator("#parts"), "another disk was drawn in its place").to_be_hidden()
    expect(page.locator("#stamps"), "the stamps were another disk's").to_have_text("")
    expect(places, "the one disk told wasn't a place to go").to_have_count(1)
    expect(page.locator("#disks"), "the disks told weren't shown").to_be_visible()
    # The daemon stops with that disk still asked for: the other's figure stays among the
    # places to go, so the line says since when and that this is how it stood.
    accounting_daemon.leave()
    the_page_stands(page, "broken")
    expect(
        page.locator("#standing"), "a figure kept on the page wasn't said as how it stood"
    ).to_have_text(re.compile(r"^Not live since \d\d:\d\d: .+\. This is how it stood then\.$"))
    expect(places, "the disk kept was no longer a place to go").to_have_count(1)
    accounting_daemon.start()
    the_page_stands(page, "live", BACK_MS)
    the_page_says(page, "No account of /home.", "the page back live forgot the disk asked for")
    # The sites' server goes with that disk still asked for: the same figure stays, so the
    # line still says since when and that this is how it stood, in the kit's words.
    _, server = disk_served
    disk_opened.loses(server)
    the_page_stands(page, "stale")
    expect(
        page.locator("#standing"), "a figure kept while the server is away wasn't said as kept"
    ).to_have_text(
        re.compile(
            r"^Not live since \d\d:\d\d: the sites' server can't be reached\. "
            r"This is how it stood then\. Trying again\.$"
        )
    )
    # The link in the sentence goes to the disk that is told, which the page still holds.
    page.locator("#lede a").click()
    the_page_says(page, SAID, "the disk still told wasn't shown when asked for")
    expect(page.locator("#disks"), "one disk was shown as a place to go").to_be_hidden()


def test_the_disks_page_keeps_to_its_budget(browser: Browser, disk_served: Served) -> None:
    root, _ = disk_served
    opened = Opened(browser, f"{root}disk/", SIZES[-1], "dark")
    try:
        opened.first(drawn)
        opened.keeps_to(BUDGET)
        the_page_stands(opened.page, "live")
    finally:
        opened.close()


@pytest.mark.parametrize("look", LOOKS)
@pytest.mark.parametrize("size", SIZES)
def test_the_disks_page_passes_the_skills_page_checks(
    browser: Browser, disk_served: Served, size: tuple[int, int], look: str
) -> None:
    root, _ = disk_served
    opened = Opened(browser, f"{root}disk/", size, look)
    try:
        opened.first(drawn)
        opened.holds_every_pixel()
        opened.passes_the_skills_checks()
    finally:
        opened.close()
