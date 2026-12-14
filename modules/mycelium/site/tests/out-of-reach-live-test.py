"""A cell out of reach is told from every other, in a mark, in words and in where it stands.

The page built by Nix, live in headless Chromium beside a stand-in node, as
map-reads-live-test.py reads it, on node.json's small realm, told as each case starts that
osprey no longer answers: its three sessions stand `unreachable`, as the node says a cell
whose machine no link reaches, with since when and, of the one that had parked, that it had.
The records come through the real server and the node's feed as home.nix declares it, so
what the page says of since when is what that feed passes.

Held here, measured as the browser drew it and never by a class: that the mark of a cell out
of reach differs in its pixels from the mark of a cell at work, of one that waits, of one
that talks with no one and of an ended maker, each drawn at its own place and size, at a
desk and at a phone's smallest, in both looks; that its ring is cut in two; that it wears the
soft ink and its machine's row the alert's, never both; that it keeps its place and its tie;
that it says "out of reach" under its name, to a screen reader and once opened, with since
when, never that it waits or is parked; and that the outline lists it in a group of its own,
first of the groups, each cell of the realm counted once.
"""

import base64
import math
import re
from typing import TYPE_CHECKING

import pytest
from map_live import (
    DESK_SIZE,
    MARKS,
    PHONE_SIZE,
    SOON_MS,
    Record,
    at_rest,
    foot,
    home,
    mark,
    placed,
    said_now,
    visiting,
)
from playwright.sync_api import Browser, Locator, Page, expect

if TYPE_CHECKING:
    from live_page import Served
    from playwright.sync_api import FloatRect
    from stand_in_daemon import StandIn

# node.json's realm: the three sessions on osprey, one that talks and waited, one that was
# stuck, and one that talks with no one and had parked; and of kestrel's, one at work and
# one that waits, each an end of a pair.
FAR = ("GULL01", "HERON1", "HERON2")
TALKS, PARKED = "GULL01", "HERON2"
AT_WORK, WAITS = "SKIFF1", "TERN03"
# Two that come with the change: a cell that talks with no one, and one a maker that has
# ended made, so the map draws a faint mark and a husk to tell the new mark from.
ALONE, MADE, ENDED = "WREN01", "WREN02", "ENDED1"
# How many sessions the realm then holds, and how many marks the map draws of it.
SESSIONS = 9
DRAWN = MARKS + 3
# How far apart two colours are before a pixel counts as drawn otherwise, of 255 a channel.
APART = 40
# How many pixels of a mark's own box must be drawn otherwise for it to be told from
# another at a glance, at a phone's smallest mark, a ring 3 px across, as at a desk.
TOLD_BY = 4

# A picture's pixels, read back in the page: its width, its height and each pixel's four
# channels. The picture is one Playwright took of the page as drawn, handed back as base64.
PIXELS = """async (said) => {
  const bytes = Uint8Array.from(atob(said), (each) => each.charCodeAt(0));
  const bitmap = await createImageBitmap(new Blob([bytes], { type: "image/png" }));
  const board = new OffscreenCanvas(bitmap.width, bitmap.height);
  const pen = board.getContext("2d");
  pen.drawImage(bitmap, 0, 0);
  const [wide, tall] = [bitmap.width, bitmap.height];
  return [wide, tall, [...pen.getImageData(0, 0, wide, tall).data]];
}"""

# The map as its marks alone: the lines and the names hidden, so a mark's box holds its ink.
MARKS_ALONE = """() => {
  for (const each of document.querySelectorAll("#lines, #names")) {
    each.style.visibility = "hidden";
  }
}"""

# The colour a role is drawn in, as the browser resolves it.
ROLE = """(role) => {
  const probe = document.createElement("i");
  probe.style.color = `var(--${role})`;
  document.body.append(probe);
  const ink = getComputedStyle(probe).color;
  probe.remove();
  return ink;
}"""

type Picture = tuple[int, int, list[int]]


def far_now(node: StandIn) -> None:
    """Tell the node that osprey no longer answers, and of two cells to tell its marks from."""
    since = said_now()
    node.tell("machine", changed=[{"key": "machine:osprey", "state": "unreachable"}])
    for cell in FAR:
        change: Record = {"key": f"cell:{cell}", "standing": "unreachable"}
        change["unreachable_since"] = since
        if cell == PARKED:
            change["parked"] = True
        node.tell("cell", changed=[change])
    made: Record = {"started_by": ENDED, "started_by_from": "book"}
    for cell, more in ((ALONE, {}), (MADE, made)):
        came: Record = {"key": f"cell:{cell}", "name": cell, "type": "session"}
        came.update(machine="kestrel", title=f"Trim {cell}", standing="quiet", **more)
        node.tell("cell", changed=[came])


def shape(page: Page, cell: str) -> Locator:
    """Find the shape of `cell`'s mark on the map: the mark itself, less its rings."""
    return mark(page, cell).locator(".cell")


def far_drawn(page: Page) -> None:
    """Wait until the map has drawn the realm as far_now tells it, and show its marks alone."""
    at_rest(page, DRAWN)
    expect(mark(page, TALKS), "the map never heard that osprey is out of reach").to_have_attribute(
        "aria-label", re.compile("out of reach"), timeout=SOON_MS
    )
    at_rest(page, DRAWN)
    page.mouse.move(0, 0)
    page.evaluate(MARKS_ALONE)


def box_of(of: Locator, room: int = 3) -> FloatRect:
    """Give the box of `of` on the page, whole px, with `room` px round it."""
    box = of.bounding_box()
    assert box is not None, "nothing is drawn to take a picture of"
    return {
        "x": math.floor(box["x"]) - room,
        "y": math.floor(box["y"]) - room,
        "width": math.ceil(box["width"]) + 2 * room + 1,
        "height": math.ceil(box["height"]) + 2 * room + 1,
    }


def pictured(page: Page, clip: FloatRect) -> Picture:
    """Give the pixels the browser drew in `clip`."""
    shot = page.screenshot(clip=clip)
    wide, tall, data = page.evaluate(PIXELS, base64.b64encode(shot).decode())
    return wide, tall, data


def unlike(one: Picture, other: Picture) -> int:
    """Count the pixels two pictures of one box draw otherwise."""
    assert one[:2] == other[:2], f"two pictures of one box differ in size: {one[:2]}, {other[:2]}"
    return sum(
        max(abs(one[2][at + channel] - other[2][at + channel]) for channel in range(3)) > APART
        for at in range(0, len(one[2]), 4)
    )


def drawn_as(page: Page, of: Locator, other: Locator, clip: FloatRect) -> Picture:
    """Give the pixels of `clip` with the shape `of` drawn as `other`'s mark is, then put back.

    The two marks differ in place and size, so one is drawn as the other where it stands:
    what then differs between the two pictures is how each is drawn, and nothing else.
    """
    was = of.get_attribute("class")
    said = of.get_attribute("pathLength")
    of.evaluate(
        "(shape, drawn) => { shape.setAttribute('class', drawn); "
        "shape.removeAttribute('pathLength'); }",
        other.get_attribute("class"),
    )
    picture = pictured(page, clip)
    of.evaluate(
        "(shape, [was, said]) => { shape.setAttribute('class', was); "
        "if (said !== null) { shape.setAttribute('pathLength', said); } }",
        [was, said],
    )
    return picture


# How many arcs the ring of a cell out of reach is drawn in: it is cut twice, on one slant.
CUT_IN = 2
# How many steps round a ring it is read at, and how many in a row with no ink make a cut:
# a sixth of a right angle, so a pixel the ring's edge leaves pale is no cut.
TURNS = 120
CUT = 5


def arcs(picture: Picture, ground: Picture) -> int:
    """Count the arcs of the ring a picture draws: one for a whole ring, two for one cut twice.

    The ring is read round the middle of its own ink, at the ink's own radius and a px
    either side of it, since a ring a px and a half wide falls on two rows of pixels.
    """
    wide, _, data = picture
    inked = {
        (at // 4 % wide, at // 4 // wide)
        for at in range(0, len(data), 4)
        if max(abs(data[at + ch] - ground[2][at + ch]) for ch in range(3)) > APART
    }
    assert inked, "the mark drew no ink"
    middle = (sum(x for x, _ in inked) / len(inked), sum(y for _, y in inked) / len(inked))
    radius = sum(math.hypot(x - middle[0], y - middle[1]) for x, y in inked) / len(inked)
    on = []
    for step in range(TURNS):
        turn = 2 * math.pi * step / TURNS
        at = [
            (round(middle[0] + out * math.cos(turn)), round(middle[1] + out * math.sin(turn)))
            for out in (radius - 1, radius, radius + 1)
        ]
        on.append(any(each in inked for each in at))
    # Each cut is a run of steps with no ink; read from a step that has some, so no run is
    # parted by where the reading starts.
    start = on.index(True)
    turned = on[start:] + on[:start]
    cuts = sum(
        1
        for step in range(TURNS)
        if not turned[step] and turned[step - 1] and not any(turned[step : step + CUT])
    )
    return max(1, cuts)


@pytest.mark.parametrize("look", ["dark", "light"])
@pytest.mark.parametrize("size", [DESK_SIZE, PHONE_SIZE], ids=["desk", "phone"])
def test_its_mark_is_drawn_unlike_every_other_at_a_desk_and_at_a_phones_smallest(
    browser: Browser, served: Served, node: StandIn, size: tuple[int, int], look: str
) -> None:
    with visiting(browser, home(served), size, look) as tab:
        page = tab.page
        at_rest(page)
        far_now(node)
        far_drawn(page)
        others = {
            "a cell at work": shape(page, AT_WORK),
            "a cell that waits": shape(page, WAITS),
            "a cell that talks with no one": shape(page, ALONE),
            "a maker that has ended": shape(page, ENDED),
        }
        # One that talks, and the smallest mark the map draws: one that talks with no one.
        for cell in (TALKS, PARKED):
            own = shape(page, cell)
            clip = box_of(own)
            drawn = pictured(page, clip)
            for what, other in others.items():
                differs = unlike(drawn, drawn_as(page, own, other, clip))
                assert differs >= TOLD_BY, (
                    f"{cell}, out of reach, is drawn as {what} is but for {differs} px, "
                    f"at {size[0]} px in the {look} look"
                )


def test_its_ring_is_cut_in_two_in_the_soft_ink_and_never_the_alerts(
    browser: Browser, served: Served, node: StandIn
) -> None:
    with visiting(browser, home(served)) as tab:
        page = tab.page
        at_rest(page)
        far_now(node)
        far_drawn(page)
        own = shape(page, TALKS)
        # Drawn large, so a cut is many px wide, as a view gone closer draws it.
        own.evaluate("(shape) => shape.setAttribute('r', '12')")
        clip = box_of(own)
        drawn = pictured(page, clip)
        own.evaluate("(shape) => { shape.style.visibility = 'hidden'; }")
        ground = pictured(page, clip)
        own.evaluate("(shape) => { shape.style.visibility = ''; }")
        assert arcs(drawn, ground) == CUT_IN, f"its ring is drawn in {arcs(drawn, ground)} arcs"
        ink = own.evaluate("(shape) => getComputedStyle(shape).stroke")
        assert ink == page.evaluate(ROLE, "muted"), f"its ring is drawn in {ink}, not the soft ink"
        assert ink != page.evaluate(ROLE, "alert"), "a cell out of reach wears the alert's ink"


def test_it_keeps_its_place_and_its_tie_and_says_out_of_reach_under_its_name(
    page: Page, node: StandIn
) -> None:
    before = placed(page)
    lines = page.locator("#lines").get_attribute("data-strokes")
    far_now(node)
    at_rest(page, DRAWN)
    expect(mark(page, TALKS), "a screen reader hears no cell out of reach").to_have_attribute(
        "aria-label", "Paint The Hull, out of reach, talks with 1 cell", timeout=SOON_MS
    )
    after = placed(page)
    moved = {cell: (before[cell], after[cell]) for cell in before if after[cell] != before[cell]}
    assert moved == {}, f"marks moved as osprey went out of reach: {moved}"
    # The one line more is the making of the cell that came with the change.
    expect(page.locator("#lines"), "a tie went with its cell's machine").to_have_attribute(
        "data-strokes", str(int(lines or "0") + 1), timeout=SOON_MS
    )
    mark(page, TALKS).hover()
    under = page.locator("#names text.sub")
    expect(under, "under its name it isn't said out of reach").to_have_text(
        "talks with 1 cell \u00b7 out of reach", timeout=SOON_MS
    )
    expect(foot(page), "the foot dropped a cell, or counted one twice").to_contain_text(
        f"{SESSIONS} cells"
    )


@pytest.mark.parametrize(
    ("cell", "ends"),
    [(TALKS, r"^out of reach since \d\d:\d\d$"), (PARKED, r"\d\d:\d\d; it had parked$")],
)
def test_opened_it_says_out_of_reach_and_since_when_as_the_feed_passes_it(
    page: Page, node: StandIn, cell: str, ends: str
) -> None:
    far_now(node)
    at_rest(page, DRAWN)
    expect(mark(page, cell), "the map never heard it is out of reach").to_have_attribute(
        "aria-label", re.compile("out of reach"), timeout=SOON_MS
    )
    mark(page, cell).click()
    stands = page.locator("#opened .fact.stands")
    expect(stands, "an opened cell out of reach doesn't say since when").to_have_text(
        re.compile(ends), timeout=SOON_MS
    )
    expect(stands, "it doesn't say it is out of reach").to_have_text(re.compile("^out of reach"))
    said = page.locator("#opened").inner_text()
    for wrong in ("waiting", "parked, its place kept"):
        assert wrong not in said, f'an opened cell out of reach says "{wrong}": {said}'
    expect(page.locator("#opened .ask"), "it asks something of him").to_have_count(0)


def test_the_outline_lists_it_in_a_group_of_its_own_and_counts_every_cell_once(
    page: Page, node: StandIn
) -> None:
    far_now(node)
    at_rest(page, DRAWN)
    page.keyboard.press(".")
    rows = page.locator("#outline > [role=treeitem]")
    group = page.locator('#outline [role=treeitem][data-id="f:unreached"]')
    expect(group, "the outline holds no group of the cells out of reach").to_have_count(
        1, timeout=SOON_MS
    )
    said = {
        each.get_attribute("data-id") or "": (
            each.locator(":scope > .line > .name").text_content() or "",
            each.locator(":scope > .line > .says").text_content() or "",
        )
        for each in rows.all()
    }
    folds = [name for name in said if name.startswith("f:")]
    assert folds[0] == "f:unreached", f"the groups stand in the order {folds}"
    assert said["f:unreached"] == ("Out of reach", "3 cells"), said["f:unreached"]
    assert "f:dormant" not in said, f"a cell out of reach is listed as parked: {said}"
    assert said["m:osprey"][1].startswith("3 cells; unreachable"), said["m:osprey"]
    # Every session is in one group or needs him: the receptors' group counts none of them.
    counted = sum(int(said[name][1].split()[0]) for name in folds if name != "f:receptor")
    needing = sum(1 for name in said if name.startswith("c:"))
    assert counted + needing == SESSIONS, f"{counted} in groups and {needing} that need him"
    # Each of its cells is a mark on its line, drawn unlike a waiting cell's there.
    marks = group.locator(".cells a")
    expect(marks, "its line draws no mark for each of its cells").to_have_count(len(FAR))
    waits = page.locator('#outline [data-id="f:quiet"] .cells a').first
    own = pictured(page, box_of(marks.first, 0))
    other = pictured(page, box_of(waits, 0))
    assert unlike(own, other) >= TOLD_BY, f"on a group's line it differs by {unlike(own, other)} px"
    # Its machine's row wears the alert's ink, and the cell's own mark none of it.
    alert = page.evaluate(ROLE, "alert")
    machine = page.locator('#outline [data-id="m:osprey"] > .line .mk')
    assert machine.evaluate("(mk) => getComputedStyle(mk).stroke") == alert, "its machine's mark"
    group.locator(".line .name").click()
    cell = page.locator(f'#outline [data-id="c:{TALKS}"] > .line')
    expect(cell, "its group opened to no row of it").to_be_visible(timeout=SOON_MS)
    ring = cell.locator(".mk .cell").evaluate("(shape) => getComputedStyle(shape).stroke")
    assert ring != alert, "its row's mark wears the alert's ink too"
    assert ring == page.evaluate(ROLE, "muted"), f"its row's mark is drawn in {ring}"
    heard = cell.locator(".says").text_content()
    assert heard == "out of reach", f'a screen reader hears "{heard}" of its row'
