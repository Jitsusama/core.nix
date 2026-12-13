"""The machines' page's list of keys is the kit's quiet sheet, read in a browser.

The kit draws the list of keys once for every redrawn page (quiet-head.css, panel.css) and
closes it at a press outside (keys.ts), so one page's list measured is every page's. This is
the machines' page as Nix builds it, served by the real local-sites server beside a stand-in
system daemon holding system.json, as reads-live-test.py serves it, with "?" pressed.

The list must be a sheet on the page's own ground with one hairline round it, over the page
dimmed by its ground's colour; say each key and its meaning on one line, at a desk and at a
phone's width, the keys in one column as wide as the widest and each meaning wrapping under
itself; stand on the page's own column at a phone's width, the window less the page's margins,
and scroll nowhere sideways; name
itself small and soft, each group's heading a quiet label a clear step under the group
before it, none touching another; draw its way out as the Esc key in its top end corner, a
button still, named Close and a whole target, under a finger a target's size itself, and
close at a press on it; keep that key and its name in sight while its rows scroll inside it
in a window too short for them, the page behind staying where it was; and close at a press
outside the sheet but not at one on its edge, on a row, or dragged off one.

Opened, by "?" or by the head's Keys, the list itself must hold focus and ring nothing, the
sheet's own edge being its ring, until Tab reaches its first control, which is ringed as any
is; however it closes, focus must go back to what held it; and in a window too short it must
open at its top. A row going under the band its name stands on must fade into the ground
over half a rem, by a soft edge that lies on bare ground while nothing has scrolled, is
drawn under the Esc key, takes no press, and is gone under forced colours as the band is.
"""

import json
import os
import re
from pathlib import Path
from typing import TYPE_CHECKING

import pytest
from live_page import LOOKS, SIZES, Opened, Served, serving
from playwright.sync_api import Browser, Page, expect
from stand_in_daemon import standing_in

if TYPE_CHECKING:
    from collections.abc import Iterator

type Box = dict[str, float]

HERE = Path(__file__).parent
# The system daemon reads its sources every few seconds, so the page is live well inside this.
PACE_MS = 6000
# How far two measures may stand apart and still be one: a box's edge lands on part of a pixel.
WITHIN = 1
# The same for a measure of a few pixels, where a whole one would be an eighth of it.
HAIR = 0.25
# The widest a sheet may be, in rem: a column of meanings about 66 characters long.
MEASURE_REM = 36
# A window too short for the list, so its rows must scroll inside it.
SHORT = (390, 420)
# How long a scroll the sheet handed on would take to move the page: it is watched this long
# for nothing to happen.
HANDED_ON_MS = 500
# The page's outline, which holds focus while its rows are walked, and the head's way to the
# list of keys.
OUTLINE, KEYS = "#outline", ".page-head .way-keys"
# The ways the list opens: the key, which the kit's script answers, and the head's Keys at a
# press and at Return, which the browser answers itself where it has the commands.
WAYS_IN = ["?", "a press on Keys", "Return on Keys"]
# The ways it closes, the last a press on the page dimmed beside the sheet.
WAYS_OUT = ["Escape", "?", "a press outside"]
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


@pytest.fixture
def served(tmp_path: Path) -> Iterator[Served]:
    """Serve the page beside a stand-in system daemon holding system.json's machines."""
    for daemon in standing_in(tmp_path / "system.sock", "system", HERE / "system.json"):
        feed = {"socket": str(daemon.path), "kinds": json.loads(os.environ["SYSTEM_KINDS"])}
        with serving(tmp_path, {"system": os.environ["SYSTEM_SITE"]}, {"system": feed}) as both:
            yield both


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


def opens_by(page: Page, way: str) -> str:
    """Open the list of keys by `way`, one of WAYS_IN, and say what held focus as it opened."""
    if way == "?":
        page.locator(OUTLINE).focus()
        page.keyboard.press("?")
        return OUTLINE
    if way == "a press on Keys":
        page.locator(KEYS).click()
    else:
        page.locator(KEYS).focus()
        page.keyboard.press("Enter")
    return KEYS


def is_open(page: Page, why: str, *, still: bool = True) -> None:
    """Expect the list of keys open, or shut where `still` is false, saying `why` otherwise."""
    expect(page.locator("#keys"), why).to_have_js_property("open", still)


def fingered(page: Page) -> None:
    """Have `page` answer as it does under a finger: no pointer to rest, and a coarse one."""
    touch = {"enabled": True, "maxTouchPoints": 1}
    page.context.new_cdp_session(page).send("Emulation.setTouchEmulationEnabled", touch)
    coarse = page.evaluate("() => matchMedia('(hover: none) and (pointer: coarse)').matches")
    assert coarse, "the browser's pointer stayed fine, so no finger was held"


def near(one: float, other: float, within: float = WITHIN) -> bool:
    """Whether two measures are one, to `within` pixels."""
    return abs(one - other) <= within


def same_ink(one: list[int], other: list[int]) -> bool:
    """Whether two colours paint alike, to the step a mix in another space rounds by."""
    return all(abs(a - b) <= 1 for a, b in zip(one, other, strict=True))


@pytest.mark.parametrize("look", LOOKS)
def test_the_list_of_keys_is_a_quiet_sheet_on_the_pages_ground_over_the_page_dimmed(
    browser: Browser, served: Served, look: str
) -> None:
    root, _ = served
    opened = Opened(browser, f"{root}system/", SIZES[-1], look)
    try:
        opened.first(lists_its_keys)
        said = opened.page.evaluate(MEASURED)
        assert max(said["edge"]) <= 1, (
            f"the sheet's border is wider than a hairline: {said['edge']}"
        )
        assert min(said["edge"]) > 0, f"the sheet has a side with no hairline: {said['edge']}"
        assert same_ink(said["edgeInk"], said["rule"]), (
            f"the sheet's hairline is {said['edgeInk']}, not the rule's {said['rule']}"
        )
        assert near(said["corner"], said["radius"], 0), (
            f"the sheet's corners turn by {said['corner']} px, not the theme's {said['radius']}"
        )
        assert same_ink(said["ground"], said["pageGround"]), (
            f"the sheet stands on {said['ground']}, not the page's ground {said['pageGround']}"
        )
        *behind, strength = said["backdrop"]
        assert same_ink(behind, said["pageGround"][:3]), (
            f"the page is dimmed by {behind}, not by its ground's colour {said['pageGround']}"
        )
        # Between a fifth and all but a tenth of it: less dims nothing, more hides the page.
        assert 255 / 5 < strength < 255 * 9 / 10, f"the backdrop's strength is {strength} of 255"
        assert said["blur"] == "none", f"the backdrop blurs the page: {said['blur']}"
        assert said["sheet"]["width"] <= MEASURE_REM * said["rem"] + WITHIN, (
            f"the sheet is {said['sheet']['width']} px wide, past {MEASURE_REM} rem"
        )
        assert said["words"][0] == said["words"][1], f"the sheet scrolls sideways: {said['words']}"
    finally:
        opened.close()


@pytest.mark.parametrize("size", SIZES, ids=["phone", "desk"])
def test_each_key_and_its_meaning_are_one_line_in_two_columns(
    browser: Browser, served: Served, size: tuple[int, int]
) -> None:
    root, _ = served
    opened = Opened(browser, f"{root}system/", size, "dark")
    try:
        opened.first(lists_its_keys)
        said = opened.page.evaluate(MEASURED)
        rows = said["rows"]
        assert len(rows) > 1, f"the list has {len(rows)} rows, too few to say how they stand"
        for row in rows:
            key, first = row["key"], row["lines"][0]
            assert max(key["top"], first["top"]) < min(key["bottom"], first["bottom"]), (
                f"at {size} {row['says']} and its meaning are on two lines: {key}, {first}"
            )
            under = [line for line in row["lines"] if line["left"] < key["right"]]
            assert under == [], f"at {size} the meaning of {row['says']} wraps under its key"
        column = {round(row["meaning"]["left"], 1) for row in rows}
        assert len(column) == 1, f"at {size} the meanings start on {len(column)} edges: {column}"
        widest = max(row["key"]["width"] for row in rows)
        room = rows[0]["meaning"]["left"] - rows[0]["key"]["left"]
        assert near(room, widest + said["items"]), (
            f"at {size} the keys' column and its gap take {room} px, the widest key {widest}"
        )
        faces = said["faces"]
        assert said["key"]["face"] == faces["mono"], (
            f"a key is set in {said['key']['face']}, not the theme's mono"
        )
        assert said["meaning"]["face"] == faces["serif"], (
            f"a meaning is set in {said['meaning']['face']}, not the page's serif"
        )
        assert said["key"]["px"] == said["elsewhere"]["px"], (
            f"a key in the list is {said['key']['px']} px, in the head {said['elsewhere']['px']}"
        )
        assert said["key"]["ink"] == said["elsewhere"]["ink"], (
            f"a key in the list is {said['key']['ink']}, in the head {said['elsewhere']['ink']}"
        )
    finally:
        opened.close()


def test_at_a_phones_width_the_sheet_takes_the_window_less_the_pages_margins(
    browser: Browser, served: Served
) -> None:
    root, _ = served
    opened = Opened(browser, f"{root}system/", SIZES[0], "dark")
    try:
        opened.first(lists_its_keys)
        said = opened.page.evaluate(MEASURED)
        wide, _ = said["window"]
        assert said["words"][1] <= said["words"][0], f"the sheet scrolls sideways: {said['words']}"
        assert said["pageWide"] <= wide, f"the page is {said['pageWide']} px wide in {wide}"
        # The page's column is the window less its margins, and less the room a browser
        # keeps for a scrollbar where it draws one, which a phone's doesn't.
        sheet, column = said["sheet"], said["column"]
        off = max(abs(sheet[side] - column[side]) for side in ("left", "right"))
        assert off <= WITHIN, (
            f"the sheet stands from {sheet['left']} to {sheet['right']} px, and the page's "
            f"column, the window less its margins, from {column['left']} to {column['right']}"
        )
        assert near(column["left"], said["inset"]), (
            f"the page's margin is {column['left']} px, not the theme's {said['inset']}"
        )
    finally:
        opened.close()


def test_the_list_names_itself_softly_and_no_heading_touches_another(
    browser: Browser, served: Served
) -> None:
    root, _ = served
    opened = Opened(browser, f"{root}system/", SIZES[-1], "dark")
    try:
        opened.first(lists_its_keys)
        said = opened.page.evaluate(MEASURED)
        name, headings, words = said["name"], said["headings"], said["meaning"]["px"]
        assert len(headings) > 1, f"the list has {len(headings)} groups, too few to tell apart"
        first = headings[0]
        gap = first["box"]["top"] - name["box"]["bottom"]
        assert gap >= said["rem"] / 2, (
            f"the list's name stands {gap} px over {first['says']}, touching it or nearly"
        )
        assert name["type"]["px"] < words, (
            f"the list's name is {name['type']['px']} px, a headline over words of {words}"
        )
        assert same_ink(name["type"]["ink"], said["soft"]), (
            f"the list's name is {name['type']['ink']}, not the soft ink {said['soft']}"
        )
        between = said["rows"][1]["meaning"]["top"] - said["rows"][0]["meaning"]["bottom"]
        for heading in headings:
            assert heading["type"]["px"] <= words, (
                f"{heading['says']} is {heading['type']['px']} px, over words of {words}"
            )
            assert same_ink(heading["type"]["ink"], said["soft"]), (
                f"{heading['says']} is {heading['type']['ink']}, not the soft ink {said['soft']}"
            )
            over = heading["below"] - heading["box"]["bottom"]
            assert over > 0, f"{heading['says']} touches its first row"
        for heading in headings[1:]:
            apart = heading["box"]["top"] - heading["above"]
            over = heading["below"] - heading["box"]["bottom"]
            assert apart >= max(over + WITHIN, 2 * between), (
                f"{heading['says']} stands {apart} px under the group before it, with {over} "
                f"to its own rows and {between} between two rows: no clear step"
            )
    finally:
        opened.close()


@pytest.mark.parametrize("finger", [False, True], ids=["under a pointer", "under a finger"])
def test_the_way_out_is_the_esc_key_in_the_sheets_top_end_corner_and_a_press_closes_the_list(
    browser: Browser, served: Served, *, finger: bool
) -> None:
    root, _ = served
    opened = Opened(browser, f"{root}system/", SIZES[0] if finger else SIZES[-1], "dark")
    page = opened.page
    try:
        opened.first(lists_its_keys)
        if finger:
            fingered(page)
        said = page.evaluate(MEASURED)
        out, sheet, target = said["out"], said["sheet"], said["target"]
        close = page.locator("#keys").get_by_role("button", name="Close", exact=True)
        expect(close, "the list's way out is no button named Close").to_have_count(1)
        cap = out["cap"]
        assert cap["says"].startswith('"Esc"'), f"the way out is drawn as {cap['says']}, not Esc"
        assert out["word"] == 0, f"the way out's own word takes {out['word']} px beside its key"
        assert (out["fill"], out["edge"]) == (0, 0), (
            f"the way out is a filled or edged button: fill {out['fill']}, edge {out['edge']}"
        )
        assert 0 < cap["edge"] <= 1, f"the Esc key's edge is {cap['edge']} px, not a hairline"
        assert (cap["px"], cap["ink"]) == (said["key"]["px"], said["key"]["ink"]), (
            f"the Esc key is {cap['px']} px in {cap['ink']}, a key of the list "
            f"{said['key']['px']} px in {said['key']['ink']}"
        )
        box = out["box"]
        assert near(box["right"], sheet["right"] - said["inside"]), (
            f"the way out ends at {box['right']}, the sheet's words at "
            f"{sheet['right'] - said['inside']}"
        )
        assert 0 <= box["top"] - sheet["top"] <= said["inset"], (
            f"the way out stands {box['top'] - sheet['top']} px under the sheet's top"
        )
        assert min(box["width"], box["height"]) >= target, (
            f"the way out is {box['width']} by {box['height']} px, no whole target"
        )
        if finger:
            assert min(cap["box"]) >= target, (
                f"under a finger the Esc key is drawn {cap['box']}, smaller than a target"
            )
        close.click()
        is_open(page, "a press on the way out left the list open", still=False)
    finally:
        opened.close()


def test_the_lists_rows_scroll_inside_it_under_its_name_and_way_out_and_the_page_stays(
    browser: Browser, served: Served
) -> None:
    root, _ = served
    opened = Opened(browser, f"{root}system/", SHORT, "dark")
    page = opened.page
    try:
        opened.first(lists_its_keys)
        said = page.evaluate(MEASURED)
        _, tall = said["window"]
        sheet = said["sheet"]
        assert sheet["height"] <= tall - 2 * said["inset"] + WITHIN, (
            f"the sheet is {sheet['height']} px tall in a window of {tall} with margins of "
            f"{said['inset']}"
        )
        assert said["words"][3] > said["words"][2], "the list's rows have nowhere to scroll"
        assert said["pageTall"] > tall, "the page behind has nowhere to scroll, so nothing shows"
        # The wheel over the sheet, far past its end: what is left over must not reach the page.
        page.mouse.move(sheet["left"] + sheet["width"] / 2, sheet["top"] + sheet["height"] / 2)
        page.mouse.wheel(0, 10 * said["words"][3])
        page.wait_for_function(
            "() => { const l = document.getElementById('keys');"
            " return l.scrollTop + l.clientHeight >= l.scrollHeight - 1; }"
        )
        page.mouse.wheel(0, 10 * said["words"][3])
        page.wait_for_timeout(HANDED_ON_MS)
        end = page.evaluate(MEASURED)
        for part, was, now in (
            ("name", said["name"]["box"], end["name"]["box"]),
            ("way out", said["out"]["box"], end["out"]["box"]),
        ):
            assert abs(now["top"] - was["top"]) <= WITHIN, (
                f"the list's {part} went from {was['top']} to {now['top']} as its rows scrolled"
            )
        last = end["rows"][-1]["meaning"]
        assert last["bottom"] <= sheet["bottom"], "the list's last row can't be scrolled to"
        first = end["rows"][0]["meaning"]
        assert first["bottom"] <= end["name"]["box"]["top"], (
            "the list's first row shows through its name's line once scrolled under it"
        )
        assert end["scrolled"] == said["scrolled"], (
            f"the page behind went from {said['scrolled']} to {end['scrolled']} under the list"
        )
    finally:
        opened.close()


def test_a_press_outside_the_sheet_closes_the_list_and_a_press_on_it_does_not(
    browser: Browser, served: Served
) -> None:
    root, _ = served
    opened = Opened(browser, f"{root}system/", SIZES[-1], "dark")
    page = opened.page
    try:
        opened.first(lists_its_keys)
        said = page.evaluate(MEASURED)
        sheet, words = said["sheet"], said["rows"][0]["meaning"]
        beside = (sheet["left"] / 2, sheet["top"] + sheet["height"] / 2)
        page.mouse.click(sheet["left"] + 3, sheet["top"] + 3)
        is_open(page, "a press on the sheet's own edge closed the list")
        page.mouse.click(words["left"] + 3, words["top"] + 3)
        is_open(page, "a press on a row's words closed the list")
        page.mouse.move(words["left"] + 3, words["top"] + 3)
        page.mouse.down()
        page.mouse.move(*beside)
        page.mouse.up()
        is_open(page, "a drag from a row's words to off the sheet closed the list")
        page.mouse.click(*beside)
        is_open(page, "a press outside the sheet left the list open", still=False)
        page.keyboard.press("?")
        is_open(page, "? didn't open the list again after a press outside closed it")
        page.keyboard.press("Escape")
        is_open(page, "Escape left the list open", still=False)
    finally:
        opened.close()


@pytest.mark.parametrize("way", WAYS_IN)
def test_opened_the_list_holds_focus_and_rings_nothing_until_tab_reaches_its_first_control(
    browser: Browser, served: Served, way: str
) -> None:
    root, _ = served
    opened = Opened(browser, f"{root}system/", SIZES[-1], "dark")
    page = opened.page
    try:
        opened.first(stands_live)
        holder = opens_by(page, way)
        is_open(page, f"{way} didn't open the list of keys")
        expect(
            page.locator("#keys"), f"opened by {way}, the list of keys doesn't hold focus itself"
        ).to_be_focused()
        focus = page.evaluate(MEASURED)["focus"]
        assert focus["ringed"] == [], f"opened by {way}, the list rings {focus['ringed']}"
        assert focus["sheetRing"] == 0, (
            f"opened by {way}, the sheet draws a ring of {focus['sheetRing']} px round itself"
        )
        page.keyboard.press("Tab")
        focus = page.evaluate(MEASURED)["focus"]
        assert focus["onFirst"], (
            f"Tab from the list went to {focus['holder']}, not its first control, {focus['first']}"
        )
        assert focus["ringed"] == [focus["first"]], (
            f"Tab put focus on {focus['first']} and the list rings {focus['ringed']}"
        )
        assert focus["heldRing"] > 0, f"{focus['first']} holds focus and draws no ring"
        page.keyboard.press("Escape")
        is_open(page, "Escape left the list open", still=False)
        expect(
            page.locator(holder), f"opened by {way} and closed, focus isn't back on {holder}"
        ).to_be_focused()
    finally:
        opened.close()


def test_however_the_list_closes_focus_goes_back_to_what_held_it(
    browser: Browser, served: Served
) -> None:
    root, _ = served
    opened = Opened(browser, f"{root}system/", SIZES[-1], "dark")
    page = opened.page
    try:
        opened.first(stands_live)
        for way in WAYS_OUT:
            holder = opens_by(page, "?")
            is_open(page, "? didn't open the list of keys")
            said = page.evaluate(MEASURED)
            assert said["focus"]["ringed"] == [], (
                f"opened to be closed by {way}, the list rings {said['focus']['ringed']}"
            )
            if way == "a press outside":
                sheet = said["sheet"]
                page.mouse.click(sheet["left"] / 2, sheet["top"] + sheet["height"] / 2)
            else:
                page.keyboard.press(way)
            is_open(page, f"{way} left the list open", still=False)
            expect(
                page.locator(holder), f"closed by {way}, focus isn't back on {holder}"
            ).to_be_focused()
    finally:
        opened.close()


def test_in_a_window_too_short_the_list_opens_at_its_top(browser: Browser, served: Served) -> None:
    root, _ = served
    opened = Opened(browser, f"{root}system/", SHORT, "dark")
    try:
        opened.first(lists_its_keys)
        said = opened.page.evaluate(MEASURED)
        assert said["words"][3] > said["words"][2], "the list's rows have nowhere to scroll"
        assert said["rowsScrolled"] == 0, (
            f"the list opened {said['rowsScrolled']} px down its rows, where the browser put "
            "focus first, and not at its first key"
        )
    finally:
        opened.close()


def test_a_row_going_under_the_band_fades_into_the_ground_over_half_a_rem(
    browser: Browser, served: Served
) -> None:
    root, _ = served
    opened = Opened(browser, f"{root}system/", SHORT, "dark")
    page = opened.page
    try:
        opened.first(lists_its_keys)
        said = page.evaluate(MEASURED)
        edge, half = said["softEdge"], said["rem"] / 2
        assert edge["shadow"] is not None, (
            "the band ends at a hard line: no shadow is drawn under the way out's line"
        )
        assert same_ink(edge["ink"], said["pageGround"]), (
            f"the band's edge fades into {edge['ink']}, not the ground {said['pageGround']}"
        )
        across, down, blur, spread = edge["shadow"]
        ends = edge["bandEnds"]
        assert near(edge["cut"], half, HAIR), (
            f"the band's own ground is cut {edge['cut']} px short of its line, not half a rem, "
            f"{half}, so its edge has no room that is bare while nothing has scrolled"
        )
        assert (across, down) == (0, 0), (
            f"the edge's shadow is moved {across} px across and {down} down from its box"
        )
        assert near(edge["at"], ends - half, HAIR), (
            f"the edge's shadow stands at {edge['at']} px, not on the band's cut edge at "
            f"{ends - half}"
        )
        assert blur > 0, f"the edge's shadow is hard: its blur is {blur} px"
        assert near(blur + spread, half, HAIR), (
            f"the edge fades over {blur + spread} px, {blur} of them soft, not over half a "
            f"rem, {half}, to end where the band's line does"
        )
        assert spread >= blur, (
            f"the edge's shadow spreads {spread} px under a blur of {blur}, so the band's cut "
            "edge shows a row through it"
        )
        first = said["headings"][0]["box"]["top"]
        assert first >= ends, (
            f"the first heading stands at {first} px, inside the edge that ends at {ends}, "
            "so the edge dims it while nothing has scrolled"
        )
        assert said["name"]["box"]["bottom"] <= ends - half, (
            f"the list's name ends at {said['name']['box']['bottom']} px, under the band's "
            f"cut edge at {ends - half}"
        )
        assert edge["under"], (
            "the edge is drawn over the Esc key, whose foot stands in it under a finger"
        )
        assert edge["tall"] == 0, f"the edge is a box {edge['tall']} px tall that takes presses"
        assert said["words"][0] == said["words"][1], (
            f"the edge makes the sheet scroll sideways: {said['words']}"
        )
        page.emulate_media(forced_colors="active")
        forced = page.evaluate(MEASURED)["softEdge"]
        assert forced["shadow"] is None, (
            f"under forced colours, where no band is drawn, its edge still is: {forced['shadow']}"
        )
    finally:
        opened.close()
