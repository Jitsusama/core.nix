"""The map lets go of a cell.

The page built by Nix, live in headless Chromium beside a stand-in node, as
map-reads-live-test.py reads it, on node.json's small realm.

Held here, of what holds a cell: that a first visit and a reload hold none, so nothing is
ringed, named whole or lit; that Escape, and a press on open ground with nothing open, let
go of the cell the keys hold, and the foot says so; that a mark is named and lit only
while the pointer is on it, a key pressed meanwhile keeping it, and a touch pointing at
none; that a walking key with nothing held takes the cell the page rests on, and the next
walks from it.
"""

from map_live import (
    SOON_MS,
    at_rest,
    foot,
    here,
    mark,
    placed,
)
from playwright.sync_api import Page, expect

# node.json's realm: the cell that needs him, which the page rests on, and the busiest.
NEEDS = "TERN02"
BUSIEST = "SKIFF1"
# Its lines as the canvas draws them: five pairs and three makings.
LINES = 8
# What the foot says as the keys let go.
LET_GO = "No cell held."

# What the map holds for the keys or the pointer: the marks drawn as held, the rings of
# where the keys are, the names set as their own, the lines of facts under one, and whether
# the map says to a screen reader where the keys are.
HELD = """() => ({
  here: [...document.querySelectorAll("#cells [data-here]")].map((each) => each.dataset.key),
  rings: document.querySelectorAll("#cells .on-ring").length,
  own: [...document.querySelectorAll("#names text.here")].map((each) => each.dataset.name),
  subs: document.querySelectorAll("#names text.sub").length,
  said: document.querySelector("#web").getAttribute("aria-activedescendant"),
})"""
NOTHING_HELD = {"here": [], "rings": 0, "own": [], "subs": 0, "said": None}

# How many of the canvas's pixels are painted in the page's tint, the ink of the ties of
# the cell the keys or the pointer are on: each nearer that ink than talk's green or a
# making's gold, and more than a trace of a line's edge.
LIT = """() => {
  const canvas = document.querySelector("#lines");
  const pen = new OffscreenCanvas(canvas.width, canvas.height)
    .getContext("2d", { willReadFrequently: true });
  const inkOf = (name) => {
    pen.clearRect(0, 0, 1, 1);
    pen.fillStyle = getComputedStyle(document.querySelector(`.ink-${name}`)).color;
    pen.fillRect(0, 0, 1, 1);
    return [...pen.getImageData(0, 0, 1, 1).data.slice(0, 3)];
  };
  const [tint, ...others] = ["tint", "talk", "gold"].map(inkOf);
  pen.clearRect(0, 0, 1, 1);
  pen.drawImage(canvas, 0, 0);
  const painted = pen.getImageData(0, 0, canvas.width, canvas.height).data;
  const far = (ink, at) => Math.hypot(...ink.map((part, nth) => part - painted[at + nth]));
  let lit = 0;
  for (let at = 0; at < painted.length; at += 4) {
    if (painted[at + 3] >= 32 && others.every((ink) => far(tint, at) < far(ink, at))) {
      lit += 1;
    }
  }
  return lit;
}"""

# Open ground on the map: a point of it a mark's reach from every mark and name, under the
# head and over the foot.
GROUND = """() => {
  const boxes = [...document.querySelectorAll("#cells [data-key], #names text")]
    .map((each) => each.getBoundingClientRect());
  const clear = (x, y) => boxes.every((box) =>
    x < box.left - 40 || x > box.right + 40 || y < box.top - 40 || y > box.bottom + 40);
  for (let y = innerHeight - 120; y > 260; y -= 20) {
    for (let x = 80; x < innerWidth - 80; x += 20) {
      if (clear(x, y)) {
        return [x, y];
      }
    }
  }
  return null;
}"""


def holds_nothing(page: Page, when: str) -> None:
    """Expect the map to hold no cell: nothing ringed, named as held, lined under or lit."""
    expect(page.locator("#cells [data-here]"), f"{when}, a mark is held").to_have_count(0)
    found: dict[str, object] = page.evaluate(HELD)
    assert found == NOTHING_HELD, f"{when}, the map holds {found}"
    assert page.evaluate(LIT) == 0, f"{when}, ties are lit in the page's tint"


def holds(page: Page, cell: str, when: str) -> None:
    """Expect the map, at rest, to draw `cell` as held: ringed, and named in the page's ink."""
    expect(mark(page, cell), f"{when}, {cell} isn't held").to_have_attribute("data-here", "")
    expect(page.locator("#web"), "the map never came to rest").to_have_attribute(
        "data-state", "settled", timeout=SOON_MS
    )
    own = page.locator("#names text.here")
    expect(own, f"{when}, {cell}'s name isn't set as held").to_have_attribute("data-name", cell)
    found: dict[str, object] = page.evaluate(HELD)
    assert found["here"] == [f"c:{cell}"], f"{when}, the map holds {found}"
    assert found["rings"] == 1, f"{when}, {found['rings']} marks wear the keys' ring"


def ground(page: Page) -> tuple[float, float]:
    """Give a point of open ground on the map, clear of every mark and name."""
    at: list[float] | None = page.evaluate(GROUND)
    assert at is not None, "the map has no open ground a mark's reach from every mark"
    return at[0], at[1]


def off_the_marks(page: Page) -> None:
    """Move the pointer onto open ground, and wait a frame for what that draws."""
    page.mouse.move(*ground(page), steps=4)
    page.evaluate("() => new Promise(requestAnimationFrame)")


def test_a_first_visit_and_a_reload_hold_no_cell(page: Page) -> None:
    holds_nothing(page, "at a first visit")
    page.keyboard.press("Enter")
    expect(page.locator("#web"), "Return went in to no cell").to_have_attribute(
        "data-within", f"c:{NEEDS}", timeout=SOON_MS
    )
    page.keyboard.press("Enter")
    holds(page, NEEDS, "stepped out of the cell Return went in to")
    page.reload()
    at_rest(page)
    holds_nothing(page, "after a reload")


def test_escape_lets_go_of_the_cell_the_keys_hold_and_the_foot_says_so(page: Page) -> None:
    # A press goes in to the busiest cell and minus steps back out: the keys hold it, and the
    # pointer still rests on its mark.
    mark(page, BUSIEST).click()
    page.keyboard.press("-")
    holds(page, BUSIEST, "stepped out of the cell a press went in to")
    assert page.evaluate(LIT) > 0, "the ties of the cell the keys hold aren't lit"
    marks = placed(page)
    page.keyboard.press("Escape")
    expect(foot(page), "the foot didn't say the keys let go").to_contain_text(LET_GO)
    holds_nothing(page, "after Escape")
    assert placed(page) == marks, "letting go moved the map"
    expect(page.locator("#web"), "letting go took the keys off the map").to_be_focused()
    page.keyboard.press("Escape")
    holds_nothing(page, "after Escape pressed again")


def test_escape_lets_go_of_a_name_being_found_before_the_cell_the_keys_hold(page: Page) -> None:
    page.keyboard.press("/")
    page.keyboard.type("Rig The Skiff")
    page.keyboard.press("Enter")
    holds(page, BUSIEST, "gone to the cell found")
    page.keyboard.press("Escape")
    expect(page.locator("#find"), "Escape didn't let go of the name").to_be_hidden()
    holds(page, BUSIEST, "with the name let go")
    page.keyboard.press("Escape")
    holds_nothing(page, "after a second Escape")


def test_a_press_on_open_ground_shuts_what_is_open_and_the_next_lets_go(page: Page) -> None:
    mark(page, BUSIEST).click()
    expect(page.locator("#opened"), "a press on a mark opened nothing").to_be_visible()
    at = ground(page)
    page.mouse.click(*at)
    expect(page.locator("#opened"), "a press on open ground left the cell open").to_be_hidden()
    expect(page.locator("#web"), "the map never came to rest").to_have_attribute(
        "data-state", "settled", timeout=SOON_MS
    )
    holds(page, BUSIEST, "with its cell shut")
    page.mouse.click(*ground(page))
    expect(foot(page), "the foot didn't say the keys let go").to_contain_text(LET_GO)
    holds_nothing(page, "after a press on open ground with nothing open")


def test_a_mark_is_named_and_lit_only_while_the_pointer_is_on_it(page: Page) -> None:
    marks = placed(page)
    mark(page, BUSIEST).hover()
    holds(page, BUSIEST, "with the pointer on it")
    assert page.evaluate(LIT) > 0, "the ties of the mark pointed at aren't lit"
    expect(page.locator("#opened"), "pointing at a mark opened it").to_be_hidden()
    off_the_marks(page)
    holds_nothing(page, "with the pointer moved off the mark")
    assert placed(page) == marks, "pointing at a mark moved the map"
    # With a cell held by the keys, moving off gives the map back as the keys left it.
    page.keyboard.press("k")
    kept = here(page)
    assert kept != BUSIEST, "the keys walked to the cell this case points at, proving nothing"
    mark(page, BUSIEST).hover()
    holds(page, BUSIEST, "with the pointer on it and the keys elsewhere")
    off_the_marks(page)
    holds(page, kept, "with the pointer moved off, the keys' own")


def test_a_key_pressed_while_pointing_at_a_mark_keeps_it(page: Page) -> None:
    mark(page, BUSIEST).hover()
    page.keyboard.press("Enter")
    expect(page.locator("#web"), "Return didn't go in to the mark pointed at").to_have_attribute(
        "data-within", f"c:{BUSIEST}", timeout=SOON_MS
    )
    page.keyboard.press("Enter")
    off_the_marks(page)
    holds(page, BUSIEST, "with the pointer moved off a mark a key took")


def test_a_touch_points_at_no_mark(page: Page) -> None:
    moves = """([cell, kind]) => document.querySelector(`#cells [data-key="c:${cell}"] .hit`)
      .dispatchEvent(new PointerEvent("pointermove", { bubbles: true, pointerType: kind }))"""
    page.evaluate(moves, [BUSIEST, "touch"])
    page.evaluate("() => new Promise(requestAnimationFrame)")
    holds_nothing(page, "with a finger moved across a mark")
    page.evaluate(moves, [BUSIEST, "mouse"])
    holds(page, BUSIEST, "with a mouse's pointer on the same mark")


def test_a_walking_key_with_nothing_held_takes_the_cell_the_page_rests_on(page: Page) -> None:
    marks = placed(page)
    for key in ("k", "ArrowLeft", "j"):
        page.keyboard.press(key)
        holds(page, NEEDS, f"after {key} with nothing held")
        assert placed(page) == marks, f"{key} with nothing held moved the map"
        page.keyboard.press("Escape")
        holds_nothing(page, "let go again")
    # The next walks from it: up to a mark, and the opposite straight back.
    page.keyboard.press("k")
    page.keyboard.press("k")
    assert here(page) != NEEDS, "a second k stayed on the cell the page rests on"
    page.keyboard.press("j")
    holds(page, NEEDS, "stepped straight back")
    # Nothing lies under that cell, and with it held the foot says so.
    page.keyboard.press("j")
    expect(foot(page), "a key with nothing its way said nothing").to_contain_text(
        "Nothing below Mend The Sails; the keys stay on it."
    )
