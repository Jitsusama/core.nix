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
each found unheld by the rounds after: the unit's line, slant and cut, the
pair level and then stacked, the thread's numbers and their size, its line
under the name alone and its names a target tall.

A page's words stay hidden until every face of the families they are set
in has loaded, and are shown only then, so no word is drawn in no face and
moved when its face arrives, which the pixels probe would read as the
sheet's own shift. So the shift that probe counts isn't held here, only
its width. A face that doesn't load in WAITED_MS, or fails, refuses the
page before anything is measured, since words in no face are no width to
measure; one case spoils a face and one holds one back to show each. One
property is set on the page's root after the kit's sheets: the voice's
softness, to a figure no theme gives, since the theme this is built over
cuts the voice as it cuts a title and the two couldn't be told apart. The
kit's path comes from WEB_KIT and the skill's from WEB_SKILL, as the check
running this sets them, and its browser from probe_browser.py, loaded as a
plugin.
"""

import os
import re
from pathlib import Path
from typing import TYPE_CHECKING

import pytest

if TYPE_CHECKING:
    from playwright.sync_api import Page, Route, ViewportSize

KIT = Path(os.environ["WEB_KIT"])
SKILL = Path(os.environ["WEB_SKILL"])
ORIGIN = "http://parts.test/"
SHEETS = ("theme.css", "base.css", "parts.css")
# What the page may ask the kit for, by the path under kit/ it asks with:
# the three sheets and the faces, each with what it's sent as.
SERVED = {
    sheet: (KIT / sheet, "text/css; charset=utf-8") for sheet in SHEETS if (KIT / sheet).is_file()
} | {f"fonts/{face.name}": (face, "font/woff2") for face in (KIT / "fonts").glob("*.woff2")}
# The voice's softness on this test's pages, which is neither a title's nor
# the words' in any theme, so a part cut as the voice can be told from both.
VOICE_SOFT = 37
# How long a page's faces may take to load before the page is refused.
WAITED_MS = 10_000
PHONE: ViewportSize = {"width": 390, "height": 844}
# A window between a phone's and a desk's, where a count's two columns are
# at their narrowest.
NARROW: ViewportSize = {"width": 600, "height": 844}
# The least a control's box may measure either way, and the least size
# words may be set at, as the skill's gates ask.
TARGET = 44
FLOOR = 12
# What the thread's number computes as: its pages' own counter, two digits.
COUNTED = "counter(pages, decimal-leading-zero)"
# What base.css sets on a label, and parts.css sets again on a row's.
LABELLED = (
    "color",
    "font-family",
    "font-feature-settings",
    "font-size",
    "font-variation-settings",
    "font-weight",
    "letter-spacing",
    "text-transform",
)
# A property a sheet reads, and one it sets.
READ = re.compile(r"var\((--[a-z0-9-]+)")
SET = re.compile(r"(--[a-z0-9-]+)\s*:")
# A count too long for the column a count of a few digits is given.
LONG = "1,284,500"
# A part no window here is wide enough for, which the pixels probe names,
# and words under the smallest size the floor probe lets by.
TOO_WIDE = '<div style="width: 1601px; height: 20px"></div>'
TOO_SMALL = '<p style="font-size: 9px">words too small to read</p>'
# The edges of an element's box, or of its first run of words where
# `words` is true, which a box wider than its words would hide.
EDGES = """([selector, words]) => {
  const found = document.querySelector(selector);
  const range = document.createRange();
  range.selectNodeContents(words ? found.firstChild : found);
  const box = words ? range.getBoundingClientRect() : found.getBoundingClientRect();
  return { left: box.left, right: box.right, top: box.top, bottom: box.bottom };
}"""
# Loads every face of the families the page's words are set in, each the
# first its element names, then shows the words, and gives those families
# and how each of their faces ended: loaded, failed as "error", or still
# "loading" once the wait it is given, in milliseconds, had passed. Words
# an element draws before or after itself count as its own, since a
# number a sheet counts is set in a face its element may not name. A
# stand-in, there for the moment before a face arrives, is no element's
# first, and fails where the machine has no face of its own, as the
# build's sandbox hasn't, so it isn't asked.
FACES = """async (waited) => {
  const named = (family) => family.split(",")[0].trim().replace(/^["']|["']$/g, "");
  const setIn = new Set();
  for (const node of document.querySelectorAll("main *")) {
    if ([...node.childNodes].some((child) => child.nodeType === 3 && child.data.trim() !== "")) {
      setIn.add(named(getComputedStyle(node).fontFamily));
    }
    for (const part of ["::before", "::after"]) {
      const drawn = getComputedStyle(node, part);
      if (!["none", "normal", '""'].includes(drawn.content)) {
        setIn.add(named(drawn.fontFamily));
      }
    }
  }
  const faces = [...document.fonts].filter((face) => setIn.has(named(face.family)));
  await Promise.race([
    Promise.allSettled(faces.map((face) => face.load())),
    new Promise((late) => setTimeout(late, waited)),
  ]);
  document.querySelector("main").hidden = false;
  document.body.getBoundingClientRect();
  return {
    setIn: [...setIn].sort(),
    faces: faces.map((face) => `${named(face.family)} ${face.style}: ${face.status}`),
  };
}"""


def sample() -> str:
    """Give the markup sites.md shows for the four parts."""
    shown = re.search(
        r"```html\n(<!-- The pages of one site.*?)```", (SKILL / "sites.md").read_text(), re.DOTALL
    )
    assert shown, "sites.md no longer shows the four parts' markup in one html block"
    return shown.group(1)


def opened(
    tab: Page, body: str, *, spoiled: str = "", held: str = "", waited_ms: int = WAITED_MS
) -> None:
    """Open `body` as a page linking the kit's three sheets, shown once its faces are in.

    Anything asked for but the page and the kit's own sheets and faces is
    refused, whatever its origin, and named: a file the kit's sheets name
    and the kit lacks apart from anything else. A page is refused too
    where a family its words are set in has no face of the kit's, or any
    face of one didn't load in `waited_ms`. `spoiled` names a file under
    kit/ to answer with bytes that are no face, as a face that arrives and
    can't be drawn, and `held` one to leave unanswered, as a face that
    never arrives.
    """
    links = "".join(f'<link rel="stylesheet" href="kit/{sheet}">' for sheet in SHEETS)
    told_apart = f"<style>:root {{ --voice-soft: {VOICE_SOFT}; }}</style>"
    page = (
        f'<!doctype html><html lang="en"><head>{links}{told_apart}</head>'
        f"<body><main hidden>{body}</main></body>"
    )
    refused: list[str] = []

    def answer(route: Route) -> None:
        asked = route.request.url
        name = asked.removeprefix(f"{ORIGIN}kit/")
        if asked == ORIGIN:
            route.fulfill(content_type="text/html; charset=utf-8", body=page)
        elif name != asked and name == held:
            # Left unanswered; the tab's close ends it.
            pass
        elif name != asked and name in SERVED:
            file, sent_as = SERVED[name]
            route.fulfill(
                content_type=sent_as, body=b"no face" if name == spoiled else file.read_bytes()
            )
        else:
            refused.append(asked)
            route.fulfill(status=404)

    tab.unroute_all()
    tab.route("**/*", answer)
    tab.goto(ORIGIN)
    drawn = tab.evaluate(FACES, waited_ms)
    lacking = [asked for asked in refused if asked.startswith(f"{ORIGIN}kit/")]
    assert lacking == [], "the kit's sheets name a file the kit doesn't hold"
    assert refused == [], "the page asked for more than the kit's sheets and faces"
    assert drawn["setIn"], "the page set no words to draw"
    faceless = [
        family
        for family in drawn["setIn"]
        if not any(face.startswith(f"{family} ") for face in drawn["faces"])
    ]
    assert faceless == [], "words are set in a family the kit holds no face of"
    undrawn = [face for face in drawn["faces"] if not face.endswith(": loaded")]
    assert undrawn == [], (
        f"{'; '.join(undrawn)}: faces the page's words are set in didn't load in {waited_ms} ms."
        " One in error was fetched and couldn't be drawn: its bytes are no face, or in a build"
        " Chromium was given no FONTCONFIG_FILE (checks.nix). One still loading never arrived."
    )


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


def test_a_counts_number_is_cut_as_a_title_and_its_unit_and_the_threads_names_as_the_voice(
    tab: Page,
) -> None:
    opened(tab, sample())
    cuts = {
        level: f'"SOFT" {styled(tab, "html", f"--{level}-soft")}, '
        f'"WONK" {styled(tab, "html", f"--{level}-wonk")}'
        for level in ("title", "voice", "words")
    }
    assert styled(tab, ".tally > .number", "font-variation-settings") == cuts["title"]
    assert styled(tab, ".tally .unit", "font-variation-settings") == cuts["voice"]
    assert styled(tab, ".pages a", "font-variation-settings") == cuts["voice"]
    # Were two of the three cut alike, a part left in another's cut would pass.
    assert len(set(cuts.values())) == len(cuts), "two of the theme's cuts can't be told apart"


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
    unit = edges(tab, ".tally .unit")
    # A unit beside the digits starts after them, and one under them before.
    assert unit["left"] < digits["right"]
    assert unit["top"] >= (digits["top"] + digits["bottom"]) / 2


def test_a_long_counts_column_grows_to_hold_it_clear_of_the_words(tab: Page) -> None:
    long = re.sub(r'(class="number">)[\d,]+ ', rf"\g<1>{LONG} ", sample(), count=1)
    assert LONG in long, "sites.md's count no longer opens with its digits, so no long one drew"
    for window in (NARROW, tab.viewport_size):
        assert window, "the tab has no window to draw in"
        tab.set_viewport_size(window)
        opened(tab, sample())
        short = edges(tab, ".tally > .number")
        opened(tab, long)
        digits = edges(tab, ".tally > .number", words=True)
        column = edges(tab, ".tally > .number")
        assert column["right"] - column["left"] > short["right"] - short["left"], (
            "the long count's column is no wider than a short count's in this window, so"
            " nothing was shown to grow: lengthen LONG"
        )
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
    # The list's own numbers would number each page twice, and a list
    # stacked is no thread.
    assert styled(tab, ".pages > li", "list-style-type") == "none"
    assert edges(tab, ".pages > li:nth-child(2)")["top"] == edges(tab, ".pages > li")["top"]
    tab.set_viewport_size(PHONE)
    opened(tab, sample())
    assert styled(tab, ".pages > li", "counter-increment") == "pages 1"
    assert styled(tab, ".pages a", "content", "::before") == COUNTED
    # A number set inline would take the line under the page being read.
    assert styled(tab, ".pages a", "display", "::before") == "inline-block"
    # The floor probe reads a pseudo-element's words only where they're
    # quoted, so it passes a counter by: the smallest type in the sheet.
    assert pixels(styled(tab, ".pages a", "font-size", "::before")) >= FLOOR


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


def test_a_rows_label_is_set_as_the_kits_label_is(tab: Page) -> None:
    opened(tab, sample())
    # parts.css repeats base.css's label by hand, less its end margin.
    for asked in LABELLED:
        assert styled(tab, ".entries dt", asked) == styled(tab, ".paired .label", asked)


def test_the_parts_pass_the_skills_pixels_and_floor_probes_on_a_phone(tab: Page) -> None:
    probes = {probe: (SKILL / probe).read_text() for probe in ("pixels.js", "floor.js")}
    tab.set_viewport_size(PHONE)
    opened(tab, sample())
    # Of the pixels probe, only that nothing runs wider than the window is
    # held here: a page shown once its faces are in has no shift to count.
    said = {probe: tab.evaluate(script) for probe, script in probes.items()}
    assert said == {"pixels.js": [], "floor.js": []}
    # Each probe speaks on this page when there is something to say.
    opened(tab, sample() + TOO_WIDE + TOO_SMALL)
    wide, small = (tab.evaluate(probes[probe]) for probe in ("pixels.js", "floor.js"))
    assert [line for line in wide if "div reaches 1601 px" in line] != []
    assert [line for line in small if "too small to read" in line] != []


def test_a_page_is_refused_when_a_face_its_words_are_set_in_cant_be_drawn(tab: Page) -> None:
    slanted = [name for name in sorted(SERVED) if name.endswith("-italic.woff2")]
    assert slanted != [], "the kit holds no slanted face to spoil"
    with pytest.raises(AssertionError, match="italic: error"):
        opened(tab, sample(), spoiled=slanted[0])


def test_a_page_is_refused_when_a_face_its_words_are_set_in_never_arrives(tab: Page) -> None:
    upright = [name for name in sorted(SERVED) if name.endswith(".woff2") and "italic" not in name]
    assert upright != [], "the kit holds no upright face to hold back"
    with pytest.raises(AssertionError, match="normal: loading"):
        opened(tab, sample(), held=upright[0], waited_ms=300)
