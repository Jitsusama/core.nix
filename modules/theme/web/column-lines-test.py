"""The column probe's lines (skill/column.js): a button, a chip, and the page left as found.

A button or a chip is one line and no block of a column: it may begin on
the column's left edge, end on its right or sit on its axis, as one line
of words may, and alone in a line of a grid it may stand on an edge of
what stands side by side there. Each case is what a council's round on
the probe found it misread, from 15 December 2026 on: a link drawn as a
button taken for a block, a framed note passed as a chip, a button whose
label sits in a box of its own, a control set to a width, a chip's mark
and its least width, buttons that wrap one to a line, a ring drawn at
rest passed as no frame, and the page not left as it was found once the
probe had asked how wide a box would be left to itself. The page each
case opens comes from column_page.py, and its browser and tab from
probe_browser.py, loaded as a plugin.
"""

import os
from pathlib import Path
from typing import TYPE_CHECKING

from column_page import CARD, STYLE, WORDS, drawing, read
from probe_browser import answered

if TYPE_CHECKING:
    from playwright.sync_api import Page

BUTTON = "gap: 8px; padding: 8px 16px; border: 1px solid"


def test_the_probe_run_without_seen_js_says_so_and_measures_nothing(desk: Page) -> None:
    """The probe asks seen.js where each box is laid: run alone it names what it lacks."""
    alone = (Path(os.environ["WEB_SKILL"]) / "column.js").read_text()
    found = answered(desk, alone, STYLE, f"<main><p>{WORDS}</p></main>", "")
    assert found == [
        "this probe run after seen.js, which measures each box for it: nothing was measured"
    ], found


def test_a_button_or_a_chip_set_in_a_line_is_no_block_of_the_page(desk: Page) -> None:
    """A link drawn as a button lays out its own insides and is still a run of words."""
    button = "display: inline-flex; gap: 8px; padding: 8px 16px; border: 1px solid"
    plain = f'<div><a href="/next" style="{button}">Read on</a></div>'
    assert read(desk, f"<p>{WORDS}</p>{plain}") == []
    mark = '<svg width="16" height="16"><rect width="9" height="9"/></svg>'
    marked = f'<div><a href="/next" style="{button}">{mark}<span>Read on</span></a></div>'
    assert read(desk, f"<p>{WORDS}</p>{marked}") == []


def test_a_link_alone_in_a_row_and_a_bands_own_line_are_no_blocks(desk: Page) -> None:
    """A link set at a row's end and a line a band says itself are no second widths."""
    link = '<div style="display: flex; justify-content: flex-end"><a href="/next">Read on</a></div>'
    assert read(desk, f"<p>{WORDS}</p>{link}") == []
    band = "max-inline-size: none; margin-inline: -16px; background: #eee; text-align: center"
    assert read(desk, f'<p>{WORDS}</p><div style="{band}">Read on 15 December.</div>') == []


def test_a_button_alone_in_a_row_is_a_line_on_the_columns_edge(desk: Page) -> None:
    """A frame holding one line and no block is a control: on an edge of the column it passes."""
    button = '<a href="/next" style="padding: 8px 16px; border: 1px solid">Read on</a>'
    for where in ("flex-start", "center", "flex-end"):
        row = f'<div style="display: flex; justify-content: {where}">{button}</div>'
        assert read(desk, f"<p>{WORDS}</p>{row}") == [], where
    # Set 40 px in from the column's edge it is a second edge, as a line of words is.
    inset = f'<div style="display: flex; padding-inline-start: 40px">{button}</div>'
    found = read(desk, f"<p>{WORDS}</p>{inset}")
    assert len(found) == 1, found
    assert found[0].startswith('a frame ("Read on") is '), found
    # A frame that holds a paragraph is a block of the page however short its line.
    note = f'<div style="display: flex"><div style="border: 1px solid"><p>{CARD}</p></div></div>'
    assert [line.split(" (")[0] for line in read(desk, f"<p>{WORDS}</p>{note}")] == ["a frame"]


def test_a_framed_note_set_to_a_width_of_its_own_is_no_chip(desk: Page) -> None:
    """A chip is as wide as what it holds: a note 480 px wide is a frame, however short its line."""
    note = '<div style="background: #eee; max-inline-size: 480px; padding: 8px">A short note.</div>'
    found = read(desk, f"<p>{WORDS}</p>{note}")
    assert len(found) == 1, found
    assert found[0].startswith('a frame ("A short note.") is 480 px wide, 480 px in'), found
    chip = '<div style="background: #eee; inline-size: fit-content; padding: 4px 12px">Draft</div>'
    assert read(desk, f"<p>{WORDS}</p><div>{chip}</div>") == []


def test_a_button_whose_label_sits_in_a_box_of_its_own_is_a_line(desk: Page) -> None:
    """A button that lays out a mark and a label holds no block: on the column's edge it passes."""
    for mark in ("", drawing("16px", 16)):
        button = f'<a href="/next" style="display: flex; {BUTTON}">{mark}<span>Read on</span></a>'
        assert read(desk, f'<p>{WORDS}</p><div style="display: flex">{button}</div>') == [], mark


def test_a_control_is_one_line_at_whatever_width_it_is_set(desk: Page) -> None:
    """A link drawn as a button 240 px wide is a control; one with no frame is read by its words."""
    wide = "display: block; inline-size: 240px; background: #eee; padding: 8px"
    over = "display: block; margin-inline: -8px; padding-inline: 8px"
    link = '<p>{}</p><div><a href="/next" style="{}">Read on.</a></div>'
    for style in (wide, over):
        assert read(desk, link.format(WORDS, style)) == [], style


def test_a_chip_is_measured_with_its_mark_and_no_least_width(desk: Page) -> None:
    """A chip's drawn mark is part of its width; a note kept at a least width is a frame."""
    drawn = 'content: ""; display: inline-block; inline-size: 12px; margin-inline-end: 8px;'
    mark = f" .chip::before {{ {drawn} }}"
    chip = "background: #eee; inline-size: fit-content; padding: 4px 12px"
    marked = f'<div><div class="chip" style="{chip}">Draft</div></div>'
    assert read(desk, f"<p>{WORDS}</p>{marked}", mark) == []
    least = f'<div><div style="{chip}; min-inline-size: 160px; transition: 1s">Draft</div></div>'
    found = read(desk, f"<p>{WORDS}</p>{least}")
    assert [line[:17] for line in found] == ['a frame ("Draft")'], found


def test_buttons_that_wrap_one_to_a_line_stagger_no_column(desk: Page) -> None:
    """A lone button in a row's line is a line of the row, whatever the widths of the others."""
    link = f'<a href="/" style="flex: none; inline-size: {{}}px; {BUTTON}">Go</a>'
    links = "".join(link.format(wide) for wide in (300, 300, 400, 500))
    row = f'<div style="display: flex; flex-wrap: wrap; gap: 8px">{links}</div>'
    assert read(desk, f"<p>{WORDS}</p>{row}") == []
    pushed = row.replace("inline-size: 500px", "inline-size: 500px; margin-inline-start: 40px")
    found = read(desk, f"<p>{WORDS}</p>{pushed}")
    assert [line[:14] for line in found] == ['a frame ("Go")'], found


def test_the_probe_leaves_the_page_as_it_found_it(desk: Page) -> None:
    """Asking how wide a box would be left to itself writes on its style, and puts it back."""
    styled = '<div style="background-color: #eee; inline-size: 300px">Draft</div>'
    note = " .note { background-color: #eee; inline-size: 300px; }"
    found = read(desk, f'<p>{WORDS}</p><div>{styled}<div class="note">Draft</div></div>', note)
    assert [line[-21:] for line in found] == [" (and 1 more like it)"], found
    kept = "(one) => [one.getAttribute('style'), one.style.length]"
    seen = desk.evaluate(f"[...document.querySelectorAll('main div')].map({kept})")
    assert seen == [[None, 0], ["background-color: #eee; inline-size: 300px", 2], [None, 0]], seen


def test_a_button_drawn_by_a_picture_is_read_by_its_box_and_an_unseen_ring_is_none(
    desk: Page,
) -> None:
    """A gradient draws a button's frame as a colour does; a ring that draws nothing is none."""
    button = '<a href="/next" style="padding: 8px 16px; background-image: {}">Read on</a>'
    for where in ("flex-start", "center", "flex-end"):
        drawn = button.format("linear-gradient(#eee, #ddd)")
        row = f'<div style="display: flex; justify-content: {where}">{drawn}</div>'
        assert read(desk, f"<p>{WORDS}</p>{row}") == [], where
    over = "display: block; margin-inline: -8px; padding-inline: 8px"
    for ring in ("2px solid transparent", "0 solid", "2px none"):
        link = f'<div><a href="/next" style="{over}; outline: {ring}">Read on.</a></div>'
        assert read(desk, f"<p>{WORDS}</p>{link}") == [], ring


def test_a_ring_or_a_shadow_a_control_draws_at_rest_is_its_frame(desk: Page) -> None:
    """A link ringed whatever holds focus is read by its box: 8 px past the column it is named."""
    over = "display: block; margin-inline: -8px; padding-inline: 8px"
    for ring in ("outline: 2px solid", "box-shadow: 0 0 0 1px"):
        link = f'<div><a href="/next" style="{over}; {ring}">Read on.</a></div>'
        found = read(desk, f"<p>{WORDS}</p>{link}")
        assert len(found) == 1, (ring, found)
        assert found[0].startswith('a frame ("Read on.") is 736 px wide, 352 px in'), (ring, found)


def test_a_ring_or_a_shadow_a_control_holds_focus_under_is_no_frame(desk: Page) -> None:
    """One drawn under focus may be kept for focus alone: the link is read by its words."""
    over = "display: block; margin-inline: -8px; padding-inline: 8px"
    focus = "<script>document.querySelector('main a').focus()</script>"
    link = f'<div><a href="/next" style="{over}">Read on.</a></div>{focus}'
    for ring in ("outline: 2px solid", "box-shadow: 0 0 0 1px"):
        assert read(desk, f"<p>{WORDS}</p>{link}", f" a:focus {{ {ring}; }}") == [], ring
        held = "getComputedStyle(document.activeElement)"
        seen = desk.evaluate(f"[{held}.outlineStyle, {held}.boxShadow]")
        assert seen != ["none", "none"], f"{ring}: the link held no focus, so no ring was drawn"


def test_a_button_alone_under_a_pair_is_a_line_on_an_edge_of_theirs(desk: Page) -> None:
    """Under cells side by side a lone button may begin or end where one of them does."""
    pair = f"<p>{CARD}</p><p>{CARD}</p>"
    button = f'<a href="/next" style="grid-column: {{}}; justify-self: {{}}; {BUTTON}">Send</a>'
    for track, end in ((2, "start"), (1, "end"), (1, "start"), (2, "end")):
        row = f'<div class="cards">{pair}{button.format(track, end)}</div>'
        assert read(desk, f"<p>{WORDS}</p>{row}") == [], (track, end)
    # Or where the words inside one of them do: each cell here sets its own 16 px in.
    cell = '<div style="padding-inline: 16px; justify-self: {}">{}</div>'
    sized = f'<a href="/next" style="display: block; {BUTTON}">Send</a>'
    padded = cell.format("stretch", f"<p>{CARD}</p>") * 2 + cell.format("start", sized)
    assert read(desk, f'<p>{WORDS}</p><div class="cards">{padded}</div>') == [], "padded cells"
    # Set 40 px into its track it begins where nothing does, and is named.
    astray = button.format(2, "start; margin-inline-start: 40px")
    found = read(desk, f'<p>{WORDS}</p><div class="cards">{pair}{astray}</div>')
    assert [line[:16] for line in found] == ['a frame ("Send")'], found
    # Words are no button: one line of them begun on the second cell's edge is named.
    whole = f'<p style="grid-column: 1 / -1">{WORDS}</p>'
    line = '<p style="grid-column: 2; justify-self: start">A line.</p>'
    found = read(desk, f'<p>{WORDS}</p><div class="cards">{pair}{whole}{line}</div>')
    assert [each[:17] for each in found] == ['words ("A line.")'], found


def test_a_chip_or_a_bare_control_under_a_pair_is_a_line_on_their_edge(desk: Page) -> None:
    """A chip, a link and a label with no frame may each begin where the second cell does."""
    pair = f"<p>{CARD}</p><p>{CARD}</p>"
    placed = "grid-column: 2; justify-self: start"
    chip = f'<div style="{placed}; background: #eee; padding: 4px 12px{{}}">Draft</div>'
    lone = (
        chip.format(""),
        f'<a href="/next" style="{placed}">Read on</a>',
        f'<label style="{placed}">Read on</label>',
    )
    for line in lone:
        assert read(desk, f'<p>{WORDS}</p><div class="cards">{pair}{line}</div>') == [], line
    # Set 40 px into its track the chip begins where nothing does, and is named.
    astray = chip.format("; margin-inline-start: 40px")
    found = read(desk, f'<p>{WORDS}</p><div class="cards">{pair}{astray}</div>')
    assert [line[:17] for line in found] == ['a frame ("Draft")'], found


def test_a_width_the_page_sets_as_important_is_still_asked_free(desk: Page) -> None:
    """A sheet's important width yields to the probe's ask: a wide note is still a frame."""
    note = " .note { background: #eee; padding: 8px; inline-size: 480px !important; }"
    found = read(desk, f'<p>{WORDS}</p><div><div class="note">A short note.</div></div>', note)
    assert [line[:24] for line in found] == ['a frame ("A short note."'], found
    chip = " .chip { background: #eee; padding: 4px 12px; inline-size: fit-content !important; }"
    assert read(desk, f'<p>{WORDS}</p><div><div class="chip">Draft</div></div>', chip) == []


def test_a_frame_with_no_style_to_write_on_is_measured_as_it_stands(desk: Page) -> None:
    """An element of a kind a script named has no style to ask through: it is a frame."""
    made = "const note = document.createElementNS('urn:example', 'note');"
    put = "note.textContent = 'A short note.'; document.querySelector('main div').append(note);"
    sheet = " note { display: block; background: #eee; inline-size: 480px; }"
    found = read(desk, f"<p>{WORDS}</p><div></div><script>{made} {put}</script>", sheet)
    assert [line[:24] for line in found] == ['a frame ("A short note."'], found
    assert desk.evaluate("document.querySelector('note').style === undefined") is True


def test_a_least_width_that_moves_is_asked_and_left_at_rest(desk: Page) -> None:
    """A box whose least width moves by a transition is put back with no motion begun."""
    note = "background: #eee; inline-size: fit-content; padding: 4px 12px; min-inline-size: 160px"
    found = read(desk, f'<p>{WORDS}</p><div><div style="{note}; transition: 9s">Draft</div></div>')
    assert [line[:17] for line in found] == ['a frame ("Draft")'], found
    box = "document.querySelector('main div div')"
    moving = "document.getAnimations().length"
    seen = desk.evaluate(f"[getComputedStyle({box}).minInlineSize, {moving}]")
    assert seen == ["160px", 0], seen


def test_a_style_left_open_swallows_nothing_the_probe_asks(desk: Page) -> None:
    """A note whose own style ends in an open bracket is still measured free of its width."""
    note = "background: #eee; max-inline-size: 480px; padding: 8px; --kept: ("
    found = read(desk, f'<p>{WORDS}</p><div style="{note}">A short note.</div>')
    assert [line[:24] for line in found] == ['a frame ("A short note."'], found
    kept = desk.evaluate("document.querySelector('main div').getAttribute('style')")
    assert kept == note, f"the note's own style was left as {kept!r}"
