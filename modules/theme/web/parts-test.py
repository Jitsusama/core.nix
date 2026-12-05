"""The kit's four parts of a page to read (parts.css), drawn in Chromium from the skill's sample.

Each case opens the markup skill/sites.md gives for the parts over the built
kit's theme.css, base.css and parts.css, and reads what a reader would see,
so the sample an agent copies and the sheet it links can't drift apart. The
cases come from what a council round found in the sheet as it first stood,
on 5 December 2026: a count's number left in the words' cut, since base.css
reads `--soft` and `--wonk` on the root alone; a count of four digits
running under its words; a pair's label reaching past its figure by its
tracking; and nothing that would fail had the sheet left the kit, kept its
comments or read a property no sheet sets. The kit's path comes from
WEB_KIT and the skill's from WEB_SKILL, as the check running this sets
them, and its browser from probe_browser.py, loaded as a plugin.
"""

import os
import re
from pathlib import Path
from typing import TYPE_CHECKING
from urllib.parse import urlsplit

if TYPE_CHECKING:
    from playwright.sync_api import Page, Route, ViewportSize

KIT = Path(os.environ["WEB_KIT"])
SKILL = Path(os.environ["WEB_SKILL"])
ORIGIN = "http://parts.test/"
SENT_AS = {".css": "text/css; charset=utf-8", ".woff2": "font/woff2"}
SHEETS = ("theme.css", "base.css", "parts.css")
PHONE: ViewportSize = {"width": 390, "height": 844}
# A window between a phone's and a desk's, where a count's two columns are
# at their narrowest.
NARROW: ViewportSize = {"width": 600, "height": 844}
# A property a sheet reads, and one it sets.
READ = re.compile(r"var\((--[a-z0-9-]+)")
SET = re.compile(r"(--[a-z0-9-]+)\s*:")
# The edges of an element's box, or of its first run of words where
# `words` is true, which a box wider than its words would hide.
EDGES = """([selector, words]) => {
  const found = document.querySelector(selector);
  const range = document.createRange();
  range.selectNodeContents(words ? found.firstChild : found);
  const box = words ? range.getBoundingClientRect() : found.getBoundingClientRect();
  return { left: box.left, right: box.right, top: box.top, bottom: box.bottom };
}"""


def sample() -> str:
    """Give the markup sites.md shows for the four parts."""
    shown = re.search(
        r"```html\n(<!-- The pages of one site.*?)```", (SKILL / "sites.md").read_text(), re.DOTALL
    )
    assert shown, "sites.md no longer shows the four parts' markup in one html block"
    return shown.group(1)


def opened(tab: Page, body: str) -> None:
    """Open `body` as a page linking the kit's three sheets, its faces loaded."""
    links = "".join(f'<link rel="stylesheet" href="kit/{sheet}">' for sheet in SHEETS)
    page = f'<!doctype html><html lang="en"><head>{links}</head><body><main>{body}</main></body>'

    def answer(route: Route) -> None:
        path = urlsplit(route.request.url).path
        asked = KIT / path.removeprefix("/kit/")
        if path == "/":
            route.fulfill(content_type="text/html; charset=utf-8", body=page)
        elif asked.is_file():
            route.fulfill(content_type=SENT_AS[asked.suffix], body=asked.read_bytes())
        else:
            route.fulfill(status=404)

    tab.route(f"{ORIGIN}**", answer)
    tab.goto(ORIGIN)
    tab.evaluate("document.fonts.ready.then(() => true)")


def edges(tab: Page, selector: str, *, words: bool = False) -> dict[str, float]:
    """Give where `selector`'s box lies in the window, or its first words' where `words`."""
    found = tab.evaluate(EDGES, [selector, words])
    return {side: float(at) for side, at in found.items()}


def styled(tab: Page, selector: str, asked: str) -> str:
    """Give the value `selector` computes for the property `asked`."""
    return str(
        tab.evaluate(
            "([selector, asked]) =>"
            " getComputedStyle(document.querySelector(selector)).getPropertyValue(asked).trim()",
            [selector, asked],
        )
    )


def test_the_kit_holds_the_sheet_without_its_comments() -> None:
    sheet = KIT / "parts.css"
    assert sheet.is_file(), "the built kit holds no parts.css, which sites.md tells a page to link"
    assert "/*" not in sheet.read_text(), "the kit's parts.css kept a comment, so it wasn't bared"


def test_every_property_the_parts_read_is_one_the_kit_sets() -> None:
    kit = "".join((KIT / sheet).read_text() for sheet in SHEETS)
    unset = sorted(set(READ.findall((KIT / "parts.css").read_text())) - set(SET.findall(kit)))
    assert unset == []


def test_a_counts_number_is_cut_as_a_title_and_its_unit_as_the_voice(tab: Page) -> None:
    opened(tab, sample())
    cuts = {
        level: f'"SOFT" {styled(tab, "html", f"--{level}-soft")}, '
        f'"WONK" {styled(tab, "html", f"--{level}-wonk")}'
        for level in ("title", "voice", "words")
    }
    assert styled(tab, ".tally > .number", "font-variation-settings") == cuts["title"]
    assert styled(tab, ".tally .unit", "font-variation-settings") == cuts["voice"]
    assert styled(tab, ".pages a", "font-variation-settings") == cuts["voice"]
    # Were a title cut as the words are, the first of these would pass
    # with the number left as the root set it.
    assert cuts["title"] != cuts["words"]


def test_a_count_of_six_digits_stays_clear_of_its_words(tab: Page) -> None:
    long = sample().replace(">63 <", ">128,450 <")
    assert "128,450" in long, "sites.md's count no longer opens with 63, so no long one was drawn"
    for window in (NARROW, tab.viewport_size):
        assert window, "the tab has no window to draw in"
        tab.set_viewport_size(window)
        opened(tab, long)
        number = edges(tab, ".tally > .number", words=True)
        beside = edges(tab, ".tally > div")
        assert number["right"] <= beside["left"]
        assert number["left"] >= edges(tab, ".tally")["left"]


def test_a_counts_unit_has_a_line_of_its_own(tab: Page) -> None:
    opened(tab, sample())
    # Set on the number's line, the unit would start where the digits end.
    assert edges(tab, ".tally .unit")["left"] < edges(tab, ".tally > .number", words=True)["right"]


def test_a_pairs_label_ends_where_its_figure_does(tab: Page) -> None:
    opened(tab, sample())
    assert edges(tab, ".paired .label")["right"] == edges(tab, ".paired figure")["right"]


def test_only_the_page_being_read_is_underlined(tab: Page) -> None:
    opened(tab, sample())
    assert styled(tab, '.pages a[aria-current="page"]', "text-decoration-line") == "underline"
    assert styled(tab, ".pages a:not([aria-current])", "text-decoration-line") == "none"


def test_a_rows_label_is_beside_its_words_at_a_desk_and_over_them_on_a_phone(tab: Page) -> None:
    opened(tab, sample())
    assert edges(tab, ".entries dt")["right"] <= edges(tab, ".entries dd")["left"]
    tab.set_viewport_size(PHONE)
    opened(tab, sample())
    assert edges(tab, ".entries dt")["bottom"] <= edges(tab, ".entries dd")["top"]
    assert edges(tab, ".tally > .number")["bottom"] <= edges(tab, ".tally > div")["top"]


def test_the_parts_pass_the_skills_probes_on_a_phone(tab: Page) -> None:
    tab.set_viewport_size(PHONE)
    opened(tab, sample())
    said = [
        f"{probe}: {line}"
        for probe in ("pixels.js", "floor.js", "layout.js")
        for line in tab.evaluate((SKILL / probe).read_text())
    ]
    assert said == []
