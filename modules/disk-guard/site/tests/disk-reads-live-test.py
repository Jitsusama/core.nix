"""The disk's page reads live from its daemon, through the sites' server, in a real browser.

The page is the one Nix builds, served by the real local-sites server beside a
stand-in disk-account daemon (modules/local-sites/tests/stand_in_daemon.py)
holding a day's account in the shape the daemon tells (disk-account.json),
read a minute ago and counted three hours before, through the disk feed exactly
as modules/local-sites/disk.nix declares it (DISK_KINDS), which must pass each
field it declares and none it holds back (DISK_HELD_BACK). The page is one
outline: the hold first, each class past its line, the classes inside their
lines behind one fold, and the drive last. It must draw that live, each of
the drawing's six states at a desk's width, a phone's and the narrowest, with
a mark on the first line of its words and every figure ending at one edge;
open, shut and step by the keys and the pointer as Code does, with nothing
travelling where less motion is asked for; take the disk's use as the daemon
reads it and a class as it's counted while moving nothing under the reader;
say a class held to no line as that and never as within one; say its moments
again as the clock moves; name the crates a narrowed window leaves room for,
and again those a wider one does; say broken when the daemon stops while
keeping what it drew
and live once it's back, stale when the server goes, a daemon it never
heard as unheard, a socket that isn't there as that and a socket that
refuses as a daemon not answering, with why and no path, following a socket
that comes to refuse and goes again, and a daemon that takes the connection
and never answers as that, once; say a record it
can't read and name the disk it shows beside one, or that it could read none;
walk nothing of an outline nobody can see; draw a record's words as
words and no path an older daemon tells; show a second disk as a place to go
in a row that moves nothing as it comes, stays on one line that scrolls
within itself, and covers no word of the head and no ink of the outline;
keep the hull's rail clear of words however full the disk; keep every address
that names a disk, or none, to what it named before the page was redrawn;
keep to its budget; and pass the web-design skill's page checks at a phone's
width and a desk's in both looks, fed, unfed and with a disk unread. Anything
the page logs fails it. The server, the browser and the tab are
modules/local-sites/tests/live_page.py's.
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
from live_page import (
    CAPPED_MS,
    CLEAR,
    LOOKS,
    MOVING,
    SIZES,
    TRAVELLED,
    TRAVELS_COUNTED,
    Budget,
    Opened,
    Served,
    goes_up_on_minus,
    serving,
    serving_again,
)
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
    outline: Box
    row: Box
    words: Box
    said: float
    ink: float


# The disk's figures show the moment the feed hands them on, so a change must show inside this.
PACE_MS = 6000
# The server watches a daemon that went again every 2 seconds (upstream.rs's
# AGAIN) while the page stays connected to it, so a daemon back is live well
# inside this.
BACK_MS = 12000
# The server holds back a reason that changes again inside ten seconds of the last change
# it told (upstream.rs's RESTATED), and weighs it anew at each try, two seconds apart, so
# a second change of reason is on the page well inside this.
RESTATED_MS = 20000
GIB = 1 << 30
# What the day's hold says: how full the disk is, and how it stands to your line.
SAID = "69.2% full · 7.6 GiB under your line"
# What the hold of the day's disk says as another, 200 GiB emptier.
SECOND = "48.2% full · 207.6 GiB under your line"
# Every row the day's outline draws at rest: the hold, the five rows past a line, the
# fold of those inside theirs, and the drive.
ROWS = 8
# The rows the fold stands for, and how many of them are listed before the rest fold again.
WITHIN, LISTED = 17, 9
# A row of the outline, each of them, and the rows by the name each is known by.
ROW = "#outline [role=treeitem]"
HOLD, FOLD, MORE, DRIVE = "hold", "fold:within", "fold:more", "drive"
# The fold of the classes held to no line, the second fold of its own, and the row of what
# keeps the Nix store where no class opens on it.
UNHELD, UNHELD_MORE, STORE = "fold:unheld", "fold:unheld:more", "store"
HOME, NIX, CACHES = "class:rest of home", "class:Nix store", "class:caches"
# Two classes of the day's, by the names its budgets know them by.
CACHES_AND_CHECKOUTS = ("caches", "checkouts")
# What the foot says of a page that is live and whole.
LIVE = re.compile(
    r"^Live since \d\d:\d\d\. This page reads the guard's account and clears nothing\.$"
)
# A path as an older daemon might tell one in a field that is nothing else, which the
# feed's declaration leaves out, one inside a field the feed holds back, and one inside
# a field the feed passes whole.
UNDECLARED = "/home/someone/undeclared"
HELD_BACK = "/home/someone/held-back"
NESTED = "/home/someone/nested"
# What the page says where its daemon's socket isn't there, on the two lines in its outline's
# place.
NO_SOCKET = (
    "Not hearing the disk's account. Its daemon's socket isn't there, "
    "so there is no account to draw."
)
# The unit it names is the one the daemon's module has systemd hold the socket by, which the
# build hands in (DISK_SOCKET_UNIT) from that module, so a unit renamed there fails the
# cases that read these words, and no other.
NONE_HERE = (
    "A machine without the daemon shows none. "
    "Where it is installed, the unit to look at is {unit}, "
    "in the account that serves these pages."
)
# What its second line says as it opens, of a daemon that will tell an account.
ONE_WILL = (
    "The disk's account shows here once its daemon tells one. Until then, "
    "disk-guard account says it in a terminal."
)
# What the page says where the socket is there and its daemon gives no answer, and the foot
# of a socket that refuses: why, as the server said it, less its socket's path.
UNANSWERING = "Not hearing the disk's account. Its daemon isn't answering on this machine."
REFUSED = "Not reaching its daemon: Connection refused (os error 111)."
# What the foot says of a daemon that took the connection and gave no answer: the server's
# reason, said once, as a sentence of the page's own and short enough to stand at rest.
SILENT = "Connected, and its daemon hasn't answered."
# How long the case's feed has its daemon hold a connection unanswered before the server tells
# its pages: the server's own five seconds are no test's to wait out (config.rs's `silent`).
SILENT_MS = 1000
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
# Where the head and each of its parts, the outline and the disks' row stand, each as its
# box; where the words of the row's first place stand; where the head's last words end;
# and where the outline's first ink is: the top of the highest shape its first row draws,
# which is its box's less half the stroke it is drawn in, since a shape's box leaves its
# stroke out. Read once the page's faces are in, as the other live suites measure: the
# theme's swap in over stand-ins, and two readings held equal to a tenth of a pixel must
# not straddle one.
STANDS = """async () => {
  await document.fonts.ready;
  const tenths = ({ left, top, right, bottom }) =>
    [left, top + scrollY, right, bottom + scrollY].map((edge) => Math.round(edge * 10) / 10);
  const box = (part) => tenths(document.querySelector(part).getBoundingClientRect());
  const lettered = (part) => {
    const letters = document.createRange();
    letters.selectNodeContents(document.querySelector(part));
    const rects = [...letters.getClientRects()].filter((rect) => rect.width > 0);
    return tenths({
      left: Math.min(...rects.map((rect) => rect.left)),
      top: Math.min(...rects.map((rect) => rect.top)),
      right: Math.max(...rects.map((rect) => rect.right)),
      bottom: Math.max(...rects.map((rect) => rect.bottom)),
    });
  };
  const inks = [...document.querySelectorAll("#outline [role=treeitem] .sap svg *")].map(
    (shape) => {
      const style = getComputedStyle(shape);
      const stroke = style.stroke === "none" ? 0 : Number.parseFloat(style.strokeWidth) / 2;
      return shape.getBoundingClientRect().top + scrollY - stroke;
    },
  );
  const parts = [".crest-line", "h1", ".purpose"];
  return {
    head: [box(".page-head"), ...parts.map((part) => box(`.page-head > ${part}`))],
    outline: box("#outline"),
    row: box("#disks"),
    words: lettered("#disks a code"),
    said: lettered(".page-head > .purpose")[3],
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
# What a first visit to the page may cost, drawn from the day's account at rest: eight rows and
# their drawings are most of its elements, and its two sheets, twelve modules and the kit's nine
# most of its files, with the sprig the head and the cursor mask with. Two of the nine are the kit's
# outline.ts and walk.ts, every outline's rows and walk, which the page read from its own page.ts
# and site.ts before they were the kit's. Four of its kilobytes are what the page says and does
# where a disk is not as the day's: classes held to no line apart from those within theirs, or not
# judged where the lines went unread, the reader's row kept through a reading that regroups them,
# the store past its line, a class's folders past the thirty drawn, a drive's first day, and a
# daemon whose only record went unread. One more is since when the disk has been past the guard's
# budget, said where the budget is. Three more are the kit's list of keys, its sheet and its script.
# One more is room but for its first 65 bytes, which the foot's sentence for a daemon that took
# the connection and hasn't answered took, and 860 more, which the kit's list of keys holding
# focus itself took: a merge of main that touched no file of this page's own has moved the visit
# by tens of bytes, so with no room a kit change elsewhere would fail this page's check. One more
# was room again, and two more are the list's groups stood in columns, 2,172 bytes with 568 over
# as room. As measured with them: 32 files, 478.4 KB (489,928 bytes) and 224 elements.
BUDGET = Budget(files=32, kilobytes=479, elements=250)
# The narrowest window held, narrower than any phone the suite names, where the title
# takes a second line and never pushes the page wider than the window.
NARROWEST = (320, 844)
# How near a share read off the drawing must be to the share the day holds, and how near
# two edges held to be one, in pixels.
NEAR, HALF_A_PIXEL = 0.01, 0.5
# The three widths each of the drawing's states is held at.
WIDTHS = [SIZES[-1], SIZES[0], NARROWEST]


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
    """Read the page live with the day's disk as its outline, its first reading."""
    the_page_stands(page, "live")
    the_hold_says(page, SAID, "the page missaid the day's disk")
    expect(page.locator(ROW), "the outline missed a row").to_have_count(ROWS)


def the_page_stands(page: Page, state: str, timeout: int = PACE_MS) -> None:
    foot = page.locator("#asof")
    expect(foot, f"the disk's page never said it was {state}").to_have_attribute(
        "data-state", state, timeout=timeout
    )


def the_page_says(page: Page, said: str, why: str) -> None:
    """Expect the page, with no disk drawn, to open what stands for one with `said`."""
    expect(page.locator("#said"), why).to_have_text(said, timeout=PACE_MS)


def the_row(page: Page, named: str) -> Locator:
    """Give the row of the outline known by the name `named`."""
    return page.locator(f'{ROW}[data-id="{named}"]')


def the_hold_says(page: Page, said: str, why: str) -> None:
    """Expect the hold's row to say `said`: how full the disk shown is, and how it stands."""
    expect(the_row(page, HOLD).locator("> .line .says"), why).to_have_text(said, timeout=PACE_MS)


def opened_to(page: Page, named: str) -> Locator:
    """Press the row `named` and give what it opens on, under itself."""
    the_row(page, named).locator("> .line").click()
    inside = the_row(page, named).locator("> [role=group]")
    expect(inside, f"a press on {named} didn't open it").to_be_visible(timeout=PACE_MS)
    return inside


def unfolded(page: Page, fold: str = FOLD) -> None:
    """Press the fold `fold`, whose rows then stand after it at its own level."""
    the_row(page, fold).locator("> .line").click()
    expect(the_row(page, fold), f"a press on {fold} didn't unfold it").to_have_attribute(
        "aria-expanded", "true"
    )


def no_row_is_open(page: Page, why: str) -> None:
    """Wait until the block a key or a press shut has folded away, or fail saying `why`.

    A block leaves the outline as its folding ends, which ends on a frame, and a loaded
    builder's frames come late: the wait is given the suite's cap for one that ends so.
    """
    expect(page.locator(f"{ROW} [role=group]"), why).to_have_count(0, timeout=CAPPED_MS)


def the_cursor_is_on(page: Page, named: str, why: str) -> None:
    """Expect the row `named`, and no other, to hold the cursor."""
    expect(page.locator(f"{ROW}[aria-selected=true]"), why).to_have_attribute(
        "data-id", named, timeout=PACE_MS
    )


def a_line(inside: Locator, label: str) -> Locator:
    """Give the line labelled `label` in what a row opens on."""
    return inside.locator("> .kid").filter(has=inside.page.get_by_text(label, exact=True))


def facts(inside: Locator) -> dict[str, str]:
    """Give each label of what a row opens on with its value."""
    pairs: list[list[str]] = inside.locator("> .facts > div").evaluate_all(
        "pairs => pairs.map((pair) => [pair.children[0].textContent, pair.children[1].textContent])"
    )
    return dict(pairs)


def test_the_disk_is_drawn_live_as_one_outline_the_hold_first_and_the_drive_last(
    disk_opened: Opened,
) -> None:
    page = disk_opened.page
    the_page_stands(page, "live")
    named: list[str] = page.locator(ROW).evaluate_all("rows => rows.map(row => row.dataset.id)")
    assert named == [
        HOLD,
        HOME,
        "class:cargo's builds",
        "class:the yard's git store",
        "class:quests' scratch",
        "class:the yard's trees",
        FOLD,
        DRIVE,
    ], f"the rows were listed {named}"
    expect(page.locator(f"{ROW} > .line .name"), "the rows weren't named").to_have_text(
        [
            "The hold",
            "rest of home",
            "cargo's builds",
            "the yard's git store",
            "quests' scratch",
            "the yard's trees",
            "Within their lines",
            "The drive",
        ]
    )
    gold = page.locator(f"{ROW} > .line .asks")
    expect(gold, "the rows past a line didn't say by how much, or that a folder is").to_have_text(
        [
            "over by 79.2",
            "over by 33.3",
            "over by 8.3",
            "over by 7.3",
            "one folder is past its own line",
        ]
    )
    expect(page.locator(f"{ROW} > .line .when"), "a row's figure was missaid").to_have_text(
        [
            "659.4 GiB",
            "91.2 GiB",
            "45.3 GiB",
            "143.3 GiB",
            "27.3 GiB",
            "7.6 GiB",
            "344.7 GiB",
            "63.3 TiB",
        ]
    )
    expect(
        the_row(page, FOLD).locator("> .line .says"), "the fold missaid what it stands for"
    ).to_have_text("14 classes, the largest swap files")
    expect(
        the_row(page, DRIVE).locator("> .line .says"), "the drive missaid its days"
    ).to_have_text("1.7 TiB a day · 11 in 100 of its life")
    expect(page.locator("#asof"), "the foot said more or other than live").to_have_text(LIVE)
    expect(page.locator("#lede"), "what stands for no disk stayed under one").to_be_hidden()
    expect(page.locator("#caveat"), "a day counted, judged and named was warned of").to_be_hidden()
    expect(page.locator(f"{ROW} [role=group]"), "a row opened unasked").to_have_count(0)
    the_cursor_is_on(page, HOLD, "the cursor didn't open on the first row")
    # No sentence of the head carries a figure: the hold's row says them.
    expect(page.locator(".page-head .purpose"), "the head's sentence moved").to_have_text(
        "What fills this machine's disk, by what put it there, against the line set for each. "
        "Open the hold for the whole, and anything past its line for why."
    )


# Each of the drawing's states past rest: the rows pressed to reach it, the row then open
# or unfolded, and words it must then show.
STATES: dict[str, tuple[list[str], str, list[str]]] = {
    "the hold opened": (
        [HOLD],
        HOLD,
        ["Open", "To your line", "at 70%", "As Btrfs counts it", "disk read", "open in"],
    ),
    "a class past its line opened": (
        [HOME],
        HOME,
        ["Past its line", "by 79.2 GiB", "Made by", "the accounts", "may hold", "12.0 GiB"],
    ),
    "within their lines opened": (
        [FOLD],
        FOLD,
        ["swap files", "at its line", "Nix store", "4.3 to spare", "and 8 more, each under 4 GiB"],
    ),
    "the Nix store opened inside it": (
        [FOLD, NIX],
        NIX,
        ["No root keeps", "6,512 paths", "Systems to boot into", "12 roots", "a collection frees"],
    ),
    "the drive opened": (
        [DRIVE],
        DRIVE,
        ["Written a day", "1 to 10 Dec UTC", "Rated life used", "11 in 100", "Swapped out"],
    ),
}
# A crate's name as the hull shows it: one the face as drawn would cut is in the hull and
# not shown.
NAMED = ".hull b:not(.cut)"
# What must hold of every state: each mark on the first line of its words, each figure
# ending at the outline's far edge, the page no wider than its window, and no word of a
# drawing cut. Each answers what breaks it, in words, and nothing where nothing does.
LAID = """() => {
  const wrong = [];
  const outline = document.querySelector("#outline").getBoundingClientRect();
  const firstLine = (words) => {
    const letters = document.createRange();
    letters.selectNodeContents(words);
    const [first] = [...letters.getClientRects()].filter((rect) => rect.width > 0);
    return first;
  };
  const middle = (box) => (box.top + box.bottom) / 2;
  for (const line of document.querySelectorAll("#outline .line, #outline .kid")) {
    const mark = line.querySelector(".sap svg, .g svg");
    const words = line.querySelector(".name, .what");
    if (mark === null || words === null) {
      continue;
    }
    const first = firstLine(words);
    const off = middle(mark.getBoundingClientRect()) - middle(first);
    if (Math.abs(off) > first.height / 2) {
      wrong.push(
        `the mark of "${words.textContent}" stands ${off.toFixed(1)} px off its first line`,
      );
    }
  }
  for (const figure of document.querySelectorAll("#outline .when, #outline .num")) {
    const box = figure.getBoundingClientRect();
    if (figure.textContent !== "" && Math.abs(box.right - outline.right) > 0.5) {
      wrong.push(
        `the figure "${figure.textContent}" ends ${(outline.right - box.right).toFixed(1)} px ` +
          "short of the outline's far edge",
      );
    }
  }
  const root = document.documentElement;
  if (root.scrollWidth > root.clientWidth) {
    wrong.push(`the page is ${root.scrollWidth} px wide in a window of ${root.clientWidth}`);
  }
  for (const name of document.querySelectorAll(".hull b:not(.cut), .hull em")) {
    const hull = name.closest(".hull").getBoundingClientRect();
    const box = name.getBoundingClientRect();
    if (name.scrollWidth > name.clientWidth || box.top < hull.top || box.right > hull.right) {
      wrong.push(`the hull's word "${name.textContent}" is cut, or stands out of the hull`);
    }
  }
  return wrong;
}"""


@pytest.mark.parametrize("size", WIDTHS)
def test_each_state_of_the_drawing_holds_its_marks_to_one_line_and_its_figures_to_one_edge(
    browser: Browser, disk_served: Served, size: tuple[int, int]
) -> None:
    root, _ = disk_served
    for state, (pressed, open_now, shows) in {"at rest": ([], "", []), **STATES}.items():
        where = f"with {state} at {size}"
        opened = Opened(browser, f"{root}disk/", size, "dark")
        try:
            opened.first(drawn)
            page = opened.page
            page.evaluate("() => document.fonts.ready")
            for named in pressed:
                the_row(page, named).locator("> .line").click()
            if open_now:
                expect(the_row(page, open_now), f"{open_now} isn't open {where}").to_have_attribute(
                    "aria-expanded", "true"
                )
                the_cursor_is_on(page, open_now, f"the cursor isn't on what was pressed {where}")
            for words in shows:
                expect(
                    page.locator("#outline").get_by_text(words, exact=True).first,
                    f"{where} the page doesn't show {words}",
                ).to_be_visible()
            wrong = page.evaluate(LAID)
            assert wrong == [], f"{where}: {wrong}"
        finally:
            opened.close()


def test_the_hold_opens_on_the_whole_disk_to_one_scale_named_where_names_fit(
    disk_opened: Opened,
) -> None:
    page = disk_opened.page
    inside = opened_to(page, HOLD)
    crates = inside.locator(".hull .crate")
    expect(crates, "the hull didn't stow a crate for each row holding anything").to_have_count(21)
    expect(inside.locator(NAMED), "the crates named weren't those a name fits").to_have_text(
        [
            "the yard's git store",
            "swap files",
            "rest of home",
            "Nix store",
            "cargo's builds",
            "caches",
        ]
    )
    expect(inside.locator(".hull em"), "your line wasn't said on the hull").to_have_text(
        "your line, 70%"
    )
    expect(inside.locator(".hull"), "the hull is read out, and the rows say it").to_have_attribute(
        "aria-hidden", "true"
    )
    # Every crate to one scale: its share of the hull's area is its share of the disk, so
    # together they fill the hull as far as the disk is full, and none stands over that.
    filled, top = page.evaluate(
        """() => {
          const hull = document.querySelector(".hull").getBoundingClientRect();
          const boxes = [...document.querySelectorAll(".hull .crate")].map((crate) =>
            crate.getBoundingClientRect());
          const area = boxes.reduce((sum, box) => sum + box.width * box.height, 0);
          const top = Math.min(...boxes.map((box) => box.top));
          return [area / (hull.width * hull.height), (hull.bottom - top) / hull.height];
        }"""
    )
    assert abs(filled - 0.692) < NEAR, f"the crates fill {filled:.3f} of the hull, not 0.692"
    assert abs(top - 0.692) < NEAR, f"the cargo stands {top:.3f} up the hull, not 0.692"
    expect(a_line(inside, "Open").locator(".num"), "what is open was missaid").to_have_text(
        "293.5 GiB"
    )
    expect(a_line(inside, "To your line").locator(".num"), "the line was missaid").to_have_text(
        "7.6 GiB"
    )
    said = facts(inside)
    # A minute ago and three hours ago are yesterday's for a while after midnight.
    a_moment = re.compile(r"^(yesterday, )?\d\d:\d\d$")
    assert a_moment.match(said["disk read"]), f"the disk was read {said['disk read']}"
    assert a_moment.match(said["classes counted"]), f"its classes were counted {said}"
    assert said["the disk"] == "952.9 GiB", f"the disk's whole size was missaid: {said}"
    budget = "233.0 GiB, over by 426.4 GiB"
    assert said["the guard's budget"] == budget, f"the guard's budget was missaid: {said}"
    expect(
        inside.locator(".facts .past"), "what the disk is past the guard's budget by wasn't apart"
    ).to_have_text("over by 426.4 GiB")
    expect(
        inside.locator(".fact").filter(has_text="guard's budget"),
        "since when the disk has been past that budget wasn't said",
    ).to_have_text(
        "Past the guard's budget on each of the 30 days the disk's use is kept for, "
        "the oldest 11 Nov UTC."
    )
    assert said["data stored"] == "608.1 GiB", f"the disk's own lines were missaid: {said}"
    expect(inside.locator(".ways a"), "the hold's way out wasn't to your machines").to_have_text(
        "your machines m"
    )
    expect(inside.locator(".ways a"), "the way out led elsewhere").to_have_attribute(
        "href", "../system/"
    )


def test_a_class_opens_on_its_meter_its_folders_as_bars_and_its_facts_and_the_store_on_its_roots(
    disk_opened: Opened, day: Record
) -> None:
    page = disk_opened.page
    home = opened_to(page, HOME)
    expect(a_line(home, "Past its line").locator(".num"), "how far past was missaid").to_have_text(
        "by 79.2 GiB"
    )
    expect(
        a_line(home, "Past its line").locator("svg.meter .over"), "what is past wasn't gold"
    ).to_have_count(1)
    assert facts(home)["may hold"] == "12.0 GiB", f"what it may hold was missaid: {facts(home)}"
    # The daemon tells no folder's name, so a folder is a bar and a size, and no word more.
    trees = opened_to(page, "class:the yard's trees")
    expect(home, "opening a row left the one beside it open").to_have_count(0)
    folders = a_line(trees, "Largest folder")
    expect(folders.locator(".num"), "the largest folder's size was missaid").to_have_text("1.3 GiB")
    expect(folders.locator("svg.strip rect"), "its folders weren't a bar each").to_have_count(11)
    expect(
        folders.locator("svg.strip rect.gold"), "the folder past its line wasn't gold"
    ).to_have_count(1)
    expect(folders.locator(".says"), "the folders were said by more than their count").to_have_text(
        "of 11, one past its line"
    )
    unfolded(page)
    store = opened_to(page, NIX)
    # Which kinds there are, by what names and in what order, is inside.test.ts's to hold:
    # here, that the page draws a line for what no root keeps and one for each kind told.
    kinds = store.locator("> .kid .what")
    kept = day["store"]
    assert isinstance(kept, dict), "the day's store is an object"
    told = len(kept["kinds"])
    expect(kinds, "the kinds of root weren't each a line").to_have_count(1 + told)
    expect(kinds.first, "what no root keeps wasn't said first").to_have_text("No root keeps")
    expect(
        store.locator("> .kid.worth"), "a line of the store was gold with no line told for it"
    ).to_have_count(0)
    frees = facts(store)["a collection frees"]
    assert frees == "9.8 GiB at most", f"the store's facts: {facts(store)}"
    drive = opened_to(page, DRIVE)
    days = a_line(drive, "Written a day")
    expect(days.locator("svg.strip rect"), "the drive's days weren't a bar each").to_have_count(10)
    expect(days.locator("svg.strip rect.hollow"), "the day still open wasn't hollow").to_have_count(
        1
    )
    expect(a_line(drive, "Swapped out").locator(".num"), "what was swapped").to_have_text(
        "111.8 GiB"
    )


def test_the_nix_store_past_its_line_opens_on_its_line_and_then_on_what_keeps_it(
    disk_opened: Opened, accounting_daemon: StandIn, day: Record
) -> None:
    page = disk_opened.page
    # The store allowed less than it holds: 60 GiB against its 67.7.
    budgets = with_budget(day, "Nix store", {"budget_bytes": 60 * GIB})
    accounting_daemon.tell("disk-account", changed=[{"key": day["key"], "budgets": budgets}])
    expect(
        the_row(page, NIX).locator("> .line .asks"), "the store past its line didn't say so"
    ).to_have_text("over by 7.7", timeout=PACE_MS)
    store = opened_to(page, NIX)
    labels = store.locator("> .kid .what")
    expect(labels.first, "the store past its line opened on other than its line").to_have_text(
        "Past its line"
    )
    expect(labels.nth(1), "what keeps the store didn't follow its line").to_have_text(
        "No root keeps"
    )
    past = a_line(store, "Past its line")
    expect(past.locator(".num"), "how far past wasn't said").to_have_text("by 7.7 GiB")
    expect(past.locator("svg.meter .over"), "what is past wasn't gold").to_have_count(1)
    expect(store.locator("> .kid.worth"), "more than its line was gold").to_have_count(1)
    said = facts(store)
    assert list(said)[:2] == ["may hold", "unpacked"], f"the store's facts are {said}"
    assert said["may hold"] == "60.0 GiB", f"what the store may hold was missaid: {said}"
    for size in (SIZES[-1], SIZES[0], NARROWEST):
        page.set_viewport_size({"width": size[0], "height": size[1]})
        wrong = page.evaluate(LAID)
        assert wrong == [], f"with the store past its line opened at {size}: {wrong}"


# The most bars a strip of folders draws, and the least width one is drawn at in pixels: a
# bar is 3.4 wide where its strip stands at its own size.
BARS_MOST, BAR_LEAST = 30, 3
# How the strip of a class's folders is drawn: how many bars, the narrowest of them in
# pixels, and how far its right edge stands past the outline's, where under nothing.
STRIP = """() => {
  const strip = document.querySelector("#outline .kid svg.strip");
  const bars = [...strip.querySelectorAll("rect")].map((bar) => bar.getBoundingClientRect().width);
  const past = strip.getBoundingClientRect().right -
    document.querySelector("#outline").getBoundingClientRect().right;
  return [bars.length, Math.min(...bars), past];
}"""


def test_a_class_of_hundreds_of_folders_draws_its_largest_as_bars_no_thinner_at_any_width(
    disk_opened: Opened, accounting_daemon: StandIn, day: Record
) -> None:
    page = disk_opened.page
    # Three hundred folders, as a class of work trees can come to hold.
    folders = [{"own_bytes": (300 - at) << 20, "shared_bytes": 0} for at in range(300)]
    classes = with_class(day, "checkouts", {"items": folders})
    accounting_daemon.tell("disk-account", changed=[{"key": day["key"], "classes": classes}])
    unfolded(page)
    checkouts = opened_to(page, "class:checkouts")
    line = a_line(checkouts, "Largest folder")
    expect(line.locator(".says"), "the folders not drawn weren't said").to_have_text(
        "the 30 largest of 300, and 270 more holding 35.7 GiB", timeout=PACE_MS
    )
    expect(line.locator(".num"), "the largest folder's size was missaid").to_have_text("300.0 MiB")
    for size in (SIZES[-1], SIZES[0], NARROWEST):
        page.set_viewport_size({"width": size[0], "height": size[1]})
        bars, thinnest, past = page.evaluate(STRIP)
        assert bars == BARS_MOST, f"the strip draws {bars} bars at {size}, not its thirty"
        assert thinnest > BAR_LEAST, f"a bar is {thinnest:.2f} px wide at {size}: it was shrunk"
        assert past <= 0, f"the strip ends {past:.1f} px past the outline at {size}"
        wrong = page.evaluate(LAID)
        assert wrong == [], f"with a class of 300 folders opened at {size}: {wrong}"


def test_the_fold_opens_its_rows_at_its_own_level_and_the_second_fold_the_rest(
    disk_opened: Opened,
) -> None:
    page = disk_opened.page
    unfolded(page)
    expect(page.locator(ROW), "the fold didn't list nine rows and the second fold").to_have_count(
        ROWS + LISTED + 1
    )
    resting = page.locator(f"{ROW}.resting")
    expect(resting.first.locator(".name"), "the largest wasn't first").to_have_text("swap files")
    levels = page.locator(ROW).evaluate_all(
        "rows => [...new Set(rows.map((row) => row.getAttribute('aria-level')))]"
    )
    assert levels == ["1"], f"the fold's rows stand at levels {levels}, not the fold's own"
    lefts = page.locator(f"{ROW} > .line .name").evaluate_all(
        "names => [...new Set(names.map((name) => Math.round(name.getBoundingClientRect().left)))]"
    )
    assert len(lefts) == 1, f"the names start at {lefts}: the fold's rows are set in"
    expect(the_row(page, MORE), "the second fold missaid the rest").to_have_text(
        "and 8 more, each under 4 GiB"
    )
    the_row(page, MORE).locator("> .line").click()
    expect(page.locator(ROW), "the second fold didn't give way to its rows").to_have_count(
        ROWS + WITHIN
    )
    the_cursor_is_on(page, "class:the yard's tools", "the cursor didn't go to the first row shown")
    # The fold shut takes them all back, the rest with it.
    the_row(page, FOLD).locator("> .line").click()
    expect(page.locator(ROW), "the fold shut left rows behind").to_have_count(ROWS)
    unfolded(page)
    expect(page.locator(ROW), "the fold opened again kept the rest unfolded").to_have_count(
        ROWS + LISTED + 1
    )


def test_the_fold_shut_takes_an_open_row_inside_it_and_leaves_the_stores_own_row_open(
    disk_opened: Opened, accounting_daemon: StandIn, day: Record
) -> None:
    page = disk_opened.page
    groups = page.locator(f"{ROW} [role=group]")
    # A row inside the fold, opened, goes with the fold: nothing is open unseen, and the
    # cursor stands on the fold that was pressed.
    unfolded(page)
    opened_to(page, CACHES)
    the_row(page, FOLD).locator("> .line").click()
    expect(page.locator(ROW), "the fold shut left rows behind").to_have_count(ROWS)
    expect(groups, "a row the fold took away was left open").to_have_count(0)
    the_cursor_is_on(page, FOLD, "the cursor didn't stay on the fold pressed")
    expect(page.locator("#outline"), "the outline still says a row is open").not_to_have_class(
        re.compile(r"\bhas-open\b")
    )
    unfolded(page)
    expect(groups, "the fold opened again with a row open inside it").to_have_count(0)
    # A day with no class named for the Nix store: what keeps it is a row of its own, after
    # the fold and never behind it, so it stays open as the fold shuts.
    classes = [each for each in listed(day, "classes") if each["name"] != "Nix store"]
    accounting_daemon.tell("disk-account", changed=[{"key": day["key"], "classes": classes}])
    expect(the_row(page, STORE), "the store wasn't a row of its own").to_be_visible(timeout=PACE_MS)
    store = opened_to(page, STORE)
    the_row(page, FOLD).locator("> .line").click()
    expect(the_row(page, FOLD), "a press on the open fold didn't shut it").to_have_attribute(
        "aria-expanded", "false"
    )
    expect(store, "the fold shut a row that stands outside it").to_be_visible()
    expect(a_line(store, "No root keeps"), "the store's row lost what it opens on").to_be_visible()


def test_minus_steps_out_and_with_nothing_open_goes_up_to_your_sites(disk_opened: Opened) -> None:
    """Minus shuts the open row and stays; pressed again it follows the way home."""
    page = disk_opened.page
    the_cursor_is_on(page, HOLD, "the cursor didn't open on the first row")
    page.keyboard.press("Enter")
    goes_up_on_minus(page, ['[role="treeitem"][aria-expanded="true"]'])


def test_minus_goes_up_to_your_sites_where_no_disk_is_drawn(
    browser: Browser, tmp_path: Path
) -> None:
    """With no daemon heard and no outline to step through, minus still follows the way home."""
    with unheard_at(browser, tmp_path, tmp_path / "absent.sock", SIZES[-1]) as (opened, _):
        goes_up_on_minus(opened.page, [])


def test_the_keys_step_the_cursor_through_every_row_and_open_shut_and_step_out(
    disk_opened: Opened,
) -> None:
    page = disk_opened.page
    the_cursor_is_on(page, HOLD, "the cursor didn't open on the first row")
    page.keyboard.press("j")
    the_cursor_is_on(page, HOME, "j didn't step to the next row")
    page.keyboard.press("ArrowDown")
    the_cursor_is_on(page, "class:cargo's builds", "the down arrow didn't step on")
    page.keyboard.press("k")
    the_cursor_is_on(page, HOME, "k didn't step back")
    page.keyboard.press("G")
    the_cursor_is_on(page, DRIVE, "G didn't go to the last row")
    page.keyboard.press("j")
    the_cursor_is_on(page, DRIVE, "j stepped past the last row")
    page.keyboard.press("g")
    the_cursor_is_on(page, HOLD, "g didn't go to the first row")
    page.keyboard.press("k")
    the_cursor_is_on(page, HOLD, "k stepped past the first row")
    # a goes to the next row past a line, the first again after the last.
    past = [HOME, "class:cargo's builds", "class:the yard's git store", "class:quests' scratch"]
    for named in [*past, "class:the yard's trees", HOME]:
        page.keyboard.press("a")
        the_cursor_is_on(page, named, "a didn't go to the next row past a line")
    # Return opens the row in place and shuts it again; the right arrow only opens.
    page.keyboard.press("Enter")
    expect(
        the_row(page, HOME).locator("> [role=group]"), "Return didn't open the row"
    ).to_be_visible()
    expect(page.locator("#outline"), "the outline didn't say a row is open").to_have_class(
        re.compile(r"\bhas-open\b")
    )
    page.keyboard.press("Enter")
    no_row_is_open(page, "Return didn't shut the row")
    page.keyboard.press("ArrowRight")
    page.keyboard.press("ArrowRight")
    expect(
        the_row(page, HOME).locator("> [role=group]"), "the right arrow shut the row"
    ).to_be_visible()
    # Each of the three keys that step out shuts what is open, the cursor on it.
    for key in ("-", "ArrowLeft", "Escape"):
        page.keyboard.press(key)
        no_row_is_open(page, f"{key} didn't step out")
        the_cursor_is_on(page, HOME, f"{key} moved the cursor off the row it shut")
        page.keyboard.press("Enter")
    # A fold opens by Return to rows the keys then step through, in the order drawn.
    page.keyboard.press("G")
    page.keyboard.press("k")
    the_cursor_is_on(page, FOLD, "k from the drive didn't reach the fold")
    page.keyboard.press("Enter")
    expect(page.locator(ROW), "Return didn't unfold the fold").to_have_count(ROWS + LISTED + 1)
    page.keyboard.press("j")
    the_cursor_is_on(page, "class:swap files", "j from the fold didn't reach its first row")
    # m follows the hold's way out, once the hold is the one open.
    page.keyboard.press("g")
    page.keyboard.press("Enter")
    disk_opened.expecting("the server responded with a status of 404")
    page.keyboard.press("m")
    expect(page, "m didn't follow the hold's way out to the machines").to_have_url(
        re.compile(r"/system/$")
    )


def test_the_keys_answer_from_the_outline_and_the_list_of_keys_opens_and_shuts(
    disk_opened: Opened,
) -> None:
    page = disk_opened.page
    # Tab reaches the outline once, after the head's two ways out, and the keys answer there.
    for _ in range(4):
        page.keyboard.press("Tab")
    expect(page.locator("#outline"), "Tab didn't reach the outline fourth").to_be_focused()
    marked = page.locator("#outline").get_attribute("aria-activedescendant")
    assert marked == the_row(page, HOLD).get_attribute("id"), (
        "the outline doesn't say where the cursor is"
    )
    page.keyboard.press("j")
    the_cursor_is_on(page, HOME, "j didn't step the cursor from the outline")
    page.keyboard.press("?")
    expect(page.locator("#keys"), "? didn't show the list of keys").to_be_visible()
    page.keyboard.press("x")
    expect(page.locator("#keys"), "a key the page doesn't answer put the list away").to_be_visible()
    page.keyboard.press("Escape")
    expect(page.locator("#keys"), "Escape left the list of keys up").to_be_hidden()
    expect(page.locator(f"{ROW} [role=group]"), "Escape on the list opened a row").to_have_count(0)
    the_cursor_is_on(page, HOME, "Escape on the list moved the cursor")
    page.locator(".page-head .way-keys").click()
    expect(page.locator("#keys"), "a press on Keys didn't show the list").to_be_visible()
    page.keyboard.press("?")
    expect(page.locator("#keys"), "? didn't put the list away again").to_be_hidden()


def test_j_k_a_g_or_capital_g_pressed_with_the_list_of_keys_up_does_what_it_does_alone(
    disk_opened: Opened,
) -> None:
    page = disk_opened.page
    keys = page.locator("#keys")
    page.locator("#outline").focus()

    def pressed(key: str, on: str) -> None:
        page.keyboard.press("?")
        expect(keys, "? didn't show the list of keys").to_be_visible()
        page.keyboard.press(key)
        expect(keys, f"{key} left the list of keys up").to_be_hidden()
        the_cursor_is_on(page, on, f"{key} under the list didn't do what it does alone")
        expect(page.locator("#outline"), f"{key} left the keys nowhere").to_be_focused()

    pressed("j", HOME)
    pressed("G", DRIVE)
    pressed("k", FOLD)
    pressed("g", HOLD)
    pressed("a", HOME)


def middle_of(drawn_part: Locator) -> tuple[float, float]:
    """Give the middle of `drawn_part`, in the window."""
    box = drawn_part.bounding_box()
    assert box is not None, "the part asked of isn't drawn"
    return box["x"] + box["width"] / 2, box["y"] + box["height"] / 2


def test_a_pointer_gives_the_cursor_as_a_key_does_and_changes_nothing_else(
    disk_opened: Opened,
) -> None:
    page = disk_opened.page
    the_cursor_is_on(page, HOLD, "the cursor didn't open on the first row")
    before = page.locator("#outline").inner_html()
    line = the_row(page, DRIVE).locator("> .line")
    page.mouse.move(*middle_of(line))
    the_cursor_is_on(page, DRIVE, "a pointer moved onto a row didn't give it the cursor")
    paints = line.evaluate(
        """(line) => {
          const style = getComputedStyle(line);
          return [style.backgroundColor, style.boxShadow, style.borderTopWidth, style.outlineStyle];
        }"""
    )
    assert paints == [page.evaluate(CLEAR), "none", "0px", "none"], f"hover paints {paints}"
    # The cursor is no part of the outline's markup, so moving it draws nothing: only the
    # marks of where it is moved.
    after = page.locator("#outline").inner_html()
    plain = re.compile(r' (id="row-\d+"|aria-selected="(true|false)"|class="[^"]*")')
    assert plain.sub("", after) == plain.sub("", before), "a pointer's move drew the outline again"
    page.mouse.click(*middle_of(line))
    expect(
        the_row(page, DRIVE).locator("> [role=group]"), "a press didn't open the row"
    ).to_be_visible()
    expect(page.locator("#outline"), "a press left the keys off the outline").to_be_focused()
    page.mouse.click(*middle_of(line))
    no_row_is_open(page, "a second press didn't shut it")


# How strongly each row is drawn, by the name it's known by: its drawing's opacity, and
# whether its phrase stands in the quiet role, said as the colour its words are set in.
STRENGTHS = """() => {
  const quiet = getComputedStyle(document.querySelector("#outline .when")).color;
  return Object.fromEntries(
    [...document.querySelectorAll("#outline [role=treeitem]")].map((row) => [
      row.dataset.id,
      [
        getComputedStyle(row.querySelector(":scope > .line > .sap")).opacity,
        getComputedStyle(row.querySelector(":scope > .line > :is(.says, .rest)")).color === quiet,
        getComputedStyle(row.querySelector(":scope > .line")).opacity,
      ],
    ]),
  );
}"""


def test_once_a_row_is_open_every_other_steps_back_its_words_still_read(
    disk_opened: Opened,
) -> None:
    page = disk_opened.page
    whole = page.evaluate(STRENGTHS)
    assert all(drawing == "1" and not quiet for drawing, quiet, _ in whole.values()), (
        f"a row stood back with nothing open: {whole}"
    )
    opened_to(page, HOME)
    page.wait_for_function(
        """() => document.getAnimations().every((each) => each.playState === "finished")"""
    )
    stepped: dict[str, list[object]] = page.evaluate(STRENGTHS)
    assert stepped[HOME][:2] == ["1", False], f"the open row stepped back: {stepped[HOME]}"
    for named, (drawing, quiet, line) in stepped.items():
        if named != HOME:
            assert (drawing, quiet) == ("0.45", True), (
                f"{named} didn't step back beside an open row: its drawing at {drawing}, its "
                f"words quiet {quiet}"
            )
        # A word faded by opacity falls under the contrast every word here keeps.
        assert line == "1", f"the words of {named} are faded by opacity, to {line}"
    # A fold holds nothing, so opening it sends nothing back.
    page.keyboard.press("Escape")
    unfolded(page)
    page.wait_for_function(
        """() => document.getAnimations().every((each) => each.playState === "finished")"""
    )
    apart = page.evaluate(STRENGTHS)
    # The second fold's words are quiet wherever they stand, so it is left out.
    del apart[MORE]
    assert all(drawing == "1" and not quiet for drawing, quiet, _ in apart.values()), (
        f"a row stood back beside an opened fold: {apart}"
    )


# Holds each travel the page's script starts from now on at its middle, until TRAVEL_LET_GO
# ends them all and lets later ones run: a travel held there neither ends by itself nor
# leaves what it moves where it started, whatever the machine's pace.
TRAVEL_HELD_HALFWAY = """() => {
  const animate = Element.prototype.animate;
  const held = [];
  globalThis.letGo = () => {
    Element.prototype.animate = animate;
    for (const going of held) {
      going.finish();
    }
  };
  Element.prototype.animate = function (...given) {
    const going = animate.apply(this, given);
    going.pause();
    going.currentTime = Number(going.effect.getComputedTiming().duration) / 2;
    held.push(going);
    return going;
  };
}"""
TRAVEL_LET_GO = "() => globalThis.letGo()"
# Whether a row is still open once two frames have been drawn.
OPEN_TWO_FRAMES_ON = """() => new Promise((seen) => {
  requestAnimationFrame(() => requestAnimationFrame(() => {
    seen(document.querySelector("#outline [role=group]") !== null);
  }));
})"""


def test_with_less_motion_asked_for_nothing_travels_or_fades(disk_opened: Opened) -> None:
    """With reduced motion every duration is 0 s, and an opening and a shutting come at once."""
    page = disk_opened.page
    home = the_row(page, HOME).locator("> [role=group]")
    page.evaluate(TRAVELS_COUNTED)
    # With motion allowed the sprig comes in and an opening travels, so each is seen to stop.
    page.keyboard.press("j")
    moving = page.evaluate(MOVING)
    assert moving != [], "nothing on the page takes time with motion allowed, proving nothing"
    page.keyboard.press("Enter")
    expect(home, "Return didn't open the row").to_be_visible()
    travelled = page.evaluate(TRAVELLED)
    assert travelled > 0, "an opening travelled nowhere with motion allowed, proving nothing"
    # A shutting travels too, from the row's whole height once its opening has ended. Its
    # travel is held halfway, so however slow the machine, the row is still open two frames
    # on, and shut only once its travel ends: a drawing that came between, as one on each
    # change of the outline's height did, would take it at once.
    page.evaluate("() => Promise.all(document.getAnimations().map((each) => each.finished))")
    page.evaluate(TRAVEL_HELD_HALFWAY)
    page.keyboard.press("-")
    still_open = page.evaluate(OPEN_TWO_FRAMES_ON)
    assert still_open, (
        "with motion allowed a shutting row went before its travel ended, so the read under "
        "less motion proves nothing"
    )
    page.evaluate(TRAVEL_LET_GO)
    expect(home, "stepping out didn't shut the row").to_have_count(0, timeout=PACE_MS)
    page.emulate_media(reduced_motion="reduce")
    page.evaluate("() => { globalThis.travelled = 0; }")
    page.keyboard.press("k")
    page.keyboard.press("j")
    page.keyboard.press("Enter")
    expect(home, "Return didn't open the row with less motion").to_be_visible()
    moving = page.evaluate(MOVING)
    assert moving == [], f"with less motion these still take time: {moving}"
    page.keyboard.press("-")
    # Read in the same turn as the key: a shutting that folded away would still be open.
    shut = page.evaluate("() => document.querySelector('#outline [role=group]') === null")
    assert shut, "with less motion a shutting row took its time"
    travelled = page.evaluate(TRAVELLED)
    assert travelled == 0, f"with less motion an opening and a shutting ran {travelled} animations"


def test_the_disks_use_moves_as_the_daemon_reads_it_and_nothing_under_the_reader_does(
    disk_opened: Opened, accounting_daemon: StandIn, day: Record
) -> None:
    page = disk_opened.page
    the_hold_says(page, SAID, "the page missaid the day's disk")
    # The reader unfolds the rows inside their lines and opens one past its own, and stays.
    unfolded(page)
    home = opened_to(page, HOME)
    # Fourteen GiB written since the count: the disk reads fuller, and no class has it yet.
    accounting_daemon.tell("disk-account", changed=[since(day, 14 * GIB)])
    the_hold_says(page, "70.7% full · 6.4 GiB past your line", "the disk's new use wasn't heard")
    expect(
        the_row(page, HOLD).locator("> .line .asks"), "a disk past your line didn't say so in gold"
    ).to_have_text("6.4 GiB past your line")
    expect(
        the_row(page, HOLD).locator("> .line .when"), "the hold's figure didn't move"
    ).to_have_text("673.4 GiB")
    expect(home, "a reading shut the reader's row").to_be_visible()
    expect(the_row(page, FOLD), "a reading folded the rows away").to_have_attribute(
        "aria-expanded", "true"
    )
    the_cursor_is_on(page, HOME, "a reading took the cursor off the reader's row")
    expect(
        the_row(page, "uncounted").locator("> .line .when"),
        "what was written wasn't said as uncounted",
    ).to_have_text("14.0 GiB")
    expect(
        the_row(page, "own").locator("> .line .when"),
        "what was written was booked to the filesystem",
    ).to_have_text("51.3 GiB")
    hold = opened_to(page, HOLD)
    expect(a_line(hold, "Past your line").locator(".num"), "how far past wasn't said").to_have_text(
        "by 6.4 GiB"
    )
    expect(hold.get_by_text("Gone since the count"), "something was said as gone").to_have_count(0)
    expect(hold.locator(".hull em"), "the line's words stand on the cargo").to_have_count(0)


def test_what_is_cleared_by_day_is_said_as_gone_since_the_count_with_the_cargo_under_the_water(
    disk_opened: Opened, accounting_daemon: StandIn, day: Record
) -> None:
    page = disk_opened.page
    the_hold_says(page, SAID, "the page missaid the day's disk")
    # A hundred GiB cleared since the count: the disk reads emptier, the classes as counted.
    accounting_daemon.tell("disk-account", changed=[since(day, -100 * GIB)])
    the_hold_says(page, "58.7% full · 107.6 GiB under your line", "the disk's new use wasn't heard")
    expect(
        the_row(page, HOME).locator("> .line .when"), "a class moved with no count"
    ).to_have_text("91.2 GiB")
    hold = opened_to(page, HOLD)
    gone = a_line(hold, "Gone since the count")
    expect(gone.locator(".num"), "the hold didn't say how much has gone").to_have_text("100.0 GiB")
    expect(gone.locator(".says"), "the hold didn't say why the rows still hold it").to_have_text(
        "the rows still hold it, until the next count"
    )
    expect(a_line(hold, "Open").locator(".num"), "what is open wasn't said").to_have_text(
        "393.5 GiB"
    )
    # The crates are as counted and the water as read now, so each is drawn that much
    # smaller: the cargo stands at the water and never over it.
    top = page.evaluate(
        """() => {
          const hull = document.querySelector(".hull").getBoundingClientRect();
          const tops = [...document.querySelectorAll(".hull .crate")].map((crate) =>
            crate.getBoundingClientRect().top);
          return (hull.bottom - Math.min(...tops)) / hull.height;
        }"""
    )
    assert abs(top - 0.587) < NEAR, f"the cargo stands {top:.3f} up the hull, not at the water"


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
            the_row(page, HOLD).locator("> .line").click()
            hold = the_row(page, HOLD).locator("> [role=group]")
            expect(hold, "a press on the hold didn't open it").to_be_visible()
            # The opening row grows before anything is counted as a shift of the clock's.
            page.evaluate(
                "() => Promise.all(document.getAnimations().map((each) => each.finished))"
            )
            said = facts(hold)
            assert (said["disk read"], said["classes counted"]) == ("14:04", "06:32"), (
                f"the hold missaid the day's moments: {said}"
            )
            page.evaluate(SHIFT_WATCHED)
            # Past midnight, with the daemon telling nothing: only the clock moved.
            page.clock.fast_forward("10:00:00")
            expect(
                hold.locator(".facts dd").first, "a reading from before midnight read as today's"
            ).to_have_text("yesterday, 14:04")
            assert facts(hold)["classes counted"] == "yesterday, 06:32", facts(hold)
            # Past the next, when the count has missed a night.
            page.clock.fast_forward("24:00:00")
            expect(
                hold.locator(".facts dd").nth(1), "a count never turned old without a new record"
            ).to_have_text("10 Dec, 06:32, two nights ago")
            assert facts(hold)["disk read"] == "10 Dec, 14:04", facts(hold)
            the_hold_says(page, SAID, "the clock's move changed what the hold says")
            the_cursor_is_on(page, HOLD, "the clock's move took the cursor")
            shifted = page.evaluate(SHIFTED)
            assert shifted == [], f"saying the moments again at {size} shifted the page {shifted}"
        finally:
            opened.close()


def test_a_count_that_missed_a_night_is_said_under_the_outline_at_rest_until_a_fresh_one(
    disk_opened: Opened, accounting_daemon: StandIn, day: Record
) -> None:
    page = disk_opened.page
    caveat = page.locator("#caveat")
    expect(caveat, "a count three hours old was said as old").to_be_hidden()
    # The guard's count broke three nights ago, and the disk is still read each minute.
    now = int(time.time())
    accounting_daemon.tell(
        "disk-account", changed=[{"key": day["key"], "counted_at": now - 3 * 86_400}]
    )
    expect(caveat, "an old count passed for now with the hold shut").to_have_text(
        "Classes counted three nights ago.", timeout=PACE_MS
    )
    expect(page.locator(f"{ROW} [role=group]"), "a row opened unasked").to_have_count(0)
    the_hold_says(page, SAID, "the count's age changed what the hold says")
    # The guard counts again: nothing is left to say.
    accounting_daemon.tell("disk-account", changed=[{"key": day["key"], "counted_at": now - 60}])
    expect(caveat, "a fresh count was still said as old").to_be_hidden(timeout=PACE_MS)


def test_a_reading_that_regroups_the_rows_keeps_the_readers_row_open_and_under_the_cursor(
    disk_opened: Opened, accounting_daemon: StandIn, day: Record
) -> None:
    page = disk_opened.page
    the_hold_says(page, SAID, "the page missaid the day's disk")
    budgets = listed(day, "budgets")
    # The reader unfolds the rows inside their lines and opens one of them.
    unfolded(page)
    caches = opened_to(page, CACHES)
    the_cursor_is_on(page, CACHES, "a press didn't take the cursor to its row")
    # What the machine holds the disk to won't read for a moment, as while it switches:
    # every class goes behind another fold, which the reader never opened.
    accounting_daemon.tell(
        "disk-account", changed=[{"key": day["key"], "budgets": None, "budgets_unread": True}]
    )
    the_hold_says(page, "69.2% full · held to no line", "unread budgets weren't heard")
    expect(caches, "a reading folded the reader's open row away").to_be_visible()
    expect(the_row(page, UNHELD), "the fold the row went behind stayed shut").to_have_attribute(
        "aria-expanded", "true"
    )
    the_cursor_is_on(page, CACHES, "a reading took the cursor off the reader's row")
    # The lines read again: the row is back behind the fold the reader opened, still open.
    accounting_daemon.tell(
        "disk-account", changed=[{"key": day["key"], "budgets": budgets, "budgets_unread": False}]
    )
    the_hold_says(page, SAID, "the budgets read again weren't heard")
    expect(caches, "the lines read again shut the reader's row").to_be_visible()
    the_cursor_is_on(page, CACHES, "the lines read again took the cursor off the reader's row")
    wrong = page.evaluate(LAID)
    assert wrong == [], f"after the rows regrouped twice: {wrong}"


def test_classes_held_to_no_line_are_never_said_as_within_one(
    disk_opened: Opened, accounting_daemon: StandIn, day: Record
) -> None:
    page = disk_opened.page
    names = page.locator(f"{ROW} > .line .name")
    # The stand-in mends the day it holds as it is told, so what the day held is read first.
    budgets = [held for held in listed(day, "budgets") if held["class"] not in CACHES_AND_CHECKOUTS]
    # What the machine holds the disk to won't read, so no class can be judged: every row
    # of them stands behind a fold that says so, and none is said as within a line or as
    # held to none, since each is held to one the page couldn't read.
    accounting_daemon.tell(
        "disk-account", changed=[{"key": day["key"], "budgets": None, "budgets_unread": True}]
    )
    the_hold_says(page, "69.2% full · held to no line", "unread budgets weren't heard")
    expect(names, "rows judged against no line were said as within theirs").to_have_text(
        ["The hold", "Not judged", "The drive"]
    )
    expect(
        the_row(page, UNHELD).locator("> .line .says"), "the fold missaid what it stands for"
    ).to_have_text("19 classes, the largest the yard's git store")
    expect(page.locator(f"{ROW} .asks"), "a row judged against no line is gold").to_have_count(0)
    unfolded(page, UNHELD)
    listed_rows = page.locator(f"{ROW}.cargo.resting")
    expect(listed_rows, "the fold didn't list nine of its rows").to_have_count(LISTED)
    # A class is held to a line the page couldn't read; a line beside the classes has none.
    classes = page.locator(f'{ROW}.cargo.resting[data-id^="class:"]')
    assert classes.count() > 0, "the fold listed no class"
    expect(
        classes.locator("> .line .says"), "a class whose line went unread was said to have none"
    ).to_have_text(["not judged"] * classes.count())
    beside = page.locator(f'{ROW}.cargo.resting:not([data-id^="class:"])')
    expect(
        beside.locator("> .line .says"), "a line beside the classes was said as not judged"
    ).to_have_text(["no line set"] * beside.count())
    # A small crate's box is its line, so a row with no line draws its cargo and no box.
    expect(
        listed_rows.locator(".small .edge"), "a row held to no line drew a line's box"
    ).to_have_count(0)
    expect(the_row(page, UNHELD_MORE), "its second fold missaid the rest").to_have_text(
        "and 13 more, each under 19 GiB"
    )
    wrong = page.evaluate(LAID)
    assert wrong == [], f"with no class held to a line: {wrong}"
    # The config mended, with two classes it sets no line for: those two are no rows of the
    # fold of those within their lines, which counts the classes held to one and no other.
    accounting_daemon.tell(
        "disk-account", changed=[{"key": day["key"], "budgets": budgets, "budgets_unread": False}]
    )
    the_hold_says(page, SAID, "the budgets read again weren't heard")
    expect(names, "two classes held to no line didn't stand as rows over the fold").to_have_text(
        [
            "The hold",
            "rest of home",
            "cargo's builds",
            "the yard's git store",
            "quests' scratch",
            "the yard's trees",
            "caches",
            "checkouts",
            "Within their lines",
            "The drive",
        ]
    )
    expect(
        the_row(page, FOLD).locator("> .line .says"), "the fold counted a class held to no line"
    ).to_have_text("12 classes, the largest swap files")
    for named in ("class:caches", "class:checkouts"):
        expect(
            the_row(page, named).locator("> .line .says"), f"{named} was said as within a line"
        ).to_have_text("no line set")
    wrong = page.evaluate(LAID)
    assert wrong == [], f"with two classes held to no line: {wrong}"


def test_a_class_counted_anew_changes_its_own_row_which_stays_open_under_the_cursor(
    disk_opened: Opened, accounting_daemon: StandIn, day: Record
) -> None:
    page = disk_opened.page
    the_hold_says(page, SAID, "the page missaid the day's disk")
    # The reader opens the row the count is about to move, inside the fold, and stays on it.
    unfolded(page)
    caches = opened_to(page, CACHES)
    expect(the_row(page, CACHES).locator("> .line .says"), "the row missaid the day").to_have_text(
        "0.6 to spare"
    )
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
    # Past its line now, it leaves the fold for a row of its own among those past theirs,
    # after the one further past than it, and is still the one open under the cursor.
    expect(
        the_row(page, CACHES).locator("> .line .asks"), "the row didn't say it's over"
    ).to_have_text("over by 5.0", timeout=PACE_MS)
    named: list[str] = page.locator(ROW).evaluate_all("rows => rows.map(row => row.dataset.id)")
    assert named[4:6] == ["class:quests' scratch", CACHES], f"the rows are now {named}"
    expect(caches, "a count that moved the row shut it").to_be_visible()
    expect(a_line(caches, "Past its line").locator(".num"), "its meter didn't move").to_have_text(
        "by 5.0 GiB"
    )
    the_cursor_is_on(page, CACHES, "a count that moved the row took the cursor off it")
    expect(the_row(page, FOLD).locator("> .line .says"), "the fold still counted it").to_have_text(
        "13 classes, the largest swap files"
    )
    the_hold_says(page, SAID, "a class's count moved the disk's own figures")


def test_a_window_narrowed_names_the_crates_the_room_left_holds(
    browser: Browser, disk_served: Served
) -> None:
    root, _ = disk_served
    wide, narrow = SIZES[1], SIZES[0]
    opened = Opened(browser, f"{root}disk/", wide, "light")
    try:
        opened.first(drawn)
        page = opened.page
        hold = opened_to(page, HOLD)
        expect(hold.locator(NAMED), "a desk's hull named other than six").to_have_count(6)
        # A crate is named where its name fits the room the hull has. A window made narrow,
        # as a tiled one is, must have them named again for the room left, none cut, and the
        # page no wider than the window.
        page.set_viewport_size({"width": narrow[0], "height": narrow[1]})
        expect(hold.locator(NAMED), "the narrowed hull kept names it has no room for").to_have_text(
            ["swap files"], timeout=PACE_MS
        )
        wrong = page.evaluate(LAID)
        assert wrong == [], f"the narrowed page: {wrong}"
        the_hold_says(page, SAID, "the narrowed page lost its disk")
        expect(hold, "narrowing the window shut the hold").to_be_visible()
    finally:
        opened.close()


# A class's name the page's reckoning of letters takes for narrower than the face draws it:
# the reckoning names its crate down to a hull the face no longer fits in.
WIDER_THAN_RECKONED = "@home, @work"
# A window whose hull has room for that name as drawn, and one whose hull the reckoning
# still names it in and the face doesn't fit.
ROOMY, TIGHT = (760, 900), (660, 900)


def test_a_name_the_hull_cut_is_named_again_once_the_room_is_back(
    browser: Browser, disk_served: Served, accounting_daemon: StandIn, day: Record
) -> None:
    name = WIDER_THAN_RECKONED
    change = {
        "key": day["key"],
        "classes": with_class(day, "rest of home", {"name": name}),
        "budgets": with_budget(day, "rest of home", {"class": name}),
    }
    accounting_daemon.tell("disk-account", changed=[change])
    root, _ = disk_served
    opened = Opened(browser, f"{root}disk/", ROOMY, "dark")
    try:
        opened.first(drawn)
        page = opened.page
        page.evaluate("() => document.fonts.ready")
        hold = opened_to(page, HOLD)
        shown = hold.locator(NAMED, has_text=name)
        expect(shown, "the roomy hull didn't name the crate, proving nothing").to_have_count(1)
        # Narrowed a little, the reckoning still names the crate and the face is cut, so
        # the page takes the name off; the same drawing in the room it had puts it back.
        for size, named, why in [
            (TIGHT, 0, "the tight hull showed a name the face cuts"),
            (ROOMY, 1, "a name taken off wasn't put back once the room was"),
            (TIGHT, 0, "the name wasn't taken off again"),
        ]:
            page.set_viewport_size({"width": size[0], "height": size[1]})
            expect(shown, why).to_have_count(named, timeout=PACE_MS)
            wrong = page.evaluate(LAID)
            assert wrong == [], f"at {size}: {wrong}"
        # It is the drawn face that cut it and no change of the drawing: the reckoning named
        # the crate in the tight hull too, or this case proved only that a new drawing names.
        expect(
            hold.locator(".hull b.cut", has_text=name),
            "the reckoning didn't name the crate in the tight hull",
        ).to_have_count(1)
        # A name cut is a name not painted: the class alone would say so of one drawn clipped.
        expect(
            hold.locator(".hull b.cut", has_text=name), "the hull painted a name it cut"
        ).to_be_hidden()
    finally:
        opened.close()


def test_a_reading_keeps_focus_on_the_way_out_whatever_its_key_holds(
    disk_opened: Opened, accounting_daemon: StandIn, day: Record
) -> None:
    page = disk_opened.page
    hold = opened_to(page, HOLD)
    way = hold.locator(".ways a")
    way.focus()
    # A reading draws the outline again, the way out with it: focus stays on it.
    accounting_daemon.tell("disk-account", changed=[since(day, 14 * GIB)])
    the_hold_says(page, "70.7% full · 6.4 GiB past your line", "the disk's new use wasn't heard")
    expect(way, "a reading dropped focus from the way out").to_be_focused()
    # The way is found again by its key. A key that held a quote, as a record's word could
    # were one ever a way out's, must find nothing rather than stop every drawing after it.
    way.evaluate("""(way) => way.setAttribute("data-way", 'm"] , [')""")
    accounting_daemon.tell("disk-account", changed=[since(day, GIB)])
    the_hold_says(
        page, "70.8% full · 7.4 GiB past your line", "a way out's key stopped the next drawing"
    )


def test_a_daemon_that_stops_is_said_broken_with_the_account_kept_then_live(
    disk_opened: Opened, accounting_daemon: StandIn, day: Record
) -> None:
    page = disk_opened.page
    the_page_stands(page, "live")
    accounting_daemon.leave()
    the_page_stands(page, "broken")
    # The page writes how it stands and what it draws in the one task, so both are read now.
    the_hold_says(page, SAID, "the broken page lost its disk")
    expect(page.locator(ROW), "the broken page lost its rows").to_have_count(ROWS)
    accounting_daemon.start()
    the_page_stands(page, "live", BACK_MS)
    the_hold_says(page, SAID, "the page back live lost its disk")
    expect(page.locator(ROW), "the page back live lost its rows").to_have_count(ROWS)
    # A reading after it's back shows the watch delivers again, not just the old page.
    change = {
        "key": day["key"],
        "used_bytes": bytes_of(day, "used_bytes") - 20 * GIB,
        "free_bytes": bytes_of(day, "free_bytes") + 20 * GIB,
    }
    accounting_daemon.tell("disk-account", changed=[change])
    the_hold_says(
        page, "67.1% full · 27.6 GiB under your line", "the page back live missed a reading"
    )


def test_a_server_that_goes_is_said_stale_with_the_account_kept(
    disk_opened: Opened, disk_served: Served
) -> None:
    page = disk_opened.page
    the_page_stands(page, "live")
    _, server = disk_served
    disk_opened.loses(server)
    the_page_stands(page, "stale")
    the_hold_says(page, SAID, "the stale page lost its disk")
    # Nothing more is told a stale page, so what follows is its own next try at the
    # server, which the browser logs as it fails: the account must outlast that too.
    with page.expect_console_message(
        lambda line: "WebSocket connection to" in line.text, timeout=BACK_MS
    ):
        pass
    the_hold_says(page, SAID, "the stale page lost its disk as it tried again")
    expect(page.locator(ROW), "the stale page lost its rows").to_have_count(ROWS)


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
        # The sites' server restarts while the daemon is gone, as a switch may leave them:
        # the page keeps its account, and the server, never having reached the daemon,
        # says why with the socket's whole path first.
        opened.loses(server)
        the_page_stands(page, "stale")
        accounting_daemon.leave()
        with serving_again(tmp_path, root):
            the_page_stands(page, "broken", BACK_MS)
            the_hold_says(page, SAID, "the page lost its disk as the server came back")
            expect(page.locator(ROW), "the page lost its rows").to_have_count(ROWS)
            expect(
                page.locator("#asof"), "the foot said more than since when and why"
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


def never_heard(page: Page) -> None:
    """Read the page broken with nothing heard, as a daemon never heard leaves it."""
    the_page_stands(page, "broken")
    the_page_says(page, "Not hearing the disk's account.", "a daemon never heard wasn't said")


@contextmanager
def unheard_at(
    browser: Browser,
    folder: Path,
    asked: Path,
    size: tuple[int, int],
    silent: int | None = None,
) -> Iterator[tuple[Opened, Served]]:
    """Open the page at `size` on a feed asking at `asked`, where no daemon answers.

    Given with the server it is served by, once the page stands broken with nothing
    heard, and closed after. `silent` is the feed's own time, in milliseconds, for a
    daemon that holds a connection unanswered; none leaves the server's.
    """
    feed: dict[str, object] = {
        "socket": str(asked),
        "kinds": json.loads(os.environ["DISK_KINDS"]),
    }
    if silent is not None:
        feed["silent"] = silent
    with serving(folder, {"disk": os.environ["DISK_SITE"]}, {"disk": feed}) as served:
        root, _ = served
        opened = Opened(browser, f"{root}disk/", size, "light")
        try:
            opened.first(never_heard)
            page = opened.page
            expect(page.locator("#outline"), "a disk was drawn that no daemon told").to_be_hidden()
            yield opened, served
        finally:
            opened.close()


def as_it_opens(page: Page, why: str) -> None:
    """Read the page as it opens: what stands for no disk, and what it says will come."""
    the_page_says(page, "Sounding the hold.", why)
    expect(page.locator("#lede"), f"{why}: the lede said more").to_have_text("Sounding the hold.")
    expect(page.locator("#outline"), f"{why}: an outline was drawn of no disk").to_be_hidden()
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
        expect(page.locator("#asof"), "the foot kept words of a daemon unheard").to_have_text(LIVE)
        stand_in.tell("disk-account", changed=[day])
        drawn(page)
        expect(page.locator("#asof"), "the foot kept words of a daemon unheard").to_have_text(LIVE)
        expect(page.locator("#lede"), "what stood for no disk stayed over one").to_be_hidden()
        expect(page.locator("#waiting"), "the page still waited for an account").to_be_hidden()
        stand_in.tell("disk-account", gone=[str(day["key"])])
        as_it_opens(page, "the page whose disk went wasn't as it opens")
    finally:
        stand_in.leave()


def none_here(page: Page, stands: str) -> None:
    """Read the page as a socket that isn't there leaves it, its foot saying `stands`."""
    expect(page.locator("#lede"), "the page didn't say the socket isn't there").to_have_text(
        NO_SOCKET
    )
    expect(page.locator("#asof"), "the foot said more or other").to_have_text(stands)
    expect(
        page.locator("#waiting"), "the page didn't say what a socket that isn't there may mean"
    ).to_have_text(NONE_HERE.format(unit=os.environ["DISK_SOCKET_UNIT"]))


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
        # A machine whose daemon's socket isn't there opens the page so, at any width, where
        # the server's reason on the foot would be longer than the page's other lines.
        opened.holds_every_pixel()
        opened.passes_the_skills_checks(fed=False)
        heard_once_told(page, absent, day)


@pytest.mark.parametrize("size", SIZES)
def test_a_page_that_never_heard_keeps_what_it_said_while_the_sites_server_is_away(
    browser: Browser, tmp_path: Path, size: tuple[int, int]
) -> None:
    # The sites' server restarts under a page open where the daemon's socket isn't there, as a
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
def test_a_daemon_that_takes_the_connection_and_never_answers_is_said_so_once(
    browser: Browser, tmp_path: Path, size: tuple[int, int], day: Record
) -> None:
    # A socket listened on and never accepted from, as systemd holds a unit's while its
    # daemon doesn't come to answer: the connection is taken and nothing is said on it.
    # The server tells the page so once the feed's time is out, and the page says a daemon
    # that isn't answering, with the server's reason at the foot once, as a sentence of
    # its own, and no word of a socket that isn't there or of where to look for one.
    held = tmp_path / "held.sock"
    listening = socket.socket(socket.AF_UNIX)
    listening.bind(str(held))
    listening.listen(8)
    try:
        with unheard_at(browser, tmp_path, held, size, SILENT_MS) as (opened, _):
            page = opened.page
            expect(
                page.locator("#lede"), "the page didn't say its daemon isn't answering"
            ).to_have_text(UNANSWERING)
            expect(
                page.locator("#asof"), "the foot didn't say the silent daemon once"
            ).to_have_text(SILENT)
            expect(
                page.locator("#waiting"), "the page stopped promising the account a daemon tells"
            ).to_have_text(ONE_WILL)
            opened.holds_every_pixel()
            opened.passes_the_skills_checks(fed=False)
            # The silent holder goes and a daemon comes to answer where it stood: closing a
            # listener resets the connection it never accepted, as Linux does, which ends the
            # server's try. The answer that comes at last on the held connection itself is
            # the server's own case (modules/local-sites/tests/serve.rs), and no page reads it.
            listening.close()
            held.unlink()
            heard_once_told(page, held, day)
    finally:
        listening.close()


@pytest.mark.parametrize("size", SIZES)
def test_a_daemon_whose_socket_refuses_is_said_as_not_answering_and_why_without_its_path(
    browser: Browser, tmp_path: Path, size: tuple[int, int], day: Record
) -> None:
    # A socket bound and never listened on, left where it was made: there, and refusing
    # every ask, as one a daemon started by hand leaves behind it once killed. A unit's
    # own socket doesn't refuse so: systemd holds it and takes the connection.
    refusing = tmp_path / "refusing.sock"
    bound = socket.socket(socket.AF_UNIX)
    bound.bind(str(refusing))
    bound.close()
    with unheard_at(browser, tmp_path, refusing, size) as (opened, served):
        page = opened.page
        expect(
            page.locator("#lede"), "the page didn't say its daemon isn't answering"
        ).to_have_text(UNANSWERING)
        # Why, as the server said it less its socket's path, and not that anything stood.
        expect(page.locator("#asof"), "the foot didn't say why in the page's words").to_have_text(
            REFUSED
        )
        # Its daemon may yet start, so the page goes on saying what will come.
        expect(
            page.locator("#waiting"), "the page stopped promising the account a daemon here tells"
        ).to_have_text(ONE_WILL)
        opened.holds_every_pixel()
        opened.passes_the_skills_checks(fed=False)
        # The sites' server goes: the foot now says that and no longer why the
        # daemon isn't answering, so the words in the outline's place point at no line.
        root, server = served
        opened.loses(server)
        the_page_stands(page, "stale")
        expect(
            page.locator("#lede"), "the words in the outline's place changed as the server went"
        ).to_have_text(UNANSWERING)
        expect(page.locator("#asof"), "the foot didn't say the server is away").to_have_text(
            "Not reaching the sites' server. Trying again."
        )
        with serving_again(tmp_path, root):
            the_page_stands(page, "broken", BACK_MS)
            expect(page.locator("#asof"), "the foot didn't say why again").to_have_text(REFUSED)
            heard_once_told(page, refusing, day)


@pytest.mark.parametrize("size", SIZES)
def test_a_page_open_where_the_socket_isnt_there_follows_it_to_refusing_and_gone_again(
    browser: Browser, tmp_path: Path, size: tuple[int, int]
) -> None:
    # The sites' server tells a page each new reason its watch is broken for. A node that
    # comes to be there with no listener behind it, as one left by a daemon started by
    # hand and killed, refuses, and the page says a daemon that isn't answering and why,
    # and no longer where to look for a socket. Gone again, it is a socket that isn't
    # there, told late: the server holds back a reason that changes again inside ten
    # seconds of the last it told. This is not a unit started whose daemon doesn't answer:
    # systemd holds that unit's socket and takes the connection, the server's try doesn't
    # end while it is held, and the server tells the page so once its time for a silent
    # daemon is out, in words of its own (modules/local-sites/src/upstream.rs); a case above
    # this one reads the page's line for them.
    comes = tmp_path / "comes.sock"
    with unheard_at(browser, tmp_path, comes, size) as (opened, _):
        page = opened.page
        none_here(page, "No daemon to reach here.")
        bound = socket.socket(socket.AF_UNIX)
        bound.bind(str(comes))
        bound.close()
        expect(
            page.locator("#lede"), "the page went on saying a socket that is there isn't"
        ).to_have_text(UNANSWERING, timeout=BACK_MS)
        expect(page.locator("#asof"), "the foot didn't say why the socket refuses").to_have_text(
            REFUSED
        )
        expect(
            page.locator("#waiting"), "the page went on saying where to look for a socket"
        ).to_have_text(ONE_WILL)
        comes.unlink()
        expect(
            page.locator("#lede"), "the page went on saying a socket that is gone isn't answering"
        ).to_have_text(NO_SOCKET, timeout=RESTATED_MS)
        none_here(page, "No daemon to reach here.")
        # The probe counts every shift since the load, so the whole way there and back.
        opened.holds_every_pixel()


def test_a_page_whose_only_disk_came_unread_says_so_and_never_that_none_is_told_yet(
    disk_opened: Opened, accounting_daemon: StandIn, day: Record
) -> None:
    page = disk_opened.page
    the_hold_says(page, SAID, "the page missaid the day's disk")
    # The stand-in mends the day it holds as it is told, so the day whole is kept apart.
    whole = copy.deepcopy(day)
    # The one disk told with no size, as a daemon half started tells one, with none asked for.
    accounting_daemon.tell("disk-account", changed=[{"key": day["key"], "size_bytes": None}])
    the_page_says(
        page, "Couldn't read the disk's account.", "a page with only an unread disk didn't say so"
    )
    expect(page.locator("#lede"), "the page said more or other of its unread disk").to_have_text(
        "Couldn't read the disk's account. Its daemon tells one, in a record this page "
        "couldn't read."
    )
    expect(
        page.locator("#waiting"), "the page promised a first account of a daemon that told one"
    ).to_have_text(
        "The disk's account shows here once its daemon tells one this page can read. Until "
        "then, disk-guard account says it in a terminal."
    )
    expect(page.locator("#outline"), "an outline was drawn of a disk unread").to_be_hidden()
    expect(page.locator("#disks"), "a disk unread was a place to go").to_be_hidden()
    expect(page.locator("#asof"), "the foot didn't say which record went unread").to_contain_text(
        "Couldn't read: disk-account:/, which names no disk or says no size and room."
    )
    the_page_stands(page, "live")
    disk_opened.holds_every_pixel()
    disk_opened.passes_the_skills_checks(fed=False)
    # Told whole, it is drawn, and nothing is left of what stood for it.
    accounting_daemon.tell("disk-account", changed=[whole])
    drawn(page)
    expect(page.locator("#lede"), "what stood for no disk stayed over one").to_be_hidden()
    # And gone, with nothing unread, the page is as it opens.
    accounting_daemon.tell("disk-account", gone=[str(day["key"])])
    as_it_opens(page, "the page whose disk went wasn't as it opens")


def test_with_no_disk_drawn_the_outlines_keys_walk_nothing_unseen(
    disk_opened: Opened, accounting_daemon: StandIn, day: Record
) -> None:
    page = disk_opened.page
    opened_to(page, HOLD)
    address = page.url
    accounting_daemon.tell("disk-account", gone=[str(day["key"])])
    the_page_says(page, "Sounding the hold.", "the gone disk's sentence stayed")
    expect(page.locator("#outline"), "the gone disk's outline stayed").to_be_hidden()
    # The outline is hidden as it last stood, the hold open with its way out: no key steps
    # through it, opens a row of it or follows that way while nobody can see it.
    for key in ("j", "Enter", "a", "ArrowRight", "G", "m"):
        page.keyboard.press(key)
    accounting_daemon.tell("disk-account", changed=[day])
    the_hold_says(page, SAID, "a key pressed with no disk drawn took the page elsewhere")
    expect(page, "m followed a way out nobody could see").to_have_url(address)
    expect(
        the_row(page, HOLD).locator("> [role=group]"), "the row the reader opened was shut unseen"
    ).to_be_visible()
    expect(page.locator(f"{ROW} [role=group]"), "a row was opened unseen").to_have_count(1)
    the_cursor_is_on(page, HOLD, "the cursor was moved unseen")


def test_a_disk_that_goes_leaves_none_drawn_as_if_it_stood(
    disk_opened: Opened, accounting_daemon: StandIn, day: Record
) -> None:
    page = disk_opened.page
    the_hold_says(page, SAID, "the page missaid the day's disk")
    accounting_daemon.tell("disk-account", gone=[str(day["key"])])
    the_page_says(page, "Sounding the hold.", "the gone disk's sentence stayed")
    expect(page.locator("#outline"), "the gone disk's outline stayed").to_be_hidden()
    expect(page.locator("#waiting"), "the page didn't say what will fill it").to_be_visible()
    expect(page.locator("#lede"), "the page didn't say it is sounding again").to_have_text(
        "Sounding the hold."
    )
    expect(page.locator("#disks"), "the gone disk was still a place").to_be_hidden()
    accounting_daemon.tell("disk-account", changed=[day])
    the_hold_says(page, SAID, "the disk told again wasn't drawn")
    expect(page.locator(ROW), "the disk told again lost rows").to_have_count(ROWS)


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
        hold = opened_to(page, HOLD)
        # The hold's other sentence of fact is the budget's days, said before the notes.
        expect(
            hold.locator(".fact").filter(has_text="The count had"),
            "the count's notes weren't said as how many",
        ).to_have_text(
            "The count had one note on what this machine declares. "
            "disk-guard account in a terminal says it."
        )
        # Then the budgets gone, as where the config wouldn't read, which is when why is told.
        accounting_daemon.tell("disk-account", changed=[{"key": day["key"], "budgets": None}])
        the_hold_says(page, "69.2% full · held to no line", "unread budgets weren't heard")
        expect(page.locator("#caveat"), "unread budgets weren't said under the rows").to_have_text(
            "What this machine holds the disk to couldn't be read, so nothing here is judged "
            "against it. disk-guard account in a terminal says why."
        )
        # Both changes are drawn, each by what it says in words, so each row opened in turn,
        # every fold unfolded, holds whatever the page made of them. No class is held to a
        # line now, so the one fold is of those held to none.
        unfolded(page, UNHELD)
        the_row(page, UNHELD_MORE).locator("> .line").click()
        named: list[str] = page.locator(ROW).evaluate_all("rows => rows.map(row => row.dataset.id)")
        drawn_now = ""
        for each in named:
            if each.startswith("fold:"):
                continue
            if the_row(page, each).get_attribute("aria-expanded") == "false":
                the_row(page, each).locator("> .line").click()
            expect(
                the_row(page, each).locator("> [role=group]"), f"{each} didn't open"
            ).to_be_visible()
            drawn_now += page.content()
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
    the_hold_says(page, SAID, "the page missaid the day's disk")
    standing = page.locator("#asof")
    expect(standing, "a whole answer was said as unread").not_to_contain_text("Couldn't read")
    # A second disk told with no size, as a daemon half started tells one.
    half: Record = {"key": "disk-account:/home", "read_at": day["read_at"]}
    accounting_daemon.tell("disk-account", changed=[half])
    expect(standing, "a record with no size wasn't said as unread").to_contain_text(
        "Couldn't read: disk-account:/home, which names no disk or says no size and room.",
        timeout=PACE_MS,
    )
    the_page_stands(page, "live")
    the_hold_says(page, SAID, "a record the page couldn't read took the disk's place")
    expect(page.locator(ROW), "the disk it could read lost rows").to_have_count(ROWS)
    # With a record unread, the page names the disk its figures are of, and no other.
    expect(
        page.locator("#disks"), "the disk shown beside an unread record went unnamed"
    ).to_be_visible()
    expect(page.locator("#disks a"), "a disk it couldn't read was a place to go").to_have_text(
        ["/ 69.2% 1"]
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
    the_hold_says(page, SAID, "the page missaid the day's disk")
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
    the_hold_says(page, SECOND, "the disk that still reads wasn't shown")
    expect(disks, "another disk stood where the root's would, unnamed").to_be_visible()
    expect(places, "the disk shown wasn't named as /home, alone").to_have_text(["/home 48.2% 1"])
    expect(places.first, "the disk named wasn't marked as the one shown").to_have_attribute(
        "aria-current", "page"
    )
    expect(page.locator("#asof"), "the root's record wasn't said as unread").to_contain_text(
        "Couldn't read: disk-account:/, which names no disk or says no size and room."
    )
    # The root's record gone, nothing is unread, and the disk shown is still not the root's.
    accounting_daemon.tell("disk-account", gone=[str(day["key"])])
    expect(
        page.locator("#asof"), "a record that went was still said as unread"
    ).not_to_contain_text("Couldn't read", timeout=PACE_MS)
    expect(disks, "a disk other than the root's, alone, went unnamed").to_be_visible()
    expect(places, "the one disk told wasn't named as /home").to_have_text(["/home 48.2% 1"])
    # Its key shows it, as the row says, and what the address then names is still told.
    page.keyboard.press("1")
    expect(page, "1 didn't name the disk shown in the address").to_have_url(
        re.compile(r"#disk=%2Fhome$")
    )
    the_hold_says(page, SECOND, "the disk named by its key wasn't shown")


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
        standing = page.locator("#asof")
        unread = "Couldn't read: the feed sent a line that isn't JSON"
        expect(standing, "a whole answer was said as unread").not_to_contain_text("Couldn't read")
        between[-1].send("{ a line that is no JSON")
        expect(standing, "a line the page couldn't take wasn't said").to_contain_text(
            unread, timeout=PACE_MS
        )
        the_page_stands(page, "live")
        the_hold_says(page, SAID, "a line the page couldn't take cost it its disk")
        # A reading after it tells only what moved, and the lost line may have been a
        # change nothing tells again, so what was drawn may still be short of it.
        change = {
            "key": day["key"],
            "used_bytes": bytes_of(day, "used_bytes") - 20 * GIB,
            "free_bytes": bytes_of(day, "free_bytes") + 20 * GIB,
        }
        accounting_daemon.tell("disk-account", changed=[change])
        the_hold_says(
            page, "67.1% full · 27.6 GiB under your line", "the reading after it wasn't heard"
        )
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
        the_hold_says(
            page, "67.1% full · 27.6 GiB under your line", "the page back live lost its disk"
        )
    finally:
        opened.close()


def test_a_records_words_are_drawn_as_words_wherever_the_page_writes_them(
    disk_opened: Opened, accounting_daemon: StandIn, day: Record
) -> None:
    page = disk_opened.page
    the_hold_says(page, SAID, "the page missaid the day's disk")
    # The class furthest past its line, the first row after the hold, under hostile words.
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
    written.append(
        {
            "day": HOSTILE,
            "swapped_out_bytes": GIB,
            "disks": [{"name": HOSTILE, "written_bytes": GIB}],
        }
    )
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
    hostile = page.locator(ROW).nth(1)
    expect(hostile.locator(".name"), "the class's name never reached its row").to_have_text(
        HOSTILE, timeout=PACE_MS
    )
    expect(page.locator("#disks"), "the hostile words never reached the disks").to_contain_text(
        HOSTILE, timeout=PACE_MS
    )
    hostile.locator("> .line").click()
    inside = hostile.locator("> [role=group]")
    expect(
        a_line(inside, "Made by"), "the hostile words never reached who makes it"
    ).to_contain_text(HOSTILE)
    assert facts(inside)["holds"] == HOSTILE, f"the hostile words never reached its facts: {inside}"
    # Each other part that writes a record's words, opened in turn: the hold names the
    # class's crate and the disk's own lines, the store a kind of root, and the drive a
    # drive by its name and a day by whatever the record calls it.
    unfolded(page)
    for named, where in {
        HOLD: "the hold, which says the disk's own lines",
        NIX: "the store, which says a kind by its name",
        DRIVE: "the drive, which says a drive by its name",
    }.items():
        expect(opened_to(page, named), f"the hostile words never reached {where}").to_contain_text(
            HOSTILE, timeout=PACE_MS
        )
    # The disk asked for by a hostile address and not told, which the page says back.
    page.evaluate(NAMED_IN_THE_ADDRESS, "/<b>Hull")
    the_page_says(page, "No account of /<b>Hull.", "a disk not told wasn't said by its mount")
    expect(page.locator("#lede"), "the disks told weren't offered").to_contain_text(HOSTILE)
    # Each mount the page says back is isolated, the one asked for and each one told: a
    # volume's label is its owner's to choose, and whatever direction its letters set must
    # end where the mount ends.
    isolates = page.locator("#lede bdi")
    expect(isolates, "a mount said back wasn't isolated").to_have_text(
        ["/<b>Hull", "/", f"/{HOSTILE}"]
    )
    for nth in range(3):
        expect(isolates.nth(nth), "a mount's isolate isolates nothing").to_have_css(
            "unicode-bidi", "isolate"
        )
    expect(
        page.locator("#lede bdi > a"), "a mount told wasn't a link inside its isolate"
    ).to_have_count(2)
    expect(page.locator("#disks a bdi"), "a place's mount wasn't isolated").to_have_count(2)
    # And the hostile disk itself, drawn whole.
    page.locator("#disks a").nth(1).click()
    the_hold_says(page, SAID, "the hostile disk wasn't shown")
    # The same words keyed on no slash, and a key with no mount at all. An address names a
    # disk only by a mount from the root, so a place of such a record would take a press
    # and answer nothing: the page reads each into no account instead, says it unread as
    # it says any other, in words, and offers it as no place.
    for key in (f"disk-account:{HOSTILE}", "disk-account:"):
        accounting_daemon.tell("disk-account", changed=[{**day, "key": key}])
        expect(
            page.locator("#asof"), "a record whose mount opens on no slash wasn't said unread"
        ).to_contain_text(f"{key}, which names no disk or says no size and room", timeout=PACE_MS)
    expect(page.locator("#asof"), "the two weren't said as what couldn't be read").to_have_text(
        re.compile(
            r"^Live since \d\d:\d\d\. Couldn't read: disk-account:.+; disk-account:.+\. "
            r"This page reads the guard's account and clears nothing\.$"
        )
    )
    expect(page.locator("#disks a"), "a mount on no slash was offered as a place").to_have_count(2)
    the_hold_says(page, SAID, "a record read into no account took the disk shown away")
    markup = page.locator('b:has-text("Hull"), img[src="x"], [onmouseover]')
    expect(markup, "a record's words were drawn as markup somewhere").to_have_count(0)


def test_a_second_disk_is_a_place_to_go(
    disk_opened: Opened, accounting_daemon: StandIn, day: Record
) -> None:
    page = disk_opened.page
    the_hold_says(page, SAID, "the page missaid the day's disk")
    expect(page.locator("#disks"), "one disk was shown as a place to go").to_be_hidden()
    home = copy.deepcopy(day)
    home["key"] = "disk-account:/home"
    home["used_bytes"] = bytes_of(day, "used_bytes") - 200 * GIB
    home["free_bytes"] = bytes_of(day, "free_bytes") + 200 * GIB
    accounting_daemon.tell("disk-account", changed=[home])
    places = page.locator("#disks a")
    expect(places, "the second disk wasn't shown as a place").to_have_count(2, timeout=PACE_MS)
    the_hold_says(page, SAID, "a second disk took the first's place unasked")
    # Both disks name most of their rows alike, and another disk's outline is another
    # outline: what is unfolded and open on the first is neither on the second.
    unfolded(page)
    opened_to(page, CACHES)
    page.keyboard.press("2")
    the_hold_says(page, SECOND, "2 didn't show the second disk")
    expect(places.nth(1), "the second disk wasn't marked as the one shown").to_have_attribute(
        "aria-current", "page"
    )
    expect(
        page.locator(f"{ROW} [role=group]"), "a row open on one disk was open on the next"
    ).to_have_count(0)
    expect(the_row(page, FOLD), "a fold opened on one disk was open on the next").to_have_attribute(
        "aria-expanded", "false"
    )
    the_cursor_is_on(page, HOLD, "the cursor of one disk's outline stood on the next's")
    page.keyboard.press("1")
    the_hold_says(page, SAID, "1 didn't show the first disk again")


def mounted(day: Record, mount: str) -> Record:
    """Give the day's disk as another, mounted at `mount` and 200 GiB emptier."""
    other = copy.deepcopy(day)
    other["key"] = f"disk-account:{mount}"
    other["used_bytes"] = bytes_of(day, "used_bytes") - 200 * GIB
    other["free_bytes"] = bytes_of(day, "free_bytes") + 200 * GIB
    return other


def the_row_covers_no_word_and_no_ink(stands: Stands, where: str) -> None:
    """Hold the disks' row to the room between the head's last words and the outline's first ink.

    `stands` is what STANDS answers once the row is shown. The row is laid out of the flow,
    so nothing but this keeps it off the head's words over it and the drawing under it. Its
    box is a target tall, more than the room the page keeps there, so it reaches a little
    over the sentence's line and into the first row's own room: what is held is that its
    words stand under the head's last and that its box ends over the outline's first ink.
    """
    _, top, _, foot = stands["row"]
    _, words, _, _ = stands["words"]
    assert words >= stands["said"], (
        f"the words of the disks' row start {words} px down the page {where}, over the "
        f"head's last words, which end at {stands['said']}"
    )
    assert top >= stands["head"][2][3], (
        f"the disks' row starts {top} px down the page {where}, over the title, which ends "
        f"at {stands['head'][2][3]}"
    )
    ink = stands["ink"]
    assert foot <= ink, (
        f"the disks' row ends {foot} px down the page {where}, {foot - ink:.1f} px over the "
        f"outline's first ink at {ink:.1f}"
    )


@pytest.mark.parametrize("window", list(itertools.product(SIZES, LOOKS)))
def test_a_second_disk_told_later_moves_nothing_and_its_row_lies_under_the_head_over_the_outline(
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
        alone = page.evaluate(STANDS.replace('lettered("#disks a code")', "[0, 0, 0, 0]"))
        # The second disk is told once the page is drawn, as a disk mounted later is.
        page.evaluate(SHIFT_WATCHED)
        accounting_daemon.tell("disk-account", changed=[mounted(day, "/home")])
        places = page.locator("#disks a")
        expect(places, "the second disk wasn't shown as a place").to_have_text(
            ["/ 69.2% 1", "/home 48.2% 2"], timeout=PACE_MS
        )
        shifted = page.evaluate(SHIFTED)
        assert shifted == [], f"a second disk told later shifted the page {where}: {shifted}"
        both: Stands = page.evaluate(STANDS)
        assert (both["head"], both["outline"]) == (alone["head"], alone["outline"]), (
            f"the head and the outline stood at {alone['head']} and {alone['outline']} with one "
            f"disk and at {both['head']} and {both['outline']} with two {where}"
        )
        the_row_covers_no_word_and_no_ink(both, where)
        # The row's left edge is the page's one left edge, and it draws no box.
        assert abs(both["row"][0] - both["outline"][0]) < HALF_A_PIXEL, (
            f"the disks' row starts at {both['row'][0]} and the outline at {both['outline'][0]}"
        )
        opened.holds_every_pixel()
        opened.passes_the_skills_checks()
        # The row of disks is a target tall, so its foot reaches into the first row's line,
        # and the line has what they share. A press on a place just over that line shows
        # the place's disk, whose outline stands where the first's did.
        line = the_row(page, HOLD).locator("> .line")
        box = line.bounding_box()
        assert box is not None, "the hold's line isn't drawn"
        first, second = middle_of(places.first), middle_of(places.nth(1))
        foot = both["row"][3] - page.evaluate("() => scrollY")
        assert box["y"] + 3 < foot, (
            f"the hold's line starts {box['y']} px down {where} and the disks' row ends at "
            f"{foot}: a press 3 px into the line is under no place, proving nothing"
        )
        page.mouse.click(second[0], box["y"] - 3)
        the_hold_says(page, SECOND, f"a press on a place's foot {where} didn't show its disk")
        # And a press just inside the line, under a place's own middle, still opens the
        # first row: the row of disks takes no press meant for the outline.
        page.mouse.click(first[0], box["y"] + 3)
        expect(
            the_row(page, HOLD).locator("> [role=group]"), "the press went elsewhere"
        ).to_be_visible()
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
    keeps, and none takes room in it: the row is as tall as a target, in room the page
    keeps for no more. This browser draws a bar that takes no room whatever a sheet says,
    so here only the asking can fail.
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
        alone = page.evaluate(STANDS.replace('lettered("#disks a code")', "[0, 0, 0, 0]"))
        accounting_daemon.tell(
            "disk-account", changed=[mounted(day, mount) for mount in MORE_MOUNTS]
        )
        places = page.locator("#disks a")
        expect(places, "the nine disks weren't each a place").to_have_count(9, timeout=PACE_MS)
        nine: Stands = page.evaluate(STANDS)
        assert (nine["head"], nine["outline"]) == (alone["head"], alone["outline"]), (
            f"the head and the outline stood at {alone['head']} and {alone['outline']} with one "
            f"disk and at {nine['head']} and {nine['outline']} {where}"
        )
        the_row_covers_no_word_and_no_ink(nine, where)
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
        the_hold_says(page, "70.7% full · 6.4 GiB past your line", "the new use wasn't heard")
        expect(places.first, "the reading wasn't drawn in the row").to_have_text("/ 70.7% 1")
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
    """Hold the second place, wider than its row, to the row's start, its mount's start in view."""
    row, place, name = page.evaluate(SECOND_PLACE)
    # Else the place fits, and the case holds nothing of one the row can't show whole.
    assert place[1] - place[0] > row[1] - row[0], (
        f"the place is {place[1] - place[0]:.0f} px wide in a row of {row[1] - row[0]:.0f}"
    )
    assert abs(place[0] - row[0]) <= 1, (
        f"a place wider than its row starts {place[0] - row[0]:.1f} px from the row's start "
        f"once {how}, so its mount's opening is cut with its middle shown"
    )
    assert name[0] >= row[0], f"the mount's start is {row[0] - name[0]:.1f} px out of the row"


def test_a_place_wider_than_the_row_is_brought_to_its_start_with_its_mounts_opening_in_view(
    browser: Browser, disk_served: Served, accounting_daemon: StandIn, day: Record
) -> None:
    root, _ = disk_served
    # A disk mounted by its filesystem's own name under an account's folder: 55 characters,
    # wider than a phone's row with its figure and its digit.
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
        # than the row would show its end there, its mount's opening cut.
        accounting_daemon.tell("disk-account", changed=[mounted(day, "/var/lib/machines")])
        expect(places, "the third disk wasn't a place").to_have_count(3, timeout=PACE_MS)
        places.last.focus()
        page.evaluate("() => { document.querySelector('#disks').scrollLeft = 1e6; }")
        row_, _, name = page.evaluate(SECOND_PLACE)
        assert name[0] < row_[0], "the row at its end shows the opening of the second place's mount"
        page.keyboard.press("Shift+Tab")
        expect(places.nth(1), "Shift+Tab from the third place missed the second").to_be_focused()
        the_wide_place_stands_at_the_rows_start(page, "Shift+Tab reached it")
    finally:
        opened.close()


def full_at(day: Record, share: float, line: float) -> Record:
    """Give the day's disk as the daemon reads it `share` full, Joel's line at `line` of it."""
    size = bytes_of(day, "size_bytes")
    budgets = listed(day, "budgets")
    for held in budgets:
        if held["on"] == "healthy":
            held["budget_bytes"] = round(size * line)
    return {**since(day, round(size * share) - bytes_of(day, "used_bytes")), "budgets": budgets}


# How far the top of each word the hull writes stands under the hull's rail, its top edge,
# in pixels, by the word; and whether the hull's line is drawn at all.
UNDER_THE_RAIL = """() => {
  const hull = document.querySelector(".hull");
  const rail = hull.getBoundingClientRect().top;
  return {
    words: [...hull.querySelectorAll("b, em")].map((word) => [
      word.textContent,
      Math.round((word.getBoundingClientRect().top - rail) * 10) / 10,
    ]),
    line: hull.querySelector(".load-line") !== null,
  };
}"""


@pytest.mark.parametrize("size", SIZES)
def test_the_hulls_rail_stays_clear_of_words_however_full_the_disk_or_high_your_line(
    browser: Browser,
    disk_served: Served,
    accounting_daemon: StandIn,
    day: Record,
    size: tuple[int, int],
) -> None:
    root, _ = disk_served
    opened = Opened(browser, f"{root}disk/", size, "dark")
    try:
        opened.first(drawn)
        page = opened.page
        accounting_daemon.tell(
            "disk-account", changed=[mounted(day, mount) for mount in ("/home", "/nix")]
        )
        expect(page.locator("#disks a"), "the disks weren't each a place").to_have_count(
            3, timeout=PACE_MS
        )
        hold = opened_to(page, HOLD)
        # The hull writes your line's words over the line, so a line set nearly at the
        # disk's size would lift them over the rail, and a disk nearly full stands its
        # crates, and any name on them, against it. The line's words are written only
        # where they stand in open water under the rail, and a name only inside its crate.
        # Each is another share, so the hold's row says when each has been heard.
        # The disk fills and then empties, as written and then cleared since the count, so
        # each record is one the daemon could tell: what none has counted is what was
        # written since, and never more than that.
        tried = (
            (0.95, 0.97, False),
            (0.995, 0.97, False),
            (0.999, 1.0, False),
            (0.8, 0.7, False),
            (0.52, 0.9, False),
            (0.51, 0.85, True),
            (0.5, 0.7, True),
        )
        for share, line, said in tried:
            where = f"at {size}, the disk {share:.1%} full with its line at {line:.0%}"
            accounting_daemon.tell("disk-account", changed=[full_at(day, share, line)])
            expect(
                the_row(page, HOLD).locator("> .line .says"), "the disk's new use wasn't heard"
            ).to_contain_text(f"{share:.1%} full", timeout=PACE_MS)
            stood = page.evaluate(UNDER_THE_RAIL)
            assert stood["line"], f"your line isn't drawn across the hull {where}"
            over = [word for word in stood["words"] if word[1] < 0]
            assert over == [], f"words of the hull stand over its rail {where}: {over}"
            lined = [word for word in stood["words"] if word[0].startswith("your line")]
            assert bool(lined) == said, (
                f"your line's words are {'written' if lined else 'left out'} {where}"
            )
            wrong = page.evaluate(LAID)
            assert wrong == [], f"{where}: {wrong}"
            expect(hold, "a reading shut the hold").to_be_visible()
            the_row_covers_no_word_and_no_ink(page.evaluate(STANDS), where)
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
        expect(
            page.locator("#outline"), "words in the address took the account away"
        ).to_be_visible()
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
        second = SECOND
        the_hold_says(page, second, "the second disk wasn't shown")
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
            the_hold_says(page, second, f"{what} in the open page's address took its disk away")
            expect(
                page.locator("#outline"), f"{what} in the open page's address took the account away"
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
    # page says it back in its outline's place, and shows no account until the reader follows a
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
        expect(
            page.locator("#outline"), "an account was drawn for a name no disk has"
        ).to_be_hidden()
        expect(page.locator("#disks a"), "the disk told wasn't the one place").to_have_text(
            ["/ 69.2% 1"]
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
        expect(page.locator("#outline"), "an account was drawn for a long name").to_be_hidden()
        # The link in the sentence is the way back to an account.
        page.locator("#lede a").click()
        the_hold_says(page, SAID, "the link to the disk told didn't show it")
        expect(page.locator("#outline"), "the link back left the account off").to_be_visible()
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
    the_hold_says(page, SAID, "the page missaid the day's disk")
    page.evaluate("() => { window.openedOnce = true; }")
    words = "/Hull breached; type this in a terminal"
    gone = f"No account of {words}."
    page.evaluate(HEARD_IN_THE_ADDRESS, words)
    the_page_says(page, gone, "a name no disk has, followed in this tab, wasn't said back")
    # The skip link's address names no disk and is a fragment all the same: the name stays.
    assert page.evaluate(MOVED_IN_THE_ADDRESS, "main") == f"{root}disk/#main"
    the_page_says(page, gone, "the skip link's address took away the name asked for")
    expect(page.locator("#outline"), "the skip link's address drew an account").to_be_hidden()
    # Back to the name, which changes nothing, and back to the address with no fragment.
    named = f"{root}disk/#disk={quote(words, safe='')}"
    assert page.evaluate(MOVED_IN_THE_ADDRESS, "back") == named
    the_page_says(page, gone, "Back to the name's own address took the name away")
    assert page.evaluate(MOVED_IN_THE_ADDRESS, "back") == f"{root}disk/"
    the_hold_says(page, SAID, "a name no disk has outlived the address that carried it")
    expect(page.locator("#outline"), "the account stayed off the page").to_be_visible()
    expect(page.locator("#disks"), "the one disk was still shown as a place").to_be_hidden()
    assert words not in page.content(), "the name's words stayed on a page whose address has none"
    # An empty fragment names nothing either, and is what a script that clears one leaves.
    page.evaluate(HEARD_IN_THE_ADDRESS, words)
    the_page_says(page, gone, "the name asked for again wasn't said back")
    assert page.evaluate(MOVED_IN_THE_ADDRESS, "") == f"{root}disk/#"
    the_hold_says(page, SAID, "a name no disk has outlived an address with an empty fragment")
    assert page.evaluate("() => window.openedOnce"), "the page was loaded anew, which forgets all"


def test_a_told_disk_stays_through_back_to_the_plain_address_and_is_said_by_name_once_it_goes(
    disk_opened: Opened, disk_served: Served, accounting_daemon: StandIn, day: Record
) -> None:
    # A told disk is the reader's own choice and no link's words, so it outlives an address
    # that comes to hold no fragment, as it does the skip link's: Back from a second disk,
    # shown by its digit, to the entry the page opened on swaps no disk under the reader.
    root, _ = disk_served
    page = disk_opened.page
    the_hold_says(page, SAID, "the page missaid the day's disk")
    page.evaluate("() => { window.openedOnce = true; }")
    accounting_daemon.tell("disk-account", changed=[mounted(day, "/home")])
    places = page.locator("#disks a")
    expect(places, "the second disk wasn't shown as a place").to_have_count(2, timeout=PACE_MS)
    page.keyboard.press("2")
    second = SECOND
    the_hold_says(page, second, "2 didn't show the second disk")
    assert page.evaluate(MOVED_IN_THE_ADDRESS, "back") == f"{root}disk/"
    the_hold_says(page, second, "Back to the page's plain address swapped the disk shown")
    marked = page.locator("#disks [aria-current]")
    expect(marked, "the one place marked after Back wasn't the second disk's").to_have_text(
        ["/home 48.2% 2"]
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
    expect(page.locator("#outline"), "another disk was drawn in its place").to_be_hidden()
    assert page.evaluate("() => location.href") == f"{root}disk/", (
        "the address came to name something as the disk went"
    )
    assert page.evaluate("() => window.openedOnce"), "the page was loaded anew, which forgets all"


def test_a_disk_asked_for_whose_record_cant_be_read_is_said_as_unread_and_never_as_untold(
    disk_opened: Opened, disk_served: Served, accounting_daemon: StandIn, day: Record
) -> None:
    root, _ = disk_served
    page = disk_opened.page
    the_hold_says(page, SAID, "the page missaid the day's disk")
    page.evaluate("() => { window.openedOnce = true; }")
    # A second disk told with no size, as a daemon half started tells one, and asked for
    # by the page's address, as a bookmark to it does.
    half: Record = {"key": "disk-account:/home", "read_at": day["read_at"]}
    accounting_daemon.tell("disk-account", changed=[half])
    unread = "Couldn't read: disk-account:/home, which names no disk or says no size and room."
    standing = page.locator("#asof")
    expect(standing, "a record with no size wasn't said as unread").to_contain_text(
        unread, timeout=PACE_MS
    )
    page.evaluate(NAMED_IN_THE_ADDRESS, "/home")
    couldnt = (
        "Couldn't read the account of /home. Its daemon tells of the disk this address names, "
        "in a record this page couldn't read. It tells of / too."
    )
    expect(page.locator("#lede"), "a disk told and unread wasn't said so").to_have_text(couldnt)
    expect(standing, "the foot stopped saying what couldn't be read").to_contain_text(unread)
    the_page_stands(page, "live")
    expect(page.locator("#outline"), "another disk was drawn in its place").to_be_hidden()
    expect(page.locator("#disks a"), "the disk that reads wasn't the one place").to_have_text(
        ["/ 69.2% 1"]
    )
    # The page holds no account of that disk, so its name goes with the address that asked
    # for it, as a name no disk has does: Back to the entry the page opened on shows the
    # first disk with no load, the foot still saying what went unread. Held as
    # the page does it: what keeps a name is an account held, not a record told.
    assert page.evaluate(MOVED_IN_THE_ADDRESS, "back") == f"{root}disk/"
    the_hold_says(page, SAID, "a disk told and unread outlived the address that asked for it")
    expect(page.locator("#outline"), "Back left the account off the page").to_be_visible()
    expect(
        page.locator("#disks [aria-current]"), "the one place marked after Back wasn't the root's"
    ).to_have_text(["/ 69.2% 1"])
    expect(standing, "Back took what couldn't be read off the foot").to_contain_text(unread)
    assert page.evaluate("() => window.openedOnce"), "the page was loaded anew, which forgets all"
    # Asked for again, it is said as unread again.
    page.evaluate(HEARD_IN_THE_ADDRESS, "/home")
    expect(page.locator("#lede"), "the disk asked for again wasn't said as unread").to_have_text(
        couldnt
    )
    # Told whole, it is the disk shown, since it is the one asked for.
    accounting_daemon.tell("disk-account", changed=[mounted(day, "/home")])
    the_hold_says(page, SECOND, "the disk told whole wasn't shown")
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
    the_hold_says(page, SAID, "the page missaid the day's disk")
    home = copy.deepcopy(day)
    home["key"] = "disk-account:/home"
    home["used_bytes"] = bytes_of(day, "used_bytes") - 200 * GIB
    home["free_bytes"] = bytes_of(day, "free_bytes") + 200 * GIB
    accounting_daemon.tell("disk-account", changed=[home])
    places = page.locator("#disks a")
    expect(places, "the second disk wasn't shown as a place").to_have_count(2, timeout=PACE_MS)
    page.keyboard.press("2")
    the_hold_says(page, SECOND, "2 didn't show the second disk")
    # The skip link's address names the page's work and no disk.
    page.locator("a.skip").focus()
    page.keyboard.press("Enter")
    expect(page, "the skip link didn't go to the work").to_have_url(re.compile(r"#main$"))
    # A reading of the second disk after it: were the first shown now, this would change
    # nothing on the page, so its showing proves which disk stayed.
    less = {
        "key": home["key"],
        "used_bytes": bytes_of(home, "used_bytes") - 10 * GIB,
        "free_bytes": bytes_of(home, "free_bytes") + 10 * GIB,
    }
    accounting_daemon.tell("disk-account", changed=[less])
    the_hold_says(
        page, "47.2% full · 217.6 GiB under your line", "the skip link swapped the disk shown"
    )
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
    expect(page.locator("#outline"), "another disk was drawn in its place").to_be_hidden()
    expect(places, "the one disk told wasn't a place to go").to_have_count(1)
    expect(page.locator("#disks"), "the disks told weren't shown").to_be_visible()
    # The daemon stops with that disk still asked for: the other's figure stays among the
    # places to go, so the line says since when and that this is how it stood.
    accounting_daemon.leave()
    the_page_stands(page, "broken")
    expect(
        page.locator("#asof"), "a figure kept on the page wasn't said as how it stood"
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
        page.locator("#asof"), "a figure kept while the server is away wasn't said as kept"
    ).to_have_text(
        re.compile(
            r"^Not live since \d\d:\d\d: the sites' server can't be reached\. "
            r"This is how it stood then\. Trying again\.$"
        )
    )
    # The link in the sentence goes to the disk that is told, which the page still holds.
    page.locator("#lede a").click()
    the_hold_says(page, SAID, "the disk still told wasn't shown when asked for")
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


@pytest.mark.parametrize("look", LOOKS)
@pytest.mark.parametrize("size", SIZES)
def test_each_state_of_the_drawing_keeps_its_words_read_and_its_controls_named(
    browser: Browser, disk_served: Served, size: tuple[int, int], look: str
) -> None:
    # The skill's probes of what is on the page, run on what each row opens on: every word
    # at its contrast, none under the floor, and each control named by the words it shows.
    # The crates' names and what is gold are drawn only once a row is open.
    root, _ = disk_served
    for state, (pressed, _, _) in STATES.items():
        opened = Opened(browser, f"{root}disk/", size, look)
        try:
            opened.first(drawn)
            page = opened.page
            for named in pressed:
                the_row(page, named).locator("> .line").click()
            page.wait_for_function(
                """() => document.getAnimations().every((each) => each.playState === "finished")"""
            )
            page.mouse.move(1, 1)
            for probe in ("floor.js", "words.js", "names.js"):
                found = opened.probed(probe)
                assert found == [], (
                    f"{probe} with {state} at {size} in the {look} look found {found}"
                )
        finally:
            opened.close()


@pytest.mark.parametrize("window", list(itertools.product(SIZES, LOOKS)))
def test_a_page_with_a_disk_unread_names_the_disk_it_shows_and_passes_the_skills_checks(
    browser: Browser,
    disk_served: Served,
    accounting_daemon: StandIn,
    day: Record,
    window: tuple[tuple[int, int], str],
) -> None:
    size, look = window
    # A second disk told with no size, as a daemon half started tells one, before the page
    # is opened: it is said unread at the foot and never drawn empty, the disk that reads
    # is named as the one shown, and the page is held as any other is.
    half: Record = {"key": "disk-account:/home", "read_at": day["read_at"]}
    accounting_daemon.tell("disk-account", changed=[half])
    root, _ = disk_served
    opened = Opened(browser, f"{root}disk/", size, look)
    try:
        opened.first(drawn)
        page = opened.page
        expect(page.locator("#asof"), "a record with no size wasn't said as unread").to_have_text(
            re.compile(
                r"^Live since \d\d:\d\d\. Couldn't read: disk-account:/home, which names no disk "
                r"or says no size and room\. This page reads the guard's account and clears "
                r"nothing\.$"
            )
        )
        expect(page.locator("#disks a"), "the disk that reads wasn't the one place").to_have_text(
            ["/ 69.2% 1"]
        )
        expect(page.locator(ROW), "a disk unread was drawn, or took a row away").to_have_count(ROWS)
        opened.holds_every_pixel()
        opened.passes_the_skills_checks()
    finally:
        opened.close()
