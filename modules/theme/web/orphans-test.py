"""The web-design skill's orphans probe, held to its cases in Chromium.

Each case sets a small paragraph or heading in a phone's 390 px window and
runs skill/orphans.js on it as a live page's test does, reading the line it
answers. A line break sets where each case's lines end, so the cases judge
the same lines whatever face the sandbox draws them in. The cases come from
the Aquifer site as its gate read it on 30 November 2026: a keycap beside
the field it submits, a link drawn as a column of two pieces, and a long
code word broken across lines, each read as a word alone when none was. The
probe's path comes from WEB_SKILL, as the check running this sets it, and
its browser from probe_browser.py, loaded as a plugin.
"""

import os
from pathlib import Path
from typing import TYPE_CHECKING

import pytest

if TYPE_CHECKING:
    from collections.abc import Iterator

    from playwright.sync_api import Browser, Page, ViewportSize

PROBE = (Path(os.environ["WEB_SKILL"]) / "orphans.js").read_text()
PHONE: ViewportSize = {"width": 390, "height": 844}
ORIGIN = "http://orphans.test/"
STYLE = "body { margin: 0; font: 16px serif; } main { width: 300px; }"


@pytest.fixture
def tab(browser: Browser) -> Iterator[Page]:
    """Open a fresh tab at a phone's width."""
    opened = browser.new_page(viewport=PHONE)
    yield opened
    opened.close()


def probed(tab: Page, body: str) -> list[str]:
    """Open `body` in a page's main and give what the probe answers."""
    page = f"<!doctype html><head><style>{STYLE}</style></head><body><main>{body}</main></body>"
    sent = "text/html; charset=utf-8"
    tab.route(ORIGIN, lambda route: route.fulfill(content_type=sent, body=page))
    tab.goto(ORIGIN)
    found = tab.evaluate(PROBE)
    assert isinstance(found, list), f"the probe answered {found!r}, not a list of lines"
    return [str(line) for line in found]


def test_a_paragraph_ending_on_one_word_is_named(tab: Page) -> None:
    """A paragraph's last line holding one word is named, with the word."""
    found = probed(tab, "<p>Several words sit on the first line<br>alone</p>")
    assert len(found) == 1
    assert found[0].startswith('1 block(s) end on a line holding one word alone, first "alone"')


def test_a_heading_ending_on_one_word_is_counted_as_one(tab: Page) -> None:
    """A heading left on one word is counted among the headings."""
    found = probed(tab, "<h2>Three words here<br>alone</h2>")
    assert len(found) == 1
    assert ", 1 of them heading(s)," in found[0], found


def test_two_words_on_the_last_line_pass(tab: Page) -> None:
    """A last line holding two words keeps each other company."""
    assert probed(tab, "<p>Several words sit on the first line<br>two words</p>") == []


def test_a_block_of_fewer_than_four_words_isnt_judged(tab: Page) -> None:
    """Two words a line apart are too few to balance."""
    assert probed(tab, "<p>Two<br>words</p>") == []


def test_code_and_its_full_stop_are_one_word(tab: Page) -> None:
    """Code and the stop after it strand together, named as one word."""
    found = probed(tab, "<p>Several words sit on the first line<br><code>name</code>.</p>")
    assert len(found) == 1
    assert 'first "name."' in found[0], found


def test_the_tail_of_a_word_broken_across_lines_isnt_alone(tab: Page) -> None:
    """A code word too long for its line ends where it was broken, not alone.

    The site's sandbox names, broken anywhere to fit a phone, read as words
    stranded on 30 November 2026.
    """
    long = "p-1234/alice/web" + "b" * 40
    body = f'<p style="overflow-wrap: anywhere">Read the sandbox name as <code>{long}</code></p>'
    assert probed(tab, body) == []


def test_a_flex_childs_piece_is_judged_alone(tab: Page) -> None:
    """A link drawn as a column judges each piece as a block of its own.

    A /how/ row's state, drawn under its description, read as its one word
    alone on 30 November 2026.
    """
    body = (
        '<ul><li><a href="#" style="display: flex; flex-direction: column">'
        "<span>The API server and etcd hold<br>every record it keeps</span>"
        "<span>weaker</span></a></li></ul>"
    )
    assert probed(tab, body) == []


def test_a_field_on_the_last_line_keeps_its_words_company(tab: Page) -> None:
    """A keycap beside the field it submits isn't alone."""
    body = (
        "<p>Type the name of the sandbox<br>"
        '<input aria-label="Name" style="width: 120px"> <kbd>↵</kbd></p>'
    )
    assert probed(tab, body) == []


def test_an_empty_box_on_the_last_line_is_no_company(tab: Page) -> None:
    """A blank inline box draws nothing a reader reads, so the keycap is alone."""
    body = (
        "<p>Type the name of the sandbox<br>"
        '<span style="display: inline-block; width: 120px"></span> <kbd>↵</kbd></p>'
    )
    found = probed(tab, body)
    assert len(found) == 1
    assert 'first "↵"' in found[0], found
