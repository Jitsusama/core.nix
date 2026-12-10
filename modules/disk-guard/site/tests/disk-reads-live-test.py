"""The disk's page reads live from its daemon, through the sites' server, in a real browser.

The page is the one Nix builds, served by the real local-sites server beside a
stand-in disk-account daemon (modules/local-sites/tests/stand_in_daemon.py)
holding a real day's account under made-up names (disk-account.json), read a
minute ago and counted three hours before, through the disk feed exactly as
modules/local-sites/disk.nix declares it (DISK_KINDS). The stand-in also tells
what `disk-guard account --json` holds and the feed leaves out, a path and
every folder's name, so a field the declaration lets through shows here. The
page must say it's live with the disk's sentence and every class listed, take
the disk's use as the daemon reads it and a class as it's counted while moving
nothing under the reader, leave no disk drawn once its record goes, say broken
when the daemon stops while keeping what it drew and live once it's back, say
stale when the server goes, say a daemon it never reached as unheard, draw a
class's words as words and never as markup, step its rows by the keys and by a
tap on the keys its head shows, show a second disk as a place to go, keep to
its budget, and pass the web-design skill's page checks at a phone's width and
a desk's in both looks. Anything the page logs fails it. The server, the
browser and the tab are modules/local-sites/tests/live_page.py's.
"""

import copy
import json
import os
import time
from pathlib import Path
from typing import TYPE_CHECKING

import pytest
from live_page import LOOKS, SIZES, Budget, Opened, Served, serving
from playwright.sync_api import Browser, Page, expect
from stand_in_daemon import StandIn

if TYPE_CHECKING:
    from collections.abc import Iterator

type Record = dict[str, object]

# The disk's figures show the moment the feed hands them on, so a change must show inside this.
PACE_MS = 6000
# The server watches a daemon that went again every 2 seconds (upstream.rs's
# AGAIN) while the page stays connected to it, so a daemon back is live well
# inside this.
BACK_MS = 12000
# A page that dropped what it drew on a change shows it within a redraw;
# waiting this long lets it, before the test looks for what should stay.
REDRAWN_MS = 1500
GIB = 1 << 30
# What the day's disk comes to: how full, and how many classes are past their lines.
SAID = "69.2% full, four over."
# Every row of the day's manifest: nineteen classes, what they share, what none
# has counted, and the filesystem's own.
ROWS = 22
# What `disk-guard account --json` says that the feed never carries.
LEFT_OUT = "/home/someone/secret"
# What a first visit to the page may cost, drawn from the day's account: the
# hold's crates and the twenty-two rows with their gauges and folds are most of
# its elements, and its five sheets, seven modules and the theme's parts.css,
# for the log's and the stores' counts, thirteen of its files.
BUDGET = Budget(files=30, kilobytes=466, elements=1100)


def the_day() -> Record:
    """Give the day's record, read a minute ago and counted three hours before."""
    told = json.loads(Path(__file__).with_name("disk-account.json").read_text())
    record: Record = told["kinds"]["disk-account"][0]
    now = int(time.time())
    record["read_at"] = now - 60
    record["counted_at"] = now - 3 * 3600
    return record


def laced(record: Record) -> Record:
    """Give `record` with what the command's own answer holds and the feed leaves out."""
    whole = copy.deepcopy(record)
    whole["path"] = LEFT_OUT
    whole["swap_files"] = [{"path": LEFT_OUT, "bytes": GIB, "used_bytes": GIB}]
    return whole


def bytes_of(record: Record, field: str) -> int:
    """Give the count of bytes `record` holds as `field`."""
    held = record[field]
    assert isinstance(held, int), f"the day's {field} is a count of bytes, not {held!r}"
    return held


def with_class(record: Record, called: str, more: Record) -> list[object]:
    """Give `record`'s classes with the one `called` so changed by `more`."""
    classes = copy.deepcopy(record["classes"])
    assert isinstance(classes, list), "the day's classes are a list"
    for each in classes:
        if each["name"] == called:
            each.update(more)
    return classes


def with_budget(record: Record, called: str, more: Record) -> list[object]:
    """Give `record`'s budgets with the one on the class `called` changed by `more`."""
    budgets = copy.deepcopy(record["budgets"])
    assert isinstance(budgets, list), "the day's budgets are a list"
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
        tmp_path / "disk-account.sock", "disk-account", {"disk-account": [laced(day)]}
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
    """Expect the row `key` names to hold focus, and its crate to be the one marked."""
    held = page.locator("#manifest > li:has(summary:focus)")
    expect(held, why).to_have_attribute("data-key", key, timeout=PACE_MS)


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
    stamps = page.locator("#stamps")
    expect(stamps, "the page didn't say when the disk was read").to_contain_text("Disk read at")
    expect(stamps, "the page didn't say when its classes were counted").to_contain_text(
        "classes counted"
    )
    crates = page.locator("#hull .crate")
    expect(crates, "the hold didn't stow a crate for each class holding anything").to_have_count(20)
    expect(page.locator("#log"), "the log didn't say the drive's wear").to_contain_text(
        "of the drive's rated life is used"
    )
    expect(page.locator("#stores"), "the stores didn't say the store").to_contain_text(
        "in 81,204 paths of the Nix store"
    )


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
    accounting_daemon.tell(
        "disk-account",
        changed=[
            {
                "key": day["key"],
                "used_bytes": bytes_of(day, "used_bytes") + 14 * GIB,
                "free_bytes": bytes_of(day, "free_bytes") - 14 * GIB,
                "read_at": int(time.time()),
            }
        ],
    )
    the_page_says(page, "70.7% full, past your line.", "the disk's new use wasn't heard")
    expect(row, "a reading drew the reader's row afresh").to_have_attribute("data-seen", "before")
    expect(row.locator("details"), "a reading shut the row").to_have_attribute("open", "")
    the_keys_are_on(page, "class:rest of home", "a reading took the keys off the reader's row")


def test_a_class_counted_anew_changes_its_own_row(
    disk_opened: Opened, accounting_daemon: StandIn, day: Record
) -> None:
    page = disk_opened.page
    the_page_says(page, SAID, "the page missaid the day's disk")
    other = page.locator('#manifest > li[data-key="class:Nix store"]')
    other.evaluate("row => { row.dataset.seen = 'before'; }")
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
    caches = page.locator('#manifest > li[data-key="class:caches"]')
    expect(caches.locator(".says"), "the row didn't say it's over").to_have_text("over by 5.0")
    expect(caches, "the row wasn't marked as over").to_have_attribute("data-standing", "over")
    expect(other, "a row the count didn't move was drawn afresh").to_have_attribute(
        "data-seen", "before"
    )


def test_a_daemon_that_stops_is_said_broken_with_the_account_kept_then_live(
    disk_opened: Opened, accounting_daemon: StandIn, day: Record
) -> None:
    page = disk_opened.page
    the_page_stands(page, "live")
    accounting_daemon.leave()
    the_page_stands(page, "broken")
    page.wait_for_timeout(REDRAWN_MS)
    the_page_says(page, SAID, "the broken page lost its disk")
    expect(page.locator("#manifest > li"), "the broken page lost its rows").to_have_count(ROWS)
    accounting_daemon.start()
    the_page_stands(page, "live", BACK_MS)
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
    page.wait_for_timeout(REDRAWN_MS)
    the_page_says(page, SAID, "the stale page lost its disk")


def never_reached(page: Page) -> None:
    """Read the page broken with nothing heard, as a daemon never reached leaves it."""
    the_page_stands(page, "broken")
    the_page_says(page, "Not hearing the disk's account.", "a daemon never reached wasn't said")


def test_a_daemon_never_reached_is_said_unheard_and_nothing_is_drawn_as_its_disk(
    browser: Browser, tmp_path: Path
) -> None:
    absent = tmp_path / "absent.sock"
    feed = {"socket": str(absent), "kinds": json.loads(os.environ["DISK_KINDS"])}
    with serving(tmp_path, {"disk": os.environ["DISK_SITE"]}, {"disk": feed}) as served:
        root, _ = served
        opened = Opened(browser, f"{root}disk/", SIZES[0], "light")
        try:
            opened.first(never_reached)
            page = opened.page
            expect(
                page.locator("#waiting"), "the page didn't say what will fill it"
            ).to_be_visible()
            expect(page.locator("#parts"), "a disk was drawn that no daemon told").to_be_hidden()
            expect(page.locator("#hull .crest"), "the crest didn't stand in").to_be_visible()
            opened.passes_the_skills_checks()
        finally:
            opened.close()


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
    accounting_daemon.tell("disk-account", changed=[laced(day)])
    the_page_says(page, SAID, "the disk told again wasn't drawn")
    expect(page.locator("#manifest > li"), "the disk told again lost rows").to_have_count(ROWS)


def test_what_the_feed_leaves_out_never_reaches_the_page(
    disk_opened: Opened, accounting_daemon: StandIn, day: Record
) -> None:
    page = disk_opened.page
    the_page_says(page, SAID, "the page missaid the day's disk")
    declared = set(json.loads(os.environ["DISK_KINDS"])["disk-account"]["fields"])
    told = set(day) - {"key"}
    assert told <= declared, f"the day tells {told - declared}, which the feed doesn't declare"
    assert declared - told <= {"budgets_unread"}, (
        f"the feed declares {declared - told}, which the day never tells, so no test reads it"
    )
    # Names where the command's own answer has them, inside what the feed does pass.
    named = with_class(day, "caches", {"roots": [LEFT_OUT]})
    for each in named:
        assert isinstance(each, dict), "a class is an object"
        each["items"] = [{**item, "name": LEFT_OUT} for item in each["items"]]
    accounting_daemon.tell("disk-account", changed=[{"key": day["key"], "classes": named}])
    page.wait_for_timeout(REDRAWN_MS)
    for row in page.locator("#manifest summary").all():
        row.click()
    assert LEFT_OUT not in page.content(), "a path or a folder's name reached the page"


def test_a_classs_words_are_drawn_as_words(
    disk_opened: Opened, accounting_daemon: StandIn, day: Record
) -> None:
    page = disk_opened.page
    the_page_says(page, SAID, "the page missaid the day's disk")
    # Markup, and a quote that would break out of an attribute it's written into.
    hostile = "Mend the <b>Hull</b> & \"oars\" ' onmouseover='x' <img src=x>"
    change = {
        "key": day["key"],
        "classes": with_class(
            day, "swap files", {"name": hostile, "made_by": hostile, "for": hostile}
        ),
        "count_notes": [hostile],
        "lines": [{"name": hostile, "bytes": GIB}],
    }
    accounting_daemon.tell("disk-account", changed=[change])
    row = page.locator("#manifest > li").nth(1)
    expect(row.locator(".nm"), "the class's name never reached its row").to_have_text(
        hostile, timeout=PACE_MS
    )
    row.locator("summary").click()
    expect(
        row.locator(".facts dd").first, "the class's words never reached its fold"
    ).to_contain_text(hostile)
    expect(page.locator("#notes"), "the count's note never reached the page").to_contain_text(
        hostile
    )
    # Past a redraw, so the hold, the row and the folds have each drawn every field.
    page.wait_for_timeout(REDRAWN_MS)
    markup = page.locator('b:has-text("Hull"), img[src="x"], [onmouseover]')
    expect(markup, "a class's words were drawn as markup somewhere").to_have_count(0)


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


def test_a_tap_on_a_key_the_head_shows_does_what_typing_it_does(disk_opened: Opened) -> None:
    page = disk_opened.page
    the_page_says(page, SAID, "the page missaid the day's disk")
    shown = page.locator(".page-head .keys kbd")
    shown.filter(has_text="j").click()
    the_keys_are_on(page, "class:the yard's git store", "a tap on j didn't step")
    shown.filter(has_text="a").click()
    the_keys_are_on(page, "class:rest of home", "a tap on a didn't go to what is over")
    shown.filter(has_text="k").click()
    the_keys_are_on(page, "class:swap files", "a tap on k didn't step back")
    # What the sentence counts as over leads to the first of them, as a count leads to its rows.
    page.locator("#said a").click()
    the_keys_are_on(page, "class:rest of home", "the count of what's over didn't lead to it")
    shown.filter(has_text="?").click()
    expect(page.locator("#keys"), "a tap on ? didn't show the keys").to_be_visible()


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
