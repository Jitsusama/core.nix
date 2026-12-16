"""The web-design skill's layout probe (skill/layout.js), held to its squeeze and folds.

Each case sets a small page at a desk's width and runs the probe on it as a
live page's test does (live_page.py's PAGE_CHECKS), reading the lines it
answers. The probe names things set side by side and squeezed under 256 px,
so a phone would take them one to a row. The first case is the miss that
made this test: on 1 December 2026 a guide's "On this page" row, a
wrapping flex list of links, was called squeezed at 250 px each, though
each link held its words on one line at its own width and nothing was
squeezed. A cell is squeezed when what it shows sits on more than one
line, stacked parts and a picture over its caption included, or when what
it holds is cut or spills wider than its box; text kept for a screen
reader alone is no part of it. That rule is pinned from both sides, and
at its edge. The last cases hold what it says of a fold: on 15 December
2026 it said a fold moved as it opened when the tall fold before it was
still closing, since a fold's own growing is in no list of motion a page
can read. So it reads a fold only once the page lies still, in a tab
given no frames as well, and a fold that widens or moves under the same
tall fold is still named. One still closing a second on is named for
that, and not for what it seemed to move. The
probe's path comes from WEB_SKILL, as the check running this sets it, and
its browser and tab from probe_browser.py, loaded as a plugin.
"""

import os
from pathlib import Path
from typing import TYPE_CHECKING

import pytest

if TYPE_CHECKING:
    from playwright.sync_api import Page

PROBE = (Path(os.environ["WEB_SKILL"]) / "layout.js").read_text()
ORIGIN = "http://layout.test/"
# The probe takes an element as a cell only when it holds 30 characters
# or more (layout.js, where it finds rows), so every case's cell holds more.
CELL_FLOOR = 30
# A link's words of 31 characters, as the guide's own, set at 14 px so the
# link stays under 256 px in any face the sandbox falls back to.
LINK = "Sign-In Only on the Night Fleet"
# Words enough to wrap in a cell 200 px wide.
WORDS = "A sandbox granted the cache fetched from it and reached nothing else at all."
# The probe's bar: cells narrower than this, side by side, may be squeezed.
SQUEEZE_BELOW = 256
SQUEEZED = f"squeezed under {SQUEEZE_BELOW} px"
# Which of its rules the line says fired.
CUT = "its words cut short"
WRAPS = "its words on more than one line"
# What the probe says of a fold whose opening moves or widens it.
MOVES = "widens or moves it"
# What it says of a fold it couldn't read, the page still moving a second on.
UNREAD = "the page still moves a second after"
# How tall, in px, a fold that's slow to close stands open.
TALL = 1200
# How far under its place the second fold stands the moment the first is
# shut: the first's whole height where it closes over time, and nothing
# where it shuts at once. Read with no wait, so a slow machine reads the same.
STILL_UNDER = (
    "(() => { const [first, second] = document.querySelectorAll('details');"
    " const rest = second.offsetTop; first.open = true; const open = second.offsetTop;"
    " first.open = false; return Math.min(open, second.offsetTop) - rest; })()"
)


def grid(columns: str, cells: str) -> str:
    """Give a grid of `columns` holding `cells`."""
    return f'<div style="display: grid; grid-template-columns: {columns}; gap: 16px">{cells}</div>'


def probed(tab: Page, body: str) -> list[str]:
    """Open `body` inside a page's main, and give what the probe answers.

    The page comes by a real navigation, as a live page does, so the probe
    reads it as published.
    """
    page = (
        "<!doctype html><head><style>body { margin: 0; font: 16px/1.5 sans-serif; }"
        " ul { list-style: none; margin: 0; padding: 0; }"
        # The kit's own rule for words kept for a screen reader (base.css).
        " .sr:not(:focus, :focus-within) { position: absolute; width: 1px; height: 1px;"
        " overflow: hidden; clip-path: inset(50%); white-space: nowrap; }</style></head>"
        f"<body><main>{body}</main></body>"
    )
    sent = "text/html; charset=utf-8"
    tab.route(ORIGIN, lambda route: route.fulfill(content_type=sent, body=page))
    tab.goto(ORIGIN)
    return list(tab.evaluate(PROBE))


def tab_widths(tab: Page, body: str, cells: str) -> list[float]:
    """Open `body` as `probed` does, and give the width of each element `cells` selects."""
    probed(tab, body)
    return list(tab.eval_on_selector_all(f"main {cells}", "all => all.map(e => e.offsetWidth)"))


def test_a_wrapping_row_of_links_each_on_one_line_is_not_squeezed(tab: Page) -> None:
    """Links set at their own width, each on one line, answer nothing.

    The guide's "On this page" row of 1 December 2026: a flex list that
    wraps, its links under 256 px because their words are.
    """
    links = "".join(f'<li><a href="#a{at}">{LINK}</a></li>' for at in range(3))
    row = f'<ul style="display: flex; flex-wrap: wrap; gap: 8px 24px; font-size: 14px">{links}</ul>'
    widths = tab_widths(tab, row, "li")
    assert all(width < SQUEEZE_BELOW for width in widths), widths
    assert [line for line in probed(tab, row) if SQUEEZED in line] == []


def test_the_same_row_of_links_is_named_once_its_words_wrap(tab: Page) -> None:
    """The first case's flex row is a row the probe measures.

    Its links held to 120 px, so their words wrap, are named: the first
    case passes because its links hold one line, not because the row
    went unread.
    """
    links = "".join(f'<li style="width: 120px"><a href="#a{at}">{LINK}</a></li>' for at in range(3))
    row = f'<ul style="display: flex; flex-wrap: wrap; gap: 8px 24px; font-size: 14px">{links}</ul>'
    found = [line for line in probed(tab, row) if SQUEEZED in line]
    assert len(found) == 1, found
    assert found[0].startswith("3 side by side at 120 px each"), found


# A link whose one line is four pieces of text: plain, bold, italic and code.
PIECES = "Sign-In <b>Only</b> on the <i>Night</i> <code>Fleet</code>"


def test_one_line_set_in_several_pieces_of_text_is_not_squeezed(tab: Page) -> None:
    """A link whose one line is several text boxes, bold and code among them, answers nothing."""
    links = "".join(f'<li><a href="#a">{PIECES}</a></li>' for _ in range(3))
    row = f'<ul style="display: flex; flex-wrap: wrap; gap: 8px 24px; font-size: 14px">{links}</ul>'
    widths = tab_widths(tab, row, "li")
    assert all(width < SQUEEZE_BELOW for width in widths), widths
    assert [line for line in probed(tab, row) if SQUEEZED in line] == []


def test_the_same_pieces_of_text_are_named_once_they_wrap(tab: Page) -> None:
    """The case above's row is a row the probe measures: held to 120 px, it is named."""
    links = "".join(f'<li style="width: 120px"><a href="#a">{PIECES}</a></li>' for _ in range(3))
    row = f'<ul style="display: flex; flex-wrap: wrap; gap: 8px 24px; font-size: 14px">{links}</ul>'
    found = [line for line in probed(tab, row) if SQUEEZED in line]
    assert len(found) == 1, found


def test_one_line_links_holding_words_for_a_screen_reader_are_not_squeezed(tab: Page) -> None:
    """Links each on one line, holding the kit's .sr words, answer nothing.

    The .sr words are cut to a pixel on purpose, so they are neither a
    spill nor a line of what the cell shows.
    """
    sr = '<span class="sr"> (opens the issue tracker in a new tab)</span>'
    links = "".join(f'<li><a href="#a{at}">{LINK}{sr}</a></li>' for at in range(3))
    row = f'<ul style="display: flex; flex-wrap: wrap; gap: 8px 24px; font-size: 14px">{links}</ul>'
    widths = tab_widths(tab, row, "li")
    assert all(width < SQUEEZE_BELOW for width in widths), widths
    assert [line for line in probed(tab, row) if SQUEEZED in line] == []


def test_words_set_as_their_wrappers_contents_are_still_read(tab: Page) -> None:
    """Wrapped words inside a box set as its contents are named.

    Such a box draws nothing of its own, so its empty box is not the .sr
    pixel, and the words it holds are read where they wrap. It cuts what
    overflows it, so only its being set as its contents keeps it from
    being taken for .sr.
    """
    wrapper = f'<span style="display: contents; overflow: hidden">{WORDS}</span>'
    cells = "".join(f"<p>{wrapper}</p>" for _ in range(3))
    found = [line for line in probed(tab, grid("repeat(3, 200px)", cells)) if SQUEEZED in line]
    assert len(found) == 1, found
    assert WRAPS in found[0], found
    fits = wrapper.replace(WORDS, f'<span style="font-size: 12px">{LINK}</span>')
    cells = "".join(f"<p>{fits}</p>" for _ in range(3))
    assert probed(tab, grid("repeat(3, 200px)", cells)) == []


def test_one_line_cells_with_a_picture_of_no_size_are_not_squeezed(tab: Page) -> None:
    """Cells of one line beside a picture drawn at no size, as a sheet of icons is, answer nothing.

    Drawn at a size, the picture sits under the words, and the cell is named.
    """
    words = f'<span style="font-size: 12px">{LINK}</span>'
    sheet = '<svg width="0" height="0" style="display: block"></svg>'
    cells = "".join(f"<div>{words}{sheet}</div>" for _ in range(3))
    assert probed(tab, grid("repeat(3, 200px)", cells)) == []
    drawn = cells.replace('width="0" height="0"', 'width="24" height="24"')
    found = [line for line in probed(tab, grid("repeat(3, 200px)", drawn)) if SQUEEZED in line]
    assert len(found) == 1, found


def test_one_line_cells_inside_a_card_that_clips_are_not_squeezed(tab: Page) -> None:
    """Cells of one line inside a part that clips its rounded corners answer nothing."""
    card = "overflow: hidden; border-radius: 8px"
    words = f'<span style="font-size: 12px">{LINK}</span>'
    cells = "".join(f'<div><div style="{card}">{words}</div></div>' for _ in range(3))
    assert probed(tab, grid("repeat(3, 200px)", cells)) == []


def test_words_drawn_out_of_a_box_of_no_size_are_still_read(tab: Page) -> None:
    """Wrapped words drawn from a box of no size that lets them show are named.

    Only a box that cuts what overflows it hides its words as .sr does.
    The same box holding one line that fits answers nothing, so the words
    are named for wrapping, not for leaving a box of no size.
    """
    holder = f'<div style="width: 0; height: 0"><div style="width: 200px">{WORDS}</div></div>'
    cells = "".join(f"<div>{holder}</div>" for _ in range(3))
    found = [line for line in probed(tab, grid("repeat(3, 200px)", cells)) if SQUEEZED in line]
    assert len(found) == 1, found
    fits = holder.replace(WORDS, f'<span style="font-size: 12px">{LINK}</span>')
    cells = "".join(f"<div>{fits}</div>" for _ in range(3))
    assert probed(tab, grid("repeat(3, 200px)", cells)) == []


def test_wrapped_words_set_visible_inside_a_hidden_part_are_read(tab: Page) -> None:
    """Wrapped words set visible inside a part set hidden are named.

    A reader sees them, so they are read by their own visibility, not
    their holder's.
    """
    shown = f'<div style="visibility: hidden"><p style="visibility: visible">{WORDS}</p></div>'
    cells = "".join(f"<div>{shown}</div>" for _ in range(3))
    found = [line for line in probed(tab, grid("repeat(3, 200px)", cells)) if SQUEEZED in line]
    assert len(found) == 1, found


def test_words_in_a_panel_shut_to_no_height_are_not_read(tab: Page) -> None:
    """Cells of one shown line over a panel shut to no height answer nothing.

    The panel cuts its wrapped words and its picture away, though it is as
    wide as its cell, so they are no lines of what the cell shows; the
    words are set in a part of their own, so the panel is read as the
    words' holder's holder.
    """
    picture = '<svg width="16" height="16" style="display: block"></svg>'
    panel = f'<div style="height: 0; overflow: hidden"><span>{WORDS}</span>{picture}</div>'
    card = f'<p style="margin: 0; font-size: 12px">{LINK}</p>{panel}'
    cells = "".join(f"<div>{card}</div>" for _ in range(3))
    assert probed(tab, grid("repeat(3, 200px)", cells)) == []


def test_one_line_links_over_a_hidden_tip_are_not_squeezed(tab: Page) -> None:
    """Links each on one line, over a tip set hidden until hover, answer nothing.

    The tip isn't drawn, so it is neither a later line nor a spill.
    """
    tip = f'<span style="display: block; width: 120px; visibility: hidden">{WORDS}</span>'
    links = "".join(f'<li><a href="#a{at}">{LINK}</a>{tip}</li>' for at in range(3))
    row = f'<ul style="display: flex; flex-wrap: wrap; gap: 8px 24px; font-size: 14px">{links}</ul>'
    assert [line for line in probed(tab, row) if SQUEEZED in line] == []
    shown = row.replace("visibility: hidden", "visibility: visible")
    assert len([line for line in probed(tab, shown) if SQUEEZED in line]) == 1


def test_one_line_links_over_a_hidden_tip_wider_than_them_are_not_squeezed(tab: Page) -> None:
    """Links each on one line, over a hidden tip set out of the flow and wider, answer nothing.

    The tip widens what its link holds, but isn't drawn, so it spills
    nothing; set visible, its words are drawn past the link's edge and spill.
    """
    tip = (
        '<span style="position: absolute; left: 0; white-space: nowrap; visibility: hidden">'
        f"{WORDS}</span>"
    )
    links = "".join(
        f'<li style="position: relative"><a href="#a{at}">{LINK}</a>{tip}</li>' for at in range(3)
    )
    row = f'<ul style="display: flex; flex-wrap: wrap; gap: 8px 24px; font-size: 14px">{links}</ul>'
    assert [line for line in probed(tab, row) if SQUEEZED in line] == []
    shown = row.replace("visibility: hidden", "visibility: visible")
    assert len([line for line in probed(tab, shown) if SQUEEZED in line]) == 1


def test_one_line_links_led_by_a_drawing_with_labels_of_its_own_are_not_squeezed(
    tab: Page,
) -> None:
    """Links each on one line, led by a drawing with a label and a drawing below, answer nothing.

    A drawing is one line of what its cell shows, whatever it draws
    inside, so neither its label nor the drawing inside it is a line.
    """
    inner = '<svg y="60" width="16" height="16"></svg>'
    icon = f'<svg width="16" height="16" overflow="visible"><text y="60">Night</text>{inner}</svg>'
    links = "".join(f'<li><a href="#a{at}">{icon}{LINK}</a></li>' for at in range(3))
    row = f'<ul style="display: flex; flex-wrap: wrap; gap: 8px 24px; font-size: 14px">{links}</ul>'
    widths = tab_widths(tab, row, "li")
    assert all(width < SQUEEZE_BELOW for width in widths), widths
    assert [line for line in probed(tab, row) if SQUEEZED in line] == []


@pytest.mark.parametrize("alignment", ["top", "baseline"])
def test_one_line_links_beside_a_tall_icon_are_not_squeezed(tab: Page, alignment: str) -> None:
    """Links each on one line, led by an icon taller than the line, answer nothing.

    Set top-aligned, the icon's middle sits below the words' foot, but it
    starts where they do; set on the baseline, it starts far above them,
    but the words' middle sits above its foot. Either way it is on their
    line, not one of its own.
    """
    icon = f'<svg width="16" height="40" style="vertical-align: {alignment}"></svg>'
    links = "".join(f'<li><a href="#a{at}">{icon}{LINK}</a></li>' for at in range(3))
    row = f'<ul style="display: flex; flex-wrap: wrap; gap: 8px 24px; font-size: 14px">{links}</ul>'
    widths = tab_widths(tab, row, "li")
    assert all(width < SQUEEZE_BELOW for width in widths), widths
    assert [line for line in probed(tab, row) if SQUEEZED in line] == []


def test_narrow_cells_holding_two_parts_stacked_are_squeezed(tab: Page) -> None:
    """Cells each holding a one-line name over a one-line note are named.

    Each cell holds 34 characters, past the probe's floor, set at 14 px so
    each part stays on one line at 200 px; the case checks each part holds
    one line, so only the stacking can name it.
    """
    parts = "<p>Night fleet</p><p>Reached the cache alone</p>"
    count = 3
    cells = "".join(f'<div style="font-size: 14px">{parts}</div>' for _ in range(count))
    row = grid("repeat(3, 200px)", cells)
    assert len("Night fleet" + "Reached the cache alone") > CELL_FLOOR
    found = [line for line in probed(tab, row) if SQUEEZED in line]
    heights = list(tab.eval_on_selector_all("main p", "all => all.map(e => e.offsetHeight)"))
    assert len(heights) == 2 * count, heights
    assert all(height <= 14 * 1.5 + 1 for height in heights), heights
    assert len(found) == 1, found


def test_a_narrow_picture_over_a_one_line_caption_is_squeezed(tab: Page) -> None:
    """Cards of a picture over a one-line caption, 240 px wide, are named.

    A picture is a line of what a cell shows, so a card is a column, as
    craft.md calls one under 256 px.
    """
    picture = '<svg width="200" height="80" style="display: block"></svg>'
    card = f'{picture}<p style="margin: 0; font-size: 12px">{LINK}</p>'
    cells = "".join(f"<div>{card}</div>" for _ in range(2))
    row = grid("repeat(2, 240px)", cells)
    found = [line for line in probed(tab, row) if SQUEEZED in line]
    heights = list(tab.eval_on_selector_all("main p", "all => all.map(e => e.offsetHeight)"))
    assert all(height <= 12 * 1.5 + 1 for height in heights), heights
    assert len(found) == 1, found


def test_narrow_cells_cut_to_one_line_are_squeezed(tab: Page) -> None:
    """Cells whose words are cut short by an ellipsis, on one line, are named."""
    cut = "white-space: nowrap; overflow: hidden; text-overflow: ellipsis"
    cells = "".join(f'<p style="{cut}">{WORDS}</p>' for _ in range(3))
    row = grid("repeat(3, 200px)", cells)
    found = [line for line in probed(tab, row) if SQUEEZED in line]
    assert len(found) == 1, found


def test_narrow_cells_holding_a_part_cut_to_one_line_are_squeezed(tab: Page) -> None:
    """Cells that fit, holding a part as wide as them cut short by an ellipsis, are named.

    The part cuts its words at the cell's own edge, so the words run past
    the cell too; the line names the cut, which it reads first.
    """
    cut = "display: block; white-space: nowrap; overflow: hidden; text-overflow: ellipsis"
    cells = "".join(f'<div><span style="{cut}">{WORDS}</span></div>' for _ in range(3))
    row = grid("repeat(3, 200px)", cells)
    found = [line for line in probed(tab, row) if SQUEEZED in line]
    assert len(found) == 1, found
    assert CUT in found[0], found


def test_narrow_cells_whose_lines_are_set_tight_are_squeezed(tab: Page) -> None:
    """Wrapped words with lines closer than their text's height are named.

    At a line height of 0.75 each line's box starts above the foot of the
    one before it, so a rule reading a box's top alone would call them one
    line; the probe reads each box's middle. The words take two lines, so
    no third line, clear of the first, can name them.
    """
    two = "Reached the cache and nothing else"
    tight = "margin: 0; font-size: 16px; line-height: 0.75"
    cells = "".join(f'<p style="{tight}">{two}</p>' for _ in range(3))
    row = grid("repeat(3, 200px)", cells)
    found = [line for line in probed(tab, row) if SQUEEZED in line]
    heights = list(tab.eval_on_selector_all("main p", "all => all.map(e => e.offsetHeight)"))
    assert all(16 * 0.75 + 1 < height <= 16 * 0.75 * 2 + 1 for height in heights), heights
    assert len(found) == 1, found


def test_narrow_cells_holding_a_part_cut_inside_them_are_squeezed(tab: Page) -> None:
    """Cells holding a part cut short by an ellipsis well inside the cell are named.

    The cut words end inside the cell's own edges, past the part's, so
    only reading the part that cuts names them.
    """
    cut = "display: block; width: 100px; white-space: nowrap; overflow: hidden"
    part = f'<span style="{cut}; text-overflow: ellipsis; font-size: 12px">{LINK}</span>'
    cells = "".join(f"<div>{part}</div>" for _ in range(3))
    row = grid("repeat(3, 200px)", cells)
    found = [line for line in probed(tab, row) if SQUEEZED in line]
    ends = tab.evaluate(
        """() => [...document.querySelectorAll("main span")].every((part) => {
            const words = document.createRange();
            words.selectNodeContents(part);
            const cell = part.parentElement.getBoundingClientRect();
            return words.getBoundingClientRect().right < cell.right;
        })""",
    )
    assert ends, "the cut words run past the cell, so the case can't tell a cut from a spill"
    assert len(found) == 1, found
    assert CUT in found[0], found


def test_one_line_links_holding_words_set_off_the_screen_are_not_squeezed(tab: Page) -> None:
    """Links each on one line, holding words set off the screen for a reader, answer nothing."""
    flow = "display: flex; flex-wrap: wrap; gap: 8px 24px; font-size: 14px"
    for side in ("left", "top"):
        away = f'<span style="position: absolute; {side}: -9999px">opens in a new tab</span>'
        links = "".join(f'<li><a href="#a{at}">{LINK}{away}</a></li>' for at in range(3))
        row = f'<ul style="{flow}">{links}</ul>'
        assert [line for line in probed(tab, row) if SQUEEZED in line] == [], side


def test_words_in_a_closed_fold_are_not_read(tab: Page) -> None:
    """Cells showing one line over a fold kept closed or hidden until found answer nothing.

    A closed fold shows only its name; opened, its words wrap under the
    name, and the cell is named.
    """
    fold = f'<details><summary style="font-size: 12px">{LINK}</summary>{WORDS}</details>'
    cells = "".join(f"<div>{fold}</div>" for _ in range(3))
    assert probed(tab, grid("repeat(3, 200px)", cells)) == []
    opened = cells.replace("<details>", "<details open>")
    found = [line for line in probed(tab, grid("repeat(3, 200px)", opened)) if SQUEEZED in line]
    assert len(found) == 1, found
    found_later = f'<div hidden="until-found">{WORDS}</div>'
    until = f'<p style="margin: 0; font-size: 12px">{LINK}</p>{found_later}'
    cells = "".join(f"<div>{until}</div>" for _ in range(3))
    assert probed(tab, grid("repeat(3, 200px)", cells)) == []
    unhidden = cells.replace(' hidden="until-found"', "")
    shown = [line for line in probed(tab, grid("repeat(3, 200px)", unhidden)) if SQUEEZED in line]
    assert len(shown) == 1, shown


def test_a_fold_closed_inside_a_closed_fold_shows_nothing(tab: Page) -> None:
    """Cells showing one line over a closed fold holding another answer nothing.

    The inner fold's name is inside the outer fold, so it isn't shown,
    however many lines it would take.
    """
    inner = f"<details><summary>{WORDS}</summary>{WORDS}</details>"
    fold = f'<details><summary style="font-size: 12px">{LINK}</summary>{inner}</details>'
    cells = "".join(f"<div>{fold}</div>" for _ in range(3))
    assert probed(tab, grid("repeat(3, 200px)", cells)) == []


def test_words_set_hidden_but_shown_by_the_page_are_read(tab: Page) -> None:
    """Wrapped words in a part set hidden that the page's own rule shows are named."""
    shown = f'<div hidden style="display: block">{WORDS}</div>'
    cells = "".join(f"<div>{shown}</div>" for _ in range(3))
    found = [line for line in probed(tab, grid("repeat(3, 200px)", cells)) if SQUEEZED in line]
    assert len(found) == 1, found


def test_narrow_cells_whose_words_wrap_are_squeezed(tab: Page) -> None:
    """Cells 200 px wide whose words take several lines are named as squeezed."""
    cells = "".join(f"<p>{WORDS}</p>" for _ in range(3))
    row = grid("repeat(3, 200px)", cells)
    found = [line for line in probed(tab, row) if SQUEEZED in line]
    assert len(found) == 1, found
    assert found[0].startswith("3 side by side at 200 px each"), found


def test_a_row_with_one_cell_that_wraps_is_squeezed(tab: Page) -> None:
    """One cell whose words wrap is enough, though the other holds one line.

    The wrapping cell comes second, and the answer quotes it. The first
    holds the link's words on one line, set at 12 px, and neither has a
    margin, so both start level and are read as one row.
    """
    cells = f'<p style="margin: 0; font-size: 12px">{LINK}</p><p style="margin: 0">{WORDS}</p>'
    row = grid("repeat(2, 240px)", cells)
    found = [line for line in probed(tab, row) if SQUEEZED in line]
    assert len(found) == 1, found
    assert found[0].startswith("2 side by side at 240 px each"), found
    assert WORDS[:20] in found[0], found


def test_the_bar_holds_at_its_edge(tab: Page) -> None:
    """Cells 255 px wide whose words wrap are named; at 256 px the probe answers nothing."""
    cells = "".join(f"<p>{WORDS}</p>" for _ in range(3))
    under = grid(f"repeat(3, {SQUEEZE_BELOW - 1}px)", cells)
    found = [line for line in probed(tab, under) if SQUEEZED in line]
    assert len(found) == 1, found
    assert probed(tab, grid(f"repeat(3, {SQUEEZE_BELOW}px)", cells)) == []


def test_wide_cells_whose_words_wrap_are_not_squeezed(tab: Page) -> None:
    """Cells 300 px wide answer nothing, however many lines their words take."""
    cells = "".join(f"<p>{WORDS} {WORDS}</p>" for _ in range(3))
    row = grid("repeat(3, 300px)", cells)
    assert probed(tab, row) == []


def slow_to_close(close: int) -> str:
    """Give the style of folds that open at once and take `close` ms to shut.

    They shut at an even pace, so the fold after one is still on its way
    up many frames on.
    """
    shuts = f"block-size {close}ms linear, content-visibility {close}ms allow-discrete"
    return (
        "<style>details::details-content { block-size: 0; overflow: clip;"
        f" transition: {shuts}; }}"
        f" details[open]::details-content {{ block-size: {TALL}px; transition: none; }}</style>"
    )


def fold(name: str, mark: str = "") -> str:
    """Give a closed fold called `name`, holding words, with `mark` as its attributes."""
    return f"<details {mark}><summary>{name}</summary><p>{WORDS}</p></details>"


def under_a_tall_fold(second: str) -> str:
    """Give a tall fold, the fold `second` after it, and words after both."""
    return f"{fold('A tall fold')}{second}<p>{WORDS}</p>"


@pytest.mark.parametrize("held", ["{}", '<div style="block-size: 4000px">{}</div>'])
def test_a_fold_after_one_still_closing_is_not_said_to_move(tab: Page, held: str) -> None:
    """A fold under a tall fold that closes slowly answers nothing.

    The probe opens and closes the first, then reads where the second
    stands. Read before the first has shut, the second is still rising
    and would be taken to move as it opens. Held in a box of a set
    height, the page's own part never changes and the folds alone show
    the first one closing.
    """
    folds = under_a_tall_fold(fold("The fold after it"))
    found = probed(tab, slow_to_close(600) + held.format(folds))
    assert found == [], found
    # The case holds nothing unless this browser does close the fold over time.
    under = tab.evaluate(STILL_UNDER)
    assert under > TALL / 2, f"the tall fold shut at once, the next {under} px under its place"


@pytest.mark.parametrize("opened", ["inline-size: 80%", "margin-block-start: -40px"])
def test_a_fold_that_widens_or_moves_as_it_opens_is_named(tab: Page, opened: str) -> None:
    """A fold that opens wider, or higher, than it stood closed is named after the same wait.

    It stands under the tall fold of the case before, so it is read once
    that one has shut: the wait quiets a fold that only rose, and no other.
    """
    odd = f"<style>.odd {{ inline-size: 40%; }} .odd[open] {{ {opened}; }}</style>"
    folds = under_a_tall_fold(fold("The odd fold", 'class="odd"'))
    found = probed(tab, slow_to_close(600) + odd + folds)
    assert len(found) == 1, found
    assert MOVES in found[0], found
    assert "The odd fold" in found[0], found


def test_a_fold_is_read_in_a_tab_given_no_frames(tab: Page) -> None:
    """A tab that isn't drawn is given no frames, and the wait for the page to lie still ends."""
    never = "<script>window.requestAnimationFrame = () => 0;</script>"
    folds = under_a_tall_fold(fold("The fold after it"))
    assert probed(tab, never + slow_to_close(600) + folds) == []


def test_a_fold_still_closing_a_second_on_is_named_for_that(tab: Page) -> None:
    """A fold that takes longer than a second to shut is said to be unread, not to move.

    The wait has an end. Past it the boxes say nothing true, so the probe
    names the fold for the wait and never for what it seemed to move.
    """
    folds = under_a_tall_fold(fold("The fold after it"))
    found = probed(tab, slow_to_close(1200) + folds)
    assert found, "nothing was said of a fold still closing a second on"
    assert all(UNREAD in line for line in found), found
    assert "A tall fold" in found[0], found
