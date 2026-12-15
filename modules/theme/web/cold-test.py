"""The web-design skill's cold probe (skill/cold.js), held to its cases in Chromium.

The probe came from what Joel said on 15 December 2026 of a proposal
that had passed every other probe: "i have tried reading that site and
it is written and presented so poorly, I have no clue what it is trying
to say". It judges nothing. It reads from a page as drawn what the cold
read's three readers are each given (skill/cold-read.md), so the builder
chooses none of it. Each case opens a small page at a desk's window or a
phone's, runs the probe as a page's gate does, and reads what it left on
the page. The cases pin what a first screen holds at each window, the
headings alone, what the whole page's reader is and isn't given (a
closed fold's words, words not drawn, words for a screen reader alone, a
drawing by its name and an icon not at all), each part's opening
sentence, and the files it saves, named for the page and the window.
The probe's path comes from WEB_SKILL, as the check running this sets
it, and its browser and the page it opens from probe_browser.py, loaded
as a plugin.
"""

from typing import TYPE_CHECKING

from probe_browser import ORIGIN, answered, text_of

if TYPE_CHECKING:
    from playwright.sync_api import Page

PROBE = text_of("cold.js")
# Every line of words is 20 px tall, so a case places a line by counting.
STYLE = """
* { box-sizing: border-box; margin: 0; padding: 0; }
body { font: 16px/20px serif; }
h1, h2, h3, h4 { font: inherit; }
figure svg { display: block; width: 400px; height: 160px; }
.icon svg { width: 40px; height: 40px; }
.gone { display: none; }
.sr { position: absolute; width: 1px; height: 1px; overflow: hidden;
      clip-path: inset(50%); white-space: nowrap; }
"""
TOP = "<h1>Reviews stop at approval.</h1><p>It costs one more read a review.</p>"
DRAWING = (
    '<figure><svg viewBox="0 0 400 160" role="img"><title>How a review ends</title>'
    '<text x="10" y="40">approved, then silent</text></svg></figure>'
)
ICON = '<span class="icon"><svg viewBox="0 0 40 40" role="img"><title>A mark</title></svg></span>'


def gap(height: int) -> str:
    """Give an empty block `height` px tall."""
    return f'<div style="height: {height}px"></div>'


def given(tab: Page, body: str) -> dict[str, list[str]]:
    """Open `body` as a page's main part, run the probe and give what it left on the page."""
    answered(tab, PROBE, STYLE, f'<main id="main">{body}</main>', "")
    left: dict[str, list[str]] = tab.evaluate("globalThis.webSkill.cold")
    return left


def test_the_first_screen_holds_what_starts_in_the_window(desk: Page) -> None:
    """A line under the window's foot is the whole page's, never the first screen's."""
    found = given(desk, f"{TOP}{gap(900)}<p>A reader must scroll for this.</p>")
    assert found["first"] == ["# Reviews stop at approval.", "It costs one more read a review."]
    assert found["whole"][-1] == "A reader must scroll for this."


# A page whose last line starts 850 px down: inside a desk's 900 px and
# under a phone's 844.
ASKED_LOW = f"{TOP}{gap(810)}<p>What is asked of you.</p>"


def test_a_line_low_in_a_desks_window_is_on_its_first_screen(desk: Page) -> None:
    """The line ends 870 px down, 30 px above the window's foot."""
    assert given(desk, ASKED_LOW)["first"][-1] == "What is asked of you."


def test_the_same_line_is_under_a_phones_first_screen(phone: Page) -> None:
    """A phone's window ends 844 px down, above where the line starts."""
    assert "What is asked of you." not in given(phone, ASKED_LOW)["first"]


def test_the_headings_are_given_alone_and_in_order(desk: Page) -> None:
    """The title and two levels under it, marked as Markdown marks them, and no deeper."""
    body = (
        f"{TOP}<h2>We tell authors the fix.</h2><p>Some words under it here.</p>"
        "<h3>And they build it.</h3><h4>A label.</h4><h2>So we stop.</h2>"
    )
    found = given(desk, body)
    assert found["headings"] == [
        "# Reviews stop at approval.",
        "## We tell authors the fix.",
        "### And they build it.",
        "## So we stop.",
    ]
    assert "#### A label." in found["whole"]


def test_a_closed_folds_words_are_left_out_and_an_open_folds_are_read(desk: Page) -> None:
    """What a reader must open to read isn't on the page until they do."""
    fold = "<details><summary>How was that counted?</summary><p>By hand, twice over.</p></details>"
    closed = given(desk, f"{TOP}{fold}")["whole"]
    assert "[fold] How was that counted?" in closed
    assert "By hand, twice over." not in closed
    opened = given(desk, f"{TOP}{fold.replace('<details>', '<details open>')}")["whole"]
    assert "By hand, twice over." in opened


def test_words_not_drawn_are_left_out(desk: Page) -> None:
    """Words set to no display, and words kept for a screen reader alone."""
    hidden = '<p class="gone">Never shown to anyone.</p><p class="sr">Said aloud only.</p>'
    whole = given(desk, f"{TOP}{hidden}")["whole"]
    assert whole == ["# Reviews stop at approval.", "It costs one more read a review."]


def test_a_drawing_is_given_by_its_name_and_an_icon_is_not(desk: Page) -> None:
    """A reader of the words is told a drawing stood there, and reads its labels after."""
    whole = given(desk, f"{TOP}{DRAWING}<p>{ICON} A line beside a mark.</p>")["whole"]
    assert whole[2:] == [
        "[drawing: How a review ends]",
        "approved, then silent",
        "A line beside a mark.",
    ]


def test_each_part_is_given_with_the_sentence_it_opens_on(desk: Page) -> None:
    """A label, a drawing's caption and a row are no opening; the first sentence is."""
    body = (
        f"{TOP}<h2>We tell authors the fix.</h2><p>Part two</p>"
        "<figure><figcaption>What the drawing shows, said once.</figcaption></figure>"
        "<p>The author builds what we wrote. Then we review that too.</p>"
        "<h2>So we stop.</h2>"
    )
    assert given(desk, body)["openers"] == [
        "We tell authors the fix.\n    The author builds what we wrote.",
        "So we stop.\n    ",
    ]


def test_it_answers_with_the_files_it_saved_named_for_the_page_and_window(phone: Page) -> None:
    """A page at the root is named home, and the window's width ends each name."""
    found = answered(phone, PROBE, STYLE, f'<main id="main">{TOP}</main>', "")
    assert found == [
        "read at 390 by 844, 11 words on the page",
        "cold-home-first-390.txt: 2 lines",
        "cold-home-headings-390.txt: 1 lines",
        "cold-home-whole-390.txt: 2 lines",
        "cold-home-openers-390.txt: 0 lines",
    ]


def test_a_saved_file_is_named_by_the_addresss_last_step_and_holds_its_lines(desk: Page) -> None:
    """The first file the browser saves for a page at /reviews/ is its first screen's words."""
    page = f"<!doctype html><title>A page</title><style>{STYLE}</style><main>{TOP}</main>"
    address = f"{ORIGIN}reviews/index.html"
    desk.route(address, lambda route: route.fulfill(content_type="text/html", body=page))
    desk.goto(address)
    with desk.expect_download() as saving:
        desk.evaluate(PROBE)
    saved = saving.value
    assert saved.suggested_filename == "cold-reviews-first-1440.txt"
    lines = saved.path().read_text().splitlines()
    assert lines == ["# Reviews stop at approval.", "It costs one more read a review."]
