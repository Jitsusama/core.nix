"""The web-design skill's layout probe (skill/layout.js), held to its squeeze in Chromium.

Each case sets a small page at a desk's width and runs the probe on it as a
live page's test does (live_page.py's PAGE_CHECKS), reading the lines it
answers. The probe names things set side by side and squeezed under 256 px,
so a phone would take them one to a row. The first case is the miss that
made this test: on 1 December 2026 a guide's "On this page" row, a
wrapping flex list of links, was called squeezed at 250 px each, though
each link held its words on one line at its own width and nothing was
squeezed. A cell is squeezed only when its words wrap, and that rule is
pinned from both sides. The probe's path comes from WEB_SKILL, as the check
running this sets it, and its browser and tab from probe_browser.py,
loaded as a plugin.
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


def test_narrow_cells_whose_words_wrap_are_squeezed(tab: Page) -> None:
    """Cells 200 px wide whose words take several lines are named as squeezed."""
    cells = "".join(f"<p>{WORDS}</p>" for _ in range(3))
    row = grid("repeat(3, 200px)", cells)
    found = [line for line in probed(tab, row) if SQUEEZED in line]
    assert len(found) == 1, found
    assert found[0].startswith("3 side by side at 200 px each"), found


def test_a_row_with_one_cell_that_wraps_is_squeezed(tab: Page) -> None:
    """One cell whose words wrap is enough, though the others hold one line."""
    cells = f"<p>{WORDS}</p>" + f'<p style="white-space: nowrap">{LINK}</p>'
    row = grid("repeat(2, 240px)", cells)
    found = [line for line in probed(tab, row) if SQUEEZED in line]
    assert len(found) == 1, found
    assert found[0].startswith("2 side by side at 240 px each"), found


def test_wide_cells_whose_words_wrap_are_not_squeezed(tab: Page) -> None:
    """Cells 300 px wide answer nothing, however many lines their words take."""
    cells = "".join(f"<p>{WORDS} {WORDS}</p>" for _ in range(3))
    row = grid("repeat(3, 300px)", cells)
    assert [line for line in probed(tab, row) if SQUEEZED in line] == []
