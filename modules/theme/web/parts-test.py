"""The kit's five parts of a page to read (parts.css), drawn in Chromium from the skill's sample.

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
under the name alone and its names a target tall. The fifth part, a
drawing in two forms, came on 14 December 2026 from four sites that each
wrote it by hand: its wide form alone is drawn where its own line is wide,
its narrow form alone where that line is narrow, whatever the window. On 15
December 2026 a council's round found that nothing ran the skill's column
probe over the parts: on the grid craft.md lays, a pair, a count and the
rows each stood at the width of what it held, three widths beside the words'.

A page's words stay hidden until every face of the families they are set in
has loaded, and are shown only then, so no word is drawn in no face and
moved when its face arrives, which the pixels probe would read as the
sheet's own shift. So the shift that probe counts isn't held here, only its
width. A face that doesn't load in WAITED_MS, or fails, refuses the page
before anything is measured, since words in no face are no width to measure;
one case spoils a face and one holds one back to show each. The wait is
Playwright's own, on the faces themselves, so a face that never arrives ends
it rather than hanging it, and the check running this ends the whole run
should a wait ever have no end. One property is set on the page's root after
the kit's sheets: the voice's softness, to a figure no theme gives, since
the theme this is built over cuts the voice as it cuts a title and the two
couldn't be told apart. The kit's path comes from WEB_KIT and the skill's
from WEB_SKILL, as the check running this sets them, and its browser from
probe_browser.py, loaded as a plugin.
"""

import os
import re
import sys
from pathlib import Path
from typing import TYPE_CHECKING

import pytest
from playwright.sync_api import TimeoutError as Late
from probe_browser import text_of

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
# How long a page's faces may take to load before the page is refused:
# some fifty times what a page takes on an idle machine, where these
# cases ran at five a second on 6 December 2026.
WAITED_MS = 10_000
# How long a case that holds a face back waits for it.
SHORT_MS = 500
# How long a held face may take to be asked for, once the page's words
# have been read. One case shortens it, to show a face no page asks for.
ASKED_MS = WAITED_MS
# What a refusal says of a wait that ended by itself.
ENDED = "no wait was given up"
PHONE: ViewportSize = {"width": 390, "height": 844}
DESK: ViewportSize = {"width": 1440, "height": 900}
# A window between a phone's and a desk's, where a count's two columns are
# at their narrowest.
NARROW: ViewportSize = {"width": 600, "height": 844}
# The least a control's box may measure either way, and the least size
# words may be set at, as the skill's gates ask.
TARGET = 44
FLOOR = 12
# What the thread's number computes as: its pages' own counter, two digits.
COUNTED = "counter(pages, decimal-leading-zero)"
# The kit's label alone, with nothing of a part's round it.
LABEL = '<span class="label">a label</span>'
# The properties base.css sets on a label, read from its rule so one added
# there is compared too, less the end margin a row's label doesn't take.
LABELLED = """() => {
  for (const sheet of document.styleSheets) {
    for (const rule of sheet.cssRules) {
      if (rule.selectorText === ".label") {
        return [...rule.style].filter((asked) => asked !== "margin-inline-end");
      }
    }
  }
  return [];
}"""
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
# Asks for every face of the families the page's words are set in, each the
# first its element names, and gives those families; `window.faces` holds
# the faces asked for, and a face that fails says so in its status, so what
# its load would say of that is dropped. Words an element draws before or
# after itself count as its own, since a number a sheet counts is set in a
# face its element may not name. A stand-in, there for the moment before a
# face arrives, is no element's first, and fails where the machine has no
# face of its own, as the build's sandbox hasn't, so it isn't asked.
ASKED = """() => {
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
  window.faces = [...document.fonts].filter((face) => setIn.has(named(face.family)));
  for (const face of window.faces) {
    face.load().catch(() => {});
  }
  return [...setIn].sort();
}"""
# Whether each face asked for has loaded or failed, by the faces' own
# statuses in the list ASKED kept of them, and no second word that they
# have settled: the case that spoils a face holds that one failed and the
# rest loaded end the wait, and the case that holds one back that one
# loading doesn't.
LANDED = '() => window.faces.every((face) => face.status !== "loading")'
# Shows the words, and gives how each face asked for ended: loaded, failed
# as "error", or still "loading".
SHOWN = """() => {
  const named = (family) => family.split(",")[0].trim().replace(/^["']|["']$/g, "");
  document.querySelector("main").hidden = false;
  document.body.getBoundingClientRect();
  return window.faces.map((face) => `${named(face.family)} ${face.style}: ${face.status}`);
}"""


def sample() -> str:
    """Give the markup sites.md shows for the five parts."""
    shown = re.search(
        r"```html\n(<!-- The pages of one site.*?)```", (SKILL / "sites.md").read_text(), re.DOTALL
    )
    assert shown, "sites.md no longer shows the five parts' markup in one html block"
    return shown.group(1)


def twice() -> str:
    """Give the sample's drawing in two forms alone, as sites.md shows it."""
    shown = re.search(r'<div class="twice">.*?</div>', sample(), re.DOTALL)
    assert shown, "sites.md's sample no longer shows a drawing in two forms"
    return shown.group(0)


def forms(tab: Page) -> dict[str, bool]:
    """Give whether each form of the page's drawing in two forms is drawn."""
    drawn = tab.evaluate(
        "() => Object.fromEntries(['wide', 'narrow'].map((form) =>"
        " [form, document.querySelector(`.twice .${form}`).checkVisibility()]))"
    )
    return {form: bool(shown) for form, shown in drawn.items()}


def opened(
    tab: Page,
    body: str,
    *,
    spoiled: str = "",
    held: frozenset[str] = frozenset(),
    waited_ms: int = WAITED_MS,
) -> list[str]:
    """Open `body` as a page linking the kit's three sheets, shown once its faces are in.

    Anything asked for but the page and the kit's own sheets and faces is
    refused, whatever its origin, and named: a file asked of the kit that
    this serves none of apart from anything else. A page is refused too
    where a family its words are set in has no face of the kit's, or any
    face of one didn't load in `waited_ms`. `spoiled` names a file under
    kit/ to answer with bytes that are no face, as a face that arrives and
    can't be drawn, and `held` the faces to leave unanswered, as faces
    that never arrive. The wait for a held face starts once one has been
    asked for; where none is in ASKED_MS the case itself is at fault, and
    fails as pytest's own failure rather than as a page refused, so a case
    that expects a refusal can't take it for one. Either wait at nothing
    is refused before a page opens. Gives the addresses refused, empty as
    this returns, which grows should the page, once shown, ask for more.
    """
    # Both waits are Playwright's, the one for a held face to be asked for
    # too, which a case may shorten.
    assert min(waited_ms, ASKED_MS) > 0, "a wait of no length is a wait with no end to Playwright"
    links = "".join(f'<link rel="stylesheet" href="kit/{sheet}">' for sheet in SHEETS)
    told_apart = f"<style>:root {{ --voice-soft: {VOICE_SOFT}; }}</style>"
    page = (
        f'<!doctype html><html lang="en"><head>{links}{told_apart}</head>'
        f"<body><main hidden>{body}</main></body>"
    )
    refused: list[str] = []
    unanswered: list[str] = []

    def answer(route: Route) -> None:
        asked = route.request.url
        name = asked.removeprefix(f"{ORIGIN}kit/")
        if asked == ORIGIN:
            route.fulfill(content_type="text/html; charset=utf-8", body=page)
        elif held_back(asked, held):
            # Left unanswered; the tab's close ends it.
            unanswered.append(name)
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
    if held:
        # The wait starts once a held face has been asked for, so how long
        # a busy host takes to ask is no part of it.
        try:
            with tab.expect_request(lambda asked: held_back(asked.url, held), timeout=ASKED_MS):
                set_in = tab.evaluate(ASKED)
        except Late as late:
            pytest.fail(
                f"none of the faces held back ({', '.join(sorted(held))}) was asked for once the"
                f" page's words were read ({late.message.splitlines()[0]}), so nothing was shown"
                " to never arrive: the page's words are set in none of them"
            )
    else:
        set_in = tab.evaluate(ASKED)
    # A face still loading once the wait is over is named below with the
    # rest, beside what Playwright said of the wait it gave up.
    gave_up = ENDED
    try:
        tab.wait_for_function(LANDED, timeout=waited_ms)
    except Late as late:
        gave_up = late.message.splitlines()[0]
    faces = tab.evaluate(SHOWN)
    unserved = [
        asked.removeprefix(ORIGIN) for asked in refused if asked.startswith(f"{ORIGIN}kit/")
    ]
    assert unserved == [], (
        f"asked of the kit and not served: {', '.join(unserved)}. The kit holds no such sheet or"
        " face, or holds a file this test doesn't serve (SERVED)"
    )
    assert refused == [], "the page asked for more than the kit's sheets and faces"
    assert set_in, "the page set no words to draw"
    faceless = [
        family for family in set_in if not any(face.startswith(f"{family} ") for face in faces)
    ]
    assert faceless == [], "words are set in a family the kit holds no face of"
    undrawn = [face for face in faces if not face.endswith(": loaded")]
    assert undrawn == [], (
        f"{'; '.join(undrawn)}: faces the page's words are set in didn't load ({gave_up})."
        " One in error was fetched and couldn't be drawn: its bytes are no face, or in a build"
        " Chromium was given no FONTCONFIG_FILE (checks.nix). One still loading never arrived;"
        f" this test left unanswered: {', '.join(unanswered) or 'nothing'}"
    )
    # A wait given up with every face loaded is a last face that landed
    # between the wait and this reading: the words are in their faces, so
    # the page stands.
    return refused


def held_back(asked: str, held: frozenset[str]) -> bool:
    """Say whether the address `asked` is a file under kit/ that `held` names."""
    name = asked.removeprefix(f"{ORIGIN}kit/")
    return name != asked and name in held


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


def family(tab: Page, selector: str, part: str = "") -> str:
    """Give the first family `selector`, or its pseudo-element `part`, is set in."""
    return styled(tab, selector, "font-family", part).split(",")[0].strip().strip("\"'")


def pixels(value: str) -> float:
    """Give a computed length, as "17.5px", as its number."""
    return float(value.removesuffix("px"))


# The two cases that hold the wait itself come first: were it broken, each
# page after would wait its longest and still stand, and these say so in
# the run's first ten seconds.
def test_a_page_is_refused_when_a_face_its_words_are_set_in_cant_be_drawn(tab: Page) -> None:
    slanted = [name for name in sorted(SERVED) if name.endswith("-italic.woff2")]
    assert slanted != [], "the kit holds no slanted face to spoil"
    # One face alone is named, so the face spoiled is what went wrong, and
    # a face that fails ends the wait by itself.
    with pytest.raises(AssertionError, match=rf"^[^;]* italic: error: faces .*\({ENDED}\)"):
        opened(tab, sample(), spoiled=slanted[0])


def test_a_page_is_refused_when_a_face_its_words_are_set_in_never_arrives(tab: Page) -> None:
    upright = [name for name in sorted(SERVED) if name.endswith(".woff2") and "italic" not in name]
    assert upright != [], "the kit holds no upright face to hold back"
    # The wait given up is Playwright's own word for it, so a bound left to
    # its default or to the longest wait says another figure, however busy
    # the host.
    gave_up = rf"normal: loading.*Timeout {SHORT_MS}ms exceeded"
    with pytest.raises(
        AssertionError, match=rf"{gave_up}.* left unanswered: {re.escape(upright[0])}"
    ):
        opened(tab, sample(), held=frozenset({upright[0]}), waited_ms=SHORT_MS)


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


def test_a_pairs_drawing_fills_its_figure_whatever_width_it_names(tab: Page) -> None:
    """A drawing exported 200 px wide ends where its figure and the label over it do."""
    bare = '<svg viewBox="0 0 320 200">'
    named = sample().replace(bare, '<svg width="200" height="125" viewBox="0 0 320 200">')
    assert named != sample(), "sites.md's pair no longer draws an svg with a viewBox alone"
    opened(tab, named)
    drawn, figure = edges(tab, ".paired svg"), edges(tab, ".paired figure")
    ends = (drawn["left"], drawn["right"])
    assert ends == (figure["left"], figure["right"]), f"the drawing stands at {ends} in {figure}"


def test_a_drawing_in_two_forms_is_wide_at_a_desk_and_narrow_on_a_phone(tab: Page) -> None:
    opened(tab, sample())
    assert forms(tab) == {"wide": True, "narrow": False}
    tab.set_viewport_size(PHONE)
    opened(tab, sample())
    assert forms(tab) == {"wide": False, "narrow": True}


def test_a_drawing_in_two_forms_turns_on_its_own_line_not_the_windows(tab: Page) -> None:
    # A column beside something else is narrow in a wide window.
    opened(tab, f'<div style="inline-size: 20rem">{twice()}</div>')
    assert forms(tab) == {"wide": False, "narrow": True}


def test_a_drawing_in_two_forms_keeps_its_line_where_its_page_centres_things(tab: Page) -> None:
    # A line measured apart from what it holds has no width of its own, so
    # a page that centres its parts would leave it none and draw it narrow.
    opened(tab, f'<div style="display: grid; justify-items: center">{twice()}</div>')
    assert forms(tab) == {"wide": True, "narrow": False}


def test_the_threads_list_has_no_numbers_of_its_own_and_is_level_at_a_desk(tab: Page) -> None:
    opened(tab, sample())
    # The list's own numbers would number each page twice, and a list
    # stacked at a desk is no thread.
    assert styled(tab, ".pages > li", "list-style-type") == "none"
    assert edges(tab, ".pages > li:nth-child(2)")["top"] == edges(tab, ".pages > li")["top"]


def test_a_thread_of_five_pages_is_one_line_on_a_phone(tab: Page) -> None:
    """The kit's own thread meets the first-screen probe, with no override a site must copy."""
    names = ("where it stands", "what a mycelium does", "the order", "the record", "who")
    items = "".join(f'<li><a href="{at}.html">{name}</a></li>' for at, name in enumerate(names))
    tab.set_viewport_size(PHONE)
    # Above the title, where a site's line of pages goes.
    opened(tab, f'<ol class="pages">{items}</ol><h1>A site</h1><p>The page\'s own words.</p>')
    tops = tab.evaluate(
        "[...document.querySelectorAll('.pages > li')].map((item) => "
        "Math.round(item.getBoundingClientRect().top))"
    )
    assert len(set(tops)) == 1, f"the thread's five names stand on {len(set(tops))} lines: {tops}"
    assert edges(tab, ".pages > li")["left"] >= 0, "the thread's first name starts off the page"
    found = tab.evaluate(text_of("first.js"))
    assert [line for line in found if "run of links" in line] == [], found
    wide = tab.evaluate((SKILL / "pixels.js").read_text())
    assert [line for line in wide if "reaches" in line] == [], wide


def test_the_thread_numbers_its_pages_apart_from_their_names(tab: Page) -> None:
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
    opened(tab, sample() + LABEL)
    # parts.css repeats base.css's label by hand, less its end margin.
    labelled = tab.evaluate(LABELLED)
    assert labelled != [], "base.css no longer sets a label by a rule for .label alone"
    apart = {
        asked: (styled(tab, ".entries dt", asked), styled(tab, "main > .label", asked))
        for asked in labelled
        if styled(tab, ".entries dt", asked) != styled(tab, "main > .label", asked)
    }
    assert apart == {}


def test_the_parts_pass_the_skills_pixels_and_floor_probes_on_a_phone(tab: Page) -> None:
    probes = {probe: text_of(probe) for probe in ("pixels.js", "floor.js")}
    tab.set_viewport_size(PHONE)
    # Of the pixels probe, only that nothing runs wider than the window is
    # held here: a page shown once its faces are in has no shift to count.
    refused = opened(tab, sample())
    said = {probe: tab.evaluate(script) for probe, script in probes.items()}
    assert said == {"pixels.js": [], "floor.js": []}
    # What a part asks for only once it is drawn is asked after the page
    # opened, and the probes have waited long enough for it to be refused.
    assert refused == [], "the parts, once shown, asked for more than the kit's sheets and faces"
    # Each probe speaks on this page when there is something to say.
    opened(tab, sample() + TOO_WIDE + TOO_SMALL)
    wide, small = (tab.evaluate(probes[probe]) for probe in ("pixels.js", "floor.js"))
    assert [line for line in wide if "div reaches 1601 px" in line] != []
    assert [line for line in small if "too small to read" in line] != []


def test_a_page_of_the_kits_parts_passes_the_skills_column_probe_at_a_desk(tab: Page) -> None:
    """The sheet's parts, and a table as the sheet leaves one, sit on the column craft.md lays."""
    grid = re.search(r"```css\n(\.page \{.*?)```", (SKILL / "craft.md").read_text(), re.DOTALL)
    assert grid, "craft.md no longer shows the page's grid in one css block"
    table = "<table><tr><th>Kind</th><th>Count</th></tr><tr><td>Reads</td><td>12</td></tr></table>"
    words = f"<p>{'The words a page says, set at its measure. ' * 6}</p>"
    page = f'<style>{grid.group(1)}</style><div class="page">{words}{sample()}{table}</div>'
    tab.set_viewport_size(DESK)
    opened(tab, page)
    said = tab.evaluate(text_of("column.js"))
    assert said == [], "\n".join(said)
    # The probe speaks on this page when there is something to say.
    opened(tab, page.replace("<table>", '<table style="inline-size: 400px">'))
    assert [line for line in tab.evaluate(text_of("column.js")) if "a table" in line] != []


def test_the_threads_numbers_are_waited_for_in_a_face_of_their_own(tab: Page) -> None:
    opened(tab, sample())
    numbers = family(tab, ".pages a", "::before")
    assert numbers != family(tab, ".pages a"), (
        "the thread's numbers are set in its names' family, so no wait of their own is shown"
    )
    thread = re.search(r'<ol class="pages">.*?</ol>', sample(), re.DOTALL)
    assert thread, "sites.md's sample no longer holds the thread as a list of class pages"
    faces = frozenset(name for name in SERVED if name.startswith("fonts/"))
    with pytest.raises(AssertionError, match=rf"{re.escape(numbers)} normal: loading"):
        opened(tab, thread.group(0), held=faces, waited_ms=SHORT_MS)


def test_a_page_is_refused_when_it_asks_the_kit_for_a_file_it_isnt_served(
    tab: Page, monkeypatch: pytest.MonkeyPatch
) -> None:
    face = next(name for name in sorted(SERVED) if name.startswith("fonts/"))
    monkeypatch.delitem(SERVED, face)
    with pytest.raises(AssertionError, match=rf"not served: kit/{re.escape(face)}\."):
        opened(tab, sample())


def test_a_page_is_refused_when_it_asks_for_more_than_the_kit(tab: Page) -> None:
    with pytest.raises(AssertionError, match="more than the kit's sheets and faces"):
        opened(tab, sample() + '<img src="https://elsewhere.test/grain.png" alt="">')


def test_a_page_is_refused_when_its_words_are_set_in_no_face_of_the_kits(tab: Page) -> None:
    with pytest.raises(AssertionError, match="a family the kit holds no face of"):
        opened(tab, sample() + '<p style="font-family: Nowhere">words in no face</p>')


def test_a_case_fails_when_no_face_it_holds_back_is_asked_for(
    tab: Page, monkeypatch: pytest.MonkeyPatch
) -> None:
    held = "fonts/held-by-no-page.woff2"
    monkeypatch.setattr(sys.modules[__name__], "ASKED_MS", SHORT_MS)
    # The failure is pytest's, which no case that expects a page refused
    # would take for a refusal, and the wait given up is in Playwright's
    # own words, so a bound left to the longest says another figure.
    said = rf"\({re.escape(held)}\) was asked for .*\(Timeout {SHORT_MS}ms exceeded"
    with pytest.raises(pytest.fail.Exception, match=said):
        opened(tab, sample(), held=frozenset({held}))


def test_a_wait_of_no_length_is_refused_before_a_page_opens(
    tab: Page, monkeypatch: pytest.MonkeyPatch
) -> None:
    with pytest.raises(AssertionError, match="a wait of no length"):
        opened(tab, sample(), waited_ms=0)
    monkeypatch.setattr(sys.modules[__name__], "ASKED_MS", 0)
    with pytest.raises(AssertionError, match="a wait of no length"):
        opened(tab, sample())
    assert tab.url == "about:blank", "a page was opened for a wait refused"
