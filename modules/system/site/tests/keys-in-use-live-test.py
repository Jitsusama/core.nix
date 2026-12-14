"""The machines' page's list of keys in use: pressed, scrolled and walked by Tab, in a browser.

The kit's sheet for the list (kit/quiet-head.css) and the script that opens, rests and closes
it (kit/keys.ts) are every redrawn page's, so this page's list stands for all five here as it
does at rest in keys-live-test.py, served the same way and read by the same measures
(modules/local-sites/tests/keys_sheet.py).

A press must close the list only where it began and ended off the sheet: one begun on the page
dimmed beside it and let go on a row, or on the sheet's own edge, leaves it open, though the
browser tells that click to the list itself as it tells one beside the sheet. Under a finger a
tap beside the sheet closes it, and a tap on a row, or a touch that began beside the sheet and
came onto it, which is a drag and makes no click, doesn't.

The list must be rested once as "?" opens it: focus put on one of its controls in the same
task, before the browser says a task later that the list opened, stays there, and the list
stays scrolled to it.

A row scrolled under the band the list's name stands on must be painted out above the band's
cut edge and come back step by step over the half rem under it, across the sheet's width and
not only by the Esc key, read off the browser's own paint as the row goes under, a pixel at
a time.

A key Tab brings into sight must stand below that band and never under it. The machines' page
presses none of its keys, so the kit's own `pressable` (kit/steps.ts) makes them pressed here,
as the other four pages make theirs.
"""

import base64
import math
from pathlib import Path
from typing import TYPE_CHECKING

import pytest
from keys_sheet import (
    HAIR,
    MEASURED,
    SHORT,
    beside_its_daemon,
    fingered,
    is_open,
    opened_at,
    stands_live,
)
from live_page import SIZES

if TYPE_CHECKING:
    from collections.abc import Iterator

    from playwright.sync_api import Browser, CDPSession, FloatRect, Page

HERE = Path(__file__).parent
# The list opened by "?" as the page's own listener hears it, then focus put on the chosen
# look, the one stop this page's list has before its way out, in the same task; and what
# stands once the browser has said the list opened, heard after the kit hears it.
OPENED_THEN_MOVED = """async () => {
  const list = document.getElementById("keys");
  const said = new Promise((done) => list.addEventListener("toggle", done, { once: true }));
  dispatchEvent(new KeyboardEvent("keydown", { key: "?" }));
  const rested = document.activeElement === list && list.scrollTop === 0;
  const stop = list.querySelector("input:checked");
  stop.focus();
  const put = list.scrollTop;
  await said;
  const kept = document.activeElement === stop;
  return { open: list.open, rested, put, kept, now: list.scrollTop };
}"""
# Each key of the list's column made pressed by the kit's own script, as a page that presses
# its keys makes them, each doing nothing here; and how many it made so.
PRESSED = """async () => {
  const { pressable } = await import("/local-sites/kit/steps.js");
  const keys = [...document.querySelectorAll("#keys dt kbd")];
  pressable("#keys dt kbd", Object.fromEntries(keys.map((key) => [key.textContent, () => {}])));
  return keys.filter((key) => key.tabIndex === 0).length;
}"""
# What holds focus, whether it is a key of the list's column, where it stands, and where the
# band the list's name stands on and the sheet itself end.
FOCUSED = """() => {
  const list = document.getElementById("keys");
  const held = document.activeElement;
  const { top, bottom } = held.getBoundingClientRect();
  return {
    says: held.textContent.trim().slice(0, 12),
    key: held.matches("#keys dt kbd"),
    top,
    bottom,
    band: list.querySelector("form").getBoundingClientRect().bottom,
    end: list.getBoundingClientRect().bottom,
  };
}"""
# The list scrolled `down` px, for a picture of it to be taken.
SCROLLED = "(down) => { document.getElementById('keys').scrollTop = down; }"
# The ink each row of pixels of a picture shows inside each of `strips`, each a start and an
# end across it: the furthest any pixel there stands from the ground, on any channel. The
# picture is a PNG as the browser shoots one, in base64.
INK = """async ([picture, ground, strips]) => {
  const bytes = Uint8Array.from(atob(picture), (byte) => byte.charCodeAt(0));
  const shot = await createImageBitmap(new Blob([bytes], { type: "image/png" }));
  const brush = new OffscreenCanvas(shot.width, shot.height).getContext("2d");
  brush.drawImage(shot, 0, 0);
  const { data, width, height } = brush.getImageData(0, 0, shot.width, shot.height);
  return strips.map(([from, to]) => {
    const rows = new Array(height).fill(0);
    for (let row = 0; row < height; row += 1) {
      for (let at = 4 * (row * width + from); at < 4 * (row * width + to); at += 1) {
        const off = at % 4 === 3 ? 0 : Math.abs(data[at] - ground[at % 4]);
        rows[row] = Math.max(rows[row], off);
      }
    }
    return rows;
  });
}"""
# Every touch and click the page hears from here on, counted by its kind.
COUNTED = """() => {
  globalThis.heard = { touchend: 0, click: 0 };
  for (const kind of Object.keys(globalThis.heard)) {
    addEventListener(kind, () => { globalThis.heard[kind] += 1; }, true);
  }
}"""
# Two frames on, by when a click a touch made has been told.
SETTLED = "() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)))"
# The least ink a row's letters must show against the ground, of 255, to be read at all.
READABLE = 60
# How much of its ink a row may keep and count as painted out, and must keep to count as whole.
GONE, WHOLE = 0.2, 0.8


@pytest.fixture
def served(tmp_path: Path) -> Iterator[str]:
    """Serve the page beside a stand-in system daemon holding system.json, giving its address."""
    yield from beside_its_daemon(tmp_path, "system", HERE / "system.json")


def test_a_press_begun_beside_the_sheet_and_let_go_on_it_leaves_the_list_open(
    browser: Browser, served: str
) -> None:
    with opened_at(browser, served, SIZES[-1]) as page:
        said = page.evaluate(MEASURED)
        sheet, words = said["sheet"], said["rows"][0]["meaning"]
        beside = (sheet["left"] / 2, sheet["top"] + sheet["height"] / 2)
        for where, at in (
            ("a row's words", (words["left"] + 3, words["top"] + 3)),
            ("the sheet's own edge", (sheet["left"] + 3, sheet["top"] + 3)),
        ):
            page.mouse.move(*beside)
            page.mouse.down()
            page.mouse.move(*at)
            page.mouse.up()
            is_open(page, f"a press begun beside the sheet and let go on {where} closed the list")
        page.mouse.click(*beside)
        is_open(page, "a press begun and ended beside the sheet left the list open", still=False)


def touches(hand: CDPSession, kind: str, *at: tuple[float, float]) -> None:
    """Tell the page a finger's `kind` of touch, touchStart, touchMove or touchEnd, at `at`."""
    points = [{"x": across, "y": down} for across, down in at]
    hand.send("Input.dispatchTouchEvent", {"type": kind, "touchPoints": points})


def hears(page: Page, kind: str, times: int) -> None:
    """Wait until the page has heard `times` events of `kind` since COUNTED was run in it."""
    page.wait_for_function("([kind, times]) => globalThis.heard[kind] === times", arg=[kind, times])


def test_under_a_finger_only_a_tap_beside_the_sheet_closes_the_list(
    browser: Browser, served: str
) -> None:
    with opened_at(browser, served, SIZES[0]) as page:
        hand = fingered(page)
        page.evaluate(COUNTED)
        said = page.evaluate(MEASURED)
        sheet, words = said["sheet"], said["rows"][0]["meaning"]
        on = (words["left"] + 3, words["top"] + 3)
        # A phone's sheet leaves only the page's margin beside it.
        beside = (sheet["left"] / 2, sheet["top"] + sheet["height"] / 2)
        touches(hand, "touchStart", beside)
        touches(hand, "touchMove", ((beside[0] + on[0]) / 2, (beside[1] + on[1]) / 2))
        touches(hand, "touchMove", on)
        touches(hand, "touchEnd")
        hears(page, "touchend", 1)
        page.evaluate(SETTLED)
        assert page.evaluate("() => globalThis.heard.click") == 0, (
            "a finger's drag from beside the sheet onto a row made a click, so it read as a tap"
        )
        is_open(page, "a touch begun beside the sheet that came onto a row closed the list")
        touches(hand, "touchStart", on)
        touches(hand, "touchEnd")
        hears(page, "click", 1)
        is_open(page, "a finger's tap on a row's words closed the list")
        touches(hand, "touchStart", beside)
        touches(hand, "touchEnd")
        hears(page, "click", 2)
        is_open(page, "a finger's tap beside the sheet left the list open", still=False)


def test_a_list_opened_by_its_key_is_rested_once_so_focus_moved_at_once_is_kept(
    browser: Browser, served: str
) -> None:
    with opened_at(browser, served, SHORT, first=stands_live) as page:
        said = page.evaluate(OPENED_THEN_MOVED)
        assert said["open"], "? didn't open the list of keys"
        assert said["rested"], "the list didn't hold focus at its top as ? opened it"
        assert said["put"] > 0, "the chosen look was in sight, so no scroll to it was there to keep"
        assert said["kept"], (
            "focus put on the chosen look as the list opened was taken back to the list once "
            "the browser said it had opened"
        )
        assert said["now"] == said["put"], (
            f"the list, scrolled {said['put']} px to the chosen look as it opened, stood at "
            f"{said['now']} px once the browser said it had opened"
        )


def test_a_row_scrolled_under_the_band_is_painted_out_and_fades_back_across_the_sheet(
    browser: Browser, served: str
) -> None:
    with opened_at(browser, served, SHORT) as page:
        said = page.evaluate(MEASURED)
        rows, name, out = said["rows"], said["name"]["box"], said["out"]["box"]
        ends, half = said["softEdge"]["bandEnds"], said["rem"] / 2
        cut = ends - half
        # From under the name's letters to a row's height under the band, every row of pixels,
        # so each is read with the letters of some row on it as the list scrolls a pixel at
        # a time through the room one row takes.
        pitch = round(rows[1]["key"]["top"] - rows[0]["key"]["top"])
        top, bottom = math.ceil(name["bottom"]) + 1, math.ceil(ends) + pitch
        first = round(rows[0]["key"]["top"] - ends)
        # The keys' own column, at the sheet's start, and the meanings' short of the Esc key:
        # the two ends of the sheet a row's ink stands at.
        left, right = math.floor(rows[0]["key"]["left"]), math.floor(out["left"] - half)
        clip: FloatRect = {"x": left, "y": top, "width": right - left, "height": bottom - top}
        strips = {
            "the keys' column": [0, math.ceil(rows[0]["key"]["right"]) - left],
            "the meanings' column": [math.floor(rows[0]["meaning"]["left"]) - left, right - left],
        }
        most = [[0] * (bottom - top) for _ in strips]
        for down in range(first, first + pitch):
            page.evaluate(SCROLLED, down)
            shot = base64.b64encode(page.screenshot(clip=clip)).decode()
            inked = page.evaluate(INK, [shot, said["pageGround"], list(strips.values())])
            most = [
                [max(pair) for pair in zip(*both, strict=True)]
                for both in zip(most, inked, strict=True)
            ]
        for where, inks in zip(strips, most, strict=True):
            at = dict(zip(range(top, bottom), inks, strict=True))
            whole = max(ink for row, ink in at.items() if row >= ends)
            assert whole >= READABLE, (
                f"in {where} a row under the band shows {whole} of 255 against the ground, too "
                "faint to say what the band does to it"
            )
            showing = {row: ink for row, ink in at.items() if row < cut and ink > GONE * whole}
            assert showing == {}, (
                f"in {where} a row scrolled under the band shows through it, above its cut "
                f"edge at {cut} px: {showing} of {whole}"
            )
            met = at[math.ceil(cut)]
            assert met <= GONE * whole, (
                f"in {where} a row meets the band's cut edge at {cut} px with {met} of its "
                f"{whole}: a hard line, where the soft edge should have painted it out"
            )
            fading = [ink for row, ink in at.items() if cut <= row < ends]
            # Stronger down every row of pixels, by two steps or more between gone and whole:
            # one step is a hard edge that falls part way down a pixel.
            steps = [ink for ink in fading if GONE * whole < ink < WHOLE * whole]
            stepped = fading if len(steps) > 1 else None
            assert stepped == sorted(fading), (
                f"in {where} a row doesn't come back step by step over the half rem under "
                f"the band's cut edge, but as {fading} of {whole}"
            )
            clear = at[math.ceil(ends)]
            assert clear >= WHOLE * whole, (
                f"in {where} a row just under the band, at {ends} px, shows {clear} of its "
                f"{whole}: the edge dims what has not gone under"
            )


def test_a_key_tab_brings_into_sight_stands_below_the_band_and_never_under_it(
    browser: Browser, served: str
) -> None:
    with opened_at(browser, served, SHORT, first=stands_live) as page:
        keys = page.evaluate(PRESSED)
        assert keys > 1, f"the kit's script made {keys} of the list's keys pressed, too few to walk"
        page.keyboard.press("?")
        is_open(page, "? didn't open the list of keys")
        # Down the keys to the last, which scrolls the list, then back up to the first.
        for step in ["Tab"] * keys + ["Shift+Tab"] * (keys - 1):
            page.keyboard.press(step)
            held = page.evaluate(FOCUSED)
            assert held["key"], f"{step} went to {held['says']}, which is no key of the list"
            assert held["top"] >= held["band"] - HAIR, (
                f"{step} put focus on {held['says']}, which stands at {held['top']} px, under "
                f"the band that ends at {held['band']}"
            )
            assert held["bottom"] <= held["end"], (
                f"{step} put focus on {held['says']}, which ends at {held['bottom']} px, past "
                f"the sheet's end at {held['end']}"
            )
