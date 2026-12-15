"""The page the column probe's cases open (column-test.py, column-lines-test.py).

Both files serve a small page to read under one style and run the
web-design skill's column probe (skill/column.js) on it as the gate does,
reading the lines it answers. The probe's text comes from WEB_SKILL, as
the check running them sets it, and the page is opened by
probe_browser.py, which this is put beside on Python's path.
"""

from typing import TYPE_CHECKING

from probe_browser import answered, text_of

if TYPE_CHECKING:
    from playwright.sync_api import Page

PROBE = text_of("column.js")
# A column 720 px wide in the middle of the window, as the kit's measure
# sets one at a desk, and 16 px in from a phone's edges.
COLUMN = 720
STYLE = (
    "body { margin: 0; font: 20px/1.5 sans-serif; } main { padding-inline: 16px; }"
    " main > *, .on { box-sizing: border-box; max-inline-size: 720px; margin-inline: auto; }"
    " table { inline-size: 100%; border-collapse: collapse; } svg { display: block; }"
    " .cards { display: grid; grid-template-columns: repeat(2, 1fr); gap: 16px; }"
    " .cards > * { margin: 0; }"
)
WORDS = "A sandbox granted the cache fetched from it and reached nothing else at all. " * 3
CARD = "The reviewer asks whether the change does what was asked of it."
TABLE = "<table><tr><th>Kind</th><th>Count</th></tr><tr><td>Reads</td><td>12</td></tr></table>"
ON_THE_COLUMN = f"where the page's column is {COLUMN} px wide, 360 px in"


def drawing(width: str, height: int = 200) -> str:
    """Give a drawing `width` across and `height` px tall."""
    size = f"inline-size: {width}; block-size: {height}px"
    return f'<svg style="{size}"><rect width="9" height="9"/></svg>'


def cards(count: int) -> str:
    """Give a row of `count` cards, two to a line."""
    return f'<div class="cards">{"".join(f"<p>{CARD}</p>" for _ in range(count))}</div>'


def read(tab: Page, body: str, style: str = "", kind: str = "") -> list[str]:
    """Open `body` as a page's main under the column's style, and give what the probe answers."""
    return answered(tab, PROBE, STYLE + style, f"<main>{body}</main>", kind)
