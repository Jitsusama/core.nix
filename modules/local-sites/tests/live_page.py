"""What every live page's browser test shares: the sites' server, Chromium and a tab.

A page's test serves the page as Nix builds it through the real local-sites
server, beside a stand-in daemon (stand_in_daemon.py) in place of the one its
feed reads, and reads it in headless Chromium. The server, the browser, a tab
keeping what the page logs and the web-design skill's page checks are the same
for every page, so they live here once and each page's test says only what its
page holds. So does how a page that acts is served: on the acting name, its
browser proven by the server's own prover through a stand-in for his desktop's
opener (proving_in, follows_the_proving_link, proves). A test loads this as a
pytest plugin (`-p live_page`), which gives it the `browser` fixture. The
server and the kit come from LOCAL_SITES and LOCAL_SITES_SHARED (what every
site shares: the kit, and the theme's web kit as web/), the home's strip
styles from STRIP and the skill from WEB_SKILL, as the check running the test
sets them. Each page also keeps to
a budget (Budget, Opened.keeps_to), so the cost Joel asked to be cut on 17
November can't creep back unseen.

Long because a tab's checks read what the same tab asked for, logged and
unfolded, so the tab, what serves it and what it is held to stay together.
"""

import json
import os
import re
import socket
import subprocess
import time
import warnings
from contextlib import contextmanager
from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING
from urllib.parse import urljoin, urlsplit

import pytest
from playwright.sync_api import (
    Browser,
    BrowserContext,
    ConsoleMessage,
    Error,
    Page,
    Request,
    expect,
    sync_playwright,
)
from playwright.sync_api import TimeoutError as PlaywrightTimeoutError

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator, Mapping, Sequence

# How long the sites' server has to start listening.
STARTING_S = 5
# What Playwright says when a tab's renderer died under it, rather than the page
# failing: the first while it loads, the second to an expect waiting on it.
# Should a later Playwright word it otherwise, a crash fails the test at once,
# as it did before Opened retried it.
CRASHES = ("Page crashed", "Target crashed")
# A phone's width and a desk's, the two the skill's checks are held at.
SIZES = [(390, 844), (1440, 900)]
LOOKS = ["dark", "light"]
KILOBYTE = 1024
# The browser's own lines once the sites' server is gone: the feed's next try to
# connect, and a file or fetch the server was answering at the kill or is asked
# for after. Only the errors a server going away gives, so a stale page that
# fails some other way, such as a name that won't resolve, still fails. The
# browser's line names no address, so one refused at another port passes too.
SERVER_GONE = [
    "WebSocket connection to",
    *(
        f"Failed to load resource: net::ERR_{error}"
        for error in [
            "CONNECTION_REFUSED",
            "CONNECTION_RESET",
            "CONNECTION_ABORTED",
            "CONNECTION_CLOSED",
            "EMPTY_RESPONSE",
            "CONTENT_LENGTH_MISMATCH",
            "INCOMPLETE_CHUNKED_ENCODING",
        ]
    ),
]
# What the server answers a file the browser already holds unchanged.
NOT_MODIFIED = 304
OK = 200
# The mark index.html sets on a page held unseen, which goes once it is shown.
_WAITS = re.compile(r"\bwaits\b")
# The tags a page draws most of, most first, to say what grew past a budget.
MOST_DRAWN = """() => {
  const counts = {};
  for (const each of document.getElementsByTagName('*')) {
    counts[each.localName] = (counts[each.localName] ?? 0) + 1;
  }
  return Object.entries(counts).sort((a, b) => b[1] - a[1]).slice(0, 5);
}"""
# The longest a page held unseen until it draws (index.html's `waits`) stays so, as its
# site.css alone holds it, read as the length its cap is set to rather than timed, and how
# long one that never draws may take to be seen before it counts as never shown. That is
# long, since a loaded builder's frames come late, and says nothing of when the cap came.
UNSEEN_MS = 1000
CAPPED_MS = 10_000
# What keeps a page from being measured, or nothing: a face on its way or one that failed, asked
# of a page laid out, as layout is what fetches a face, and no stand-in, which names a face of
# the machine's own; or, unless it `may` be, the page held unseen (index.html's `waits`).
HELD_BY = """(may) => {
  void document.body.offsetHeight;
  const kit = [...document.fonts].filter((face) => !face.family.includes("Stand-in"));
  const late = kit.find((face) => ["loading", "error"].includes(face.status));
  if (late !== undefined) return `short the face ${late.family} (${late.status})`;
  return may || document.body.checkVisibility({ opacityProperty: true }) ? "" : "unseen";
}"""
# A page's cap held still, so only what a test does can show a page held unseen, however
# slowly a loaded builder runs it, and a page shown anyway was shown by the act and not the
# clock. Kept on the document itself, so it holds from the first paint.
CAP_HELD = """const held = new CSSStyleSheet();
held.replaceSync(".waits body { animation-play-state: paused !important; }");
document.adoptedStyleSheets = [...document.adoptedStyleSheets, held];
globalThis.capHeld = true;"""
# How a page held unseen until it draws meets the reader's first Tab:
# whether it still waited and when, read before the page's own listeners hear the key, then on
# the frame after, once focus has moved, the body's opacity, what took focus, whether its ring
# is drawn and whether it stands in the window.
# The way home's width as it stands, and with the key it says taken off it, as before the
# kit's script says one: the two are one where the key's room is held from the first paint.
WIDE_WITH_AND_WITHOUT_ITS_KEY = """(way) => {
  const wide = () => way.getBoundingClientRect().width;
  const key = way.getAttribute("aria-keyshortcuts");
  const withKey = wide();
  way.removeAttribute("aria-keyshortcuts");
  const without = wide();
  way.setAttribute("aria-keyshortcuts", key);
  return [withKey, without];
}"""

TABBED = """addEventListener("keydown", (event) => {
  if (event.key !== "Tab" || globalThis.tabbed !== undefined) {
    return;
  }
  const waits = document.documentElement.classList.contains("waits");
  globalThis.tabbed = { waits, at: performance.now() };
  requestAnimationFrame(() => {
    const focused = document.activeElement;
    const ring = getComputedStyle(focused);
    const box = focused.getBoundingClientRect();
    globalThis.seen = {
      at: performance.now(),
      opacity: getComputedStyle(document.body).opacity,
      focused: focused.textContent.trim(),
      ring: ring.outlineStyle !== "none" && Number.parseFloat(ring.outlineWidth) > 0,
      inView: box.width > 0 && box.top >= 0 && box.bottom <= innerHeight,
    };
  });
}, { capture: true });"""
# When a page held unseen is first seen: each frame reads the body's opacity until it is whole.
# Also the cap the page loaded under, and whether that cap ran out, so what showed the page
# is read from the page rather than from the clock.
FIRST_SEEN = """document.addEventListener("DOMContentLoaded", () => {
  const body = getComputedStyle(document.body);
  globalThis.capped = { name: body.animationName, delay: body.animationDelay };
});
addEventListener("animationend", (event) => {
  if (event.animationName === "shown") {
    globalThis.capRan = true;
  }
});
const seeing = () => {
  if (document.body !== null && getComputedStyle(document.body).opacity === "1") {
    globalThis.seenAt = performance.now();
  } else {
    requestAnimationFrame(seeing);
  }
};
requestAnimationFrame(seeing);"""
# The web-design skill's checks a published page passes, each answering [] when it does.
# help.js presses the head's "?" and closes the list it opens, and first.js reads the
# first screen at the window the tab was opened at. column.js holds a page to read to its
# one column, and answers nothing for an interface, which has none.
PAGE_CHECKS = ["gate.js", "help.js", "first.js", "layout.js", "column.js", "svgtext.js"]
# The rules of the skill's rest.js, by the words its lines open with: what an interface shows
# before anything is pressed that it shouldn't.
EXPLAINS, TWICE, HEAD_TALL, EDGES, BAND, BOX, OVER = (
    "explains at rest",
    "said twice",
    "head too tall",
    "two left edges",
    "cursor is a band",
    "boxed control",
    "words over words",
)
PHONE, DESK = SIZES[0][0], SIZES[-1][0]
# The rules each live page still broke when all eight were measured, on 11 December 2026,
# by the name its test mounts it under and the window's width: first against the rules of
# that morning, then against the four drawn from the look of the Code page he accepted that
# night (a head a quarter of the window at most, one left edge, a cursor that is no band, no
# control boxed), which every page breaks somewhere, the home at the root among them. A
# page is held to exactly its entry: a fault not listed fails, and so does a rule listed
# that the page now keeps, so take each off in the change that redraws its page, and a
# mended page can't slip back. Nothing joins the list but with a rule that is new: a page
# keeps every rule its entry doesn't name, and a rule put back is a way past the hold that
# review alone catches.
# Code left the list when it was redrawn as one outline, the first page to wear that look,
# and the machines' page, mounted as system, the disk's and the network's when each was
# redrawn to the same, and the mycelium map when it was redrawn by its cells' talk. The page
# of what each cell is for left it unmended: it went, once the map's opened cell said the
# same.
AT_REST_STILL: dict[str, dict[int, frozenset[str]]] = {
    # The home: its title is centred, and at a desk's width starts where its rows do.
    "": {PHONE: frozenset({HEAD_TALL, EDGES}), DESK: frozenset({HEAD_TALL})},
}
# A rule a page breaks only at times, which it may show and doesn't owe, so its test is
# neither red by the clock nor excused for good. None does now. The network's map did: it
# set how long ago its speed was measured beside the next card's label, and the age is told
# from the clock, so "1122 days, 23 hours ago" ran 9 px into the label and an hour later
# "1123 days ago" cleared it, until the page was redrawn with every figure at one edge.
AT_REST_AT_TIMES: dict[str, dict[int, frozenset[str]]] = {}
# Where the head's "?" stands with the page at its top: said empty when it is in the page's
# top corner, at the top edge and a target's width or less from the far one, and otherwise
# said where it is. A head under a mark or in a narrow column once kept it in its own corner,
# which on four of the seven pages was the middle of the page. A redrawn page's head
# (kit/quiet-head.css) says "Keys ?" at the far end of its mark's line instead, the line the page
# opens on, and is held to that: the line no more than a target's third down, and the words
# ending where the line does, inside its height.
HELP_CORNER = """() => {
  window.scrollTo({ top: 0, left: 0, behavior: "instant" });
  const line = document.querySelector(".page-head > .crest-line");
  if (line !== null) {
    const keys = line.querySelector(".way-keys");
    if (keys === null) {
      return "the mark's line holds no Keys";
    }
    const [box, held] = [keys.getBoundingClientRect(), line.getBoundingClientRect()];
    const short = Math.round(held.right - box.right);
    const inside = box.top >= held.top - 1 && box.bottom <= held.bottom + 1;
    return Math.round(held.top) <= 16 && Math.abs(short) <= 1 && inside
      ? ""
      : `Keys ends ${short} px short of its line, which is ${Math.round(held.top)} px down, ` +
          `and spans ${Math.round(box.top)} to ${Math.round(box.bottom)} px of the line's ` +
          `${Math.round(held.top)} to ${Math.round(held.bottom)}`;
  }
  const help = document.querySelector(".page-head > .help");
  if (help === null) {
    return "the head holds no ?";
  }
  const box = help.getBoundingClientRect();
  const wide = document.documentElement.clientWidth;
  const [down, short] = [Math.round(box.top), Math.round(wide - box.right)];
  return down === 0 && short >= 0 && short <= 44
    ? ""
    : `the ? is ${down} px down and ${short} px short of the far edge of a ${wide} px page`;
}"""
# Which keys in the list of keys wear a keycap's edge: said empty when the ones that act when
# pressed do and the rest don't, so a finger is told what it can tap, and when a tap on the
# "?", or on a redrawn page's "Keys ?", draws no block of the browser's own over it. Read from
# the list's styles, shut or open.
KEYS_EDGED = """() => {
  const edged = (key) => Number.parseFloat(getComputedStyle(key).borderTopWidth) > 0;
  const acts = (key) => key.getAttribute("role") === "button";
  const wrong = [...document.querySelectorAll("#keys kbd")]
    .filter((key) => edged(key) !== acts(key))
    .map((key) => key.textContent.trim());
  if (wrong.length > 0) {
    return `keys in the list edged apart from whether they act: ${wrong.join(" ")}`;
  }
  const help = document.querySelector(".page-head > .help, .page-head .way-keys");
  const flash = help === null ? "" : (getComputedStyle(help).webkitTapHighlightColor ?? "");
  // A colour's fourth part is how solid it is, and one of none draws nothing.
  const parts = flash.match(/[0-9.]+/g) ?? [];
  const solid = flash !== "" && flash !== "transparent" && Number(parts[3] ?? 1) > 0;
  return solid ? `a tap on the ? flashes ${flash} over it` : "";
}"""
# What a colour that paints nothing computes to, asked of the page that computes it.
CLEAR = """() => {
  const probe = document.createElement("span");
  probe.style.backgroundColor = "transparent";
  document.body.append(probe);
  const clear = getComputedStyle(probe).backgroundColor;
  probe.remove();
  return clear;
}"""
# What moves on a page, for each page drawn as an outline to hold still where less motion is
# asked for: everything on it that would take time to move or fade, as its styles compute.
MOVING = """() => {
  const moving = [];
  for (const each of document.querySelectorAll("*")) {
    for (const part of [null, "::before", "::after"]) {
      const style = getComputedStyle(each, part);
      const times = `${style.animationDuration}, ${style.transitionDuration}`
        .split(",")
        .map((time) => Number.parseFloat(time));
      if (times.some((time) => time > 0)) {
        moving.push(`${each.localName}.${each.className}${part ?? ""}`);
      }
    }
  }
  return moving;
}"""
# Counts every animation the page's script starts from now on, as an opening's or a shutting's
# travel is: one started and already over would be missed by looking for it afterwards.
TRAVELS_COUNTED = """() => {
  globalThis.travelled = 0;
  const animate = Element.prototype.animate;
  Element.prototype.animate = function (...given) {
    globalThis.travelled += 1;
    return animate.apply(this, given);
  };
}"""
TRAVELLED = "() => globalThis.travelled"
# What each first visit cost in this run, said in its summary whether it passed or
# not (pytest_terminal_summary), since a passing assert says nothing. Each line
# names the test it came from, since two tests of one page visit the same path.
MEASURED: list[str] = []
# A desk as wide as the laptop's monitor, past SIZES' desk, for a page whose head is still
# fluid there.
WIDE_DESK = (1920, 1080)
# Each of the head's parts, by its id, laid out with the words index.html opens with, with the
# words drawn live, and with each of `forms`: their heights in pixels and the part's line
# height, and as `bare` the opening's and the live words' heights without the box the page's
# styles hold the part to. Each is put in for a moment and the live words put back, so all are
# laid out in the same box, and only once the webfonts each of them uses are in, so no fallback
# face is measured; then put in again and measured in one task, so a draw of the page's own
# can't land between, and a draw that came while the faces did is taken as its live words. It
# asks for the page once more, and makes each part's nodes again from its live markup, losing
# any focus or listener they held, so a test measures after it counts requests or acts on the
# head. It fails saying why when the page can't be had again in WAITED_MS, a face a part's
# words are set in doesn't load or loads too slowly, a part isn't on the page or the one it
# opens on, `forms` names a part not in `ids` or none for one that is, or the page keeps
# drawing a part anew.
WAITED_MS = 10_000
HEAD_HEIGHTS = f"""async ([ids, forms]) => {{
  const waited = (promise, what) => Promise.race([promise, new Promise((_, failed) =>
    setTimeout(() => failed(new Error(`${{what}} took past {WAITED_MS} ms`)), {WAITED_MS}))]);
  const unknown = Object.keys(forms).filter((id) => !ids.includes(id));
  const formless = ids.filter((id) => (forms[id] ?? []).length === 0);
  const wrong = [
    unknown.length > 0 ? `name ${{unknown.join(", ")}}, not among ${{ids.join(", ")}}` : "",
    formless.length > 0 ? `hold none for ${{formless.join(", ")}}` : "",
  ].filter((each) => each !== "");
  if (wrong.length > 0) {{
    throw new Error(`the forms ${{wrong.join(" and ")}}`);
  }}
  const asked = await waited(fetch(location.href), "asking for the page again");
  if (!asked.ok) {{
    throw new Error(`asking for the page again to read its opening got ${{asked.status}}`);
  }}
  const opening = new DOMParser().parseFromString(await asked.text(), "text/html");
  const said = {{}};
  for (const id of ids) {{
    const part = document.getElementById(id);
    const first = opening.getElementById(id);
    if (part === null || first === null) {{
      throw new Error(`#${{id}} isn't on the ${{part === null ? "page" : "page it opens on"}}`);
    }}
    let live = part.innerHTML;
    const tall = async (words, box = "") => {{
      part.style.minBlockSize = box;
      part.innerHTML = words;
      const put = part.innerHTML;
      // Laid out first, since a face is only asked for once layout needs it.
      part.getBoundingClientRect();
      await waited(document.fonts.ready, `the faces of ${{id}}'s words`);
      // Only the faces the part's words are set in: a stand-in, there for the moment before
      // a face arrives, fails where the machine has none of its own, and the rest of the page
      // asks for faces of its own.
      const named = (family) => family.split(",")[0].trim().replace(/^["']|["']$/g, "");
      const setIn = new Set([part, ...part.querySelectorAll("*")].map((node) =>
        named(getComputedStyle(node).fontFamily)));
      const failed = [...document.fonts].filter((face) =>
        face.status === "error" && setIn.has(named(face.family)));
      if (failed.length > 0) {{
        throw new Error(`the faces ${{failed.map((face) => face.family).join(", ")}} didn't load`);
      }}
      if (part.innerHTML !== put) {{
        live = part.innerHTML;
        part.innerHTML = words;
      }}
      const height = Math.round(part.getBoundingClientRect().height);
      part.style.removeProperty("min-block-size");
      return height;
    }};
    const drawnLive = async (box) => {{
      for (let tries = 0; tries < 3; tries += 1) {{
        const words = live;
        const height = await tall(words, box);
        if (live === words) {{
          return height;
        }}
      }}
      throw new Error(`the page kept drawing #${{id}} anew while it was measured`);
    }};
    const bare = {{ opening: await tall(first.innerHTML, "0"), live: await drawnLive("0") }};
    const opened = await tall(first.innerHTML);
    const drawn = [];
    for (const words of forms[id]) {{
      drawn.push(await tall(words));
    }}
    said[id] = {{
      opening: opened,
      forms: drawn,
      live: await drawnLive(""),
      bare,
      line: parseFloat(getComputedStyle(part).lineHeight),
    }};
  }}
  return said;
}}"""

type Served = tuple[str, subprocess.Popen[bytes]]


@dataclass(frozen=True)
class Budget:
    """What a page may cost a first visit: the files and bytes it asks for, the elements it draws.

    Each is set a little above what the page costs now, measured under its test's
    stand-in, so a page that grows past it says so and its owner decides whether
    the cost is worth it, raising the budget in the same change if it is. The
    map, which many changes grow at once, holds a stated room instead, as its
    test says. Every run's summary says what each first visit cost, so a budget
    is set from a measure. Bytes are the bodies the server sent, which a build
    fixes, so they don't vary, and each visit says them beside its kilobytes,
    since 695.0 KB can be a few bytes past a budget of 695.
    """

    files: int
    kilobytes: int
    elements: int


def pytest_terminal_summary(terminalreporter: pytest.TerminalReporter) -> None:
    """Say what each first visit in the run cost, passed or not, so its budget is set from that."""
    if MEASURED:
        terminalreporter.section("first visits", sep="-")
    for cost in MEASURED:
        terminalreporter.write_line(cost)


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

# How long a page has to follow the proving link, once it has loaded.
FOLLOWING_MS = 20_000


def proving_in(folder: Path) -> dict[str, str]:
    """Give the server's proving config for a case's `folder`: its word's folder and opener.

    The opener stands in for his desktop's, keeping the address the prover hands it beside
    itself for `proves` to open.
    """
    opener = folder / "opener"
    opener.write_text(OPENER)
    opener.chmod(0o755)
    return {"proof": str(folder / "proof"), "opener": str(opener)}


def follows_the_proving_link(page: Page) -> None:
    """Have `page` keep each proving link it follows, where no desktop is there to take it."""
    page.add_init_script(FOLLOWS)


def proves(folder: Path, page: Page, followed: int = 1) -> None:
    """Prove `page`'s browser as his desktop does, once the page has followed the link.

    The server's own prover lays a ticket and hands the stand-in opener its address, which
    is opened in a tab beside the page, as his browser opens it, and closed once it says so.
    A page that proves its browser anew, as for an unlock, waits on its `followed`th link.
    """
    page.wait_for_function(f"globalThis.followed?.length === {followed}", timeout=FOLLOWING_MS)
    config = str(folder / "config.json")
    subprocess.run([os.environ["LOCAL_SITES"], "--config", config, "prove", PROVE], check=True)
    tab = page.context.new_page()
    tab.goto((folder / OPENED).read_text())
    expect(tab.locator("p"), "the ticket's page never said it proved").to_contain_text("proven")
    tab.close()


def a_free_port() -> int:
    """Give a port nothing on this machine listens on."""
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        return int(probe.getsockname()[1])


@contextmanager
def serving(
    folder: Path,
    mounts: Mapping[str, str],
    feeds: Mapping[str, object],
    acting: str | None = None,
    proving: Mapping[str, str] | None = None,
) -> Iterator[Served]:
    """Run the sites' server on `mounts` and `feeds`, giving its root and its process.

    It answers the acting name `acting` too where one is given, as a machine's does, so a
    feed that names acts takes them from a page served there; and only in a browser proven
    as the person's where `proving` names the word's folder (`proof`) and what opens an
    address in a browser (`opener`), as its config does.
    """
    port = a_free_port()
    documents = folder / "documents"
    documents.mkdir()
    # The home, among the documents, styles the strip over a mounted page and
    # says what the sites hold, which a page's checks ask of its root.
    (documents / "strip.css").write_text(Path(os.environ["STRIP"]).read_text())
    (documents / "llms.txt").write_text("# Sites\n\nThe sites on this machine.\n")
    config = {
        "listen": f"127.0.0.1:{port}",
        "names": ["sites.localhost"],
        "documents": str(documents),
        "mounts": {**mounts, "local-sites": os.environ["LOCAL_SITES_SHARED"]},
        "feeds": feeds,
        **({} if acting is None else {"acting": acting}),
        **(proving or {}),
    }
    (folder / "config.json").write_text(json.dumps(config))
    server = _listening(folder, port)
    try:
        yield f"http://sites.localhost:{port}/", server
    finally:
        server.kill()
        server.wait()


@contextmanager
def serving_again(folder: Path, root: str) -> Iterator[subprocess.Popen[bytes]]:
    """Run the sites' server again at `root` on what `serving` wrote in `folder`, as on a restart.

    For a test that took the server away (Opened.loses) and has its pages
    find it back where they left it.
    """
    port = urlsplit(root).port
    assert port is not None, f"{root} names no port to serve on again"
    server = _listening(folder, port)
    try:
        yield server
    finally:
        server.kill()
        server.wait()


def _listening(folder: Path, port: int) -> subprocess.Popen[bytes]:
    """Start the sites' server on the config in `folder`, once it listens on `port`."""
    server = subprocess.Popen([os.environ["LOCAL_SITES"], "--config", str(folder / "config.json")])
    deadline = time.monotonic() + STARTING_S
    while True:
        try:
            socket.create_connection(("127.0.0.1", port), timeout=1).close()
        except OSError:
            if time.monotonic() >= deadline:
                server.kill()
                server.wait()
                pytest.fail(f"the sites' server never listened on {port}")
            time.sleep(0.05)
        else:
            return server


@pytest.fixture
def browser() -> Iterator[Browser]:
    """Headless Chromium, reaching the sites by the name the server insists on."""
    with sync_playwright() as playwright:
        # The page is reached by the name a browser sends to this machine by
        # itself, with no resolver in the sandbox to say where it is.
        launched = playwright.chromium.launch(
            # The build sandbox's /dev/shm is small, and a tab that outgrows it
            # crashes mid-load ("Page crashed"), so the browser keeps that memory
            # in a temporary file instead. A busy builder still crashes one now
            # and then, which Opened opens once more.
            args=["--host-resolver-rules=MAP sites.localhost 127.0.0.1", "--disable-dev-shm-usage"]
        )
        yield launched
        launched.close()


def readied(
    *scripts: str, silent: bool = False, emptied: str | None = None
) -> Callable[[Page], None]:
    """Ready a tab, as Opened's `before`, to run each of `scripts` before the page's own.

    `silent` answers every socket the page opens with one that never speaks, so
    no feed draws and the page stands as it would with its daemons all slow.
    `emptied` names a file, as a route's pattern, sent as an empty module, as
    if the page's script never ran but without the error a refused file logs.
    """

    def ready(page: Page) -> None:
        for script in scripts:
            page.add_init_script(script)
        if silent:
            page.route_web_socket("**", lambda _socket: None)
        if emptied is not None:
            page.route(
                emptied,
                lambda route: route.fulfill(status=200, content_type="text/javascript", body=""),
            )

    return ready


def shows_at_a_tab(page: Page, link: str) -> None:
    """Press Tab on `page` while it's held unseen, finding it shown with `link` and its ring.

    The tab must be readied with TABBED and CAP_HELD, and its feeds kept silent,
    so only the Tab can show the page.
    """
    _holds_its_cap(page)
    page.keyboard.press("Tab")
    page.wait_for_function("() => globalThis.seen !== undefined")
    tabbed = page.evaluate("() => globalThis.tabbed")
    at = tabbed["at"]
    assert tabbed["waits"], f"the Tab came at {at:.0f} ms, once the page was shown"
    seen = page.evaluate("() => globalThis.seen")
    assert seen["focused"] == link, f"the first Tab went to {seen}, not {link}"
    opacity = seen["opacity"]
    assert opacity == "1", f"the page stayed at opacity {opacity} once Tab focused {seen}"
    assert seen["ring"], f"the link took focus with no ring drawn: {seen}"
    assert seen["inView"], f"the link took focus out of the window: {seen}"


def shows_at_a_key(page: Page) -> None:
    """Press j on `page` while it's held unseen, finding it shown with focus left where it was.

    A key that moves no focus is the reader's act all the same, so the page
    hears the key itself and not the focus it would move. The tab must be
    readied with CAP_HELD, and its feeds kept silent.
    """
    _holds_its_cap(page)
    page.keyboard.press("j")
    expect(
        page.locator("html"), "a key pressed while the page waited didn't show it"
    ).not_to_have_class(_WAITS)
    focused = page.evaluate("() => document.activeElement.localName")
    assert focused == "body", f"j moved focus to {focused}, so the key itself went unread"


def shows_at_a_press(page: Page, still: str) -> None:
    """Press on `still`, which takes no focus, while `page` waits, finding the page shown.

    A press on what takes no focus moves none, so the page hears the press
    itself. The tab must be readied with CAP_HELD, and its feeds kept silent.
    """
    _holds_its_cap(page)
    page.locator(still).click()
    expect(
        page.locator("html"), f"a press on {still} while the page waited didn't show it"
    ).not_to_have_class(_WAITS)
    focused = page.evaluate("() => document.activeElement.localName")
    assert focused == "body", f"a press on {still} moved focus to {focused}, not to nothing"


def first_press_only_shows(page: Page, pressed: str, acted: str) -> None:
    """Press `pressed` twice while `page` waits: the first only shows it, the second acts.

    What the first press lands on was never seen, so nothing it would do is
    done. `acted` is a script answering whether the press has acted. The tab
    must be readied with CAP_HELD, and its feeds kept silent.
    """
    _holds_its_cap(page)
    address = page.url
    page.locator(pressed).click()
    expect(
        page.locator("html"), f"a press on {pressed} while the page waited didn't show it"
    ).not_to_have_class(_WAITS)
    # A click would act on the frame it lands in, so a frame later shows whether it did.
    page.evaluate("() => new Promise((done) => requestAnimationFrame(() => done(null)))")
    assert not page.evaluate(acted), f"the press that showed the page acted on {pressed} unseen"
    assert page.url == address, f"the press that showed the page went to {page.url} unseen"
    page.locator(pressed).click()
    page.wait_for_function(acted)


def goes_up_on_minus(page: Page, layers: Sequence[str]) -> None:
    """Press minus on `page` once for each of `layers` and once more, finding the sites' home.

    Each of `layers` is a selector that matches while one thing the reader can
    step out of is there, deepest first: a row open, a name being found. Each
    minus takes the next away and leaves the page where it is; with none left
    a minus still held, Escape and the left arrow leave it there too, and a
    minus pressed anew follows the way home, which says its key and draws it
    after its words in room it held before the key came. The sites' root is
    answered here with a bare page, since a page's test keeps no home there.
    """
    root = urljoin(page.url, "../")
    bare = "<!doctype html>\n<title>Your Sites</title>\n"
    page.route(root, lambda route: route.fulfill(status=200, content_type="text/html", body=bare))
    way = page.locator(".page-head a.way-home")
    expect(way, "the way home doesn't say the key that follows it").to_have_attribute(
        "aria-keyshortcuts", "-"
    )
    drawn = way.evaluate("(way) => getComputedStyle(way, '::after').content")
    assert drawn == '"-"', f"the way home draws {drawn} after its words, not its key"
    wide, bare_wide = way.evaluate(WIDE_WITH_AND_WITHOUT_ITS_KEY)
    assert wide == bare_wide, f"the way home is {wide} wide with its key and {bare_wide} before it"
    # A way followed is a click on it, made as the key goes down: counted in the page, a key
    # that left is seen at once, and a page left answers no count at all.
    way.evaluate("(way) => way.addEventListener('click', () => (way.dataset.followed = '1'))")
    followed = "(way) => way.dataset.followed ?? ''"
    for layer in layers:
        expect(
            page.locator(layer).first, f"nothing matched {layer} to step out of"
        ).to_be_attached()
        page.keyboard.up("-")
        page.keyboard.down("-")
        expect(page.locator(layer), f"minus left {layer} as it was").to_have_count(0)
        assert way.evaluate(followed) == "", f"minus went up with {layer} still to step out of"
    if layers:
        # The key is still held from the last layer: another down of it is the keyboard's repeat.
        page.keyboard.down("-")
        assert way.evaluate(followed) == "", "a minus held past the last layer went up"
    page.keyboard.up("-")
    for key in ("Escape", "ArrowLeft"):
        page.keyboard.press(key)
        assert way.evaluate(followed) == "", f"{key}, which only steps out, followed the way home"
    page.keyboard.press("-")
    expect(page, "minus, with nothing left to step out of, didn't go up").to_have_url(root)


def a_press_with_no_click_lets_a_key_act(page: Page, still: str, link: str, acted: str) -> None:
    """Show `page` by a press on `still` that ends in no click, then find Enter on `link` acts.

    Only the click of the press that shows the page is let go, so a press that
    makes none, as a right button's, leaves the reader's next key its own: Enter
    on a link follows it. `acted` is a script answering whether the link has
    acted. The tab must be readied with CAP_HELD, and its feeds kept silent.
    """
    _holds_its_cap(page)
    page.locator(still).click(button="right")
    expect(
        page.locator("html"), f"a press on {still} while the page waited didn't show it"
    ).not_to_have_class(_WAITS)
    page.locator(link).focus()
    page.keyboard.press("Enter")
    # A click acts on the frame it lands in, so a frame later shows whether it did.
    page.evaluate("() => new Promise((done) => requestAnimationFrame(() => done(null)))")
    assert page.evaluate(acted), (
        f"Enter on {link} after a press that made no click did nothing, so its click was let go"
    )


def _holds_its_cap(page: Page) -> None:
    held = page.evaluate("() => globalThis.capHeld === true")
    assert held, "the tab wasn't readied with CAP_HELD, so the cap could show the page instead"
    waits = page.evaluate("() => document.documentElement.classList.contains('waits')")
    assert waits, "the page was shown before the test acted, so no act of it was read"


def shown_by_its_cap(page: Page, drawn: str, how: str) -> None:
    """Hold `page`, which never draws, to its cap: unseen as it loads, then seen at the cap.

    The tab must be readied with FIRST_SEEN, and with a script setting
    `globalThis.loaded` to what the page held at DOMContentLoaded. `drawn` finds
    what the page draws, so a draw can't pass for the cap, and `how` says how
    the page came to draw nothing. When the cap came is read as its length and
    its having run out, not timed, since a loaded builder's frames come late.
    """
    loaded = page.evaluate("() => globalThis.loaded")
    assert loaded is not None, f"the page {how} was never read as it loaded"
    assert loaded["opacity"] == "0", f"the page {how} was at {loaded} as it loaded"
    capped = page.evaluate("() => globalThis.capped")
    cap = {"name": "shown", "delay": f"{UNSEEN_MS / 1000:g}s"}
    assert capped == cap, f"the page {how} loaded under the cap {capped}, not {cap}"
    try:
        page.wait_for_function("() => globalThis.seenAt !== undefined", timeout=CAPPED_MS)
    except PlaywrightTimeoutError:
        seen = page.evaluate("() => getComputedStyle(document.body).opacity")
        message = f"the page {how} was still at opacity {seen} past its cap, {CAPPED_MS} ms"
        raise AssertionError(message) from None
    at = page.evaluate("() => globalThis.seenAt")
    # A frame only comes later on a loaded builder, never sooner, so the cap's length is the
    # earliest the page may be seen at.
    assert at >= UNSEEN_MS, f"the page {how} was seen at {at:.0f} ms, before its cap"
    ran = page.evaluate("() => globalThis.capRan === true")
    assert ran, f"the page {how} was seen at {at:.0f} ms with its cap still running"
    found = page.evaluate("(drawn) => document.querySelector(drawn) !== null", drawn)
    assert not found, f"the page {how} drew {drawn}, so its cap went unread"


def _crashed(error: Exception) -> bool:
    # Playwright's own error says a crash in its message. A failed expect says
    # it on a line of its own, after the text the page drew, so only that line
    # counts: a page that draws the words has not crashed.
    if isinstance(error, Error):
        return any(words in error.message for words in CRASHES)
    lines = {line.strip() for line in str(error).splitlines()}
    return any(f"Error: {words}" in lines for words in CRASHES)


class Opened:
    """A tab on a page, keeping every error and warning the page logs."""

    context: BrowserContext
    page: Page

    def __init__(
        self,
        browser: Browser,
        address: str,
        size: tuple[int, int],
        look: str,
        before: Callable[[Page], None] | None = None,
    ) -> None:
        """Open `address` at `size` in `look`, listening before it loads.

        `before` readies each tab before it loads, as a script to run first or
        a route, so a tab opened once more after a crash is readied alike.
        """
        self.size, self.look = size, look
        self.before = before
        self.logged: list[str] = []
        # Words a test expects the page to log from some line on, each with
        # where in the log it began expecting them (see expecting).
        self.expected: list[tuple[str, int]] = []
        self.browser = browser
        try:
            self._open(browser, address)
        except Error as error:
            if not _crashed(error):
                raise
            self._open_again()

    def first(self, reading: Callable[[Page], None]) -> None:
        """Take the page's first reading, opening the tab once more if it crashed meanwhile.

        A renderer can die just after the load, while the page draws what its
        feed first sent, so a reading taken before a test tells its stand-in
        anything can be taken again in a fresh tab. A tab that dies after it
        fails the test, as does one that dies again at its second reading, and
        a reading that fails for any other reason fails at once.
        """
        try:
            reading(self.page)
        except (AssertionError, Error) as error:
            if not _crashed(error):
                raise
            self._open_again()
            reading(self.page)

    def _open_again(self) -> None:
        # A renderer dies on a builder short of memory, with no word from the
        # page, so the tab is opened once more in a fresh context, but only
        # once for each of the load and the first reading: a page that crashes
        # its tab itself crashes it again and fails. What the dead tab logged
        # is dropped, since the second load logs again whatever the page says,
        # and what a test expected is expected from the new log's start; the
        # warning keeps it in pytest's summary.
        self.context.close()
        warnings.warn(
            f"the tab on {self.address} at {self.size} in {self.look} crashed and was opened "
            f"once more, having logged {self.logged}",
            stacklevel=3,
        )
        self.logged.clear()
        self.expected = [(words, 0) for words, _ in self.expected]
        self._open(self.browser, self.address)

    def _open(self, browser: Browser, address: str) -> None:
        width, height = self.size
        self.context = browser.new_context(
            viewport={"width": width, "height": height},
            color_scheme="dark" if self.look == "dark" else "light",
        )
        self.page = self.context.new_page()
        self.address = address
        # Whether the skill's checks have opened the page's folds, after which its shift is
        # theirs as much as the page's (see holds_every_pixel).
        self.unfolded = False
        # Every file the tab asks for, and every socket it opens, from its first load on.
        self.asked: list[Request] = []
        self.sockets: list[str] = []
        self.page.on("request", self._asked)
        self.page.on("websocket", lambda socket: self.sockets.append(socket.url))
        self.page.on("console", self._heard)
        self.page.on("pageerror", lambda error: self.logged.append(f"thrown: {error}"))
        if self.before is not None:
            self.before(self.page)
        self.page.goto(address)

    def _asked(self, request: Request) -> None:
        self.asked.append(request)

    def _heard(self, message: ConsoleMessage) -> None:
        if message.type in {"error", "warning"}:
            self.logged.append(f"{message.type}: {message.text}")

    def expecting(self, words: str) -> None:
        """Let the browser log `words` from now on, without holding it against the page.

        For a line a test causes, such as the browser's own for a WebSocket that
        couldn't connect once the server is taken away. It never covers what was
        logged before, nor anything the page threw.
        """
        self.expected.append((words, len(self.logged)))

    def loses(self, server: subprocess.Popen[bytes]) -> None:
        """Take the sites' `server` away, letting the browser say so from then on.

        One step, so no case can kill the server before it says what to expect.
        """
        for words in SERVER_GONE:
            self.expecting(words)
        server.kill()
        server.wait()

    def _expected(self, at: int, line: str) -> bool:
        if line.startswith("thrown: "):
            return False
        return any(words in line and at >= since for words, since in self.expected)

    def passes_the_skills_checks(self, *, fed: bool = True) -> None:
        """Hold the page to the web-design skill's checks, each finding nothing.

        What the page shows at rest is read first, before a check presses or opens anything, and
        held to the rules it still breaks (AT_REST_STILL, and AT_REST_AT_TIMES for one that comes
        and goes with its data). A test that opens the page with nothing feeding it, its daemon away
        or its node quiet, says `fed=False`: the page may then break no rule but those listed, and
        owes none of them, since a list that isn't drawn can't be cut. The head's "?" is then held
        to the page's top corner, the same place on every page, and its list to edging the keys that
        act when pressed and no others.
        """
        where = f"at {self.size} in the {self.look} look"
        self.unfolded = True
        self.holds_at_rest(self.probed("rest.js", unseen=False), fed=fed)
        for held in (HELP_CORNER, KEYS_EDGED):
            astray = self.page.evaluate(held)
            assert astray == "", f"{astray} {where}"
        for check in PAGE_CHECKS:
            found = self.probed(check)
            assert found == [], f"{check} {where} found {found}"

    def probed(self, probe: str, *, unseen: bool = True) -> list[str]:
        """Give what the skill's `probe` answers in the page, run after what the probes share.

        seen.js holds the one answer seven of them ask for, so it goes before each as one text, a
        semicolon between. An answer that is no list fails here. A probe waits out a face and,
        with `unseen` False, a page held unseen, and fails with what held it last: anew, none may.
        """
        where = f"at {self.size} in the {self.look} look"
        try:
            waited = f"(may) => !(globalThis.heldBy = ({HELD_BY})(may))"
            self.page.wait_for_function(waited, arg=unseen, timeout=CAPPED_MS)
        except PlaywrightTimeoutError:
            held = self.page.evaluate("() => globalThis.heldBy")
            message = f"the page was {held} past its cap, {CAPPED_MS} ms, {where}"
            raise AssertionError(message) from None
        parts = [Path(os.environ["WEB_SKILL"], part).read_text() for part in ("seen.js", probe)]
        found = self.page.evaluate(";\n".join(parts))
        assert isinstance(found, list), f"{probe} {where} answered {found!r}, not a list of lines"
        return found

    def holds_at_rest(self, found: list[str], *, fed: bool) -> None:
        """Hold the page to what rest.js `found` on it: no rule but its listed ones, and those owed.

        Apart from the browser, so its own test can hand it an answer no page gave.
        """
        mount = urlsplit(self.address).path.strip("/").partition("/")[0]
        width = self.size[0]
        still = AT_REST_STILL.get(mount, {}).get(width, frozenset())
        may = still | AT_REST_AT_TIMES.get(mount, {}).get(width, frozenset())
        new = [line for line in found if line.partition(":")[0] not in may]
        where = f"at {self.size} in the {self.look} look"
        assert new == [], f"rest.js {where} found {new}"
        kept = sorted(still - {line.partition(":")[0] for line in found})
        assert not fed or kept == [], (
            f"the page under /{mount} no longer shows {kept} {where}: take that off its entry "
            "at this width in live_page.py's AT_REST_STILL, so it can't come back"
        )

    def holds_every_pixel(self) -> None:
        """Hold the page to the pixels, words and names probes: width, shift, type, contrast, names.

        A page's test calls this once its page keeps to the rules, so each page takes the probe
        as it's moved onto them rather than every page failing at once before it's moved. The
        probe counts every layout shift since the load, waiting for the page to go quiet, so
        call this once the page's first reading is drawn, as its own wait for that says, and
        before anything presses, scrolls or opens a fold, passes_the_skills_checks among them,
        whose layout.js opens each one. Called sooner, a feed answering after half a second's
        quiet lands unmeasured. Called after them, it refuses, rather than name a shift the
        page never made.
        """
        assert not self.unfolded, (
            "holds_every_pixel ran after passes_the_skills_checks, whose layout.js opened "
            "every fold, so the shift it would count is theirs: call it first"
        )
        for probe in ("pixels.js", "floor.js", "words.js", "names.js"):
            found = self.probed(probe)
            assert found == [], f"{probe} at {self.size} in the {self.look} look found {found}"

    def keeps_to(self, budget: Budget) -> None:
        """Hold the drawn page to `budget`, then visit it again and find nothing sent twice.

        A first visit asks only the sites' server, files and sockets alike, for
        each file once and no more files and bytes than the budget says, and
        draws no more elements. A second visit asks only that server too, and the server
        answers every file it asks for as unchanged (304), so no body comes
        again. Each visit is counted once the network has gone quiet, so a file
        asked for late is counted, and none of the first visit's runs into the
        second's. Call it once the page is drawn.
        """
        self.page.wait_for_load_state("networkidle")
        self._stays_home("a first visit")
        self._first_visit_keeps_to(budget)
        self.asked.clear()
        self.sockets.clear()
        self.page.reload(wait_until="load")
        self.page.wait_for_load_state("networkidle")
        self._stays_home("a second visit")
        assert self.asked, "a second visit asked for nothing, so it can't say what came again"
        again = [answer for request in self.asked if (answer := self._sent_again(request))]
        assert again == [], (
            f"a second visit had these files answered other than as unchanged: {again}"
        )

    def _first_visit_keeps_to(self, budget: Budget) -> None:
        """Measure a first visit's files, bytes and elements, all three, against `budget`.

        Every measure is taken before any is judged, so a failure names each one
        past its budget beside all three figures, and the run's summary keeps
        them when it passes, so a budget is set again from a single run. A file
        asked for twice is refused rather than counted once, since the second
        asking is a cost the page pays and a count of files apart would hide it.
        """
        asked = [request.url for request in self.asked]
        twice = sorted({url for url in asked if asked.count(url) > 1})
        sent = sum(
            request.sizes()["responseBodySize"] for request in self.asked if request.response()
        )
        elements = self.page.evaluate("document.getElementsByTagName('*').length")
        cost = (
            f"{urlsplit(self.page.url).path} cost a first visit {len(asked)} files, "
            f"{sent / KILOBYTE:.1f} KB ({sent} bytes) and {elements} elements, against a "
            f"budget of {budget.files} files, {budget.kilobytes} KB "
            f"({budget.kilobytes * KILOBYTE} bytes) and {budget.elements} elements"
        )
        MEASURED.append(f"{_this_test()}: {cost}")
        past: list[str] = []
        if twice:
            past.append(f"files asked for more than once, {twice}")
        if len(asked) > budget.files:
            past.append(f"files, asking for {asked}")
        if sent > budget.kilobytes * KILOBYTE:
            past.append("kilobytes")
        if elements > budget.elements:
            past.append(f"elements, most of them {self.page.evaluate(MOST_DRAWN)}")
        assert past == [], f"{cost}: past its budget in {'; and in '.join(past)}"

    @staticmethod
    def _sent_again(request: Request) -> tuple[str, int | None, int] | None:
        """Say a file the server answered other than as unchanged, with its status and body.

        The server answers 304, which Chromium reports as it is for a page's own
        files, but as the 200 it holds for the page itself and for a fetch that
        asks again, with no body come over the wire. So a 304, or a 200 with no
        body, is unchanged; a file unanswered, or sent with a body, is not.
        """
        answer = request.response()
        if answer is None:
            return (request.url, None, 0)
        body = request.sizes()["responseBodySize"]
        if answer.status == NOT_MODIFIED or (answer.status == OK and body == 0):
            return None
        return (request.url, answer.status, body)

    def _stays_home(self, visit: str) -> None:
        origin = urlsplit(self.address).netloc
        files = [request.url for request in self.asked]
        elsewhere = [url for url in files + self.sockets if urlsplit(url).netloc != origin]
        assert elsewhere == [], f"{visit} reached beyond the sites' server for {elsewhere}"

    def close(self) -> None:
        """Close the tab, failing if the page logged anything while it was open."""
        self.context.close()
        unexpected = [line for at, line in enumerate(self.logged) if not self._expected(at, line)]
        assert unexpected == [], f"the page logged {unexpected}"


def close_every(*tabs: Opened | None) -> None:
    """Close every tab in `tabs` not None, then fail saying what each that failed said.

    A test holding two tabs closes both whatever the first's close found, so
    what the second logged is said too rather than left behind.
    """
    failed: list[str] = []
    for tab in tabs:
        if tab is None:
            continue
        try:
            tab.close()
        except (AssertionError, Error) as error:
            failed.append(f"{tab.address} at {tab.size} in {tab.look}: {error}")
    assert failed == [], "closing, " + "; and ".join(failed)


def _this_test() -> str:
    # pytest names the test running as "its node id (its phase)".
    return os.environ.get("PYTEST_CURRENT_TEST", "no test").rsplit(" ", 1)[0]
