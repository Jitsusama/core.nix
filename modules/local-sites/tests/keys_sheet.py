"""What the tests of a redrawn page's list of keys share: the list opened, and its measures.

The kit draws the list of keys once for every redrawn page (kit/quiet-head.css, kit/panel.css)
and its keys.ts opens it, rests it and closes it, so a page's live test reads its own list by
what is here: the page served beside a stand-in for its daemon, as its check names both; the
page read live and its list opened with "?", in a tab a test is given and that is closed
after it; the list found open or shut; a finger held in place of a pointer; and MEASURED,
what an open list is measured by. The machines' page's two
tests of its list read it through this (modules/system/site/tests/keys-live-test.py at rest,
and keys-in-use-live-test.py pressed, scrolled and walked by Tab).
"""

import json
import os
import re
from contextlib import contextmanager
from typing import TYPE_CHECKING

import pytest
from live_page import Opened, serving
from playwright.sync_api import Browser, CDPSession, Page, expect
from stand_in_daemon import standing_in

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator
    from pathlib import Path

# A daemon reads its sources every few seconds, so the page is live well inside this.
PACE_MS = 6000
# How far two measures may stand apart and still be one: a box's edge lands on part of a pixel.
WITHIN = 1
# The same for a measure of a few pixels, where a whole one would be an eighth of it.
HAIR = 0.25
# A window too short for the list, so its rows must scroll inside it.
SHORT = (390, 420)
# What the list is measured by, in pixels from the window's top left. A box of words is where
# their letters are, which a heading's own box, a whole line or more, says nothing of.
MEASURED = """() => {
  const list = document.getElementById("keys");
  const box = (thing) => {
    const { left, top, right, bottom, width, height } = thing.getBoundingClientRect?.() ?? thing;
    return { left, top, right, bottom, width, height };
  };
  const letters = (element) => {
    const words = document.createRange();
    words.selectNodeContents(element);
    return words;
  };
  // A colour as the browser paints it, since the theme mixes some in another space.
  const painted = (colour) => {
    const brush = new OffscreenCanvas(1, 1).getContext("2d");
    brush.fillStyle = colour;
    brush.fillRect(0, 0, 1, 1);
    return [...brush.getImageData(0, 0, 1, 1).data];
  };
  // What a role or a measure of the theme's comes to on this page.
  const themed = (property, value) => {
    const probe = document.body.appendChild(document.createElement("i"));
    probe.style.setProperty(property, value);
    const said = getComputedStyle(probe).getPropertyValue(property);
    probe.remove();
    return said;
  };
  const px = (length) => Number.parseFloat(themed("margin-left", length));
  const drawn = getComputedStyle(list);
  const out = list.querySelector("form button");
  const cap = getComputedStyle(out, "::before");
  const type = (element) => {
    const { fontSize, color, fontFamily, fontStyle } = getComputedStyle(element);
    return { px: Number.parseFloat(fontSize), ink: painted(color), face: fontFamily, fontStyle };
  };
  const rows = [...list.querySelectorAll("dl > div")].map((row) => {
    const [key, meaning] = [row.querySelector("dt"), row.querySelector("dd")];
    return {
      says: key.textContent,
      key: box(letters(key)),
      meaning: box(meaning),
      lines: [...letters(meaning).getClientRects()].map(box),
    };
  });
  const headings = [...list.querySelectorAll(":scope > h3")].map((heading) => ({
    says: heading.textContent,
    box: box(letters(heading)),
    type: type(heading),
    above: box(letters(heading.previousElementSibling)).bottom,
    below: box(heading.nextElementSibling).top,
  }));
  const name = list.querySelector("h2");
  // The band's soft edge: the shadow under the way out's line, as [x, y, blur, spread],
  // where its box stands, and how far short of its line the band's own ground is cut.
  const band = list.querySelector("form");
  const soft = getComputedStyle(band, "::after");
  const shadow = soft.content === "none" || soft.boxShadow === "none" ? null : soft.boxShadow;
  const lengths = (said) => (said.match(/-?[0-9.]+px/g) ?? []).map(Number.parseFloat);
  // Where focus is: what Tab stops at in the list, in order, is each control that takes
  // it, and of a switch's marks only the chosen one, its group's one stop.
  const held = document.activeElement;
  const told = (element) => (element.id || element.value || element.textContent).slice(0, 40);
  const ring = (element) => {
    const { outlineStyle, outlineWidth } = getComputedStyle(element);
    return outlineStyle === "none" ? 0 : Number.parseFloat(outlineWidth);
  };
  const stops = [...list.querySelectorAll("a[href], button, input, [tabindex]")].filter(
    (control) => control.tabIndex >= 0 && (control.type !== "radio" || control.checked),
  );
  return {
    window: [document.documentElement.clientWidth, innerHeight],
    rem: px("1rem"),
    inset: px("var(--inset)"),
    items: px("var(--items)"),
    target: px("var(--target)"),
    sheet: box(list),
    column: box(document.querySelector(".page-head")),
    edge: ["Top", "Right", "Bottom", "Left"].map((side) =>
      Number.parseFloat(drawn[`border${side}Width`])),
    edgeInk: painted(drawn.borderTopColor),
    rule: painted(themed("color", "var(--rule)")),
    corner: Number.parseFloat(drawn.borderTopLeftRadius),
    radius: px("var(--radius)"),
    ground: painted(drawn.backgroundColor),
    pageGround: painted(themed("color", "var(--background)")),
    backdrop: painted(getComputedStyle(list, "::backdrop").backgroundColor),
    blur: getComputedStyle(list, "::backdrop").backdropFilter,
    words: [list.clientWidth, list.scrollWidth, list.clientHeight, list.scrollHeight],
    pageWide: document.documentElement.scrollWidth,
    pageTall: document.documentElement.scrollHeight,
    scrolled: scrollY,
    rowsScrolled: list.scrollTop,
    focus: {
      holder: told(held),
      ringed: [...list.querySelectorAll(":focus-visible")].map(told),
      sheetRing: ring(list),
      heldRing: ring(held),
      first: told(stops[0]),
      onFirst: held === stops[0],
    },
    softEdge: {
      shadow: shadow === null ? null : lengths(shadow.slice(shadow.lastIndexOf(")") + 1)),
      ink: shadow === null ? null : painted(shadow.slice(0, shadow.lastIndexOf(")") + 1)),
      at: box(band).bottom - Number.parseFloat(soft.bottom),
      tall: Number.parseFloat(soft.height),
      under: Number.parseInt(soft.zIndex, 10) < 0,
      cut: lengths(getComputedStyle(name).clipPath)[2] ?? 0,
      bandEnds: box(band).bottom,
    },
    inside: Number.parseFloat(drawn.paddingRight) + Number.parseFloat(drawn.borderRightWidth),
    name: { box: box(letters(name)), type: type(name) },
    headings,
    rows,
    meaning: type(list.querySelector("dd")),
    key: type(list.querySelector("dt kbd")),
    elsewhere: type(document.querySelector(".page-head .way-keys kbd")),
    soft: painted(themed("color", "var(--muted)")),
    faces: {
      mono: themed("font-family", "var(--mono)"),
      serif: themed("font-family", "var(--serif)"),
    },
    out: {
      box: box(out),
      word: box(letters(out)).width,
      fill: painted(getComputedStyle(out).backgroundColor)[3],
      edge: Number.parseFloat(getComputedStyle(out).borderTopWidth),
      cap: {
        says: cap.content,
        box: [Number.parseFloat(cap.width), Number.parseFloat(cap.height)],
        edge: Number.parseFloat(cap.borderTopWidth),
        px: Number.parseFloat(cap.fontSize),
        ink: painted(cap.color),
      },
    },
  };
}"""


def beside_its_daemon(folder: Path, name: str, records: Path) -> Iterator[str]:
    """Serve the page mounted as `name` beside a stand-in for its daemon holding `records`.

    The page and the kinds its feed declares come from the check running the test, as
    NAME_SITE and NAME_KINDS. A test's fixture yields from this, which gives the page's
    address.
    """
    site, kinds = os.environ[f"{name.upper()}_SITE"], os.environ[f"{name.upper()}_KINDS"]
    for daemon in standing_in(folder / f"{name}.sock", name, records):
        feed = {"socket": str(daemon.path), "kinds": json.loads(kinds)}
        with serving(folder, {name: site}, {name: feed}) as (root, _):
            yield f"{root}{name}/"


def stands_live(page: Page) -> None:
    """Read the page live and shown, its faces loaded."""
    expect(page.locator("#asof"), "the page never said it was live").to_have_attribute(
        "data-state", "live", timeout=PACE_MS
    )
    expect(page.locator("html"), "the page was never shown").not_to_have_class(
        re.compile(r"\bwaits\b"), timeout=PACE_MS
    )
    page.evaluate("document.fonts.ready.then(() => true)")


def lists_its_keys(page: Page) -> None:
    """Read the page live and shown, its faces loaded, then open its list of keys with "?"."""
    stands_live(page)
    page.keyboard.press("?")
    is_open(page, "? didn't open the list of keys")


@contextmanager
def opened_at(
    browser: Browser,
    address: str,
    size: tuple[int, int],
    look: str = "dark",
    *,
    first: Callable[[Page], None] = lists_its_keys,
) -> Iterator[Page]:
    """Give a tab on the page at `address`, at `size` in `look`, once `first` has read it.

    Unless `first` says otherwise the page is read live with its list of keys open. The tab
    is closed once the test is done with it, which fails on anything the page logged.
    """
    opened = Opened(browser, address, size, look)
    try:
        opened.first(first)
        yield opened.page
    finally:
        opened.close()


def is_open(page: Page, why: str, *, still: bool = True) -> None:
    """Expect the list of keys open, or shut where `still` is false, saying `why` otherwise."""
    expect(page.locator("#keys"), why).to_have_js_property("open", still)


def fingered(page: Page) -> CDPSession:
    """Have `page` answer as it does under a finger: no pointer to rest, and a coarse one.

    Gives the session the finger is held through, for a test to touch the page with.
    """
    hand = page.context.new_cdp_session(page)
    hand.send("Emulation.setTouchEmulationEnabled", {"enabled": True, "maxTouchPoints": 1})
    if not page.evaluate("() => matchMedia('(hover: none) and (pointer: coarse)').matches"):
        pytest.fail("the browser's pointer stayed fine, so no finger was held")
    return hand


def near(one: float, other: float, within: float = WITHIN) -> bool:
    """Whether two measures are one, to `within` pixels."""
    return abs(one - other) <= within


def same_ink(one: list[int], other: list[int]) -> bool:
    """Whether two colours paint alike, to the step a mix in another space rounds by."""
    return all(abs(a - b) <= 1 for a, b in zip(one, other, strict=True))
