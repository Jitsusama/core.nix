"""The web-design skill's first probe (skill/gate.js), held to its masthead's mark in Chromium.

A page on the live sites' head draws its mark just before the head rather
than in it, so the probe counts the one element before the first <header>
as its masthead too. Each case opens a small page whose masthead holds a
mark or doesn't, runs the probe on it as a live page's test does
(live_page.py's PAGE_CHECKS), and reads only whether its answer asks for
the mark, since a page this small lacks much else the probe asks for. The
cases pin that rule from both sides: a mark in the head or just before it
passes, and one only further up, only in a skip link just before the head,
or only in the switch's icons, fails. Three more pin what the probe
reads as prose under its reading size: words shown, words held by a
wrapper that draws no box, and not words kept for the ear. Two more pin
which headings it asks a figure of: a part's, and never the name of the
card of keys, which is no part of the page. The
probe's path comes from WEB_SKILL, as the check running this sets it, and
its browser and tab from probe_browser.py, loaded as a plugin.
"""

from typing import TYPE_CHECKING

from probe_browser import text_of

if TYPE_CHECKING:
    from playwright.sync_api import Page

PROBE = text_of("gate.js")
ORIGIN = "http://gate.test/"
# What the probe says while the masthead holds no mark of the site's.
NO_MARK = "the site's mark, drawn as inline SVG in the first <header> or just before it"
MARK = '<svg viewBox="0 0 16 16" aria-hidden="true"><circle cx="8" cy="8" r="6"/></svg>'
SWITCH = f'<div role="radiogroup" aria-label="Theme"><button role="radio">{MARK}</button></div>'
SKIP = '<a class="skip" href="#main">Skip to the page</a>'


def probed(tab: Page, body: str) -> list[str]:
    """Open a page whose body is `body`, and give what the probe answers.

    The page comes by a real navigation, as a live page does, and every
    other address it asks for is answered as missing, so none waits on a
    name nothing serves.
    """
    page = f'<!doctype html><html lang="en-CA"><head><title>A page</title></head><body>{body}'
    sent = "text/html; charset=utf-8"
    tab.route("**/*", lambda route: route.fulfill(status=404, body=""))
    tab.route(ORIGIN, lambda route: route.fulfill(content_type=sent, body=page))
    tab.goto(ORIGIN)
    return list(tab.evaluate(PROBE))


def masthead(before: str, inside: str) -> str:
    """Give a body with `before` ahead of its first header, which holds `inside` and the switch."""
    return f'{before}<header><h1>A page</h1>{inside}{SWITCH}</header><main id="main"></main>'


def test_a_mark_in_the_head_passes(tab: Page) -> None:
    assert NO_MARK not in probed(tab, masthead(SKIP, MARK))


def test_a_mark_drawn_just_before_the_head_passes(tab: Page) -> None:
    """The live sites' head: the skip link, then the mark, then the head of parts alone."""
    assert NO_MARK not in probed(tab, masthead(SKIP + MARK, ""))


def test_a_mark_inside_the_element_just_before_the_head_passes(tab: Page) -> None:
    assert NO_MARK not in probed(tab, masthead(f'{SKIP}<a href="/">{MARK}</a>', ""))


def test_an_element_just_before_the_head_with_no_mark_fails(tab: Page) -> None:
    """Only the one element before the head counts, so a mark further up stands in for none.

    Here the element just before the head is a skip link, and the drawing
    sits ahead of it, as a banner's would.
    """
    assert NO_MARK in probed(tab, masthead(MARK + SKIP, ""))


def test_a_mark_two_elements_before_the_head_fails(tab: Page) -> None:
    """A drawing with a banner between it and the head is no mark of the head's."""
    assert NO_MARK in probed(tab, masthead(f"{SKIP}{MARK}<p>A banner</p>", ""))


def test_a_mark_only_in_a_skip_link_just_before_the_head_fails(tab: Page) -> None:
    """A skip link's icon is no mark, though the skip link is the element just before the head.

    A page built to the skill with no wrapper puts its skip link there.
    """
    skip = f'<a class="skip" href="#main">{MARK}Skip to the page</a>'
    assert NO_MARK in probed(tab, masthead(skip, ""))


def test_a_mark_only_in_an_in_page_link_just_before_the_head_fails(tab: Page) -> None:
    """A link to a part of the page skips to it, whatever its class, so its icon is no mark."""
    skip = f'<a href="#main">{MARK}Skip to the page</a>'
    assert NO_MARK in probed(tab, masthead(skip, ""))


def test_a_mark_only_in_a_skip_link_inside_the_element_before_the_head_fails(
    tab: Page,
) -> None:
    """A wrapper just before the head lends no mark to a skip link's icon it holds."""
    wrapper = f'<div class="top"><a class="skip" href="#main">{MARK}Skip</a></div>'
    assert NO_MARK in probed(tab, masthead(wrapper, ""))


def test_the_switchs_icons_are_no_mark(tab: Page) -> None:
    """A head whose only drawings are the theme switch's icons has no mark of the site's."""
    assert NO_MARK in probed(tab, masthead(SKIP, ""))


def test_a_page_with_no_head_has_no_mark(tab: Page) -> None:
    assert NO_MARK in probed(tab, f'{MARK}<main id="main"><h1>A page</h1></main>')


def figures_asked(tab: Page, body: str) -> list[str]:
    """Give the headings the probe asks a figure for, on a page to read whose body is `body`."""
    return [line for line in probed(tab, body) if line.startswith("a figure for")]


CARD = '<div id="keys" popover><h2>Keys</h2><dl><dt><kbd>j</kbd></dt><dd>Next part</dd></dl></div>'


def test_a_part_with_no_figure_is_asked_for_one(tab: Page) -> None:
    part = '<main id="main"><section><h2>A Part</h2><p>Words alone.</p></section></main>'
    assert figures_asked(tab, part) == [
        'a figure for "A Part", or data-figure="why" on its section'
    ]


def test_the_card_of_keys_is_asked_for_no_figure(tab: Page) -> None:
    """The card is named Keys by a heading, and waits over the page: it explains no part of it."""
    part = '<main id="main"><section><h2>A Part</h2><table><tr><td>1</td></tr></table></section>'
    assert figures_asked(tab, f"{part}</main>{CARD}") == []


def small_prose(tab: Page, words: str) -> list[str]:
    """Give what the probe says of prose under its reading size, where `words` are the page's."""
    found = probed(tab, f'<main id="main" style="font-size: 16px">{words}</main>')
    return [line.split(",")[0] for line in found if line.startswith("prose set at")]


def test_prose_under_the_reading_size_is_named(tab: Page) -> None:
    words = '<p style="font-size: 12px">Twelve</p>'
    assert small_prose(tab, words) == ['prose set at 12.0 px ("Twelve")']


def test_small_prose_held_by_a_wrapper_with_no_box_is_still_read(tab: Page) -> None:
    """A display: contents wrapper has no box to clip to, so its overflow hides nothing.

    The words sit in a block, whose width is the page's: a check's sandbox has no font, and a
    run of words in line has no width there.
    """
    words = (
        '<p style="display: contents; overflow: hidden">'
        '<span style="display: block; font-size: 12px">Twelve</span></p>'
    )
    assert small_prose(tab, words) == ['prose set at 12.0 px ("Twelve")']


def test_small_words_kept_for_the_ear_are_no_prose(tab: Page) -> None:
    """Words clipped to a pixel for a screen reader are never read by eye, whatever their size."""
    heard = (
        '<p>Read by eye <span style="position: absolute; width: 1px; height: 1px; '
        'overflow: hidden; clip-path: inset(50%); font-size: 12px">and by ear</span></p>'
    )
    assert small_prose(tab, heard) == []
