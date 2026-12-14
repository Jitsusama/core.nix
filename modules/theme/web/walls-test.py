"""The web-design skill's walls probe (skill/walls.js), held to its cases in Chromium.

The probe came from what Joel said of two pages on 13 and 14 December
2026: "too many large blocks of text without visuals" and "a lot of text
and tables" of one, "a lot of words" of the other. Each case opens a small page to read at a
desk's window, runs the probe on it as a page's gate does, and reads what
it answers. The cases pin each of its two rules from both sides: running
words past its bound with nothing drawn among them or under it, and words
with rows and tables counted past theirs or under it; and what counts as
drawn (a drawing, a picture or a specimen, never an icon), what isn't a
word of the run (a closed fold's, a drawing's own, words for a screen
reader alone, words not drawn) and that an interface isn't held. The
probe's path comes from WEB_SKILL, as the check running this sets it, and
its browser and the page it opens from probe_browser.py, loaded as a
plugin.
"""

from typing import TYPE_CHECKING

from probe_browser import answered, text_of

if TYPE_CHECKING:
    from playwright.sync_api import Page

PROBE = text_of("walls.js")
STYLE = """
* { box-sizing: border-box; margin: 0; padding: 0; }
body { font: 16px/20px serif; }
figure, pre { display: block; height: 200px; }
figure svg { display: block; width: 400px; height: 160px; }
.icon, .icon svg { width: 40px; height: 40px; }
.gone { display: none; }
.sr { position: absolute; width: 1px; height: 1px; overflow: hidden;
      clip-path: inset(50%); white-space: nowrap; }
"""
# The most running words the probe lets stand with nothing drawn among
# them, and the most with rows and tables counted.
PROSE = 400
ALL = 900
DRAWING = (
    '<figure><svg viewBox="0 0 400 160" role="img"><title>How it works</title>'
    "<text>four words drawn here</text></svg><figcaption>What the drawing shows, said once."
    "</figcaption></figure>"
)
ICON = (
    '<figure class="icon"><svg viewBox="0 0 40 40" role="img"><title>A mark</title></svg></figure>'
)
SPECIMEN = "<pre>load: 40\nfor: ten minutes</pre>"


def words(count: int) -> str:
    """Give `count` words as one paragraph."""
    return f"<p>{'word ' * count}</p>"


def rows(count: int) -> str:
    """Give `count` words as a list of rows, ten words to a row."""
    listed = "".join(f"<div><dt>name</dt><dd>{'word ' * 9}</dd></div>" for _ in range(count // 10))
    return f"<dl>{listed}</dl>"


def probed(tab: Page, body: str, kind: str = "") -> list[str]:
    """Open `body` as a page's main part, of `kind`, and give what the probe answers."""
    return answered(tab, PROBE, STYLE, f'<main id="main">{body}</main>', kind)


def test_parts_of_a_few_sentences_and_a_drawing_pass(desk: Page) -> None:
    """Eight parts as the proposal he loved has them: a heading, 250 words and a drawing."""
    part = f"<section><h2>A claim.</h2>{words(250)}{DRAWING}</section>"
    assert probed(desk, part * 8) == []


def test_running_words_past_the_bound_with_nothing_drawn_are_named(desk: Page) -> None:
    """The run is named by the heading it started under, with its count."""
    body = f"{DRAWING}<h2>Where the loops come from.</h2>{words(PROSE + 1)}{DRAWING}"
    found = probed(desk, body)
    assert len(found) == 1, found
    assert f"{PROSE + 1} words run from" in found[0], found
    assert '"Where the loops come from."' in found[0], found
    assert "nothing drawn" in found[0], found


def test_running_words_at_the_bound_pass(desk: Page) -> None:
    """The bound itself is allowed, and a heading's words are no part of the run."""
    assert probed(desk, f"<h2>A claim.</h2>{words(PROSE)}{DRAWING}") == []


def test_a_run_before_any_heading_is_named_as_the_pages_opening(desk: Page) -> None:
    """Words that open the page have no heading to be named by."""
    found = probed(desk, f"{words(PROSE + 50)}{DRAWING}")
    assert len(found) == 1, found
    assert "from the page's opening" in found[0], found


def test_a_specimen_among_the_words_breaks_the_run(desk: Page) -> None:
    """A few lines of the real thing show as a drawing does."""
    half = words(PROSE // 2 + 30)
    assert probed(desk, f"<h2>A claim.</h2>{half}{SPECIMEN}{half}") == []


def test_an_icon_breaks_no_run(desk: Page) -> None:
    """A picture under 96 px either way shows nothing of the idea."""
    half = words(PROSE // 2 + 30)
    found = probed(desk, f"<h2>A claim.</h2>{half}{ICON}{half}")
    assert len(found) == 1, found
    assert f"{PROSE + 60} words run from" in found[0], found


def test_a_drawings_own_words_are_no_part_of_a_run(desk: Page) -> None:
    """A caption and a drawing's labels are the drawing's, however many."""
    captioned = DRAWING.replace("said once.", "said " + "again " * 300)
    assert probed(desk, f"<h2>A claim.</h2>{words(PROSE - 10)}{captioned}{words(5)}") == []


def test_a_closed_folds_words_are_not_counted_and_an_open_folds_are(desk: Page) -> None:
    """What a reader must open to read isn't on the page until they do."""
    fold = f"<details><summary>How was that counted?</summary>{words(PROSE)}</details>"
    assert probed(desk, f"<h2>A claim.</h2>{words(100)}{fold}") == []
    opened = fold.replace("<details>", "<details open>")
    found = probed(desk, f"<h2>A claim.</h2>{words(100)}{opened}")
    assert len(found) == 1, found


def test_words_not_drawn_are_not_counted(desk: Page) -> None:
    """Words set to no display, and words kept for a screen reader alone."""
    hidden = f'<div class="gone">{words(PROSE)}</div><div class="sr">{words(PROSE)}</div>'
    assert probed(desk, f"<h2>A claim.</h2>{words(100)}{hidden}") == []


def test_rows_are_not_running_words(desk: Page) -> None:
    """A list read off row by row is no block of prose."""
    assert probed(desk, f"<h2>A ledger.</h2>{words(100)}{rows(ALL - 200)}") == []


def test_rows_and_words_past_their_bound_with_nothing_drawn_are_named(desk: Page) -> None:
    """A page of rows alone is still a page of text and tables."""
    found = probed(desk, f"<h2>A ledger.</h2>{words(100)}{rows(ALL)}")
    assert len(found) == 1, found
    assert f"{ALL + 100} words and rows run from" in found[0], found
    assert '"A ledger."' in found[0], found


def test_rows_with_a_drawing_among_them_pass(desk: Page) -> None:
    """The same ledger, drawn once in its middle."""
    half = rows(ALL // 2 + 50)
    assert probed(desk, f"<h2>A ledger.</h2>{half}{DRAWING}{half}") == []


def test_an_interface_is_not_held(desk: Page) -> None:
    """A list worked by its rows is words all the way down."""
    assert probed(desk, f"{words(PROSE + ALL)}", ' data-kind="interface"') == []
