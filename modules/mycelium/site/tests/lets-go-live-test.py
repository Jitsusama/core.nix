"""The map lets go of a cell, hides its names at a key, and draws the balance.

The page built by Nix, live in headless Chromium beside a stand-in node, as
map-reads-live-test.py reads it, on node.json's small realm and on the made-up fleet.

Held here, of what holds a cell: that a first visit and a reload hold none, so nothing is
ringed, named whole or lit; that Escape, and a press on open ground with nothing open, let
go of the cell the keys hold, and the foot says so; that a mark is named and lit only
while the pointer is on it, a key pressed meanwhile keeping it, and a touch pointing at
none; that a walking key with nothing held takes the cell the page rests on, and the next
walks from it.

Of the map's names: that m hides every one and brings them back, says which, keeps the
choice between visits, adds no button, and does nothing in the outline, the mark he is on
still saying its one name.

Of the balance: that the foot's word for a realm out of it opens a figure, one short
sentence on the closed row, a line a machine with a bar of its load on one scale, its
figures in columns, the one that is over marked by its bar's ink and one word, each flag a
quiet sentence under its machine, when it was read said once, a phone's name on a line of
its own, every line said in words to a screen reader, and a stranger's words as text.

Of a receptor: that it keeps a faint line to each cell that listens to it, which a feeding
brightens and nothing lights.
"""

import re
from typing import TYPE_CHECKING

import pytest
from map_live import (
    FLEET_MARKS,
    MARKS,
    PHONE_SIZE,
    RECEPTOR,
    SOON_MS,
    at_rest,
    feeding,
    fleet,
    foot,
    here,
    home,
    mark,
    placed,
    said_now,
    serve_realm,
    visiting,
    visiting_the_fleet,
)
from playwright.sync_api import Browser, Locator, Page, expect

if TYPE_CHECKING:
    from collections.abc import Iterator
    from pathlib import Path

    from fleet_live import Reading
    from live_page import Served
    from map_live import Record
    from stand_in_daemon import StandIn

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


# What the foot says as the names go, and as they come back.
HIDDEN, SHOWN = "Names hidden.", "Names shown."


def names(page: Page) -> Locator:
    """Find each name the map says."""
    return page.locator("#names text[data-name]")


def bare(page: Page, *, hidden: bool) -> None:
    """Expect the page to say its names are hidden, or shown."""
    root = page.locator("html")
    if hidden:
        expect(root, "the page doesn't say its names are hidden").to_have_attribute("data-bare", "")
    else:
        expect(root, "the page says its names are hidden").not_to_have_attribute("data-bare", "")


def test_m_hides_every_name_on_the_map_and_brings_them_back_and_says_which(page: Page) -> None:
    said = names(page).count()
    assert said > 1, f"the map says {said} names at rest, so hiding them proves nothing"
    marks = placed(page)
    page.keyboard.press("m")
    bare(page, hidden=True)
    expect(foot(page), "the foot didn't say the names went").to_contain_text(HIDDEN)
    expect(names(page), "a name still stands").to_have_count(0)
    expect(page.locator("#names .hair"), "a hair leads to no name").to_have_count(0)
    expect(mark(page, NEEDS).locator(".asks-ring"), "a ring went with the names").to_have_count(1)
    expect(page.locator("#lines"), "a line went with the names").to_have_attribute(
        "data-strokes", str(LINES)
    )
    assert placed(page) == marks, "hiding the names moved the map"
    page.keyboard.press("m")
    bare(page, hidden=False)
    expect(foot(page), "the foot didn't say the names came back").to_contain_text(SHOWN)
    expect(names(page), "the names didn't come back").to_have_count(said)


def test_with_names_hidden_the_mark_he_is_on_says_its_one_name_with_no_line_under_it(
    page: Page,
) -> None:
    page.keyboard.press("m")
    expect(names(page), "a name still stands").to_have_count(0)
    mark(page, BUSIEST).hover()
    holds(page, BUSIEST, "pointed at, with names hidden")
    expect(names(page), "the mark pointed at says no one name").to_have_count(1)
    expect(page.locator("#names text.sub"), "a line stands under its name").to_have_count(0)
    off_the_marks(page)
    expect(names(page), "its name outlived the pointer").to_have_count(0)
    page.keyboard.press("k")
    walked = here(page)
    expect(names(page), "the mark walked to says no one name").to_have_count(1)
    expect(names(page)).to_have_attribute("data-name", walked)
    expect(page.locator("#names text.sub"), "a line stands under its name").to_have_count(0)
    page.keyboard.press("Enter")
    expect(page.locator("#opened"), "Return opened nothing").to_be_visible(timeout=SOON_MS)
    expect(names(page), "an opened cell's neighbours are named").to_have_count(0)


def test_the_choice_to_hide_the_names_is_kept_between_visits(page: Page) -> None:
    page.keyboard.press("m")
    bare(page, hidden=True)
    page.reload()
    at_rest(page)
    bare(page, hidden=True)
    expect(names(page), "a reload brought the names back").to_have_count(0)
    page.keyboard.press("m")
    bare(page, hidden=False)
    page.reload()
    at_rest(page)
    bare(page, hidden=False)
    assert names(page).count() > 1, "the names stayed hidden after they were brought back"


def test_m_adds_no_button_and_does_nothing_in_the_outline(page: Page) -> None:
    controls = page.locator("button:visible, a:visible, [role=button]:visible")
    before = controls.count()
    page.keyboard.press("m")
    bare(page, hidden=True)
    assert controls.count() == before, "hiding the names added a control to the page"
    page.keyboard.press("m")
    page.keyboard.press(".")
    expect(page.locator("html"), ". didn't show the outline").to_have_attribute(
        "data-view", "outline"
    )
    page.keyboard.press("m")
    bare(page, hidden=False)
    expect(foot(page), "m said something in the outline").not_to_contain_text(HIDDEN)


def test_a_key_tapped_in_the_list_of_keys_hides_the_names(page: Page) -> None:
    page.keyboard.press("?")
    keys = page.locator("#keys")
    expect(keys, "? didn't open the list of keys").to_be_visible()
    expect(keys, "the list doesn't say what m does").to_contain_text("Marks alone")
    expect(keys, "the list doesn't say what lets go").to_contain_text("Let go of the cell")
    keys.locator("kbd", has_text=re.compile("^m$")).click()
    expect(keys, "a key tapped left the list open").to_be_hidden()
    bare(page, hidden=True)
    expect(names(page), "a name still stands").to_have_count(0)


def test_with_names_hidden_the_foot_still_counts_who_needs_him(
    browser: Browser, fleet_served: Served
) -> None:
    with visiting_the_fleet(browser, fleet_served) as tab:
        page = tab.page
        assert names(page).count() > 1, "the fleet says no names, so hiding them proves nothing"
        page.keyboard.press("m")
        expect(names(page), "a name still stands on the fleet").to_have_count(0)
        expect(foot(page), "the count of who needs him went").to_contain_text("9 need you")
        expect(page.locator("#cells .asks-ring"), "the rings went").to_have_count(9)
        expect(page.locator("#web"), "the marks went").to_have_attribute(
            "data-marks", str(FLEET_MARKS)
        )


# The three sizes a figure is judged at, as he reads the page, each in both looks.
SIZES = [(1280, 800), (1260, 790), PHONE_SIZE]
LOOKS = ["light", "dark"]
# A machine named as a lent one is, long.
LONG = "kestrel-long-name-0123456789"
# How far a measure read off the page may be out, in px.
NEAR = 1.5
# How loaded a machine is at the most while the balance says it has room, of its room.
ROOMY = 0.5


def reading(
    loads: dict[str, tuple[float, int, int]], *flags: Record, gone: tuple[str, ...] = ()
) -> Record:
    """Give the balance service's reading, read now, of `loads`, holding `flags`.

    Each machine by its name: its load of its room, its cells busy and idle; one loaded past
    its room is over, and one under half has room. Each of `gone` takes no work.
    """
    taking: list[Record] = [
        {
            "machine": name,
            "ready": True,
            "busy": busy,
            "idle": idle,
            "load": load,
            "over": load > 1,
            "room": load < ROOMY,
        }
        for name, (load, busy, idle) in loads.items()
    ]
    idle: list[Record] = [
        {"machine": name, "ready": False, "busy": 0, "idle": 0, "over": False, "room": False}
        for name in gone
    ]
    return {
        "key": "balance:kestrel",
        "at": said_now(),
        "held": list(flags),
        "machines": taking + idle,
    }


def machine(name: str) -> Record:
    """Give a machine's record as the node tells one that is ready and says no more."""
    return {"key": f"machine:{name}", "name": name, "state": "ready"}


# Three machines, one of a long name, and what the balance holds of them: one over while
# another has room, and one whose memory is spent.
THREE = {"kestrel": (0.4, 3, 1), "osprey": (1.04, 9, 4), LONG: (0.62, 1, 12)}
OVER: Record = {"flag": "hot_while_cool", "hot": "osprey", "cool": "kestrel"}
STRANDED: Record = {"flag": "stranded", "machine": LONG, "spent": "memory"}
UNEVEN = "1 machine over its share, 1 stranded"


def out_of_balance(node: StandIn) -> None:
    """Tell the node of a third machine and a reading of the three that holds two flags."""
    node.tell("machine", changed=[machine(LONG)])
    node.tell("balance", changed=[reading(THREE, OVER, STRANDED)])


def balance_row(page: Page) -> Locator:
    """Find the outline's Balance row."""
    return page.locator('#outline [role=treeitem][data-id="balance"]')


def says(page: Page, words: str) -> None:
    """Wait until the Balance row says `words`: it is watched apart, so it comes after the map."""
    line = balance_row(page).locator(":scope > .line .says")
    expect(line, f"the balance never said {words}").to_have_text(words, timeout=SOON_MS)


# The figure as it is laid out: each machine's line, its name, its bar, the rule of its
# load, its figures and its word as boxes and inks, each sentence under it, and the inks
# the page sets what is wrong and what is quiet in.
FIGURE = """() => {
  const box = (each) => {
    const { left, top, right, bottom, width } = each.getBoundingClientRect();
    return { left, top, right, bottom, width };
  };
  const ink = (role) => {
    const probe = document.createElement("i");
    probe.style.color = `var(--${role})`;
    document.body.append(probe);
    const colour = getComputedStyle(probe).color;
    probe.remove();
    return colour;
  };
  const style = (each) => getComputedStyle(each);
  const figure = document.querySelector("#outline .loads");
  return {
    figure: box(figure),
    wide: document.documentElement.clientWidth,
    scrolls: document.documentElement.scrollWidth,
    alert: ink("alert"),
    alertWords: ink("alert-words"),
    muted: ink("muted"),
    mono: style(document.querySelector(".foot .said")).fontFamily,
    red: [...figure.querySelectorAll("*")]
      .filter((each) => each.childElementCount === 0 && each.textContent !== "")
      .filter((each) => [ink("alert"), ink("alert-words")].includes(style(each).color))
      .map((each) => each.textContent),
    notes: [...figure.querySelectorAll(".note")].map((each) => each.textContent),
    loads: [...figure.querySelectorAll(".load")].map((line) => ({
      over: line.classList.contains("over"),
      line: box(line),
      name: { ...box(line.querySelector(".name")), words: line.querySelector(".name").textContent,
              face: style(line.querySelector(".name")).fontFamily },
      bar: box(line.querySelector(".bar")),
      held: { ...box(line.querySelector(".held")), ink: style(line.querySelector(".held")).stroke },
      figures: [...line.querySelectorAll(".n")].map((each) => ({
        ...box(each), words: each.textContent, face: style(each).fontFamily,
      })),
      word: { words: line.querySelector(".word").textContent,
              ink: style(line.querySelector(".word")).color },
      why: [...line.querySelectorAll(".why")].map((each) => ({
        ...box(each), words: each.textContent, ink: style(each).color,
      })),
    })),
  };
}"""


def scale_faults(each: Reading, first: Reading, read: Reading) -> list[str]:
    """Say how a machine's line is off the one column and the one scale the first line sets."""
    name, bar, held = each["name"], each["bar"], each["held"]
    who = name["words"]
    faults = []
    if abs(name["left"] - first["name"]["left"]) > NEAR:
        faults.append(f"{who} starts at {name['left']}, off the names' one column")
    if name["face"] != read["mono"]:
        faults.append(f"{who} is set in {name['face']}, not the mono")
    if (
        abs(bar["left"] - first["bar"]["left"]) > NEAR
        or abs(bar["width"] - first["bar"]["width"]) > NEAR
    ):
        faults.append(f"{who}'s bar is {bar}, off the scale the first line's is on")
    load = min(THREE[who][0], 1)
    if abs(held["width"] - load * bar["width"]) > 2 * NEAR:
        faults.append(f"{who}'s load is drawn {held['width']} px of {bar['width']}, not {load}")
    for nth, figure in enumerate(each["figures"]):
        if abs(figure["right"] - first["figures"][nth]["right"]) > NEAR:
            faults.append(f"{who}'s figure {figure['words']} ends off its column")
        if figure["face"] != read["mono"]:
            faults.append(f"{who}'s figure {figure['words']} is not in the mono's even numerals")
    if each["line"]["right"] > read["wide"] + NEAR or each["line"]["left"] < 0:
        faults.append(f"{who}'s line runs off the page")
    return faults


def mark_faults(each: Reading, read: Reading, *, phone: bool) -> list[str]:
    """Say how a machine's line marks it wrongly, or sets what is held of it wrongly."""
    name, bar, held = each["name"], each["bar"], each["held"]
    who = name["words"]
    over = who == "osprey"
    faults = []
    if (each["word"]["words"], each["over"]) != ("over" if over else "", over):
        faults.append(f"{who} wears the word {each['word']['words']!r}")
    if (held["ink"] == read["alert"]) != over:
        faults.append(f"{who}'s load is drawn in {held['ink']}")
    if phone and name["bottom"] > bar["top"] + NEAR:
        faults.append(f"{who} stands beside its bar on a phone, not on a line of its own")
    if not phone and not name["top"] < (bar["top"] + bar["bottom"]) / 2 < name["bottom"]:
        faults.append(f"{who}'s bar is off its name's line at a desk")
    for why in each["why"]:
        if why["top"] < max(name["bottom"], bar["bottom"]) - NEAR:
            faults.append(f"{why['words']!r} isn't under its machine's line")
        if why["ink"] != read["muted"] or ";" in why["words"]:
            faults.append(f"{why['words']!r} isn't one flag in the quiet ink")
        if why["right"] > read["figure"]["right"] + NEAR:
            faults.append(f"{why['words']!r} runs past the figure")
    return faults


def figure_faults(read: Reading, *, phone: bool) -> list[str]:
    """Say each way the figure `read` off the page is not the one the balance is drawn as."""
    loads = read["loads"]
    said = [each["name"]["words"] for each in loads]
    if said != ["osprey", LONG, "kestrel"]:
        return [f"its lines are {said}: the one over first, then the most loaded"]
    faults = [
        fault
        for each in loads
        for fault in [*scale_faults(each, loads[0], read), *mark_faults(each, read, phone=phone)]
    ]
    if read["red"] != ["over"]:
        faults.append(f"the alert ink is on {read['red']}, not on the one word alone")
    if read["scrolls"] > read["wide"]:
        faults.append(f"the page scrolls sideways: {read['scrolls']} px in {read['wide']}")
    return faults


@pytest.mark.parametrize("size", SIZES)
@pytest.mark.parametrize("look", LOOKS)
def test_unbalanced_opens_the_balance_as_a_figure_a_line_a_machine(
    browser: Browser, served: Served, node: StandIn, size: tuple[int, int], look: str
) -> None:
    out_of_balance(node)
    with visiting(browser, home(served), size, look) as tab:
        page = tab.page
        tab.first(lambda page: at_rest(page, MARKS))
        word = foot(page).locator('a.trouble[href="#balance"]')
        expect(word, "a realm out of balance wasn't said so").to_have_text(
            "unbalanced", timeout=SOON_MS
        )
        # A phone's foot may hold the word past its room, so there it is followed as a link is.
        word.evaluate("(link) => link.click()")
        says(page, UNEVEN)
        row = balance_row(page)
        expect(row.locator(".loads .load"), "the figure has no line a machine").to_have_count(3)
        read = page.evaluate(FIGURE)
        faults = figure_faults(read, phone=size == PHONE_SIZE)
        assert faults == [], f"at {size} in the {look} look the figure is drawn wrong: {faults}"
        whys = [[why["words"] for why in each["why"]] for each in read["loads"]]
        assert whys == [
            ["over while kestrel has room"],
            ["its memory is nearly all used while its processors idle"],
            [],
        ], f"what is held of each machine reads {whys}"
        figures = [[figure["words"] for figure in each["figures"]] for each in read["loads"]]
        assert figures == [
            ["104%", "9 busy", "4 idle"],
            ["62%", "1 busy", "12 idle"],
            ["40%", "3 busy", "1 idle"],
        ], f"the figures read {figures}"
        fact = row.locator(".fact")
        expect(fact, "when it was read isn't said once, at the figure's foot").to_have_count(1)
        expect(fact).to_have_text(re.compile(r"^read at \d\d:\d\d$"))
        assert read["notes"] == [], f"the realm holds nothing, yet the figure notes {read['notes']}"
        expect(
            row.get_by_role("treeitem"), "a machine's line is a row a key steps on"
        ).to_have_count(0)


def test_the_balances_closed_row_says_one_short_sentence(page: Page, node: StandIn) -> None:
    page.keyboard.press(".")
    says(page, "even")
    out_of_balance(node)
    says(page, UNEVEN)
    line = balance_row(page).locator(":scope > .line .says")
    expect(line, "what is uneven isn't said as trouble").to_have_class(re.compile(r"\balert\b"))
    expect(balance_row(page).locator(".loads"), "a closed row draws its figure").to_have_count(0)
    node.tell("balance", changed=[reading(THREE, {"flag": "imbalanced"})])
    says(page, "loads uneven")
    balance_row(page).locator(".line").click()
    expect(
        balance_row(page).locator(".loads .note"), "what the realm holds isn't said"
    ).to_have_text("the machines' loads are uneven, so new work leans to the least loaded")


def test_a_screen_reader_hears_each_machines_line_as_words(page: Page, node: StandIn) -> None:
    out_of_balance(node)
    page.keyboard.press(".")
    says(page, UNEVEN)
    balance_row(page).locator(".line").click()
    heard = balance_row(page).locator(".loads").aria_snapshot()
    for words in (
        "osprey, 104 of 100, over its share, 9 cells busy and 4 idle",
        f"{LONG}, 62 of 100, 1 cell busy and 12 idle",
        "kestrel, 40 of 100, 3 cells busy and 1 idle",
        "over while kestrel has room",
    ):
        assert words in heard, f"a screen reader isn't told {words!r}: {heard}"
    assert "104%" not in heard, f"what is drawn of a line is read out beside its words: {heard}"
    assert heard.count("listitem") >= len(THREE), f"the lines aren't a list's items: {heard}"


def test_a_machines_name_and_a_flags_words_are_set_as_text(page: Page, node: StandIn) -> None:
    odd = "<b>wren</b>"
    node.tell("machine", changed=[machine(odd)])
    flags: list[Record] = [
        {"flag": "hot_while_cool", "hot": "osprey", "cool": odd},
        {"flag": "<i>new</i>", "machine": odd},
        {"flag": "<u>realm</u>"},
    ]
    node.tell("balance", changed=[reading({"osprey": (1.2, 1, 1), odd: (0.2, 0, 1)}, *flags)])
    page.keyboard.press(".")
    says(page, "1 machine over its share, 1 <i>new</i>, <u>realm</u>")
    balance_row(page).locator(".line").click()
    figure = balance_row(page).locator(".loads")
    expect(figure.locator(".load"), "the figure has no line a machine").to_have_count(2)
    expect(figure.locator("b, u, .why i, .note i"), "a stranger's words were markup").to_have_count(
        0
    )
    expect(figure.locator(".name").nth(1), "its name isn't as written").to_have_text(odd)
    expect(figure.locator(".why").first).to_have_text(f"over while {odd} has room")
    expect(figure.locator(".note")).to_have_text("<u>realm</u>")


@pytest.fixture
def fleet_out_of_balance(tmp_path: Path) -> Iterator[Served]:
    """Serve the map beside the fleet's node, its home machine over while every other has room."""
    kinds = fleet()
    named = {str(each["name"]): each["state"] == "ready" for each in kinds["machine"]}
    lent = [name for name, ready in named.items() if ready and name != "kestrel"]
    gone = tuple(name for name, ready in named.items() if not ready)
    loads = {name: (round(nth / 100, 2), nth % 3, nth % 4) for nth, name in enumerate(lent)}
    flags: list[Record] = [
        {"flag": "hot_while_cool", "hot": "kestrel", "cool": name} for name in lent
    ]
    told = reading({"kestrel": (1.1, 14, 60), **loads}, *flags, gone=gone)
    yield from serve_realm(tmp_path, {**kinds, "balance": [told]})


@pytest.mark.parametrize("size", [(1280, 800), PHONE_SIZE])
def test_a_fleets_balance_is_twelve_lines_and_the_rest_counted(
    browser: Browser, fleet_out_of_balance: Served, size: tuple[int, int]
) -> None:
    with visiting(browser, home(fleet_out_of_balance, "#balance"), size) as tab:
        page = tab.page
        tab.first(lambda page: says(page, "1 machine over its share"))
        row = balance_row(page)
        expect(row.locator(".loads .load"), "a fleet's figure isn't twelve lines").to_have_count(12)
        expect(row.locator(".why")).to_have_text(re.compile(r"^over while \d+ machines have room$"))
        expect(row.locator(".fact")).to_have_text(
            re.compile(r"^37 more machines, none past 36% · 1 machine takes no work · read at ")
        )
        read = page.evaluate(FIGURE)
        assert read["scrolls"] <= read["wide"], (
            f"a fleet's figure scrolls the page sideways: {read}"
        )
        assert read["red"] == ["over"], f"the alert ink is on {read['red']}"
        past = [
            each["name"]["words"] for each in read["loads"] if each["line"]["right"] > read["wide"]
        ]
        assert past == [], f"these machines' lines run off the page at {size}: {past}"


# How solid the strongest pixel of a listener's line is at the most, of 255: a feeding's
# is painted at four fifths.
FAINT = 150
# How solid the strongest pixel a line added to the canvas is, from 0 to 255, along the
# middle of the straight line between two marks: what is painted there now, less what was
# when this was first asked, so a dotted line is read apart from any it crosses.
ADDED = """([one, other]) => {
  const canvas = document.querySelector("#lines");
  const ground = canvas.getBoundingClientRect();
  const scale = canvas.width / ground.width;
  const pen = new OffscreenCanvas(canvas.width, canvas.height)
    .getContext("2d", { willReadFrequently: true });
  pen.drawImage(canvas, 0, 0);
  const now = pen.getImageData(0, 0, canvas.width, canvas.height).data;
  globalThis.first ??= now;
  const middle = (cell) => {
    const at = document.querySelector(`#cells [data-key="c:${cell}"] .cell`);
    const box = at.getBoundingClientRect();
    return [box.left + box.width / 2 - ground.left, box.top + box.height / 2 - ground.top];
  };
  const [[ax, ay], [bx, by]] = [middle(one), middle(other)];
  let added = 0;
  for (let along = 0.3; along <= 0.7; along += 0.001) {
    const x = Math.round((ax + (bx - ax) * along) * scale);
    const y = Math.round((ay + (by - ay) * along) * scale);
    for (const [left, down] of [[0, 0], [1, 0], [0, 1], [-1, 0], [0, -1]]) {
      const at = ((y + down) * canvas.width + x + left) * 4 + 3;
      added = Math.max(added, now[at] - globalThis.first[at]);
    }
  }
  return added;
}"""


def listens(node: StandIn, cell: str) -> None:
    """Tell the node that `cell` joined the network node.json's receptor speaks on."""
    node.tell("cell", changed=[{"key": f"cell:{cell}", "networks": ["outside.calls"]}])


def test_a_receptor_keeps_a_faint_line_to_each_cell_that_listens_which_a_feeding_brightens(
    page: Page, node: StandIn
) -> None:
    lines = page.locator("#lines")
    pair = [RECEPTOR, BUSIEST]
    expect(lines, "a receptor no cell listens to has a line").to_have_attribute(
        "data-strokes", str(LINES)
    )
    assert page.evaluate(ADDED, pair) == 0, "the canvas as first read differs from itself"
    listens(node, BUSIEST)
    expect(lines, "a cell that listens drew no line").to_have_attribute(
        "data-strokes", str(LINES + 1), timeout=SOON_MS
    )
    expect(mark(page, RECEPTOR), "the receptor didn't count who listens").to_have_attribute(
        "aria-label", "Calls, a receptor, talks with 1 cell"
    )
    faint = page.evaluate(ADDED, pair)
    assert 0 < faint < FAINT, f"a listener's line is painted as solid as {faint}, not faint"
    node.tell("fed", changed=[feeding(BUSIEST)])
    page.wait_for_function(f"(pair) => ({ADDED})(pair) > {faint}", arg=pair, timeout=SOON_MS)
    expect(lines, "a cell fed and listening has two lines").to_have_attribute(
        "data-strokes", str(LINES + 1)
    )
    node.tell("fed", gone=[f"fed:{RECEPTOR}~{BUSIEST}"])
    page.wait_for_function(f"(pair) => ({ADDED})(pair) === {faint}", arg=pair, timeout=SOON_MS)
    expect(lines, "the line went with the feeding").to_have_attribute(
        "data-strokes", str(LINES + 1)
    )


def test_a_receptors_lines_are_never_lit_as_talk_is(page: Page, node: StandIn) -> None:
    listens(node, BUSIEST)
    expect(page.locator("#lines"), "a cell that listens drew no line").to_have_attribute(
        "data-strokes", str(LINES + 1), timeout=SOON_MS
    )
    mark(page, RECEPTOR).hover()
    holds(page, RECEPTOR, "with the pointer on the receptor")
    assert page.evaluate(LIT) == 0, "a receptor's line is lit in the page's tint"
