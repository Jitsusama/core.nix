"""The web-design skill's layout probe (skill/layout.js), held to its squeeze in Chromium.

Each case sets a small page at a desk's width and runs the probe on it as a
live page's test does (live_page.py's PAGE_CHECKS), reading the lines it
answers. The probe names things set side by side and squeezed under 256 px,
so a phone would take them one to a row. The first case is the miss that
made this test: on 1 December 2026 a guide's "On this page" row, a
wrapping flex list of links, was called squeezed at 250 px each, though
each link held its words on one line at its own width and nothing was
squeezed. A cell is squeezed when its text sits on more than one line,
stacked parts included, or when what it holds is cut or spills wider
than its box; that rule is pinned from both sides, and at its edge. The
probe's path comes from WEB_SKILL, as the check running this sets it, and
its browser and tab from probe_browser.py, loaded as a plugin.
"""

import os
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from playwright.sync_api import Page

PROBE = (Path(os.environ["WEB_SKILL"]) / "layout.js").read_text()
ORIGIN = "http://layout.test/"
# A link's words of 31 characters, as the guide's own, set at 14 px so the
# link stays under 256 px in any face the sandbox falls back to.
LINK = "Sign-In Only on the Night Fleet"
# Words enough to wrap in a cell 200 px wide.
WORDS = "A sandbox granted the cache fetched from it and reached nothing else at all."
# The probe's bar: cells narrower than this, side by side, may be squeezed.
SQUEEZE_BELOW = 256
SQUEEZED = f"squeezed under {SQUEEZE_BELOW} px"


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
        " ul { list-style: none; margin: 0; padding: 0; }</style></head>"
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


def test_one_line_set_in_several_pieces_of_text_is_not_squeezed(tab: Page) -> None:
    """A link whose one line is several text boxes, in other faces, answers nothing."""
    link = '<a href="#a">Sign-In <b>Only</b> on the <i>Night</i> <code>Fleet</code></a>'
    links = "".join(f"<li>{link}</li>" for _ in range(3))
    row = f'<ul style="display: flex; flex-wrap: wrap; gap: 8px 24px; font-size: 14px">{links}</ul>'
    widths = tab_widths(tab, row, "li")
    assert all(width < SQUEEZE_BELOW for width in widths), widths
    assert [line for line in probed(tab, row) if SQUEEZED in line] == []


def test_narrow_cells_holding_two_parts_stacked_are_squeezed(tab: Page) -> None:
    """Cells each holding a one-line name over a one-line note are named.

    Each cell holds words enough (30 characters) for the probe to take it
    as a cell, set at 14 px so each part stays on one line at 200 px.
    """
    parts = "<p>Night fleet</p><p>Reached the cache alone</p>"
    cells = "".join(f'<div style="font-size: 14px">{parts}</div>' for _ in range(3))
    row = grid("repeat(3, 200px)", cells)
    found = [line for line in probed(tab, row) if SQUEEZED in line]
    assert len(found) == 1, found


def test_narrow_cells_cut_to_one_line_are_squeezed(tab: Page) -> None:
    """Cells whose words are cut short by an ellipsis, on one line, are named."""
    cut = "white-space: nowrap; overflow: hidden; text-overflow: ellipsis"
    cells = "".join(f'<p style="{cut}">{WORDS}</p>' for _ in range(3))
    row = grid("repeat(3, 200px)", cells)
    found = [line for line in probed(tab, row) if SQUEEZED in line]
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
