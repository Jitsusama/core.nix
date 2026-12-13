"""Code reads live from the repos daemon and the node, through the sites' server, in a browser.

The page is the one Nix builds, served by the real local-sites server beside a
stand-in repos daemon and a stand-in node (modules/local-sites/tests/
stand_in_daemon.py), holding two repositories, their trees and a change under
test names (repos.json) and one cell at work in a tree (node.json), with the
sites' record, Code's homes and the cells' homes among the documents. It must
say it's live as one outline, the active repository a row and the quiet one
folded, start its cursor on the first row whichever feed answers first and
leave a cursor the reader put where it is, open a row in place under itself at
a press, Return or the right arrow and shut it again, step out one level a
press, keep one way down open at a time, open the fold at rest and a
repository's resting trees to rows at the fold's own level, say what is open
in its address, adding no step to Back, and open it again on a reload or from
a link, end what is open deepest on its ways out, each leading where it says
and taken by its key without the page being left, find repositories by name on
/ and let go of them on Escape, the find one line with no box, step the cursor
through every row and move none, give the cursor to a pointer that moved onto
a row and not to one that sat still while the page redrew, replay no arrival
when it is drawn again, hold the head's two ways out on the mark's line with
no strip over the page, put a repository in leaf when a tree of it is written,
give one that is written a row of its own, drop one that goes, say a
repository's weight, its due upkeep and what works in it, draw a checkout a
cell works in as a row, draw a cell at work in its tree and link it home by
the sites' rows, their record or a pattern, and a cell that starts later once
its site lists it, say on the facts which repositories a cell joins and open
one from its link, say broken when the daemon stops and live again, its
outline kept, when it's back, say stale when the server goes, move its ages on
while nothing is written, make today's tree this week's once the day turns,
keep focus through a redraw on the same link of two alike and on a way out,
hand what was open back to its repository when an open tree goes, let a key
tapped in the list of keys do what pressing it does and Tab reach those keys
once, not shift as its feeds arrive on a first visit or a reload, nor hold
room for what a reload forgets, for a visit kept before it was one outline or
at another width, show a first visit held unseen at a reader's first key,
press or Tab, the press only showing it and one making no click leaving the
next key its own, but not at its own landing on a deep link, and at its cap
when nothing draws, draw a second's burst of records a few times rather than
each, keep to its budget, draw no word under 12 px on a phone, keep a name
inside its row at every width, keep the find's placeholder and underline
told apart under more contrast, stand to the measures of the look he accepted
at a desk's window and a phone's, draw everything off the way to what is open
at 45%, paint no band under the cursor, move nothing where less motion is
asked for, scroll a short window only as far as shows an opened row's ways
out, copy a row's folder on y, and pass the web-design skill's page checks,
its pixels probes and its homes check at a phone's width and a desk's in both
looks. Anything the page logs fails it, but for the browser's own lines once
the test takes the server away. The server, the browser and the tab are
modules/local-sites/tests/live_page.py's.

Long because each case is one thing the page does, on the same server, stand-ins
and browser, and the fixtures that start them live here alone.
"""

import json
import math
import os
import re
import time
from dataclasses import asdict, dataclass
from datetime import UTC, datetime
from pathlib import Path
from typing import TYPE_CHECKING

import pytest
from live_page import (
    CAP_HELD,
    CAPPED_MS,
    CLEAR,
    DESK,
    FIRST_SEEN,
    LOOKS,
    MOVING,
    PHONE,
    SIZES,
    TABBED,
    TRAVELLED,
    TRAVELS_COUNTED,
    Budget,
    Opened,
    Served,
    a_press_with_no_click_lets_a_key_act,
    first_press_only_shows,
    goes_up_on_minus,
    readied,
    serving,
    shown_by_its_cap,
    shows_at_a_key,
    shows_at_a_press,
    shows_at_a_tab,
)
from playwright.sync_api import Browser, BrowserContext, Locator, Page, WebSocketRoute, expect
from stand_in_daemon import StandIn, standing_in

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator

HERE = Path(__file__).parent
# Code draws on the frame after a record moves, then at most twice a second while records keep
# coming, so a change must show well inside this.
PACE_MS = 6000
# Longer than any paced draw waits once asked for, at most 2 s after the last (timing.ts), with
# room for the frames it measures across.
SETTLED_MS = 5000
# Long enough for Code to ask three times again for a cell with no home, 14 s, with room.
ASKED_AGAIN_MS = 20_000
# How far the page may shift unasked: a tenth of the web's "good" bound, which a font
# swapping in stays under, and a row or a sentence arriving doesn't.
STILL = 0.01
# How long timing.ts holds the last visit's room before letting it go anyway.
ROOM_HELD_MS = 3000
# What site.css makes of the body's opacity while a first visit is held, and once it is shown.
UNSEEN = "0"
SEEN = "1"
# The mark index.html sets on a first visit and timing.ts clears once the repositories draw.
WAITS = re.compile(r"\bwaits\b")
# The marks on a row: draw.ts writes the two saying it is opened in place and is the innermost
# one opened, and the kit's outline.ts sets the one of a cursor whose mark doesn't come in, as
# one that was there before the outline was drawn again.
OPEN = re.compile(r"\bopen\b")
DEEPEST = re.compile(r"\bdeepest\b")
STAYED = re.compile(r"\bstill\b")
# A phone's window short enough that a repository opened near its foot runs past it.
SHORT_PHONE = 360
# The stand-in's two repositories, as the repos daemon keys them: core, which a failing change
# and a cell at work keep active, and notes, which nothing has touched in months, so it rests.
CORE = "github:owl/core"
NOTES = "local:~/src/notes"
# Core's one checkout and its two trees, each written months ago, so both rest behind a fold
# until one is written: the grove, which the cell works in and the change is for, and old.
CHECKOUT = "/home/ada/src/core"
GROVE = "/home/ada/trees/grove"
OLD = "/home/ada/trees/old"
# Core's one change, as the daemon keys it, and where GitHub keeps it.
CHANGE = "change:github:owl/core#41"
PULL = "https://github.com/owl/core/pull/41"
# The cell node.json holds at work in the grove.
CELL = "E2ZIAQ"
# What outline.ts names the two folds the stand-in's outline draws: the repositories at rest,
# and core's resting trees.
AT_REST = ("fold", "rest")
RESTING_TREES = ("fold", CORE, "resting")
# How site.css draws a row that isn't on the way to what is open, and one that is: its drawing's
# strength, and whether its words stand in the quiet role.
RECEDED = {"drawing": "0.45", "words": "quiet"}
WHOLE = {"drawing": "1", "words": "said"}
# The property index.html holds the outline's room in, and where timing.ts keeps it between visits.
ROOM = "--room-outline"
ROOM_KEPT = "code-outline"
# Code draws a burst of records at most twice a second, so each second of one may draw this
# often, with two draws over for its first record and its last.
DRAWS_A_SECOND = 2
# The server watches a gone daemon again every 2 seconds, so its return shows inside this.
BACK_MS = 15000
# The kinds the repos daemon serves, each told whole, as home.nix declares them.
KINDS = ["reading", "repository", "checkout", "tree", "change", "using"]
# What a first visit to Code may cost, drawn from the stand-in's repositories at rest, one active
# repository's row and the fold of the one at rest, measured with the kit's list of keys, a sheet, a
# script and an attribute of 3,828 bytes: 40 files, 472.6 KB (483,920 bytes) and 165 elements, which
# leaves 432 bytes of room under its kilobytes, so a kit module grown by more raises them. Its files
# sit at what the page asks for now, on purpose, since each module is one more file a first visit
# waits on: the page, three faces, the theme's two sheets, the kit's two and the sprig its head
# masks with (a file since a site carried off as a folder may hold no data: address), the page's
# two, nine of the kit's modules and Code's eighteen, and the two records the cells' homes are read
# from. The thirty-ninth and the fortieth are the kit's outline.ts and walk.ts: an outline's rows
# and the walk of them are the kit's, shared by every page drawn as one, so Code reads them there
# rather than keeping a copy, and they are two files since they are two subjects, too long together
# for one module. The kilobytes are those files' bodies, 332 of them the three faces. The elements
# are 80 in the list of keys and its switch, 24 in the document's head, 19 in the page's head, 28 in
# the outline's two rows and their drawings and 14 round them, with two of room.
BUDGET = Budget(files=40, kilobytes=473, elements=167)
CELLS_SITE = "cells/"


def sites_homing_cells(claims: list[object]) -> dict[str, list[dict[str, object]]]:
    """Give the sites' rows, each named for people, with `claims` as the cells site's homes.

    The site home to cells sits at a path of its own, and the row named and served as the map
    claims nothing, so a cell links home only by the row that claims cells.
    """
    return {
        "sites": [
            {"path": "code/", "name": "Code", "homes": ["repository", "tree"]},
            {"path": "mycelium/", "name": "mycelium"},
            {"path": CELLS_SITE, "name": "Your cells, now", "homes": claims},
        ]
    }


# The rows as the home lists them, its declared rows as declared.
SITES = sites_homing_cells(["cell"])
# The sites' record as a session last wrote it, before the home's declared rows took the place
# of its live ones: its cells row claims nothing, so a reader of it links no cell home.
WRITTEN = sites_homing_cells([])
# Where the cells' site says the cell at work is home.
CELL_HOME = f"{CELLS_SITE}#cell={CELL}"
# Where Code is home to each repository and present tree in repos.json, named as
# the repos daemon names them (modules/repos/src/homes.rs).
CODE_HOMES = [
    {
        "kind": "repository",
        "key": "github:owl/core",
        "name": "core",
        "names": ["core"],
        "address": "code/#repo=owl%2Fcore",
    },
    {
        "kind": "repository",
        "key": "local:~/src/notes",
        "name": "notes",
        "names": ["notes"],
        "address": "code/#repo=notes",
    },
    {
        "kind": "tree",
        "key": "/home/ada/trees/grove",
        "name": "/home/ada/trees/grove",
        "names": ["/home/ada/trees/grove"],
        "address": "code/#tree=%2Fhome%2Fada%2Ftrees%2Fgrove",
    },
    {
        "kind": "tree",
        "key": "/home/ada/trees/old",
        "name": "/home/ada/trees/old",
        "names": ["/home/ada/trees/old"],
        "address": "code/#tree=%2Fhome%2Fada%2Ftrees%2Fold",
    },
]
# The address Code is at with core open, with the grove open in it and with old open in it,
# as address.ts says each, and the last as a link to it is written.
CORE_ADDRESS = re.compile(r"#repo=owl%2Fcore$")
GROVE_ADDRESS = re.compile(r"#tree=%2Fhome%2Fada%2Ftrees%2Fgrove$")
NOTES_ADDRESS = re.compile(r"#repo=notes$")
BARE_ADDRESS = re.compile(r"/code/$")
OLD_LINK = "#tree=%2Fhome%2Fada%2Ftrees%2Fold"


@pytest.fixture
def repos_daemon(tmp_path: Path) -> Iterator[StandIn]:
    """Stand in for the repos daemon, holding repos.json's records."""
    yield from standing_in(tmp_path / "repos.sock", "repos", HERE / "repos.json")


@pytest.fixture
def mycelium_node(tmp_path: Path) -> Iterator[StandIn]:
    """Stand in for the mycelium's node, holding node.json's one cell."""
    yield from standing_in(tmp_path / "node.sock", "node", HERE / "node.json")


@pytest.fixture
def code_served(tmp_path: Path, repos_daemon: StandIn, mycelium_node: StandIn) -> Iterator[Served]:
    """Serve Code beside both stand-ins, with the sites' record and homes among the documents."""
    feeds = {
        "repos": {"socket": str(repos_daemon.path), "kinds": {kind: {} for kind in KINDS}},
        # home.nix lets cells through whole, and Code asks only the fields it draws.
        "node": {"socket": str(mycelium_node.path), "kinds": {"cell": {}}},
    }
    with serving(tmp_path, {"code": os.environ["CODE_SITE"]}, feeds) as served:
        documents = tmp_path / "documents"
        (documents / "sites.json").write_text(json.dumps(WRITTEN))
        # The rows the home lists, the declared ones as declared, which it writes beside the
        # record for the readers of a row's homes.
        (documents / "rows.json").write_text(json.dumps(SITES))
        (documents / CELLS_SITE).mkdir()
        thing = {"kind": "cell", "key": CELL, "name": CELL, "address": CELL_HOME}
        (documents / CELLS_SITE / "homes.json").write_text(json.dumps({"things": [thing]}))
        # Code's own homes, as the repos daemon writes them among the documents, which the
        # server answers for the mount: the repositories and the present trees.
        (documents / "code").mkdir()
        (documents / "code" / "homes.json").write_text(json.dumps({"things": CODE_HOMES}))
        yield served


@pytest.fixture
def code_opened(browser: Browser, code_served: Served) -> Iterator[Opened]:
    """Open Code at a desk's width in the dark look, failing at the end on anything it logged."""
    root, _ = code_served
    opened = Opened(browser, f"{root}code/", SIZES[-1], "dark")
    yield opened
    opened.close()


@pytest.fixture
def code_page(code_opened: Opened) -> Page:
    """Hand over Code shown and drawn whole, since a press on a page still waiting only shows it."""
    reads_whole(code_opened.page)
    return code_opened.page


def says_it_stands(page: Page, state: str, timeout: int = PACE_MS) -> None:
    """Expect the foot to say Code stands as `state`."""
    expect(page.locator("#asof"), f"Code never said it was {state}").to_have_attribute(
        "data-state", state, timeout=timeout
    )


def now() -> str:
    """Give this moment as the daemons write one."""
    return datetime.now(UTC).isoformat().replace("+00:00", "Z")


def faint_words(page: Page) -> list[str]:
    """Give the words the skill's words.js finds too faint in `page`, as it stands now.

    Sent after seen.js, which holds the answer the probes share, as `Opened.probed` sends
    each: this reads a page a case has opened further than the shared checks do.
    """
    parts = [Path(os.environ["WEB_SKILL"], part).read_text() for part in ("seen.js", "words.js")]
    found: list[str] = page.evaluate(";\n".join(parts))
    return found


def named(*parts: str) -> str:
    """Give the id outline.ts names a row by: its kind, then what tells it from the others."""
    return json.dumps(list(parts), separators=(",", ":"), ensure_ascii=False)


def row(page: Page, *parts: str) -> Locator:
    """Find the row outline.ts names by `parts`, wherever in the outline it is drawn."""
    name = named(*parts).replace("\\", "\\\\").replace('"', '\\"')
    return page.locator(f'#outline [role=treeitem][data-id="{name}"]')


def repository(page: Page, key: str) -> Locator:
    """Find the row of the repository the daemon keys as `key`."""
    return row(page, "repository", key)


def tree(page: Page, path: str) -> Locator:
    """Find the row of the tree at `path`."""
    return row(page, "tree", path)


def cell(page: Page, name: str, holder: str = GROVE) -> Locator:
    """Find the row of the cell `name` at work in the tree at `holder`."""
    return row(page, "cell", named("tree", holder), name)


def line(of: Locator) -> Locator:
    """Find the row `of`'s own line, which is pressed, apart from what the row holds once open."""
    return of.locator(":scope > :is(.line, .kid)")


def cursor(page: Page) -> Locator:
    """Find the row the cursor is on."""
    return page.locator("#outline [role=treeitem].here")


def listed(page: Page, key: str) -> Locator:
    """Find the one key named `key` the list of keys offers to a tap."""
    return page.locator("#keys").get_by_role("button", name=key, exact=True)


def reads_whole(page: Page) -> None:
    """Read Code live, shown, with every feed's answer drawn: core's change and cell, and the fold.

    The outline at rest is whole once core's crown wears its change's bud and its cell's
    thread, since those are the last records to change what a shut row draws.
    """
    says_it_stands(page, "live")
    core = line(repository(page, CORE))
    expect(core.locator(".crown .bud"), "core's change was never drawn").to_have_count(
        1, timeout=PACE_MS
    )
    expect(
        core.locator(".crown .thread"), "the cell at work in core was never drawn"
    ).to_have_count(1, timeout=PACE_MS)
    expect(line(row(page, *AT_REST)), "the one at rest wasn't folded").to_contain_text(
        "1 repository", timeout=PACE_MS
    )
    expect(page.locator("html"), "Code was never shown").not_to_have_class(WAITS, timeout=PACE_MS)


def opens(of: Locator, what: str) -> Locator:
    """Press the line of the row `of`, as a reader opens it, find it open and give it back."""
    line(of).click()
    expect(of, f"a press on {what} didn't open it").to_have_class(OPEN, timeout=PACE_MS)
    return of


def grove_written_now(repos_daemon: StandIn, at: str | None = None) -> None:
    """Write the grove tree now, or `at`, as a cell at work does, so core lists it unfolded."""
    written = now() if at is None else at
    repos_daemon.tell("tree", changed=[{"key": f"tree:{GROVE}", "written_at": written}])


def opened_to(page: Page, repos_daemon: StandIn, thing: str) -> Locator:
    """Open the outline down to the stand-in's `thing`: core, its change, its grove or the cell."""
    grove_written_now(repos_daemon)
    core = opens(repository(page, CORE), "core")
    if thing == "repository":
        return core
    if thing == "change":
        return opens(row(page, "change", CORE, CHANGE), "core's change")
    grove = opens(tree(page, GROVE), "the grove")
    if thing == "tree":
        return grove
    return opens(cell(page, CELL), "the cell at work in the grove")


def redrawn(page: Page, repos_daemon: StandIn) -> None:
    """Write the old tree now, which draws the outline anew, and wait until it has.

    A drawing replaces every row, so a mark left on the first row's element is gone once the
    outline is drawn again.
    """
    page.evaluate("() => { document.querySelector('#outline [role=treeitem]').kept = true; }")
    repos_daemon.tell("tree", changed=[{"key": f"tree:{OLD}", "written_at": now()}])
    page.wait_for_function(
        "() => document.querySelector('#outline [role=treeitem]').kept !== true", timeout=PACE_MS
    )


def spanning(mycelium_node: StandIn) -> None:
    """Start a cell at work in core whose networks name notes too, which joins the two."""
    started: dict[str, object] = {
        "key": "cell:W9TIES",
        "name": "W9TIES",
        "cwd": GROVE,
        "title": "Join the notes to the grove",
        "standing": "moving",
        "networks": ["repo.core", "repo.notes"],
    }
    mycelium_node.tell("cell", changed=[started])


def clocked(browser: Browser, root: str, at: str) -> tuple[BrowserContext, Page, list[str]]:
    """Open Code on a clock of its own, set to `at` in UTC.

    The clock is set before the page loads so its timers run on it, and every line the page logs
    is kept, with what it throws.
    """
    context = browser.new_context(timezone_id="UTC")
    logged: list[str] = []
    page = context.new_page()
    page.on("console", lambda message: logged.append(f"{message.type}: {message.text}"))
    page.on("pageerror", lambda error: logged.append(f"thrown: {error}"))
    page.clock.install(time=at)
    page.goto(f"{root}code/")
    says_it_stands(page, "live")
    return context, page, logged


def noise(logged: list[str]) -> list[str]:
    """Give the lines of `logged` a page shouldn't have: its warnings, errors and what it threw."""
    return [each for each in logged if each.startswith(("warning:", "error:", "thrown:"))]


def test_code_draws_its_outline_live(code_page: Page) -> None:
    """Live, the active repository is a row, the quiet one is folded and the foot says where."""
    core = repository(code_page, CORE)
    expect(line(core).locator(".name"), "core's row didn't name it").to_have_text("core")
    expect(line(core).locator(".says"), "core's row didn't say what asks").to_contain_text(
        "a check fails, a change waits on a review"
    )
    expect(repository(code_page, NOTES), "a repository at rest had a row").to_have_count(0)
    expect(line(row(code_page, *AT_REST)), "the fold didn't name itself").to_contain_text("At rest")
    rows = code_page.locator("#outline [role=treeitem]")
    expect(rows, "the outline at rest drew more than core and the fold").to_have_count(2)
    expect(code_page.locator("#asof"), "Code didn't say where it read").to_contain_text(
        "Read on kestrel."
    )
    expect(code_page, "the tab didn't count the failing change").to_have_title(
        "Code: 1 thing worth a look"
    )


def both_at_rest(browser: Browser, served: Served, feeds: tuple[StandIn, StandIn]) -> Opened:
    """Code opened with no change and no cell heard, the fold its only row.

    Nothing keeps core active then, so both repositories rest, as when those feeds answer
    last. `feeds` are the repos daemon and the node; the caller closes what this opens.
    """
    repos_daemon, mycelium_node = feeds
    repos_daemon.withhold("change")
    mycelium_node.withhold("cell")
    root, _ = served
    opened = Opened(browser, f"{root}code/", SIZES[-1], "dark")
    try:
        expect(
            line(row(opened.page, *AT_REST)), "the fold didn't hold both repositories"
        ).to_contain_text("2 repositories", timeout=PACE_MS)
    except BaseException:
        opened.close()
        raise
    return opened


def test_the_cursor_opens_on_the_first_row_whichever_feed_answers_first(
    browser: Browser, code_served: Served, repos_daemon: StandIn, mycelium_node: StandIn
) -> None:
    """A row drawn above the cursor before the reader moves it takes the cursor, as the first."""
    opened = both_at_rest(browser, code_served, (repos_daemon, mycelium_node))
    try:
        page = opened.page
        expect(cursor(page), "the cursor wasn't on the only row").to_have_attribute(
            "data-id", named(*AT_REST)
        )
        repos_daemon.answer("change")
        expect(repository(page, CORE), "core's change didn't give it a row").to_be_visible(
            timeout=PACE_MS
        )
        expect(
            cursor(page), "the cursor stayed on the fold, under the first row"
        ).to_have_attribute("data-id", named("repository", CORE))
    finally:
        opened.close()


def test_a_cursor_the_reader_put_stays_on_its_row_when_one_is_drawn_above_it(
    browser: Browser, code_served: Served, repos_daemon: StandIn, mycelium_node: StandIn
) -> None:
    """Once a key has put the cursor on a row, a row drawn above it leaves the cursor there."""
    opened = both_at_rest(browser, code_served, (repos_daemon, mycelium_node))
    try:
        page = opened.page
        # A step with nowhere to go is the reader's all the same: the cursor is where they put it.
        page.keyboard.press("j")
        repos_daemon.answer("change")
        expect(repository(page, CORE), "core's change didn't give it a row").to_be_visible(
            timeout=PACE_MS
        )
        expect(cursor(page), "a row drawn above took the cursor the reader put").to_have_attribute(
            "data-id", named(*AT_REST)
        )
    finally:
        opened.close()


def test_a_press_opens_a_row_in_place_and_a_second_shuts_it(code_page: Page) -> None:
    """A press on a row's line opens it under itself, the outline keeping the keys, and shuts it."""
    core = repository(code_page, CORE)
    outline = code_page.locator("#outline")
    expect(core, "core was open before it was pressed").to_have_attribute("aria-expanded", "false")
    opens(core, "core")
    expect(core, "an open row didn't say so").to_have_attribute("aria-expanded", "true")
    expect(core, "the one row open wasn't the deepest").to_have_class(DEEPEST)
    held = core.locator(":scope > .in[role=group]")
    expect(held, "core opened to no group under its own line").to_have_count(1)
    expect(held.locator(":scope > [role=treeitem]"), "core didn't hold its rows").to_have_count(2)
    expect(held.locator(":scope > .fact"), "core opened with no line of facts").to_have_count(1)
    expect(held.locator(":scope > .ways"), "core opened with no ways out").to_have_count(1)
    expect(outline, "the outline didn't say something is open").to_have_class(
        re.compile(r"\bhas-open\b")
    )
    expect(outline, "a press took the keys from the outline").to_be_focused()
    expect(cursor(code_page), "a press didn't bring the cursor").to_have_attribute(
        "data-id", named("repository", CORE)
    )
    line(core).click()
    expect(core, "a second press didn't shut core").to_have_attribute(
        "aria-expanded", "false", timeout=PACE_MS
    )
    expect(code_page.locator("#outline [role=group]"), "core kept what it held").to_have_count(0)
    expect(outline, "the outline still said something is open").not_to_have_class(
        re.compile(r"\bhas-open\b")
    )


# Whether nothing on the page moves any more: each animation has run to its end, one that holds
# its last frame among them, as a block left folded away does.
SETTLED = "() => document.getAnimations().every((each) => each.playState === 'finished')"
# Whether a block is drawn whole: as tall as what it holds, where one folded away keeps only
# the room under it, and at full strength.
WHOLE_BLOCK = """(block) => ({
  tall: block.getBoundingClientRect().height + 1 >= block.scrollHeight,
  strength: getComputedStyle(block).opacity,
})"""


# Presses the line of each row named, one after another in one turn of the page, so no folding
# can end between two presses, and says which of those rows had a block still folding away as
# each press landed: a move still running that keeps its last frame. It says too whether the
# block under the last row pressed is the element it was before the first press, so that press
# met the very block that folded.
PRESSED_AT_ONCE = """(ids) => {
  const row = (id) =>
    [...document.querySelectorAll("#outline [role=treeitem]")].find(
      (each) => each.dataset.id === id,
    );
  const block = (id) => row(id)?.querySelector(":scope > [role=group]") ?? null;
  const folds = (id) =>
    (block(id)?.getAnimations() ?? []).some(
      (each) => each.playState === "running" && each.effect.getComputedTiming().fill === "forwards",
    );
  const last = block(ids.at(-1));
  const folding = ids.map((id) => {
    const still = [...new Set(ids)].filter(folds);
    row(id)?.querySelector(":scope > :is(.line, .kid)")?.click();
    return still;
  });
  return { folding, same: last !== null && last === block(ids.at(-1)) };
}"""


def pressed_mid_fold(page: Page, pressed: list[str], folding: list[list[str]]) -> None:
    """Press the rows `pressed` at once, each press landing while the blocks `folding` says fold.

    The page has settled first, and the case fails, saying so, where a press met other
    foldings than those, or a block drawn anew: it would then pass whatever the walk did.
    """
    page.wait_for_function(SETTLED)
    met = page.evaluate(PRESSED_AT_ONCE, pressed)
    assert met == {"folding": folding, "same": True}, (
        f"a press didn't land mid-fold on the block that folded, so nothing was shown: {met}"
    )
    page.wait_for_function(SETTLED)


def test_a_row_pressed_again_while_its_block_folds_away_opens_again_whole(
    code_page: Page,
) -> None:
    """A second press landing while a row's block folds away opens it again, its block drawn."""
    core = opens(repository(code_page, CORE), "core")
    name = named("repository", CORE)
    # The first press shuts core, and the second lands as its block folds.
    pressed_mid_fold(code_page, [name, name], [[], [name]])
    expect(core, "the second press didn't open core again").to_have_attribute(
        "aria-expanded", "true"
    )
    drawn = core.locator(":scope > .in[role=group]").evaluate(WHOLE_BLOCK)
    assert drawn == {"tall": True, "strength": "1"}, f"core stood open over nothing: {drawn}"
    expect(code_page, "the address didn't name core, open again").to_have_url(CORE_ADDRESS)


def test_a_row_opened_again_while_it_and_the_row_holding_it_fold_away_is_whole(
    code_page: Page, repos_daemon: StandIn
) -> None:
    """A row shut, then the row holding it, then pressed again, each mid-fold, opens whole."""
    grove = opened_to(code_page, repos_daemon, "tree")
    core = repository(code_page, CORE)
    inner, outer = named("tree", GROVE), named("repository", CORE)
    # The grove shuts, core shuts as the grove's block folds, and the grove's line, still drawn
    # in core's folding block, is pressed as both fold.
    pressed_mid_fold(code_page, [inner, outer, inner], [[], [inner], [inner, outer]])
    for of, what in ((core, "core"), (grove, "the grove")):
        expect(of, f"the last press didn't open {what} again").to_have_attribute(
            "aria-expanded", "true"
        )
        drawn = of.locator(":scope > [role=group]").evaluate(WHOLE_BLOCK)
        assert drawn == {"tall": True, "strength": "1"}, f"{what} stood open over nothing: {drawn}"
    expect(code_page, "the address didn't name the grove, open again").to_have_url(GROVE_ADDRESS)


@pytest.mark.parametrize("key", ["Enter", "ArrowRight"])
def test_a_key_opens_the_row_the_cursor_is_on(code_page: Page, key: str) -> None:
    """Return, or the right arrow, opens the row under the cursor in place."""
    core = repository(code_page, CORE)
    expect(cursor(code_page), "the cursor didn't start on core").to_have_attribute(
        "data-id", named("repository", CORE)
    )
    code_page.keyboard.press(key)
    expect(core, f"{key} didn't open the row under the cursor").to_have_class(OPEN)
    expect(core.locator(":scope > .in"), f"{key} opened core to nothing").to_have_count(1)


def test_the_right_arrow_never_shuts_what_return_does(code_page: Page) -> None:
    """The right arrow on an open row leaves it open, where Return shuts it."""
    core = repository(code_page, CORE)
    code_page.keyboard.press("ArrowRight")
    expect(core, "the right arrow didn't open core").to_have_class(OPEN)
    code_page.keyboard.press("ArrowRight")
    # A shutting row folds away over a moment, so it's given that long to show it stayed.
    code_page.wait_for_function("() => document.getAnimations().length === 0")
    expect(core, "a second right arrow shut core").to_have_class(OPEN)
    code_page.keyboard.press("Enter")
    expect(core, "Return didn't shut the open row").not_to_have_class(OPEN, timeout=PACE_MS)


@pytest.mark.parametrize("key", ["-", "ArrowLeft", "Escape"])
def test_stepping_out_shuts_what_is_open_deepest_one_level_a_press(
    code_page: Page, repos_daemon: StandIn, key: str
) -> None:
    """Each press of a key that steps out shuts the innermost open row, the cursor going to it."""
    grove = opened_to(code_page, repos_daemon, "tree")
    core = repository(code_page, CORE)
    # The cursor is taken elsewhere first, so stepping out is seen to bring it.
    code_page.keyboard.press("G")
    code_page.keyboard.press(key)
    expect(grove, f"{key} didn't shut the grove").not_to_have_class(OPEN, timeout=PACE_MS)
    expect(core, f"{key} shut core with the grove").to_have_class(DEEPEST)
    expect(cursor(code_page), f"{key} didn't take the cursor to the grove").to_have_attribute(
        "data-id", named("tree", GROVE)
    )
    code_page.keyboard.press(key)
    expect(core, f"a second {key} didn't shut core").not_to_have_class(OPEN, timeout=PACE_MS)
    expect(cursor(code_page), f"{key} didn't take the cursor to core").to_have_attribute(
        "data-id", named("repository", CORE)
    )
    expect(code_page.locator("#outline .open"), "something stayed open").to_have_count(0)


def test_minus_lets_go_of_a_name_and_with_nothing_left_goes_up_to_your_sites(
    code_page: Page,
) -> None:
    """Minus lets go of a name being found and stays; pressed again it follows the way home."""
    code_page.keyboard.press("/")
    code_page.locator("#find").fill("notes")
    code_page.keyboard.press("Enter")
    goes_up_on_minus(code_page, ["#finding:not([hidden])"])


def test_stepping_out_shuts_a_row_the_find_hides_and_then_lets_go_of_the_name(
    code_page: Page, repos_daemon: StandIn
) -> None:
    """Stepping out shuts what is open deepest though the find hides it, a level at a press."""
    opened_to(code_page, repos_daemon, "tree")
    find = code_page.locator("#find")
    code_page.keyboard.press("/")
    find.fill("notes")
    expect(repository(code_page, CORE), "the find left core drawn").to_have_count(0)
    code_page.keyboard.press("Enter")
    notes = named("repository", NOTES)
    expect(cursor(code_page), "Return didn't go to notes").to_have_attribute("data-id", notes)
    code_page.keyboard.press("-")
    expect(code_page, "stepping out left the grove open, unseen").to_have_url(CORE_ADDRESS)
    expect(cursor(code_page), "the cursor left the one row drawn").to_have_attribute(
        "data-id", notes
    )
    code_page.keyboard.press("-")
    expect(code_page, "stepping out left core open, unseen").to_have_url(BARE_ADDRESS)
    expect(find, "stepping out let go of the name while a row was open").to_have_value("notes")
    code_page.keyboard.press("Escape")
    expect(find, "Escape with nothing left open kept the name").to_have_value("")
    core = repository(code_page, CORE)
    expect(core, "core wasn't listed again").to_be_visible()
    expect(core, "core came back open").to_have_attribute("aria-expanded", "false")


def test_opening_a_row_shuts_the_one_open_beside_it(code_page: Page, repos_daemon: StandIn) -> None:
    """One way down is open at a time: opening the grove shuts the change open beside it."""
    change = opened_to(code_page, repos_daemon, "change")
    grove = opens(tree(code_page, GROVE), "the grove")
    expect(change, "the change stayed open beside the grove").not_to_have_class(OPEN)
    expect(change.locator("[role=group]"), "the shut change kept its facts").to_have_count(0)
    deepest = code_page.locator("#outline .deepest")
    expect(deepest, "more than one row was the deepest").to_have_count(1)
    expect(deepest, "the grove wasn't the deepest").to_have_attribute(
        "data-id", named("tree", GROVE)
    )
    expect(repository(code_page, CORE), "core, holding the grove, was shut").to_have_class(OPEN)
    expect(grove.locator(":scope > .deep"), "the grove opened to nothing").to_have_count(1)


def test_opening_another_repository_shuts_the_first(code_page: Page) -> None:
    """Opening a repository shuts the one that was open, so one stands open at the top level."""
    core = opens(repository(code_page, CORE), "core")
    line(row(code_page, *AT_REST)).click()
    notes = opens(repository(code_page, NOTES), "notes")
    expect(core, "core stayed open beside notes").not_to_have_class(OPEN)
    expect(code_page.locator("#outline > .open:not(.fold)"), "two stood open").to_have_count(1)
    expect(notes, "notes wasn't the deepest").to_have_class(DEEPEST)


def test_the_fold_at_rest_opens_its_repositories_at_its_own_level(code_page: Page) -> None:
    """The fold at rest opens to rows after it at the top level, and a second press folds them."""
    fold = row(code_page, *AT_REST)
    notes = repository(code_page, NOTES)
    expect(fold, "the fold was open before it was pressed").to_have_attribute(
        "aria-expanded", "false"
    )
    line(fold).click()
    expect(notes, "the fold didn't open to notes").to_be_visible()
    expect(fold, "an open fold didn't say so").to_have_attribute("aria-expanded", "true")
    expect(notes, "notes wasn't a row at the top level").to_have_attribute("aria-level", "1")
    after = code_page.locator("#outline > [role=treeitem]")
    expect(after, "notes wasn't drawn at the fold's own level").to_have_count(3)
    expect(after.last, "notes wasn't drawn after the fold").to_have_attribute(
        "data-id", named("repository", NOTES)
    )
    expect(fold.locator("[role=treeitem], [role=group]"), "the fold held its rows").to_have_count(0)
    expect(notes, "a repository at rest wasn't marked as resting").to_have_class(
        re.compile(r"\bresting\b")
    )
    expect(line(notes).locator(".says"), "notes didn't say its size").to_contain_text("1 checkout")
    expect(code_page.locator("#outline"), "the fold took the keys").to_be_focused()
    line(fold).click()
    expect(notes, "a second press didn't fold notes away").to_have_count(0)


def test_a_repository_at_rest_that_is_open_goes_with_its_fold(code_page: Page) -> None:
    """Folding those at rest shuts the one of them that is open, so nothing is open unseen."""
    fold = row(code_page, *AT_REST)
    line(fold).click()
    opens(repository(code_page, NOTES), "notes")
    expect(code_page, "the address didn't name notes").to_have_url(NOTES_ADDRESS)
    line(fold).click()
    expect(repository(code_page, NOTES), "folding left notes drawn").to_have_count(0)
    expect(
        code_page.locator("#outline"), "the outline still said something is open"
    ).not_to_have_class(re.compile(r"\bhas-open\b"))
    expect(code_page, "the address still named notes, folded away").to_have_url(BARE_ADDRESS)


def test_a_repositorys_resting_trees_open_from_their_fold_at_its_level(code_page: Page) -> None:
    """A repository's resting trees stand behind one fold, which opens them beside itself."""
    core = opens(repository(code_page, CORE), "core")
    trees = core.locator(".tree")
    expect(trees, "core's resting trees were drawn before they were asked for").to_have_count(0)
    fold = row(code_page, *RESTING_TREES)
    expect(line(fold), "the fold didn't count core's resting trees").to_contain_text(
        "2 trees resting"
    )
    line(fold).click()
    expect(trees, "the fold didn't open both resting trees").to_have_count(2)
    level = fold.get_attribute("aria-level") or ""
    for each in trees.all():
        expect(each, "a tree wasn't drawn at its fold's level").to_have_attribute(
            "aria-level", level
        )
    expect(
        core.locator(":scope > .in > .tree"), "the trees weren't beside their fold"
    ).to_have_count(2)
    expect(core, "opening a fold shut the repository holding it").to_have_class(DEEPEST)
    expect(code_page.locator("#outline"), "the fold took the keys").to_be_focused()


def test_the_address_follows_what_is_open_and_a_reload_opens_it_again(
    code_page: Page, repos_daemon: StandIn
) -> None:
    """The address names what is open, adds no step to Back, reopens on a reload and ends bare."""
    steps = code_page.evaluate("() => history.length")
    expect(code_page, "the address named something at rest").to_have_url(BARE_ADDRESS)
    opened_to(code_page, repos_daemon, "repository")
    expect(code_page, "the address didn't name core once open").to_have_url(CORE_ADDRESS)
    opens(tree(code_page, GROVE), "the grove")
    expect(code_page, "the address didn't name the grove once open").to_have_url(GROVE_ADDRESS)
    assert code_page.evaluate("() => history.length") == steps, "opening added a step to Back"
    code_page.reload()
    says_it_stands(code_page, "live")
    grove = tree(code_page, GROVE)
    expect(grove, "the reload didn't open the grove again").to_have_class(DEEPEST, timeout=PACE_MS)
    expect(repository(code_page, CORE), "the reload didn't open core again").to_have_class(OPEN)
    expect(cursor(code_page), "the reload left the cursor off what it opened").to_have_attribute(
        "data-id", named("tree", GROVE)
    )
    code_page.keyboard.press("-")
    expect(code_page, "stepping out didn't name core").to_have_url(CORE_ADDRESS)
    code_page.keyboard.press("-")
    expect(code_page, "the address named something once all was shut").to_have_url(BARE_ADDRESS)


def test_a_deep_link_opens_its_tree_from_behind_its_fold(
    browser: Browser, code_served: Served
) -> None:
    """A link to a resting tree opens it in its repository, listed though its season is folded."""
    root, _ = code_served
    opened = Opened(browser, f"{root}code/{OLD_LINK}", SIZES[-1], "dark")
    try:
        page = opened.page
        says_it_stands(page, "live")
        old = tree(page, OLD)
        expect(old, "the link didn't open its tree").to_have_class(DEEPEST, timeout=PACE_MS)
        expect(repository(page, CORE), "the link didn't open the tree's repository").to_have_class(
            OPEN
        )
        expect(cursor(page), "the link left the cursor off its tree").to_have_attribute(
            "data-id", named("tree", OLD)
        )
        expect(line(row(page, *RESTING_TREES)), "the other tree left its fold").to_contain_text(
            "1 tree resting"
        )
        expect(tree(page, GROVE), "the link unfolded a tree it doesn't name").to_have_count(0)
    finally:
        opened.close()


def test_a_deep_link_opens_a_repository_at_rest_and_its_fold(
    browser: Browser, code_served: Served
) -> None:
    """A link to a repository at rest opens the fold it stands behind, and the repository."""
    root, _ = code_served
    opened = Opened(browser, f"{root}code/#repo=notes", SIZES[-1], "dark")
    try:
        page = opened.page
        says_it_stands(page, "live")
        notes = repository(page, NOTES)
        expect(notes, "the link didn't open notes").to_have_class(DEEPEST, timeout=PACE_MS)
        expect(row(page, *AT_REST), "the link left the fold shut").to_have_attribute(
            "aria-expanded", "true"
        )
        expect(cursor(page), "the link left the cursor off notes").to_have_attribute(
            "data-id", named("repository", NOTES)
        )
    finally:
        opened.close()


# Keeps every way out a press or a key takes, as its key and where it leads, and takes none of
# them, so the page is never left and a link the browser has no program for opens nothing.
WAYS_KEPT = """() => {
  globalThis.taken = [];
  addEventListener("click", (event) => {
    const way = event.target instanceof Element ? event.target.closest("a[data-way]") : null;
    if (way !== null) {
      globalThis.taken.push([way.dataset.way, way.getAttribute("href")]);
      event.preventDefault();
    }
  }, { capture: true });
}"""
# The keys that take a way out, as the list of keys names them.
WAY_KEYS = ["o", "r", "w", "m"]
# The ways out each kind of thing opens with, by the key each wears: a repository's row in the
# launcher and its place on GitHub, a change's and a tree's change there, and a cell's row in
# the launcher, its own window and its home on the map.
WAYS = {
    "repository": {"o": f"mycelium:repository/{CORE}", "r": "https://github.com/owl/core"},
    "change": {"r": PULL},
    "tree": {"r": PULL},
    "cell": {
        "o": f"mycelium:cell/{CELL}@kestrel",
        "w": f"mycelium:cell/{CELL}@kestrel/go",
        "m": f"../{CELL_HOME}",
    },
}


@pytest.mark.parametrize("thing", list(WAYS))
def test_each_way_out_of_what_is_open_leads_where_it_says_and_its_key_takes_it(
    code_page: Page, repos_daemon: StandIn, thing: str
) -> None:
    """What is open deepest ends on its ways out, each leading where it says and taken by a key."""
    opened = opened_to(code_page, repos_daemon, thing)
    ways = code_page.locator("#outline .ways")
    expect(ways, "ways out were drawn on more than the deepest row").to_have_count(1)
    links = opened.locator(":scope > [role=group] > .ways a[data-way]")
    expect(links, f"the {thing} didn't open with its ways out").to_have_count(len(WAYS[thing]))
    drawn = {each.get_attribute("data-way"): each.get_attribute("href") for each in links.all()}
    assert drawn == WAYS[thing], f"the {thing}'s ways out lead to {drawn}, not {WAYS[thing]}"
    for each in links.all():
        key = each.get_attribute("data-way") or ""
        expect(each.locator("kbd"), f"the way {key} didn't wear its key").to_have_text(key)
    address = code_page.url
    code_page.evaluate(WAYS_KEPT)
    for key in WAY_KEYS:
        code_page.keyboard.press(key)
    taken = code_page.evaluate("() => globalThis.taken")
    wanted = [[key, WAYS[thing][key]] for key in WAY_KEYS if key in WAYS[thing]]
    assert taken == wanted, f"the keys {WAY_KEYS} on the {thing} took {taken}, not {wanted}"
    assert code_page.url == address, f"a way out's key left the page for {code_page.url}"


def test_slash_finds_repositories_by_name_and_return_goes_to_the_first(code_page: Page) -> None:
    """The find shows on /, narrows the outline to the names holding it, and Return goes to one."""
    finding, find = code_page.locator("#finding"), code_page.locator("#find")
    expect(finding, "the find stood at rest").to_be_hidden()
    code_page.keyboard.press("/")
    expect(find, "/ didn't take the keys to the find").to_be_focused()
    # Every letter typed is the find's: o, r and m take ways out anywhere else.
    code_page.keyboard.type("not")
    expect(find, "the find didn't take what was typed").to_have_value("not")
    rows = code_page.locator("#outline [role=treeitem]")
    expect(rows, "the find didn't narrow the outline to notes").to_have_count(1)
    expect(rows.first, "the find didn't find notes, at rest").to_have_attribute(
        "data-id", named("repository", NOTES)
    )
    find.fill("zebra")
    expect(rows, "a name nothing holds left rows drawn").to_have_count(0)
    expect(code_page.locator("#outline .empty"), "nothing found wasn't said").to_have_text(
        "No repository is named like zebra."
    )
    find.fill("owl")
    expect(rows.first, "the find didn't read a repository's owner").to_have_attribute(
        "data-id", named("repository", CORE)
    )
    code_page.keyboard.press("Enter")
    expect(code_page.locator("#outline"), "Return left the keys in the find").to_be_focused()
    expect(cursor(code_page), "Return didn't go to the first found").to_have_attribute(
        "data-id", named("repository", CORE)
    )
    expect(finding, "the find hid while it still holds a name").to_be_visible()
    expect(rows, "Return let go of what was found").to_have_count(1)


@pytest.mark.parametrize("held", ["the find", "the outline"])
def test_escape_lets_go_of_what_was_found(code_page: Page, held: str) -> None:
    """Escape, in the find or on the outline with nothing open, lists every row again."""
    finding, find = code_page.locator("#finding"), code_page.locator("#find")
    code_page.keyboard.press("/")
    find.fill("notes")
    rows = code_page.locator("#outline [role=treeitem]")
    expect(rows.first, "the find didn't find notes").to_have_attribute(
        "data-id", named("repository", NOTES)
    )
    if held == "the outline":
        code_page.keyboard.press("Enter")
        expect(code_page.locator("#outline"), "Return left the keys in the find").to_be_focused()
    code_page.keyboard.press("Escape")
    expect(repository(code_page, CORE), "Escape didn't list core again").to_be_visible()
    expect(row(code_page, *AT_REST), "Escape didn't fold those at rest again").to_be_visible()
    expect(repository(code_page, NOTES), "Escape left notes out of its fold").to_have_count(0)
    expect(find, "Escape left the name in the find").to_have_value("")
    expect(finding, "Escape left the find standing").to_be_hidden()
    expect(code_page.locator("#outline"), "Escape dropped the keys").to_be_focused()


# What boxes the find once it's shown: a fill, a shadow, or an edge anywhere but under it.
FIND_BOXED = """() => {
  const style = getComputedStyle(document.querySelector("#find"));
  const edged = ["Top", "Right", "Left"].filter(
    (side) => Number.parseFloat(style[`border${side}Width`]) > 0,
  );
  return {
    fill: style.backgroundColor,
    image: style.backgroundImage,
    shadow: style.boxShadow,
    edged,
    under: Number.parseFloat(style.borderBottomWidth),
  };
}"""


def test_the_find_is_one_line_with_no_box_round_it(code_page: Page) -> None:
    """Shown, the find is words over one line: no fill, no shadow and no edge but the one under."""
    code_page.keyboard.press("/")
    expect(code_page.locator("#find"), "/ didn't show the find").to_be_visible()
    said = code_page.evaluate(FIND_BOXED)
    assert said["fill"] == code_page.evaluate(CLEAR), f"the find paints a fill: {said}"
    assert said["image"] == "none", f"the find paints a ground: {said}"
    assert said["shadow"] == "none", f"the find paints a shadow: {said}"
    assert said["edged"] == [], f"the find draws an edge beside the one under it: {said}"
    assert said["under"] > 0, f"the find draws no line under its words: {said}"


def test_the_keys_step_the_cursor_through_every_row_in_reading_order(
    code_page: Page, repos_daemon: StandIn
) -> None:
    """The cursor steps row by row through what is drawn, whatever level, and to either end."""
    opened_to(code_page, repos_daemon, "tree")
    order = [
        named("repository", CORE),
        named("change", CORE, CHANGE),
        named("tree", GROVE),
        named("cell", named("tree", GROVE), CELL),
        named(*RESTING_TREES),
        named(*AT_REST),
    ]
    rows = code_page.locator("#outline [role=treeitem]")
    expect(rows, "the outline didn't draw the rows to step through").to_have_count(len(order))
    here = cursor(code_page)
    code_page.keyboard.press("g")
    expect(here, "g didn't go to the first row").to_have_attribute("data-id", order[0])
    for key, back in (("j", "k"), ("ArrowDown", "ArrowUp")):
        for each in order[1:]:
            code_page.keyboard.press(key)
            expect(here, f"{key} didn't step to the next row").to_have_attribute("data-id", each)
        code_page.keyboard.press(key)
        expect(here, f"{key} stepped past the last row").to_have_attribute("data-id", order[-1])
        for each in reversed(order[:-1]):
            code_page.keyboard.press(back)
            expect(here, f"{back} didn't step to the row before").to_have_attribute("data-id", each)
    for last, first in (("G", "g"), ("End", "Home")):
        code_page.keyboard.press(last)
        expect(here, f"{last} didn't go to the last row").to_have_attribute("data-id", order[-1])
        code_page.keyboard.press(first)
        expect(here, f"{first} didn't go to the first row").to_have_attribute("data-id", order[0])
    expect(here, "the cursor's row wasn't said as selected").to_have_attribute(
        "aria-selected", "true"
    )
    expect(
        code_page.locator("#outline"), "the outline didn't name the cursor's row"
    ).to_have_attribute("aria-activedescendant", here.get_attribute("id") or "")
    expect(code_page.locator('#outline [aria-selected="true"]'), "two rows held it").to_have_count(
        1
    )


# Where each row's line stands and how tall it is, which the cursor moving must not change.
LINES = """() => [...document.querySelectorAll("#outline [role=treeitem] > :is(.line, .kid)")]
  .map((each) => {
    const box = each.getBoundingClientRect();
    return [box.left, box.top + scrollY, box.width, box.height];
  })"""


def test_stepping_the_cursor_moves_no_row(code_page: Page, repos_daemon: StandIn) -> None:
    """The cursor stepping through an opened outline leaves every row where it stood."""
    opened_to(code_page, repos_daemon, "tree")
    code_page.wait_for_function("() => document.getAnimations().length === 0")
    rows = code_page.locator("#outline [role=treeitem]")
    before = code_page.evaluate(LINES)
    code_page.keyboard.press("g")
    for at in range(1, rows.count()):
        code_page.keyboard.press("j")
        expect(rows.nth(at), "j didn't step to the next row").to_have_class(re.compile(r"\bhere\b"))
        assert code_page.evaluate(LINES) == before, f"stepping to row {at} moved the rows"


def middle_of(drawn: Locator) -> tuple[int, int]:
    """Give the point in the middle of `drawn`, on whole pixels, as a pointer's place is told."""
    box = drawn.bounding_box()
    assert box is not None, f"{drawn} wasn't drawn to point at"
    return round(box["x"] + box["width"] / 2), round(box["y"] + box["height"] / 2)


def test_a_pointer_moved_onto_a_row_gives_it_the_cursor_as_a_key_does(code_page: Page) -> None:
    """A pointer that moves onto a row's line puts the cursor there, with nothing pressed."""
    fold = row(code_page, *AT_REST)
    expect(cursor(code_page), "the cursor didn't start on core").to_have_attribute(
        "data-id", named("repository", CORE)
    )
    code_page.mouse.move(*middle_of(line(fold)))
    expect(cursor(code_page), "the pointer didn't bring the cursor").to_have_attribute(
        "data-id", named(*AT_REST)
    )
    expect(fold, "a row pointed at was opened").to_have_attribute("aria-expanded", "false")
    expect(fold, "the pointer's cursor came in as one that had stayed").not_to_have_class(STAYED)
    expect(code_page.locator("#outline .here"), "two rows held the cursor").to_have_count(1)


# Tells the outline of a pointer's move at a point, as a browser does for a pointer that sits
# still while the page under it is drawn again or scrolls: a move that goes nowhere.
MOVE_TOLD = """([x, y]) => {
  const under = document.elementFromPoint(x, y);
  under.dispatchEvent(
    new PointerEvent("pointermove", { clientX: x, clientY: y, bubbles: true, composed: true }),
  );
  return under.closest("[role=treeitem]")?.dataset.id ?? null;
}"""


def test_a_pointer_sitting_still_while_the_page_redraws_takes_no_cursor(
    code_page: Page, repos_daemon: StandIn
) -> None:
    """A move told of a pointer that hasn't moved leaves the cursor where a key put it."""
    fold = row(code_page, *AT_REST)
    at = middle_of(line(fold))
    code_page.mouse.move(*at)
    expect(cursor(code_page), "the pointer didn't bring the cursor").to_have_attribute(
        "data-id", named(*AT_REST)
    )
    code_page.keyboard.press("k")
    expect(cursor(code_page), "k didn't take the cursor to core").to_have_attribute(
        "data-id", named("repository", CORE)
    )
    redrawn(code_page, repos_daemon)
    under = code_page.evaluate(MOVE_TOLD, list(at))
    assert under == named(*AT_REST), f"the pointer sat over {under}, not the fold, proving nothing"
    expect(cursor(code_page), "a pointer that sat still took the cursor").to_have_attribute(
        "data-id", named("repository", CORE)
    )
    # The same pointer, moved a little along the same row, is the reader's again.
    code_page.mouse.move(at[0] + 2, at[1])
    expect(cursor(code_page), "the pointer, moved, didn't bring the cursor").to_have_attribute(
        "data-id", named(*AT_REST)
    )


# What brings the sprig in on the row the cursor is on: the animation its margin's mark runs.
SPRIG_COMES = """() => {
  const line = document.querySelector("#outline .here > :is(.line, .kid)");
  return getComputedStyle(line, "::before").animationName;
}"""


def test_a_redraw_replays_no_arrival_and_keeps_the_cursor_and_the_keys(
    code_page: Page, repos_daemon: StandIn
) -> None:
    """Drawn again under the reader, the cursor's row is marked as stayed and its sprig is still."""
    outline = code_page.locator("#outline")
    outline.focus()
    code_page.keyboard.press("j")
    here = cursor(code_page)
    expect(here, "j didn't step to the fold").to_have_attribute("data-id", named(*AT_REST))
    expect(here, "a cursor a key moved was marked as one that stayed").not_to_have_class(STAYED)
    came = code_page.evaluate(SPRIG_COMES)
    assert came == "sprig-in", f"the sprig of a cursor a key moved ran {came}, not its arrival"
    redrawn(code_page, repos_daemon)
    expect(here, "the redraw moved the cursor").to_have_attribute("data-id", named(*AT_REST))
    expect(here, "the redraw didn't mark the cursor as one that stayed").to_have_class(STAYED)
    came = code_page.evaluate(SPRIG_COMES)
    assert came == "none", f"the redraw ran {came} on the sprig again"
    expect(outline, "the redraw took the keys from the outline").to_be_focused()
    expect(outline, "the redraw left the outline naming no row").to_have_attribute(
        "aria-activedescendant", here.get_attribute("id") or ""
    )


def test_a_key_tapped_in_the_list_of_keys_does_what_pressing_it_does(code_page: Page) -> None:
    """A key tapped in the list the head's Keys opens closes the list and acts as typed."""
    here = cursor(code_page)
    expect(here, "the cursor didn't start on core").to_have_attribute(
        "data-id", named("repository", CORE)
    )
    head = code_page.locator(".page-head")
    expect(head.locator(".switch"), "the head still shows the switch").to_have_count(0)
    control, keys = head.locator("button.way-keys"), code_page.locator("#keys")
    control.click()
    expect(keys, "the head's Keys didn't show the keys").to_be_visible()
    expect(keys.locator(".switch"), "the list of keys doesn't hold the switch").to_be_visible()
    listed(code_page, "j").click()
    expect(keys, "a tapped j left the list of keys open over the step").to_be_hidden()
    expect(here, "a tapped j didn't step to the next row").to_have_attribute(
        "data-id", named(*AT_REST)
    )
    expect(code_page.locator("#outline"), "the outline didn't take the keys back").to_be_focused()
    control.click()
    listed(code_page, "k").click()
    expect(here, "a tapped k didn't step back").to_have_attribute(
        "data-id", named("repository", CORE)
    )
    control.click()
    listed(code_page, "/").click()
    expect(keys, "a tapped / left the list of keys open over the find").to_be_hidden()
    expect(
        code_page.locator("#find"), "a tapped / didn't take the keys to the find"
    ).to_be_focused()


def test_return_on_a_key_in_the_list_of_keys_presses_only_that_key(code_page: Page) -> None:
    """Return on a key in the list does that key's act alone, and on Return opens the row."""
    core = repository(code_page, CORE)
    expect(cursor(code_page), "the cursor didn't start on core").to_have_attribute(
        "data-id", named("repository", CORE)
    )
    control = code_page.locator(".page-head button.way-keys")
    control.click()
    # Core is the first row, so a pressed k keeps the cursor on it.
    listed(code_page, "k").focus()
    code_page.keyboard.press("Enter")
    expect(code_page.locator("#keys"), "Return on k left the list open").to_be_hidden()
    expect(cursor(code_page), "Return on k moved off core").to_have_attribute(
        "data-id", named("repository", CORE)
    )
    expect(core, "Return on k opened the row too").to_have_attribute("aria-expanded", "false")
    control.click()
    listed(code_page, "Return").focus()
    code_page.keyboard.press("Enter")
    expect(core, "Return on the list's Return didn't open the row").to_have_class(OPEN)
    expect(code_page.locator("#outline"), "the row opened lost the keys").to_be_focused()


def test_tab_reaches_the_keys_in_the_list_of_keys_once(code_page: Page) -> None:
    """The keys the list offers are one stop for Tab, stepped by the arrows, Home and End."""
    code_page.locator(".page-head button.way-keys").click()
    keys = code_page.locator("#keys dt [role=button]")
    expect(keys, "the list's keys weren't made pressable").to_have_text(
        ["j", "k", "g", "G", "Return", "-", "/", "o", "r", "w", "m", "y"]
    )
    told = code_page.locator("#keys dt kbd:not([role=button])")
    expect(told, "a key that only names one was offered to a tap").to_have_text(["Esc", "?", "F1"])
    # The outline's cursor stands on its first row, so a key that let End through to it would
    # move it.
    here = cursor(code_page)
    expect(here, "the cursor didn't stand on the first row").to_have_attribute(
        "data-id", named("repository", CORE)
    )
    keys.first.focus()
    code_page.keyboard.press("ArrowRight")
    expect(keys.nth(1), "the right arrow didn't move to the next key").to_be_focused()
    code_page.keyboard.press("End")
    expect(keys.last, "End didn't move to the last key").to_be_focused()
    expect(here, "End on a key moved the outline's cursor too").to_have_attribute(
        "data-id", named("repository", CORE)
    )
    keys.nth(2).focus()
    code_page.keyboard.press("Home")
    expect(keys.first, "Home didn't move to the first key").to_be_focused()
    # A chord is the browser's or the reader's, never a step between the keys, nor the page's.
    code_page.keyboard.press("Alt+ArrowRight")
    expect(keys.first, "a key took Alt with the arrow as its own step").to_be_focused()
    code_page.keyboard.press("Shift+ArrowRight")
    expect(keys.first, "Shift with an arrow on a key went to the page").to_be_focused()
    code_page.keyboard.press("ArrowRight")
    code_page.keyboard.press("Tab")
    left = code_page.evaluate("() => document.activeElement.closest('#keys dt') === null")
    assert left, "Tab stopped on a second key in the list of keys"
    code_page.keyboard.press("Shift+Tab")
    expect(keys.nth(1), "Tab back didn't come to the key last left").to_be_focused()


def test_the_ways_home_and_to_the_keys_stand_on_the_marks_line_with_no_strip_over_the_page(
    code_page: Page,
) -> None:
    """The head's two ways out are words at the end of the mark's line, and no strip is drawn."""
    crest = code_page.locator(".page-head > .crest-line")
    home, keys = crest.locator("a.way-home"), crest.locator("button.way-keys")
    expect(home, "the mark's line holds no way home").to_have_text("Your Sites")
    expect(home, "the way home doesn't lead to the sites' root").to_have_attribute("href", "../")
    expect(keys, "the mark's line holds no Keys").to_have_text("Keys ?")
    expect(keys.locator("kbd"), "Keys doesn't wear its key").to_have_text("?")
    expect(crest.locator(".crest-mark svg"), "the line holds no mark").to_be_visible()
    held = crest.bounding_box()
    assert held is not None, "the mark's line wasn't drawn"
    for name, way in (("the way home", home), ("Keys", keys)):
        box = way.bounding_box()
        assert box is not None, f"{name} wasn't drawn"
        assert box["y"] >= held["y"] - 1, f"{name} starts above the mark's line: {box} in {held}"
        foot = box["y"] + box["height"]
        assert foot <= held["y"] + held["height"] + 1, f"{name} runs under the mark's line: {box}"
    expect(code_page.locator("nav.sites-strip"), "a strip is drawn over the page").to_have_count(0)
    expect(
        code_page.locator(".page-head .eyebrow, .page-head .lede, .page-head .standing"),
        "the head still draws an eyebrow, a lede or a standing line",
    ).to_have_count(0)


def test_a_tree_written_now_puts_its_repository_in_leaf(
    code_page: Page, repos_daemon: StandIn
) -> None:
    """A tree written now gives its repository's crown a leaf and lists the tree out of its fold."""
    core = repository(code_page, CORE)
    crown = line(core).locator(".crown")
    expect(crown, "a crown with no tree written this week stood in leaf").not_to_have_class(
        re.compile(r"\bgrows\b")
    )
    grove_written_now(repos_daemon)
    expect(crown, "a tree written now left the crown bare").to_have_class(
        re.compile(r"\bgrows\b"), timeout=PACE_MS
    )
    expect(crown.locator(".leaf.today"), "the crown drew no leaf for the tree").to_have_count(1)
    opens(core, "core")
    grove = tree(code_page, GROVE)
    expect(grove, "the tree written now stayed behind the resting fold").to_have_class(
        re.compile(r"\btoday\b")
    )
    expect(
        line(grove).get_by_role("img"), "the tree's leaf didn't say its season"
    ).to_have_attribute("aria-label", "written today")
    expect(line(row(code_page, *RESTING_TREES)), "the fold still counted it").to_contain_text(
        "1 tree resting"
    )


def test_a_repository_written_now_leaves_the_fold_for_a_row_of_its_own(
    code_page: Page, repos_daemon: StandIn
) -> None:
    """A repository at rest that is written becomes active: a row of its own, and no fold left."""
    repos_daemon.tell("repository", changed=[{"key": f"repository:{NOTES}", "written_at": now()}])
    notes = repository(code_page, NOTES)
    expect(notes, "notes, written now, got no row").to_be_visible(timeout=PACE_MS)
    expect(notes, "notes was still drawn as resting").not_to_have_class(re.compile(r"\bresting\b"))
    expect(line(notes).locator(".says"), "notes didn't say it was written").to_contain_text(
        "written this week"
    )
    expect(row(code_page, *AT_REST), "a fold stood with nothing at rest").to_have_count(0)


def test_a_repository_that_goes_leaves_the_outline(code_page: Page, repos_daemon: StandIn) -> None:
    """A repository the daemon no longer holds is drawn no more, and the others stay."""
    line(row(code_page, *AT_REST)).click()
    notes = repository(code_page, NOTES)
    expect(notes, "Code drew no row for notes").to_be_visible()
    repos_daemon.tell("repository", gone=[f"repository:{NOTES}"])
    expect(notes, "the gone repository was still drawn").to_have_count(0, timeout=PACE_MS)
    expect(row(code_page, *AT_REST), "the fold stayed with nothing at rest").to_have_count(0)
    expect(repository(code_page, CORE), "the one left went too").to_be_visible()


def test_a_repositorys_weight_and_due_upkeep_are_said(code_page: Page) -> None:
    """A repository's row says its upkeep is due, and opened, its facts say what it weighs."""
    core = repository(code_page, CORE)
    # Only core's checkout weighs anything, reckoned from one folder, and git
    # would gather it now.
    expect(line(core).locator(".says"), "core's due upkeep wasn't said").to_contain_text(
        "upkeep due"
    )
    opens(core, "core")
    expect(core.locator(":scope > .in > .fact"), "core's facts didn't say why").to_contain_text(
        "about 2.5 GB in git: 7,168 loose, 11 packs; git's upkeep is due"
    )


def test_what_works_in_a_repository_is_said(code_page: Page, repos_daemon: StandIn) -> None:
    """The facts of a repository and of a tree say what works in each, and a quiet one's none."""
    # Three of Ada's processes work in core, one in its checkout and two in the grove, and
    # nothing works in notes, whose facts stay quiet.
    grove = opened_to(code_page, repos_daemon, "tree")
    core = repository(code_page, CORE)
    expect(core.locator(":scope > .in > .fact"), "what works in core wasn't said").to_contain_text(
        "40% of a core, 1.3 GB of memory"
    )
    expect(grove.locator(":scope > .deep > .fact"), "the grove's use wasn't said").to_contain_text(
        "2 processes: 30% of a core, 1.0 GB of memory"
    )
    line(row(code_page, *AT_REST)).click()
    notes = opens(repository(code_page, NOTES), "notes")
    facts = notes.locator(":scope > .in > .fact")
    expect(facts, "notes opened with no facts").to_contain_text("~/src/notes")
    expect(facts, "notes said a use").not_to_contain_text("memory")


def test_a_checkout_a_cell_works_in_is_a_row_opened_to_its_weight_and_use(
    code_page: Page, mycelium_node: StandIn
) -> None:
    """A checkout a cell works in is a row of its own, opened to the cell, its weight and use."""
    started: dict[str, object] = {
        "key": "cell:K7TRNK",
        "name": "K7TRNK",
        "cwd": CHECKOUT,
        "title": "Mind the trunk",
        "standing": "moving",
        "networks": ["repo.core"],
    }
    mycelium_node.tell("cell", changed=[started])
    core = opens(repository(code_page, CORE), "core")
    checkout = row(code_page, "checkout", CHECKOUT)
    expect(checkout, "the checkout a cell works in got no row").to_be_visible(timeout=PACE_MS)
    expect(
        line(checkout).locator(".what"), "the checkout's row didn't say its folder"
    ).to_have_text("~/src/core")
    expect(
        line(checkout).locator(".says"), "the checkout's row didn't say its branch"
    ).to_have_text("on main")
    expect(
        core.locator(":scope > .in > .fact"), "core's facts said its checkout too"
    ).not_to_contain_text("~/src/core")
    opens(checkout, "the checkout")
    expect(checkout.locator(".cell"), "the checkout didn't hold its cell").to_contain_text("K7TRNK")
    facts = checkout.locator(":scope > .deep > .fact")
    expect(facts, "the checkout's weight wasn't said").to_contain_text(
        "about 2.5 GB in git: 7,168 loose, 11 packs; git's upkeep is due"
    )
    expect(facts, "the checkout's use wasn't said").to_contain_text(
        "1 process: 10% of a core, 300 MB of memory"
    )


def test_a_cell_at_work_is_drawn_in_its_tree(code_page: Page, repos_daemon: StandIn) -> None:
    """A cell at work is counted on its tree's row and, the tree opened, is a row inside it."""
    grove = opened_to(code_page, repos_daemon, "tree")
    expect(line(grove).locator(".says"), "the grove didn't count its cell").to_contain_text(
        "1 cell at work"
    )
    at_work = cell(code_page, CELL)
    expect(at_work, "the cell wasn't a row inside its tree").to_have_attribute("aria-level", "3")
    expect(line(at_work).locator(".what"), "the cell's row didn't name it").to_have_text(CELL)
    expect(line(at_work).locator(".says"), "the cell's row didn't say its title").to_have_text(
        "Draw the grove"
    )
    opens(at_work, "the cell")
    expect(
        at_work.locator(":scope > .deep > .fact"), "the cell's facts weren't said"
    ).to_contain_text("moving · in ~/trees/grove/modules")


def cell_home(page: Page, name: str = CELL) -> Locator:
    """Find the line of the cell `name`'s row in the grove where it links to the cell's home."""
    return line(cell(page, name)).and_(page.locator(f'a[href="../{CELLS_SITE}#cell={name}"]'))


def test_a_cell_at_work_links_to_its_home_on_the_map(
    code_page: Page, repos_daemon: StandIn
) -> None:
    """A cell's row is a link to its home on the site that claims cells."""
    opened_to(code_page, repos_daemon, "tree")
    expect(cell_home(code_page), "the cell at work wasn't linked to its home").to_contain_text(
        CELL, timeout=PACE_MS
    )


def test_a_home_without_its_rows_has_cells_linked_by_its_record(
    code_opened: Opened, repos_daemon: StandIn, tmp_path: Path
) -> None:
    """Where the home lists no rows apart, its record's cells row links a cell home."""
    # A home from before it listed its rows apart keeps every row in its record.
    documents = tmp_path / "documents"
    (documents / "rows.json").unlink()
    (documents / "sites.json").write_text(json.dumps(SITES))
    code_opened.expecting("the server responded with a status of 404")
    code_page = code_opened.page
    code_page.reload()
    reads_whole(code_page)
    opened_to(code_page, repos_daemon, "tree")
    expect(cell_home(code_page), "a record's cells row didn't link the cell home").to_contain_text(
        CELL, timeout=PACE_MS
    )


def test_a_cell_is_linked_home_by_its_sites_pattern(
    code_page: Page, repos_daemon: StandIn, tmp_path: Path
) -> None:
    """A site that says its cells' homes as a pattern, keeping no record, links a cell home."""
    # The page first opened reads the cells' record, so it's let finish before the record goes,
    # or its read is answered not found and the page logs it.
    opened_to(code_page, repos_daemon, "tree")
    home = cell_home(code_page)
    expect(home, "the record didn't link the cell home").to_contain_text(CELL, timeout=PACE_MS)
    # A site whose every cell has its page there says so as a pattern, keeping no record.
    documents = tmp_path / "documents"
    (documents / CELLS_SITE / "homes.json").unlink()
    pattern = sites_homing_cells([{"kind": "cell", "address": "#cell={name}"}])
    (documents / "rows.json").write_text(json.dumps(pattern))
    # The address names the grove, so the reload opens it again.
    code_page.reload()
    says_it_stands(code_page, "live")
    expect(home, "the pattern didn't link the cell home").to_contain_text(CELL, timeout=PACE_MS)


def test_a_cell_that_starts_once_code_is_open_links_to_its_home(
    code_page: Page, repos_daemon: StandIn, mycelium_node: StandIn, tmp_path: Path
) -> None:
    """A cell started later is drawn at once and linked home once its site lists it."""
    grove = opened_to(code_page, repos_daemon, "tree")
    expect(cell_home(code_page), "the cell at work wasn't linked home").to_contain_text(
        CELL, timeout=PACE_MS
    )
    started: dict[str, object] = {
        "key": "cell:Q3NEWS",
        "name": "Q3NEWS",
        "cwd": f"{GROVE}/modules",
        "title": "Weigh the grove",
        "standing": "moving",
        "networks": ["repo.core"],
    }
    mycelium_node.tell("cell", changed=[started])
    # The cell is drawn before its site lists it, so the ask its start brings finds no home,
    # and its row is pressed rather than followed.
    later = cell(code_page, "Q3NEWS")
    expect(later, "the cell that started wasn't drawn").to_be_visible(timeout=PACE_MS)
    expect(line(grove).locator(".says"), "the grove didn't count both cells").to_contain_text(
        "2 cells at work"
    )
    things = [
        {"kind": "cell", "key": key, "name": key, "address": f"{CELLS_SITE}#cell={key}"}
        for key in (CELL, "Q3NEWS")
    ]
    (tmp_path / "documents" / CELLS_SITE / "homes.json").write_text(json.dumps({"things": things}))
    # Code asks again 2 s after, then 4 s and 8 s, so the link lands within the third wait.
    expect(
        cell_home(code_page, "Q3NEWS"), "a cell that started later wasn't linked home"
    ).to_contain_text("Q3NEWS", timeout=ASKED_AGAIN_MS)


def test_a_cell_joining_two_repositories_is_said_on_their_facts(
    code_page: Page, repos_daemon: StandIn, mycelium_node: StandIn
) -> None:
    """A cell working across two repositories is said, and linked, on the facts of what's open."""
    grove = opened_to(code_page, repos_daemon, "tree")
    core = repository(code_page, CORE)
    facts = core.locator(":scope > .in > .fact")
    # The one cell the stand-in holds names only its own repository, which joins nothing.
    expect(facts, "core was said joined with nothing joining it").not_to_contain_text("joined")
    spanning(mycelium_node)
    expect(facts, "the join wasn't said on core's facts").to_contain_text(
        "joined to notes by 1 cell", timeout=PACE_MS
    )
    expect(facts.locator("a", has_text="notes"), "notes wasn't linked home").to_have_attribute(
        "href", "#repo=notes"
    )
    tying = opens(cell(code_page, "W9TIES"), "the cell joining the two")
    led = tying.locator(":scope > .deep > .fact")
    expect(led, "the cell didn't say where else it works").to_contain_text("also at work in notes")
    expect(
        led.locator("a", has_text="notes"), "the cell didn't lead on to notes"
    ).to_have_attribute("href", "#repo=notes")
    expect(grove, "the grove, holding the cell, was shut").to_have_class(OPEN)


def test_a_link_to_a_joined_repository_opens_it_in_the_outline(
    code_page: Page, mycelium_node: StandIn
) -> None:
    """Following a facts line's link to a repository opens it in place, from behind its fold."""
    spanning(mycelium_node)
    core = opens(repository(code_page, CORE), "core")
    joined = core.locator(":scope > .in > .fact a", has_text="notes")
    expect(joined, "the join wasn't linked on core's facts").to_be_visible(timeout=PACE_MS)
    joined.click()
    notes = repository(code_page, NOTES)
    expect(notes, "the link didn't open notes").to_have_class(DEEPEST, timeout=PACE_MS)
    expect(core, "core stayed open beside notes").not_to_have_class(OPEN)
    expect(cursor(code_page), "the link left the cursor off notes").to_have_attribute(
        "data-id", named("repository", NOTES)
    )
    expect(code_page, "the address didn't name notes").to_have_url(NOTES_ADDRESS)


def test_a_repos_daemon_that_stops_is_said_broken_then_live(
    code_page: Page, repos_daemon: StandIn
) -> None:
    """A daemon gone is said broken with the outline kept, and read again once it's back."""
    core = opens(repository(code_page, CORE), "core")
    repos_daemon.leave()
    says_it_stands(code_page, "broken")
    expect(core, "the outline shut what was open when its daemon went").to_have_class(OPEN)
    # What the daemon holds moves while it's away, so only reading it again shows it.
    repos_daemon.tell("repository", gone=[f"repository:{NOTES}"])
    repos_daemon.start()
    says_it_stands(code_page, "live", BACK_MS)
    expect(row(code_page, *AT_REST), "Code didn't read the daemon again").to_have_count(
        0, timeout=PACE_MS
    )
    expect(core, "core wasn't drawn again, open as it was").to_have_class(OPEN)


def test_a_sites_server_that_goes_is_said_stale(code_opened: Opened, code_served: Served) -> None:
    """Once the sites' server is gone the foot says the page is stale, its outline kept."""
    code_page = code_opened.page
    reads_whole(code_page)
    _, server = code_served
    code_opened.loses(server)
    says_it_stands(code_page, "stale")
    expect(code_page.locator("#asof"), "the foot didn't say why").to_contain_text(
        "the sites' server can't be reached"
    )
    expect(repository(code_page, CORE), "the outline went with the server").to_be_visible()


def test_ages_move_on_while_nothing_is_written(
    browser: Browser, code_served: Served, repos_daemon: StandIn
) -> None:
    """Each minute tells every age again in place, drawing nothing anew under the reader."""
    root, _ = code_served
    # Two hours on from mid-morning stay within the day, so only the ages may change.
    at = "2026-11-17T10:00:00Z"
    context, page, logged = clocked(browser, root, at)
    try:
        repos_daemon.tell("repository", changed=[{"key": f"repository:{CORE}", "written_at": at}])
        grove_written_now(repos_daemon, at)
        core = repository(page, CORE)
        when = line(core).locator(".when")
        expect(when, "a repository written now wasn't said so").to_have_text("1m", timeout=PACE_MS)
        opens(core, "core")
        grove = opens(tree(page, GROVE), "the grove")
        # A draw still owed when the tree is marked lands in the fast-forward and draws the tree
        # anew, ages and all, which reads as the minute redrawing it. So the feeds' last answers
        # are let draw first, the cell's home and the grove's use, then every paced draw they owe.
        expect(cell_home(page), "the cell's home wasn't linked").to_be_visible(timeout=PACE_MS)
        expect(
            grove.locator(":scope > .deep > .fact"), "the grove's use wasn't said"
        ).to_contain_text("of memory", timeout=PACE_MS)
        page.clock.run_for(SETTLED_MS)
        expect(cursor(page), "the draws owed took the cursor off the tree").to_have_attribute(
            "data-id", named("tree", GROVE)
        )
        # Marking the element itself shows the minute told its age in place: a redraw would
        # draw a new element, the same tree again.
        grove.evaluate("tree => { tree.kept = true; }")
        page.clock.fast_forward("02:00:00")
        expect(when, "an age stood still while nothing was written").to_have_text(
            "2h", timeout=PACE_MS
        )
        expect(line(grove).locator(".when"), "a tree's age stood still").to_have_text("2h")
        assert grove.evaluate("tree => tree.kept === true"), (
            "the minute drew the open tree again rather than telling its age"
        )
        expect(cursor(page), "telling the ages again moved the cursor").to_have_attribute(
            "data-id", named("tree", GROVE)
        )
        expect(page.locator("#outline"), "telling the ages again took the keys").to_be_focused()
        assert noise(logged) == [], f"Code logged while its ages moved on: {noise(logged)}"
    finally:
        context.close()


def test_the_day_turning_makes_todays_tree_this_weeks(
    browser: Browser, code_served: Served, repos_daemon: StandIn
) -> None:
    """Once midnight passes, a tree written before it is drawn as this week's, not today's."""
    root, _ = code_served
    at = "2026-11-17T23:30:00Z"
    context, page, logged = clocked(browser, root, at)
    try:
        grove_written_now(repos_daemon, at)
        core = repository(page, CORE)
        leaves = line(core).locator(".crown .leaf")
        expect(leaves, "a tree written now gave the crown no leaf").to_have_class(
            "leaf today", timeout=PACE_MS
        )
        opens(core, "core")
        grove = tree(page, GROVE)
        expect(grove, "a tree written now wasn't today's").to_have_class(re.compile(r"\btoday\b"))
        page.clock.fast_forward("01:00:00")
        expect(leaves, "yesterday's tree was still today's leaf").to_have_class(
            "leaf week", timeout=PACE_MS
        )
        expect(grove, "yesterday's tree was still today's").to_have_class(re.compile(r"\bweek\b"))
        expect(core, "the day turning shut what was open").to_have_class(OPEN)
        assert noise(logged) == [], f"Code logged as the day turned: {noise(logged)}"
    finally:
        context.close()


def test_a_redraw_keeps_focus_on_the_same_link_of_two_alike(
    code_page: Page, repos_daemon: StandIn
) -> None:
    """Focus on a link in a tree's facts comes back to it, not to the row that leads there too."""
    grove = opened_to(code_page, repos_daemon, "tree")
    # The change's own row leads to the same place and is drawn first, so focus coming back
    # by where a link leads alone would land there.
    alike = code_page.locator(f'#outline a[href="{PULL}"]')
    expect(alike.first, "the change's row didn't lead where the tree's link does").to_have_class(
        "kid"
    )
    link = grove.locator(f':scope > .deep > .fact a[href="{PULL}"]')
    link.focus()
    redrawn(code_page, repos_daemon)
    expect(link, "a redraw took focus off the link in the tree's facts").to_be_focused()
    expect(grove, "the redraw shut the tree").to_have_class(DEEPEST)


def test_a_redraw_keeps_focus_on_a_way_out(code_page: Page, repos_daemon: StandIn) -> None:
    """Focus on a way out of what's open stays on that way through a redraw."""
    core = opens(repository(code_page, CORE), "core")
    way = core.locator(':scope > .in > .ways a[data-way="r"]')
    way.focus()
    redrawn(code_page, repos_daemon)
    expect(way, "a redraw took focus off the way out").to_be_focused()


def test_an_open_tree_that_goes_hands_what_was_open_back_to_its_repository(
    code_page: Page, repos_daemon: StandIn
) -> None:
    """When the open tree goes, its repository is the deepest again and the keys still step out."""
    grove = opened_to(code_page, repos_daemon, "tree")
    core = repository(code_page, CORE)
    expect(code_page, "the address didn't name the tree opened").to_have_url(GROVE_ADDRESS)
    grove.locator(f':scope > .deep > .fact a[href="{PULL}"]').focus()
    repos_daemon.tell("tree", gone=[f"tree:{GROVE}"])
    expect(grove, "the gone tree stayed in the outline").to_have_count(0, timeout=PACE_MS)
    expect(core, "core wasn't the deepest once its tree went").to_have_class(DEEPEST)
    expect(core.locator(":scope > .in > .ways"), "core drew no ways out again").to_have_count(1)
    expect(cursor(code_page), "the cursor didn't go to the repository").to_have_attribute(
        "data-id", named("repository", CORE)
    )
    expect(code_page, "the address still named the tree gone").to_have_url(CORE_ADDRESS)
    held = code_page.evaluate("() => document.activeElement.closest('#outline') !== null")
    assert held, "focus fell out of the outline with the tree that held it"
    code_page.keyboard.press("-")
    expect(core, "stepping out didn't shut core").not_to_have_class(OPEN, timeout=PACE_MS)
    expect(code_page, "the address named something once all was shut").to_have_url(BARE_ADDRESS)


# Every shift of the page the reader didn't cause, from its first paint on, and a way to read
# them that takes in the ones the browser has measured and not yet told of.
SHIFTS = """globalThis.shifted = 0;
{
  const count = (entries) => {
    for (const each of entries) {
      globalThis.shifted += each.hadRecentInput ? 0 : each.value;
    }
  };
  const shifts = new PerformanceObserver((list) => count(list.getEntries()));
  shifts.observe({ type: "layout-shift", buffered: true });
  globalThis.shiftedSoFar = () => {
    count(shifts.takeRecords());
    return globalThis.shifted;
  };
}"""
# How far the page has shifted, read once its faces are in and two frames have passed, since a
# shift is measured as the frame it happens in is drawn.
SHIFTED = """async () => {
  await document.fonts.ready;
  await new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)));
  return globalThis.shiftedSoFar();
}"""


# How a first visit is held, read the way the page sets it: the mark index.html sets and timing.ts
# clears, what site.css makes of the body's opacity under it, whether a row is drawn, and when.
# It's read once as the page loads, before a feed can draw, and once as the mark goes, since a
# row can draw before every kind has come, and by the time a test looks the cap may have shown
# the page anyway.
HELD = """const heldOf = () => ({
  waits: document.documentElement.classList.contains("waits"),
  opacity: getComputedStyle(document.body).opacity,
  drawn: document.querySelector("#outline [role=treeitem]") !== null,
  at: performance.now(),
});
document.addEventListener("DOMContentLoaded", () => {
  globalThis.loaded = heldOf();
});
new MutationObserver((_, watching) => {
  const waits = document.documentElement.classList.contains("waits");
  if (globalThis.loaded !== undefined && !waits) {
    globalThis.shown = heldOf();
    watching.disconnect();
  }
}).observe(document, { attributes: true, attributeFilter: ["class"], subtree: true });"""
# What the page draws, which a visit that never draws must not hold.
DRAWN = "#outline [role=treeitem]"


@pytest.mark.parametrize("size", SIZES)
def test_a_first_visit_holds_the_page_still(
    browser: Browser, code_served: Served, size: tuple[int, int]
) -> None:
    """A first visit waits unseen until its repositories draw, then shows without a shift."""
    root, _ = code_served
    width, _ = size
    opened = Opened(browser, f"{root}code/", size, "dark", before=readied(SHIFTS, HELD, CAP_HELD))

    def reading(page: Page) -> None:
        reads_whole(page)
        loaded = page.evaluate("() => globalThis.loaded")
        assert loaded is not None, "a first visit was never read as it loaded"
        assert not loaded["drawn"], "a first visit drew as it loaded, so its hold went unread"
        assert loaded["waits"], "a first visit wasn't marked to wait as it loaded"
        opacity = loaded["opacity"]
        assert opacity == UNSEEN, f"a first visit was at opacity {opacity} before it drew"
        shown = page.evaluate("() => globalThis.shown")
        assert shown is not None, "a first visit's mark went before the page had loaded"
        assert shown["drawn"], "a first visit was shown before its repositories drew"
        opacity = shown["opacity"]
        assert opacity == SEEN, f"a first visit was at opacity {opacity} once shown"
        shifted = page.evaluate(SHIFTED)
        assert shifted < STILL, f"a first visit at {width} px shifted {shifted} as it drew"

    opened.first(reading)
    opened.close()


def test_a_tab_while_a_first_visit_waits_shows_it_and_its_ring(
    browser: Browser, code_served: Served
) -> None:
    """The first Tab on a visit held unseen shows it, the skip link focused with its ring."""
    root, _ = code_served
    ready = readied(TABBED, CAP_HELD, silent=True)
    opened = Opened(browser, f"{root}code/", SIZES[-1], "dark", before=ready)
    opened.first(lambda page: shows_at_a_tab(page, "Skip to the repositories"))
    opened.close()


def test_a_key_while_a_first_visit_waits_shows_it(browser: Browser, code_served: Served) -> None:
    """A key that moves no focus shows a visit held unseen."""
    root, _ = code_served
    ready = readied(CAP_HELD, silent=True)
    opened = Opened(browser, f"{root}code/", SIZES[-1], "dark", before=ready)
    opened.first(shows_at_a_key)
    opened.close()


def test_a_press_while_a_first_visit_waits_shows_it(browser: Browser, code_served: Served) -> None:
    """A press on the head's sentence, which takes no focus, shows a visit held unseen."""
    root, _ = code_served
    ready = readied(CAP_HELD, silent=True)
    opened = Opened(browser, f"{root}code/", SIZES[-1], "dark", before=ready)
    opened.first(lambda page: shows_at_a_press(page, ".page-head .purpose"))
    opened.close()


# The one control the page holds before any feed draws that acts without leaving it, and
# whether it has acted: the head's Keys, which opens the list of keys.
KEYS_CONTROL = ".page-head .way-keys"
KEYS_OPEN = "() => document.querySelector('#keys').open"


def test_the_press_that_shows_a_first_visit_only_shows_it(
    browser: Browser, code_served: Served
) -> None:
    """The press that shows a visit held unseen opens nothing; the next press on Keys does."""
    root, _ = code_served
    ready = readied(CAP_HELD, silent=True)
    opened = Opened(browser, f"{root}code/", SIZES[-1], "dark", before=ready)
    opened.first(lambda page: first_press_only_shows(page, KEYS_CONTROL, KEYS_OPEN))
    opened.close()


def test_a_press_with_no_click_that_shows_a_first_visit_lets_a_key_act(
    browser: Browser, code_served: Served
) -> None:
    """A press that makes no click shows the visit and leaves Return on Keys its own."""
    root, _ = code_served
    ready = readied(CAP_HELD, silent=True)
    opened = Opened(browser, f"{root}code/", SIZES[-1], "dark", before=ready)
    opened.first(
        lambda page: a_press_with_no_click_lets_a_key_act(
            page, ".page-head .purpose", KEYS_CONTROL, KEYS_OPEN
        )
    )
    opened.close()


# The kinds a deep link lands by, a repository named in the reading, let through to a first visit
# while the rest are held, so it lands before the repositories have drawn whole.
LANDS_BY = {"reading", "repository"}


def holding_all_but(kinds: set[str]) -> Callable[[WebSocketRoute], None]:
    """Route each of the repos feed's sockets to the server, holding every watch not of `kinds`."""

    def route(socket: WebSocketRoute) -> None:
        server = socket.connect_to_server()

        def asked(message: str | bytes) -> None:
            kind = json.loads(message).get("kind")
            if kind is None or kind in kinds:
                server.send(message)

        socket.on_message(asked)

    return route


def test_a_deep_link_landing_leaves_a_first_visit_waiting(
    browser: Browser, code_served: Served
) -> None:
    """A deep link's own landing, before every kind has come, doesn't show the visit half drawn."""
    root, _ = code_served

    def ready(page: Page) -> None:
        page.add_init_script(CAP_HELD)
        page.route_web_socket("**/feed/repos", holding_all_but(LANDS_BY))

    opened = Opened(browser, f"{root}code/#repo=owl%2Fcore", SIZES[-1], "dark", before=ready)

    def reading(page: Page) -> None:
        core = repository(page, CORE)
        expect(core, "the deep link's repository never drew").to_be_visible()
        # Landing opens the repository, puts the cursor on it and brings it into the window,
        # all the page's own moves.
        expect(core, "the deep link didn't open its repository").to_have_class(DEEPEST)
        expect(cursor(page), "the landing left the cursor off core").to_have_attribute(
            "data-id", named("repository", CORE)
        )
        expect(
            page.locator("html"), "the page's own landing showed a first visit half drawn"
        ).to_have_class(WAITS)

    opened.first(reading)
    opened.close()


def test_a_first_visit_whose_feeds_are_silent_is_shown_at_its_cap(
    browser: Browser, code_served: Served
) -> None:
    """A visit whose feeds never answer is shown by site.css's cap, a second on, its mark gone."""
    root, _ = code_served
    ready = readied(HELD, FIRST_SEEN, silent=True)
    opened = Opened(browser, f"{root}code/", SIZES[-1], "dark", before=ready)

    def reading(page: Page) -> None:
        shown_by_its_cap(page, DRAWN, "with its feeds silent")
        # Shown, the mark is gone too, so what reads it reads the page as it is.
        expect(page.locator("html"), "a first visit kept its mark once shown").not_to_have_class(
            WAITS, timeout=CAPPED_MS
        )

    opened.first(reading)
    opened.close()


def test_a_first_visit_whose_script_never_runs_is_shown_at_its_cap(
    browser: Browser, code_served: Served
) -> None:
    """A visit whose script never runs is still shown by the cap, so it can't stay blank."""
    root, _ = code_served
    ready = readied(HELD, FIRST_SEEN, emptied="**/code/site.js")
    opened = Opened(browser, f"{root}code/", SIZES[-1], "dark", before=ready)
    opened.first(lambda page: shown_by_its_cap(page, DRAWN, "whose script never ran"))
    opened.close()


# What a page holds at DOMContentLoaded of the outline's room, before any feed can draw: the
# room index.html put back, what the last visit kept, and whether the page waits unseen; and
# from then on, when a resize came and when the room went, read as it goes rather than
# whenever the test looks.
HELD_ROOM = f"""document.addEventListener("DOMContentLoaded", () => {{
  const style = document.documentElement.style;
  globalThis.held = style.getPropertyValue("{ROOM}");
  globalThis.kept = JSON.parse(localStorage.getItem("{ROOM_KEPT}") ?? "null");
  globalThis.waited = document.documentElement.classList.contains("waits");
  addEventListener("resize", () => {{ globalThis.resizedAt ??= performance.now(); }});
  new MutationObserver(() => {{
    if (style.getPropertyValue("{ROOM}") === "") {{
      globalThis.roomWentAt ??= performance.now();
    }}
  }}).observe(document.documentElement, {{ attributes: true, attributeFilter: ["style"] }});
}});"""
# Whether the page has let the outline's room go.
ROOM_GONE = f'() => document.documentElement.style.getPropertyValue("{ROOM}") === ""'


def reloaded(page: Page) -> dict[str, object]:
    """Reload Code, and once it's live give the room it held, kept and waited with as it loaded."""
    page.add_init_script(HELD_ROOM)
    page.reload()
    says_it_stands(page, "live")
    held: dict[str, object] = page.evaluate(
        "() => ({ held: globalThis.held, kept: globalThis.kept, waited: globalThis.waited })"
    )
    return held


def test_a_reload_holds_the_page_still(code_page: Page) -> None:
    """A reload holds the outline's room from its first paint, shifts nothing, then lets it go."""
    code_page.add_init_script(SHIFTS)
    loaded = reloaded(code_page)
    reads_whole(code_page)
    shifted = code_page.evaluate(SHIFTED)
    assert shifted < STILL, f"the page shifted {shifted} as its feeds arrived on a reload"
    assert loaded["held"] != "", f"the reload held no room: {loaded}"
    # Every feed has drawn by now, so the outline fits what it holds again, and did before the
    # timer that lets the room go anyway, which starts after the page's clock does.
    code_page.wait_for_function(ROOM_GONE, timeout=PACE_MS)
    went = code_page.evaluate("() => globalThis.roomWentAt")
    assert went < ROOM_HELD_MS, (
        f"the room went at {went:.0f} ms, on its timer, not as the feeds drew"
    )


def test_a_reload_with_its_room_kept_is_seen_at_once(code_page: Page) -> None:
    """A reload that kept its room doesn't wait unseen, since nothing will shift."""
    code_page.add_init_script(HELD)
    code_page.reload()
    says_it_stands(code_page, "live")
    loaded = code_page.evaluate("() => globalThis.loaded")
    assert loaded is not None, "the reload was never read as it loaded"
    # The outline's room is held from the first paint, so nothing is gained by waiting unseen.
    assert not loaded["waits"], "a reload with its room kept was marked to wait as it loaded"
    opacity = loaded["opacity"]
    assert opacity == SEEN, f"a reload with its room kept was at opacity {opacity} as it loaded"


# A visit kept before the page became one outline, under the names it was kept by then, its
# heights taken of parts the page no longer draws, and none kept since. Left once, on the load
# after it is added, so the visit after that reads what the page made of it.
KEPT_BEFORE = f"""if (sessionStorage.getItem("left") === null) {{
  sessionStorage.setItem("left", "once");
  localStorage.removeItem("{ROOM_KEPT}");
  const before = JSON.stringify({{ width: innerWidth, height: 999, heights: {{ list: 999 }} }});
  localStorage.setItem("code-rooms", before);
  localStorage.setItem("code-room", before);
}}"""


def test_a_room_kept_before_the_outline_is_never_put_back(code_page: Page) -> None:
    """A room kept under the page's older names holds nothing, and is let go at the next leaving."""
    code_page.add_init_script(KEPT_BEFORE)
    loaded = reloaded(code_page)
    assert loaded["held"] == "", f"the reload held {loaded['held']} from a visit kept before"
    assert loaded["waited"], "a reload with no room of its own kept didn't wait to draw"
    reads_whole(code_page)
    code_page.reload()
    says_it_stands(code_page, "live")
    before = code_page.evaluate(
        "() => ['code-rooms', 'code-room'].filter((name) => localStorage.getItem(name) !== null)"
    )
    assert before == [], f"the page still keeps {before}, from before it was one outline"


def test_a_reload_holds_no_room_for_a_name_it_forgets(code_page: Page) -> None:
    """A reload forgets what was found, so the narrowed outline keeps no room and the page waits."""
    code_page.keyboard.press("/")
    code_page.locator("#find").fill("notes")
    rows = code_page.locator("#outline [role=treeitem]")
    expect(rows.first, "finding didn't narrow the outline").to_have_attribute(
        "data-id", named("repository", NOTES)
    )
    loaded = reloaded(code_page)
    # Kept as no height, rather than not kept: the last visit's room at this width is replaced.
    assert loaded["kept"] == {"width": DESK, "height": None}, (
        f"the visit left with a name found kept {loaded['kept']}, not that it keeps no room"
    )
    assert loaded["held"] == "", f"the reload held {loaded['held']} for an outline it won't draw"
    assert loaded["waited"], "a reload holding no room didn't wait unseen to draw"


@pytest.mark.parametrize("size", SIZES)
def test_a_reload_whose_outline_kept_no_room_holds_the_page_still(
    browser: Browser, code_served: Served, size: tuple[int, int]
) -> None:
    """A reload that kept no room waits unseen as a first visit does, so nothing shifts in sight."""
    root, _ = code_served
    width, _ = size
    opened = Opened(browser, f"{root}code/", size, "dark")

    def reading(page: Page) -> None:
        reads_whole(page)
        # What was found is forgotten on a reload, so its outline keeps no room.
        page.keyboard.press("/")
        page.locator("#find").fill("notes")
        expect(page.locator("#outline [role=treeitem]"), "finding didn't narrow").to_have_count(1)
        page.add_init_script(SHIFTS)
        loaded = reloaded(page)
        reads_whole(page)
        assert loaded["held"] == "", f"the reload held {loaded['held']} for an outline it forgot"
        shifted = page.evaluate(SHIFTED)
        assert shifted < STILL, f"a reload at {width} px shifted {shifted} as its outline drew"

    opened.first(reading)
    opened.close()


def test_a_reload_holds_no_room_for_a_cell_its_address_doesnt_name(
    code_page: Page, repos_daemon: StandIn
) -> None:
    """A cell open inside a tree isn't in the address, so a reload keeps no room for it."""
    opened_to(code_page, repos_daemon, "cell")
    # The address names the tree, which is all a reload opens again.
    expect(code_page, "the address didn't name the grove").to_have_url(GROVE_ADDRESS)
    loaded = reloaded(code_page)
    assert loaded["kept"] == {"width": DESK, "height": None}, (
        f"the visit left with a cell open kept {loaded['kept']}, not that it keeps no room"
    )
    assert loaded["held"] == "", f"the reload held {loaded['held']} for a cell it shuts"
    expect(tree(code_page, GROVE), "the reload didn't open the grove").to_have_class(
        DEEPEST, timeout=PACE_MS
    )


def test_a_reload_holds_room_for_the_tree_its_address_opens(code_page: Page) -> None:
    """A tree the address opens is drawn again by a reload, which holds the room it took."""
    code_page.evaluate("(link) => { location.hash = link; }", OLD_LINK)
    old = tree(code_page, OLD)
    expect(old, "the address didn't open the tree").to_have_class(DEEPEST, timeout=PACE_MS)
    tall = code_page.locator("#outline").evaluate("outline => outline.offsetHeight")
    loaded = reloaded(code_page)
    assert loaded["held"] == f"{tall}px", (
        f"the reload held {loaded['held']!r} for an outline its address opens again {tall} px tall"
    )
    assert not loaded["waited"], "a reload holding its room waited unseen all the same"
    expect(old, "the reload didn't open the tree again").to_have_class(DEEPEST, timeout=PACE_MS)


def test_a_reload_holds_no_room_for_a_fold_opened_by_hand(code_page: Page) -> None:
    """A fold opened by hand is shut again by a reload, so the room it took isn't held."""
    line(row(code_page, *AT_REST)).click()
    expect(repository(code_page, NOTES), "the fold didn't open").to_be_visible()
    loaded = reloaded(code_page)
    assert loaded["kept"] == {"width": DESK, "height": None}, (
        f"the visit left with a fold open kept {loaded['kept']}, not that it keeps no room"
    )
    assert loaded["held"] == "", f"the reload held {loaded['held']} for rows it folds again"
    expect(repository(code_page, NOTES), "the reload left the fold open").to_have_count(0)


def test_a_resize_before_the_feeds_arrive_lets_the_room_go(code_page: Page) -> None:
    """Room is kept for the width it was measured at, so a resize lets it go before its time."""
    # Every feed answered by a socket that never speaks, so nothing draws and the room stays
    # held for its while, as on a slow start; the server answers from what it holds otherwise.
    code_page.route_web_socket("**", lambda _socket: None)
    code_page.add_init_script(HELD_ROOM)
    code_page.reload(wait_until="domcontentloaded")
    assert code_page.evaluate("() => globalThis.held") != "", "the reload held no room"
    size = code_page.viewport_size or {"width": 1280, "height": 800}
    code_page.set_viewport_size({"width": size["width"] - 200, "height": size["height"]})
    # Well inside the 3 seconds the room is held for anyway, so only the resize can let it go.
    code_page.wait_for_function("() => globalThis.roomWentAt !== undefined", timeout=1000)
    # The timer starts after the page's clock does, so room gone before it can't be the timer's.
    went, resized = code_page.evaluate("() => [globalThis.roomWentAt, globalThis.resizedAt]")
    assert resized < ROOM_HELD_MS, f"the builder resized only at {resized} ms, proving nothing"
    assert went < ROOM_HELD_MS, f"the room went on its timer, at {went} ms, not the resize"


def test_a_burst_of_records_draws_the_outline_a_few_times(
    code_page: Page, repos_daemon: StandIn
) -> None:
    """A second of records, each moving the outline, draws it a few times and lands the last."""
    code_page.evaluate(
        """() => {
          globalThis.writes = 0;
          new MutationObserver(() => { globalThis.writes += 1; })
            .observe(document.querySelector("#outline"), { childList: true });
        }"""
    )
    # A second of a tree written over and over, as an agent's build does, each record moving
    # the leaf in core's crown, then a last record no other says: a repository going.
    started = time.monotonic()
    for each in range(20):
        written = now() if each % 2 == 0 else "2026-01-01T00:00:00Z"
        repos_daemon.tell("tree", changed=[{"key": f"tree:{OLD}", "written_at": written}])
        time.sleep(0.05)
    repos_daemon.tell("repository", gone=[f"repository:{NOTES}"])
    lasted = time.monotonic() - started
    fold = row(code_page, *AT_REST)
    expect(fold, "the burst's last record wasn't drawn").to_have_count(0, timeout=PACE_MS)
    writes = code_page.evaluate("() => globalThis.writes")
    allowed = math.ceil(lasted * DRAWS_A_SECOND) + 2
    assert writes <= allowed, f"21 records in {lasted:.1f} s drew the outline {writes} times"


def test_code_keeps_to_its_budget(code_opened: Opened) -> None:
    """A first visit costs no more files, bytes and elements than the budget, and no body twice."""
    # Counted once every part the feeds draw is there, so the count is the page's whole and
    # not how far it got.
    reads_whole(code_opened.page)
    code_opened.keeps_to(BUDGET)
    says_it_stands(code_opened.page, "live")


# The least a word may be drawn at, as the kit holds its own type steps.
LEAST_PX = 12

# Every shown word under the least size, with the size it was drawn at, and
# the find's placeholder colour beside muted's.
READ_AT = """(least) => {
  const small = [];
  const walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  for (let node = walk.nextNode(); node; node = walk.nextNode()) {
    const words = node.textContent.trim();
    const at = node.parentElement;
    if (words && at.checkVisibility() && Number.parseFloat(getComputedStyle(at).fontSize) < least) {
      small.push(`${words} at ${getComputedStyle(at).fontSize}`);
    }
  }
  const probe = document.createElement("span");
  probe.style.color = "var(--muted)";
  document.body.append(probe);
  const muted = getComputedStyle(probe).color;
  probe.remove();
  const placeholder = getComputedStyle(document.querySelector("#find"), "::placeholder");
  return { small, muted, placeholder: placeholder.color, opacity: placeholder.opacity };
}"""


@pytest.mark.parametrize("look", LOOKS)
def test_a_phone_reads_every_word_code_draws(
    browser: Browser, code_served: Served, repos_daemon: StandIn, look: str
) -> None:
    """At a phone's width no word is under 12 px, and the find's words are drawn in muted."""
    root, _ = code_served
    opened = Opened(browser, f"{root}code/", SIZES[0], look)
    try:
        page = opened.page
        opened.first(reads_whole)
        # Every kind of row the outline draws, each with its facts, and the find over them.
        opened_to(page, repos_daemon, "cell")
        line(row(page, *AT_REST)).click()
        expect(repository(page, NOTES), "the fold didn't open to notes").to_be_visible()
        page.keyboard.press("/")
        expect(page.locator("#find"), "/ didn't show the find").to_be_visible()
        said = page.evaluate(READ_AT, LEAST_PX)
        assert said["small"] == [], f"Code drew words under {LEAST_PX} px at a phone: {said}"
        assert said["placeholder"] == said["muted"], f"the find's words weren't muted: {said}"
        assert said["opacity"] == "1", f"the find's words were faded below muted: {said}"
    finally:
        opened.close()


# The longest repository name on Joel's machine with no dot or dash to wrap
# at, which fits a row at either width on one line.
LONG_NAME = "infrastructure"
# A name with nowhere to wrap that is wider than a phone, and at a desk wider than the names'
# column, so no row can hold it on one line and only breaking it keeps it inside.
WIDER_THAN_A_PHONE = LONG_NAME * 6

# How the name `selector` finds is drawn in its row: how many lines it takes, how far its ink
# runs past the outline on either side, how far it lies over the words after it, how far any
# part of its row is pushed past the outline, how far the page scrolls sideways, and how wide
# the outline stands.
NAME_DRAWN = """(selector) => {
  const name = document.querySelector(selector);
  const words = document.createRange();
  words.selectNodeContents(name);
  const drawn = words.getBoundingClientRect();
  const room = document.querySelector("#outline").getBoundingClientRect();
  const next = name.nextElementSibling.getBoundingClientRect();
  const lines = new Set([...words.getClientRects()].map((each) => Math.round(each.top)));
  const across = Math.min(drawn.right, next.right) - Math.max(drawn.left, next.left);
  const down = Math.min(drawn.bottom, next.bottom) - Math.max(drawn.top, next.top);
  const parts = [...name.closest(".line, .kid").children, name.closest(".line, .kid")];
  const furthest = Math.max(...parts.map((each) => each.getBoundingClientRect().right));
  const page = document.documentElement;
  return {
    lines: lines.size,
    spilt: Math.max(0, room.left - drawn.left, drawn.right - room.right),
    over: across > 0 && down > 0 ? Math.min(across, down) : 0,
    pushed: Math.max(0, furthest - room.right),
    sideways: page.scrollWidth - page.clientWidth,
    outline: room.width,
  };
}"""
# How far a name's ink may stand past the outline and count as inside it: a rounding's worth.
INSIDE = 0.5


@pytest.mark.parametrize("size", SIZES)
@pytest.mark.parametrize("what", ["a repository's name", "a tree's branch"])
def test_a_name_stays_inside_its_row_at_every_width(
    browser: Browser, code_served: Served, repos_daemon: StandIn, size: tuple[int, int], what: str
) -> None:
    """No name, however long, spills past its row or widens the page; one that fits keeps a line."""
    # A name with nowhere to wrap breaks wherever it must only when it is wider than the room
    # it has, so it is never cut and never spills, and the outline keeps the width its column
    # gives it.
    root, _ = code_served
    opened = Opened(browser, f"{root}code/", size, LOOKS[0])
    try:
        page = opened.page
        opened.first(reads_whole)
        if what == "a tree's branch":
            opens(repository(page, CORE), "core")
            line(row(page, *RESTING_TREES)).click()
            name, selector = line(tree(page, OLD)).locator(".what"), f'[data-path="{OLD}"] .what'
        else:
            name = line(repository(page, CORE)).locator(".name")
            selector = f'[data-key="{CORE}"] .name'
        page.evaluate("document.fonts.ready.then(() => true)")
        wide = page.evaluate(NAME_DRAWN, selector)["outline"]
        for called in (LONG_NAME, WIDER_THAN_A_PHONE):
            if what == "a tree's branch":
                head = {"branch": called, "commit": "d4"}
                repos_daemon.tell("tree", changed=[{"key": f"tree:{OLD}", "head": head}])
            else:
                renamed: dict[str, object] = {"key": f"repository:{CORE}", "name": called}
                repos_daemon.tell("repository", changed=[renamed])
            expect(name, f"{what} wasn't drawn as {called}").to_have_text(called, timeout=PACE_MS)
            said = page.evaluate(NAME_DRAWN, selector)
            assert said["spilt"] <= INSIDE, f"{called} spilt past the outline at {size}: {said}"
            assert said["over"] <= INSIDE, (
                f"{called} lies over the words after it at {size}: {said}"
            )
            assert said["pushed"] <= INSIDE, f"{called} pushed its row's end out at {size}: {said}"
            assert said["sideways"] <= 0, f"{called} widened the page at {size}: {said}"
            assert abs(said["outline"] - wide) <= INSIDE, (
                f"{called} resized the outline from {wide} px at {size}: {said}"
            )
            if called == LONG_NAME:
                assert said["lines"] == 1, f"{called} broke though its row has room: {said}"
    finally:
        opened.close()


# The find's slant and ink, typed and as its placeholder.
SLANTS = """() => {
  const find = document.querySelector("#find");
  const typed = getComputedStyle(find);
  const said = getComputedStyle(find, "::placeholder");
  return { typed: typed.fontStyle, said: said.fontStyle, ink: typed.color, saidInk: said.color };
}"""


@pytest.mark.parametrize("look", LOOKS)
def test_more_contrast_sets_the_finds_placeholder_upright_beside_its_italic_words(
    browser: Browser, code_served: Served, look: str
) -> None:
    """Under more contrast the placeholder is drawn in the text's ink, so only a slant tells it."""
    # The kit slants a raised placeholder, which on Code's italic find would read as typed
    # words; without more contrast the placeholder keeps its field's slant and is told by ink.
    root, _ = code_served
    opened = Opened(browser, f"{root}code/", SIZES[1], look)
    try:
        opened.first(reads_whole)
        opened.page.keyboard.press("/")
        expect(opened.page.locator("#find"), "/ didn't show the find").to_be_visible()
        said = opened.page.evaluate(SLANTS)
        assert said["typed"] == "italic", f"Code's find no longer types in italic: {said}"
        assert said["said"] == said["typed"], f"the placeholder left its field's slant: {said}"
        opened.page.emulate_media(contrast="more")
        said = opened.page.evaluate(SLANTS)
        assert said["saidInk"] == said["ink"], f"more contrast left the placeholder faint: {said}"
        assert said["said"] == "normal", f"the placeholder read as typed words: {said}"
    finally:
        opened.close()


# WCAG's least contrast for what isn't text but must be seen to be used, such
# as the edge that shows where a field is.
NON_TEXT = 3

# The find's underline against the page behind it, as the browser paints
# both: each ground from the root down to the find laid on a pixel, then the
# underline over them, so a faded colour reads as it shows. The underline is
# the edge under the find, the only one it draws.
UNDERLINE = """() => {
  const find = document.querySelector("#find");
  const edge = getComputedStyle(find);
  const colour = Number.parseFloat(edge.borderBottomWidth) > 0 ? edge.borderBottomColor : null;
  const grounds = [];
  for (let at = find; at !== null; at = at.parentElement) {
    grounds.unshift(getComputedStyle(at).backgroundColor);
  }
  const pixel = document.createElement("canvas").getContext("2d", { willReadFrequently: true });
  const painted = (colours) => {
    pixel.clearRect(0, 0, 1, 1);
    for (const each of colours) {
      pixel.fillStyle = each;
      pixel.fillRect(0, 0, 1, 1);
    }
    return [...pixel.getImageData(0, 0, 1, 1).data.slice(0, 3)];
  };
  const luminance = (rgb) => {
    const [red, green, blue] = rgb.map((value) => {
      const part = value / 255;
      return part <= 0.04045 ? part / 12.92 : ((part + 0.055) / 1.055) ** 2.4;
    });
    return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
  };
  const ground = painted(grounds);
  const line = painted([...grounds, colour]);
  const [light, dark] = [luminance(line), luminance(ground)].sort((a, b) => b - a);
  return { colour, ground, line, ratio: (light + 0.05) / (dark + 0.05) };
}"""


@pytest.mark.parametrize("look", LOOKS)
def test_more_contrast_draws_the_finds_underline_where_it_can_be_seen(
    browser: Browser, code_served: Served, look: str
) -> None:
    """Under more contrast the find's underline, its only edge, stands out from the page."""
    # The kit raises the rule and the field's border under more contrast but not the edge, so an
    # underline drawn in the edge kept the theme's faint line for the reader who asked for more.
    root, _ = code_served
    opened = Opened(browser, f"{root}code/", SIZES[1], look)
    try:
        opened.first(reads_whole)
        opened.page.keyboard.press("/")
        expect(opened.page.locator("#find"), "/ didn't show the find").to_be_visible()
        opened.page.emulate_media(contrast="more")
        said = opened.page.evaluate(UNDERLINE)
        assert said["colour"] is not None, f"the find drew no underline to measure: {said}"
        assert said["ratio"] >= NON_TEXT, (
            f"more contrast left the find's underline faint in the {look} look: {said}"
        )
    finally:
        opened.close()


@pytest.mark.parametrize("look", LOOKS)
@pytest.mark.parametrize("size", SIZES)
def test_code_passes_the_skills_page_checks(
    browser: Browser, code_served: Served, size: tuple[int, int], look: str
) -> None:
    """At rest Code holds every pixel, breaks none of the skill's rules and links each name home."""
    root, _ = code_served
    opened = Opened(browser, f"{root}code/", size, look)
    try:
        opened.first(reads_whole)
        opened.holds_every_pixel()
        opened.passes_the_skills_checks()
        # The skill's link check, which the shared checks leave out since only a page with
        # homes can pass it: every repository, tree and cell Code names links home.
        unlinked = opened.page.evaluate((Path(os.environ["WEB_SKILL"]) / "homes.js").read_text())
        assert unlinked == [], f"homes.js at {size} in the {look} look found {unlinked}"
    finally:
        # Closed whatever failed, so what the page logged is said too.
        opened.close()


@pytest.mark.parametrize("look", LOOKS)
@pytest.mark.parametrize("size", SIZES)
def test_an_outline_opened_to_a_cell_links_every_name_home(
    browser: Browser, code_served: Served, repos_daemon: StandIn, size: tuple[int, int], look: str
) -> None:
    """Opened as deep as it goes, every repository, tree and cell the outline names links home."""
    root, _ = code_served
    opened = Opened(browser, f"{root}code/", size, look)
    try:
        page = opened.page
        opened.first(reads_whole)
        opened_to(page, repos_daemon, "cell")
        line(row(page, *AT_REST)).click()
        expect(repository(page, NOTES), "the fold didn't open to notes").to_be_visible()
        expect(cell_home(page), "the cell's home wasn't linked").to_be_visible(timeout=PACE_MS)
        unlinked = page.evaluate((Path(os.environ["WEB_SKILL"]) / "homes.js").read_text())
        assert unlinked == [], f"homes.js at {size} in the {look} look found {unlinked}"
        # And every word of it reads, those stepped back among them.
        faint = faint_words(page)
        assert faint == [], f"words.js at {size} in the {look} look found {faint}"
    finally:
        opened.close()


@dataclass(frozen=True)
class Look:
    """The look he accepted at one window, as interface.md's table gives it, in px.

    Each is measured in the dark look from the window's top left, the page at its top: the one
    left edge; the mark's line; the title and the sentence; where the first row starts; a row's
    drawing, name and pitch; a row inside an opened one and a row inside that; a row of those
    at rest once their fold is opened; and the sprig in the cursor's margin.
    """

    edge: float
    line_top: float
    line_tall: float
    title_top: float
    sentence_top: float
    first_row: float
    drawing_wide: float
    drawing_tall: float
    name: float
    name_size: float
    pitch: float
    inside_mark: float
    inside_words: float
    inside_pitch: float
    deeper_mark: float
    rested_drawing_wide: float
    rested_drawing_tall: float
    rested_name_size: float
    rested_pitch: float
    sprig_wide: float
    sprig_tall: float
    sprig_left: float


LOOK = {
    DESK: Look(
        edge=369,
        line_top=16,
        line_tall=44,
        title_top=64,
        sentence_top=120,
        first_row=210,
        drawing_wide=52,
        drawing_tall=60,
        name=429,
        name_size=25,
        pitch=65,
        inside_mark=429,
        inside_words=457,
        inside_pitch=36,
        deeper_mark=457,
        rested_drawing_wide=40,
        rested_drawing_tall=46,
        rested_name_size=20,
        rested_pitch=48,
        sprig_wide=17.6,
        sprig_tall=11.2,
        sprig_left=24,
    ),
    PHONE: Look(
        edge=23,
        line_top=4,
        line_tall=44,
        title_top=52,
        sentence_top=92,
        first_row=193,
        drawing_wide=44,
        drawing_tall=51,
        name=71,
        name_size=20,
        pitch=72,
        inside_mark=71,
        inside_words=94,
        inside_pitch=47,
        deeper_mark=94,
        rested_drawing_wide=36,
        rested_drawing_tall=41,
        rested_name_size=17,
        rested_pitch=61,
        sprig_wide=16,
        sprig_tall=11.2,
        sprig_left=20,
    ),
}
# How far a measure may stand from the look's and still be it: a pixel or two, since the
# table's are whole pixels read off a picture.
LOOK_WITHIN = 2
# The most of the first window the head may take before the first row starts.
HEAD_SHARE = 1 / 4

# The page's measures as Look names them, with the page at its top, and beside them where the
# ink of each thing on the one left edge starts: the mark, the title's first letter, the
# sentence, each top row's drawing and the foot's dot. Ink is a letter's or a shape's own box,
# since a drawing's box holds room its lines don't reach. The outline must stand with core and
# a tree in it open, a cell inside that, the fold at rest open and the cursor on it.
LOOK_MEASURED = """() => {
  scrollTo({ top: 0, left: 0, behavior: "instant" });
  const one = (selector) => document.querySelector(selector);
  const box = (selector) => one(selector).getBoundingClientRect();
  const ink = (element) => {
    let left = Number.POSITIVE_INFINITY;
    const letters = document.createRange();
    const walker = document.createTreeWalker(element, NodeFilter.SHOW_TEXT);
    for (let node = walker.nextNode(); node !== null; node = walker.nextNode()) {
      if (node.textContent.trim() !== "") {
        letters.selectNodeContents(node);
        for (const each of letters.getClientRects()) {
          left = each.width > 0 ? Math.min(left, each.left) : left;
        }
      }
    }
    for (const shape of element.querySelectorAll("svg *")) {
      const drawn = shape.getBoundingClientRect();
      left = drawn.width + drawn.height > 0 ? Math.min(left, drawn.left) : left;
    }
    return left;
  };
  const sprig = getComputedStyle(one("#outline > .here > .line"), "::before");
  const px = (length) => Number.parseFloat(length);
  const edges = {
    "the mark": ink(one(".crest-mark")),
    "the title": ink(one("#title")),
    "the sentence": ink(one(".purpose")),
    "the foot": box(".foot .dot").left,
  };
  for (const drawing of document.querySelectorAll("#outline > [role=treeitem] > .line .sap")) {
    const called = drawing.parentElement.querySelector(".name").textContent;
    edges[`the drawing of ${called}`] = ink(drawing);
  }
  return {
    window: innerHeight,
    edges,
    look: {
      edge: ink(one("#title")),
      line_top: box(".crest-line").top,
      line_tall: box(".crest-line").height,
      title_top: box("#title").top,
      sentence_top: box(".purpose").top,
      first_row: box("#outline [role=treeitem]").top,
      drawing_wide: box(".repo:not(.resting) > .line .crown").width,
      drawing_tall: box(".repo:not(.resting) > .line .crown").height,
      name: box(".repo > .line .name").left,
      name_size: px(getComputedStyle(one(".repo > .line .name")).fontSize),
      pitch: box(".repo.fold > .line").height,
      inside_mark: box(".in > .node > .kid .g svg").left,
      inside_words: box(".in > .node > .kid .what").left,
      inside_pitch: box(".in > .node > .kid").height,
      deeper_mark: box(".deep > .node > .kid .g svg").left,
      rested_drawing_wide: box(".resting > .line .crown").width,
      rested_drawing_tall: box(".resting > .line .crown").height,
      rested_name_size: px(getComputedStyle(one(".resting > .line .name")).fontSize),
      rested_pitch: box(".resting > .line").height,
      sprig_wide: px(sprig.width),
      sprig_tall: px(sprig.height),
      sprig_left: -px(sprig.left),
    },
  };
}"""


@pytest.mark.parametrize("size", SIZES)
def test_the_page_keeps_the_measures_of_the_look_he_accepted(
    browser: Browser, code_served: Served, repos_daemon: StandIn, size: tuple[int, int]
) -> None:
    """The head, the one left edge and each kind of row stand where the look's table puts them."""
    root, _ = code_served
    opened = Opened(browser, f"{root}code/", size, "dark")
    try:
        page = opened.page
        opened.first(reads_whole)
        opened_to(page, repos_daemon, "tree")
        line(row(page, *AT_REST)).click()
        expect(repository(page, NOTES), "the fold didn't open to notes").to_be_visible()
        page.evaluate("document.fonts.ready.then(() => true)")
        page.wait_for_function("() => document.getAnimations().length === 0")
        said = page.evaluate(LOOK_MEASURED)
        wanted = LOOK[size[0]]
        astray = {
            name: (round(said["look"][name], 1), measure)
            for name, measure in asdict(wanted).items()
            if abs(said["look"][name] - measure) > LOOK_WITHIN
        }
        assert astray == {}, (
            f"at {size} these stand apart from the look, as (drawn, look): {astray}"
        )
        off = {
            name: round(left, 1)
            for name, left in said["edges"].items()
            if abs(left - wanted.edge) > LOOK_WITHIN
        }
        assert off == {}, f"at {size} these start off the one left edge, {wanted.edge} px: {off}"
        quarter = said["window"] * HEAD_SHARE
        first = said["look"]["first_row"]
        assert first <= quarter, (
            f"at {size} the first row starts {first} px down, past a quarter of the window"
        )
    finally:
        opened.close()


# How each row's own line is drawn, by the id it is named by, once nothing is still fading: how
# strong its drawing is, and whether its words stand in the quiet role, the name of the row
# the cursor is on left out, since that keeps the page's ink, and so are words quiet wherever
# they stand. Each line of facts, by the row holding it, says the same of its links.
STRENGTHS = """() => {
  const probe = document.createElement("span");
  probe.style.color = "var(--muted)";
  document.body.append(probe);
  const muted = getComputedStyle(probe).color;
  probe.remove();
  const words = (found) => {
    const quiet = found.filter((each) => getComputedStyle(each).color === muted).length;
    if (found.length === 0) return "none";
    if (quiet === found.length) return "quiet";
    return quiet === 0 ? "said" : "some";
  };
  const rows = {};
  for (const each of document.querySelectorAll("#outline [role=treeitem]")) {
    const line = each.firstElementChild;
    const drawing = line.querySelector(".sap, .g");
    const named = each.matches(".here, .quiet") ? "" : ".name, .what, ";
    rows[each.dataset.id] = {
      drawing: drawing ? getComputedStyle(drawing).opacity : "none",
      words: words([...line.querySelectorAll(`${named}.says`)]),
    };
  }
  const facts = {};
  for (const each of document.querySelectorAll("#outline .fact")) {
    facts[each.closest("[role=treeitem]").dataset.id] = words([...each.querySelectorAll("a")]);
  }
  return { rows, facts };
}"""


def stepped_back(drawn: dict[str, str], wanted: dict[str, str]) -> bool:
    """Whether a row `drawn` so is drawn as `wanted`, in each of the two it has to show."""
    return all(drawn[part] in (wanted[part], "none") for part in wanted) and drawn != {
        "drawing": "none",
        "words": "none",
    }


def test_everything_off_the_way_to_what_is_open_recedes(code_page: Page) -> None:
    """Once something is open, each row off the way to it has quiet words and a drawing at 45%."""
    said = code_page.evaluate(STRENGTHS)
    faint = {name: drawn for name, drawn in said["rows"].items() if not stepped_back(drawn, WHOLE)}
    assert faint == {}, f"with nothing open these rows were drawn faint: {faint}"
    # Both folds opened, so each is seen to recede as the rows it stands for do.
    opens(repository(code_page, CORE), "core")
    line(row(code_page, *RESTING_TREES)).click()
    expect(tree(code_page, OLD), "the fold didn't open core's resting trees").to_be_visible()
    code_page.wait_for_function("() => document.getAnimations().length === 0")
    said = code_page.evaluate(STRENGTHS)
    # Core is the deepest thing open, so all it holds is on the way, an opened fold's rows too.
    wrong = {
        name: drawn
        for name, drawn in said["rows"].items()
        if not stepped_back(drawn, RECEDED if name == named(*AT_REST) else WHOLE)
    }
    assert wrong == {}, f"with core open these rows were drawn otherwise: {wrong}"
    line(row(code_page, *AT_REST)).click()
    expect(repository(code_page, NOTES), "the fold didn't open to notes").to_be_visible()
    opens(tree(code_page, GROVE), "the grove")
    code_page.wait_for_function("() => document.getAnimations().length === 0")
    said = code_page.evaluate(STRENGTHS)
    core, grove = named("repository", CORE), named("tree", GROVE)
    on_the_way = {core, grove, named("cell", grove, CELL)}
    wrong = {
        name: drawn
        for name, drawn in said["rows"].items()
        if not stepped_back(drawn, WHOLE if name in on_the_way else RECEDED)
    }
    assert wrong == {}, f"with the grove open these rows were drawn otherwise: {wrong}"
    assert said["facts"][core] in ("quiet", "none"), f"core's facts kept their ink: {said['facts']}"
    assert said["facts"][grove] in ("said", "none"), f"the grove's facts lost it: {said['facts']}"
    # Stepped back, every word still reads: none is faded under the contrast the page keeps.
    found = faint_words(code_page)
    assert found == [], f"words.js on the opened outline found {found}"


# What the row under the cursor paints, of its own and on its line, and how its name and its
# margin's sprig are drawn beside the page's tint and another row's name.
CURSOR_PAINTS = """() => {
  const here = document.querySelector("#outline .here");
  const line = here.firstElementChild;
  const other = document.querySelector("#outline [role=treeitem]:not(.here) .name");
  const probe = document.createElement("span");
  probe.style.color = "var(--tint)";
  document.body.append(probe);
  const tint = getComputedStyle(probe).color;
  probe.remove();
  const paints = (element) => {
    const style = getComputedStyle(element);
    const edges = ["Top", "Right", "Bottom", "Left"].filter(
      (side) => Number.parseFloat(style[`border${side}Width`]) > 0,
    );
    return { fill: style.backgroundColor, ground: style.backgroundImage, shadow: style.boxShadow,
      edges, ring: style.outlineStyle };
  };
  const sprig = getComputedStyle(line, "::before");
  return {
    row: paints(here),
    line: paints(line),
    name: getComputedStyle(line.querySelector(".name")).color,
    other: getComputedStyle(other).color,
    tint,
    sprig: { content: sprig.content, mask: sprig.maskImage, fill: sprig.backgroundColor,
      wide: Number.parseFloat(sprig.width), across: line.getBoundingClientRect().width },
  };
}"""


def unpainted(page: Page) -> dict[str, object]:
    """Say what an element of `page` that paints nothing of its own computes to."""
    clear = page.evaluate(CLEAR)
    return {"fill": clear, "ground": "none", "shadow": "none", "edges": [], "ring": "none"}


@pytest.mark.parametrize("size", SIZES)
@pytest.mark.parametrize("look", LOOKS)
def test_the_cursor_is_ink_and_a_sprig_and_never_a_band(
    browser: Browser, code_served: Served, size: tuple[int, int], look: str
) -> None:
    """The row under the cursor paints nothing: its name takes the tint and a sprig its margin."""
    root, _ = code_served
    opened = Opened(browser, f"{root}code/", size, look)
    try:
        page = opened.page
        opened.first(reads_whole)
        page.locator("#outline").focus()
        page.keyboard.press("j")
        expect(cursor(page), "j didn't step to the fold").to_have_attribute(
            "data-id", named(*AT_REST)
        )
        said = page.evaluate(CURSOR_PAINTS)
        bare = unpainted(opened.page)
        assert said["row"] == bare, f"the cursor's row paints {said['row']}"
        assert said["line"] == bare, f"the cursor's line paints {said['line']}"
        assert said["name"] == said["tint"], f"the cursor's name isn't in the tint: {said}"
        assert said["other"] != said["tint"], f"a row without the cursor wears the tint: {said}"
        sprig = said["sprig"]
        assert sprig["content"] != "none", f"the cursor draws no sprig in its margin: {sprig}"
        assert sprig["mask"] != "none", (
            f"the sprig isn't cut to its shape, so it's a block: {sprig}"
        )
        assert sprig["fill"] == said["tint"], f"the sprig isn't in the tint: {said}"
        assert sprig["wide"] < sprig["across"] / 2, f"the sprig lies over its row: {sprig}"
    finally:
        opened.close()


def test_with_less_motion_asked_for_nothing_travels_or_fades(code_page: Page) -> None:
    """With reduced motion every duration is 0 s, and an opening and a shutting come at once."""
    core = repository(code_page, CORE)
    code_page.evaluate(TRAVELS_COUNTED)
    # With motion allowed the sprig comes in and an opening travels, so each is seen to stop.
    code_page.keyboard.press("j")
    code_page.keyboard.press("k")
    moving = code_page.evaluate(MOVING)
    assert moving != [], "nothing on the page takes time with motion allowed, proving nothing"
    code_page.keyboard.press("Enter")
    expect(core, "Return didn't open core").to_have_class(OPEN)
    travelled = code_page.evaluate(TRAVELLED)
    assert travelled > 0, "an opening travelled nowhere with motion allowed, proving nothing"
    code_page.keyboard.press("-")
    expect(core, "stepping out didn't shut core").not_to_have_class(OPEN, timeout=PACE_MS)
    code_page.emulate_media(reduced_motion="reduce")
    code_page.evaluate("() => { globalThis.travelled = 0; }")
    code_page.keyboard.press("j")
    code_page.keyboard.press("k")
    code_page.keyboard.press("Enter")
    expect(core, "Return didn't open core with less motion").to_have_class(OPEN)
    moving = code_page.evaluate(MOVING)
    assert moving == [], f"with less motion these still take time: {moving}"
    code_page.keyboard.press("-")
    # Read in the same turn as the key: a shutting that folded away would still be open.
    shut = code_page.evaluate("() => document.querySelector('#outline .repo.open') === null")
    assert shut, "with less motion a shutting row took its time"
    travelled = code_page.evaluate(TRAVELLED)
    assert travelled == 0, f"with less motion an opening and a shutting ran {travelled} animations"


# Where an opened row's first line and its ways out stand in the window once the page has come
# to rest, and how far it scrolled to: at rest is six frames running with no animation and the
# page where it was, since an opening's block grows while the page scrolls under it, and
# whether it got there within the milliseconds given.
RESTED_AT = """async (within) => {
  const frame = () => new Promise((done) => requestAnimationFrame(done));
  const until = performance.now() + within;
  let quiet = 0;
  let last = scrollY;
  while (quiet < 6 && performance.now() < until) {
    await frame();
    quiet = scrollY === last && document.getAnimations().length === 0 ? quiet + 1 : 0;
    last = scrollY;
  }
  const row = document.querySelector("#outline .deepest");
  const ways = row.querySelector(":scope > [role=group] > .ways").getBoundingClientRect();
  return { rested: quiet >= 6, top: row.firstElementChild.getBoundingClientRect().top,
    foot: ways.bottom, window: innerHeight, scrolled: scrollY };
}"""


def test_a_short_window_scrolls_only_as_far_as_shows_an_opened_rows_ways_out(
    browser: Browser, code_served: Served
) -> None:
    """Opening a row whose ways out fall under the window brings them to its foot and no further."""
    root, _ = code_served
    opened = Opened(browser, f"{root}code/", (PHONE, SHORT_PHONE), "dark")
    try:
        opened.first(reads_whole)
        opens(repository(opened.page, CORE), "core")
        at = opened.page.evaluate(RESTED_AT, PACE_MS)
        assert at["rested"], f"the page never came to rest once core was opened: {at}"
        # The ways out's foot rests on the window's, to the pixel a scroll rounds to.
        assert abs(at["foot"] - at["window"]) <= 1, (
            f"the page didn't rest with the ways out at the window's foot: {at}"
        )
        assert at["scrolled"] > 0, f"the ways out fit the window unscrolled, proving nothing: {at}"
        assert at["top"] >= 0, f"the opened row's first line was scrolled out of the window: {at}"
    finally:
        opened.close()


def test_y_copies_the_folder_of_the_row_the_cursor_is_on(code_opened: Opened) -> None:
    """The y key copies the cursor's row's folder and says so at the foot, or that it has none."""
    code_opened.context.grant_permissions(["clipboard-read", "clipboard-write"])
    code_page = code_opened.page
    reads_whole(code_page)
    asof = code_page.locator("#asof")
    code_page.keyboard.press("y")
    expect(asof, "y didn't say what it copied").to_have_text(f"Copied {CHECKOUT}.")
    copied = code_page.evaluate("() => navigator.clipboard.readText()")
    assert copied == CHECKOUT, f"y copied {copied!r}, not core's folder"
    code_page.keyboard.press("j")
    code_page.keyboard.press("y")
    expect(asof, "y on a fold didn't say it has no folder").to_have_text(
        "The row you're on has no folder to copy."
    )
