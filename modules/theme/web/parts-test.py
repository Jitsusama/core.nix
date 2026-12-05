"""The kit's four parts of a page to read (parts.css), drawn in Chromium from the skill's sample.

Each case opens the markup skill/sites.md gives for the parts over the built
kit's theme.css, base.css and parts.css, and reads what a reader would see,
so the sample an agent copies and the sheet it links can't drift apart. The
first cases come from what a council round found in the sheet as it first
stood, on 5 December 2026: a count's number left in the words' cut, since
base.css reads `--soft` and `--wonk` on the root alone; a count of four
digits running under its words; a pair's label reaching past its figure by
its tracking; and nothing that would fail had the sheet left the kit or
kept its comments. The rest hold what the sheet's own comments promise,
each found unheld by the round after: the unit's line and slant, the pair
level and then stacked, the thread's numbers, its line under the name alone
and its names a target tall. A page whose faces didn't load is refused
before anything is measured, as the live pages' tests refuse one, since
words in no face are no width to measure.

What isn't held: the unit's and the names' cut apart from a title's, since
the theme this is built over cuts the voice as it cuts a title, so only
their slant and size are read. The kit's path comes from WEB_KIT and the
skill's from WEB_SKILL, as the check running this sets them, and its
browser from probe_browser.py, loaded as a plugin.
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
# The least a control's box may measure either way, as the skill's gates ask.
TARGET = 44
# A property a sheet reads, and one it sets.
READ = re.compile(r"var\((--[a-z0-9-]+)")
SET = re.compile(r"(--[a-z0-9-]+)\s*:")
# A count too long for the column a count of a few digits is given.
LONG = "1,284,500"
# A part no window here is wide enough for, which the pixels probe names.
TOO_WIDE = '<div style="width: 1601px; height: 20px"></div>'
# The edges of an element's box, or of its first run of words where
# `words` is true, which a box wider than its words would hide.
EDGES = """([selector, words]) => {
  const found = document.querySelector(selector);
  const range = document.createRange();
  range.selectNodeContents(words ? found.firstChild : found);
  const box = words ? range.getBoundingClientRect() : found.getBoundingClientRect();
  return { left: box.left, right: box.right, top: box.top, bottom: box.bottom };
}"""
# The faces the page's words are set in, each the first its element names,
# and those of the page's faces that drew, once the page is laid out, since
# a face is only asked for once layout needs it. A stand-in, there for the
# moment before a face arrives, is no element's first, and fails where the
# machine has no face of its own, as the build's sandbox hasn't.
FACES = """async () => {
  document.body.getBoundingClientRect();
  await document.fonts.ready;
  const named = (family) => family.split(",")[0].trim().replace(/^["']|["']$/g, "");
  const setIn = new Set([...document.body.querySelectorAll("*")].map((node) =>
    named(getComputedStyle(node).fontFamily)));
  const drew = new Set([...document.fonts].filter((face) =>
    face.status === "loaded").map((face) => named(face.family)));
  return { setIn: [...setIn].sort(), drew: [...drew].sort() };
}"""


def sample() -> str:
    """Give the markup sites.md shows for the four parts."""
    shown = re.search(
        r"```html\n(<!-- The pages of one site.*?)```", (SKILL / "sites.md").read_text(), re.DOTALL
    )
    assert shown, "sites.md no longer shows the four parts' markup in one html block"
    return shown.group(1)


def opened(tab: Page, body: str) -> None:
    """Open `body` as a page linking the kit's three sheets, drawn in the kit's faces.

    The kit's faces are preloaded, as a live page's are, so the words are
    in them at first paint and no swap moves the page under the pixels
    probe. Anything asked for but the page and the kit's own sheets and
    faces is refused and named, and so is a face the page's words are set
    in that didn't draw.
    """
    links = "".join(f'<link rel="stylesheet" href="kit/{sheet}">' for sheet in SHEETS)
    faces = "".join(
        f'<link rel="preload" as="font" type="font/woff2" crossorigin href="kit/fonts/{face.name}">'
        for face in sorted((KIT / "fonts").glob("*.woff2"))
    )
    page = (
        f'<!doctype html><html lang="en"><head>{faces}{links}</head>'
        f"<body><main>{body}</main></body>"
    )
    refused: list[str] = []

    def answer(route: Route) -> None:
        path = urlsplit(route.request.url).path
        asked = KIT / path.removeprefix("/kit/")
        if path == "/":
            route.fulfill(content_type="text/html; charset=utf-8", body=page)
        elif path.startswith("/kit/") and asked.suffix in SENT_AS and asked.is_file():
            route.fulfill(content_type=SENT_AS[asked.suffix], body=asked.read_bytes())
        else:
            refused.append(path)
            route.fulfill(status=404)

    tab.unroute_all()
    tab.route(f"{ORIGIN}**", answer)
    tab.goto(ORIGIN)
    faces = tab.evaluate(FACES)
    assert refused == []
    assert faces["setIn"], "the page set no words to draw"
    assert [face for face in faces["setIn"] if face not in faces["drew"]] == []


def edges(tab: Page, selector: str, *, words: bool = False) -> dict[str, float]:
    """Give where `selector`'s box lies in the window, or its first words' where `words`."""
    found = tab.evaluate(EDGES, [selector, words])
    return {side: float(at) for side, at in found.items()}


def styled(tab: Page, selector: str, asked: str, part: str = "") -> str:
    """Give what `selector`, or its pseudo-element `part`, computes for the property `asked`."""
    return str(
        tab.evaluate(
            "([selector, asked, part]) => getComputedStyle(document.querySelector(selector),"
            " part || null).getPropertyValue(asked).trim()",
            [selector, asked, part],
        )
    )


def pixels(value: str) -> float:
    """Give a computed length, as "17.5px", as its number."""
    return float(value.removesuffix("px"))


def test_the_kit_holds_the_sheet_without_its_comments() -> None:
    sheet = KIT / "parts.css"
    assert sheet.is_file(), "the built kit holds no parts.css, which sites.md tells a page to link"
    assert "/*" not in sheet.read_text(), "the kit's parts.css kept a comment, so it wasn't bared"


def test_no_property_the_parts_read_is_a_name_no_sheet_sets() -> None:
    kit = "".join((KIT / sheet).read_text() for sheet in SHEETS)
    unset = sorted(set(READ.findall((KIT / "parts.css").read_text())) - set(SET.findall(kit)))
    assert unset == []


def test_a_counts_number_is_cut_as_a_title_and_the_threads_names_as_the_voice(tab: Page) -> None:
    opened(tab, sample())
    cuts = {
        level: f'"SOFT" {styled(tab, "html", f"--{level}-soft")}, '
        f'"WONK" {styled(tab, "html", f"--{level}-wonk")}'
        for level in ("title", "voice", "words")
    }
    assert styled(tab, ".tally > .number", "font-variation-settings") == cuts["title"]
    assert styled(tab, ".pages a", "font-variation-settings") == cuts["voice"]
    # Were a title or the voice cut as the words are, those two would pass
    # with each left as the root set it.
    assert cuts["title"] != cuts["words"]
    assert cuts["voice"] != cuts["words"]


def test_a_counts_unit_and_the_threads_names_are_slanted(tab: Page) -> None:
    opened(tab, sample())
    assert styled(tab, ".tally .unit", "font-style") == "italic"
    assert styled(tab, ".pages a", "font-style") == "italic"


def test_a_counts_unit_is_small_and_on_a_line_of_its_own(tab: Page) -> None:
    opened(tab, sample())
    number = pixels(styled(tab, ".tally > .number", "font-size"))
    assert pixels(styled(tab, ".tally .unit", "font-size")) < number / 2
    assert styled(tab, ".tally .unit", "display") == "block"
    digits = edges(tab, ".tally > .number", words=True)
    assert edges(tab, ".tally .unit")["top"] >= (digits["top"] + digits["bottom"]) / 2


def test_a_long_counts_column_grows_to_hold_it_clear_of_the_words(tab: Page) -> None:
    long = re.sub(r'(class="number">)[\d,]+ ', rf"\g<1>{LONG} ", sample(), count=1)
    assert LONG in long, "sites.md's count no longer opens with its digits, so no long one drew"
    for window in (NARROW, tab.viewport_size):
        assert window, "the tab has no window to draw in"
        tab.set_viewport_size(window)
        opened(tab, long)
        digits = edges(tab, ".tally > .number", words=True)
        column = edges(tab, ".tally > .number")
        # A count that fits the column a short one is given grows nothing.
        assert digits["right"] - digits["left"] > 13 * pixels(styled(tab, "html", "font-size"))
        assert column["left"] <= digits["left"]
        assert digits["right"] <= column["right"]
        assert column["right"] <= edges(tab, ".tally > div")["left"]


def test_a_pair_sits_level_at_a_desk_and_stacks_on_a_phone(tab: Page) -> None:
    first, second = ".paired > figure:first-child", ".paired > figure:last-child"
    opened(tab, sample())
    assert edges(tab, second)["left"] >= edges(tab, first)["right"]
    tab.set_viewport_size(PHONE)
    opened(tab, sample())
    assert edges(tab, second)["top"] >= edges(tab, first)["bottom"]


def test_a_pairs_label_ends_where_its_figure_does(tab: Page) -> None:
    opened(tab, sample())
    assert edges(tab, ".paired .label")["right"] == edges(tab, ".paired figure")["right"]


def test_the_thread_numbers_its_pages_apart_from_their_names(tab: Page) -> None:
    opened(tab, sample())
    assert styled(tab, ".pages > li", "counter-increment") == "pages 1"
    # A number set inline would take the line under the page being read.
    assert styled(tab, ".pages a", "display", "::before") == "inline-block"
    assert pixels(styled(tab, ".pages a", "width", "::before")) > 0


def test_only_the_page_being_read_is_underlined(tab: Page) -> None:
    opened(tab, sample())
    assert styled(tab, '.pages a[aria-current="page"]', "text-decoration-line") == "underline"
    assert styled(tab, ".pages a:not([aria-current])", "text-decoration-line") == "none"


def test_a_threads_name_is_a_target_tall(tab: Page) -> None:
    for window in (PHONE, tab.viewport_size):
        assert window, "the tab has no window to draw in"
        tab.set_viewport_size(window)
        opened(tab, sample())
        name = edges(tab, ".pages a")
        # Chromium lays a line out in sixty-fourths of a pixel, so a target
        # made of a line and two halves of what's left can come a hair short.
        assert name["bottom"] - name["top"] >= TARGET - 1 / 32


def test_a_rows_label_is_beside_its_words_at_a_desk_and_over_them_on_a_phone(tab: Page) -> None:
    opened(tab, sample())
    assert edges(tab, ".entries dt")["right"] <= edges(tab, ".entries dd")["left"]
    tab.set_viewport_size(PHONE)
    opened(tab, sample())
    assert edges(tab, ".entries dt")["bottom"] <= edges(tab, ".entries dd")["top"]
    assert edges(tab, ".tally > .number")["bottom"] <= edges(tab, ".tally > div")["top"]


def test_the_parts_pass_the_skills_pixels_and_floor_probes_on_a_phone(tab: Page) -> None:
    probes = {probe: (SKILL / probe).read_text() for probe in ("pixels.js", "floor.js")}
    tab.set_viewport_size(PHONE)
    opened(tab, sample())
    said = {probe: tab.evaluate(script) for probe, script in probes.items()}
    assert said == {"pixels.js": [], "floor.js": []}
    # The probe speaks on this page when there is something to say.
    opened(tab, sample() + TOO_WIDE)
    assert tab.evaluate(probes["pixels.js"]) != []
