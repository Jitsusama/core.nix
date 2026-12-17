"""The web-design skill's first-screen probe (skill/first.js), held to its cases in Chromium.

The probe came from a page built to the skill whose row of stops, key line
and switch took about 225 px of a desk and 290 px of a phone, which Joel
turned down on 11 December 2026. Each case opens a small page in a desk's
window (1440 by 900) or a phone's (390 by 844), every part's height set in
its style so no case leans on how a face draws, runs the probe on it as a
page's gate does, and reads what it answers. The cases pin each rule from
both sides: the first thing that explains inside the first screen or under
it, something that only helps a reader move between the title and that thing
or elsewhere, key help and the switch on the first screen or under it or in
a list not yet opened, a row of stops wherever it stands, one run of links or
two, a run on two lines or three, a window wider than a desk's, words that
wrap measured by the box they fill, and a wide window's widest row over half of
it or under, measured as drawn. The probe's path
comes from WEB_SKILL, as the check running this sets it, and its browser,
its two windows and the page it opens from probe_browser.py, loaded as a
plugin.
"""

from typing import TYPE_CHECKING

from probe_browser import ORIGIN, PHONE, answered, text_of

if TYPE_CHECKING:
    from playwright.sync_api import Page

PROBE = text_of("first.js")
# Every part a block of a set height, so a case says where each thing starts.
STYLE = """
* { box-sizing: border-box; margin: 0; padding: 0; }
body { font: 16px/20px serif; }
header, main, figure, nav, p, h1, h2, ol, ul { display: block; }
h1 { height: 100px; }
.mark { display: block; width: 220px; height: 60px; }
.lede { height: 80px; }
.standing { height: 30px; }
figure { height: 400px; }
figure svg { display: block; width: 100%; height: 100%; }
main p { height: 60px; }
.row { height: 44px; }
.row a, .pages a, .wraps a { display: inline-block; width: 150px; height: 20px; }
.help { position: absolute; top: 8px; right: 8px; width: 44px; height: 44px; }
.sr { position: absolute; width: 1px; height: 1px; overflow: hidden;
      clip-path: inset(50%); white-space: nowrap; }
"""
MARK = '<svg class="mark" viewBox="0 0 220 60" role="img" aria-label="A mark"></svg>'
CONTROL = '<button type="button" class="help" aria-label="? Keys and look">?</button>'
HEAD = (
    f'{MARK}<p class="eyebrow">a page · for its readers</p><h1>One <em>idea.</em></h1>'
    '<p class="lede">What it is.</p><p class="standing">Where it stands.</p>'
)
DRAWING = '<figure><svg viewBox="0 0 640 400" role="img"><title>How it works</title></svg></figure>'
# A paragraph long enough to set a whole line at a desk, as a page's words do.
WORDS = f'<h2 id="why">Why</h2><p>{"The first words this page says, set at its measure. " * 5}</p>'
# The column a case narrows those words to, and the least its lines may draw of it.
COLUMN = 600
MOST_OF_IT = 500
# More than two short lines broken by hand draw, and far less than a column.
TWO_SHORT_LINES = 300
STOPS = (
    '<ol class="row contents"><li><a href="#why">01 why</a> <a href="#how">02 how</a> '
    '<a href="#cost">03 what it costs</a></li></ol>'
)
KEYS = (
    '<p class="row keys"><kbd>j</kbd> and <kbd>k</kbd> step from stop to stop, and '
    "<kbd>?</kbd> lists every key</p>"
)
SWITCH = (
    '<div class="row switch" role="radiogroup" aria-label="Theme">'
    '<label><input type="radio" name="theme" value="light"><span class="sr">Light</span></label>'
    '<label><input type="radio" name="theme" value="dark"><span class="sr">Dark</span></label>'
    "</div>"
)
# The head's parts above the drawing take 290 px: the mark's 60, the eyebrow's
# one line of 20, the title's 100, the lede's 80 and the standing line's 30.
STOPPED = (
    'the row of stops "01 why 02 how 03 what it costs" stands on the first screen: a page '
    "read in one scroll has none, so cut it, since its headings are its contents and lower "
    "on the screen is no fix"
)
PAGES = (
    '<nav aria-label="Pages"><ol class="row pages"><li><a href="a.html">where it stands</a> '
    '<a href="b.html">what it does</a> <a href="c.html">the order</a></li></ol></nav>'
)
BETWEEN = "sits between the title and <figure>"
ON_FIRST = "stands on the first screen"


def probed(tab: Page, body: str, kind: str = "", style: str = "") -> list[str]:
    """Open `body` as a page of `kind` and give what the probe answers."""
    return answered(tab, PROBE, STYLE + style, body, kind)


def composed(head: str = "", under: str = "", foot: str = "") -> str:
    """Give a page to read: its head with `head` after the standing line, then the drawing.

    `under` follows the drawing inside the head, and `foot` the page's words.
    """
    header = f"<header>{CONTROL}{HEAD}{head}{DRAWING}{under}</header>"
    return f'{header}<main id="main">{WORDS}{foot}</main>'


def test_a_head_that_reaches_its_drawing_passes_at_a_desk_and_on_a_phone(desk: Page) -> None:
    """The mark, eyebrow, title, lede, standing line and drawing, with one quiet "?"."""
    assert probed(desk, composed()) == []
    desk.set_viewport_size(PHONE)
    assert probed(desk, composed()) == []


def test_a_drawing_under_the_first_screen_is_named(desk: Page) -> None:
    """A head as tall as the window leaves the reader scrolling to reach the point."""
    found = probed(desk, composed(), style="h1 { height: 700px; }")
    assert found == [
        (
            'the first thing that explains, <figure> "How it works", starts 890 px down a 900 px '
            "screen: bring it inside the first screen, cutting what stands above it"
        )
    ]


def test_a_drawing_starting_at_the_first_screens_foot_is_named(desk: Page) -> None:
    """A sliver of the drawing isn't the drawing: a target's height of it shows, or more."""
    at_the_foot = "h1 { height: 667px; }"
    in_sight = "h1 { height: 666px; }"
    assert len(probed(desk, composed(), style=at_the_foot)) == 1
    assert probed(desk, composed(), style=in_sight) == []


def test_a_phones_shorter_screen_is_measured_as_its_own(phone: Page) -> None:
    """What fits a desk's 900 px can start under a phone's 844."""
    found = probed(phone, composed(), style="h1 { height: 620px; }")
    assert len(found) == 1, found
    assert found[0].startswith("the first thing that explains"), found
    assert "down a 844 px screen" in found[0], found


def test_the_first_of_the_pages_words_explains_where_nothing_is_drawn_first(desk: Page) -> None:
    """A page whose drawing comes later is held by its first paragraph or heading."""
    body = f'<header>{HEAD}</header><main id="main">{WORDS}{DRAWING}</main>'
    assert probed(desk, body) == []
    found = probed(desk, body, style="h1 { height: 760px; }")
    assert len(found) == 1, found
    assert found[0].startswith('the first thing that explains, <h2> "Why", starts 950 px'), found


def test_a_heads_own_words_are_not_the_pages(desk: Page) -> None:
    """The lede and the standing line frame the page; they aren't what it explains."""
    body = f'<main id="main"><header>{HEAD}</header>{WORDS}</main>'
    found = probed(desk, body, style=".lede { height: 800px; }")
    assert len(found) == 1, found
    assert '<h2> "Why"' in found[0], found


def test_a_mark_above_the_title_is_no_drawing_of_the_idea(desk: Page) -> None:
    """The mark is a picture too, larger than an icon, and stands on every first screen."""
    body = f'<header>{HEAD}</header><main id="main" style="margin-top: 900px">{WORDS}</main>'
    found = probed(desk, body, style=".mark { height: 120px; }")
    assert len(found) == 1, found
    assert found[0].startswith('the first thing that explains, <h2> "Why"'), found


def test_a_picture_the_size_of_an_icon_is_no_drawing(desk: Page) -> None:
    """A glyph beside the standing line doesn't stand in for the drawing below the fold."""
    glyph = '<svg role="img" aria-label="Running" style="width: 16px; height: 16px"></svg>'
    found = probed(desk, composed(head=glyph), style="h1 { height: 700px; }")
    assert len(found) == 1, found
    assert '<figure> "How it works"' in found[0], found


def test_nothing_past_the_title_is_named(desk: Page) -> None:
    """A head and nothing more gives a reader nothing."""
    found = probed(desk, f'<header>{HEAD}</header><main id="main"></main>')
    assert found == [
        "nothing explains past the title: draw the idea, or say it, where the page opens"
    ]


def test_a_row_of_stops_between_the_title_and_the_drawing_is_named(desk: Page) -> None:
    """The row Joel turned down, where the skill once put it, though the drawing still shows."""
    assert probed(desk, composed(head=STOPS)) == [STOPPED]


def test_a_row_of_stops_under_the_drawing_is_named_alone(desk: Page) -> None:
    """Where the turned-down page had moved it: lower on the first screen was still too much."""
    assert probed(desk, composed(under=STOPS)) == [STOPPED]


def test_a_row_of_stops_opening_the_pages_words_is_named_and_explains_nothing(
    desk: Page,
) -> None:
    """A contents list first in main is the same row, and the drawing under it is still held."""
    body = f'<header>{HEAD}</header><main id="main">{STOPS}{DRAWING}{WORDS}</main>'
    assert probed(desk, body) == [STOPPED]
    found = probed(desk, body, style=".contents { height: 600px; }")
    assert found[1:] == [STOPPED], found
    assert found[0].startswith(
        'the first thing that explains, <figure> "How it works", starts 890 px'
    ), found


def test_a_row_of_stops_in_a_bare_block_is_named(desk: Page) -> None:
    """The same links with no list or line round them are the same row."""
    bare = (
        '<div class="row"><a href="#why">01 why</a> <a href="#how">02 how</a> '
        '<a href="#cost">03 what it costs</a></div>'
    )
    assert probed(desk, composed(head=bare)) == [STOPPED]


def test_a_row_of_stops_drawn_inside_a_picture_is_named(desk: Page) -> None:
    """A link drawn in a picture gives its address as an object, where one in the words gives text.

    Read as text it threw, and the probe answered nothing for the whole page.
    """
    marks = " ".join(
        f'<a href="#{part}"><text x="{20 + 200 * at}" y="24">{at + 1:02} {part}</text></a>'
        for at, part in enumerate(("why", "how", "cost"))
    )
    drawn = f'<div class="row"><svg viewBox="0 0 640 44" role="img">{marks}</svg></div>'
    found = probed(desk, composed(head=drawn))
    assert len(found) == 1, found
    assert found[0].startswith(
        'the row of stops "01 why 02 how 03 cost" stands on the first screen'
    ), found


def test_a_row_of_stops_under_the_first_screen_is_left(desk: Page) -> None:
    """The first screen is what the verdict was on; a long page's closing links aren't it."""
    assert probed(desk, composed(foot=f'<p style="height: 900px">A long part.</p>{STOPS}')) == []


def test_a_line_of_pages_between_the_title_and_the_drawing_is_told_where_it_goes(
    desk: Page,
) -> None:
    """A site's pages aren't cut: they go above the title or under the page's words."""
    found = probed(desk, composed(head=PAGES))
    assert found == [
        (
            'the run of links "where it stands what it does the order" sits between the title '
            'and <figure> "How it works": a site\'s one line of pages goes above the title, or '
            "under the page's words"
        )
    ]


def test_key_help_between_the_title_and_the_drawing_is_named_twice(desk: Page) -> None:
    """A key line there is in the way and on the first screen, and each is said."""
    between, standing = probed(desk, composed(head=KEYS))
    said = 'the key help "j and k step from stop to stop, and ? li" '
    assert between.startswith(f"{said}sits"), between
    assert BETWEEN in between
    assert between.endswith(": move it into the Keys list"), between
    assert standing.startswith(said), standing
    assert ON_FIRST in standing


def test_the_switch_between_the_title_and_the_drawing_is_named_twice(desk: Page) -> None:
    found = probed(desk, composed(head=SWITCH))
    assert [line.split(":")[0] for line in found] == [
        f'the switch {BETWEEN} "How it works"',
        f"the switch {ON_FIRST}",
    ]


def test_key_help_and_the_switch_under_the_drawing_still_stand_on_the_first_screen(
    desk: Page,
) -> None:
    """Moved under the first drawing they were still too much: that is where he scanned them."""
    found = probed(desk, composed(under=KEYS + SWITCH))
    assert [ON_FIRST in line for line in found] == [True, True], found
    assert not any(BETWEEN in line for line in found), found


def test_key_help_under_the_first_screen_is_left_to_the_gate(desk: Page) -> None:
    """The first screen is all it measures; help.js names a line of key help anywhere."""
    assert probed(desk, composed(under=KEYS), style="figure { height: 700px; }") == []


def test_a_keys_list_not_yet_opened_takes_no_room(desk: Page) -> None:
    """The list ? opens holds every keycap and the switch, and draws nothing at rest."""
    keys = f'<dialog id="keys"><h2>Keys</h2><p><kbd>j</kbd> Next part</p>{SWITCH}</dialog>'
    assert probed(desk, composed() + keys) == []


def test_a_keys_list_drawn_open_at_rest_is_named(desk: Page) -> None:
    """A list the page opens by itself is key help and a switch on the first screen."""
    keys = f'<dialog id="keys" open><h2>Keys</h2><p><kbd>j</kbd> Next part</p>{SWITCH}</dialog>'
    found = probed(desk, keys + composed())
    assert [ON_FIRST in line for line in found] == [True, True], found


def test_a_keycap_in_the_pages_own_words_is_no_key_help(desk: Page) -> None:
    """A page about a tool's keys says them where it explains."""
    words = "<p>Press <kbd>q</kbd> to leave the pager.</p>"
    assert probed(desk, composed(foot=words)) == []


def test_a_keycap_on_a_control_is_that_controls_own(desk: Page) -> None:
    """A button that shows its key is no line of help, on a page of either kind."""
    finds = '<button type="button" class="row">Find <kbd>/</kbd></button>'
    assert probed(desk, composed(head=finds)) == []
    rows = '<ul role="listbox"><li role="option">The first row, as wide as its list.</li></ul>'
    body = (
        f'<header><h1>38 open, <em>6 moving.</em></h1>{finds}</header><main id="main">{rows}</main>'
    )
    assert probed(desk, body, kind=' data-kind="interface"') == []


def test_one_line_of_pages_above_the_title_passes(desk: Page) -> None:
    """A site of several pages names them in one line, ahead of its head."""
    assert probed(desk, PAGES + composed()) == []


def test_two_runs_of_links_on_the_first_screen_are_named(desk: Page) -> None:
    """A line of pages above the title and another under the drawing is navigation twice."""
    more = (
        '<p class="row"><a href="d.html">the record</a> <a href="e.html">the sources</a> '
        '<a href="f.html">the people</a></p>'
    )
    found = probed(desk, PAGES + composed(under=more), style="figure { height: 300px; }")
    assert len(found) == 1, found
    assert found[0].startswith("2 runs of links stand on the first screen ("), found
    assert found[0].endswith("one run of pages at most"), found


def test_a_line_among_what_frames_the_page_is_a_run_from_three_links(desk: Page) -> None:
    """Two links in a head's line are words that link; three that share a row are a run."""
    two = '<p class="row"><a href="d.html">the record</a> <a href="e.html">the sources</a></p>'
    three = two.replace("</p>", ' <a href="f.html">the people</a></p>')
    assert probed(desk, composed(head=two)) == []
    found = probed(desk, composed(head=three))
    assert len(found) == 1, found
    assert found[0].startswith('the run of links "the record the sources the people" sits'), found


def test_a_column_of_links_closing_the_page_is_no_run(phone: Page) -> None:
    """A foot's sources, one to a line, are a list to read down and not a row that wrapped."""
    sources = "".join(
        f'<li><a href="https://{name}.test/">source {name}</a></li>' for name in "abcd"
    )
    assert probed(phone, composed() + f"<footer><ul>{sources}</ul></footer>") == []


def test_a_nav_set_as_a_column_is_still_a_run(phone: Page) -> None:
    """A site's pages are one line that wraps to two at most, so a column of them is named."""
    pages = "".join(f'<li><a href="{name}.html">page {name}</a></li>' for name in "abc")
    found = probed(
        phone, composed() + f'<footer><nav aria-label="Pages"><ul>{pages}</ul></nav></footer>'
    )
    assert len(found) == 1, found
    assert "wraps to 3 lines" in found[0], found


def test_a_standing_line_of_linked_counts_is_no_run(desk: Page) -> None:
    """Each count may link down to what it counts: the line says where the page stands."""
    counts = (
        '<p class="standing"><a href="#open">38 open</a> · <a href="#moving">6 moving</a> · '
        '<a href="#waiting">2 waiting</a></p>'
    )
    body = composed().replace('<p class="standing">Where it stands.</p>', counts)
    assert counts in body, "the page's standing line wasn't replaced"
    assert probed(desk, body) == []


def test_a_run_of_links_wrapping_past_two_lines_is_named_wherever_it_sits(phone: Page) -> None:
    """Five pages of 150 px in a phone's 390 take three lines, under the page's words too."""
    links = " ".join(f'<a href="{name}.html">page {name}</a>' for name in "abcde")
    run = f'<nav aria-label="Pages"><p class="wraps">{links}</p></nav>'
    found = probed(phone, composed(foot=run))
    assert found == [
        (
            'the run of links "page a page b page c page d page e" wraps to 3 lines in a 390 px '
            "window: two at most, so cut it, or let its one line scroll sideways"
        )
    ]


def test_a_run_of_links_on_two_lines_passes(phone: Page) -> None:
    links = " ".join(f'<a href="{name}.html">page {name}</a>' for name in "abcd")
    run = f'<nav aria-label="Pages"><p class="wraps">{links}</p></nav>'
    assert probed(phone, composed(foot=run)) == []


def test_words_for_the_ear_alone_take_no_line(phone: Page) -> None:
    """A link's words kept for a screen reader are clipped to a pixel, wherever they're set."""
    heard = '<span class="sr" style="top: 100px">the page being read</span>'
    links = " ".join(f'<a href="{name}.html">page {name}</a>' for name in "abc")
    run = (
        '<nav aria-label="Pages" style="position: relative"><p class="wraps">'
        f'{links} <a href="d.html">page d{heard}</a></p></nav>'
    )
    assert probed(phone, composed(foot=run)) == []


def test_a_run_held_by_a_wrapper_with_no_box_still_takes_its_lines(phone: Page) -> None:
    """A display: contents wrapper draws no box to clip to, so its links are seen, not heard."""
    links = " ".join(f'<a href="{name}.html">page {name}</a>' for name in "abcde")
    held = f'<span style="display: contents; overflow: hidden">{links}</span>'
    run = f'<nav aria-label="Pages"><p class="wraps">{held}</p></nav>'
    found = probed(phone, composed(foot=run))
    assert [line.split(" in a ")[0] for line in found] == [
        'the run of links "page a page b page c page d page e" wraps to 3 lines'
    ]


def test_a_run_scrolling_sideways_in_its_own_line_passes(phone: Page) -> None:
    """The way out of a third line: one line that scrolls, as a site's places do on a phone."""
    links = " ".join(f'<a href="{name}.html">page {name}</a>' for name in "abcde")
    run = (
        '<nav aria-label="Pages"><p class="wraps" style="white-space: nowrap; overflow-x: auto">'
        f"{links}</p></nav>"
    )
    assert probed(phone, composed(foot=run)) == []


def test_the_kits_thread_of_pages_is_a_run_among_the_pages_words_too(phone: Page) -> None:
    """The kit's .pages is held wherever a page sets it, with no nav round it."""
    items = "".join(f'<li><a href="{name}.html">page {name}</a></li>' for name in "abcde")
    thread = f'<ol class="pages" style="display: flex; flex-wrap: wrap">{items}</ol>'
    found = probed(phone, composed(foot=thread))
    assert len(found) == 1, found
    assert "wraps to 3 lines" in found[0], found


def test_links_that_are_the_pages_own_rows_are_no_run(phone: Page) -> None:
    """An index lists what it holds as links, and that is what it's for."""
    rows = "".join(f'<li><a href="{name}.html">site {name}</a></li>' for name in "abcdef")
    assert probed(phone, composed(foot=f"<ul>{rows}</ul>")) == []


def test_a_strip_of_links_among_more_words_is_no_run(desk: Page) -> None:
    """The way home says where the page stands, in more words than it links."""
    strip = (
        '<nav class="row sites-strip"><a href="/">All your sites</a> · record · as of 11 '
        'December · asks nothing of you · <a href="index.md">its twin</a></nav>'
    )
    pages = (
        '<nav aria-label="Pages"><ol class="row pages"><li><a href="a.html">where it stands</a> '
        '<a href="b.html">what it does</a></li></ol></nav>'
    )
    assert probed(desk, strip + pages + composed(), style="figure { height: 300px; }") == []


def test_a_question_mark_drawn_as_a_keycap_is_no_key_help(desk: Page) -> None:
    """The mark may be set as the key it stands for, and is still the one quiet control."""
    capped = '<button type="button" class="help" aria-label="? Keys and look"><kbd>?</kbd></button>'
    body = composed().replace(CONTROL, capped)
    assert capped in body
    assert probed(desk, body) == []


def test_a_question_mark_larger_than_a_quiet_mark_is_named(desk: Page) -> None:
    found = probed(desk, composed(), style=".help { width: 120px; height: 60px; }")
    assert found == [
        (
            'the "?" control is 120 by 60 px: a quiet mark, 48 px each way at most, or its key '
            "beside the one word Keys, 48 px high at most"
        )
    ]


def test_the_word_keys_beside_its_key_runs_as_wide_as_it_is_set(desk: Page) -> None:
    """The head accepted on 11 December 2026 says "Keys" beside the key: wide, and one line."""
    worded = '<button type="button" class="help">Keys <kbd>?</kbd></button>'
    body = composed().replace(CONTROL, worded)
    assert worded in body
    assert probed(desk, body, style=".help { width: 120px; height: 44px; }") == []
    found = probed(desk, body, style=".help { width: 120px; height: 60px; }")
    assert len(found) == 1, found
    assert found[0].startswith('the "?" control is 120 by 60 px'), found


def test_an_interfaces_places_are_what_it_works_by(desk: Page) -> None:
    """A tracker's places and its ways of seeing are two runs, and neither is counted."""
    places = (
        '<nav class="row" aria-label="Places"><a href="#/triage">Triage</a> '
        '<a href="#/mine">Mine</a> <a href="#/open">Open</a></nav>'
    )
    waters = (
        '<p class="row waters"><a href="#/0">All</a> <a href="#/1">Harbour</a> '
        '<a href="#/2">Estuary</a></p>'
    )
    rows = '<ul role="listbox"><li role="option">The first row, as wide as its list.</li></ul>'
    body = f"{places}<header><h1>38 open, <em>6 moving.</em></h1>{waters}</header>"
    body += f'<main id="main">{rows}</main>'
    assert probed(desk, body, kind=' data-kind="interface"') == []


def test_an_outlines_rows_are_an_interfaces_own_words(desk: Page) -> None:
    """An outline opened in place is rows by their role alone, with no list round them."""
    rows = '<div role="tree"><div role="treeitem">core, three changes asking.</div></div>'
    body = f'<header><h1>Code</h1></header><main id="main">{rows}</main>'
    assert probed(desk, body, kind=' data-kind="interface"') == []


def test_an_interfaces_key_line_and_switch_are_named_as_any_pages(desk: Page) -> None:
    """The live sites' quiet row, until the kit moves it into the Keys list."""
    quiet = f'<div class="quiet">{KEYS}{SWITCH}</div>'
    rows = '<ul role="listbox"><li role="option">The first row, as wide as its list.</li></ul>'
    body = (
        f'<header><h1>Every Site, <em>Here</em></h1>{quiet}</header><main id="main">{rows}</main>'
    )
    found = probed(desk, body, kind=' data-kind="interface"')
    between = BETWEEN.removesuffix("<figure>")
    assert [between in line for line in found] == [True, True, False, False], found
    assert [ON_FIRST in line for line in found] == [False, False, True, True], found


def test_a_wide_window_holding_one_narrow_column_is_named(desk: Page) -> None:
    """At a desk the widest part spans half the window; a phone has no room to waste."""
    narrow = "body { width: 600px; margin: 0 auto; }"
    found = probed(desk, composed(), style=narrow)
    assert found == [
        (
            "the page's widest part is 600 px in a 1440 px window, under the 720 px a page's "
            "column spans at the least: set the page's column at the kit's measure, and every "
            "block on it"
        )
    ]
    assert probed(desk, composed(), style="body { width: 720px; margin: 0 auto; }") == []
    slim = "body { width: 180px; margin: 0 auto; } .mark { width: 100px; }"
    desk.set_viewport_size(PHONE)
    assert probed(desk, composed(), style=slim) == []


def test_a_wide_head_over_one_narrow_column_is_named(desk: Page) -> None:
    """A centred line's box is as wide as the window whatever it draws, so a head isn't counted."""
    body = f'<header>{HEAD}</header><main id="main">{DRAWING}{WORDS}</main>'
    found = probed(desk, body, style="main { width: 600px; margin: 0 auto; }")
    assert found == [
        (
            "the page's widest part is 600 px in a 1440 px window, under the 720 px a page's "
            "column spans at the least: set the page's column at the kit's measure, and every "
            "block on it"
        )
    ]


def test_a_drawing_is_measured_and_not_the_figure_round_it(desk: Page) -> None:
    """A figure as wide as the window round a drawing of 400 px draws 400 px."""
    small = "figure svg { width: 400px; margin: 0 auto; } main { width: 300px; margin: 0 auto; }"
    found = probed(desk, composed(), style=small)
    assert len(found) == 1, found
    assert found[0].startswith("the page's widest part is 400 px in a 1440 px window"), found


def test_words_are_measured_by_the_lines_they_set(desk: Page) -> None:
    """A heading left as wide as the window over a narrow column draws only its own words."""
    body = f'<header>{HEAD}</header><main id="main">{WORDS}</main>'
    assert probed(desk, body) == []
    found = probed(desk, body, style=f"main p {{ width: {COLUMN}px; margin: 0 auto; }}")
    assert len(found) == 1, found
    assert found[0].startswith("the page's widest part is "), found
    drawn = int(found[0].split()[5])
    assert MOST_OF_IT < drawn <= COLUMN, f"the words' lines measured {drawn} px of {COLUMN}"


def test_words_that_wrap_are_measured_by_the_box_they_fill(desk: Page) -> None:
    """A column of words alone at the kit's measure spans it, its lines' ragged ends and all."""
    body = f'<header>{HEAD}</header><main id="main">{WORDS}</main>'
    assert probed(desk, body, style="main p { width: 720px; margin: 0 auto; }") == []
    found = probed(desk, body, style="main p { width: 700px; margin: 0 auto; }")
    assert len(found) == 1, found
    assert found[0].startswith("the page's widest part is 700 px in a 1440 px window"), found


def test_short_lines_broken_by_hand_draw_only_themselves(desk: Page) -> None:
    """Two rows that reach nowhere near their box's far edge haven't wrapped to fill it."""
    broken = "<h2>Why</h2><p>One short line of it.<br>And a second.</p>"
    found = probed(desk, f'<header>{HEAD}</header><main id="main">{broken}</main>')
    assert len(found) == 1, found
    assert found[0].startswith("the page's widest part is "), found
    drawn = int(found[0].split()[5])
    assert drawn < TWO_SHORT_LINES, f"two short lines measured {drawn} px"


def test_words_that_wrap_are_measured_inside_their_boxs_padding(desk: Page) -> None:
    """A column made narrow by its own padding is as narrow as the words it sets."""
    body = f'<header>{HEAD}</header><main id="main">{WORDS}</main>'
    found = probed(desk, body, style="main p { padding-inline: 420px; }")
    assert len(found) == 1, found
    assert found[0].startswith("the page's widest part is 600 px in a 1440 px window"), found


def test_a_window_wider_than_a_desks_asks_no_wider_column(tab: Page) -> None:
    """Past 1440 px a column is still a line of prose wide: half a desk's window, no more."""
    tab.set_viewport_size({"width": 1920, "height": 1080})
    assert probed(tab, composed(), style="body { width: 720px; margin: 0 auto; }") == []
    found = probed(tab, composed(), style="body { width: 600px; margin: 0 auto; }")
    assert found == [
        (
            "the page's widest part is 600 px in a 1920 px window, under the 720 px a page's "
            "column spans at the least: set the page's column at the kit's measure, and every "
            "block on it"
        )
    ]


def test_things_side_by_side_are_measured_together(desk: Page) -> None:
    """A pair of drawings of 400 px each spans 800 px of the row they share."""
    pair = f'<div style="display: flex; justify-content: center">{DRAWING}{DRAWING}</div>'
    body = f'<header>{HEAD}</header><main id="main">{pair}<h2>Why</h2></main>'
    assert probed(desk, body, style="figure { width: 400px; }") == []
    found = probed(desk, body, style="figure { width: 300px; }")
    assert len(found) == 1, found
    assert found[0].startswith("the page's widest part is 600 px in a 1440 px window"), found


def test_an_interface_keeps_the_measure_its_rows_read_at(desk: Page) -> None:
    """The verdict was on a page to read; a list worked by its rows isn't held to half a window."""
    rows = '<ul role="listbox"><li role="option">The first row, as wide as its list.</li></ul>'
    body = f'<header><h1>Every Site, <em>Here</em></h1></header><main id="main">{rows}</main>'
    narrow = "main { width: 600px; margin: 0 auto; }"
    assert probed(desk, body, kind=' data-kind="interface"', style=narrow) == []
    assert len(probed(desk, body, style=narrow)) == 1


def test_a_page_left_scrolled_is_measured_from_its_top(desk: Page) -> None:
    """A reader's place on the page changes nothing about where its drawing starts."""
    body = composed(foot="<p style='height: 3000px'>A long part.</p>")
    page = (
        '<!doctype html><html lang="en-CA"><head><title>A page</title>'
        f"<style>{STYLE}h1 {{ height: 700px; }}</style></head><body>{body}</body></html>"
    )
    sent = "text/html; charset=utf-8"
    desk.route(ORIGIN, lambda route: route.fulfill(content_type=sent, body=page))
    desk.goto(ORIGIN)
    desk.evaluate("window.scrollTo(0, 2000)")
    found = desk.evaluate(PROBE)
    assert len(found) == 1, found
    assert found[0].startswith(
        'the first thing that explains, <figure> "How it works", starts 890 px down'
    ), found
    assert desk.evaluate("window.scrollY") == 0, "the probe left the page where it was scrolled"
