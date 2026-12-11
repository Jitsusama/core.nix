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
a list not yet opened, one run of links or two, a run on two lines or three,
and a wide window's widest part over half of it or under. The probe's path
comes from WEB_SKILL, as the check running this sets it, and its browser
from probe_browser.py, loaded as a plugin.
"""

import os
from pathlib import Path
from typing import TYPE_CHECKING

import pytest

if TYPE_CHECKING:
    from playwright.sync_api import Page, ViewportSize

PROBE = (Path(os.environ["WEB_SKILL"]) / "first.js").read_text()
ORIGIN = "http://first.test/"
DESK: ViewportSize = {"width": 1440, "height": 900}
PHONE: ViewportSize = {"width": 390, "height": 844}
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
WORDS = '<h2 id="why">Why</h2><p>The first of the page\'s own words.</p>'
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
# The head's parts above the drawing take 330 px with the eyebrow's line.
BETWEEN = "sits between the title and <figure>"
ON_FIRST = "stands on the first screen"


@pytest.fixture
def desk(tab: Page) -> Page:
    """Give the case's fresh tab the size of a desk's window."""
    tab.set_viewport_size(DESK)
    return tab


@pytest.fixture
def phone(tab: Page) -> Page:
    """Give the case's fresh tab the size of a phone's window."""
    tab.set_viewport_size(PHONE)
    return tab


def probed(tab: Page, body: str, kind: str = "", style: str = "") -> list[str]:
    """Open `body` as a page of `kind` and give what the probe answers."""
    page = (
        f'<!doctype html><html lang="en-CA"{kind}><head><title>A page</title>'
        f"<style>{STYLE}{style}</style></head><body>{body}</body></html>"
    )
    sent = "text/html; charset=utf-8"
    tab.route(ORIGIN, lambda route: route.fulfill(content_type=sent, body=page))
    tab.goto(ORIGIN)
    found = tab.evaluate(PROBE)
    assert isinstance(found, list), f"the probe answered {found!r}, not a list of lines"
    return [str(line) for line in found]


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
    found = probed(desk, composed(head=STOPS))
    assert found == [
        (
            'the run of links "01 why 02 how 03 what it costs" sits between the title and '
            '<figure> "How it works": move it under the page\'s words, or into the Keys list'
        )
    ]


def test_key_help_between_the_title_and_the_drawing_is_named_twice(desk: Page) -> None:
    """A key line there is in the way and on the first screen, and each is said."""
    between, standing = probed(desk, composed(head=KEYS))
    said = 'the key help "j and k step from stop to stop, and ? li" '
    assert between.startswith(f"{said}sits"), between
    assert BETWEEN in between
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


def test_one_line_of_pages_above_the_title_passes(desk: Page) -> None:
    """A site of several pages names them in one line, ahead of its head."""
    pages = (
        '<nav aria-label="Pages"><ol class="row pages"><li><a href="a.html">where it stands</a> '
        '<a href="b.html">what it does</a> <a href="c.html">the order</a></li></ol></nav>'
    )
    assert probed(desk, pages + composed()) == []


def test_two_runs_of_links_on_the_first_screen_are_named(desk: Page) -> None:
    """A line of pages and a row of stops both in sight is navigation twice."""
    pages = (
        '<nav aria-label="Pages"><ol class="row pages"><li><a href="a.html">where it stands</a> '
        '<a href="b.html">what it does</a></li></ol></nav>'
    )
    found = probed(desk, pages + composed(under=STOPS), style="figure { height: 300px; }")
    assert len(found) == 1, found
    assert found[0].startswith("2 runs of links stand on the first screen ("), found
    assert found[0].endswith("one run of pages at most, and none on a page read in one scroll"), (
        found
    )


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


def test_a_strip_of_one_link_among_words_is_no_run(desk: Page) -> None:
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
        'the "?" control is 120 by 60 px: a quiet mark, 48 px each way at most, with no words'
    ]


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
            "the page's widest part is 600 px in a 1440 px window, under half of it: give its "
            "drawings, tables and things side by side the wide line"
        )
    ]
    assert probed(desk, composed(), style="body { width: 720px; margin: 0 auto; }") == []
    slim = "body { width: 180px; margin: 0 auto; } .mark { width: 100px; }"
    desk.set_viewport_size(PHONE)
    assert probed(desk, composed(), style=slim) == []


def test_a_page_left_scrolled_is_measured_from_its_top(desk: Page) -> None:
    """A reader's place on the page changes nothing about where its drawing starts."""
    body = composed(foot="<p style='height: 3000px'>A long part.</p>")
    page = (
        '<!doctype html><html lang="en-CA"><head><title>A page</title>'
        f"<style>{STYLE}</style></head><body>{body}</body></html>"
    )
    sent = "text/html; charset=utf-8"
    desk.route(ORIGIN, lambda route: route.fulfill(content_type=sent, body=page))
    desk.goto(ORIGIN)
    desk.evaluate("window.scrollTo(0, 2000)")
    assert desk.evaluate(PROBE) == []
    assert desk.evaluate("window.scrollY") == 0
