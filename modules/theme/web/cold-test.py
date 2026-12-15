"""The web-design skill's cold probe (skill/cold.js), held to its cases in Chromium.

The probe came from what Joel said on 15 December 2026 of a proposal
that had passed every other probe: "i have tried reading that site and
it is written and presented so poorly, I have no clue what it is trying
to say". It judges nothing. It reads from a page as drawn what the cold
read's three readers are each given (skill/cold-read.md), so the builder
chooses none of it. Each case opens a small page at a desk's window or a
phone's, runs the probe as a page's gate does, and reads what it left on
the page. The cases pin what a first screen holds at each window, to the
line its foot cuts through and the paragraph it crosses, the headings
alone, what the whole page's reader is and isn't given (a closed fold's
words, words not drawn, words for a screen reader alone, a skip link
waiting off the page, a drawing by its place and an icon not at all),
words joined as they are drawn, each part's opening sentence, the stamp
of the page's words and the four files it saves, named for the page, the
window and that stamp. An interface isn't read.
The probe's path comes from WEB_SKILL, as the check running this sets
it, and its browser and the page it opens from probe_browser.py, loaded
as a plugin.
"""

import re
from typing import TYPE_CHECKING

from probe_browser import ORIGIN, answered, text_of

if TYPE_CHECKING:
    from playwright.sync_api import Download, Page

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
.skip { position: fixed; top: 0; left: 0; translate: 0 -200%; }
.tag { display: inline-block; }
.narrow { width: 1px; }
"""
# The stamp of a page's words, as the probe writes it.
STAMP = "[0-9a-f]{8}"
# What the probe saves at each window, a file each.
FILES = ("first", "headings", "whole", "openers")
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
    del left["stamp"]
    return left


def stamp_of(tab: Page, body: str) -> str:
    """Open `body` as a page's main part, run the probe and give its stamp of the words."""
    answered(tab, PROBE, STYLE, f'<main id="main">{body}</main>', "")
    stamp: str = tab.evaluate("globalThis.webSkill.cold.stamp")
    return stamp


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


def test_a_line_ending_at_the_windows_foot_is_on_the_first_screen(desk: Page) -> None:
    """The line stands from 880 to 900 px down, and a desk's window ends at 900."""
    found = given(desk, f"{TOP}{gap(840)}<p>What is asked of you.</p>")
    assert found["first"][-1] == "What is asked of you."


def test_a_line_the_windows_foot_cuts_through_is_under_it(desk: Page) -> None:
    """Ten pixels lower, the foot runs through the middle of the line's letters."""
    found = given(desk, f"{TOP}{gap(850)}<p>What is asked of you.</p>")
    assert found["first"] == ["# Reviews stop at approval.", "It costs one more read a review."]


def test_a_paragraph_the_foot_crosses_gives_only_its_words_above_it(desk: Page) -> None:
    """Each word is a line of its own from 860 px down, so the third is under the window."""
    found = given(desk, f'{TOP}{gap(820)}<p class="narrow">Above also under</p>')
    assert found["first"][-1] == "Above also"
    assert found["whole"][-1] == "Above also under"


def test_a_drawing_is_on_the_first_screen_when_any_of_it_is(desk: Page) -> None:
    """A drawing whose top row of pixels is in the window is seen, and one starting under isn't."""
    assert given(desk, f"{TOP}{gap(859)}{DRAWING}")["first"][-1] == "[drawing]"
    assert "[drawing]" not in given(desk, f"{TOP}{gap(860)}{DRAWING}")["first"]


def test_words_are_joined_as_the_page_draws_them(desk: Page) -> None:
    """A turn set in its own element joins its neighbours; a break and a box set apart part them."""
    body = (
        "<h1>The log <em>is</em> the record<em>.</em></h1>"
        "<p>One line<br>and the next.</p>"
        '<p><span class="tag">Open</span><span class="tag">Moving</span></p>'
        "<p><b>Held</b>\n<i>back</i></p>"
    )
    assert given(desk, body)["whole"] == [
        "# The log is the record.",
        "One line and the next.",
        "Open Moving",
        "Held back",
    ]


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
    """Words set to no display, words for a screen reader alone, and a skip link at rest."""
    hidden = (
        '<a class="skip" href="#main">Skip to the page</a>'
        '<p class="gone">Never shown to anyone.</p><p class="sr">Said aloud only.</p>'
    )
    whole = given(desk, f"{TOP}{hidden}")["whole"]
    assert whole == ["# Reviews stop at approval.", "It costs one more read a review."]


def test_a_drawing_is_given_by_its_place_and_an_icon_is_not(desk: Page) -> None:
    """A reader is told a drawing stood there and reads its labels, never its unseen name."""
    whole = given(desk, f"{TOP}{DRAWING}<p>{ICON} A line beside a mark.</p>")["whole"]
    assert whole[2:] == [
        "[drawing]",
        "approved, then silent",
        "A line beside a mark.",
    ]


def test_each_part_is_given_with_the_sentence_it_opens_on(desk: Page) -> None:
    """A label, a drawing's caption and a row are no opening; the first sentence is."""
    body = (
        f"{TOP}<h2>We tell authors the fix.</h2><p>Part two</p>"
        "<figure><figcaption>What the drawing shows, said once.</figcaption></figure>"
        "<table><tr><td>A row of four words.</td></tr></table>"
        "<p>The author builds what we wrote. Then we review that too.</p>"
        "<h2>So we stop.</h2>"
    )
    assert given(desk, body)["openers"] == [
        "We tell authors the fix.\n    The author builds what we wrote.",
        "So we stop.\n    ",
    ]


def test_an_interface_is_not_read(desk: Page) -> None:
    """A place to work has no message, so the probe says so and leaves nothing on the page."""
    found = answered(desk, PROBE, STYLE, f'<main id="main">{TOP}</main>', ' data-kind="interface"')
    assert found == ["an interface isn't read cold: it has no message for a stranger to take"]
    assert desk.evaluate("typeof globalThis.webSkill.cold") == "undefined"


def test_the_stamp_changes_when_a_word_does_and_not_otherwise(desk: Page) -> None:
    """The same words read twice bear one stamp, and one word changed bears another."""
    first = stamp_of(desk, TOP)
    assert re.findall(STAMP, first) == [first]
    assert stamp_of(desk, TOP) == first
    assert stamp_of(desk, TOP.replace("one more", "two more")) != first


def test_it_answers_with_the_files_it_saved_named_for_the_page_and_window(phone: Page) -> None:
    """A page at the root is named home, and the window's width and the stamp end each name."""
    found = answered(phone, PROBE, STYLE, f'<main id="main">{TOP}</main>', "")
    stamp = phone.evaluate("globalThis.webSkill.cold.stamp")
    assert found == [
        f"read at 390 by 844, 11 words on the page, stamped {stamp}",
        f"cold-home-first-390-{stamp}.txt: 2 lines",
        f"cold-home-headings-390-{stamp}.txt: 1 lines",
        f"cold-home-whole-390-{stamp}.txt: 2 lines",
        f"cold-home-openers-390-{stamp}.txt: 0 lines",
    ]


def test_all_four_files_are_saved_named_as_answered_and_hold_their_lines(desk: Page) -> None:
    """The browser saves each file the probe says it saved, for a page at /reviews/."""
    part = "<h2>We tell authors the fix.</h2><p>The author builds what we wrote.</p>"
    page = f"<!doctype html><title>A page</title><style>{STYLE}</style><main>{TOP}{part}</main>"
    address = f"{ORIGIN}reviews/index.html"
    desk.route(address, lambda route: route.fulfill(content_type="text/html", body=page))
    desk.goto(address)
    saved: list[Download] = []

    def is_the_fourth(download: Download) -> bool:
        saved.append(download)
        return len(saved) == len(FILES)

    with desk.expect_event("download", predicate=is_the_fourth):
        answer: list[str] = desk.evaluate(PROBE)
    held = {one.suggested_filename: one.path().read_text().splitlines() for one in saved}
    stamp = desk.evaluate("globalThis.webSkill.cold.stamp")
    top = ["# Reviews stop at approval.", "It costs one more read a review."]
    under = ["## We tell authors the fix.", "The author builds what we wrote."]
    assert held == {
        f"cold-reviews-first-1440-{stamp}.txt": [*top, *under],
        f"cold-reviews-headings-1440-{stamp}.txt": [top[0], under[0]],
        f"cold-reviews-whole-1440-{stamp}.txt": [top[0], "", top[1], "", under[0], "", under[1]],
        f"cold-reviews-openers-1440-{stamp}.txt": [
            "We tell authors the fix.",
            "    The author builds what we wrote.",
        ],
    }
    assert [line.split(":")[0] for line in answer[1:]] == list(held)
