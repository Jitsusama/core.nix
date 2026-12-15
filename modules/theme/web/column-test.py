"""The web-design skill's column probe (skill/column.js), held to its one column in Chromium.

Each case serves a small page to read and runs the probe on it as the gate
does, reading the lines it answers. The probe names each block of a page
that leaves the column its words are set on: words, a table, a drawing,
things side by side, a frame. The first case is the miss that made it: on
15 December 2026 a page stood its words 550 px wide in the middle of the
window, a row of cards on a line wider than they by 180 px a side, and
the last card alone in that row with the rest of it blank, and no probe
said a word. "i don't like how our web design skill leaves
text/table/image widths staggered" (2026-12-15). The rule is pinned from
both sides: what sits on the column, what is composed on its axis and what
runs across the whole window pass. A council's round on the probe as it
first stood found what it let by, each a case here: a row of cards marked
up as a list, a row whose cards don't start level, a row set inline, a
sheet, a box that clips and one with no box of its own round the whole
page, a main with nothing to measure, and a phone, where a frame on the
column was looked into and a table short of it passed as the window's
own; a note, a head or a floated drawing among the page's words, each
freed by its tag alone; and how the column is chosen, held by no case.
A fourth round found what a share of the page's letters let by or refused
wrongly, and the probe was laid again on one rule: each box that draws
edges of its own (a frame, a cell of things side by side, a part that
scrolls) holds a column of its own, measured as the page's is. A fifth
round read that cut and found what a box still hid or was wrongly refused
for: a cell walked into before it was read as a block, words set straight
in a box, a wrapper that could scroll and had nothing to, a table set in
a line, a framed note passed as a chip, and a line read in other
coordinates than a box. Three rounds more found a page's grid freed by
one pair side by side, buttons and chips misread, words set straight in
main weighing nothing and a page not left as it was found. Their cases
close the file. The probe's text comes from WEB_SKILL, as the check
running this sets it, and its browser and tab from probe_browser.py,
loaded as a plugin.
"""

from typing import TYPE_CHECKING

import pytest
from probe_browser import answered, text_of

if TYPE_CHECKING:
    from playwright.sync_api import Page

PROBE = text_of("column.js")
# A column 720 px wide in the middle of the window, as the kit's measure
# sets one at a desk, and 16 px in from a phone's edges.
COLUMN = 720
STYLE = (
    "body { margin: 0; font: 20px/1.5 sans-serif; } main { padding-inline: 16px; }"
    " main > *, .on { box-sizing: border-box; max-inline-size: 720px; margin-inline: auto; }"
    " table { inline-size: 100%; border-collapse: collapse; } svg { display: block; }"
    " .cards { display: grid; grid-template-columns: repeat(2, 1fr); gap: 16px; }"
    " .cards > * { margin: 0; }"
)
WORDS = "A sandbox granted the cache fetched from it and reached nothing else at all. " * 3
CARD = "The reviewer asks whether the change does what was asked of it."
TABLE = "<table><tr><th>Kind</th><th>Count</th></tr><tr><td>Reads</td><td>12</td></tr></table>"
SIDE_BY_SIDE = "things side by side"
ON_THE_COLUMN = f"where the page's column is {COLUMN} px wide, 360 px in"


def drawing(width: str, height: int = 200) -> str:
    """Give a drawing `width` across and `height` px tall."""
    size = f"inline-size: {width}; block-size: {height}px"
    return f'<svg style="{size}"><rect width="9" height="9"/></svg>'


def cards(count: int) -> str:
    """Give a row of `count` cards, two to a line."""
    return f'<div class="cards">{"".join(f"<p>{CARD}</p>" for _ in range(count))}</div>'


def read(tab: Page, body: str, style: str = "", kind: str = "") -> list[str]:
    """Open `body` as a page's main under the column's style, and give what the probe answers."""
    return answered(tab, PROBE, STYLE + style, f"<main>{body}</main>", kind)


def test_the_page_of_15_december_is_named_for_its_row_and_its_lone_card(desk: Page) -> None:
    """Words 550 px wide, a row of cards 180 px wider a side, and the third card alone."""
    style = " main > p { max-inline-size: 550px; } main > .cards { max-inline-size: 910px; }"
    found = read(desk, cards(3) + f"<p>{WORDS}</p><p>{WORDS}</p>", style)
    assert [line.split(" (")[0] for line in found] == [SIDE_BY_SIDE, SIDE_BY_SIDE], found
    assert found[0].startswith('things side by side ("The reviewer asks'), found
    assert (
        "is 910 px wide, 265 px in, where the page's column is 550 px wide, 445 px in" in found[0]
    )
    assert found[1].endswith(
        "leave 1 in a row of 2: make the count fill its rows, or let the last span the row"
    ), found


def test_a_page_whose_every_block_is_on_the_column_passes(desk: Page) -> None:
    """Words, a table, a drawing, a list and a row that fills are one width."""
    body = f"<h2>How it stands</h2><p>{WORDS}</p>{TABLE}{drawing('100%')}<ul><li>{CARD}</li></ul>"
    assert read(desk, body + cards(4)) == []


def test_it_passes_on_a_phone_where_the_column_is_the_window(phone: Page) -> None:
    """At 390 px every block runs between the page's two insets."""
    assert read(phone, f"<p>{WORDS}</p>{TABLE}{drawing('100%')}{cards(2)}") == []


def test_a_table_wider_than_the_words_is_named(desk: Page) -> None:
    """His words of 2026-09-22: "why is the table so much wider than the main text"."""
    found = read(desk, f"<p>{WORDS}</p>{TABLE}", " main > table { max-inline-size: 960px; }")
    assert len(found) == 1, found
    assert found[0].startswith('a table ("KindCountReads12") is 960 px wide, 240 px in'), found
    assert ON_THE_COLUMN in found[0], found


def test_a_table_as_wide_as_what_it_holds_is_named(desk: Page) -> None:
    """A table left at its own width is narrower than the words it sits among."""
    found = read(desk, f"<p>{WORDS}</p>{TABLE}", " main > table { inline-size: auto; }")
    assert len(found) == 1, found
    assert found[0].startswith('a table ("KindCountReads12") is '), found


def test_a_table_that_scrolls_sideways_is_measured_by_what_scrolls_it(desk: Page) -> None:
    """A wide table in a part that scrolls in its own line is on the column; bare, it leaves it."""
    table = '<table style="inline-size: 1000px"><tr><td>x</td></tr></table>'
    assert read(desk, f'<p>{WORDS}</p><div style="overflow-x: auto">{table}</div>') == []
    found = read(desk, f"<p>{WORDS}</p>{table}", " main > table { max-inline-size: none; }")
    assert len(found) == 1, found
    assert found[0].startswith('a table ("x") is 1000 px wide, 220 px in'), found


def test_a_drawing_narrower_than_the_words_is_named_and_a_mark_is_not(desk: Page) -> None:
    """A drawing 400 px wide is a block of the page; one 64 px each way is a mark."""
    found = read(desk, f"<p>{WORDS}</p>{drawing('400px')}")
    assert len(found) == 1, found
    assert found[0].startswith('a drawing ("svg") is 400 px wide, 520 px in'), found
    assert read(desk, f"{drawing('64px', 64)}<p>{WORDS}</p>") == []


def test_a_drawing_across_the_whole_window_passes(desk: Page) -> None:
    """The window's own width is the one other a block may take."""
    style = " main { padding-inline: 0; } main > svg { max-inline-size: none; }"
    assert read(desk, f"<p>{WORDS}</p>{drawing('100%')}", style) == []


def test_a_drawing_a_little_wider_than_the_words_is_named(desk: Page) -> None:
    """A line between the column and the window is a second pair of edges."""
    found = read(
        desk, f"<p>{WORDS}</p>{drawing('100%')}", " main > svg { max-inline-size: 912px; }"
    )
    assert len(found) == 1, found
    assert found[0].startswith('a drawing ("svg") is 912 px wide, 264 px in'), found


def test_words_set_centred_on_the_columns_axis_pass(desk: Page) -> None:
    """A line composed on the centre, and a short rule under it, are no second edge."""
    lead = '<p style="max-inline-size: 400px; text-align: center">What does it cost to hold?</p>'
    rule = '<hr style="max-inline-size: 120px">'
    assert read(desk, f"<p>{WORDS}</p>{lead}{rule}<p>{WORDS}</p>") == []


def test_words_set_narrower_from_their_own_left_edge_are_named(desk: Page) -> None:
    """The same narrow box with its words begun at its left is a second edge."""
    lead = f'<p style="max-inline-size: 400px">{CARD}</p>'
    found = read(desk, f"<p>{WORDS}</p>{lead}<p>{WORDS}</p>")
    assert len(found) == 1, found
    assert found[0].startswith(
        'words ("The reviewer asks whether the change doe") is 400 px wide'
    ), found


def test_a_band_across_the_window_holds_its_words_to_the_column(desk: Page) -> None:
    """A painted band is looked into: its words on the column pass, and off it are named."""
    band = "max-inline-size: none; margin-inline: -16px; background: #eee"
    on = f'<section style="{band}"><p class="on">{WORDS}</p></section>'
    assert read(desk, f"<p>{WORDS}</p>{on}") == []
    off = f'<section style="{band}"><p style="max-inline-size: 500px">{CARD}</p></section>'
    found = read(desk, f"<p>{WORDS}</p>{off}")
    assert len(found) == 1, found
    assert found[0].startswith('words ("The reviewer asks'), found


def test_a_frame_is_measured_by_its_own_box(desk: Page) -> None:
    """A frame on the column passes with its words inset; a narrower one is named."""
    frame = "border: 1px solid; padding: 24px"
    assert read(desk, f'<p>{WORDS}</p><div style="{frame}"><p>{CARD}</p></div>') == []
    found = read(
        desk, f'<p>{WORDS}</p><div style="{frame}; max-inline-size: 480px"><p>{CARD}</p></div>'
    )
    assert len(found) == 1, found
    assert found[0].startswith('a frame ("The reviewer asks'), found


def test_a_frame_on_the_column_passes_on_a_phone(phone: Page) -> None:
    """Where the column is nearly the window, a frame on it is no band to look into."""
    frame = "border: 1px solid; padding: 24px"
    assert read(phone, f'<p>{WORDS}</p><div style="{frame}"><p>{CARD}</p></div>') == []


def test_a_table_short_of_the_column_is_named_on_a_phone(phone: Page) -> None:
    """A table 19 px short of the column each side isn't the window's own line."""
    found = read(phone, f"<p>{WORDS}</p>{TABLE}", " main > table { inline-size: 320px; }")
    assert len(found) == 1, found
    assert found[0].startswith('a table ("KindCountReads12") is 320 px wide, 35 px in'), found


def test_a_rule_across_the_whole_window_passes(desk: Page) -> None:
    """The window's own width is a rule's to take, as a drawing's."""
    rule = '<hr style="max-inline-size: none; margin-inline: -16px">'
    assert read(desk, f"<p>{WORDS}</p>{rule}<p>{WORDS}</p>") == []


@pytest.mark.parametrize(
    "wrapper",
    ["background: #fff; padding: 24px", "overflow: hidden", "overflow: auto", "display: contents"],
)
def test_a_wrapper_round_the_whole_page_is_looked_into(desk: Page, wrapper: str) -> None:
    """A sheet, a box that clips or scrolls and one with no box of its own hide no block."""
    inside = f'<p class="on">{WORDS}</p><p class="on">{WORDS}</p>'
    astray = f'<p style="max-inline-size: 500px">{CARD}</p>'
    found = read(desk, f'<div style="max-inline-size: 900px; {wrapper}">{inside}{astray}</div>')
    assert len(found) == 1, found
    assert found[0].startswith('words ("The reviewer asks'), found


def test_blocks_inside_a_plain_box_are_the_pages_own(desk: Page) -> None:
    """A section that only holds others is looked into."""
    inside = f'<section><p>{WORDS}</p><p style="max-inline-size: 500px">{CARD}</p></section>'
    found = read(desk, inside)
    assert len(found) == 1, found
    assert found[0].startswith('words ("The reviewer asks'), found


def test_what_frames_the_page_is_no_block_of_its_column(desk: Page) -> None:
    """A head, a foot, a caption and a part set out of the flow are left alone."""
    head = f'<header style="max-inline-size: 900px"><p>{CARD}</p></header>'
    foot = f'<footer><p style="max-inline-size: 300px">{CARD}</p></footer>'
    under = f'<figcaption><p style="max-inline-size: 300px">{CARD}</p></figcaption>'
    caption = f"<figure>{drawing('100%')}{under}</figure>"
    aside = f'<p style="position: absolute; inline-size: 200px">{CARD}</p>'
    assert read(desk, f"{head}<p>{WORDS}</p>{caption}{aside}{foot}") == []


def test_a_note_or_a_head_inside_the_pages_words_is_a_block_of_the_page(desk: Page) -> None:
    """No tag frees a block from the column: only what frames the whole page is left alone."""
    narrow = f'<p style="max-inline-size: 400px">{CARD}</p>'
    body = f"<section><p>{WORDS}</p><p>{WORDS}</p></section>"
    for inside in (f"<aside>{narrow}</aside>", f"<section><header>{narrow}</header></section>"):
        found = read(desk, body + inside)
        assert len(found) == 1, found
        assert found[0].startswith('words ("The reviewer asks'), found


def test_a_floated_drawing_is_a_block_of_the_page(desk: Page) -> None:
    """A drawing floated beside the words is narrower than they are, and is named."""
    floated = f'<figure style="float: left; margin: 0">{drawing("300px")}</figure>'
    found = read(desk, f"<p>{WORDS}</p>{floated}<p>{WORDS}</p>")
    assert len(found) == 1, found
    assert found[0].startswith('a drawing ("svg") is 300 px wide'), found


def test_the_column_is_where_most_of_the_pages_letters_are_set(desk: Page) -> None:
    """Neither the first block nor the most blocks: one long paragraph outweighs three short."""
    narrow = f'<p style="max-inline-size: 400px">{CARD}</p>'
    for body in (f"{narrow}<p>{WORDS}</p><p>{WORDS}</p>", f"{narrow * 3}<p>{WORDS}</p>"):
        found = read(desk, body)
        assert len(found) == 1, found
        assert found[0].startswith('words ("The reviewer asks'), found
        assert ON_THE_COLUMN in found[0], found


def test_a_page_of_drawings_alone_has_the_column_most_of_them_share(desk: Page) -> None:
    """With no words to weigh, two drawings on one line outvote a third on another."""
    found = read(desk, f"{drawing('100%')}{drawing('100%')}{drawing('400px')}")
    assert len(found) == 1, found
    assert found[0].startswith('a drawing ("svg") is 400 px wide'), found
    assert ON_THE_COLUMN in found[0], found


def test_a_centred_line_or_a_rule_off_the_columns_axis_is_named(desk: Page) -> None:
    """Set centred in a box that begins at the column's left, a line has an axis of its own."""
    lead = '<p style="max-inline-size: 400px; text-align: center">What does it cost to hold?</p>'
    rule = '<hr style="max-inline-size: 120px; margin-inline: 0 auto">'
    found = read(desk, f"<p>{WORDS}</p><div>{lead}{rule}</div><p>{WORDS}</p>")
    assert [line.split(" is ")[0] for line in found] == [
        'words ("What does it cost to hold?")',
        'words ("hr")',
    ], found


def test_a_row_that_fills_and_a_row_of_unlike_things_pass(desk: Page) -> None:
    """Four cards two to a line fill their rows; links at their own widths aren't cards."""
    links = (
        '<div style="display: flex; flex-wrap: wrap; gap: 8px">'
        + "".join(f'<a style="inline-size: {width}px">Stop</a>' for width in (300, 300, 120))
        + "</div>"
    )
    assert read(desk, f"<p>{WORDS}</p>{cards(4)}{links}") == []


def test_a_row_of_cards_marked_up_as_a_list_is_named_for_its_lone_card(desk: Page) -> None:
    """A set of alike things is often a list: three in rows of two leave the last alone."""
    items = f"<li>{CARD}</li>" * 3
    listed = f'<ul class="cards" style="padding: 0; list-style: none">{items}</ul>'
    found = read(desk, f"<p>{WORDS}</p><p>{WORDS}</p>{listed}")
    assert len(found) == 1, found
    assert found[0].startswith('things side by side ("The reviewer asks'), found
    assert "leave 1 in a row of 2" in found[0], found


def test_a_row_whose_cards_dont_start_level_is_still_a_row(desk: Page) -> None:
    """Cards of unlike heights set on their middles share a row, and the lone last is named."""
    unlike = f"<p>{CARD}</p><p>{CARD * 3}</p><p>{CARD}</p>"
    row = f'<div class="cards" style="align-items: center">{unlike}</div>'
    found = read(desk, f"<p>{WORDS}</p><p>{WORDS}</p>{row}")
    assert len(found) == 1, found
    assert "leave 1 in a row of 2" in found[0], found


def test_a_row_set_inline_is_still_a_block_of_the_page(desk: Page) -> None:
    """An inline grid of cards off the column is named as any row is."""
    pair = f"<p>{CARD}</p>" * 2
    row = f'<div class="cards" style="display: inline-grid; inline-size: 500px">{pair}</div>'
    found = read(desk, f"<p>{WORDS}</p>{row}")
    assert len(found) == 1, found
    assert found[0].startswith('things side by side ("The reviewer asks'), found


def test_a_band_painted_a_little_in_from_the_windows_edges_is_looked_into(desk: Page) -> None:
    """A band left inside the page's padding hides its words no more than one edge to edge."""
    band = "max-inline-size: none; background: #eee"
    on = f'<section style="{band}"><p class="on">{WORDS}</p></section>'
    assert read(desk, f"<p>{WORDS}</p>{on}") == []
    off = f'<section style="{band}"><p style="max-inline-size: 500px">{CARD}</p></section>'
    found = read(desk, f"<p>{WORDS}</p>{off}")
    assert len(found) == 1, found
    assert found[0].startswith('words ("The reviewer asks'), found


def test_a_frame_on_the_column_holding_most_of_a_short_page_is_a_frame_still(desk: Page) -> None:
    """A frame holding most of a page's letters is a frame: its inset words name nothing."""
    frame = "border: 1px solid; padding: 24px"
    assert read(desk, f'<p>{CARD}</p><div style="{frame}"><p>{WORDS}</p></div>') == []


def test_a_frame_round_the_whole_page_is_measured_inside_whatever_main_carries_unseen(
    desk: Page,
) -> None:
    """Data a page carries unseen in its main hides nothing of what its one frame holds."""
    inside = f'<p class="on">{WORDS}</p><p style="max-inline-size: 500px">{CARD}</p>'
    sheet = f'<div style="max-inline-size: 900px; background: #fff; padding: 24px">{inside}</div>'
    unseen = f'<script type="application/json">"{WORDS * 4}"</script>'
    found = read(desk, f"{sheet}{unseen}")
    assert len(found) == 1, found
    assert found[0].startswith('words ("The reviewer asks'), found


def test_a_box_that_clips_what_sticks_out_of_it_is_looked_into(desk: Page) -> None:
    """A wrapper that cuts a drawing off at its edge can't be scrolled, so it hides no block."""
    wide = "inline-size: 100vw; max-inline-size: none; margin-inline-start: -16px"
    inside = f'<p class="on">{WORDS}</p><p style="max-inline-size: 500px">{CARD}</p>'
    wrapper = "max-inline-size: none; overflow-x: hidden"
    poking = f'<svg style="{wide}; block-size: 200px"><rect width="9" height="9"/></svg>'
    found = read(desk, f'<div style="{wrapper}">{inside}{poking}</div>')
    assert len(found) == 1, found
    assert found[0].startswith('words ("The reviewer asks'), found


def test_a_button_or_a_chip_set_in_a_line_is_no_block_of_the_page(desk: Page) -> None:
    """A link drawn as a button lays out its own insides and is still a run of words."""
    button = "display: inline-flex; gap: 8px; padding: 8px 16px; border: 1px solid"
    plain = f'<div><a href="/next" style="{button}">Read on</a></div>'
    assert read(desk, f"<p>{WORDS}</p>{plain}") == []
    mark = '<svg width="16" height="16"><rect width="9" height="9"/></svg>'
    marked = f'<div><a href="/next" style="{button}">{mark}<span>Read on</span></a></div>'
    assert read(desk, f"<p>{WORDS}</p>{marked}") == []


def test_a_row_whose_cards_each_sit_in_a_box_with_no_box_is_still_a_row(desk: Page) -> None:
    """Cards each wrapped in display: contents share their rows, and the lone last is named."""
    wrapped = "".join(f'<div style="display: contents"><p>{CARD}</p></div>' for _ in range(3))
    found = read(desk, f'<p>{WORDS}</p><p>{WORDS}</p><div class="cards">{wrapped}</div>')
    assert len(found) == 1, found
    assert found[0].startswith('things side by side ("The reviewer asks'), found
    assert "leave 1 in a row of 2" in found[0], found


def test_words_set_straight_in_a_plain_box_are_words(desk: Page) -> None:
    """A box holding its words with no paragraph round them is measured as a paragraph is."""
    found = read(desk, f'<p>{WORDS}</p><div style="max-inline-size: 400px">{CARD}</div>')
    assert len(found) == 1, found
    assert found[0].startswith('words ("The reviewer asks'), found
    assert read(desk, f"<p>{WORDS}</p><div>{CARD}</div>") == []


def test_on_a_phone_only_edge_to_edge_is_the_windows_line(phone: Page) -> None:
    """Where the column is nearly the window, a drawing 8 px wider each side is a second width."""
    bled = "inline-size: 100vw; max-inline-size: none; margin-inline: -16px"
    assert read(phone, f"<p>{WORDS}</p>{drawing('1px').replace('inline-size: 1px', bled)}") == []
    wider = "inline-size: calc(100% + 16px); max-inline-size: none; margin-inline: -8px"
    found = read(phone, f"<p>{WORDS}</p>{drawing('1px').replace('inline-size: 1px', wider)}")
    assert len(found) == 1, found
    assert found[0].startswith("a drawing ("), found


def test_an_interface_answers_nothing(desk: Page) -> None:
    """A list worked by its rows has no column of words to hold."""
    body = f'<p>{WORDS}</p><p style="max-inline-size: 400px">{CARD}</p>'
    assert read(desk, body, kind=' data-kind="interface"') == []


def test_a_page_with_no_main_is_told_so(desk: Page) -> None:
    """Nothing to measure is said, never passed."""
    found = answered(desk, PROBE, STYLE, f"<p>{WORDS}</p>", "")
    assert found == ["a <main> holding the page's own part, for its column to be measured"]


def test_a_main_holding_nothing_to_measure_is_told_so(desk: Page) -> None:
    """A main in which the probe finds no block hasn't passed."""
    unseen = '<span style="visibility: hidden">Words nobody sees.</span>'
    found = read(desk, f"<div>{drawing('20px', 20)}</div>{unseen}")
    assert found == ["a <main> holding words, a table or a drawing, for its column to be measured"]


IN_A_FRAME = "where the column inside the frame it is in is 672 px wide, 384 px in"
SHEET = "background: #fff; padding: 24px"
ASTRAY = f'<p style="max-inline-size: 500px">{WORDS}</p>'


def test_a_frame_under_the_pages_head_holds_a_column_of_its_own(desk: Page) -> None:
    """A painted box hides no second width, whatever share of the page's letters it holds."""
    head, foot = f"<header><p>{CARD}</p></header>", f"<footer><p>{CARD}</p></footer>"
    found = read(desk, f'{head}<div style="{SHEET}"><p>{WORDS}</p>{ASTRAY}</div>{foot}')
    assert len(found) == 1, found
    assert found[0].startswith('words ("A sandbox granted'), found
    assert IN_A_FRAME in found[0], found
    cure = "set every block inside it on that column, or across the whole of it"
    assert found[0].endswith(cure), found
    # A drawing across the whole of a frame, over words set in from its edges, passes.
    card = f'{drawing("100%")}<div style="padding: 24px"><p>{WORDS}</p></div>'
    assert read(desk, f'<p>{WORDS}</p><div style="border: 1px solid">{card}</div>') == []


def test_each_of_two_frames_holds_its_own_column(desk: Page) -> None:
    """Two painted boxes one under the other are each measured inside."""
    loose = TABLE.replace("<table>", '<table style="inline-size: auto">')
    first = f'<div style="{SHEET}"><p>{WORDS}</p>{TABLE}</div>'
    second = f'<div style="{SHEET}; margin-block-start: 16px"><p>{WORDS}</p>{loose}</div>'
    found = read(desk, first + second)
    assert len(found) == 1, found
    assert found[0].startswith('a table ("KindCountReads12") is '), found
    assert IN_A_FRAME in found[0], found


def test_a_part_that_scrolls_holds_a_column_of_its_own(desk: Page) -> None:
    """What scrolls sideways in its own line is measured inside, unless a table is all it holds."""
    wide = drawing("1200px")
    scrolled = f'<div style="overflow-x: auto">{wide}<p>{WORDS}</p>{ASTRAY}</div>'
    found = read(desk, f"<p>{WORDS}</p>{scrolled}")
    assert len(found) == 1, found
    assert found[0].startswith('words ("A sandbox granted'), found
    assert "where the column inside the part that scrolls it is in is 720 px wide" in found[0]


def test_a_page_that_is_mostly_one_wide_table_passes_on_a_phone(phone: Page) -> None:
    """A table scrolled in its own line is on the column however much of the page it is."""
    rows = "".join(f"<tr><td>{CARD}</td><td>{CARD}</td></tr>" for _ in range(9))
    table = f'<table style="inline-size: 900px">{rows}</table>'
    assert read(phone, f'<p>{CARD}</p><div style="overflow-x: auto">{table}</div>') == []


def test_each_thing_set_side_by_side_holds_a_column_of_its_own(desk: Page) -> None:
    """A card in a row, and a column of a page laid out in two, are measured inside."""
    card = f"<div><p>{CARD}</p>{drawing('120px')}</div>"
    found = read(desk, f'<p>{WORDS}</p><div class="cards">{card}{card}</div>')
    assert [line.split(" (")[0] for line in found] == ["a drawing", "a drawing"], found
    assert "where the column inside the cell it is in is 352 px wide, 360 px in" in found[0], found
    two = "display: grid; grid-template-columns: 2fr 1fr; gap: 16px; max-inline-size: none"
    aside = f"<aside><p>{CARD}</p></aside>"
    found = read(desk, f'<div style="{two}"><div><p>{WORDS}</p>{ASTRAY}</div>{aside}</div>')
    assert len(found) == 1, found
    assert found[0].startswith('words ("A sandbox granted'), found
    assert "where the column inside the cell it is in is " in found[0], found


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


def test_a_table_or_a_row_of_drawings_set_in_a_line_is_a_block(desk: Page) -> None:
    """No way of setting a table or a row of drawings in a line frees it from the column."""
    table = TABLE.replace("<table>", '<table style="display: inline-table; inline-size: 400px">')
    found = read(desk, f"<p>{WORDS}</p><div>{table}</div>")
    assert len(found) == 1, found
    assert found[0].startswith('a table ("KindCountReads12") is 400 px wide, 360 px in'), found
    row = f'<div style="display: inline-flex; gap: 16px">{drawing("200px") * 2}</div>'
    found = read(desk, f"<p>{WORDS}</p><div>{row}</div>")
    assert len(found) == 1, found
    assert found[0].startswith(f"{SIDE_BY_SIDE} ("), found
    assert "is 416 px wide, 360 px in" in found[0], found


def test_words_set_in_a_run_inside_a_plain_box_are_words(desk: Page) -> None:
    """A box whose words all sit in an emphasis or a link is measured as a paragraph is."""
    found = read(desk, f'<p>{WORDS}</p><div style="max-inline-size: 400px"><em>{WORDS}</em></div>')
    assert len(found) == 1, found
    assert found[0].startswith('words ("A sandbox granted'), found
    assert "is 400 px wide" in found[0], found


def test_one_line_of_words_on_an_edge_of_the_column_is_no_second_width(desk: Page) -> None:
    """A short heading in a box no wider than itself draws only its line, on the column's edge."""
    stack = "display: flex; flex-direction: column; align-items: flex-start"
    assert read(desk, f'<div style="{stack}"><h2>How it stands</h2><p>{WORDS}</p></div>') == []
    # The same line begun 40 px in from the column's edge is a second edge.
    inset = '<h2 style="margin-inline-start: 40px">How it stands</h2>'
    found = read(desk, f'<div style="{stack}">{inset}<p>{WORDS}</p></div>')
    assert len(found) == 1, found
    assert found[0].startswith('words ("How it stands") is '), found


def test_words_in_a_box_with_no_box_of_its_own_weigh_in_the_columns_choice(desk: Page) -> None:
    """Letters set in a display: contents span are the page's words, counted where they show."""
    held = f'<span style="display: contents">{WORDS * 2}</span>'
    found = read(desk, f'<p style="max-inline-size: 500px">{held}</p><p>{CARD}</p>')
    assert len(found) == 1, found
    assert found[0].startswith('words ("The reviewer asks'), found
    assert "where the page's column is 500 px wide, 470 px in" in found[0], found


NARROW_TABLE = TABLE.replace("<table>", '<table style="inline-size: 500px">')


def test_a_box_that_could_scroll_and_has_nothing_to_buys_no_column(desk: Page) -> None:
    """Only what scrolls draws an edge: a table or words short of the column there are named."""
    found = read(desk, f'<p>{WORDS}</p><div style="overflow-x: auto">{NARROW_TABLE}</div>')
    assert len(found) == 1, found
    assert found[0].startswith("a table ("), found
    assert f"is 500 px wide, 360 px in, {ON_THE_COLUMN}" in found[0], found
    found = read(desk, f'<p>{WORDS}</p><div style="overflow-x: auto">{ASTRAY}</div>')
    assert len(found) == 1, found
    assert f"is 500 px wide, 360 px in, {ON_THE_COLUMN}" in found[0], found


def test_no_box_set_in_a_line_hides_a_table(desk: Page) -> None:
    """A box set in a line that holds a block is looked into as any box is."""
    found = read(desk, f'<p>{WORDS}</p><div style="display: inline-block">{NARROW_TABLE}</div>')
    assert len(found) == 1, found
    assert found[0].startswith("a table ("), found
    assert f"is 500 px wide, 16 px in, {ON_THE_COLUMN}" in found[0], found


def test_a_card_that_lays_out_a_row_of_its_own_is_a_row(desk: Page) -> None:
    """A drawing beside a card's words is no second width in the card."""
    card = f'<div style="display: flex; gap: 16px">{drawing("120px", 120)}<p>{CARD}</p></div>'
    assert read(desk, f'<p>{WORDS}</p><div class="cards">{card}{card}</div>') == []


def test_a_cell_that_is_one_block_is_not_looked_into(desk: Page) -> None:
    """A list of terms standing as a card is words whole, its terms and their meanings its own."""
    terms = f"<dl><dt>Kind</dt><dd>{CARD}</dd></dl>"
    assert read(desk, f'<p>{WORDS}</p><div class="cards">{terms}{terms}</div>') == []


def test_a_part_that_scrolls_a_row_of_cards_is_a_row(desk: Page) -> None:
    """Cards set side by side in what scrolls them each hold their own column."""
    card = f'<p style="flex: none; inline-size: 400px; margin: 0">{CARD}</p>'
    row = f'<div style="overflow-x: auto; display: flex; gap: 16px">{card * 3}</div>'
    assert read(desk, f"<p>{WORDS}</p>{row}") == []


def test_words_set_straight_in_a_frame_are_measured_beside_what_it_holds(desk: Page) -> None:
    """A frame's own words are its column, and a table short of them is named."""
    table = TABLE.replace("<table>", '<table style="inline-size: 300px">')
    found = read(desk, f'<p>{WORDS}</p><div style="{SHEET}">{WORDS}{table}</div>')
    assert len(found) == 1, found
    assert found[0].startswith("a table ("), found
    assert f"is 300 px wide, 384 px in, {IN_A_FRAME}" in found[0], found


BAND = "max-inline-size: none; margin-inline: -16px; background: #eee; padding: 8px 40px"


def test_a_bands_own_words_are_held_to_the_column(desk: Page) -> None:
    """Words set straight in a band across the window sit on the column, or one line on its axis."""
    found = read(desk, f'<p>{WORDS}</p><div style="{BAND}">{WORDS}</div>')
    assert len(found) == 1, found
    assert found[0].startswith('words ("A sandbox granted'), found
    assert f"is 1360 px wide, 40 px in, {ON_THE_COLUMN}" in found[0], found
    centred = f'<div style="{BAND}; text-align: center">Read on.</div>'
    assert read(desk, f"<p>{WORDS}</p>{centred}") == []


def test_a_framed_note_set_to_a_width_of_its_own_is_no_chip(desk: Page) -> None:
    """A chip is as wide as what it holds: a note 480 px wide is a frame, however short its line."""
    note = '<div style="background: #eee; max-inline-size: 480px; padding: 8px">A short note.</div>'
    found = read(desk, f"<p>{WORDS}</p>{note}")
    assert len(found) == 1, found
    assert found[0].startswith('a frame ("A short note.") is 480 px wide, 480 px in'), found
    chip = '<div style="background: #eee; inline-size: fit-content; padding: 4px 12px">Draft</div>'
    assert read(desk, f"<p>{WORDS}</p><div>{chip}</div>") == []


def test_more_than_four_off_their_column_are_counted(desk: Page) -> None:
    """Six cards that each hold a narrow drawing are four lines and a count of the rest."""
    held = [f"<div><p>{CARD}</p>{drawing(f'{100 + 10 * at}px')}</div>" for at in range(6)]
    found = read(desk, f'<p>{WORDS}</p><div class="cards">{"".join(held)}</div>')
    assert [line.split(" (")[0] for line in found[:4]] == ["a drawing"] * 4, found
    assert found[4:] == ["and 2 more leave their column: mend these first"], found


def test_a_rule_chooses_no_column(desk: Page) -> None:
    """A short rule over a drawing in a frame leaves the drawing the frame's column."""
    rule = '<hr style="inline-size: 200px">'
    assert read(desk, f'<p>{WORDS}</p><div style="{SHEET}">{rule}{drawing("100%")}</div>') == []


def test_a_frame_inside_a_frame_holds_a_column_of_its_own(desk: Page) -> None:
    """The rule holds as deep as boxes go: a stray paragraph two frames in is named by the inner."""
    inner = f'<div style="border: 4px solid; padding: 20px"><p>{WORDS}</p>{ASTRAY}</div>'
    found = read(desk, f'<p>{WORDS}</p><div style="{SHEET}"><p>{WORDS}</p>{inner}</div>')
    assert len(found) == 1, found
    assert found[0].startswith('words ("A sandbox granted'), found
    assert "where the column inside the frame it is in is 624 px wide, 408 px in" in found[0], found


def test_a_frame_that_places_its_own_is_measured_inside_its_border(desk: Page) -> None:
    """A thick border on a box its blocks are placed against moves no block off its edges."""
    frame = "border: 4px solid; position: relative"
    padded = f'<div style="padding: 24px"><p>{WORDS}</p></div>'
    assert read(desk, f'<p>{WORDS}</p><div style="{frame}">{TABLE}{padded}</div>') == []
    short = '<p style="inline-size: fit-content">A short line.</p>'
    held = f'<div style="{frame}; padding: 20px"><p>{WORDS}</p>{short}</div>'
    assert read(desk, f"<p>{WORDS}</p>{held}") == []


def test_one_line_set_in_several_runs_is_one_line(desk: Page) -> None:
    """A line of plain words, a stress and a link is read as the one line it draws."""
    line = '<p style="inline-size: fit-content">A <em>short</em> line <a href="#">here</a>.</p>'
    assert read(desk, f"<p>{WORDS}</p><div>{line}</div>") == []


def test_words_beside_a_drawing_in_one_block_are_no_line(desk: Page) -> None:
    """A narrow block that draws a picture over its one line is a block, not a line."""
    block = f'<p style="max-inline-size: 300px">{drawing("200px")}A caption.</p>'
    found = read(desk, f"<p>{WORDS}</p><div>{block}</div>")
    assert len(found) == 1, found
    assert found[0].startswith('words ("A caption.") is 300 px wide, 360 px in'), found


PAGE_GRID = "display: grid; grid-template-columns: 1fr 1fr; gap: 16px"
STACKED = "where the column of the blocks stacked with it is 720 px wide, 360 px in"


def test_one_pair_side_by_side_frees_no_page_laid_out_in_a_grid(desk: Page) -> None:
    """The blocks that stand alone in a grid's lines stack, and share one column."""
    pair = f'<p style="margin: 0">{CARD}</p><p style="margin: 0">{CARD}</p>'
    whole = "grid-column: 1 / -1; margin: 0"
    astray = f'<p style="{whole}; max-inline-size: 500px">{WORDS}</p>'
    stacked = f'<p style="{whole}">{WORDS}{WORDS}</p>{astray}'
    found = read(desk, f'<div style="{PAGE_GRID}">{pair}{stacked}</div>')
    assert len(found) == 1, found
    assert found[0].startswith('words ("A sandbox granted'), found
    assert f"is 500 px wide, 360 px in, {STACKED}" in found[0], found


def test_a_head_that_holds_the_page_is_no_furniture_of_it(desk: Page) -> None:
    """A head set beside a note that holds most of the page's letters is looked into."""
    two = "display: grid; grid-template-columns: 2fr 1fr; gap: 16px; max-inline-size: none"
    head = f"<header><p>{WORDS}</p>{ASTRAY}</header>"
    found = read(desk, f'<div style="{two}">{head}<aside><p>{CARD}</p></aside></div>')
    assert len(found) == 1, found
    assert found[0].startswith('words ("A sandbox granted'), found
    assert "is 500 px wide, 16 px in, where the column inside the cell it is in" in found[0], found


def test_words_set_straight_in_main_a_float_or_no_box_are_measured(desk: Page) -> None:
    """Words in no paragraph are a block wherever they are set: main's own run the window."""
    for loose in (f"{CARD} {CARD}", f'<div style="display: contents">{CARD} {CARD}</div>'):
        found = read(desk, f"<p>{WORDS}</p>{loose}")
        assert len(found) == 1, found
        assert found[0].startswith('words ("The reviewer asks'), found
        assert "is 1408 px wide, 16 px in" in found[0], found
    floated = f'<div style="float: left; inline-size: 300px">{CARD}</div>'
    found = read(desk, f"{floated}<p>{WORDS}</p>")
    assert len(found) == 1, found
    assert found[0].startswith('words ("The reviewer asks'), found
    assert "is 300 px wide" in found[0], found


def test_words_set_straight_in_a_grids_item_are_named(desk: Page) -> None:
    """A plain box that is a grid's item weighs its own words, as every block of a page grid is."""
    item = f'<div style="max-inline-size: 500px">{WORDS}</div>'
    found = read(desk, f'<p>{WORDS}{WORDS}</p><div style="display: grid">{item}</div>')
    assert len(found) == 1, found
    assert found[0].startswith('words ("A sandbox granted'), found
    assert f"is 500 px wide, 360 px in, {ON_THE_COLUMN}" in found[0], found


def test_loose_words_are_named_by_their_own_opening(desk: Page) -> None:
    """The line quotes the words set straight in the box, not the paragraph that opens it."""
    narrow = f'<p style="max-inline-size: 300px">{WORDS}</p>'
    found = read(desk, f'<p>{WORDS}</p><div style="{SHEET}">{narrow}Stray words here.</div>')
    assert len(found) == 1, found
    assert found[0].startswith('words ("Stray words here.") is 672 px wide, 384 px in'), found


BUTTON = "gap: 8px; padding: 8px 16px; border: 1px solid"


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


def test_a_line_is_read_where_its_box_is_laid_out(desk: Page) -> None:
    """A part still arriving by its motion moves its line with its box, so the line passes."""
    short = '<p style="inline-size: fit-content">A short line.</p>'
    assert read(desk, f'<p>{WORDS}</p><div style="transform: translateX(60px)">{short}</div>') == []


def test_a_bodys_border_is_counted_once(desk: Page) -> None:
    """A block is told as far in as the window shows it, a border on the body counted once."""
    found = read(desk, f"<p>{WORDS}</p>{ASTRAY}", " body { border-inline-start: 12px solid; }")
    assert len(found) == 1, found
    astray = "document.querySelector('p[style]')"
    seen = desk.evaluate(f"Math.round({astray}.getBoundingClientRect().left)")
    assert f"is 500 px wide, {seen} px in" in found[0], (seen, found)


def test_like_blocks_are_counted_with_the_line_they_share(desk: Page) -> None:
    """Six like cards, two to a line, say two lines, each with how many more say the same."""
    card = f"<div><p>{CARD}</p>{drawing('120px')}</div>"
    found = read(desk, f'<p>{WORDS}</p><div class="cards">{card * 6}</div>')
    assert [line[-21:] for line in found] == [" (and 2 more like it)"] * 2, found
    wide = (100, 110, 120, 130, 140, 150, 140, 150)
    held = [f"<div><p>{CARD}</p>{drawing(f'{one}px')}</div>" for one in wide]
    found = read(desk, f'<p>{WORDS}</p><div class="cards">{"".join(held)}</div>')
    assert found[4:] == ["and 4 more leave their column: mend these first"], found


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
