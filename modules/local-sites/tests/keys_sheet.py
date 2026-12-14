"""What the tests of a page's list of keys share: the list shown, and its measures.

The kit draws the list of keys once for every page (kit/keylist.css, kit/keylist.ts) and its
keys.ts shows it and puts it away, so a page's live test reads its own list by what is here:
the page served beside a stand-in for its daemon, as its check names both; the page read live
and its list shown with "?", in a tab a test is given and that is closed after it; the list
found up or away; a finger held in place of a pointer; a browser that draws its scrollbars,
as a desk's does; a browser from before popovers, stood in for; what a reader of the screen
is told; how well one ink reads on another; and MEASURED, what a list that is up is
measured by. The machines' page's two tests of its list read it through this
(modules/system/site/tests/keys-live-test.py at rest, and keys-in-use-live-test.py pressed,
held and walked by Tab).
"""

import json
import os
import re
from contextlib import contextmanager
from typing import TYPE_CHECKING, Any

import pytest
from live_page import Opened, serving
from playwright.sync_api import Browser, CDPSession, Page, expect, sync_playwright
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
SHORT = (390, 300)
# The windows the list is read in most: a tiled half, the whole laptop, a browser's window on
# it, a desk's screen and a phone, each a width and a height.
HIS_SIZES = [(1408, 820), (700, 820), (1260, 790), (1440, 900), (390, 844)]
# What a browser from before popovers makes of the list, as a script to run before a page's
# own: it has no way to show one, and a selector asking whether one is up is one it can't
# read, so the asking throws.
BEFORE_POPOVERS = """(() => {
  for (const way of ["togglePopover", "showPopover", "hidePopover"]) {
    Reflect.deleteProperty(HTMLElement.prototype, way);
  }
  const matches = Element.prototype.matches;
  Element.prototype.matches = function (selector) {
    if (selector.includes(":popover-open")) {
      throw new SyntaxError(`'${selector}' is not a valid selector`);
    }
    return matches.call(this, selector);
  };
})()"""
# What the list is measured by, in pixels from the window's top left. A box of words is where
# their letters are, which a label's own box, a whole line or more, says nothing of.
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
  // What a role or a measure of the theme's comes to inside `home`: the list counts the
  // kit's rungs in its own size of type, the page in its own.
  const themed = (property, value, home = document.body) => {
    const probe = home.appendChild(document.createElement("i"));
    probe.style.setProperty(property, value);
    const said = getComputedStyle(probe).getPropertyValue(property);
    probe.remove();
    return said;
  };
  const px = (length, home) => Number.parseFloat(themed("margin-left", length, home));
  const drawn = getComputedStyle(list);
  const type = (element) => {
    const { fontSize, color, fontFamily, fontStyle, fontWeight } = getComputedStyle(element);
    return {
      px: Number.parseFloat(fontSize),
      ink: painted(color),
      face: fontFamily,
      fontStyle,
      weight: Number.parseFloat(fontWeight),
    };
  };
  const groups = [...list.querySelectorAll(".groups > section")];
  const rows = [...list.querySelectorAll("dl > div")].map((row) => {
    const [key, meaning] = [row.querySelector("dt"), row.querySelector("dd")];
    return {
      says: key.textContent,
      group: groups.indexOf(row.closest("section")),
      key: box(letters(key)),
      meaning: box(letters(meaning)),
      lines: letters(meaning).getClientRects().length,
    };
  });
  const labels = [...list.querySelectorAll("h3")].map((label) => ({
    says: label.textContent,
    box: box(letters(label)),
    type: type(label),
  }));
  // Each word of the look: where its letters are, the target round it (the word's own box
  // let out by what its ::after reaches past it), its ink, and what is drawn on it.
  const looks = [...list.querySelectorAll(".switch label")].map((word) => {
    const reach = getComputedStyle(word, "::after");
    const own = box(word);
    const out = (side) => Number.parseFloat(reach[side]);
    const worn = getComputedStyle(word);
    return {
      says: word.textContent.trim(),
      worn: word.querySelector("input").checked,
      word: box(letters(word)),
      target: {
        left: own.left + out("left"),
        right: own.right - out("right"),
        top: own.top + out("top"),
        bottom: own.bottom - out("bottom"),
      },
      type: type(word),
      under: worn.textDecorationLine,
      underInk: painted(worn.textDecorationColor),
      boxed: [
        Number.parseFloat(worn.borderTopWidth),
        painted(worn.backgroundColor)[3],
        Number.parseFloat(worn.outlineStyle === "none" ? 0 : worn.outlineWidth),
      ],
    };
  });
  const held = document.activeElement;
  const told = (element) =>
    (element.id || element.value || element.className || element.localName).slice(0, 40);
  const scrolling = list.querySelector(".groups") ?? list;
  return {
    window: [document.documentElement.clientWidth, innerHeight],
    up: list.matches(":popover-open"),
    modal: list.matches(":modal"),
    stacked: list.classList.contains("stacked"),
    columned: list.classList.contains("columned"),
    card: box(list),
    page: box(document.body),
    inside: list.clientWidth - 2 * Number.parseFloat(drawn.paddingLeft),
    em: Number.parseFloat(drawn.fontSize),
    inset: px("var(--inset)", list),
    items: px("var(--items)", list),
    apart: px("var(--apart)", list),
    frames: px("var(--frames)", list),
    target: px("var(--target)"),
    edge: ["Top", "Right", "Bottom", "Left"].map((side) =>
      Number.parseFloat(drawn[`border${side}Width`])),
    edgeInk: painted(drawn.borderTopColor),
    rule: painted(themed("color", "var(--edge, var(--rule))")),
    corner: Number.parseFloat(drawn.borderTopLeftRadius),
    radius: px("var(--radius)"),
    ground: painted(drawn.backgroundColor),
    deepest: painted(themed("color", "var(--deepest)")),
    pageGround: painted(themed("color", "var(--background)")),
    blur: drawn.backdropFilter,
    shadow: drawn.boxShadow,
    backdrop: painted(getComputedStyle(list, "::backdrop").backgroundColor),
    coming: drawn.animationName,
    going: drawn.transitionDuration,
    rowsRoom: [scrolling.clientHeight, scrolling.scrollHeight, scrolling.scrollTop],
    rowsWide: [scrolling.clientWidth, scrolling.scrollWidth],
    pageWide: document.documentElement.scrollWidth,
    scrolled: scrollY,
    focus: {
      holder: told(held),
      inList: list.contains(held),
      ringed: [...document.querySelectorAll(":focus-visible")].map(told),
    },
    groups: groups.map(box),
    labels,
    rows,
    looks,
    look: box(list.querySelector(".look") ?? list),
    meaning: type(list.querySelector("dd")),
    key: type(list.querySelector("dt kbd")),
    strong: painted(themed("color", "var(--strong)")),
    text: painted(themed("color", "var(--text)")),
    tint: painted(themed("color", "var(--tint, currentcolor)")),
    faces: {
      mono: themed("font-family", "var(--mono)"),
      serif: themed("font-family", "var(--serif)"),
    },
  };
}"""
# Whether the list has come to rest: nothing of it is still arriving.
AT_REST = "() => document.getElementById('keys').getAnimations().length === 0"
# Where every box of the page stands but the list's own, each as one line, in the page's order.
BEHIND = """() =>
  [...document.querySelectorAll("body *")]
    .filter((thing) => thing.closest("#keys, .keylist-said") === null)
    .map((thing) => {
      const { left, top, width, height } = thing.getBoundingClientRect();
      return [thing.localName, left, top, width, height].join(" ");
    })"""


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


@contextmanager
def drawing_its_scrollbars() -> Iterator[Browser]:
    """Give a headless Chromium that draws its scrollbars, as a desk's browser does.

    Playwright hides them unless told not to, and a scrollbar that takes room is what a
    page laid out again shows by: the window is narrower by it for whatever asks.
    """
    with sync_playwright() as playwright:
        launched = playwright.chromium.launch(
            args=["--host-resolver-rules=MAP sites.localhost 127.0.0.1", "--disable-dev-shm-usage"],
            ignore_default_args=["--hide-scrollbars"],
        )
        try:
            yield launched
        finally:
            launched.close()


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
    """Read the page live and shown, its faces loaded, then show its list of keys with "?"."""
    stands_live(page)
    page.keyboard.press("?")
    is_open(page, "? didn't show the list of keys")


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

    Unless `first` says otherwise the page is read live with its list of keys up. The tab
    is closed once the test is done with it, which fails on anything the page logged.
    """
    opened = Opened(browser, address, size, look)
    try:
        opened.first(first)
        yield opened.page
    finally:
        opened.close()


def is_open(page: Page, why: str, *, still: bool = True) -> None:
    """Expect the list of keys up, or away where `still` is false, saying `why` otherwise.

    A list that is up has come to rest, and one that is away is one the browser no longer
    shows, so a list rising as it comes or fading as it goes is waited for.
    """
    keys = page.locator("#keys")
    if still:
        expect(keys, why).to_be_visible()
        page.wait_for_function(AT_REST)
    else:
        expect(keys, why).to_be_hidden()


def fingered(page: Page) -> CDPSession:
    """Have `page` answer as it does under a finger: no pointer to rest, and a coarse one.

    Gives the session the finger is held through, for a test to touch the page with.
    """
    hand = page.context.new_cdp_session(page)
    hand.send("Emulation.setTouchEmulationEnabled", {"enabled": True, "maxTouchPoints": 1})
    if not page.evaluate("() => matchMedia('(hover: none) and (pointer: coarse)').matches"):
        pytest.fail("the browser's pointer stayed fine, so no finger was held")
    return hand


def heard(page: Page) -> list[dict[str, Any]]:
    """Give what a reader of the screen is given of `page`: each thing's role, name and states.

    It is the browser's own tree, which says what the markup alone doesn't: that a button
    which shows something is one that has or hasn't.
    """
    tree = page.context.new_cdp_session(page).send("Accessibility.getFullAXTree")
    return [
        {
            "role": node.get("role", {}).get("value"),
            "name": node.get("name", {}).get("value"),
            **{each["name"]: each["value"].get("value") for each in node.get("properties", [])},
        }
        for node in tree["nodes"]
        if not node.get("ignored")
    ]


def near(one: float, other: float, within: float = WITHIN) -> bool:
    """Whether two measures are one, to `within` pixels."""
    return abs(one - other) <= within


def same_ink(one: list[int], other: list[int]) -> bool:
    """Whether two colours paint alike, to the step a mix in another space rounds by."""
    return all(abs(a - b) <= 1 for a, b in zip(one, other, strict=True))


def over(ink: list[int], ground: list[int]) -> list[float]:
    """Give the colour `ink` shows as on `ground`, which is opaque: its red, green and blue."""
    strength = ink[3] / 255
    return [strength * a + (1 - strength) * b for a, b in zip(ink[:3], ground[:3], strict=True)]


# Where sRGB's curve stops being a straight line, as WCAG 2 reads a channel.
STRAIGHT_TO = 0.04045


def _light(colour: list[float]) -> float:
    def linear(channel: float) -> float:
        part = channel / 255
        return part / 12.92 if part <= STRAIGHT_TO else ((part + 0.055) / 1.055) ** 2.4

    red, green, blue = (linear(channel) for channel in colour[:3])
    return 0.2126 * red + 0.7152 * green + 0.0722 * blue


def ratio(ink: list[float], ground: list[float]) -> float:
    """How well `ink` reads on `ground` by WCAG 2's measure, from 1 to 21."""
    lighter, darker = sorted([_light(ink), _light(ground)], reverse=True)
    return (lighter + 0.05) / (darker + 0.05)


# APCA's own figures (0.0.98G-4g): the light below which black is lifted, the least two
# lights may differ by and the least contrast it says at all, and what it takes off each.
BLACK, ALIKE, LEAST, OFFSET = 0.022, 0.0005, 0.1, 0.027


def lightness_contrast(ink: list[float], ground: list[float]) -> float:
    """How well `ink` reads on `ground` by APCA's measure, as a size from 0 to 108."""

    def luminance(colour: list[float]) -> float:
        red, green, blue = ((channel / 255) ** 2.4 for channel in colour[:3])
        light = 0.2126729 * red + 0.7151522 * green + 0.0721750 * blue
        return float(light + (BLACK - light) ** 1.414 if light < BLACK else light)

    text, back = luminance(ink), luminance(ground)
    if abs(back - text) < ALIKE:
        return 0
    if back > text:
        said = (back**0.56 - text**0.57) * 1.14
        return 0 if said < LEAST else (said - OFFSET) * 100
    said = (back**0.65 - text**0.62) * 1.14
    return 0 if said > -LEAST else -(said + OFFSET) * 100
