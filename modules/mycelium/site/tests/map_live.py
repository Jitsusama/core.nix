"""What the map's live test stands its page up with, apart from the cases that read it.

The stand-in node's realms: node.json's, with the balance service's reading
made fresh as a case starts, that realm grown to a day's talk or a
thousand cells (grown), and the made-up fleet fleet.ts tells (fleet), read
by a page whose clock is held at the moment it is told at. The
real sites' server beside the node, its feed as home.nix declares it
(NODE_KINDS), and a tab on the page that fails its case on anything logged.
And how a case waits on what the page says of itself and
reads where it drew its marks. The map's check loads this as a pytest plugin
(`-p map_live`) for its fixtures, after live_page, and map-reads-live-test.py
imports the rest by name, the check putting this folder on Python's path.
"""

import copy
import json
import os
import re
import subprocess
import time
from contextlib import contextmanager
from pathlib import Path
from typing import TYPE_CHECKING

import pytest
from live_page import SIZES, Opened, Served, serving
from playwright.sync_api import Browser, Locator, Page, expect
from stand_in_daemon import StandIn

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator


type Record = dict[str, object]
type Kinds = dict[str, list[Record]]

HERE = Path(__file__).parent
PHONE_SIZE, DESK_SIZE = SIZES[0], SIZES[-1]
# The page takes a reading at most every 2 seconds (feeds.ts's FLOOR_MS), and a loaded
# builder's frames come late, so what a case waits for has this long to be said. A wait ends
# the moment the page says it, so the room costs a run that passes nothing.
SOON_MS = 20_000
# How many marks the map draws of node.json's realm, seven sessions and a receptor, and the
# receptor's name.
MARKS = 8
RECEPTOR = "calls@kestrel"
# A realm the size of a day: the 243 cells of the drawing Joel said yes to, with the 831
# pairs a real day's record held when the map was first drawn by talk.
DAY_CELLS = 243
DAY_PAIRS = 831
# A realm of a thousand cells, which he plans to keep, and the pairs a day of them talk in.
THOUSAND = 1000
THOUSAND_PAIRS = 1845
# How many cells a work of a grown realm holds, its first leading it, and which cells need
# him and are stuck.
CREW = 14
GROWN_NEEDS = (2 * CREW, 5 * CREW + 3, 6)
GROWN_STUCK = (7 * CREW, CREW + 3)
RECEPTORS = ("calls", "mail", "calendar", "reviews")
# Which cell of each seven the one that leads its work made.
MADE = 3
WORKS = (
    "Rig The Skiff",
    "Chart The Harbour",
    "Mend The Sails",
    "Tar The Hull",
    "Sound The Channel",
    "Stock The Galley",
    "Trim The Lamps",
    "Splice The Lines",
    "Read The Tides",
    "Raise The Mast",
    "Caulk The Deck",
    "Log The Voyage",
    "Set The Anchor",
    "Sew The Flags",
)
# A day's realm as the map draws it: its sessions, four receptors and three makers that ended.
DAY_MARKS = DAY_CELLS + len(RECEPTORS) + 3


def now_ms() -> int:
    """Give this moment as the node writes when a tie was last heard."""
    return int(time.time() * 1000)


def said_now(at: float | None = None) -> str:
    """Give this moment, or the time `at`, as the node writes when a thing was said."""
    return time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(at))


def address(nth: int) -> str:
    """Give the address of the `nth` cell of a grown realm, as the mesh shapes one."""
    return f"C{nth:05d}"


def grown(cells: int, pairs: int) -> Kinds:
    """Give node.json's realm grown to `cells` sessions that talk in `pairs` pairs, heard today.

    Its talk piles up as a day's does: a sixth of the cells have said nothing, each of the
    rest talks with the one that leads its work of CREW, five cells are an end of a third of
    the talk, and the rest falls inside a work. Every seventh cell was made by the one that
    leads its work and three by a maker that has ended; three need him and two are stuck;
    four receptors stand at its edge, three of them feeding cells. The same figures give the
    same realm, so the map lays it out the same on every run.
    """
    reading: Kinds = json.loads((HERE / "node.json").read_text())["kinds"]
    session, receptor = reading["cell"][0], reading["cell"][-1]
    talking = cells - cells // 6
    heard = now_ms()
    seed = 7

    def pick(below: int) -> int:
        nonlocal seed
        seed = (seed * 1_103_515_245 + 12_345) % 2**31
        return (seed >> 8) % below

    ties: dict[str, Record] = {}

    def tie(one: int, other: int) -> None:
        ends = sorted((address(one), address(other)))
        busy = pick(40)
        if one != other:
            ties.setdefault(
                f"tie:{ends[0]}~{ends[1]}",
                {
                    "key": f"tie:{ends[0]}~{ends[1]}",
                    "heard": heard - pick(9) * 40 * 60_000,
                    "hour": [busy // 4, busy // 9],
                    "today": [busy, busy // 2],
                    "strength": 1 + busy,
                },
            )

    for nth in range(talking):
        tie(nth, nth - nth % CREW)
    for _ in range(pairs * 40):
        if len(ties) >= pairs:
            break
        one = pick(talking)
        tie(one, pick(5) * CREW if pick(3) == 0 else one - one % CREW + pick(CREW))
    sessions: list[Record] = []
    for nth in range(cells):
        leads = nth % CREW == 0 and nth // CREW < len(WORKS)
        standing = "moving" if nth < talking and nth % 2 else "quiet"
        if nth in GROWN_NEEDS:
            standing = "needs-you"
        elif nth in GROWN_STUCK:
            standing = "stuck"
        maker = address(nth - nth % CREW) if nth % 7 == MADE and nth < talking else None
        sessions.append(
            {
                **copy.deepcopy(session),
                "key": f"cell:{address(nth)}",
                "name": address(nth),
                "machine": "osprey" if nth % 3 == 0 else "kestrel",
                "title": WORKS[nth // CREW] if leads else f"Hand {nth} Of The Crew",
                "window": None,
                "standing": standing,
                "asks": "Which thread: the waxed or the plain?" if nth in GROWN_NEEDS else None,
                "started_by": f"ENDED{nth}" if talking <= nth < talking + 3 else maker,
                "started_by_from": "book",
            }
        )
    senses: list[Record] = [
        {**copy.deepcopy(receptor), "key": f"cell:{sense}@kestrel", "name": f"{sense}@kestrel"}
        for sense in RECEPTORS
    ]
    fed: list[Record] = [
        {
            "key": f"fed:{sense}@kestrel~{address(taker)}",
            "receptor": f"{sense}@kestrel",
            "cell": address(taker),
            "at": said_now(),
        }
        for nth, sense in enumerate(RECEPTORS[:3])
        for taker in range(nth * CREW, nth * CREW + 3 - nth)
    ]
    return {**reading, "cell": sessions + senses, "tie": list(ties.values()), "fed": fed}


# How many marks the map draws of the made-up fleet: its 131 sessions.
FLEET_MARKS = 131


def fleet() -> Kinds:
    """Give the made-up fleet as the node tells it, as of the moment fleet.ts tells it at.

    The check that builds the page has fleet.ts say it once (FLEET, as tell-fleet.ts writes
    it), so Node's cases and these are held to one fleet. A tie heard a day ago is no tie,
    and the page fades each to the millisecond it reads, which moves the layout: so a page
    that reads the fleet has its clock held at that moment (at_the_fleets_moment), where
    its ties are as fresh as told and every load lays the same web out.
    """
    kinds: Kinds = json.loads(Path(os.environ["FLEET"]).read_text())["kinds"]
    return kinds


def fleet_moment() -> int:
    """Give the moment the fleet is told at, in ms, which a page reading it holds its clock to."""
    at: int = json.loads(Path(os.environ["FLEET"]).read_text())["at"]
    return at


def at_the_fleets_moment(page: Page) -> None:
    """Hold what `page` reads as this moment at the one the fleet is told at, before it loads.

    Only the moment the page reads its records at stands still (feeds.ts asks Date.now):
    its timers, its frames and what it measures of them run on, so it draws, glides and
    waits as it does on any day, and a frame's cost is still its own.
    """
    page.add_init_script(f"Date.now = () => {fleet_moment()};")


def fleet_picture(page: Page) -> str:
    """Say what lays this picture of the fleet out again, for a case that fails on it."""
    size = page.viewport_size or {"width": 0, "height": 0}
    held = said_now(fleet_moment() / 1000)
    return (
        f"the fleet as tell-fleet.ts tells it, the page's clock held at {held}, in a window "
        f"{size['width']} by {size['height']}: the same at every load"
    )


def fleet_names() -> dict[str, str]:
    """Give what the page calls each cell of the fleet, by its address.

    A cell of it is named by its window's title, less pi's letter and its folder.
    """
    return {
        str(cell["name"]): str(cell["title"]).removeprefix("\u03c0 - ").removesuffix(" - harbour")
        for cell in fleet()["cell"]
    }


def fleet_needs() -> set[str]:
    """Give the cells of the fleet that need him, by their addresses."""
    return {str(cell["name"]) for cell in fleet()["cell"] if cell["standing"] == "needs-you"}


def fleet_strong() -> list[list[str]]:
    """Give the two ends of each pair of the fleet strong enough that its line is a heavy one."""
    strong: int = json.loads(Path(os.environ["FLEET"]).read_text())["strong"]
    return [
        str(tie["key"]).removeprefix("tie:").split("~")
        for tie in fleet()["tie"]
        if float(str(tie["strength"])) >= strong
    ]


# How long ago a pair of the fleet's was last heard, at the most, for its line to be plain
# to see: fleet.ts tells a pair strong and heard this minute, plain and heard this hour, or
# faint and hours old.
PLAIN_WITHIN_MS = 60 * 60_000


def fleet_plain() -> list[list[str]]:
    """Give the two ends of each pair of the fleet whose line is plain to see: heard this hour."""
    since = fleet_moment() - PLAIN_WITHIN_MS
    return [
        str(tie["key"]).removeprefix("tie:").split("~")
        for tie in fleet()["tie"]
        if float(str(tie["heard"])) >= since
    ]


def lines_of(kinds: Kinds) -> int:
    """Count the lines the map draws of `kinds`: each pair, each making and each feeding."""
    made = [cell for cell in kinds["cell"] if cell.get("started_by") is not None]
    return len(kinds["tie"]) + len(made) + len(kinds["fed"])


def own_of(kinds: Kinds, cell: str) -> set[str]:
    """Give the cells `cell` is drawn with once opened: itself, and each it talks with or made."""
    own = {cell}
    for tie in kinds["tie"]:
        ends = str(tie["key"]).removeprefix("tie:").split("~")
        if cell in ends:
            own.update(ends)
    for each in kinds["cell"]:
        if each.get("started_by") == cell:
            own.add(str(each["name"]))
        if each["name"] == cell and each.get("started_by") is not None:
            own.add(str(each["started_by"]))
    for fed in kinds["fed"]:
        if fed["cell"] == cell:
            own.add(str(fed["receptor"]))
    return own


def balance(*held: Record) -> Record:
    """Give the balance service's reading of node.json's two machines, read now, holding `held`.

    A reading is fresh for three minutes, so it is made as a case starts, never kept in
    node.json; with nothing held the realm is even.
    """
    loads = {"kestrel": (3, 0.4, True), "osprey": (2, 0.8, False)}
    return {
        "key": "balance:kestrel",
        "at": said_now(),
        "held": list(held),
        "machines": [
            {"machine": name, "busy": busy, "idle": 1, "load": load, "over": False, "room": room}
            for name, (busy, load, room) in loads.items()
        ],
    }


def feeding(cell: str, ago: int = 0) -> Record:
    """Give a feeding of `cell` by node.json's receptor, said `ago` seconds ago."""
    said = said_now(time.time() - ago)
    return {"key": f"fed:{RECEPTOR}~{cell}", "receptor": RECEPTOR, "cell": cell, "at": said}


# The to-do daemon's socket in a case's folder: there only where a case stands one in.
TO_DO = "to-do.sock"


def looks(folder: Path) -> dict[str, object]:
    """Give the to-do daemon's feed as home.nix declares it, its socket in `folder` or away."""
    return {"socket": str(folder / TO_DO), "kinds": json.loads(os.environ["TO_DO_KINDS"])}


# The agents daemon's socket in a case's folder: there only where a case stands one in.
AGENTS = "agents.sock"


def talks(folder: Path) -> dict[str, object]:
    """Give the agents daemon's feed as home.nix declares it, its socket in `folder` or away."""
    return {"socket": str(folder / AGENTS), "kinds": json.loads(os.environ["AGENTS_KINDS"])}


def serve(folder: Path, node: StandIn) -> Iterator[Served]:
    """Serve the map through the real server beside `node`, its feeds as home.nix declares."""
    feeds = {
        "node": {"socket": str(node.path), "kinds": json.loads(os.environ["NODE_KINDS"])},
        "to-do": looks(folder),
        "agents": talks(folder),
    }
    with serving(folder, {"mycelium": os.environ["MYCELIUM_SITE"]}, feeds) as served:
        yield served


# The name the sites' server answers its acting pages by, as home.nix names it.
ACTING = "live.localhost"


# Where the stand-in for the desktop's opener keeps the address it was handed, beside it.
OPENED = "opened.txt"

# Stands in for what opens an address in his browser: it keeps the address the prover hands
# it, which a case then opens in the browser it drives.
OPENER = f"""#!/bin/sh
printf '%s' "$1" > "$(dirname "$0")/{OPENED}"
"""

# The link a page follows to have its browser proven, as the server names it.
PROVE = "sites-prove:"

# Keeps each proving link the page follows, in place of a desktop to hand it to.
FOLLOWS = f"""(() => {{
  const pressed = HTMLElement.prototype.click;
  globalThis.followed = [];
  HTMLAnchorElement.prototype.click = function () {{
    if (this.protocol === "{PROVE}") {{
      globalThis.followed.push(this.href);
    }} else {{
      pressed.call(this);
    }}
  }};
}})();"""


def serve_acting(folder: Path, node: StandIn, agents: StandIn) -> Iterator[Served]:
    """Serve the map beside `node` as a machine does: its acts, in a proven browser alone.

    The feed takes the acts home.nix names, from a page on the acting name in a browser
    proven as his, by a word the server keeps in a folder of this case's own. A talk and
    an answer are asked of `agents`, which stands in for the launcher's daemon and feeds
    the page his talks as home.nix declares them.
    """
    feed = {
        "socket": str(node.path),
        "kinds": json.loads(os.environ["NODE_KINDS"]),
        "acts": json.loads(os.environ["NODE_ACTS"]),
    }
    mounts = {"mycelium": os.environ["MYCELIUM_SITE"]}
    opener = folder / "opener"
    opener.write_text(OPENER)
    opener.chmod(0o755)
    proving = {"proof": str(folder / "proof"), "opener": str(opener)}
    asked = {"socket": str(agents.path), "kinds": json.loads(os.environ["AGENTS_KINDS"])}
    feeds = {"node": feed, "to-do": looks(folder), "agents": asked}
    with serving(folder, mounts, feeds, acting=ACTING, proving=proving) as served:
        yield served


def follows_the_proving_link(page: Page) -> None:
    """Have `page` keep each proving link it follows, where no desktop is there to take it."""
    page.add_init_script(FOLLOWS)


def proves(folder: Path, page: Page) -> None:
    """Prove `page`'s browser as his desktop does, once the page has followed the link.

    The server's own prover lays a ticket and hands the stand-in opener its address, which
    is opened in a tab beside the page, as his browser opens it, and closed once it says so.
    """
    page.wait_for_function("globalThis.followed?.length === 1", timeout=SOON_MS)
    config = str(folder / "config.json")
    subprocess.run([os.environ["LOCAL_SITES"], "--config", config, "prove", PROVE], check=True)
    tab = page.context.new_page()
    tab.goto((folder / OPENED).read_text())
    expect(tab.locator("p"), "the ticket's page never said it proved").to_contain_text("proven")
    tab.close()


def serve_realm(folder: Path, kinds: Kinds) -> Iterator[Served]:
    """Serve the map beside a stand-in node holding `kinds`, which leaves once the case ends."""
    stand_in = StandIn(folder / "node.sock", "node", kinds).start()
    yield from serve(folder, stand_in)
    stand_in.leave()


@pytest.fixture
def node(tmp_path: Path) -> Iterator[StandIn]:
    """Stand in for the mycelium's node, holding node.json's realm and an even balance."""
    kinds: Kinds = json.loads((HERE / "node.json").read_text())["kinds"]
    stand_in = StandIn(tmp_path / "node.sock", "node", {**kinds, "balance": [balance()]}).start()
    yield stand_in
    stand_in.leave()


@pytest.fixture
def served(tmp_path: Path, node: StandIn) -> Iterator[Served]:
    """Serve the map beside the stand-in node."""
    yield from serve(tmp_path, node)


@pytest.fixture
def agents(tmp_path: Path) -> Iterator[StandIn]:
    """Stand in for the launcher's daemon, asked each talk and answer, which has told no talk."""
    stand_in = StandIn(tmp_path / AGENTS, "agents", {"talks": []}).start()
    yield stand_in
    stand_in.leave()


@pytest.fixture
def acting_served(tmp_path: Path, node: StandIn, agents: StandIn) -> Iterator[Served]:
    """Serve the map beside the stand-in node, on a server that lets its pages act."""
    yield from serve_acting(tmp_path, node, agents)


@pytest.fixture
def day_served(tmp_path: Path) -> Iterator[Served]:
    """Serve the map beside a node holding a day's realm."""
    yield from serve_realm(tmp_path, grown(DAY_CELLS, DAY_PAIRS))


@pytest.fixture
def thousand_served(tmp_path: Path) -> Iterator[Served]:
    """Serve the map beside a node holding a thousand cells."""
    yield from serve_realm(tmp_path, grown(THOUSAND, THOUSAND_PAIRS))


@pytest.fixture
def fleet_served(tmp_path: Path) -> Iterator[Served]:
    """Serve the map beside a node holding the made-up fleet."""
    yield from serve_realm(tmp_path, fleet())


@pytest.fixture
def tieless_served(tmp_path: Path) -> Iterator[Served]:
    """Serve the map beside a node too old to serve ties: node.json's realm without that kind."""
    kinds: Kinds = json.loads((HERE / "node.json").read_text())["kinds"]
    del kinds["tie"]
    yield from serve_realm(tmp_path, kinds)


@pytest.fixture
def networkless(tmp_path: Path) -> Iterator[StandIn]:
    """Stand in for a node that tells no networks: node.json's realm without them."""
    kinds: Kinds = json.loads((HERE / "node.json").read_text())["kinds"]
    del kinds["network"]
    stand_in = StandIn(tmp_path / "node.sock", "node", kinds).start()
    yield stand_in
    stand_in.leave()


@pytest.fixture
def networkless_served(tmp_path: Path, networkless: StandIn) -> Iterator[Served]:
    """Serve the map beside the node that tells no networks."""
    yield from serve(tmp_path, networkless)


def home(served: Served, at: str = "") -> str:
    """Give the map's address on the server `served`, with what `at` adds to it."""
    root, _ = served
    return f"{root}mycelium/{at}"


@contextmanager
def visiting(
    browser: Browser,
    address: str,
    size: tuple[int, int] = DESK_SIZE,
    look: str = "dark",
    before: Callable[[Page], None] | None = None,
) -> Iterator[Opened]:
    """Open `address` at `size` in `look`, readied by `before`, and close it whatever failed.

    Closing fails on anything the page logged, so a case that failed says that too.
    """
    opened = Opened(browser, address, size, look, before)
    try:
        yield opened
    finally:
        opened.close()


@pytest.fixture
def opened(browser: Browser, served: Served) -> Iterator[Opened]:
    """Open the map at a desk's width in the dark look, failing at the end on anything logged."""
    with visiting(browser, home(served)) as tab:
        yield tab


@pytest.fixture
def page(opened: Opened) -> Page:
    """Hand over the map at rest: node.json's web laid out and drawn."""
    at_rest(opened.page)
    return opened.page


def at_rest(page: Page, marks: int = MARKS, timeout: int = SOON_MS) -> None:
    """Wait until the map says it has drawn `marks` marks and come to rest."""
    web = page.locator("#web")
    expect(web, f"the map never drew {marks} marks").to_have_attribute(
        "data-marks", str(marks), timeout=timeout
    )
    expect(web, "the map never came to rest").to_have_attribute(
        "data-state", "settled", timeout=timeout
    )


def drawn_whole(page: Page, marks: int) -> None:
    """Wait until the map has drawn `marks` marks with the page's own faces in.

    A name is placed by how wide its words draw, so the map places them again once the faces
    arrive, and what a case measures of the names is read only after that.
    """
    at_rest(page, marks)
    page.evaluate("() => document.fonts.ready.then(() => true)")
    at_rest(page, marks)


@contextmanager
def visiting_the_fleet(
    browser: Browser, served: Served, size: tuple[int, int] = DESK_SIZE, look: str = "dark"
) -> Iterator[Opened]:
    """Open the map beside the fleet's node at `size` in `look`, drawn whole, at its moment.

    Every page that reads the fleet comes through here, so none reads it by the day's own
    clock, where its ties would be a day old and its layout another at each run.
    """
    with visiting(browser, home(served), size, look, at_the_fleets_moment) as tab:
        tab.first(lambda page: drawn_whole(page, FLEET_MARKS))
        yield tab


# Slows the page's own clock, and the timers set by it, while a case asks (`paced`): a glide
# of 240 ms then lasts as long as the case needs to do something inside it, and ends as it
# would. And counts each glide the map begins.
PACED = """(() => {
  const real = performance.now.bind(performance);
  let [rate, at, base] = [1, real(), real()];
  performance.now = () => at + (real() - base) * rate;
  globalThis.paced = (next) => { at = performance.now(); base = real(); rate = next; };
  const later = globalThis.setTimeout.bind(globalThis);
  globalThis.setTimeout = (run, ms = 0, ...rest) => later(run, ms / rate, ...rest);
  globalThis.glides = 0;
  document.addEventListener("DOMContentLoaded", () => {
    const web = document.querySelector("#web");
    new MutationObserver((moves) => {
      for (const move of moves) {
        if (move.oldValue !== "gliding" && web.dataset.state === "gliding") {
          globalThis.glides += 1;
        }
      }
    }).observe(web, { attributes: true, attributeFilter: ["data-state"], attributeOldValue: true });
  });
})()"""
# How many times slower the page's clock runs while a case does something inside a glide.
SLOWED = 60


def fingered(page: Page) -> None:
    """Have `page` answer as it does under a finger: its pointer coarse, as a phone's is."""
    touch = {"enabled": True, "maxTouchPoints": 1}
    page.context.new_cdp_session(page).send("Emulation.setTouchEmulationEnabled", touch)
    if not page.evaluate("() => matchMedia('(pointer: coarse)').matches"):
        pytest.fail("the browser's pointer stayed fine, so no finger was held")


def closer(page: Page, times: str | None) -> None:
    """Expect the map to say it is `times` times in and at rest, or the whole web for none."""
    web = page.locator("#web")
    if times is None:
        expect(web, "the map never came back to the whole web").not_to_have_attribute(
            "data-closer", re.compile("."), timeout=SOON_MS
        )
    else:
        expect(web, f"the map never went {times} times in").to_have_attribute(
            "data-closer", times, timeout=SOON_MS
        )
    expect(web, "the map never came to rest").to_have_attribute(
        "data-state", "settled", timeout=SOON_MS
    )
    # The map says its view as a turn is heard and draws it in the next frame (gestures.ts):
    # what a case reads after this is that frame's, never the one before.
    page.evaluate("() => new Promise(requestAnimationFrame)")


# Every line the page's feeds send it, kept from before its own script runs, so a case can
# wait on what the page was told where the page itself says nothing of it.
FED = """globalThis.fed = [];
globalThis.WebSocket = class extends WebSocket {
  constructor(...asked) {
    super(...asked);
    this.addEventListener("message", (event) => globalThis.fed.push(String(event.data)));
  }
};"""


def is_told(page: Page, words: str) -> None:
    """Wait until one of the page's feeds has sent it a line holding `words`, and it read it."""
    page.wait_for_function(
        "(words) => globalThis.fed.some((line) => line.includes(words))",
        arg=words,
        timeout=SOON_MS,
    )
    page.evaluate("() => new Promise((done) => setTimeout(done, 0))")


def stands(page: Page, state: str, timeout: int = SOON_MS) -> None:
    """Expect the foot to say the map stands as `state`."""
    expect(page.locator("#asof"), f"the map never said it was {state}").to_have_attribute(
        "data-state", state, timeout=timeout
    )


def foot(page: Page) -> Locator:
    """Find the foot's one line, the page's status."""
    return page.locator("#asof")


def mark(page: Page, cell: str) -> Locator:
    """Find the mark of `cell` on the map."""
    return page.locator(f'#cells [data-key="c:{cell}"]')


def here(page: Page) -> str:
    """Give the cell whose mark the keys rest on."""
    key = page.locator("#cells [data-here]").get_attribute("data-key") or ""
    return key.removeprefix("c:")


def rested_on(page: Page) -> str:
    """Have the keys take the cell the page rests on, and give that cell.

    A page at rest holds no cell, so a case that walks from the one it rests on, or reads
    the keys' own name, has the keys take it as a reader does who goes in to it and steps
    back out: Return opens the cell the page rests on and Return again shuts it, the keys
    left holding it and the view where it was.
    """
    web = page.locator("#web")
    page.keyboard.press("Enter")
    expect(web, "Return went in to no cell").to_have_attribute(
        "data-within", re.compile("^c:"), timeout=SOON_MS
    )
    page.keyboard.press("Enter")
    expect(web, "Return again didn't step back out").not_to_have_attribute(
        "data-within", re.compile("."), timeout=SOON_MS
    )
    expect(web, "the map never came to rest").to_have_attribute(
        "data-state", "settled", timeout=SOON_MS
    )
    return here(page)


# Where each mark stands, by its cell: the middle stage.ts writes it at, to the tenth of a px.
PLACED = """() => Object.fromEntries(
  [...document.querySelectorAll("#cells [data-key]")].map((each) =>
    [each.dataset.key.slice(2), each.getAttribute("transform").match(/-?[\\d.]+/g).map(Number)]))"""


def placed(page: Page) -> dict[str, list[float]]:
    """Give where each mark stands on the map, by its cell."""
    places: dict[str, list[float]] = page.evaluate(PLACED)
    return places


def moved(before: dict[str, list[float]], after: dict[str, list[float]]) -> dict[str, object]:
    """Give each mark of `before` that `after` holds elsewhere, as where it was and where it is."""
    return {
        cell: (place, after[cell])
        for cell, place in before.items()
        if cell in after and after[cell] != place
    }
